//! The world thread. It owns the `World`, follows the camera, meshes the chunks in view and sends them to
//! the render side. Commands come in on a channel (`Cmd`); finished chunks go back as `Msg`.
//! Breaking and placing blocks happen here too, because the world is only ever changed on this thread.
use crate::mesh::Vertex;
use crate::pool::Ranges;
use crate::{memory, mesher, water};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use terrane_core::block::BlockId;
use terrane_core::block::{Block, AIR};
use terrane_core::model::{self, Attach};
use terrane_core::player::{EYE_HEIGHT, HALF_WIDTH, HEIGHT};
use terrane_core::ray::{self, Hit};
use terrane_core::registry::{Material, Shape};
use terrane_core::{edit, gencache::GenCache, lod, region::RegionStore, world::World, ChunkPos};

/// The chunk size as the column lookup needs it.
const CS_I: i32 = terrane_core::CS as i32;

/// The block a placement puts down when the command names none (tests use it). The app sends the block it
/// picked from the build palette (`orvale_core::palette`).
pub(crate) const PLACE_BLOCK: BlockId = Block::Cobble as BlockId;

pub(crate) type Aim = ([f32; 3], [f32; 3]);

/// What the debug overlay reads from the world thread, sent about four times a second: the world's memory, the
/// chunks waiting to be meshed, and the biome of the column the eye is over.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct WorldStats {
    pub(crate) memory: usize,
    pub(crate) queued: usize,
    pub(crate) biome: Option<terrane_core::terrain::Biome>,
    /// The app's resident memory and the machine's total RAM (see `ram::RamMeter`).
    pub(crate) ram: crate::ram::RamUse,
    /// Chunks held in memory by the world (the budget counts these).
    pub(crate) chunks: usize,
    /// Entry counts of the generator's caches (for the memory log).
    pub(crate) caches: terrane_core::gen::CacheCounts,
    /// True when nothing is queued, in flight or stale: the view is fully on screen (the world thread's `on_screen`).
    pub(crate) on_screen: bool,
    /// Cumulative count of chunks dropped while ground they covered was still wanted and nothing else drew it: a
    /// hole opened by an unload. A healthy run keeps this at zero (a teleport's deliberate drop is not counted).
    pub(crate) holes: u32,
}

/// The ids round a block with an edge outline (`edge_outline`), for `Aimed::around`. Zeros for any other block.
fn aim_around(
    world: &mut World,
    cell: [i32; 3],
    id: BlockId,
) -> terrane_core::edge_outline::Around {
    let mut around = [0; 27];
    if terrane_core::edge_outline::shape(id).is_some() {
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    around[terrane_core::edge_outline::around_index([dx, dy, dz])] =
                        world.get_block(cell[0] + dx, cell[1] + dy, cell[2] + dz);
                }
            }
        }
    }
    around
}

/// The block the aim meets: where it is, and its id, which the game's hardness rules read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Aimed {
    pub(crate) block: [i32; 3],
    pub(crate) id: BlockId,
    /// The other half of the door or bed aimed at, so the outline can wrap the whole of it.
    pub(crate) other: Option<[i32; 3]>,
    /// The blocks round one with an edge outline (`edge_outline`), so it draws no line across a join. Else zeros.
    pub(crate) around: terrane_core::edge_outline::Around,
    /// A right-click on it swings it (a door) instead of placing a block against it.
    pub(crate) swings: bool,
    /// A right-click on it rests in it (a bed) instead of placing a block against it.
    pub(crate) rests: bool,
    /// A right-click on it with an empty hand puts its flame out (a lit candle).
    pub(crate) snuffs: bool,
    /// Its name for the script checks: a stair's own state, else the name its drop goes by.
    pub(crate) name: &'static str,
}

fn aim_name(id: BlockId) -> &'static str {
    let named = if orvale_core::stairs::stair_of(id).is_some() {
        id
    } else {
        model::base(id)
    };
    orvale_core::blocks::def(named).map_or("none", |d| d.name)
}

/// What a right-click with a held tool or bucket does to the cell it meets (see `Cmd::Use`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UseKind {
    /// Turns dirt or grass into tilled dirt, when the cell above is open.
    Till,
    /// A till that leaves ground which stays wet by itself (the game's perk).
    TillDamp,
    /// Takes the first water the aim passes through into the bucket.
    Scoop,
    /// Pours water into the open cell in front of the aimed face.
    Pour,
    /// Sows a seed in the open cell above tilled dirt. The number is the crop, its index in the game's crop list
    /// (0 is the first crop).
    Plant(u8),
    /// Moves the crop above tilled dirt on by a few stages (see `crops::fertilize`).
    Fertilize,
    /// Bone meal: moves a crop on like fertilizer, else raises a patch of flowers on the grass the aim meets.
    BoneMeal,
    /// Swings the door the aim meets, with its other half and its double-door partner.
    Door,
    /// Rests in the bed the aim meets: the world reads what that means and answers with `Msg::Rest`.
    Rest,
    /// Strikes a flame onto the unlit candles the aim meets (a flint and steel).
    Ignite,
    /// Pinches out the lit candles the aim meets (an empty hand).
    Snuff,
}

pub(crate) enum Cmd {
    Camera([i32; 3]),
    /// Build the first view strictly nearest first (not `spawn_fill`'s coarse-first): for a world staged behind a
    /// gateway, whose held chunks must be a solid disc round the arrival (`app/travel.rs`). Sent before `Camera`.
    NearFirst,
    /// The player's Reach in blocks: how far a break, placement or use reaches from the eye. Sent every frame from the
    /// stat total (`orvale_core::stats::Stat::Reach`), so gear and prefixes count at once.
    Reach(f32),
    /// Leaf quality 0 to 3 (see `Settings::leaf_quality`).
    Leaf(u8),
    /// Break the target the eye's ray meets: a block becomes air, or a generated plant is removed. `expect` is the
    /// cell the app aimed at last: when the target has moved on (a plant just went, the aim lags), nothing breaks.
    Break {
        eye: [f32; 3],
        dir: [f32; 3],
        expect: Option<[i32; 3]>,
        /// The player's Sweep: a broken log takes up to this many connected logs of its tree with it.
        sweep: f32,
        /// The player's Reap: a broken ripe crop takes ripe crops joined to it with it (`orvale_core::reaping`).
        reap: f32,
    },
    /// Place a block on the face the eye's ray meets. `block` is the block id to put down. `slot` is the bag slot
    /// to take one unit from once the block is down (survival); `None` builds without using up a stack.
    Place {
        eye: [f32; 3],
        dir: [f32; 3],
        block: BlockId,
        slot: Option<usize>,
        /// Shift (or crouch) was held: a chain clicked with a chain sets the new one sideways off it
        /// (`orvale_core::chains::sideways`).
        sneak: bool,
    },
    /// Use the held tool or bucket on what the eye's ray meets. `slot` is the bag slot of the bucket, so the app can
    /// swap it once the world has done the work (survival only; `None` for tools and in creative).
    Use {
        eye: [f32; 3],
        dir: [f32; 3],
        kind: UseKind,
        slot: Option<usize>,
    },
    /// Someone walked or landed on the cell `cell`: tilled dirt there may be trampled (back to dirt, and any crop in it
    /// is uprooted). `chance` is the odds for this step or landing, 0 to 1.
    Trample {
        cell: [i32; 3],
        chance: f32,
    },
    /// Who stands where, about ten times a second: the cell each body's feet are in and what it is. Pressure plates
    /// press under them and let go when they are gone (`orvale_core::plates::Tracker`).
    Steppers(Vec<([i32; 3], orvale_core::plates::Who)>),
    /// A script's `watch`: report this cell's block now and at every change (`Msg::Watched`).
    Watch([i32; 3]),
    /// A figure walking through swings the door in `cell` (with its other half and double-door partner), as a use
    /// would: the swing, its sound and the held mesh are the same.
    SwingDoor([i32; 3]),
    /// A figure tending a field: the crop above tilled cell `cell` is cut and resown at its first stage if it is ripe.
    Reap {
        id: u32,
        cell: [i32; 3],
    },
    /// A Grower re-tills the bare ground under the air cell and sows it with its neighbours' crop.
    Till([i32; 3]),
    /// Sows crop number `u8` in the open cell over tilled ground, and answers `Msg::Sown` when it took.
    Sow([i32; 3], u8),
    /// A Grower's bone meal on the crop at the cell.
    Feed([i32; 3]),
    /// Snow weather near the player: lay a burst of snow layers (or, in a warm spell, thaw some) in one loaded chunk
    /// within a few chunks of `eye`. `snow` is how hard it snows (0 to 1), `cold` whether the season is cold enough
    /// for snow to lie, and `local` what each biome allows to fall (the game's table). `seed` varies the dice.
    Snowfall {
        eye: [f32; 3],
        snow: f32,
        cold: bool,
        local: fn(terrane_core::terrain::Biome) -> terrane_core::weather::Local,
        seed: u64,
    },
    /// Where the eye aims, sent each frame while the mouse is captured. `None` hides the target outline.
    Aim(Option<Aim>),
    /// Where the feet are, sent each frame. The world answers with `Msg::Feet` when the real blocks under and at the
    /// feet change: the body's collision bits only know solid, water and air, and footsteps need the block itself.
    Feet([f32; 3]),
    /// Make the block at `cell` its busy or idle state (`Kind::busy_block`: keeps a chest's facing), only if it is a container block now (a container going busy or
    /// idle: a furnace lighting, a chest's lid lifting). Not an edit the player made: nothing drops and nothing is used.
    SetBlock {
        cell: [i32; 3],
        busy: bool,
    },
    /// Give the banner at `cell` (either of its cells) the cloth colour `colour` (`dyes::COLOURS` order), keeping its
    /// state. Nothing happens when `cell` holds no banner.
    Recolour {
        cell: [i32; 3],
        colour: usize,
    },
    /// Look around the eye for the ambience (open sky, water, foliage; `sound::scan`). Sent about twice a second;
    /// answered with `Msg::Surround`.
    Listen([f32; 3]),
    /// Look for leaves about to drop from the canopy round the eye (`orvale_core::leaf_fall::sample`). Answered with
    /// `Msg::Drops` only when something drops.
    Fall([f32; 3], f32),
    /// Look for ripe crops round the eye to sparkle (`orvale_core::crop_fx::sample`). Answered with `Msg::Ripe`.
    Ripe([f32; 3], f32),
    /// Capture mode: answer with `Msg::Synced(id)` once every chunk asked for so far is sent.
    Sync(u64),
    /// New view distance and detail levels, from the settings menu.
    View((i32, u8)),
    /// Write the blocks of a named structure (`orvale_core::structure`) to its file in the saves, edits included, and
    /// answer with `Msg::Structure`.
    SaveStructure(String, String),
    /// Keep the ground round this block loaded and meshed as well as the camera's, or stop (`None`), with the view the
    /// game streams at (chunks, detail levels). The character select looks at a hall deep under the world, and the
    /// spawn it will return to stays ready with every ring the game would build there, so Play has no rings to build.
    Preload(Option<[i32; 3]>, (i32, u8)),
    /// Stream only the authored zones (a staged scene stands alone), or the whole world again.
    ZonesOnly(bool),
    /// Write every changed chunk to the saves now, keep the world running, and answer on `reply` with the result.
    /// The app waits for the answer before it quits or drops the world, so a failed save can stop either.
    Save(mpsc::Sender<Result<(), String>>),
    Quit,
}

/// Most mesh, solid and prop messages the world may have sent that the app has not yet taken. While the count is above
/// this, the world starts no new batch: meshes are built only as fast as they are uploaded, so a slow frame does not
/// let expanded vertex data pile up in the channel (see `send_batch`). 2048 lets the world build on while no frames
/// are drawn (start-up, a slow title), for about 40 MB of vertices nearest first (a whole view is 155 MB). It was
/// 256 until 21 Dec 2026, and the PC's load finished 0.47 s later for it.
pub(crate) const MESH_BACKLOG: usize = 2048;

/// `MESH_BACKLOG`, or `TERRANE_MESH_BACKLOG` for timing loads.
fn mesh_backlog() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        std::env::var("TERRANE_MESH_BACKLOG")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(MESH_BACKLOG)
    })
}

/// How near (in blocks) the next queued chunk must be for `TERRANE_NEAR_THREADS` to apply.
const NEAR_THREADS_BLOCKS: f32 = 128.0;

/// `TERRANE_NEAR_THREADS`: threads for batches near the player, for timing loads. Unset: the same as the rest.
fn near_threads() -> Option<usize> {
    static N: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        std::env::var("TERRANE_NEAR_THREADS")
            .ok()
            .and_then(|v| v.parse().ok())
            .filter(|&n| n >= 1)
    })
}

pub(crate) enum Msg {
    /// A Grower villager (id) cut this ripe crop block at the cell: the app rolls its loot for the villager's hands.
    Reaped(u32, BlockId, [i32; 3]),
    /// A meshed chunk: vertices, their ranges, water and props, and the world positions of its lanterns.
    Mesh(ChunkPos, Vec<Vertex>, Ranges, water::Extra, Vec<[f32; 4]>),
    Drop(ChunkPos),
    /// The distance in blocks from the camera to the nearest chunk still queued to mesh (infinite when none is). Sent
    /// after each batch is taken, so the main thread can hold farther chunks back until the nearer ones reveal.
    Pending(f32),
    /// The ground plants of a finest-level chunk (an empty list clears it). Sent after its `Solid` and before its
    /// `Mesh`.
    Props(ChunkPos, Vec<terrane_core::fine::Prop>, Vec<u16>),
    /// The solid and water bits of a finest-level chunk, for the player's collision. Sent before its `Mesh`.
    Solid(ChunkPos, Box<crate::player::Bits>),
    Synced(u64),
    /// The block the aim meets, within reach. Sent only when it changes.
    Target(Option<Aimed>),
    /// The block under the feet and the block the feet stand in (air, a plant, water). Sent only when either changes.
    Feet(BlockId, BlockId),
    /// A leaf came away because its tree has no log left (`orphan_leaves`): breaks as a burst, may drop a sapling.
    LeafFell(BlockId, [i32; 3]),
    /// Whether the body stands against a cactus (`orvale_core::cactus::touching`). Sent only when it changes.
    Cactus(bool),
    /// What a `Cmd::Listen` found around the eye.
    Surround(orvale_core::sound::Surround),
    /// Canopy leaves that start to fall near the eye (`Cmd::Fall`).
    Drops(Vec<orvale_core::leaf_fall::Drop>),
    /// Spots over ripe crops near the eye (`Cmd::Ripe`), sent only when some are found.
    Ripe(Vec<[f32; 3]>),
    /// What the debug overlay shows of the world (see `WorldStats`), sent about four times a second.
    Stats(WorldStats),
    /// The ring footprints of the selection now fully on screen, for the crossfade in the shaders.
    Rings(Vec<terrane_core::lod::Bounds>),
    /// A block was broken: its id and cell. The HUD turns it into a drop.
    Broke(BlockId, [i32; 3]),
    /// A block that gives nothing was broken where it grows straight back: only its sound and burst.
    Barren(BlockId, [i32; 3]),
    /// A block was put down: its id, its cell, and the bag slot its stack came from (see `Cmd::Place`).
    Placed(BlockId, [i32; 3], Option<usize>),
    /// A sign was put down: the block as it stands (its state is the way it faces) and its cell, for its writing box.
    SignPlaced(BlockId, [i32; 3]),
    /// A banner was put down: the block as it stands and its lower cell, so a banner carrying a painting is painted.
    BannerPlaced(BlockId, [i32; 3]),
    /// A tool or bucket was used on a cell (see `Cmd::Use`): what it did, the cell that changed, and its bag slot.
    Used(UseKind, [i32; 3], Option<usize>),
    /// A `Cmd::Sow` took: the crop's number, so its seed can be spent.
    Sown(u8),
    /// A rest on a bed was asked for (`UseKind::Rest`): what the bed and the cells round it allow.
    Rest(orvale_core::beds::Rest),
    /// Hinged shapes that started turning (a door swung): the picture of the turn, for the renderer to play.
    Swung(Vec<terrane_core::swing::Swing>),
    /// A watched cell (`Cmd::Watch`) holds this block now.
    Watched([i32; 3], BlockId),
    /// A trapdoor was swung: whether it is now open, and its cell. The app plays the flap.
    Flap(bool, [i32; 3]),
    /// A pressure plate at this cell sank (true) or sprang back.
    Plate(bool, [i32; 3]),
    /// A slice of a carrot cake was eaten off the cake at this cell (`UseKind::Door` on a cake): the app starts the meal.
    Ate(&'static str),
    /// Flowing water just came down onto something: the cell it landed in and how far it fell, in blocks (a spill off
    /// a one-block ledge is 1). The app plays a splash there.
    Splash([i32; 3], u8),
    /// What a `Cmd::SaveStructure` did: the line the chat shows and the file it wrote, or why it failed.
    Structure(Result<(String, String), String>),
    /// A save of the world failed. The changes stay in memory, and the next attempt writes them again.
    SaveFailed(String),
    /// A save that had failed has now written. The app says so once.
    SaveRecovered,
    /// A save file was damaged or left alone. The app tells the player.
    SaveNote(String),
}

/// Write the blocks now standing in a structure's box, with the edits made there, to its file under the saves.
fn save_structure(world: &mut World, name: &str, extras: &str) -> Result<(String, String), String> {
    use orvale_core::{character_hall as hall, structure};
    if name != hall::NAME {
        return Err(format!("No structure called {name}."));
    }
    let mut text = structure::encode(name, hall::MIN, hall::DIMS, hall::ORIGIN, &mut |c| {
        world.chunk(structure::chunk_pos(c)).clone()
    });
    text.push_str(extras);
    let file = structure::path(crate::seed::saves_dir(), name);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("Could not make {}: {e}", dir.display()))?;
    }
    // Write beside the file and rename, so a crash never leaves half a structure.
    let tmp = file.with_extension("tmp");
    std::fs::write(&tmp, &text).map_err(|e| format!("Could not write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &file).map_err(|e| format!("Could not save {}: {e}", file.display()))?;
    let shown = std::fs::canonicalize(&file)
        .unwrap_or(file)
        .display()
        .to_string();
    // Windows spells a full path `\\?\C:\...`; the plain form is what Explorer and the chat should show.
    let shown = shown.strip_prefix(r"\\?\").unwrap_or(&shown).to_string();
    Ok((format!("{} KB", text.len() / 1024), shown))
}

/// When a swinging cell shows in the mesh again: as its turn ends. The picture stays up a little longer
/// (`app::swings`), so the mesh is in before it goes; any sooner and the two would show at different angles.
fn swing_rests_at() -> Instant {
    Instant::now() + Duration::from_secs_f32(terrane_core::swing::secs())
}

/// Write the world's changed chunks. A failure goes to the app as `Msg::SaveFailed`, on every attempt. The app
/// decides what to show. Success after a failure goes as `Msg::SaveRecovered`, once. `failing` tracks which.
fn save_world(world: &mut World, tx: &mpsc::Sender<Msg>, failing: &mut bool) -> Result<(), String> {
    match world.flush() {
        Ok(_) => {
            if std::mem::take(failing) {
                let _ = tx.send(Msg::SaveRecovered);
            }
            Ok(())
        }
        Err(e) => {
            *failing = true;
            let text = e.to_string();
            let _ = tx.send(Msg::SaveFailed(text.clone()));
            Err(text)
        }
    }
}

/// The world map's colours, from the game's palette: blue-purple shade, sea, foam, and a three-band cloud.
pub(crate) const MAP_LOOK: terrane_core::map::Look = terrane_core::map::Look {
    shade: orvale_core::theme::DUSK,
    water: [60, 140, 190],
    deep: [34, 58, 112],
    foam: [236, 240, 238],
    cloud: [[0xF6, 0xF1, 0xF2], [0xE5, 0xE0, 0xEC], [0xCC, 0xC6, 0xDC]],
};

/// The world plan for `seed` with the game's spawn, as `start_world` builds it when it is given none. Built plans are
/// kept (the last few seeds), and one being built is waited for, not built a second time: opening a world used to
/// build its plan on the menu frame (about 200 ms), and `prefetch_plans` now builds them while the menu is up.
pub(crate) fn plan_for(seed: u64) -> Arc<terrane_core::plan::WorldPlan> {
    use std::sync::{Mutex, OnceLock};
    type Cell = Arc<OnceLock<Arc<terrane_core::plan::WorldPlan>>>;
    static PLANS: Mutex<Vec<(u64, Cell)>> = Mutex::new(Vec::new());
    let cell = {
        let mut plans = PLANS.lock().unwrap_or_else(|e| e.into_inner());
        match plans.iter().position(|(s, _)| *s == seed) {
            Some(i) => plans[i].1.clone(),
            None => {
                if plans.len() >= 4 {
                    plans.remove(0);
                }
                let cell: Cell = Arc::default();
                plans.push((seed, cell.clone()));
                cell
            }
        }
    };
    cell.get_or_init(|| {
        Arc::new(terrane_core::plan::WorldPlan::with_spawn(
            seed,
            &orvale_core::village::SPAWN,
        ))
    })
    .clone()
}

/// Builds the plans of these seeds one after another on a background thread, so opening one of them finds it ready.
pub(crate) fn prefetch_plans(seeds: Vec<u64>) {
    let _ = std::thread::Builder::new()
        .name("plan-prefetch".into())
        .spawn(move || {
            crate::thread_priority::lower_if_enabled();
            for s in seeds {
                let _ = plan_for(s);
            }
        });
}

/// Start the world thread for `seed`, and the map thread it feeds. Returns the world's channels and handle, and the
/// map's link. The map thread is saved and joined by the world thread when it quits.
pub(crate) fn start_world(
    seed: u64,
    view: (i32, u8),
    leaf: u8,
    plan: Option<Arc<terrane_core::plan::WorldPlan>>,
) -> (
    mpsc::Sender<Cmd>,
    mpsc::Receiver<Msg>,
    std::thread::JoinHandle<()>,
    crate::map::Link,
    Arc<AtomicUsize>,
) {
    start_world_in(seed, view, leaf, plan, None)
}

/// Starts the world thread for a dimension (`terrane_core::dimension::DimensionSpec`): its own seed, border and save
/// folder (under the main world's folder, so `seed` is the main world's), no character hall. `None` is the main world. A swap is the same path as a
/// seed switch (`stage_world` / `finish_switch`): the new thread streams on fresh channels, so no message of the old
/// world can reach it, and the old thread saves on its way out.
pub(crate) fn start_world_in(
    seed: u64,
    view: (i32, u8),
    leaf: u8,
    plan: Option<Arc<terrane_core::plan::WorldPlan>>,
    dim: Option<terrane_core::dimension::DimensionSpec>,
) -> (
    mpsc::Sender<Cmd>,
    mpsc::Receiver<Msg>,
    std::thread::JoinHandle<()>,
    crate::map::Link,
    Arc<AtomicUsize>,
) {
    // Placed plants are sprites you walk through: tell the engine which blocks they are before anything is meshed.
    // Once: the tables are global and never cleared, and filling them again cost 17 ms on each world open.
    static MARKED: std::sync::Once = std::sync::Once::new();
    MARKED.call_once(orvale_core::ground::mark_prop_blocks);
    let (to_world, world_rx) = mpsc::channel();
    let (world_tx, from_world) = mpsc::channel();
    let backlog = Arc::new(AtomicUsize::new(0));
    let world_backlog = backlog.clone();
    let (link, map_thread) = crate::map::start(
        Some(dim_dir(seed, dim.as_ref()).join("map")),
        crate::map::Palette {
            color: orvale_core::blocks::color,
            water: Block::Water as BlockId,
            look: MAP_LOOK,
        },
    );
    let feed = link.tx.clone();
    let thread = std::thread::Builder::new()
        .name("world".into())
        .spawn(move || {
            crate::thread_priority::lower_if_enabled();
            worker(
                seed,
                view,
                leaf,
                plan,
                dim,
                world_rx,
                world_tx,
                &feed,
                world_backlog,
            );
            // The map saves its tiles on the way out; wait for it, so a quit that joins this thread finds them saved.
            let _ = feed.send(crate::map::Feed::Quit);
            let _ = map_thread.join();
        })
        .expect("start world thread");
    (to_world, from_world, thread, link, backlog)
}

/// The world thread: follows the camera, meshes what comes into view, drops what leaves it.
/// `view` is (chunks each way per level, detail levels) from the settings file.
/// Blocks the camera must move before the view is selected again.
const CAMERA_STEP: i32 = 4;

/// Respawning blocks are on unless `TERRANE_RESPAWN=0` (an A/B switch for benches, not a player option).
fn respawn_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_RESPAWN").as_deref() != Ok("0"))
}

/// Where a world saves: the seed's folder, or a dimension's folder inside it.
fn dim_dir(seed: u64, dim: Option<&terrane_core::dimension::DimensionSpec>) -> std::path::PathBuf {
    let base = orvale_core::save::store::world_dir(crate::seed::saves_dir(), seed);
    match dim {
        Some(d) if !d.save_dir.is_empty() => base.join(&d.save_dir),
        _ => base,
    }
}

/// The world border (see `orvale_core::WORLD_HALF`), as the engine's square limit.
pub(crate) fn world_limit() -> terrane_core::bounds::Limit {
    terrane_core::bounds::Limit::square(orvale_core::WORLD_HALF)
}

/// Longest the shown ring bounds trail the newest ones before they are sent whole anyway. Staging (`lod::staged`) keeps
/// them back level by level while chunks load; this only bounds the memory of old chunks kept for them in a flight
/// the loader cannot keep up with.
const RINGS_WAIT: Duration = Duration::from_secs(6);
/// Sums over one 2 s window of the stream log (see `win` in `worker`).
#[derive(Default)]
struct StreamWindow {
    batches: u32,
    chunks: usize,
    prepare: f32,
    wait: f32,
    select: f32,
    selects: u32,
}

/// Whether a teleport builds the horizon coarse first (the default). PC A/B 10 Dec: same settle and near-ground times,
/// more horizon at 2 s. `TERRANE_TELEPORT_FILL=urgency` keeps the old order.
fn teleport_fill() -> bool {
    std::env::var("TERRANE_TELEPORT_FILL").as_deref() != Ok("urgency")
}

/// The first view of a world builds like the view after a teleport (`lod::teleport_order`): the ground around the
/// player, then the coarsest level to the finest, so the whole view is drawn coarse early and sharpens, instead of
/// growing outward ring by ring with the horizon empty until last. The coverage masks keep a coarse chunk drawn until
/// its finer ground is on screen, so nothing opens up. `TERRANE_SPAWN_FILL=near` keeps the old nearest-first order.
fn spawn_fill() -> bool {
    std::env::var("TERRANE_SPAWN_FILL").as_deref() != Ok("near")
}

/// A camera step of this many blocks in one message is a teleport (see `teleported`).
const TELEPORT_STEP: i32 = 96;

fn worker(
    seed: u64,
    mut view: (i32, u8),
    mut leaf: u8,
    plan: Option<Arc<terrane_core::plan::WorldPlan>>,
    dim: Option<terrane_core::dimension::DimensionSpec>,
    rx: mpsc::Receiver<Cmd>,
    tx: mpsc::Sender<Msg>,
    map: &mpsc::Sender<crate::map::Feed>,
    backlog: Arc<AtomicUsize>,
) {
    // Which world load this thread's `TERRANE_LOAD_LOG` marks belong to.
    let load_epoch = crate::load_log::epoch();
    // The block-art gallery (TERRANE_BLOCK_GALLERY, for captures) builds into a world with no saves, so it never
    // lands in a real save.
    let gallery = std::env::var_os("TERRANE_BLOCK_GALLERY").is_some();
    // The lantern lab (TERRANE_LANTERN_LAB) is the same kind of capture fixture: a platform with every lantern state.
    let lab = std::env::var_os("TERRANE_LANTERN_LAB").is_some();
    // The carpentry lab (TERRANE_CARPENTRY_LAB): a platform of fences and slabs, built the same way.
    let carpentry = std::env::var_os("TERRANE_CARPENTRY_LAB").is_some();
    // The terrain lab (TERRANE_TERRAIN_LAB): the five terrain blocks and their slabs on a platform (`block_art`).
    let terrain = std::env::var_os("TERRANE_TERRAIN_LAB").is_some();
    // The stone lab (TERRANE_STONE_LAB): every stone, sand and sandstone with its slab, stair and a wall run.
    let stone_lab = std::env::var_os("TERRANE_STONE_LAB").is_some();
    // The door lab (TERRANE_DOOR_LAB): all eight woods, a double door and an open door on a platform.
    let door_lab = std::env::var_os("TERRANE_DOOR_LAB").is_some();
    // The bed lab (TERRANE_BED_LAB): all sixteen beds, a wall of every wool and a bed in a small room.
    let bed_lab = std::env::var_os("TERRANE_BED_LAB").is_some();
    // The snow lab (TERRANE_SNOW_LAB): the seven snow layers and the snow block in a row, and layers on a leaf block, beside a
    // slab and on stacks (`orvale_core::snow_layers::lab_cells`).
    let snow_lab = std::env::var_os("TERRANE_SNOW_LAB").is_some();
    // The sapling lab (TERRANE_SAPLING_LAB): every sapling stage in rows, and each kind grown (`saplings::lab_cells`).
    let sapling_lab = std::env::var_os("TERRANE_SAPLING_LAB").is_some();
    // The pane lab (TERRANE_PANE_LAB): a stack, a row and a pane against a wall of stone (`panes::lab_cells`).
    let pane_lab = std::env::var_os("TERRANE_PANE_LAB").is_some();
    // The log lab (TERRANE_LOG_LAB): every log in its three placements (`orvale_core::logs::lab_cells`).
    let logs = std::env::var_os("TERRANE_LOG_LAB").is_some();
    // The stair lab (TERRANE_STAIR_LAB): every stair facing, half and corner, and a pitched roof (`stairs::lab_cells`).
    let stair_lab = std::env::var_os("TERRANE_STAIR_LAB").is_some();
    // The farm lab (TERRANE_FARM_LAB): wet and dry tilled rows beside a water channel (`orvale_core::farming::lab_cells`).
    let farm = std::env::var_os("TERRANE_FARM_LAB").is_some();
    // The table lab (TERRANE_TABLE_LAB): a row of enchanting tables and one to walk up to (`enchant_table::lab_cells`).
    let table_lab = std::env::var_os("TERRANE_TABLE_LAB").is_some();
    // The container lab (TERRANE_CONTAINER_LAB): furnaces out and lit and a row of chests (`container_lab`).
    let container_lab = std::env::var_os("TERRANE_CONTAINER_LAB").is_some();
    // The candle lab (TERRANE_CANDLE_LAB): every wax lit on a table, the stages, and a crowd of lit candles
    // (`orvale_core::candles::lab_cells`).
    let candle_lab = std::env::var_os("TERRANE_CANDLE_LAB").is_some();
    // The pressure plate lab (TERRANE_PLATE_LAB): every plate, and a doorway to walk through (`orvale_core::plates::lab_cells`).
    let plate_lab = std::env::var_os("TERRANE_PLATE_LAB").is_some();
    // The cake lab (TERRANE_CAKE_LAB): the carrot cake whole and with each slice eaten (`orvale_core::cake::lab_cells`).
    let cake_lab = std::env::var_os("TERRANE_CAKE_LAB").is_some();
    // The pot lab (TERRANE_POT_LAB): every flower pot, empty and potted (`orvale_core::flower_pots::lab_cells`).
    let pot_lab = std::env::var_os("TERRANE_POT_LAB").is_some();
    // The flower lab (TERRANE_FLOWER_LAB): every wild flower in clumps (`orvale_core::flower_models::lab_cells`).
    let flower_lab = std::env::var_os("TERRANE_FLOWER_LAB").is_some();
    // The garden lab (TERRANE_GARDEN_LAB): the Garden's blocks in a row, hedges, a bridge and soils (`orvale_core::garden_blocks::lab_cells`).
    let garden_lab = std::env::var_os("TERRANE_GARDEN_LAB").is_some();
    // The drop lab: the `hud_drops*` captures stand on a plate of their own (`orvale_core::drop_lab`), not on terrain.
    let drop_lab = orvale_core::drop_lab::wanted();
    let store = if gallery
        || drop_lab
        || candle_lab
        || garden_lab
        || cake_lab
        || pot_lab
        || flower_lab
        || lab
        || carpentry
        || door_lab
        || bed_lab
        || snow_lab
        || sapling_lab
        || table_lab
        || container_lab
        || logs
        || farm
        || terrain
        || stone_lab
        || stair_lab
        || pane_lab
    {
        None
    } else {
        RegionStore::open_with(dim_dir(seed, dim.as_ref()), orvale_core::ids::BLOCK_IDS).ok()
    };
    let budget = memory::budget();
    if budget.low_memory {
        eprintln!(
            "8 GB or less of memory: keeping {} MB of chunks in memory",
            budget.world_bytes >> 20
        );
    }
    // A dimension generates from its own seed; its saves still sit inside the main world's folder.
    let gen_seed = dim.as_ref().map_or(seed, |d| d.seed);
    // The designers' respawn rows for this world (empty for the main world).
    let respawn = orvale_core::thinway::respawn_table(dim.as_ref().map_or(0, |d| d.id));
    let authored = dim
        .as_ref()
        .and_then(|d| orvale_core::thinway::dimension_blocks(d.id));
    if let Some(d) = dim.as_ref() {
        crate::pool::log_mark(&format!(
            "dim: start {} seed {} limit {:?}",
            d.id, d.seed, d.limit
        ));
    }
    let mut world = World::with_plan(
        // A seed switch hands over the plan the window already built; a first start builds its own here.
        plan.unwrap_or_else(|| {
            std::sync::Arc::new(terrane_core::plan::WorldPlan::with_spawn(
                gen_seed,
                &orvale_core::village::SPAWN,
            ))
        }),
        // Same budget in every dimension (Nate, 17 Dec); a spec of 0 means "the main world's".
        dim.as_ref()
            .map(|d| d.budget)
            .filter(|&b| b > 0)
            .unwrap_or(budget.world_bytes),
        store,
    )
    .with_limit(
        dim.as_ref()
            .and_then(|d| d.limit)
            .unwrap_or_else(world_limit),
    )
    .with_zones(if dim.is_some() {
        Vec::new()
    } else {
        vec![orvale_core::character_hall::lazy_zone(Some(
            crate::seed::saves_dir(),
        ))]
    })
    // An authored dimension (its map from `thinway::dimension_blocks`) is cheap to build and changes with the map's
    // code, so it keeps no generation cache.
    .with_gen_cache(if authored.is_some() {
        None
    } else {
        GenCache::open_default(
            gen_seed,
            // The spawn content and the block table both key the cache: a changed table starts a new cache folder.
            &format!(
                "{}\0{}\0{}",
                terrane_core::content::SpawnContent::source(&orvale_core::village::SPAWN),
                orvale_core::ids::table_source(),
                orvale_core::carpentry::woods_source()
            ),
        )
    });
    if let Some(f) = authored {
        world = world.with_blocks(f);
    }
    world.inner_leaves = leaf >= 3;
    // Connected ground (terrane_core::blend), on by default; TERRANE_BLEND=0 turns it off.
    if crate::block_art::blend_enabled() {
        world.blend_rank = Some(std::sync::Arc::new(orvale_core::blocks::blend_ranks()));
    }
    eprintln!(
        "connected ground: {} (TERRANE_BLEND=0 turns it off), blend lab {}",
        if crate::block_art::blend_enabled() {
            "on"
        } else {
            "off"
        },
        if std::env::var_os("TERRANE_BLEND_LAB").is_some() {
            "on"
        } else {
            "off"
        }
    );
    if gallery {
        for ([x, y, z], id) in orvale_core::block_art::gallery_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if lab {
        for ([x, y, z], id) in orvale_core::models::lab_cells() {
            world.set_block(x, y, z, id);
        }
        // TERRANE_LANTERN_LAB=stress adds the light stress field beside it: hundreds of light sources at once.
        if std::env::var("TERRANE_LANTERN_LAB").as_deref() == Ok("stress") {
            for ([x, y, z], id) in orvale_core::models::stress_cells() {
                world.set_block(x, y, z, id);
            }
        }
    }
    if farm {
        for ([x, y, z], id) in orvale_core::farming::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    // The farm lab's wetness starts when the player first comes near it, so a capture can film the spread.
    let mut lab_wet_pending = farm;
    if logs {
        for ([x, y, z], id) in orvale_core::logs::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if std::env::var_os("TERRANE_BLEND_LAB").is_some() {
        for ([x, y, z], id) in orvale_core::blocks::blend_lab_cells() {
            world.set_block(x, y, z, id);
        }
        for ([x, y, z], id) in orvale_core::blocks::blend_audit_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if terrain {
        for ([x, y, z], id) in orvale_core::block_art::terrain_lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if stone_lab {
        for ([x, y, z], id) in orvale_core::block_art::stone_lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if stair_lab {
        for ([x, y, z], id) in orvale_core::stairs::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if pane_lab {
        for ([x, y, z], id) in orvale_core::panes::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if carpentry {
        let mode = std::env::var("TERRANE_CARPENTRY_LAB").unwrap_or_default();
        let cells = if mode == "stress" {
            orvale_core::carpentry::stress_cells()
        } else if mode == "woods" {
            orvale_core::carpentry::wood_showcase_cells(&[
                ("maple_log", "maple_plank", "maple_leaf"),
                ("cherry_log", "cherry_plank", "cherry_leaf"),
            ])
        } else {
            orvale_core::carpentry::lab_cells()
        };
        for ([x, y, z], id) in cells {
            world.set_block(x, y, z, id);
        }
    }
    if drop_lab {
        for ([x, y, z], id) in orvale_core::drop_lab::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if door_lab {
        for ([x, y, z], id) in orvale_core::doors::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if bed_lab {
        for ([x, y, z], id) in orvale_core::beds::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if snow_lab {
        for ([x, y, z], id) in orvale_core::snow_layers::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if sapling_lab {
        for ([x, y, z], id) in orvale_core::saplings::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if table_lab {
        for ([x, y, z], id) in orvale_core::enchant_table::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if container_lab {
        for ([x, y, z], id) in orvale_core::container_lab::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if candle_lab {
        for ([x, y, z], id) in orvale_core::candles::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if garden_lab {
        for ([x, y, z], id) in orvale_core::garden_blocks::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if cake_lab {
        for ([x, y, z], id) in orvale_core::cake::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if flower_lab {
        for ([x, y, z], id) in orvale_core::flower_models::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if pot_lab {
        for ([x, y, z], id) in orvale_core::flower_pots::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    if plate_lab {
        for ([x, y, z], id) in orvale_core::plates::lab_cells() {
            world.set_block(x, y, z, id);
        }
    }
    // Chunks are meshed on this many threads per batch now; each batch asks again, as play takes fewer (see `mesher`).
    let threads = mesher::threads();
    // One line at start, so a run shows which mesh thread count it used (the Worker threads setting, or the default).
    eprintln!(
        "mesh threads: {threads} (batch {})",
        mesher::batch_size(threads)
    );
    let mut cam = [0i32, 64, 0];
    let mut sent: HashSet<ChunkPos> = HashSet::new();
    let mut wanted: HashSet<ChunkPos> = HashSet::new(); // every chunk the current view draws
    let mut masks: HashMap<ChunkPos, [bool; 6]> = HashMap::new(); // faces each sent chunk was meshed with
                                                                  // Sent chunks that drew nothing (air, or ground buried under other ground). Only read together with `masks`, so an
                                                                  // entry left behind by a drop is harmless; it is trimmed when the build order is made (`blank_last`).
    let mut blank: HashSet<ChunkPos> = HashSet::new();
    let mut carded = crate::lazy_cards::Carded::default(); // finest chunks last built with leaf cards (`lazy_cards`)
    let mut queue: Vec<ChunkPos> = Vec::new();
    let mut stale: Vec<ChunkPos> = Vec::new(); // left the view, still on screen until their replacements are ready
    let mut queued: HashSet<ChunkPos> = HashSet::new(); // the same chunks as `queue`, for overlap tests
    let mut dirty = true;
    // `TERRANE_STREAM_LOG=1`: the wait from a chunk first being wanted to its batch starting, printed every 2 s.
    let stream_log = std::env::var_os("TERRANE_STREAM_LOG").is_some();
    let mut wanted_at: HashMap<ChunkPos, Instant> = HashMap::new();
    let mut lag_ms: Vec<(u8, f32, bool, bool)> = Vec::new(); // level, wait in ms, bare ground, remesh of a chunk on screen
    let mut lag_print = Instant::now();
    let mut near_marked = false;
    // `TERRANE_STREAM_LOG` timings of the 2 s window: batches started, chunks in them, seconds spent preparing batches
    // (`mesher::start`, serial on this thread), waiting for meshes (`send_batch`), and in the reselect.
    let mut win = StreamWindow::default();
    let mut sel_cam = [i32::MIN / 2; 3]; // the camera the current selection was made for
    let mut sel_lead = [0i32; 3]; // the ring lead (`Motion::lead`) the current selection was made with
                                  // Flowing water. Breaks and placements touch it; each pass spends `FLUID_BUDGET` cell checks (see below).
    let mut fluid = terrane_core::fluid::Fluid::new();
    // When the next wave of flowing water is due (`fluid::STEP_SECS` after the last one began).
    let mut fluid_at = Instant::now();
    // Capture aid: `TERRANE_CAPTURE_POUR=x,z[;x,z...]` sets a water source on the ground at each column a few seconds in,
    // as a bucket would (a bench for the poured-water look; unset in play).
    let mut capture_pour: Vec<[i32; 2]> = std::env::var("TERRANE_CAPTURE_POUR")
        .ok()
        .map(|v| {
            v.split(';')
                .filter_map(|c| {
                    let (x, z) = c.split_once(',')?;
                    Some([x.trim().parse().ok()?, z.trim().parse().ok()?])
                })
                .collect()
        })
        .unwrap_or_default();
    let started = Instant::now();
    // The world's clock for crops (game ticks since start). Checks run at each multiple of `SCAN_TICKS`, and
    // `grown_to` is the last one, so no period is counted twice and none is skipped.
    let clock = Instant::now();
    let mut grown_to =
        now_tick(clock) / orvale_core::crops::SCAN_TICKS * orvale_core::crops::SCAN_TICKS;
    let mut bushes_to = now_tick(clock) / orvale_core::cherry_bush::SCAN_TICKS
        * orvale_core::cherry_bush::SCAN_TICKS;
    let mut saplings_to = bushes_to;
    let mut fertilized: u64 = 0;
    // Tilled cells that are waiting to turn wet or dry, each at the time it does (see `schedule_wetness`).
    let mut wet_jobs: WetJobs = HashMap::new();
    let mut trampled: u64 = 0;
    // The pressure plates that are pressed now, and when the world began counting their hold (seconds).
    let mut plates = orvale_core::plates::Tracker::default();
    let plates_start = Instant::now();
    // The cells a script watches, each with the block last reported. Empty outside a script.
    let mut watched: Vec<([i32; 3], Option<BlockId>)> = Vec::new();
    let mut falls: u32 = 0;
    let mut hold = lod::Hold::default(); // keeps each ring still until the camera leaves its band
                                         // A second place whose full-detail ground is kept loaded (`Cmd::Preload`).
    let mut preload: Option<[i32; 3]> = None;
    // The view the preloaded ground is streamed with (the game's own view, not the scene's small one).
    let mut preload_view: (i32, u8) = (0, 0);
    // The ring footprints for the newest selection. Sent once that selection is fully on screen, so the
    // crossfade never switches while the old chunks it was drawn against are still the ones shown.
    let mut rings_due: Option<(Vec<lod::Bounds>, Instant)> = None;
    // The footprints the render side draws with now (empty until the first send). They trail `rings_due` while chunks
    // load, level by level (`lod::staged`).
    let mut rings_shown: Vec<lod::Bounds> = Vec::new();
    // Coverage masks on (the default, `pool::cover_on`): the ring bounds go out with each new selection, and a chunk that
    // left the view goes once the wanted chunks over its ground are sent (`ground_drawn`). Off: the old staging.
    let cover = crate::pool::cover_on();
    // The footprints of the newest selection, for `ground_drawn`.
    let mut sel_bounds: Vec<lod::Bounds> = Vec::new();
    // Chunks of the batch being meshed. They are no longer queued and not yet on screen.
    #[allow(unused_assignments)]
    let mut inflight_pos: Vec<ChunkPos> = Vec::new();
    // A single camera step this long is a teleport, not flight: at 300 blocks/s and 25 fps a step is 12 blocks.
    let mut teleported = false;
    let mut motion = Motion::default();
    let mut fill_after_jump = spawn_fill(); // after a teleport (and for the first view, `spawn_fill`): build the horizon coarse first (`lod::teleport_order`)
    let mut near_first = false; // `Cmd::NearFirst`, until the first view is on screen
    let mut on_screen = false; // the last pass left nothing queued, in flight or stale
    let mut holes: u32 = 0; // see `WorldStats::holes`
                            // False until the first view is fully on screen. Then the build order is coarse-first beyond `NEAR_BLOCKS`, so a
                            // fast flight fills the horizon ahead; before it, every chunk builds nearest-first so a new world grows outwards.
    let mut settled = false;
    let mut last_save = Instant::now();
    let mut last_stats = Instant::now();
    let mut ram = crate::ram::RamMeter::new();
    let mut failing = false; // the last save failed, so the app has been told
    let mut sync: Option<u64> = None;
    let mut aim: Option<Aim> = None;
    // The player's reach in blocks, from the last `Cmd::Reach` (the base until the app sends one).
    let mut reach = orvale_core::stats::Stat::Reach.base();
    let mut target: Option<Aimed> = None; // the block last reported to the UI
    let mut aim_moved = false; // the aim or the world changed, so the target must be found again
    let mut feet: Option<[f32; 3]> = None; // where the feet are, from the last `Cmd::Feet`
    let mut feet_blocks: Option<(BlockId, BlockId)> = None; // the blocks last reported for them
    let mut cactus_touch = false; // whether the body was last reported against a cactus
                                  // The batch being meshed on the pool. Its results are sent in the next step, after the next batch is prepared.
    let mut inflight: Option<mesher::Pending> = None;
    let mut last_pending: Option<f32> = None; // the last `Msg::Pending` sent
                                              // Cells held back from the mesh while a swing plays, and when each shows again (just before the swing ends, so the
                                              // fresh mesh is there as it rests).
    let mut held: Vec<(Instant, [i32; 3])> = Vec::new();
    // Sweep: logs still to come down, each with its due time and the drop it gives.
    let mut sweep_q: Vec<(Instant, [i32; 3], BlockId)> = Vec::new();
    // Logs that just came down, to check whether their tree is gone, and the leaves still to fall with it.
    let mut felled: Vec<[i32; 3]> = Vec::new();
    // Reap: joined ripe crops still to cut, each with its due time, in the order they fall.
    let mut reap_q: VecDeque<(Instant, [i32; 3])> = VecDeque::new();
    let mut leaf_q: Vec<(Instant, [i32; 3])> = Vec::new();
    loop {
        let first = if queue.is_empty()
            && !dirty
            && inflight.is_none()
            && fluid.in_wave() == 0
            && wet_jobs.is_empty()
            && held.is_empty()
            && sweep_q.is_empty()
            && reap_q.is_empty()
            && leaf_q.is_empty()
        {
            // Between two waves of flowing water, wake for the next one.
            let wait = if fluid.pending() > 0 {
                fluid_at
                    .saturating_duration_since(Instant::now())
                    .min(Duration::from_millis(100))
            } else {
                Duration::from_millis(100)
            };
            match rx.recv_timeout(wait) {
                Ok(c) => Some(c),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        } else {
            // Wetness is animated: a tile due in a few tens of milliseconds must not wait for the 100 ms receive.
            if queue.is_empty()
                && inflight.is_none()
                && (!wet_jobs.is_empty()
                    || !held.is_empty()
                    || !sweep_q.is_empty()
                    || !reap_q.is_empty()
                    || !leaf_q.is_empty())
            {
                std::thread::sleep(Duration::from_millis(4));
            }
            None
        };
        let mut cmds: Vec<Cmd> = first.into_iter().collect();
        cmds.extend(rx.try_iter());
        // A light source placed, broken or lit last pass: the chunks within its reach mesh again with the new light.
        if take_relight(&mut sent) {
            dirty = true;
        }
        // Spend a slice of the flowing-water work, a wave every `fluid::STEP_SECS`, so water creeps out a block at a
        // time. Each changed block re-meshes its chunks; water that lands after a drop splashes.
        if !capture_pour.is_empty() && started.elapsed() > Duration::from_secs(6) {
            for [x, z] in std::mem::take(&mut capture_pour) {
                let mut y = 200;
                while y > 1 && world.get_block(x, y - 1, z) == AIR {
                    y -= 1;
                }
                let at = [x, y, z];
                world.set_block(x, y, z, terrane_core::block::Block::Water as BlockId);
                fluid.touch(at);
                remesh(&mut sent, at);
                dirty = true;
            }
        }
        if fluid.in_wave() == 0 && Instant::now() >= fluid_at && fluid.advance() {
            fluid_at = Instant::now() + Duration::from_secs_f32(terrane_core::fluid::STEP_SECS);
        }
        let fluid_cells = if fluid.in_wave() > 0 {
            fluid.step(&mut world, FLUID_BUDGET);
            fluid.take_changed()
        } else {
            Vec::new()
        };
        let fluid_changed = !fluid_cells.is_empty();
        for &c in &fluid_cells {
            schedule_wetness(&mut world, &mut wet_jobs, c, clock);
            if let Some(fell) = landed_after_fall(&mut world, c) {
                let _ = tx.send(Msg::Splash(c, fell));
            }
        }
        if fluid_changed {
            dirty = true;
        }
        for (cell, last) in &mut watched {
            let id = world.get_block(cell[0], cell[1], cell[2]);
            if *last != Some(id) {
                *last = Some(id);
                let _ = tx.send(Msg::Watched(*cell, id));
            }
        }
        // Swinging cells whose turn is nearly over show in the mesh again.
        if !held.is_empty() {
            let now = Instant::now();
            let due: Vec<[i32; 3]> = held
                .iter()
                .filter(|(at, _)| *at <= now)
                .map(|&(_, c)| c)
                .collect();
            if !due.is_empty() {
                held.retain(|(at, _)| *at > now);
                orvale_core::door_edits::release(&mut |c| remesh(&mut sent, c), &due);
                dirty = true;
            }
        }
        // Swept logs whose beat has come fall now: each is broken as a log of its own (a drop, a sound, debris).
        if !sweep_q.is_empty() {
            let now = Instant::now();
            let due: Vec<_> = sweep_q
                .iter()
                .filter(|(at, _, _)| *at <= now)
                .copied()
                .collect();
            sweep_q.retain(|(at, _, _)| *at > now);
            for (_, at, block) in due {
                let was = world.get_block(at[0], at[1], at[2]);
                let log = terrane_core::block::is_tree(terrane_core::block::unvariant(was))
                    && !terrane_core::block::is_leaf(was);
                if !log {
                    continue;
                }
                let edited = world.is_edited(at[0], at[1], at[2]);
                world.set_block(at[0], at[1], at[2], AIR);
                if !respawn.is_empty() && !edited {
                    let below = world.get_block(at[0], at[1] - 1, at[2]);
                    if let Some(s) = orvale_core::garden_rules::regrow_sapling(was, below) {
                        world.set_block(at[0], at[1], at[2], s);
                    }
                }
                remesh(&mut sent, at);
                fluid.touch(at);
                dirty = true;
                aim_moved = true;
                let _ = tx.send(Msg::Broke(block, at));
                felled.push(at);
            }
        }
        // Reaped crops whose ring has come are cut now, each as a break of its own (the app gives it the same drops,
        // Fortune, XP and replanting). A pass takes at most `REAP_PER_PASS`, so a huge Reap cannot flood a frame.
        for _ in 0..REAP_PER_PASS {
            let Some(&(at, cell)) = reap_q.front() else {
                break;
            };
            if at > Instant::now() {
                break;
            }
            reap_q.pop_front();
            // It may have changed since the search (trampled, or another break got there first).
            if !ripe_crop(world.get_block(cell[0], cell[1], cell[2])) {
                continue;
            }
            let Some((block, cell)) = take_cell(&mut world, &mut sent, cell, &respawn) else {
                continue;
            };
            fluid.touch(cell);
            dirty = true;
            aim_moved = true;
            let _ = tx.send(Msg::Broke(block, cell));
        }
        // Once the swept logs are down, a tree with no log left lets go of its leaves (each a beat after the last,
        // outward from the last log).
        if sweep_q.is_empty() && !felled.is_empty() {
            let now = Instant::now();
            for from in std::mem::take(&mut felled) {
                for (at, dist) in orphan_leaves(&mut world, from) {
                    let h = (at[0] as u32).wrapping_mul(2654435761)
                        ^ (at[2] as u32).wrapping_mul(40503);
                    let ms = LEAF_BEAT_MS * dist as u64 + (h >> 7) as u64 % 30;
                    leaf_q.push((now + Duration::from_millis(ms), at));
                }
            }
        }
        // Leaves whose beat has come fall now.
        if !leaf_q.is_empty() {
            let now = Instant::now();
            let due: Vec<_> = leaf_q
                .iter()
                .filter(|(at, _)| *at <= now)
                .copied()
                .collect();
            leaf_q.retain(|(at, _)| *at > now);
            for (_, at) in due {
                let was = world.get_block(at[0], at[1], at[2]);
                if !terrane_core::block::is_leaf(terrane_core::block::unvariant(was)) {
                    continue;
                }
                world.set_block(at[0], at[1], at[2], AIR);
                remesh(&mut sent, at);
                dirty = true;
                aim_moved = true;
                let _ = tx.send(Msg::LeafFell(was, at));
            }
        }
        // Tilled cells whose wetness is due now turn over, one at a time (see `schedule_wetness`).
        if apply_wetness(&mut world, &mut sent, &mut wet_jobs, Instant::now()) {
            dirty = true;
        }
        let scan_at =
            now_tick(clock) / orvale_core::crops::SCAN_TICKS * orvale_core::crops::SCAN_TICKS;
        if scan_at > grown_to {
            let from = grown_to;
            grown_to = scan_at;
            if grow_crops(&mut world, &mut sent, from, scan_at) {
                dirty = true;
            }
        }
        // Cherry bushes are looked at less often (they take minutes a stage).
        let bush_at = now_tick(clock) / orvale_core::cherry_bush::SCAN_TICKS
            * orvale_core::cherry_bush::SCAN_TICKS;
        if bush_at > bushes_to {
            let from = bushes_to;
            bushes_to = bush_at;
            if grow_bushes(&mut world, &mut sent, cam, from, bush_at) {
                dirty = true;
            }
            if regrow_fruit(&mut world, &mut sent, cam, from, bush_at) {
                dirty = true;
            }
        }
        if bush_at > saplings_to {
            let from = saplings_to;
            saplings_to = bush_at;
            if grow_saplings(&mut world, &mut sent, cam, from, bush_at) {
                dirty = true;
            }
        }
        // A command can change the world, and the batch in flight was prepared before it: send that batch first.
        if !cmds.is_empty() || fluid_changed {
            if let Some(cur) = inflight.take() {
                if !send_batch(
                    cur,
                    &wanted,
                    &mut sent,
                    &mut masks,
                    &mut blank,
                    &mut carded,
                    &tx,
                    &backlog,
                ) {
                    return;
                }
                inflight_pos.clear();
            }
        }
        // Only now mark the water's chunks for meshing: the batch just sent was meshed before this change, and sending
        // it marks its chunks as sent. Marked before it, a chunk in that batch kept its old water for good (a poured
        // source that never showed its flow).
        for &c in &fluid_cells {
            remesh(&mut sent, c);
        }
        for c in cmds {
            match c {
                Cmd::NearFirst => near_first = true,
                Cmd::Camera(p) => {
                    if (0..3).any(|a| (p[a] - cam[a]).abs() >= TELEPORT_STEP) {
                        teleported = true;
                        motion = Motion::default();
                    } else {
                        motion.saw(p);
                    }
                    cam = p;
                    if lab_wet_pending {
                        let [bx, _, bz] = orvale_core::farming::LAB_BASE;
                        if (p[0] - bx).abs() <= 24 && (p[2] - bz).abs() <= 24 {
                            lab_wet_pending = false;
                            let water = orvale_core::farming::lab_water();
                            schedule_wetness(&mut world, &mut wet_jobs, water, clock);
                        }
                    }
                    // The selection only changes after the camera has moved a few blocks (`Hold` keeps each ring
                    // for half a chunk), so smaller moves skip the whole reselect.
                    let moved = (0..3).map(|a| (p[a] - sel_cam[a]).abs()).max().unwrap_or(0);
                    if moved >= CAMERA_STEP {
                        dirty = true;
                    }
                }
                Cmd::Sync(id) => sync = Some(id),
                Cmd::View(v) => {
                    view = v;
                    dirty = true;
                }
                Cmd::Preload(p, v) => {
                    if p != preload || v != preload_view {
                        preload = p;
                        preload_view = v;
                        dirty = true;
                    }
                }
                Cmd::SaveStructure(name, extras) => {
                    let _ = tx.send(Msg::Structure(save_structure(&mut world, &name, &extras)));
                }
                Cmd::ZonesOnly(on) => {
                    world.gen.set_only_zones(on);
                    dirty = true;
                }
                Cmd::Leaf(q) if q == leaf => {}
                Cmd::Leaf(q) => {
                    // Every chunk is drawn again with the new leaf quality.
                    leaf = q;
                    world.inner_leaves = q >= 3;
                    sent.clear();
                    masks.clear();
                    dirty = true;
                }
                Cmd::Save(reply) => {
                    let _ = map.send(crate::map::Feed::Save);
                    let _ = reply.send(save_world(&mut world, &tx, &mut failing));
                }
                Cmd::Quit => {
                    // Let go of every pressed plate, so the world is not saved with one stuck down and its door open.
                    plates.step(
                        f32::MAX,
                        &[],
                        &mut orvale_core::plates::Live {
                            world: &mut world,
                            remesh: &mut |c| remesh(&mut sent, c),
                        },
                    );
                    // Nothing draws these turns: let the mesh show the cells again, here and in the next world.
                    let mut cells = orvale_core::door_edits::take_held();
                    cells.extend(held.iter().map(|&(_, c)| c));
                    orvale_core::door_edits::release(&mut |_| {}, &cells);
                    orvale_core::door_edits::take_swings(&mut world);
                    let _ = save_world(&mut world, &tx, &mut failing);
                    crate::retire::let_go(world);
                    return;
                }
                Cmd::Reach(r) => {
                    if r != reach {
                        reach = r;
                        aim_moved = true;
                    }
                }
                Cmd::Break {
                    eye,
                    dir,
                    expect,
                    sweep,
                    reap,
                } => {
                    if let Some((block, cell)) =
                        break_block(&mut world, &mut sent, eye, dir, expect, reach, &respawn)
                    {
                        fluid.touch(cell);
                        schedule_wetness(&mut world, &mut wet_jobs, cell, clock);
                        dirty = true;
                        aim_moved = true;
                        // Where the block is still as generated after a break it grew back (the Garden); one that
                        // is no resource gives nothing.
                        let barren = !respawn.is_empty()
                            && !world.is_edited(cell[0], cell[1], cell[2])
                            && !orvale_core::garden_rules::gives_when_regrown(block);
                        let _ = tx.send(if barren {
                            Msg::Barren(block, cell)
                        } else {
                            Msg::Broke(block, cell)
                        });
                        // Sweep: the logs touching a broken log come down with it, up to the player's Sweep.
                        let log = terrane_core::block::is_tree(block)
                            && !terrane_core::block::is_leaf(block);
                        if log {
                            felled.push(cell);
                        }
                        let now = Instant::now();
                        if ripe_crop(block) {
                            let extra = orvale_core::reaping::extra_crops(reap, fresh_roll(cell));
                            for (at, ring) in orvale_core::reaping::spread(cell, extra, |c| {
                                !reap_q.iter().any(|&(_, q)| q == c)
                                    && ripe_crop(world.get_block(c[0], c[1], c[2]))
                            }) {
                                let due = now + Duration::from_millis(REAP_BEAT_MS * ring as u64);
                                reap_q.push_back((due, at));
                            }
                            // A new harvest may start before the last has finished: keep the queue in due order.
                            reap_q.make_contiguous().sort_by_key(|&(due, _)| due);
                        }
                        for (i, at) in sweep_logs(&mut world, cell, if log { sweep } else { 1.0 })
                            .into_iter()
                            .enumerate()
                        {
                            // Outward from the hit log, nearest first, a beat apart.
                            let due = now + Duration::from_millis(SWEEP_BEAT_MS * (i as u64 + 1));
                            sweep_q.push((due, at, block));
                        }
                        // What leaned on the broken block falls with it, and drops like a break of its own.
                        for (fell, at) in drop_unsupported(&mut world, &mut sent, cell) {
                            fluid.touch(at);
                            let _ = tx.send(Msg::Broke(fell, at));
                        }
                    }
                }
                Cmd::Recolour { cell, colour } => {
                    // A banner's cloth colour changed in its menu: both cells take the new colour, same state.
                    let here = world.get_block(cell[0], cell[1], cell[2]);
                    if let Some(to) =
                        orvale_core::banners::recoloured(here, colour).filter(|&t| t != here)
                    {
                        let other = banner_partner(&mut world, cell);
                        for c in std::iter::once(cell).chain(other) {
                            world.set_block(c[0], c[1], c[2], to);
                            remesh(&mut sent, c);
                        }
                        dirty = true;
                        aim_moved = true;
                    }
                }
                Cmd::SetBlock { cell, busy } => {
                    let here = world.get_block(cell[0], cell[1], cell[2]);
                    if let Some(to) =
                        orvale_core::containers::Kind::busy_block(here, busy).filter(|&t| t != here)
                    {
                        world.set_block(cell[0], cell[1], cell[2], to);
                        remesh(&mut sent, cell);
                        dirty = true;
                        aim_moved = true;
                    }
                }
                Cmd::Place {
                    eye,
                    dir,
                    block,
                    slot,
                    sneak,
                } => {
                    let placed =
                        place_block_with(&mut world, &mut sent, eye, dir, block, reach, sneak);
                    if place_log() {
                        eprintln!("place: block {block} eye {eye:?} dir {dir:?} -> {placed:?}");
                    }
                    if let Some(cell) = placed {
                        fluid.touch(cell);
                        schedule_wetness(&mut world, &mut wet_jobs, cell, clock);
                        dirty = true;
                        aim_moved = true;
                        let _ = tx.send(Msg::Placed(block, cell, slot));
                        if orvale_core::signs::is_sign(block) {
                            let at = world.get_block(cell[0], cell[1], cell[2]);
                            let _ = tx.send(Msg::SignPlaced(at, cell));
                        }
                        if orvale_core::banners::is_banner(block) {
                            let at = world.get_block(cell[0], cell[1], cell[2]);
                            let _ = tx.send(Msg::BannerPlaced(at, cell));
                        }
                    }
                }
                Cmd::Use {
                    eye,
                    dir,
                    kind,
                    slot,
                } => {
                    if kind == UseKind::Rest {
                        let hit =
                            ray::cast(&mut world, eye, dir, reach).filter(|h| h.normal != [0; 3]);
                        if let Some(rest) =
                            hit.and_then(|h| orvale_core::bed_edits::rest_at(&mut world, h.block))
                        {
                            let _ = tx.send(Msg::Rest(rest));
                        }
                        continue;
                    }
                    fertilized += 1;
                    let uses = Uses {
                        tick: now_tick(clock),
                        nonce: fertilized,
                    };
                    if let Some(cell) = use_on(&mut world, &mut sent, eye, dir, kind, uses, reach) {
                        fluid.touch(cell);
                        schedule_wetness(&mut world, &mut wet_jobs, cell, clock);
                        dirty = true;
                        aim_moved = true;
                        if kind == UseKind::Door {
                            let swings = orvale_core::door_edits::take_swings(&mut world);
                            let at = swing_rests_at();
                            for c in orvale_core::door_edits::take_held() {
                                held.retain(|(_, h)| *h != c);
                                held.push((at, c));
                            }
                            if !swings.is_empty() {
                                let _ = tx.send(Msg::Swung(swings));
                            }
                        }
                        // A slice off a cake starts its meal in the app.
                        if ATE.with(|a| a.take()) {
                            if let Some(food) = ATE_FOOD.with(|a| a.take()) {
                                let _ = tx.send(Msg::Ate(food));
                            }
                        }
                        // A picked cherry bush gives what it carried, the same way a break of it would.
                        if let Some((was, at)) = PICKED.with(|p| p.take()) {
                            let _ = tx.send(Msg::Broke(was, at));
                        }
                        if kind == UseKind::Door {
                            let id = world.get_block(cell[0], cell[1], cell[2]);
                            if let Some((_, t)) = orvale_core::trapdoors::trapdoor_of(id) {
                                let _ = tx.send(Msg::Flap(t.open, cell));
                            }
                        }
                        let _ = tx.send(Msg::Used(kind, cell, slot));
                    }
                }
                Cmd::Reap { id, cell } => {
                    let [x, y, z] = cell;
                    let at = [x, y + 1, z];
                    let block_here = world.get_block(at[0], at[1], at[2]);
                    let id_cut = block_here;
                    // TERRANE_GROWER_RIPE=1 (capture aid): any stage is cut, so a run shows the harvest at once.
                    let any_stage = std::env::var("TERRANE_GROWER_RIPE").as_deref() == Ok("1");
                    let ripe = orvale_core::farming::crop_of(block_here)
                        .is_some_and(|(_, stage)| any_stage || stage >= orvale_core::crops::RIPE);
                    if let Some(seedling) =
                        orvale_core::farming::crop_at_stage(block_here, 0).filter(|_| ripe)
                    {
                        world.set_block(at[0], at[1], at[2], seedling);
                        remesh(&mut sent, at);
                        dirty = true;
                        // The cut crop goes back so the app can roll its normal loot for the villager.
                        let _ = tx.send(Msg::Reaped(id, id_cut, at));
                    }
                }
                Cmd::Sow(cell, index) => {
                    let [x, y, z] = cell;
                    let crop = orvale_core::crops::Crop::ALL.get(usize::from(index));
                    let open = world.get_block(x, y, z) == AIR
                        && orvale_core::farming::is_tilled(world.get_block(x, y - 1, z));
                    let sprout = crop.and_then(|c| orvale_core::farming::crop_block(*c, 0));
                    if let (true, Some(sprout)) = (open, sprout) {
                        world.set_block(x, y, z, sprout);
                        remesh(&mut sent, cell);
                        dirty = true;
                        let _ = tx.send(Msg::Sown(index));
                    }
                }
                Cmd::Till(cell) => {
                    let [x, y, z] = cell;
                    let ground = world.get_block(x, y - 1, z);
                    let tillable = orvale_core::farming::is_tilled(ground)
                        || orvale_core::blocks::def(ground)
                            .is_some_and(|d| orvale_core::farming::tillable(d.name));
                    // The crop of the gap's own row: rows can alternate crops, so the neighbours along one axis that
                    // agree decide (`farming::resow_crop`); a gap needs two crops beside it.
                    let sides = [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(dx, dz)| {
                        orvale_core::farming::crop_of(world.get_block(x + dx, y, z + dz))
                            .map(|(crop, _)| crop)
                    });
                    let own_row = orvale_core::farming::resow_crop(sides);
                    let wet = orvale_core::farming::hydrated_by([x, y - 1, z], |c| {
                        world.get_block(c[0], c[1], c[2])
                    });
                    if let (true, true, Some(crop)) =
                        (tillable && world.get_block(x, y, z) == AIR, wet, own_row)
                    {
                        if let Some(sprout) = orvale_core::farming::crop_block(crop, 0) {
                            world.set_block(x, y - 1, z, orvale_core::farming::tilled_for(true));
                            world.set_block(x, y, z, sprout);
                            remesh(&mut sent, [x, y - 1, z]);
                            remesh(&mut sent, cell);
                            dirty = true;
                        }
                    }
                }
                Cmd::Feed(cell) => {
                    let [x, y, z] = cell;
                    let here = world.get_block(x, y, z);
                    if let Some(stage) = orvale_core::farming::crop_stage(here) {
                        let (new, moved) = orvale_core::crops::fertilize(
                            stage,
                            cell,
                            now_tick(clock),
                            u64::from(x as u32) ^ u64::from(z as u32).rotate_left(20),
                        );
                        if let Some(id) =
                            orvale_core::farming::crop_at_stage(here, new).filter(|_| moved > 0)
                        {
                            world.set_block(x, y, z, id);
                            remesh(&mut sent, cell);
                            dirty = true;
                        }
                    }
                }
                Cmd::SwingDoor(cell) => {
                    let here = world.get_block(cell[0], cell[1], cell[2]);
                    let turned = if orvale_core::fence_gates::is_gate(here) {
                        orvale_core::fence_gates::toggle(
                            &mut world,
                            &mut |c| remesh(&mut sent, c),
                            cell,
                            None,
                        )
                    } else if orvale_core::doors::is_door(here) {
                        orvale_core::door_edits::toggle(
                            &mut world,
                            &mut |c| remesh(&mut sent, c),
                            cell,
                        )
                    } else {
                        continue;
                    };
                    if turned.is_some() {
                        dirty = true;
                        aim_moved = true;
                        let swings = orvale_core::door_edits::take_swings(&mut world);
                        let at = swing_rests_at();
                        for c in orvale_core::door_edits::take_held() {
                            held.retain(|(_, h)| *h != c);
                            held.push((at, c));
                        }
                        if !swings.is_empty() {
                            let _ = tx.send(Msg::Swung(swings));
                        }
                    }
                }
                Cmd::Watch(cell) => watched.push((cell, None)),
                Cmd::Steppers(who) => {
                    // Nothing stands anywhere and nothing is pressed: nothing to read.
                    if who.is_empty() && plates.is_empty() {
                        continue;
                    }
                    let mut touched = Vec::new();
                    let changed = plates.step(
                        plates_start.elapsed().as_secs_f32(),
                        &who,
                        &mut orvale_core::plates::Live {
                            world: &mut world,
                            remesh: &mut |c| {
                                touched.push(c);
                                remesh(&mut sent, c)
                            },
                        },
                    );
                    if changed {
                        // The plates among the changed cells say whether they sank or rose, for their click.
                        touched.sort_unstable();
                        touched.dedup();
                        for c in touched {
                            let id = world.get_block(c[0], c[1], c[2]);
                            if let Some((_, pressed)) = orvale_core::plates::plate_of(id) {
                                let _ = tx.send(Msg::Plate(pressed, c));
                            }
                        }
                        dirty = true;
                        aim_moved = true;
                        // The doors a plate swung turn like a used one: their pictures, and the cells held back.
                        let swings = orvale_core::door_edits::take_swings(&mut world);
                        let at = swing_rests_at();
                        for c in orvale_core::door_edits::take_held() {
                            held.retain(|(_, h)| *h != c);
                            held.push((at, c));
                        }
                        if !swings.is_empty() {
                            let _ = tx.send(Msg::Swung(swings));
                        }
                    }
                }
                Cmd::Trample { cell, chance } => {
                    trampled += 1;
                    if trample(&mut world, &mut sent, cell, chance, trampled) {
                        dirty = true;
                        aim_moved = true;
                    }
                }
                Cmd::Snowfall {
                    eye,
                    snow,
                    cold,
                    local,
                    seed,
                } => {
                    if snowfall(&mut world, &mut sent, eye, snow, cold, local, seed) {
                        dirty = true;
                        aim_moved = true;
                    }
                }
                Cmd::Aim(a) => {
                    aim = a;
                    aim_moved = true;
                }
                Cmd::Feet(f) => feet = Some(f),
                Cmd::Fall(eye, yaw) => {
                    falls = falls.wrapping_add(1);
                    let mut drops = Vec::new();
                    let mut tally = orvale_core::leaf_fall::Tally::default();
                    orvale_core::leaf_fall::sample_tallied(
                        |x, y, z| world.get_block(x, y, z),
                        eye,
                        yaw,
                        falls,
                        &mut drops,
                        &mut tally,
                    );
                    // `TERRANE_LEAF_FALL_GRID=1`: once, print the block names in an x-y slice through the eye (a map of where
                    // canopy is), for finding the drop search's blind spots. L leaves, g grass, d dirt, W wood, # other solid,
                    // . air.
                    if falls == 1 && std::env::var("TERRANE_LEAF_FALL_GRID").is_ok() {
                        let (ex, ey, ez) = (
                            eye[0].floor() as i32,
                            eye[1].floor() as i32,
                            eye[2].floor() as i32,
                        );
                        for y in ((ey - 4)..=(ey + 20)).rev() {
                            let mut row = String::new();
                            for x in (ex - 10)..=(ex + 10) {
                                let id = world.get_block(x, y, ez);
                                let name = orvale_core::blocks::def(id).map_or("?", |d| d.name);
                                row.push(match name {
                                    "air" => '.',
                                    n if n.contains("leaf") => 'L',
                                    n if n.contains("grass") => 'g',
                                    n if n.contains("dirt") => 'd',
                                    n if n.contains("log") || n.contains("wood") => 'W',
                                    _ => '#',
                                });
                            }
                            eprintln!("grid y{:>4} {}", y, row);
                        }
                    }
                    if std::env::var("TERRANE_LEAF_FALL_LOG").is_ok() && falls % 8 == 0 {
                        eprintln!(
                            "leaf sample eye {:.1} {:.1} {:.1}: {:?}",
                            eye[0], eye[1], eye[2], tally
                        );
                    }
                    if !drops.is_empty() && tx.send(Msg::Drops(drops)).is_err() {
                        return;
                    }
                }
                Cmd::Ripe(eye, yaw) => {
                    falls = falls.wrapping_add(1);
                    let mut spots = Vec::new();
                    orvale_core::crop_fx::sample(
                        |x, y, z| world.get_block(x, y, z),
                        eye,
                        yaw,
                        falls,
                        &mut spots,
                    );
                    if !spots.is_empty() && tx.send(Msg::Ripe(spots)).is_err() {
                        return;
                    }
                }
                Cmd::Listen(eye) => {
                    let found = orvale_core::sound::scan(|x, y, z| world.get_block(x, y, z), eye);
                    if tx.send(Msg::Surround(found)).is_err() {
                        return;
                    }
                }
            }
        }
        if let Some(f) = feet.take() {
            let (x, z) = (f[0].floor() as i32, f[2].floor() as i32);
            let now = (
                world.get_block(x, (f[1] - 0.05).floor() as i32, z),
                world.get_block(x, (f[1] + 0.05).floor() as i32, z),
            );
            if feet_blocks != Some(now) {
                feet_blocks = Some(now);
                if tx.send(Msg::Feet(now.0, now.1)).is_err() {
                    return;
                }
            }
            let touch = orvale_core::cactus::touching(f, &mut |x, y, z| world.get_block(x, y, z));
            if touch != cactus_touch {
                cactus_touch = touch;
                if tx.send(Msg::Cactus(touch)).is_err() {
                    return;
                }
            }
        }
        if aim_moved {
            aim_moved = false;
            let now = aim.and_then(|(eye, dir)| {
                aim_target(&mut world, eye, dir, reach).map(|(cell, id)| Aimed {
                    block: cell,
                    id,
                    name: aim_name(id),
                    swings: orvale_core::doors::is_door(id)
                        || orvale_core::fence_gates::is_gate(id)
                        || orvale_core::trapdoors::is_trapdoor(id)
                        || orvale_core::cherry_bush::has_fruit(id)
                        || orvale_core::orchard::is_fruiting(id)
                        || orvale_core::cake::is_cake(id),
                    rests: orvale_core::beds::is_bed(id),
                    snuffs: orvale_core::candles::is_lit(id),
                    other: if orvale_core::doors::is_door(id) {
                        orvale_core::door_edits::partner_of(&mut world, cell)
                    } else if orvale_core::beds::is_bed(id) {
                        orvale_core::bed_edits::partner_of(&mut world, cell)
                    } else if orvale_core::banners::is_banner(id) {
                        banner_partner(&mut world, cell)
                    } else {
                        None
                    },
                    around: aim_around(&mut world, cell, id),
                })
            });
            if now != target {
                target = now;
                if tx.send(Msg::Target(now)).is_err() {
                    return;
                }
            }
        }
        // Save edits every 30 seconds, not only on quit, so a crash loses at most that much. A failed save is the
        // retry too: the changes are still in memory, and the next attempt writes them.
        // The debug overlay's numbers from the world: memory, the mesh queue and the biome under the eye.
        if last_stats.elapsed() >= Duration::from_millis(250) {
            last_stats = Instant::now();
            // An empty snapshot only carries the generator, so the stats never copy the loaded chunks.
            let column = world.shared_for(&[]).gen().columns(
                0,
                cam[0].div_euclid(CS_I),
                cam[2].div_euclid(CS_I),
            );
            let (lx, lz) = (
                cam[0].rem_euclid(CS_I) as usize,
                cam[2].rem_euclid(CS_I) as usize,
            );
            let stats = WorldStats {
                memory: world.memory(),
                queued: queue.len(),
                biome: column.get(lz * terrane_core::CS + lx).map(|c| c.biome),
                ram: ram.read(),
                chunks: world.loaded(),
                caches: world.shared_for(&[]).gen().cache_counts(),
                on_screen,
                holes,
            };
            if tx.send(Msg::Stats(stats)).is_err() {
                return;
            }
        }
        for note in world.take_save_notes() {
            let _ = tx.send(Msg::SaveNote(note));
        }
        if last_save.elapsed() >= Duration::from_secs(30) {
            last_save = Instant::now();
            let _ = save_world(&mut world, &tx, &mut failing);
        }
        // The lead changes without a camera move when the flight slows or stops: reselect, or the rings would stay
        // ahead of a camera standing still.
        let lead = motion.lead();
        if lead == [0; 3] && sel_lead != [0; 3] {
            // The descent ended: centre the rings on the camera again. `Hold` alone would keep the coarse rings where
            // the lead left them (up to a ring step off), and the ground behind would stay a level coarser.
            hold.recenter();
            dirty = true;
        } else if (0..3).any(|a| (lead[a] - sel_lead[a]).abs() >= CAMERA_STEP) {
            dirty = true;
        }
        if dirty {
            let select_t = Instant::now();
            dirty = false;
            sel_cam = cam;
            sel_lead = lead;
            // Past the world border nothing is wanted: no chunk is queued, generated or meshed there.
            let limit = world_limit();
            // In a fast descent the rings centre a little below the camera (`Motion::lead`), so the ground it dives
            // towards is wanted, and built, before it arrives.
            let mut selection: Vec<ChunkPos> = hold
                .select(
                    (cam[0] + lead[0], cam[1] + lead[1], cam[2] + lead[2]),
                    view.0,
                    view.1,
                )
                .into_iter()
                .filter(|p| limit.contains_chunk(*p))
                .collect();
            if let Some(p) = preload {
                // The finest ring round the preload point, on top of the camera's own: the camera's chunks come
                // first in the build order (they are nearer), and these stay once built.
                let have: std::collections::HashSet<ChunkPos> = selection.iter().copied().collect();
                selection.extend(
                    lod::select((p[0], p[1], p[2]), preload_view.0, preload_view.1)
                        .into_iter()
                        .filter(|c| limit.contains_chunk(*c) && !have.contains(c)),
                );
            }
            let bounds = hold.bounds(view.0);
            sel_bounds = bounds.clone();
            // A jump: the new finest ring barely meets the one on screen. Nothing on screen stands for the new ground,
            // so the old chunks leave at once and the new ring's bounds go out now. Waiting would draw the old
            // chunks against bounds that no longer describe them (coarse meshes beside the player, a dither ghost).
            // Only a teleport counts. Fast flight also leaves the shown footprint far behind, but the old chunks still
            // stand for the ground ahead, and dropping them early left holes the size of the finest ring.
            let jumped = teleported
                && match (rings_shown.first(), bounds.first()) {
                    (Some(old), Some(new)) => lod::overlap_fraction(old, new) < 0.25,
                    _ => false,
                };
            teleported = false;
            rings_due = match rings_due.take() {
                Some((_, since)) => Some((bounds.clone(), since)),
                None => Some((bounds.clone(), Instant::now())),
            };
            wanted = selection.iter().copied().collect();
            // Nothing is removed from the screen the moment it leaves the view. It waits in `stale`
            // until every chunk that covers the same ground has been meshed and sent, so no holes open.
            sent.retain(|p| {
                if wanted.contains(p) {
                    true
                } else {
                    stale.push(*p);
                    false
                }
            });
            stale.retain(|p| {
                if wanted.contains(p) {
                    sent.insert(*p);
                    false
                } else {
                    true
                }
            });
            if jumped {
                fill_after_jump = teleport_fill();
                for s in stale.drain(..) {
                    masks.remove(&s);
                    carded.remove(&s);
                    forget_lights(s);
                    let _ = tx.send(Msg::Drop(s));
                }
                if let Some((b, _)) = rings_due.take() {
                    rings_shown = b.clone();
                    if tx.send(Msg::Rings(b)).is_err() {
                        return;
                    }
                }
            }
            // A chunk's side walls depend on whether its neighbours are drawn at the same level.
            // When a neighbour changes level, the chunk is meshed again with the new walls.
            // Lazy cards: a finest chunk that crossed the card range since it was built is meshed again.
            let eye = [cam[0] as f32, cam[1] as f32, cam[2] as f32];
            let busy = !queue.is_empty();
            let card_flip = |p: &ChunkPos| {
                crate::lazy_cards::flips(&carded, p, crate::lazy_cards::box_dist2(p, eye), busy)
            };
            let changed: Vec<ChunkPos> = sent
                .iter()
                .copied()
                .filter(|p| masks.get(p) != Some(&lod::open_faces(&wanted, *p)) || card_flip(p))
                .collect();
            if stream_log && !changed.is_empty() {
                let walls = changed
                    .iter()
                    .filter(|p| masks.get(*p) != Some(&lod::open_faces(&wanted, **p)))
                    .count();
                eprintln!(
                    "stream remesh: {} walls, {} cards",
                    walls,
                    changed.len() - walls
                );
            }
            for p in changed {
                sent.remove(&p);
            }
            // Build order: the ground under the camera, then the coarsest rings first so the horizon fills
            // early, then finer rings nearest first (`lod::load_order`). `pop` takes from the end, so reverse.
            // Every chunk nearest the camera builds first, whatever its level, so chunks arrive and reveal outward
            // from the player (see pool.rs `begin_front`, `insert`). A far chunk does not come in ahead of a near one.
            let pending: Vec<ChunkPos> = selection
                .into_iter()
                .filter(|p| !sent.contains(p))
                .collect();
            queue = if fill_after_jump && !near_first {
                let levels = view.1;
                lod::teleport_order((cam[0], cam[1], cam[2]), pending, 64, |p| {
                    ground_is_bare(p, &masks, levels)
                })
            } else if settled {
                let levels = view.1;
                let ahead = motion.ahead();
                let c = (cam[0], cam[1], cam[2]);
                let order = |list: Vec<ChunkPos>| {
                    lod::urgency_order_ahead(c, list, |p| ground_is_bare(p, &masks, levels), ahead)
                };
                if blank_last() {
                    blank.retain(|p| masks.contains_key(p));
                    let (later, now): (Vec<ChunkPos>, Vec<ChunkPos>) = pending
                        .into_iter()
                        .partition(|p| under_blank(*p, c, &masks, &blank, levels));
                    let mut q = order(now);
                    q.extend(order(later));
                    q
                } else {
                    order(pending)
                }
            } else {
                lod::load_order_within((cam[0], cam[1], cam[2]), pending, 1 << 30)
            };
            queue.reverse();
            queued = queue.iter().copied().collect();
            if stream_log {
                // The wait clock runs while a chunk is in the queue, not while it is merely wanted: a chunk that is
                // on screen and later remeshed would otherwise report the time since it was first wanted.
                wanted_at.retain(|p, _| queued.contains(p));
                for p in &queued {
                    wanted_at.entry(*p).or_insert_with(Instant::now);
                }
            }
            win.select += select_t.elapsed().as_secs_f32();
            crate::load_log::add(crate::load_log::Stage::Reselect, select_t.elapsed());
            win.selects += 1;
        }
        // Batches are prepared on this thread and meshed on the pool. The next batch is prepared while the one in
        // flight is meshed, then the one in flight is sent. Batches go out in the order they were taken.
        let mut batch: Vec<(ChunkPos, [bool; 6])> = Vec::new();
        // Back-pressure: no new batch while the app is far behind (see `MESH_BACKLOG`). The in-flight batch still goes.
        let behind = backlog.load(Ordering::Relaxed) > mesh_backlog();
        let batch_threads = match near_threads() {
            Some(n)
                if queue
                    .last()
                    .is_some_and(|p| chunk_dist(*p, cam) < NEAR_THREADS_BLOCKS) =>
            {
                n
            }
            _ => mesher::threads(),
        };
        while !behind && batch.len() < mesher::batch_size(batch_threads) {
            let Some(p) = queue.pop() else { break };
            queued.remove(&p);
            batch.push((p, lod::open_faces(&wanted, p)));
        }
        if behind && batch.is_empty() && inflight.is_none() {
            let idle_t = Instant::now();
            std::thread::sleep(Duration::from_millis(2));
            crate::load_log::add(crate::load_log::Stage::Idle, idle_t.elapsed());
        }
        if stream_log {
            for (p, _) in &batch {
                if let Some(t) = wanted_at.remove(p) {
                    lag_ms.push((
                        p.lod,
                        t.elapsed().as_secs_f32() * 1000.0,
                        ground_is_bare(*p, &masks, view.1),
                        masks.contains_key(p),
                    ));
                }
            }
            if lag_print.elapsed() >= Duration::from_secs(2) {
                lag_print = Instant::now();
                eprintln!(
                    "stream loop: {} batches, {} chunks, prepare {:.0} ms, mesh wait {:.0} ms, reselect {:.0} ms ({}x), queue {}, on screen {}, stale {}",
                    win.batches,
                    win.chunks,
                    win.prepare * 1000.0,
                    win.wait * 1000.0,
                    win.select * 1000.0,
                    win.selects,
                    queue.len(),
                    masks.len(),
                    stale.len()
                );
                win = StreamWindow::default();
                for lod in 0..view.1 {
                    // (count, mean ms, max ms) of the window's chunks of this level that pass `pick`.
                    let stat = |pick: &dyn Fn(&(u8, f32, bool, bool)) -> bool| {
                        let v: Vec<f32> = lag_ms
                            .iter()
                            .filter(|l| l.0 == lod && pick(l))
                            .map(|l| l.1)
                            .collect();
                        let max = v.iter().cloned().fold(0.0, f32::max);
                        let mean = v.iter().sum::<f32>() / v.len().max(1) as f32;
                        (v.len(), mean, max)
                    };
                    let (n, mean, max) = stat(&|l| !l.3);
                    let (bn, bmean, bmax) = stat(&|l| !l.3 && l.2);
                    let (rn, rmean, rmax) = stat(&|l| l.3);
                    if n + rn > 0 {
                        // `new`: chunks not yet on screen, waiting in the queue. `bare`: of those, the ones whose
                        // ground nothing drew when they started (the holes). `remesh`: chunks already on screen,
                        // meshed again (wall changes at a level boundary, edits, fluid).
                        eprintln!(
                            "stream lod{lod}: new {n}, wait mean {mean:.0} ms, max {max:.0} ms; bare {bn}, mean {bmean:.0} ms, max {bmax:.0} ms; remesh {rn}, mean {rmean:.0} ms, max {rmax:.0} ms; queued {}",
                            queue.len()
                        );
                    }
                }
                lag_ms.clear();
            }
        }
        if let Some(line) = crate::load_log::report_if_due() {
            eprintln!("{line}");
        }
        // The nearest chunk not yet sent: the next in the queue, or one of the batch just taken.
        let nearest = queue
            .last()
            .into_iter()
            .chain(batch.iter().map(|(p, _)| p))
            .map(|p| chunk_dist(*p, cam))
            .fold(f32::INFINITY, f32::min);
        // The batch being meshed has not been sent either, so the load marks count it (`Msg::Pending` does not).
        let unsent = inflight_pos
            .iter()
            .map(|p| chunk_dist(*p, cam))
            .fold(nearest, f32::min);
        // `TERRANE_LOAD_LOG` timestamps (see `load_log`): the nearby chunks are all sent, then every chunk in view is.
        if crate::load_log::enabled() {
            if unsent >= (terrane_core::CS * 4) as f32 {
                crate::load_log::near_sent(load_epoch, backlog.load(Ordering::Relaxed));
            }
            if queue.is_empty() && batch.is_empty() && inflight.is_none() {
                crate::load_log::mark_from(load_epoch, "all_done");
            }
        }
        // The launch-to-playable marks in the frame log: the nearby chunks are all sent (once per launch).
        if !near_marked && unsent >= (terrane_core::CS * 4) as f32 {
            near_marked = true;
            crate::startup::mark("near_done");
        }
        // Sent only when the value changes. On a still camera with nothing queued this used to go out on every
        // 100 ms wake-up, so the render side never saw the world go quiet.
        if last_pending != Some(nearest) {
            last_pending = Some(nearest);
            let _ = tx.send(Msg::Pending(nearest));
        }
        let eye = [cam[0] as f32, cam[1] as f32, cam[2] as f32];
        let start = |world: &mut World, jobs: Vec<(ChunkPos, [bool; 6])>| {
            let near: Vec<bool> = jobs
                .iter()
                .map(|(p, _)| {
                    p.lod != 0
                        || crate::lazy_cards::wants(
                            carded.contains(p),
                            crate::lazy_cards::box_dist2(p, eye),
                        )
                })
                .collect();
            mesher::start(
                world,
                jobs,
                near,
                leaf,
                batch_threads,
                &orvale_core::ground::PLANTS,
                orvale_core::blocks::color,
            )
        };
        // The map reads the chunk columns of this batch once they are prepared (see `map`).
        let map_cols = crate::map::columns_of(batch.iter().map(|(p, _)| *p));
        // The map gets the batch's columns as soon as the batch is prepared, before the previous batch's meshes are
        // waited for: `send_batch` blocks until that mesh is done, and the map needs no mesh.
        let feed_map = |world: &World, cols: Vec<(u8, i32, i32)>| {
            if !cols.is_empty() {
                let view = world.shared_for(&crate::map::positions_of(&cols));
                let _ = map.send(crate::map::Feed::Columns {
                    sent: std::time::Instant::now(),
                    view,
                    cols,
                });
            }
        };
        let batch_pos: Vec<ChunkPos> = batch.iter().map(|(p, _)| *p).collect();
        let next = match (inflight.take(), batch.is_empty()) {
            (Some(cur), false) => {
                let t = Instant::now();
                win.chunks += batch.len();
                win.batches += 1;
                let nxt = start(&mut world, batch);
                feed_map(&world, map_cols);
                win.prepare += t.elapsed().as_secs_f32();
                crate::load_log::add(crate::load_log::Stage::Prepare, t.elapsed());
                let t = Instant::now();
                if !send_batch(
                    cur,
                    &wanted,
                    &mut sent,
                    &mut masks,
                    &mut blank,
                    &mut carded,
                    &tx,
                    &backlog,
                ) {
                    return;
                }
                win.wait += t.elapsed().as_secs_f32();
                crate::load_log::add(crate::load_log::Stage::Send, t.elapsed());
                Some(nxt)
            }
            (Some(cur), true) => {
                let t = Instant::now();
                if !send_batch(
                    cur,
                    &wanted,
                    &mut sent,
                    &mut masks,
                    &mut blank,
                    &mut carded,
                    &tx,
                    &backlog,
                ) {
                    return;
                }
                win.wait += t.elapsed().as_secs_f32();
                crate::load_log::add(crate::load_log::Stage::Send, t.elapsed());
                None
            }
            (None, false) => {
                let t = Instant::now();
                win.chunks += batch.len();
                win.batches += 1;
                let nxt = start(&mut world, batch);
                feed_map(&world, map_cols);
                win.prepare += t.elapsed().as_secs_f32();
                crate::load_log::add(crate::load_log::Stage::Prepare, t.elapsed());
                Some(nxt)
            }
            (None, true) => None,
        };
        inflight = next;
        inflight_pos = if inflight.is_some() {
            batch_pos
        } else {
            Vec::new()
        };
        // Housekeeping runs on every pass, also while batches keep coming. It used to wait for a pass with no batch in
        // flight, which a long flight never gave: the stale chunks and the new bounds were left until a jump rule
        // dropped them all at once. The chunks of the batch in flight count as queued here.
        //
        // Which levels are fully on screen: no chunk of the level is queued or in flight that is not already drawn.
        let levels = rings_due
            .as_ref()
            .map_or(rings_shown.len(), |(b, _)| b.len());
        let mut waiting = vec![0u32; levels];
        for p in queued.iter().chain(inflight_pos.iter()) {
            if !masks.contains_key(p) {
                if let Some(n) = waiting.get_mut(p.lod as usize) {
                    *n += 1;
                }
            }
        }
        let level_ready: Vec<bool> = waiting.iter().map(|n| *n == 0).collect();
        if cover {
            // The masks keep every piece of ground drawn by whichever level has it on screen, so the bounds need not
            // wait for anything: the finer rings move with the camera, and their chunks draw the moment they land.
            if let Some((latest, _)) = rings_due.take() {
                if latest != rings_shown {
                    rings_shown = latest;
                    if tx.send(Msg::Rings(rings_shown.clone())).is_err() {
                        return;
                    }
                }
            }
        } else if let Some((latest, since)) = rings_due.as_ref() {
            let next = if rings_shown.is_empty() {
                // Nothing has been sent yet: every level draws whole until the first view is on screen.
                if level_ready.iter().all(|r| *r) {
                    latest.clone()
                } else {
                    Vec::new()
                }
            } else if since.elapsed() >= RINGS_WAIT {
                latest.clone()
            } else {
                lod::staged(&rings_shown, latest, &level_ready)
            };
            if !next.is_empty() && next != rings_shown {
                rings_shown = next;
                if tx.send(Msg::Rings(rings_shown.clone())).is_err() {
                    return;
                }
                if rings_due.as_ref().is_some_and(|(l, _)| *l == rings_shown) {
                    rings_due = None;
                }
            }
        }
        if !stale.is_empty() {
            let top = queued
                .iter()
                .chain(inflight_pos.iter())
                .map(|p| p.lod)
                .max();
            let mut dropped: Vec<ChunkPos> = Vec::new();
            stale.retain(|s| {
                if cover {
                    // Kept until the wanted chunks over its ground are on screen; then nothing needs it.
                    if ground_drawn(*s, &wanted, &sent, &sel_bounds, view.1) {
                        dropped.push(*s);
                        return false;
                    }
                    return true;
                }
                // Kept while a replacement is still to come, and while the bounds on screen still ask for this chunk.
                let waiting = top.is_some_and(|t| covered(*s, &queued, t))
                    || inflight_pos.iter().any(|q| covers_ground(s, q));
                if waiting || lod::drawn_under(&rings_shown, *s) {
                    true
                } else {
                    dropped.push(*s);
                    false
                }
            });
            for s in dropped {
                if opens_hole(s, &masks, &wanted, view.1) {
                    holes += 1;
                    if stream_log {
                        eprintln!("stream: hole opened by dropping {s:?}");
                    }
                }
                masks.remove(&s);
                carded.remove(&s);
                forget_lights(s);
                let _ = tx.send(Msg::Drop(s));
            }
        }
        on_screen = queue.is_empty() && inflight.is_none() && stale.is_empty() && !dirty;
        if on_screen {
            fill_after_jump = false;
            near_first = false;
        }
        if on_screen {
            settled = true;
        }
        if let Some(id) = sync {
            if on_screen {
                let _ = tx.send(Msg::Synced(id));
                sync = None;
            }
        }
    }
}

/// Sends one finished batch to the render side, in order, and records what was sent. False when the render side
/// has gone away, so the world thread should stop.
fn send_batch(
    batch: mesher::Pending,
    wanted: &HashSet<ChunkPos>,
    sent: &mut HashSet<ChunkPos>,
    masks: &mut HashMap<ChunkPos, [bool; 6]>,
    blank: &mut HashSet<ChunkPos>,
    carded: &mut crate::lazy_cards::Carded,
    tx: &mpsc::Sender<Msg>,
    backlog: &AtomicUsize,
) -> bool {
    for built in batch.wait() {
        // A batch is prepared before it is meshed, so after a jump or a long step some of its chunks are no longer in
        // the view. Sending them would put chunks from the old place on screen (and cost an upload each) only to be
        // dropped at the next housekeeping. A chunk that comes back into view is queued again by the next selection.
        if !wanted.contains(&built.pos) {
            continue;
        }
        sent.insert(built.pos);
        note_light_sig(built.pos, built.light_sig.as_deref());
        masks.insert(built.pos, built.open);
        if built.verts.is_empty() && built.extra.water.is_empty() && built.extra.glass.is_empty() {
            blank.insert(built.pos);
        } else {
            blank.remove(&built.pos);
        }
        carded.set(built.pos, built.near, built.leafy);
        // Finest chunks also send their solid and water bits, so the player can walk on what is drawn.
        if let Some(bits) = built.bits {
            backlog.fetch_add(1, Ordering::Relaxed);
            if tx.send(Msg::Solid(built.pos, bits)).is_err() {
                return false;
            }
        }
        if let Some(props) = built.props {
            backlog.fetch_add(1, Ordering::Relaxed);
            if tx
                .send(Msg::Props(built.pos, props, built.prop_light))
                .is_err()
            {
                return false;
            }
        }
        backlog.fetch_add(1, Ordering::Relaxed);
        if tx
            .send(Msg::Mesh(
                built.pos,
                built.verts,
                built.ranges,
                built.extra,
                built.lamps,
            ))
            .is_err()
        {
            return false;
        }
    }
    true
}

/// The lowest cell a player may change: the world floor (`BUILD_MIN_Y`) stays.
const LOWEST_EDIT_Y: i32 = terrane_core::BUILD_MIN_Y + 1;

/// The block the eye's aim meets, within reach, at or above `LOWEST_EDIT_Y` (the bottom layer is not editable).
/// Water and air are passed through, so this is a solid block or nothing. An eye that starts inside a block
/// has no face to aim at, so it is no target: breaking would otherwise remove the block the eye is stuck in.
fn edit_hit(world: &mut World, eye: [f32; 3], dir: [f32; 3], reach: f32) -> Option<Hit> {
    ray::cast(world, eye, dir, reach).filter(|h| h.block[1] >= LOWEST_EDIT_Y && h.normal != [0; 3])
}

/// What the aim meets, as its cell and registry id: a generated plant in front of the first solid block, else that
/// block. None when the eye starts inside a block (no face to aim at) or nothing is in reach.
fn aim_target(
    world: &mut World,
    eye: [f32; 3],
    dir: [f32; 3],
    reach_max: f32,
) -> Option<([i32; 3], BlockId)> {
    let cast = ray::cast(world, eye, dir, reach_max);
    if matches!(cast, Some(h) if h.normal == [0; 3]) {
        return None;
    }
    let along = cast.map_or(reach_max, |h| h.distance);
    // The doorway of an open double door is aimable: a use there swings both leaves.
    if !cast.is_some_and(|h| orvale_core::doors::is_door(h.id)) {
        if let Some(leaf) = orvale_core::door_edits::seam_hit(world, eye, dir, along) {
            let id = world.get_block(leaf[0], leaf[1], leaf[2]);
            return Some((leaf, id));
        }
    }
    if let Some(plant) = orvale_core::ground::plant_along(world, eye, dir, along) {
        return Some(plant);
    }
    edit_hit(world, eye, dir, reach_max).map(|h| (h.block, h.id))
}

/// Break the target under the aim. A generated plant is removed (its cell is air, and the removal is saved as an
/// edit). A block becomes air. Returns what was broken and its cell, or `None` when there was nothing to break, or
/// when `expect` names a different cell than the aim now meets.
fn break_block(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    eye: [f32; 3],
    dir: [f32; 3],
    expect: Option<[i32; 3]>,
    reach: f32,
    respawn: &terrane_core::dimension::RespawnTable,
) -> Option<(BlockId, [i32; 3])> {
    let (cell, id) = aim_target(world, eye, dir, reach)?;
    if expect.is_some_and(|e| e != cell) {
        return None;
    }
    if world.get_block(cell[0], cell[1], cell[2]) == AIR {
        // Where the world grows its blocks back (the Garden), a generated plant stays too.
        if respawn.is_empty() || !respawn_enabled() {
            world.remove_plant(cell[0], cell[1], cell[2]);
            remesh(sent, cell);
        }
        return Some((id, cell));
    }
    let Some(hit) = edit_hit(world, eye, dir, reach) else {
        return None;
    };
    // The game's rules decide what cannot be broken (landmark stonework); the engine only knows the blocks.
    if !orvale_core::breaking::breakable(hit.id) {
        return None;
    }
    take_cell(world, sent, hit.block, respawn)
}

/// Takes the block at `cell` as a finished break does: peels, replants, clears or keeps it, and returns what broke
/// (for its drops) with the cell, or `None` when the block cannot be taken. A broken target and a reaped crop both go through here.
fn take_cell(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    cell: [i32; 3],
    respawn: &terrane_core::dimension::RespawnTable,
) -> Option<(BlockId, [i32; 3])> {
    let [x, y, z] = cell;
    let was = world.get_block(x, y, z);
    // A block the designers marked to respawn (`thinway::respawn_table`) drops as a break but stays: the cell is
    // never edited, so nothing is saved. Cells the player placed or changed break as usual and never regrow.
    if !respawn.is_empty()
        && respawn.get(was) == terrane_core::dimension::Respawn::Instant
        && respawn_enabled()
        && !world.is_edited(x, y, z)
    {
        return Some((was, cell));
    }
    // In the Garden a broken crop is replanted at stage 0 at once (Nate, 18 Dec: every crop respawns as its smallest
    // stage). It is a player's farming, so the new sprout is a normal saved edit, and the drop is the crop's own.
    if !respawn.is_empty() {
        if let Some(sprout) = orvale_core::farming::crop_at_stage(was, 0) {
            world.set_block(x, y, z, sprout);
            remesh(sent, cell);
            return Some((was, cell));
        }
    }
    // A cherry bush is replanted the same way, as a young bush, whatever stage it was at.
    if !respawn.is_empty() && orvale_core::cherry_bush::is_bush(was) {
        world.set_block(x, y, z, orvale_core::cherry_bush::stage_id(0));
        remesh(sent, cell);
        return Some((was, cell));
    }
    // An orchard fruit hit in the Garden is picked: its stalk stays to bear again, and a stalk cannot be broken.
    if !respawn.is_empty() && orvale_core::orchard::is_stem(was) {
        return None;
    }
    if !respawn.is_empty() {
        if let Some(stem) = orvale_core::orchard::spent_of(was) {
            world.set_block(x, y, z, stem);
            remesh(sent, cell);
            return Some((was, cell));
        }
    }
    // A carpet of several layers loses one and drops one; a single layer breaks as usual below.
    if let Some((left, drop)) = orvale_core::carpets::peel(was) {
        world.set_block(x, y, z, left);
        remesh(sent, cell);
        return Some((drop, cell));
    }
    // A carrot cake with a slice gone breaks into nothing (the state itself is reported, and it drops no item).
    if orvale_core::cake::is_eaten(was) {
        world.set_block(x, y, z, AIR);
        remesh(sent, cell);
        return Some((was, cell));
    }
    // A potted plant lifts its plant out and leaves the empty pot; the plant is what drops.
    if let Some((pot, plant)) = orvale_core::flower_pots::peel(was) {
        world.set_block(x, y, z, pot);
        remesh(sent, cell);
        return Some((plant, cell));
    }
    // A cell of several candles loses one and drops one, like a carpet.
    if let Some((left, drop)) = orvale_core::candles::peel(was) {
        world.set_block(x, y, z, left);
        remesh(sent, cell);
        return Some((drop, cell));
    }
    // A snow layer thicker than one loses a layer and drops one, like a carpet.
    if let Some((left, drop)) = orvale_core::snow_layers::peel(was) {
        world.set_block(x, y, z, left);
        remesh(sent, cell);
        return Some((drop, cell));
    }
    // A door, a bed or a banner takes its other half with it, and drops once.
    let other = if orvale_core::doors::is_door(was) {
        orvale_core::door_edits::partner_of(world, cell)
    } else if orvale_core::beds::is_bed(was) {
        orvale_core::bed_edits::partner_of(world, cell)
    } else if orvale_core::banners::is_banner(was) {
        banner_partner(world, cell)
    } else {
        None
    };
    let edited = world.is_edited(x, y, z);
    world.set_block(x, y, z, AIR);
    // A layout tree felled at its foot leaves a sapling that grows back (designer rows only, never the player's own).
    if !respawn.is_empty() && !edited {
        if let Some(s) =
            orvale_core::garden_rules::regrow_sapling(was, world.get_block(x, y - 1, z))
        {
            world.set_block(x, y, z, s);
        }
    }
    remesh(sent, cell);
    if let Some(o) = other {
        orvale_core::door_edits::clear(world, &mut |c| remesh(sent, c), o);
    }
    // A model block (a lantern in any state) breaks as its base item, whichever state it was in. A log lying along an
    // axis breaks as the upright log it is a copy of.
    Some((model::base(terrane_core::block::unvariant(was)), cell))
}

/// Milliseconds per block of distance from the last log to a falling leaf.
const LEAF_BEAT_MS: u64 = 35;

/// The leaves left holding on to nothing after the log at `from` came down: `(cell, blocks from `from`)`, or nothing
/// while a log still touches `from` (the tree is not gone) or when the search runs past its bounds. A leaf is held when
/// a log lies within 6 leaves of it (any of the 26 neighbours counts as a step), so a neighbouring tree keeps the
/// leaves it holds. A leaf the player placed (an edited cell) is never touched and holds nothing. One search per felled
/// tree, bounded by `MAX_LEAVES`; nothing runs per frame.
fn orphan_leaves(world: &mut World, from: [i32; 3]) -> Vec<([i32; 3], i32)> {
    const MAX_LEAVES: usize = 4000;
    const HOLD: u8 = 6;
    let is_log = |b: BlockId| {
        let b = terrane_core::block::unvariant(b);
        terrane_core::block::is_tree(b) && !terrane_core::block::is_leaf(b)
    };
    let is_leaf = |b: BlockId| terrane_core::block::is_leaf(terrane_core::block::unvariant(b));
    let near = |c: [i32; 3]| {
        (-1..=1).flat_map(move |dx| {
            (-1..=1).flat_map(move |dy| {
                (-1..=1).filter_map(move |dz| {
                    (dx | dy | dz != 0).then_some([c[0] + dx, c[1] + dy, c[2] + dz])
                })
            })
        })
    };
    if near(from).any(|n| is_log(world.get_block(n[0], n[1], n[2]))) {
        return Vec::new();
    }
    // The leaves around the last log, then every natural leaf joined to them.
    let mut comp: HashSet<[i32; 3]> = HashSet::new();
    let mut order: Vec<[i32; 3]> = Vec::new();
    for dx in -7..=7 {
        for dy in -7..=8 {
            for dz in -7..=7 {
                let c = [from[0] + dx, from[1] + dy, from[2] + dz];
                if is_leaf(world.get_block(c[0], c[1], c[2]))
                    && !world.is_edited(c[0], c[1], c[2])
                    && comp.insert(c)
                {
                    order.push(c);
                }
            }
        }
    }
    let mut i = 0;
    while i < order.len() {
        let c = order[i];
        i += 1;
        for n in near(c) {
            if !comp.contains(&n)
                && is_leaf(world.get_block(n[0], n[1], n[2]))
                && !world.is_edited(n[0], n[1], n[2])
            {
                if comp.len() >= MAX_LEAVES {
                    return Vec::new();
                }
                comp.insert(n);
                order.push(n);
            }
        }
    }
    // Leaves with a log beside them hold at distance 1; each step through leaves adds one.
    let mut held: std::collections::HashMap<[i32; 3], u8> = std::collections::HashMap::new();
    let mut frontier: Vec<[i32; 3]> = Vec::new();
    for &c in &order {
        if near(c).any(|n| is_log(world.get_block(n[0], n[1], n[2]))) {
            held.insert(c, 1);
            frontier.push(c);
        }
    }
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for c in frontier {
            let d = held[&c];
            if d >= HOLD {
                continue;
            }
            for n in near(c) {
                if comp.contains(&n) && !held.contains_key(&n) {
                    held.insert(n, d + 1);
                    next.push(n);
                }
            }
        }
        frontier = next;
    }
    order
        .into_iter()
        .filter(|c| !held.contains_key(c))
        .map(|c| {
            let d = (c[0] - from[0])
                .abs()
                .max((c[1] - from[1]).abs())
                .max((c[2] - from[2]).abs());
            (c, d)
        })
        .collect()
}

/// Whether `id` is a fully grown crop (what Reap starts from and spreads through; a cherry bush is not a crop).
fn ripe_crop(id: BlockId) -> bool {
    orvale_core::farming::crop_of(id).is_some_and(|(_, stage)| stage >= orvale_core::crops::RIPE)
}

/// Milliseconds between one ring of reaped crops and the next.
const REAP_BEAT_MS: u64 = 30;
/// The most reaped crops cut in one pass of the world thread.
const REAP_PER_PASS: usize = 32;

/// Milliseconds between one swept log and the next.
const SWEEP_BEAT_MS: u64 = 70;

/// A fresh number in [0, 1) for one break (the clock's nanoseconds mixed with the cell), so a fractional Sweep or
/// Reap varies from break to break.
fn fresh_roll(cell: [i32; 3]) -> f32 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| {
            d.subsec_nanos() ^ (d.as_secs() as u32).wrapping_mul(2654435761)
        });
    let mut h = nanos
        ^ (cell[0] as u32).wrapping_mul(73856093)
        ^ (cell[1] as u32).wrapping_mul(19349663)
        ^ (cell[2] as u32).wrapping_mul(83492791);
    h = (h ^ (h >> 16)).wrapping_mul(0x45d9f3b);
    h ^= h >> 16;
    (h & 0xffff) as f32 / 65536.0
}

/// Sweep: after a log at `cell` broke, picks more connected logs (they come down one by one, `sweep_q`) (the nearest first, any of the 26 neighbours so a
/// leaning trunk and its branches count) so that the chop takes `logs_broken(sweep)` logs in all. Returns their cells.
/// Only logs are swept: leaves and every other block stay. `block` of the first break must be a log, else nothing.
fn sweep_logs(world: &mut World, cell: [i32; 3], sweep: f32) -> Vec<[i32; 3]> {
    let roll = fresh_roll(cell);
    let extra = orvale_core::stats::logs_broken(sweep, roll).saturating_sub(1) as usize;
    let mut out = Vec::new();
    if extra == 0 {
        return out;
    }
    let is_log = |b: BlockId| {
        let b = terrane_core::block::unvariant(b);
        terrane_core::block::is_tree(b) && !terrane_core::block::is_leaf(b)
    };
    // Breadth first through the logs only (the hit cell is air now), so the first ones out are the nearest.
    let mut seen = vec![cell];
    let mut next = 0;
    while next < seen.len() && out.len() < extra && seen.len() < 256 {
        let at = seen[next];
        next += 1;
        for dy in [0, 1, -1] {
            for dx in -1..=1 {
                for dz in -1..=1 {
                    let n = [at[0] + dx, at[1] + dy, at[2] + dz];
                    if out.len() >= extra || seen.contains(&n) {
                        continue;
                    }
                    if is_log(world.get_block(n[0], n[1], n[2])) {
                        seen.push(n);
                        out.push(n);
                    }
                }
            }
        }
    }
    out
}

/// The model blocks (lanterns) that leaned on the block just broken at `cell`: each is removed, and returned as its
/// base id and cell, so the caller drops them like any other break. Nothing else falls: a lantern is the only thing
/// that can lean on a block, and a lantern does not hold another.
fn drop_unsupported(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    cell: [i32; 3],
) -> Vec<(BlockId, [i32; 3])> {
    let mut fell = Vec::new();
    // A cactus needs a cactus or ground below it: every one stacked above the broken cell falls and drops.
    for at in orvale_core::cactus::stacked_above(cell, &mut |x, y, z| world.get_block(x, y, z)) {
        world.set_block(at[0], at[1], at[2], AIR);
        remesh(sent, at);
        fell.push((orvale_core::cactus::id(), at));
    }
    // The same for sugarcane.
    for at in orvale_core::sugarcane::stacked_above(cell, &mut |x, y, z| world.get_block(x, y, z)) {
        world.set_block(at[0], at[1], at[2], AIR);
        remesh(sent, at);
        fell.push((orvale_core::sugarcane::id(), at));
    }
    // Snow lying on the block just broken has nothing to rest on: it falls and drops its layer.
    let above = [cell[0], cell[1] + 1, cell[2]];
    if orvale_core::snow_layers::is_layer(world.get_block(above[0], above[1], above[2]))
        && world.get_block(cell[0], cell[1], cell[2]) == AIR
    {
        world.set_block(above[0], above[1], above[2], AIR);
        remesh(sent, above);
        fell.push((orvale_core::snow_layers::item(), above));
    }
    let leaning = model::dependents(cell, |p| world.get_block(p[0], p[1], p[2]));
    if let Some(door) = orvale_core::door_edits::fall(world, &mut |c| remesh(sent, c), cell) {
        fell.push(door);
    }
    for (at, id) in leaning {
        let attach = model::info(id).map(|i| i.attach);
        let held = attach.is_some_and(|a| {
            let s = a.support_cell(at);
            orvale_core::models::supports(world.get_block(s[0], s[1], s[2]), a)
        });
        if !held {
            world.set_block(at[0], at[1], at[2], AIR);
            remesh(sent, at);
            fell.push((model::base(id), at));
        }
    }
    fell
}

/// Place a block on the face the aim meets. Refused when the aim began inside a block, when the cell is
/// below y = 1, or when the cell would hold the player's own body. Returns true when a block was placed.
/// Puts `block` on the face the eye aims at. Returns the cell it went into, or `None` when nothing was placed.
/// A block that lands in the upper half of a double-tall plant replaces the plant (it is removed), as a block put
/// in the lower half already does, so nothing clips through it.
fn place_block(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    eye: [f32; 3],
    dir: [f32; 3],
    block: BlockId,
    reach: f32,
) -> Option<[i32; 3]> {
    place_block_with(world, sent, eye, dir, block, reach, false)
}

/// `place_block`, with Shift (or crouch) held or not (`sneak`).
fn place_block_with(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    eye: [f32; 3],
    dir: [f32; 3],
    block: BlockId,
    reach: f32,
    sneak: bool,
) -> Option<[i32; 3]> {
    let placed = place_block_in(world, sent, eye, dir, block, reach, sneak)?;
    for dy in [0, 1] {
        let c = [placed[0], placed[1] + dy, placed[2]];
        if let Some(base) = orvale_core::ground::double_plant_above(world, c) {
            world.remove_plant(base[0], base[1], base[2]);
            remesh(sent, base);
        }
    }
    Some(placed)
}

fn place_block_in(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    eye: [f32; 3],
    dir: [f32; 3],
    block: BlockId,
    reach: f32,
    sneak: bool,
) -> Option<[i32; 3]> {
    let Some(hit) = edit_hit(world, eye, dir, reach) else {
        if place_log() {
            eprintln!("place: no editable block under the aim (reach {reach})");
        }
        return None;
    };
    if place_log() {
        eprintln!(
            "place: aim hit block {:?} id {} normal {:?} dist {:.2}",
            hit.block, hit.id, hit.normal, hit.distance
        );
    }
    // A carpet (petals, leaf litter) placed on a carpet of its kind adds a layer to that cell instead.
    if let Some(thicker) = orvale_core::carpets::thicken(hit.id, block) {
        world.set_block(hit.block[0], hit.block[1], hit.block[2], thicker);
        remesh(sent, hit.block);
        return Some(hit.block);
    }
    // A candle used on a candle of its wax adds one more, up to four, keeping the flame.
    if let Some(more) = orvale_core::candles::thicken(hit.id, block) {
        world.set_block(hit.block[0], hit.block[1], hit.block[2], more);
        remesh(sent, hit.block);
        return Some(hit.block);
    }
    // A plant used on an empty flower pot goes into it (`flower_pots::fill`).
    if let Some(potted) = orvale_core::flower_pots::fill(hit.id, block) {
        world.set_block(hit.block[0], hit.block[1], hit.block[2], potted);
        remesh(sent, hit.block);
        return Some(hit.block);
    }
    // A snow layer used on a snow layer adds one more, up to the snow block.
    if let Some(thicker) = orvale_core::snow_layers::thicken(hit.id, block) {
        world.set_block(hit.block[0], hit.block[1], hit.block[2], thicker);
        remesh(sent, hit.block);
        return Some(hit.block);
    }
    let cell = hit.cell_in_front()?;
    // A tree's leaf item puts down its own block or its shade, 50/50 by the cell (`leaf_types`).
    let block = orvale_core::blocks::def(block)
        .and_then(|d| orvale_core::leaf_types::placed_shade(d.name, cell))
        .and_then(|k| orvale_core::blocks::REGISTRY.id_of(k))
        .unwrap_or(block);
    // A double-tall plant (tall fern, double tall grass) is two blocks high: the cell above must be free.
    if orvale_core::blocks::def(block)
        .is_some_and(|d| orvale_core::blocks::DOUBLE_BLOCKS.contains(&d.name))
        && world.get_block(cell[0], cell[1] + 1, cell[2]) != AIR
    {
        return None;
    }
    // A door is two cells tall: its bottom half goes in front of the face, and a hinge side and facing come from the aim.
    if orvale_core::doors::is_door(block) {
        let at = [0, 1, 2].map(|a| eye[a] + dir[a] * hit.distance);
        // A door may go where the player stands: soft colliders let a body inside it walk out.
        return orvale_core::door_edits::place(
            world,
            &mut |c| remesh(sent, c),
            cell,
            block,
            dir,
            at,
        );
    }
    // A cactus needs open air on all four sides: no block and no other cactus beside it.
    if orvale_core::cactus::is_cactus(block) {
        if cell[1] < LOWEST_EDIT_Y
            || overlaps_player(cell, eye)
            || !may_place(world, cell, block)
            || !orvale_core::cactus::may_stand(cell, &mut |x, y, z| world.get_block(x, y, z))
        {
            return None;
        }
        world.set_block(cell[0], cell[1], cell[2], block);
        remesh(sent, cell);
        return Some(cell);
    }
    // A banner hangs from a wall into the cell below, or stands on the ground reaching into the cell above. Both cells
    // must be free.
    if let Some((colour, _)) = orvale_core::banners::banner_of(block) {
        let b = orvale_core::banners::place_from_aim(hit.normal, dir)?;
        let placed = orvale_core::banners::banner_id(colour, b.index());
        let [lo, hi] = orvale_core::banners::cells(cell, b);
        if lo[1] < LOWEST_EDIT_Y || !may_place(world, lo, placed) || !may_place(world, hi, placed) {
            return None;
        }
        world.set_block(lo[0], lo[1], lo[2], placed);
        world.set_block(hi[0], hi[1], hi[2], placed);
        remesh(sent, lo);
        remesh(sent, hi);
        return Some(lo);
    }
    // A cherry bush goes on grass, dirt or a forest floor.
    if orvale_core::cherry_bush::is_bush(block) {
        if cell[1] < LOWEST_EDIT_Y
            || !may_place(world, cell, block)
            || !orvale_core::cherry_bush::may_stand_on(world.get_block(
                cell[0],
                cell[1] - 1,
                cell[2],
            ))
        {
            return None;
        }
        world.set_block(cell[0], cell[1], cell[2], block);
        remesh(sent, cell);
        return Some(cell);
    }
    // A sapling goes on grass, dirt or a forest floor (sand for a palm).
    if let Some((k, _)) = orvale_core::saplings::kind_of(block) {
        if cell[1] < LOWEST_EDIT_Y
            || !may_place(world, cell, block)
            || !orvale_core::saplings::may_stand_on(
                k,
                world.get_block(cell[0], cell[1] - 1, cell[2]),
            )
        {
            return None;
        }
        world.set_block(cell[0], cell[1], cell[2], block);
        remesh(sent, cell);
        return Some(cell);
    }
    // Sugarcane goes on a cane, or on sand, dirt or grass with water beside the ground block.
    if orvale_core::sugarcane::is_cane(block) {
        if cell[1] < LOWEST_EDIT_Y
            || !may_place(world, cell, block)
            || !orvale_core::sugarcane::may_stand(cell, &mut |x, y, z| world.get_block(x, y, z))
        {
            return None;
        }
        world.set_block(cell[0], cell[1], cell[2], block);
        remesh(sent, cell);
        return Some(cell);
    }
    // A sign goes on a wall or on the ground, its writing toward the player.
    if let Some((wood, _)) = orvale_core::signs::sign_of(block) {
        let s = orvale_core::signs::place_from_aim(hit.normal, dir)?;
        let placed = orvale_core::signs::sign_id(wood, s.index());
        if cell[1] < LOWEST_EDIT_Y || !may_place(world, cell, placed) {
            return None;
        }
        world.set_block(cell[0], cell[1], cell[2], placed);
        remesh(sent, cell);
        return Some(cell);
    }
    // A fence gate runs across the way the player looks, hinged at the end the aim fell nearer to. It stands in any
    // open cell like a fence, and a body in its cell walks out (soft collider).
    if let Some((wood, _)) = orvale_core::fence_gates::gate_of(block) {
        let g = orvale_core::fence_gates::place_from_aim(dir);
        let placed = orvale_core::fence_gates::gate_id(wood, g.index());
        if cell[1] < LOWEST_EDIT_Y || !may_place(world, cell, placed) {
            return None;
        }
        world.set_block(cell[0], cell[1], cell[2], placed);
        remesh(sent, cell);
        return Some(cell);
    }
    // A trapdoor takes the half and hinge side the aim asks for.
    if let Some((wood, _)) = orvale_core::trapdoors::trapdoor_of(block) {
        let at_y = eye[1] + dir[1] * hit.distance - hit.block[1] as f32;
        let t = orvale_core::trapdoors::place_from_aim(hit.normal, at_y, dir);
        let placed = orvale_core::trapdoors::trapdoor_id(wood, t.index());
        if cell[1] < LOWEST_EDIT_Y || overlaps_player(cell, eye) || !may_place(world, cell, placed)
        {
            return None;
        }
        world.set_block(cell[0], cell[1], cell[2], placed);
        remesh(sent, cell);
        return Some(cell);
    }
    // A bed is two cells long: its foot goes in front of the face, its head one cell further the way the player looks.
    if orvale_core::beds::is_bed(block) {
        return orvale_core::bed_edits::place(
            world,
            &mut |c| remesh(sent, c),
            cell,
            block,
            dir,
            &|c| overlaps_player(c, eye),
        );
    }
    // A slab goes in as the half the aim asks for, or joins a slab of its kind into the whole block.
    if let Some((base, _)) = orvale_core::carpentry::slab_of(block) {
        return place_slab(world, sent, eye, dir, &hit, cell, base);
    }
    // A stair takes the half the hit asks for and faces the player. It stands in any open cell, like a fence.
    if let Some((material, _)) = orvale_core::stairs::stair_of(block) {
        let at_y = eye[1] + dir[1] * hit.distance - hit.block[1] as f32;
        let stair = orvale_core::stairs::place_from_aim(hit.normal, at_y, dir);
        let placed = orvale_core::stairs::stair_id(material, stair);
        if cell[1] < LOWEST_EDIT_Y || overlaps_player(cell, eye) || !may_place(world, cell, placed)
        {
            return None;
        }
        world.set_block(cell[0], cell[1], cell[2], placed);
        remesh(sent, cell);
        return Some(cell);
    }
    // An irrigation channel stands in any open cell and runs the way the player looks (`irrigation`).
    if orvale_core::irrigation::is_channel(block) {
        let placed = orvale_core::irrigation::for_look(dir);
        if cell[1] < LOWEST_EDIT_Y || overlaps_player(cell, eye) || !may_place(world, cell, placed)
        {
            return None;
        }
        world.set_block(cell[0], cell[1], cell[2], placed);
        remesh(sent, cell);
        return Some(cell);
    }
    // An anvil stands in any open cell and turns its long side across the player's view.
    if orvale_core::models::is_anvil(block) {
        let placed = orvale_core::models::anvil_for_look(dir);
        if cell[1] < LOWEST_EDIT_Y || overlaps_player(cell, eye) || !may_place(world, cell, placed)
        {
            return None;
        }
        world.set_block(cell[0], cell[1], cell[2], placed);
        remesh(sent, cell);
        return Some(cell);
    }
    // The enchanting table, the chest and the furnace stand in any open cell, like the anvil.
    let item_name = orvale_core::blocks::def(block).map(|d| d.name);
    let is_furnace_item = item_name == Some("furnace");
    let is_barrel_item = item_name == Some("barrel");
    // The cooking stations (`cooking`): the south-facing item turns its front to the player.
    let is_station_item =
        orvale_core::cooking::is_item(block) || orvale_core::villagers::stations::is_item(block);
    if orvale_core::models::is_table(block)
        || orvale_core::models::is_chest(block)
        || is_furnace_item
        || is_barrel_item
        || is_station_item
    {
        // A chest turns its clasp toward the player, a furnace its front (`furnace_face`), a barrel its hatch (`barrel`).
        let block = if orvale_core::models::is_chest(block) {
            orvale_core::models::chest_for_look(dir)
        } else if is_furnace_item {
            orvale_core::furnace_face::for_look(dir)
        } else if is_barrel_item {
            orvale_core::barrel::for_look(dir)
        } else if is_station_item {
            if orvale_core::villagers::stations::is_item(block) {
                orvale_core::villagers::stations::for_look(block, dir)
            } else {
                orvale_core::cooking::for_look(block, dir)
            }
        } else {
            block
        };
        if cell[1] < LOWEST_EDIT_Y || overlaps_player(cell, eye) || !may_place(world, cell, block) {
            return None;
        }
        world.set_block(cell[0], cell[1], cell[2], block);
        remesh(sent, cell);
        return Some(cell);
    }
    // A fence stands in any open cell: it needs nothing under it. So do iron bars, which stack on each other.
    if orvale_core::carpentry::is_fence(block) || orvale_core::iron_bars::is_bars(block) {
        if cell[1] < LOWEST_EDIT_Y || overlaps_player(cell, eye) || !may_place(world, cell, block) {
            return None;
        }
        world.set_block(cell[0], cell[1], cell[2], block);
        remesh(sent, cell);
        return Some(cell);
    }
    // A model block (a lantern) takes the state that fits the face clicked and what holds it there. It is a small
    // model the body walks through, so it never refuses for the player standing in its cell.
    let sideways = if sneak {
        orvale_core::chains::sideways(block, hit.id, hit.normal)
    } else {
        None
    };
    let placed = if let Some(chain) = sideways {
        // Shift + click on a chain with a chain: the new one goes off the clicked face, held by the chain clicked.
        chain
    } else if model::is_model(block) {
        let held: [bool; 6] = Attach::ALL.map(|a| {
            let s = a.support_cell(cell);
            orvale_core::models::supports(world.get_block(s[0], s[1], s[2]), a)
        });
        model::choose(block, hit.normal, dir, |a| held[a.index()])?
    } else {
        // A log lies along the face it is set against (a top or bottom face keeps it upright).
        terrane_core::block::oriented(block, hit.normal)
    };
    // A model is walked through; so is water, which the player swims in. Only a solid block cannot go into the body.
    let walk_through =
        model::is_model(placed) || orvale_core::blocks::def(placed).is_some_and(|d| !d.solid);
    if cell[1] < LOWEST_EDIT_Y
        || (!walk_through && overlaps_player(cell, eye))
        || !may_place(world, cell, placed)
    {
        if place_log() {
            eprintln!(
                "place: refused at {cell:?}: floor {} overlap {} may_place {} (cell holds {})",
                cell[1] < LOWEST_EDIT_Y,
                !walk_through && overlaps_player(cell, eye),
                may_place(world, cell, placed),
                world.get_block(cell[0], cell[1], cell[2])
            );
        }
        return None;
    }
    world.set_block(cell[0], cell[1], cell[2], placed);
    remesh(sent, cell);
    Some(cell)
}

/// `TERRANE_PLACE_LOG=1` prints what each place click did on the world thread (and why it was refused).
fn place_log() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_PLACE_LOG").as_deref() == Ok("1"))
}

/// Does what a held tool or bucket does to the cell the eye's ray meets. Returns the cell that changed, or `None` when
/// nothing changed: the aim meets nothing tillable, no water is in reach, or the cell above a till is not open.
fn use_on(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    eye: [f32; 3],
    dir: [f32; 3],
    kind: UseKind,
    uses: Uses,
    reach: f32,
) -> Option<[i32; 3]> {
    match kind {
        UseKind::Plant(index) => {
            let crop = *orvale_core::crops::Crop::ALL.get(usize::from(index))?;
            // Seeds go in the open cell above tilled dirt, wet or dry. A generated plant there is removed first.
            let hit = edit_hit(world, eye, dir, reach)?;
            if !orvale_core::farming::is_tilled(hit.id) {
                return None;
            }
            let [x, y, z] = hit.block;
            if world.get_block(x, y + 1, z) != AIR {
                return None;
            }
            let sprout = orvale_core::farming::crop_block(crop, 0)?;
            world.remove_plant(x, y + 1, z);
            world.set_block(x, y + 1, z, sprout);
            remesh(sent, [x, y + 1, z]);
            Some([x, y + 1, z])
        }
        UseKind::BoneMeal => {
            if let Some(cell) = feed_bush(world, sent, eye, dir, uses, reach, true) {
                return Some(cell);
            }
            if let Some(cell) = use_on(world, sent, eye, dir, UseKind::Fertilize, uses, reach) {
                return Some(cell);
            }
            let hit = edit_hit(world, eye, dir, reach)?;
            if !orvale_core::blocks::def(hit.id)
                .is_some_and(|d| orvale_core::farming::blooms_on(d.name))
            {
                return None;
            }
            let mut first = None;
            for ([dx, dz], name) in orvale_core::farming::bloom(hit.block, uses.tick, uses.nonce) {
                let [x, y, z] = [hit.block[0] + dx, hit.block[1], hit.block[2] + dz];
                let on_turf = orvale_core::blocks::def(world.get_block(x, y, z))
                    .is_some_and(|d| orvale_core::farming::blooms_on(d.name));
                if !on_turf || world.get_block(x, y + 1, z) != AIR {
                    continue;
                }
                let Some(id) = orvale_core::blocks::REGISTRY.id_of(name) else {
                    continue;
                };
                world.remove_plant(x, y + 1, z);
                world.set_block(x, y + 1, z, id);
                remesh(sent, [x, y + 1, z]);
                first.get_or_insert([x, y + 1, z]);
            }
            first
        }
        UseKind::Fertilize => {
            if let Some(cell) = feed_bush(world, sent, eye, dir, uses, reach, false) {
                return Some(cell);
            }
            // The aim meets either the crop itself (when a crop is a target) or the tilled dirt under it.
            let hit = edit_hit(world, eye, dir, reach)?;
            let [x, y, z] = hit.block;
            let cell = if orvale_core::farming::crop_stage(hit.id).is_some() {
                hit.block
            } else {
                [x, y + 1, z]
            };
            let stage =
                orvale_core::farming::crop_stage(world.get_block(cell[0], cell[1], cell[2]))?;
            let (new, moved) = orvale_core::crops::fertilize(stage, cell, uses.tick, uses.nonce);
            if moved == 0 {
                return None;
            }
            let here = world.get_block(cell[0], cell[1], cell[2]);
            let id = orvale_core::farming::crop_at_stage(here, new)?;
            world.set_block(cell[0], cell[1], cell[2], id);
            remesh(sent, cell);
            Some(cell)
        }
        UseKind::Till | UseKind::TillDamp => {
            let hit = edit_hit(world, eye, dir, reach)?;
            let name = orvale_core::blocks::def(hit.id)?.name;
            if !orvale_core::farming::tillable(name) {
                return None;
            }
            let [x, y, z] = hit.block;
            if world.get_block(x, y + 1, z) != AIR {
                return None;
            }
            let wet =
                orvale_core::farming::hydrated_by(hit.block, |p| world.get_block(p[0], p[1], p[2]));
            let turned = if kind == UseKind::TillDamp {
                orvale_core::farming::damp_id()
            } else {
                orvale_core::farming::tilled_for(wet)
            };
            world.set_block(x, y, z, turned);
            remesh(sent, hit.block);
            Some(hit.block)
        }
        UseKind::Scoop => {
            // Water is not a ray target, so walk the ray up to the first solid block and take the first water in it.
            let along = ray::cast(world, eye, dir, reach).map_or(reach, |h| h.distance);
            let mut t = 0.0_f32;
            while t <= along {
                let cell = [0, 1, 2].map(|a| (eye[a] + dir[a] * t).floor() as i32);
                // Only a source fills a bucket, as in Minecraft: flowing water is not scooped (it would only run back).
                let here = world.get_block(cell[0], cell[1], cell[2]);
                if terrane_core::block::is_water(here) && !terrane_core::block::is_flow(here) {
                    world.set_block(cell[0], cell[1], cell[2], AIR);
                    remesh(sent, cell);
                    return Some(cell);
                }
                t += 0.05;
            }
            None
        }
        // A rest is answered in the command loop (`Msg::Rest`): it changes no block.
        UseKind::Rest => None,
        UseKind::Ignite | UseKind::Snuff => {
            let hit = ray::cast(world, eye, dir, reach).filter(|h| h.normal != [0; 3])?;
            let to = if kind == UseKind::Ignite {
                orvale_core::candles::lit(hit.id)
            } else {
                orvale_core::candles::snuffed(hit.id)
            }?;
            world.set_block(hit.block[0], hit.block[1], hit.block[2], to);
            remesh(sent, hit.block);
            Some(hit.block)
        }
        UseKind::Door => {
            let hit = ray::cast(world, eye, dir, reach).filter(|h| h.normal != [0; 3]);
            let cell = match hit {
                // A cake loses a slice: the next state, or nothing after the last. The app starts the meal (`Msg::Ate`).
                Some(h) if orvale_core::cake::is_cake(h.id) => {
                    let next = orvale_core::cake::eaten(h.id).flatten().unwrap_or(AIR);
                    world.set_block(h.block[0], h.block[1], h.block[2], next);
                    remesh(sent, h.block);
                    ATE.with(|a| a.set(true));
                    ATE_FOOD.with(|a| a.set(orvale_core::cake::slice_food(h.id)));
                    return Some(h.block);
                }
                // A cherry bush with fruit is picked: it goes back to grown, and the world reports the pick.
                Some(h) if orvale_core::cherry_bush::has_fruit(h.id) => {
                    let grown = orvale_core::cherry_bush::stage_id(orvale_core::cherry_bush::GROWN);
                    world.set_block(h.block[0], h.block[1], h.block[2], grown);
                    remesh(sent, h.block);
                    PICKED.with(|p| p.set(Some((h.id, h.block))));
                    return Some(h.block);
                }
                // A hanging fruit is shaken loose: it comes down (the world reports it as a break) and its stalk stays.
                Some(h) if orvale_core::orchard::is_fruiting(h.id) => {
                    world.set_block(
                        h.block[0],
                        h.block[1],
                        h.block[2],
                        orvale_core::orchard::spent_of(h.id).unwrap_or(h.id),
                    );
                    remesh(sent, h.block);
                    PICKED.with(|p| p.set(Some((h.id, h.block))));
                    return Some(h.block);
                }
                // A fence gate turns its leaf (the picture is queued; `UseKind::Door` hands it on).
                Some(h) if orvale_core::fence_gates::is_gate(h.id) => {
                    return orvale_core::fence_gates::toggle(
                        world,
                        &mut |c| remesh(sent, c),
                        h.block,
                        Some(eye),
                    );
                }
                // A trapdoor turns about its hinge (the picture is queued, as for a gate).
                Some(h) if orvale_core::trapdoors::is_trapdoor(h.id) => {
                    return orvale_core::trapdoors::toggle(
                        world,
                        &mut |c| remesh(sent, c),
                        h.block,
                    );
                }
                Some(h) if orvale_core::doors::is_door(h.id) => h.block,
                // The gap between an open double door's leaves is a hit area of its own.
                other => orvale_core::door_edits::seam_hit(
                    world,
                    eye,
                    dir,
                    other.map_or(reach, |h| h.distance),
                )?,
            };
            orvale_core::door_edits::toggle(world, &mut |c| remesh(sent, c), cell)
        }
        UseKind::Pour => place_block(
            world,
            sent,
            eye,
            dir,
            terrane_core::block::Block::Water as BlockId,
            reach,
        ),
    }
}

/// Whether flowing water that just changed at `c` came down onto something: `c` is a falling cell (amount 8 with
/// water over it) that rests on ground or still water, and how many blocks of falling water stand over it (at least 1,
/// at most 32). None when it is not a landing.
fn landed_after_fall(world: &mut World, c: [i32; 3]) -> Option<u8> {
    use terrane_core::block::{flow_amount, is_flow, is_water, FLOW_LEVELS};
    let b = world.get_block(c[0], c[1], c[2]);
    if flow_amount(b) != Some(FLOW_LEVELS) || !is_water(world.get_block(c[0], c[1] + 1, c[2])) {
        return None;
    }
    let below = world.get_block(c[0], c[1] - 1, c[2]);
    if below == AIR || is_flow(below) {
        return None;
    }
    // The flowing cells over it: a spill off a one-block ledge has one, the cell it spilled from.
    let mut fell = 0u8;
    while fell < 32 && is_flow(world.get_block(c[0], c[1] + 1 + fell as i32, c[2])) {
        fell += 1;
    }
    Some(fell.max(1))
}

/// The clock a use or a growth check reads: game ticks (20 a second) since the world started.
fn now_tick(clock: Instant) -> u64 {
    clock.elapsed().as_millis() as u64 / 50 + SKIPPED_TICKS.load(Ordering::Relaxed)
}

/// Game ticks a scripted run has jumped ahead (`tick skip`), so growth that takes minutes can be checked in seconds.
pub(crate) static SKIPPED_TICKS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

/// Bone meal or fertilizer on the cherry bush the aim meets (`cherry_bush::feed`). A use on a bush that is not yet
/// ripe takes the meal even when the roll moves it nowhere, as bone meal does; a ripe bush refuses it.
fn feed_bush(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    eye: [f32; 3],
    dir: [f32; 3],
    uses: Uses,
    reach: f32,
    bone_meal: bool,
) -> Option<[i32; 3]> {
    let hit = ray::cast(world, eye, dir, reach).filter(|h| h.normal != [0; 3])?;
    if let Some((k, stage)) = orvale_core::saplings::kind_of(hit.id) {
        let (new, moved) =
            orvale_core::saplings::feed(stage, hit.block, uses.tick, uses.nonce, bone_meal);
        if moved > 0 {
            set_sapling_stage(world, sent, hit.block, k, new);
        }
        return Some(hit.block);
    }
    let stage = orvale_core::cherry_bush::stage_of(hit.id)?;
    if stage >= orvale_core::cherry_bush::RIPE {
        return None;
    }
    let (new, moved) =
        orvale_core::cherry_bush::feed(stage, hit.block, uses.tick, uses.nonce, bone_meal);
    if moved > 0 {
        let [x, y, z] = hit.block;
        world.set_block(x, y, z, orvale_core::cherry_bush::stage_id(new));
        remesh(sent, hit.block);
    }
    Some(hit.block)
}

/// Puts the sapling of kind `k` at `cell` at `stage`; at `TREE` it becomes the tree, when there is room (when there is
/// none it stays a young sapling and waits). Returns whether the world changed.
fn set_sapling_stage(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    cell: [i32; 3],
    k: usize,
    stage: u8,
) -> bool {
    use orvale_core::saplings as sp;
    if stage < sp::TREE {
        world.set_block(cell[0], cell[1], cell[2], sp::stage_id(k, stage));
        remesh(sent, cell);
        return true;
    }
    let Some(blocks) = sp::plan_tree(k, cell, &mut |x, y, z| world.get_block(x, y, z)) else {
        // No room: a sprout still reaches the young stage.
        if world.get_block(cell[0], cell[1], cell[2]) != sp::stage_id(k, sp::YOUNG) {
            world.set_block(cell[0], cell[1], cell[2], sp::stage_id(k, sp::YOUNG));
            remesh(sent, cell);
            return true;
        }
        return false;
    };
    for ([x, y, z], id) in blocks {
        world.remove_plant(x, y, z);
        world.set_block(x, y, z, id);
        remesh(sent, [x, y, z]);
    }
    true
}

/// One growth check of the saplings in the loaded full-detail chunks near `cam`, from `from` (exclusive) to `to`.
/// Returns whether any changed.
fn grow_saplings(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    cam: [i32; 3],
    from: u64,
    to: u64,
) -> bool {
    use orvale_core::saplings as sp;
    let cs = terrane_core::CS as i32;
    let mut found: Vec<([i32; 3], usize, u8)> = Vec::new();
    let (ccx, ccz) = (cam[0].div_euclid(cs), cam[2].div_euclid(cs));
    for p in world.loaded_positions() {
        if p.lod != 0 || (p.x - ccx).abs() > sp::GROW_REACH || (p.z - ccz).abs() > sp::GROW_REACH {
            continue;
        }
        let chunk = world.chunk(p);
        if !chunk.palette.iter().any(|&b| sp::is_sapling(b)) {
            continue;
        }
        for ly in 0..cs {
            for lz in 0..cs {
                for lx in 0..cs {
                    let b = chunk.get(terrane_core::chunk::idx(
                        lx as usize,
                        ly as usize,
                        lz as usize,
                    ));
                    if let Some((k, s)) = sp::kind_of(b) {
                        found.push(([p.x * cs + lx, p.y * cs + ly, p.z * cs + lz], k, s));
                    }
                }
            }
        }
    }
    let mut changed = false;
    for (cell, k, stage) in found {
        let next = sp::grow(stage, cell, from, to);
        if next != stage && set_sapling_stage(world, sent, cell, k, next) {
            changed = true;
        }
    }
    changed
}

/// Where a use happens in time and in order: the tick it is at, and a count of uses so far, so two fertilizer uses in
/// the same tick still differ.
#[derive(Clone, Copy)]
struct Uses {
    tick: u64,
    nonce: u64,
}

thread_local! {
    /// Whether the last `UseKind::Door` ate a slice off a carrot cake.
    static ATE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The slice food of the sweet that last lost a slice.
    static ATE_FOOD: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
    /// The cherry bush the last `UseKind::Door` picked (its block before the pick, and its cell).
    static PICKED: std::cell::Cell<Option<(BlockId, [i32; 3])>> = const { std::cell::Cell::new(None) };
}

/// One growth check of the cherry bushes in the loaded chunks within `cherry_bush::GROW_REACH` chunks of `cam`, from `from` (exclusive) to `to`: each bush moves as
/// `cherry_bush::grow` says. Chunks with no bush in their palette are skipped. Returns whether any bush changed.
fn grow_bushes(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    cam: [i32; 3],
    from: u64,
    to: u64,
) -> bool {
    use orvale_core::cherry_bush as cb;
    let cs = terrane_core::CS as i32;
    let mut found: Vec<([i32; 3], u8)> = Vec::new();
    let (ccx, ccz) = (cam[0].div_euclid(cs), cam[2].div_euclid(cs));
    // The stage ids are consecutive: a cell is a growing bush when `id - young` is below the last stage.
    let young = cb::stage_id(0);
    let growing = |b: BlockId| b.wrapping_sub(young) < BlockId::from(cb::RIPE);
    for p in world.loaded_positions() {
        // Bushes are full-detail blocks, and only those near the player grow, which bounds the scan.
        if p.lod != 0 || (p.x - ccx).abs() > cb::GROW_REACH || (p.z - ccz).abs() > cb::GROW_REACH {
            continue;
        }
        let chunk = world.chunk(p);
        // Only bushes that can still grow are worth a scan: a chunk of ripe bushes (most of the wild) is skipped.
        if !chunk.palette.iter().any(|&b| growing(b)) {
            continue;
        }
        for ly in 0..cs {
            for lz in 0..cs {
                for lx in 0..cs {
                    let b = chunk.get(terrane_core::chunk::idx(
                        lx as usize,
                        ly as usize,
                        lz as usize,
                    ));
                    if growing(b) {
                        let s = (b - young) as u8;
                        found.push(([p.x * cs + lx, p.y * cs + ly, p.z * cs + lz], s));
                    }
                }
            }
        }
    }
    let mut changed = false;
    for (cell, stage) in found {
        let next = cb::grow(stage, cell, from, to);
        if next != stage {
            world.set_block(cell[0], cell[1], cell[2], cb::stage_id(next));
            remesh(sent, cell);
            changed = true;
        }
    }
    changed
}

/// A picked orchard fruit grows back (`orchard::regrow`): one look over the loaded full-detail chunks near `cam`,
/// skipping every chunk with no stalk in its palette. Returns whether any fruit grew.
fn regrow_fruit(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    cam: [i32; 3],
    from: u64,
    to: u64,
) -> bool {
    let cs = terrane_core::CS as i32;
    let stem = orvale_core::orchard::stems();
    let (ccx, ccz) = (cam[0].div_euclid(cs), cam[2].div_euclid(cs));
    let mut found: Vec<([i32; 3], BlockId)> = Vec::new();
    for p in world.loaded_positions() {
        let near = |a: i32, b: i32| (a - b).abs() <= orvale_core::cherry_bush::GROW_REACH;
        if p.lod != 0 || !near(p.x, ccx) || !near(p.z, ccz) {
            continue;
        }
        let chunk = world.chunk(p);
        if !chunk
            .palette
            .iter()
            .any(|&b| stem.iter().any(|&(k, _)| k == b))
        {
            continue;
        }
        for ly in 0..cs {
            for lz in 0..cs {
                for lx in 0..cs {
                    let b = chunk.get(terrane_core::chunk::idx(
                        lx as usize,
                        ly as usize,
                        lz as usize,
                    ));
                    if let Some(&(_, fruit)) = stem.iter().find(|&&(k, _)| k == b) {
                        found.push(([p.x * cs + lx, p.y * cs + ly, p.z * cs + lz], fruit));
                    }
                }
            }
        }
    }
    let mut changed = false;
    for (cell, fruit) in found {
        if orvale_core::orchard::regrow(cell, from, to) {
            world.set_block(cell[0], cell[1], cell[2], fruit);
            remesh(sent, cell);
            changed = true;
        }
    }
    changed
}

/// One growth check over every loaded chunk: each crop in `from`..=`to` advances as `crops::grow` says. A changed
/// crop is re-meshed. The result depends on each crop's cell and the two ticks alone, so the chunk order does not
/// matter. Returns whether any crop changed.
fn grow_crops(world: &mut World, sent: &mut HashSet<ChunkPos>, from: u64, to: u64) -> bool {
    let cs = terrane_core::CS as i32;
    let mut found: Vec<([i32; 3], u8)> = Vec::new();
    let mut tilled: Vec<[i32; 3]> = Vec::new();
    for p in world.loaded_positions() {
        let chunk = world.chunk(p);
        // A chunk with no crop or tilled block in its palette has nothing to read.
        if !chunk.palette.iter().any(|&b| {
            orvale_core::farming::crop_stage(b).is_some() || orvale_core::farming::is_tilled(b)
        }) {
            continue;
        }
        for ly in 0..cs {
            for lz in 0..cs {
                for lx in 0..cs {
                    let b = chunk.get(terrane_core::chunk::idx(
                        lx as usize,
                        ly as usize,
                        lz as usize,
                    ));
                    let cell = [p.x * cs + lx, p.y * cs + ly, p.z * cs + lz];
                    if let Some(stage) = orvale_core::farming::crop_stage(b) {
                        found.push((cell, stage));
                    } else if orvale_core::farming::is_tilled(b) {
                        tilled.push(cell);
                    }
                }
            }
        }
    }
    let (dry, wet) = orvale_core::farming::ids();
    let mut changed = false;
    // Dry tilled dirt with nothing growing in it: each check may give it back to plain dirt (`DRY_REVERT_CHANCE`).
    if let Some(dirt) = orvale_core::blocks::REGISTRY.id_of("dirt") {
        for cell in tilled {
            let [x, y, z] = cell;
            if world.get_block(x, y, z) != dry || world.get_block(x, y + 1, z) != AIR {
                continue;
            }
            if orvale_core::crops::unit(x, y, z, to, 0xD1) < orvale_core::crops::DRY_REVERT_CHANCE {
                world.set_block(x, y, z, dirt);
                remesh(sent, cell);
                changed = true;
            }
        }
    }
    for (cell, stage) in found {
        let [x, y, z] = cell;
        let ground = world.get_block(x, y - 1, z);
        // Rich soil (the Garden's) is watered like tilled dirt and speeds the crop (`garden_rules`); plain soil is as before.
        let rich = orvale_core::blocks::REGISTRY
            .id_of(orvale_core::garden_blocks::RICH_SOIL)
            .is_some_and(|r| r == ground);
        let hydrated = ground == wet
            || ground == orvale_core::farming::damp_id()
            || (rich
                && orvale_core::farming::hydrated([x, y - 1, z], |c| {
                    orvale_core::farming::water(world.get_block(c[0], c[1], c[2]))
                }));
        // Rice is a paddy crop: it also needs standing water beside it (`garden_rules::paddy_wet`).
        let hydrated = hydrated
            && orvale_core::farming::crop_of(world.get_block(x, y, z)).map_or(true, |(crop, _)| {
                !orvale_core::garden_rules::needs_paddy(crop)
                    || orvale_core::garden_rules::paddy_wet(cell, |c| {
                        orvale_core::farming::water(world.get_block(c[0], c[1], c[2]))
                    })
            });
        let next = match orvale_core::farming::crop_of(world.get_block(x, y, z)) {
            Some((crop, _)) if rich => orvale_core::crops::grow_with(
                stage,
                cell,
                from,
                to,
                hydrated,
                orvale_core::garden_rules::ticks_per_stage_now(crop),
            ),
            _ => orvale_core::crops::grow(stage, cell, from, to, hydrated),
        };
        if next != stage {
            let id = orvale_core::farming::crop_at_stage(world.get_block(x, y, z), next)
                .expect("a crop stage has a block");
            world.set_block(x, y, z, id);
            remesh(sent, cell);
            changed = true;
        }
    }
    changed
}

/// Chunks either side of the player (in x and z) that a snowfall burst may pick from, and in y above and below.
const SNOW_REACH: i32 = 2;
/// Tries per burst when it snows lightly and fully, and when snow thaws. Each burst is inside one chunk, so it costs
/// one remesh however many tries land.
const SNOW_TRIES: (u32, u32) = (96, 480);
const THAW_TRIES: u32 = 360;

/// One burst of snow weather (`Cmd::Snowfall`): picks one loaded chunk column near `eye`, then tries random columns in
/// it. In a place that may snow, a snowing sky adds a layer on the first open top it finds (`snow_layers::lay`); where
/// it is not cold and does not always snow, snow already lying thins by a layer (`snow_layers::melt`). Never loads or
/// generates a chunk. Returns whether any block changed.
fn snowfall(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    eye: [f32; 3],
    snow: f32,
    cold: bool,
    local: fn(terrane_core::terrain::Biome) -> terrane_core::weather::Local,
    seed: u64,
) -> bool {
    let laying = snow > 0.05;
    if !laying && cold {
        return false;
    }
    let cs = terrane_core::CS as i32;
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng >> 11) as u32
    };
    let (ex, ey, ez) = (
        (eye[0].floor() as i32).div_euclid(cs),
        (eye[1].floor() as i32).div_euclid(cs),
        (eye[2].floor() as i32).div_euclid(cs),
    );
    let span = (SNOW_REACH * 2 + 1) as u32;
    let (cx, cz) = (
        ex - SNOW_REACH + (next() % span) as i32,
        ez - SNOW_REACH + (next() % span) as i32,
    );
    // The chunks of the picked column that are in memory, tallest first.
    let column: Vec<ChunkPos> = (ey - 2..=ey + 1)
        .rev()
        .map(|y| ChunkPos::new(0, cx, y, cz))
        .filter(|&p| world.is_loaded(p))
        .collect();
    let Some(top) = column.first().copied() else {
        return false;
    };
    // Thawing has nothing to do in a column that holds no snow layer.
    if !laying
        && !column.iter().any(|&p| {
            world
                .chunk(p)
                .palette
                .iter()
                .any(|&b| orvale_core::snow_layers::is_layer(b))
        })
    {
        return false;
    }
    let tries = if laying {
        SNOW_TRIES.0 + ((SNOW_TRIES.1 - SNOW_TRIES.0) as f32 * snow.clamp(0.0, 1.0)) as u32
    } else {
        THAW_TRIES
    };
    let mut changed = false;
    for _ in 0..tries {
        let (x, z) = (
            cx * cs + (next() % cs as u32) as i32,
            cz * cs + (next() % cs as u32) as i32,
        );
        // The first thing from the top of the loaded column down: the open top of this spot.
        let mut found = None;
        let (hi, lo) = (top.y * cs + cs - 1, column.last().map_or(0, |p| p.y * cs));
        for y in (lo..=hi).rev() {
            if !world.is_loaded(ChunkPos::new(0, cx, y.div_euclid(cs), cz)) {
                break;
            }
            let b = world.get_block(x, y, z);
            if b != AIR {
                found = Some((y, b));
                break;
            }
        }
        let Some((y, block)) = found else { continue };
        let place = local(world.gen.terrain.column(x, z, 0).biome);
        if place.never_snow {
            continue;
        }
        if laying && (cold || place.always_snow) {
            // The cell above an open top must be air: a layer on a ceiling's roof would hang in the open.
            if y + 1 > hi {
                continue;
            }
            if let Some(l) = orvale_core::snow_layers::lay(block) {
                let at = if l.above { y + 1 } else { y };
                world.set_block(x, at, z, l.block);
                remesh(sent, [x, at, z]);
                changed = true;
            }
        } else if !laying && !cold && !place.always_snow {
            if let Some(to) = orvale_core::snow_layers::melt(block) {
                world.set_block(x, y, z, to.unwrap_or(AIR));
                remesh(sent, [x, y, z]);
                changed = true;
            }
        }
    }
    changed
}

/// Tilled cells waiting to turn wet or dry, each with the instant it does.
type WetJobs = HashMap<[i32; 3], Instant>;

/// When a tilled cell `cell` turns after the water changed at `at`: a short step per block of distance, so wetness
/// visibly spreads outward tile by tile, plus a random part per cell (from its position and the clock) so the steps
/// do not all fall together.
fn wet_delay(at: [i32; 3], cell: [i32; 3], clock: Instant) -> Duration {
    let d = (cell[0] - at[0]).abs().max((cell[2] - at[2]).abs()) as u64;
    let ms = clock.elapsed().as_millis() as u64;
    let jitter = orvale_core::crops::unit(cell[0], cell[1], cell[2], ms, 0x5EED);
    Duration::from_millis(60 * (d + 1) + (jitter * 110.0) as u64)
}

/// Irrigation channels, and the little waterfalls between them, that should fill, drain, appear or vanish because of the
/// changed cell `at` get a job, due later the farther they are, so the water seems to run down the channel and over
/// each fall. Does nothing unless a channel is at, beside or (through clear cells) below `at`.
fn schedule_channels(world: &mut World, jobs: &mut WetJobs, at: [i32; 3], clock: Instant) {
    use orvale_core::irrigation::{is_channel, is_fall, pending, FALL_MAX};
    const SIDES: [[i32; 3]; 7] = [
        [0, 0, 0],
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    let mut seeds: Vec<[i32; 3]> = SIDES
        .iter()
        .map(|d| [at[0] + d[0], at[1] + d[1], at[2] + d[2]])
        .filter(|p| is_channel(world.get_block(p[0], p[1], p[2])))
        .collect();
    // A fall column: the first channel below `at` through air or ribbon.
    for m in 1..=FALL_MAX {
        let p = [at[0], at[1] - m, at[2]];
        let b = world.get_block(p[0], p[1], p[2]);
        if is_channel(b) {
            seeds.push(p);
        }
        if b != AIR && !is_fall(b) {
            break;
        }
    }
    // Water (or the air over it) may be what a fall lands in: the channels that drop onto this spot stand in the
    // columns beside it, anywhere above.
    let here = world.get_block(at[0], at[1], at[2]);
    if terrane_core::block::is_water(here) || here == AIR || is_fall(here) {
        for d in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            for m in 0..=FALL_MAX {
                let p = [at[0] + d[0], at[1] + m, at[2] + d[1]];
                if is_channel(world.get_block(p[0], p[1], p[2])) {
                    seeds.push(p);
                    break;
                }
            }
        }
    }
    if seeds.is_empty() {
        return;
    }
    for t in pending(|p| world.get_block(p[0], p[1], p[2]), &seeds) {
        jobs.entry(t)
            .or_insert_with(|| Instant::now() + wet_delay(at, t, clock));
    }
}

/// Every tilled cell in reach of the changed cell `at` that would change state gets a job, due at `wet_delay`. A job
/// already waiting keeps its time, so a steady stream of changes does not push a cell back forever.
fn schedule_wetness(world: &mut World, jobs: &mut WetJobs, at: [i32; 3], clock: Instant) {
    schedule_channels(world, jobs, at, clock);
    let r = orvale_core::farming::HYDRATION_RADIUS;
    for dy in -1..=1 {
        for dz in -r..=r {
            for dx in -r..=r {
                let t = [at[0] + dx, at[1] + dy, at[2] + dz];
                let id = world.get_block(t[0], t[1], t[2]);
                if !orvale_core::farming::is_tilled(id) || id == orvale_core::farming::damp_id() {
                    continue;
                }
                let wet =
                    orvale_core::farming::hydrated_by(t, |p| world.get_block(p[0], p[1], p[2]));
                if orvale_core::farming::tilled_for(wet) != id {
                    jobs.entry(t)
                        .or_insert_with(|| Instant::now() + wet_delay(at, t, clock));
                }
            }
        }
    }
}

/// Applies the wetness jobs that are due at `now`. Each cell is checked again first, so a job whose water has gone
/// does nothing. Returns whether any cell changed.
fn apply_wetness(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    jobs: &mut WetJobs,
    now: Instant,
) -> bool {
    let due: Vec<[i32; 3]> = jobs
        .iter()
        .filter(|(_, &at)| at <= now)
        .map(|(&cell, _)| cell)
        .collect();
    let mut changed = false;
    for cell in due {
        jobs.remove(&cell);
        changed |= rehydrate_cell(world, sent, cell);
    }
    changed
}

/// Sets one tilled cell to the wet or dry block its water says, now. Returns whether it changed.
fn rehydrate_cell(world: &mut World, sent: &mut HashSet<ChunkPos>, t: [i32; 3]) -> bool {
    let id = world.get_block(t[0], t[1], t[2]);
    // A channel fills or drains with the water along its run, and a fall ribbon appears or vanishes with its feeder.
    if let Some(want) = orvale_core::irrigation::change(|p| world.get_block(p[0], p[1], p[2]), t) {
        world.set_block(t[0], t[1], t[2], want);
        remesh(sent, t);
        return true;
    }
    if !orvale_core::farming::is_tilled(id) || id == orvale_core::farming::damp_id() {
        return false;
    }
    let wet = orvale_core::farming::hydrated_by(t, |p| world.get_block(p[0], p[1], p[2]));
    let want = orvale_core::farming::tilled_for(wet);
    if want == id {
        return false;
    }
    world.set_block(t[0], t[1], t[2], want);
    remesh(sent, t);
    true
}

/// Someone walked or landed on the tilled dirt at `cell`. With chance `chance` the dirt goes back to plain dirt and a
/// crop above it is uprooted. `roll` makes each step its own draw. Returns whether the cell changed.
fn trample(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    cell: [i32; 3],
    chance: f32,
    roll: u64,
) -> bool {
    let [x, y, z] = cell;
    if !orvale_core::farming::is_tilled(world.get_block(x, y, z)) {
        return false;
    }
    if orvale_core::farming::crop_draw(cell, roll) >= chance {
        return false;
    }
    let Some(dirt) = orvale_core::blocks::REGISTRY.id_of("dirt") else {
        return false;
    };
    world.set_block(x, y, z, dirt);
    remesh(sent, cell);
    let above = [x, y + 1, z];
    if orvale_core::farming::crop_stage(world.get_block(x, y + 1, z)).is_some() {
        world.set_block(x, y + 1, z, AIR);
        remesh(sent, above);
    }
    true
}

/// Tilled dirt near the changed cell `at` turns wet or dry as the water around it changes. Every tilled cell in reach
/// of `at` (its layer and the one above, within `HYDRATION_RADIUS`) is checked, and the ones whose state changed are
/// re-meshed. Returns whether any changed.
#[cfg(test)]
fn rehydrate(world: &mut World, sent: &mut HashSet<ChunkPos>, at: [i32; 3]) -> bool {
    let r = orvale_core::farming::HYDRATION_RADIUS;
    let mut changed = false;
    for dy in 0..=1 {
        for dz in -r..=r {
            for dx in -r..=r {
                let t = [at[0] + dx, at[1] + dy, at[2] + dz];
                let id = world.get_block(t[0], t[1], t[2]);
                if !orvale_core::farming::is_tilled(id) {
                    continue;
                }
                let wet =
                    orvale_core::farming::hydrated_by(t, |p| world.get_block(p[0], p[1], p[2]));
                let want = orvale_core::farming::tilled_for(wet);
                if want != id {
                    world.set_block(t[0], t[1], t[2], want);
                    remesh(sent, t);
                    changed = true;
                }
            }
        }
    }
    changed
}

/// Places slab block `block` (any half of the slab of `base`) for the aim `hit`. The half comes from the face: the top
/// of a block asks for a bottom slab, its underside for a top slab, and a side for the half the aim crosses it in.
/// Aimed at the open flat face of a slab of the same kind (the top of a bottom slab, the underside of a top slab), or
/// at a cell that already holds the other half, the two halves become the whole block (the double slab). Returns the
/// cell that changed, or `None` when nothing was placed.
fn place_slab(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    eye: [f32; 3],
    dir: [f32; 3],
    hit: &Hit,
    cell: [i32; 3],
    base: BlockId,
) -> Option<[i32; 3]> {
    use terrane_core::block::SlabHalf::{Bottom, Top};
    let carp = orvale_core::carpentry::slab_of;
    // The half: where the aim crosses the face, for a side face.
    let half = match hit.normal {
        [0, 1, 0] => Bottom,
        [0, -1, 0] => Top,
        _ => {
            let len = dir.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
            let y = eye[1] + dir[1] / len * hit.distance;
            if y - cell[1] as f32 >= 0.5 {
                Top
            } else {
                Bottom
            }
        }
    };
    let mut whole = |world: &mut World, at: [i32; 3]| {
        if overlaps_player(at, eye) {
            return None;
        }
        world.set_block(at[0], at[1], at[2], base);
        remesh(sent, at);
        Some(at)
    };
    // The aim is on the open flat face of a slab of this kind: the two halves meet.
    if let Some((b, h)) = carp(hit.id) {
        if b == base && matches!((hit.normal, h), ([0, 1, 0], Bottom) | ([0, -1, 0], Top)) {
            return whole(world, hit.block);
        }
    }
    let here = world.get_block(cell[0], cell[1], cell[2]);
    if let Some((b, h)) = carp(here) {
        // The cell already holds one half: the other half completes the block.
        return (b == base && h != half)
            .then(|| whole(world, cell))
            .flatten();
    }
    let id = orvale_core::carpentry::slab_id(base, half)?;
    if cell[1] < LOWEST_EDIT_Y || overlaps_player(cell, eye) || !may_place(world, cell, id) {
        return None;
    }
    world.set_block(cell[0], cell[1], cell[2], id);
    remesh(sent, cell);
    Some(cell)
}

/// Whether `block` may go into `cell`. A cube goes into air or water. A plant (a cross-shaped block) goes into air
/// only, and only on ground: the block under the cell must be earth (grass, dirt, path and the like), so a flower
/// never hangs in the air, floats on water or stands on stone. An id past the block table is never placed.
fn may_place(world: &mut World, cell: [i32; 3], block: BlockId) -> bool {
    let Some(def) = orvale_core::blocks::def(block) else {
        return false;
    };
    let here = world.get_block(cell[0], cell[1], cell[2]);
    if def.shape == Shape::Model {
        // Only into open air: a model is not placed into water or into another block.
        return here == AIR;
    }
    if def.shape == Shape::Cross {
        if here != AIR {
            return false;
        }
        let below = world.get_block(cell[0], cell[1] - 1, cell[2]);
        // A carpet lies on any solid block (Nate, 19 Dec 2026); other plants need earth.
        if orvale_core::dyes::is_carpet(block) {
            return orvale_core::blocks::def(below).is_some_and(|d| d.solid);
        }
        orvale_core::blocks::def(below).is_some_and(|d| d.material == Material::Earth)
    } else {
        here == AIR || terrane_core::block::is_water(here)
    }
}

/// Whether the cell overlaps the player's body: a `HALF_WIDTH` square from the feet up to `HEIGHT`, with the eye
/// `EYE_HEIGHT` above the feet. The sizes come from the player module, so they stay in step with the body.
fn overlaps_player(cell: [i32; 3], eye: [f32; 3]) -> bool {
    let feet = [eye[0], eye[1] - EYE_HEIGHT, eye[2]];
    let c = cell.map(|v| v as f32);
    let overlap = |lo: f32, hi: f32, at: f32| at < hi && at + 1.0 > lo;
    overlap(feet[0] - HALF_WIDTH, feet[0] + HALF_WIDTH, c[0])
        && overlap(feet[1], feet[1] + HEIGHT, c[1])
        && overlap(feet[2] - HALF_WIDTH, feet[2] + HALF_WIDTH, c[2])
}

/// Take the chunks a change at `block` can affect out of `sent`, so the next pass meshes them again.
/// Flowing-water cell checks per pass of the worker loop. The result does not depend on this number (see the
/// `fluid` tests in terrane_core); a larger one settles water sooner and spends more of the worker's time on it.
const FLUID_BUDGET: usize = 4096;

pub(crate) fn remesh(sent: &mut HashSet<ChunkPos>, block: [i32; 3]) {
    for p in edit::touched(block[0], block[1], block[2]) {
        sent.remove(&p);
    }
}

thread_local! {
    /// The light signature (`mesher::light_sig`) of each finest lit chunk, as last meshed on this thread (the
    /// world thread).
    static SIGS: std::cell::RefCell<HashMap<ChunkPos, Box<crate::mesher::LightSig>>> = std::cell::RefCell::new(HashMap::new());
    /// Cells where the light can have changed since the last pass: the chunks within reach of them mesh again.
    static RELIGHT: std::cell::RefCell<Vec<[i32; 3]>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The finest chunks covering the cells within `REACH` of `block` on every axis (at most eight).
fn light_box(block: [i32; 3]) -> impl Iterator<Item = ChunkPos> {
    let r = terrane_core::light::REACH as i32;
    let c = terrane_core::CS as i32;
    let span = |a: usize| (block[a] - r).div_euclid(c)..=(block[a] + r).div_euclid(c);
    let mut out = Vec::with_capacity(8);
    for y in span(1) {
        for z in span(2) {
            for x in span(0) {
                out.push(ChunkPos::new(0, x, y, z));
            }
        }
    }
    out.into_iter()
}

fn relight_box(sent: &mut HashSet<ChunkPos>, block: [i32; 3]) {
    for p in light_box(block) {
        sent.remove(&p);
    }
}

/// Records the light signature of a finest chunk just meshed. Where a box of it differs from the last mesh of the
/// same chunk (a wall built or opened, a source placed, broken or lit), the box's eight corners are queued for
/// `take_relight`, which covers every chunk within reach of any cell in the box. A chunk meshed for the first time
/// queues nothing: its neighbours were meshed with the same blocks. Edits that leave the signature as it was (a crop
/// growing, a block swapped for one that passes light the same way) relight nothing, which keeps a busy village from
/// re-meshing every lit chunk around it.
fn note_light_sig(pos: ChunkPos, sig: Option<&crate::mesher::LightSig>) {
    use crate::mesher::{SIG_EDGE, SIG_N};
    if pos.lod != 0 {
        return;
    }
    SIGS.with(|m| {
        let mut m = m.borrow_mut();
        let Some(sig) = sig else {
            m.remove(&pos);
            return;
        };
        if let Some(old) = m.get(&pos) {
            let cs = terrane_core::CS as i32;
            let e = SIG_EDGE as i32;
            for (i, (a, b)) in old.iter().zip(sig.iter()).enumerate() {
                if a == b {
                    continue;
                }
                let bx = [
                    (i % SIG_N) as i32,
                    (i / (SIG_N * SIG_N)) as i32,
                    ((i / SIG_N) % SIG_N) as i32,
                ];
                let lo = [
                    pos.x * cs + bx[0] * e,
                    pos.y * cs + bx[1] * e,
                    pos.z * cs + bx[2] * e,
                ];
                RELIGHT.with(|r| {
                    let mut r = r.borrow_mut();
                    for k in 0..8 {
                        r.push([
                            lo[0] + if k & 1 != 0 { e - 1 } else { 0 },
                            lo[1] + if k & 2 != 0 { e - 1 } else { 0 },
                            lo[2] + if k & 4 != 0 { e - 1 } else { 0 },
                        ]);
                    }
                });
            }
        }
        m.insert(pos, Box::new(*sig));
    });
}

/// Forgets a chunk that left the view, so the map stays the size of the view.
fn forget_lights(pos: ChunkPos) {
    SIGS.with(|m| m.borrow_mut().remove(&pos));
}

/// Takes the chunks around changed light sources out of `sent`, so they mesh again with the new light. True when
/// any were taken.
fn take_relight(sent: &mut HashSet<ChunkPos>) -> bool {
    let cells = RELIGHT.with(|r| std::mem::take(&mut *r.borrow_mut()));
    for c in &cells {
        relight_box(sent, *c);
    }
    !cells.is_empty()
}

/// Whether the ground of `s`, a chunk that has left the selection, is drawn by the chunks that replace it: the first
/// wanted chunk over it at a coarser level is sent, or else every wanted chunk inside it, at any finer level, is sent.
/// Ground no wanted chunk covers (it left the view altogether) needs nothing. `bounds` are the newest selection's
/// footprints: a part of `s` outside every finer footprint holds no wanted chunk, so it is not searched.
pub(crate) fn ground_drawn(
    s: ChunkPos,
    wanted: &HashSet<ChunkPos>,
    sent: &HashSet<ChunkPos>,
    bounds: &[lod::Bounds],
    levels: u8,
) -> bool {
    for l in s.lod + 1..levels {
        let sh = (l - s.lod) as u32;
        let a = ChunkPos::new(l, s.x >> sh, s.y >> sh, s.z >> sh);
        if wanted.contains(&a) {
            return sent.contains(&a);
        }
    }
    fn meets(c: ChunkPos, b: &lod::Bounds) -> bool {
        let size = (terrane_core::CS as i32 * c.cell()) as f32;
        let (ox, oy, oz) = c.origin();
        let lo = [ox as f32, oy as f32, oz as f32];
        (0..3).all(|a| lo[a] < b.hi[a] && lo[a] + size > b.lo[a])
    }
    fn down(
        r: ChunkPos,
        wanted: &HashSet<ChunkPos>,
        sent: &HashSet<ChunkPos>,
        bounds: &[lod::Bounds],
    ) -> bool {
        if r.lod == 0 {
            return true;
        }
        for o in 0..8 {
            let c = ChunkPos::new(
                r.lod - 1,
                r.x * 2 + (o & 1),
                r.y * 2 + ((o >> 1) & 1),
                r.z * 2 + ((o >> 2) & 1),
            );
            if wanted.contains(&c) {
                if !sent.contains(&c) {
                    return false;
                }
                continue;
            }
            // Wanted chunks of level l lie inside footprint l: none can be inside `c` if it meets no finer footprint.
            if !(0..c.lod as usize).any(|l| bounds.get(l).is_some_and(|b| meets(c, b))) {
                continue;
            }
            if !down(c, wanted, sent, bounds) {
                return false;
            }
        }
        true
    }
    down(s, wanted, sent, bounds)
}

/// After the first view, chunks whose drawn coarser chunk is blank (`under_blank`) build after every other chunk: a dive
/// from high up wants the finer ground below, not the empty air around the eye, which is nearer and used to go first.
/// Look-neutral (the same chunks, in another order). `TERRANE_BLANK_LAST=off` keeps the old order.
fn blank_last() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_BLANK_LAST").map_or(true, |v| v.trim() != "off"))
}

/// Chunks within this many blocks of the camera keep their place in the build order even under a blank coarser chunk:
/// the player's own air and cave chunks carry the collision bits.
const BLANK_NEAR: i64 = 64;

/// True when the nearest coarser chunk on screen over `p` (`masks`) drew nothing (`blank`), so `p` most likely draws
/// nothing either, and `p` is more than `BLANK_NEAR` blocks from the camera.
fn under_blank(
    p: ChunkPos,
    cam: (i32, i32, i32),
    masks: &HashMap<ChunkPos, [bool; 6]>,
    blank: &HashSet<ChunkPos>,
    levels: u8,
) -> bool {
    let (ox, oy, oz) = p.origin();
    let h = terrane_core::CS as i32 * p.cell() / 2;
    let c = [ox + h, oy + h, oz + h];
    let d = [
        (c[0] - cam.0) as i64,
        (c[1] - cam.1) as i64,
        (c[2] - cam.2) as i64,
    ];
    if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= BLANK_NEAR * BLANK_NEAR {
        return false;
    }
    for l in p.lod + 1..levels {
        let s = (terrane_core::CS as i32) << l;
        let a = ChunkPos::new(
            l,
            c[0].div_euclid(s),
            c[1].div_euclid(s),
            c[2].div_euclid(s),
        );
        if masks.contains_key(&a) {
            return blank.contains(&a);
        }
    }
    false
}

/// The camera's direction of travel, from the camera positions the world thread is sent, for the build order
/// (`lod::urgency_order_ahead`). `TERRANE_AHEAD=off` keeps it at zero (the plain `urgency_order`).
#[derive(Default)]
struct Motion {
    last: Option<([i32; 3], Instant)>,
    /// Smoothed velocity in blocks a second.
    vel: [f32; 3],
}

impl Motion {
    /// Below this speed (blocks a second) the camera counts as still.
    const MIN_SPEED: f32 = 8.0;
    /// Seconds the velocity is smoothed over.
    const SMOOTH: f32 = 0.5;

    fn saw(&mut self, p: [i32; 3]) {
        let now = Instant::now();
        if let Some((q, t)) = self.last {
            let dt = now.duration_since(t).as_secs_f32();
            if dt > 1e-3 {
                let k = (dt / Self::SMOOTH).min(1.0);
                for a in 0..3 {
                    let v = (p[a] - q[a]) as f32 / dt;
                    self.vel[a] += (v - self.vel[a]) * k;
                }
            }
        }
        self.last = Some((p, now));
    }

    /// Seconds of descent the rings are centred below the camera (`lead`).
    const LEAD_SECS: f32 = 1.0;
    /// The most the rings lead, in blocks: the finest ring is 4 to 5 chunks tall, so 48 keeps the camera well inside it.
    const LEAD_MAX: f32 = 48.0;
    /// No lead below this many blocks (a descent under 16 blocks a second: falling a few blocks, plain creative
    /// flight), so a speed that hovers near the threshold does not move the rings up and down.
    const LEAD_MIN: f32 = 16.0;

    /// How far below the camera the rings are centred in a fast descent, in blocks (zero otherwise, or with
    /// `TERRANE_RING_LEAD=off`): `LEAD_SECS` of the descent, at most `LEAD_MAX`. A dive then wants the finer ground below
    /// a second before it gets there; the air the lead gives up above the camera draws nothing.
    /// Only down: a sideways lead cost more than it gave (stream check, 13 Dec: fly34 front lag 0.61% to 0.19%, fly90
    /// unchanged, zigzag 0.15% to 2.54% as each turn faced the coarser side), and an upward one only coarsens the ground
    /// under a climb early.
    fn lead(&self) -> [i32; 3] {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if !*ON
            .get_or_init(|| std::env::var("TERRANE_RING_LEAD").map_or(true, |v| v.trim() != "off"))
        {
            return [0; 3];
        }
        let down = -self.vel[1] * Self::LEAD_SECS;
        if self.ahead() == [0.0; 3] || down < Self::LEAD_MIN {
            return [0; 3];
        }
        [0, -(down.min(Self::LEAD_MAX).round() as i32), 0]
    }

    /// The unit direction of travel, or zero when still (or no camera move for half a second).
    fn ahead(&self) -> [f32; 3] {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if !*ON.get_or_init(|| std::env::var("TERRANE_AHEAD").map_or(true, |v| v.trim() != "off")) {
            return [0.0; 3];
        }
        let fresh = self
            .last
            .is_some_and(|(_, t)| t.elapsed().as_secs_f32() < Self::SMOOTH);
        let speed = self.vel.iter().map(|v| v * v).sum::<f32>().sqrt();
        if !fresh || speed < Self::MIN_SPEED {
            return [0.0; 3];
        }
        self.vel.map(|v| v / speed)
    }
}

/// True when a chunk in `queued` covers some of the ground `s` covers. Each level's cells are aligned
/// to the level below, so the only candidates are the one coarser chunk that contains `s` and the finer
/// cells inside `s`. `top` is the coarsest level in `queued`. This replaces a scan of the whole queue
/// for every stale chunk, which was quadratic.
fn covered(s: ChunkPos, queued: &HashSet<ChunkPos>, top: u8) -> bool {
    for lod in 0..=top {
        if lod >= s.lod {
            let f = 1i32 << (lod - s.lod);
            let p = ChunkPos::new(lod, s.x.div_euclid(f), s.y.div_euclid(f), s.z.div_euclid(f));
            if queued.contains(&p) {
                return true;
            }
        } else {
            let f = 1i32 << (s.lod - lod);
            for x in s.x * f..(s.x + 1) * f {
                for y in s.y * f..(s.y + 1) * f {
                    for z in s.z * f..(s.z + 1) * f {
                        if queued.contains(&ChunkPos::new(lod, x, y, z)) {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

/// True when no chunk on screen (`masks` holds every one sent and not dropped, of any level up to `levels`) draws the
/// middle of `p`'s ground. Such a chunk is a hole until it arrives, so it builds before a refinement.
fn ground_is_bare(p: ChunkPos, masks: &HashMap<ChunkPos, [bool; 6]>, levels: u8) -> bool {
    let (ox, oy, oz) = p.origin();
    let h = terrane_core::CS as i32 * p.cell() / 2;
    let c = [ox + h, oy + h, oz + h];
    !(0..levels).any(|l| {
        let s = (terrane_core::CS as i32) << l;
        masks.contains_key(&ChunkPos::new(
            l,
            c[0].div_euclid(s),
            c[1].div_euclid(s),
            c[2].div_euclid(s),
        ))
    })
}

/// True when dropping `s` leaves wanted ground that nothing else draws: at some sample point of `s` (its centre and its
/// eight corners, each pulled in by one block), a chunk of the selection holds that point and no other sent chunk
/// (`masks`, any level up to `levels`) does. A drop of ground that left the view is not a hole. Testing only the centre
/// missed a drop that left one corner bare (audit 11 Dec, `AUDIT_CHUNKS_2026-12-11.md` #5). The scripted check
/// `expect holes` reads the running count.
fn opens_hole(
    s: ChunkPos,
    masks: &HashMap<ChunkPos, [bool; 6]>,
    wanted: &HashSet<ChunkPos>,
    levels: u8,
) -> bool {
    let (ox, oy, oz) = s.origin();
    let size = terrane_core::CS as i32 * s.cell();
    let h = size / 2;
    let lo = 1;
    let hi = size - 2;
    let mut points = vec![[ox + h, oy + h, oz + h]];
    for dx in [lo, hi] {
        for dy in [lo, hi] {
            for dz in [lo, hi] {
                points.push([ox + dx, oy + dy, oz + dz]);
            }
        }
    }
    points.iter().any(|c| {
        let at = |l: u8| {
            let n = (terrane_core::CS as i32) << l;
            ChunkPos::new(
                l,
                c[0].div_euclid(n),
                c[1].div_euclid(n),
                c[2].div_euclid(n),
            )
        };
        let wanted_here = (0..levels).any(|l| wanted.contains(&at(l)));
        wanted_here && !(0..levels).any(|l| at(l) != s && masks.contains_key(&at(l)))
    })
}

/// True when the chunks `a` and `b` cover some of the same ground (the box test `covered` replaces for a short list).
fn covers_ground(a: &ChunkPos, b: &ChunkPos) -> bool {
    let (ax, ay, az) = a.origin();
    let s = terrane_core::CS as i32 * a.cell();
    let (bx, by, bz) = b.origin();
    let t = terrane_core::CS as i32 * b.cell();
    ax < bx + t && bx < ax + s && ay < by + t && by < ay + s && az < bz + t && bz < az + s
}

/// The base Reach a new player has, in blocks: the value the tests break, place and use from.
#[cfg(test)]
fn reach() -> f32 {
    orvale_core::stats::Stat::Reach.base()
}

#[cfg(test)]
mod tests {
    use super::*;

    use terrane_core::CS;

    /// The box test the worker used before `covered`. Kept here to check the new code against it.
    fn overlaps(a: &ChunkPos, b: &ChunkPos) -> bool {
        let (ax, ay, az) = a.origin();
        let s = CS as i32 * a.cell();
        let (bx, by, bz) = b.origin();
        let t = CS as i32 * b.cell();
        ax < bx + t && bx < ax + s && ay < by + t && by < ay + s && az < bz + t && bz < az + s
    }

    #[test]
    fn a_drop_that_bares_one_corner_is_a_hole() {
        // A level 1 chunk is dropped. Seven of the eight level 0 chunks inside it are on screen; the eighth, at the
        // low corner, is wanted but not yet sent. The centre (in chunk 1, 1, 1) is covered, so only a corner sees it.
        let s = ChunkPos::new(1, 0, 0, 0);
        let mut masks: HashMap<ChunkPos, [bool; 6]> = HashMap::new();
        let mut wanted: HashSet<ChunkPos> = HashSet::new();
        for x in 0..2 {
            for y in 0..2 {
                for z in 0..2 {
                    let p = ChunkPos::new(0, x, y, z);
                    wanted.insert(p);
                    if (x, y, z) != (0, 0, 0) {
                        masks.insert(p, [false; 6]);
                    }
                }
            }
        }
        masks.insert(s, [false; 6]);
        assert!(opens_hole(s, &masks, &wanted, 2));
        masks.insert(ChunkPos::new(0, 0, 0, 0), [false; 6]);
        assert!(!opens_hole(s, &masks, &wanted, 2));
    }

    #[test]
    fn a_stale_chunk_goes_only_once_the_wanted_chunks_over_its_ground_are_sent() {
        // Camera moved so a level-1 chunk is now deep inside the finest ring: its eight children are wanted.
        let s = ChunkPos::new(1, 2, 1, 2);
        let kids: Vec<ChunkPos> = (0..8)
            .map(|o| ChunkPos::new(0, 4 + (o & 1), 2 + ((o >> 1) & 1), 4 + ((o >> 2) & 1)))
            .collect();
        let wanted: HashSet<ChunkPos> = kids.iter().copied().collect();
        let mut hold = lod::Hold::default();
        hold.select((150, 80, 150), 6, 5);
        let bounds = hold.bounds(6);
        let mut sent: HashSet<ChunkPos> = kids[..7].iter().copied().collect();
        assert!(
            !ground_drawn(s, &wanted, &sent, &bounds, 5),
            "one child still missing"
        );
        sent.insert(kids[7]);
        assert!(ground_drawn(s, &wanted, &sent, &bounds, 5));
        // A finest chunk left behind: the coarser chunk over it is wanted, and it goes once that one is sent.
        let f = ChunkPos::new(0, 40, 2, 40);
        let over = ChunkPos::new(1, 20, 1, 20);
        let wanted: HashSet<ChunkPos> = [over].into_iter().collect();
        assert!(!ground_drawn(f, &wanted, &HashSet::new(), &bounds, 5));
        assert!(ground_drawn(f, &wanted, &wanted, &bounds, 5));
        // Ground nothing wants any more (far outside every ring) needs nothing.
        let far = ChunkPos::new(2, 400, 0, 400);
        assert!(ground_drawn(
            far,
            &HashSet::new(),
            &HashSet::new(),
            &bounds,
            5
        ));
    }

    #[test]
    fn covered_matches_the_box_test() {
        let mut seed = 1u64;
        let mut rnd = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let pos = |rnd: &mut dyn FnMut(u64) -> u64| {
            ChunkPos::new(
                rnd(4) as u8,
                rnd(12) as i32 - 6,
                rnd(4) as i32 - 2,
                rnd(12) as i32 - 6,
            )
        };
        for _ in 0..300 {
            let n = rnd(30) as usize;
            let queued: Vec<ChunkPos> = (0..n).map(|_| pos(&mut rnd)).collect();
            let set: HashSet<ChunkPos> = queued.iter().copied().collect();
            let top = set.iter().map(|p| p.lod).max();
            for _ in 0..60 {
                let s = pos(&mut rnd);
                let want = queued.iter().any(|q| overlaps(&s, q));
                let got = top.is_some_and(|t| covered(s, &set, t));
                assert_eq!(want, got, "stale {s:?} against queued {queued:?}");
            }
        }
    }
}

#[cfg(test)]
mod edit_tests {
    use super::*;

    /// Air from y 240 to 262 in one column, so the scene around a test block is known.
    fn clear(world: &mut World, x: i32, z: i32) {
        for y in 240..=262 {
            world.set_block(x, y, z, AIR);
        }
    }

    /// A world with a stone block at (x, 250, z) in clear air, and the lantern model registered.
    fn lantern_scene(x: i32, z: i32) -> World {
        orvale_core::ground::mark_prop_blocks();
        let mut world = World::new(5, 1 << 28, None);
        for dx in -3..=3 {
            for dz in -3..=3 {
                clear(&mut world, x + dx, z + dz);
            }
        }
        world.set_block(x, 250, z, Block::Stone as BlockId);
        world
    }

    fn lantern_id(name: &str) -> BlockId {
        orvale_core::blocks::REGISTRY.id_of(name).expect(name)
    }

    #[test]
    fn a_lantern_takes_the_state_of_the_face_that_is_clicked() {
        let (x, z) = (40, 40);
        let mut world = lantern_scene(x, z);
        let mut sent = HashSet::new();
        let base = lantern_id("lantern");
        let (cx, cz) = (x as f32 + 0.5, z as f32 + 0.5);
        // (where the eye is, where it looks, the cell the lantern lands in, the state it takes)
        let cases = [
            ([cx, 252.5, cz], [0.0, -1.0, 0.0], [x, 251, z], "lantern"),
            (
                [cx, 248.5, cz],
                [0.0, 1.0, 0.0],
                [x, 249, z],
                "lantern_hanging",
            ),
            (
                [x as f32 + 3.5, 250.5, cz],
                [-1.0, 0.0, 0.0],
                [x + 1, 250, z],
                "lantern_wall_w",
            ),
            (
                [x as f32 - 2.5, 250.5, cz],
                [1.0, 0.0, 0.0],
                [x - 1, 250, z],
                "lantern_wall_e",
            ),
            (
                [cx, 250.5, z as f32 + 3.5],
                [0.0, 0.0, -1.0],
                [x, 250, z + 1],
                "lantern_wall_n",
            ),
            (
                [cx, 250.5, z as f32 - 2.5],
                [0.0, 0.0, 1.0],
                [x, 250, z - 1],
                "lantern_wall_s",
            ),
        ];
        for (eye, dir, cell, state) in cases {
            let placed = place_block(&mut world, &mut sent, eye, dir, base, reach());
            assert_eq!(placed, Some(cell), "{state}: where it went");
            assert_eq!(
                world.get_block(cell[0], cell[1], cell[2]),
                lantern_id(state),
                "{state}: which state"
            );
        }
    }

    #[test]
    fn a_lantern_is_refused_where_nothing_can_hold_it() {
        let (x, z) = (60, 60);
        let mut world = lantern_scene(x, z);
        let mut sent = HashSet::new();
        let base = lantern_id("lantern");
        // A lantern stands on the stone. A click on the top of the lantern asks for a cell with only a lantern under
        // it, and no side or ceiling there holds anything.
        let eye = [x as f32 + 0.5, 252.9, z as f32 + 0.5];
        assert!(place_block(&mut world, &mut sent, eye, [0.0, -1.0, 0.0], base, reach()).is_some());
        let again = place_block(&mut world, &mut sent, eye, [0.0, -1.0, 0.0], base, reach());
        assert_eq!(
            again, None,
            "nothing under or beside the new cell can hold it"
        );
        assert_eq!(world.get_block(x, 252, z), AIR);
        // And it never goes into water or over a block.
        world.set_block(x + 2, 250, z, Block::Water as BlockId);
        world.set_block(x + 2, 249, z, Block::Stone as BlockId);
        let eye = [x as f32 + 2.5, 252.5, z as f32 + 0.5];
        assert!(place_block(&mut world, &mut sent, eye, [0.0, -1.0, 0.0], base, reach()).is_none());
    }

    #[test]
    fn iron_bars_stack_on_iron_bars() {
        let (x, z) = (70, 40);
        let mut world = lantern_scene(x, z);
        let mut sent = HashSet::new();
        let bars = lantern_id("iron_bars_block");
        let eye = [x as f32 + 0.5, 254.9, z as f32 + 0.5];
        let down = [0.0, -1.0, 0.0];
        assert_eq!(
            place_block(&mut world, &mut sent, eye, down, bars, reach()),
            Some([x, 251, z])
        );
        assert_eq!(
            place_block(&mut world, &mut sent, eye, down, bars, reach()),
            Some([x, 252, z])
        );
        assert_eq!(
            world.get_block(x, 252, z),
            bars,
            "the second bars sit on the first"
        );
    }

    #[test]
    fn shift_right_click_on_a_chain_side_lays_a_chain_square_off_it() {
        let (x, z) = (90, 40);
        let mut world = lantern_scene(x, z);
        let mut sent = HashSet::new();
        let chain = lantern_id("chain");
        // An upright chain standing on the stone.
        let eye = [x as f32 + 0.5, 252.9, z as f32 + 0.5];
        assert!(
            place_block(&mut world, &mut sent, eye, [0.0, -1.0, 0.0], chain, reach()).is_some()
        );
        let standing = world.get_block(x, 251, z);
        assert_eq!(standing, lantern_id("chain_floor"));
        // Aim at its east side from the east, low enough to pass under nothing else.
        let eye = [x as f32 + 3.5, 251.5, z as f32 + 0.5];
        let east = [-1.0, 0.0, 0.0];
        // Without Shift nothing holds a chain there (no wall beside the cell).
        assert_eq!(
            place_block(&mut world, &mut sent, eye, east, chain, reach()),
            None
        );
        let placed = place_block_with(&mut world, &mut sent, eye, east, chain, reach(), true);
        assert_eq!(placed, Some([x + 1, 251, z]));
        assert_eq!(
            world.get_block(x + 1, 251, z),
            lantern_id("chain_wall_w"),
            "lying east-west, held from the west"
        );
    }

    #[test]
    fn a_broken_lantern_drops_the_base_item_whatever_its_state() {
        let (x, z) = (80, 80);
        let mut world = lantern_scene(x, z);
        let mut sent = HashSet::new();
        for state in ["lantern", "lantern_hanging", "lantern_wall_w"] {
            let (cell, eye, dir) = match state {
                "lantern" => (
                    [x, 251, z],
                    [x as f32 + 0.5, 253.5, z as f32 + 0.5],
                    [0.0, -1.0, 0.0],
                ),
                "lantern_hanging" => (
                    [x, 249, z],
                    [x as f32 + 0.5, 247.5, z as f32 + 0.5],
                    [0.0, 1.0, 0.0],
                ),
                _ => (
                    [x + 1, 250, z],
                    [x as f32 + 3.5, 250.4, z as f32 + 0.5],
                    [-1.0, 0.0, 0.0],
                ),
            };
            world.set_block(cell[0], cell[1], cell[2], lantern_id(state));
            let broke = break_block(
                &mut world,
                &mut sent,
                eye,
                dir,
                None,
                reach(),
                &Default::default(),
            );
            assert_eq!(broke, Some((lantern_id("lantern"), cell)), "{state}");
            assert_eq!(world.get_block(cell[0], cell[1], cell[2]), AIR, "{state}");
        }
        assert_eq!(
            world.get_block(x, 250, z),
            Block::Stone as BlockId,
            "the stone is untouched"
        );
    }

    #[test]
    fn chunks_under_an_empty_coarse_chunk_build_last_unless_near_the_camera() {
        // A level 2 chunk (128 blocks) of air high up, sent and blank; another one lower down that drew ground.
        let air = ChunkPos::new(2, 0, 2, 0);
        let ground = ChunkPos::new(2, 0, 0, 0);
        let masks: HashMap<ChunkPos, [bool; 6]> = [(air, [false; 6]), (ground, [false; 6])].into();
        let blank: HashSet<ChunkPos> = [air].into();
        let far = (0, 2000, 0);
        // A level 0 chunk inside the air chunk waits; one inside the ground chunk does not.
        assert!(under_blank(
            ChunkPos::new(0, 1, 9, 1),
            far,
            &masks,
            &blank,
            5
        ));
        assert!(!under_blank(
            ChunkPos::new(0, 1, 1, 1),
            far,
            &masks,
            &blank,
            5
        ));
        // The camera's own air keeps its place (collision bits).
        let at = ChunkPos::new(0, 1, 9, 1);
        let (ox, oy, oz) = at.origin();
        assert!(!under_blank(
            at,
            (ox + 16, oy + 16, oz + 16),
            &masks,
            &blank,
            5
        ));
        // Nothing coarser on screen: not deferred.
        assert!(!under_blank(
            ChunkPos::new(0, 40, 9, 40),
            far,
            &masks,
            &blank,
            5
        ));
    }

    #[test]
    fn the_aim_goes_through_the_empty_part_of_a_lantern_cell() {
        let (x, z) = (100, 100);
        let mut world = lantern_scene(x, z);
        // A hanging lantern in the cell below the stone: a ray down the cell's edge misses its box and meets the floor.
        world.set_block(x + 3, 249, z, Block::Stone as BlockId);
        world.set_block(x + 3, 250, z, lantern_id("lantern"));
        let edge = ray::cast(
            &mut world,
            [x as f32 + 3.05, 253.0, z as f32 + 0.5],
            [0.0, -1.0, 0.0],
            8.0,
        )
        .unwrap();
        assert_eq!(
            (edge.block, edge.id),
            ([x + 3, 249, z], Block::Stone as BlockId)
        );
        let middle = ray::cast(
            &mut world,
            [x as f32 + 3.5, 253.0, z as f32 + 0.5],
            [0.0, -1.0, 0.0],
            8.0,
        )
        .unwrap();
        assert_eq!(
            (middle.block, middle.id),
            ([x + 3, 250, z], lantern_id("lantern"))
        );
        assert_eq!(middle.normal, [0, 1, 0]);
    }

    fn snow_place(_: terrane_core::terrain::Biome) -> terrane_core::weather::Local {
        terrane_core::weather::Local {
            wet: 1.0,
            never_snow: false,
            always_snow: false,
        }
    }

    fn dry_place(_: terrane_core::terrain::Biome) -> terrane_core::weather::Local {
        terrane_core::weather::Local {
            wet: 0.1,
            never_snow: true,
            always_snow: false,
        }
    }

    /// A stone floor 32 by 32 in one chunk at height 250, and the cell above its middle.
    fn snow_scene() -> (World, [f32; 3]) {
        orvale_core::ground::mark_prop_blocks();
        let mut world = World::new(5, 1 << 28, None);
        for x in 0..32 {
            for z in 0..32 {
                world.set_block(x, 250, z, Block::Stone as BlockId);
            }
        }
        (world, [16.0, 252.0, 16.0])
    }

    /// Every snow layer on the floor, as (cell, depth).
    fn layers_on_floor(world: &mut World) -> Vec<([i32; 3], u8)> {
        let mut out = Vec::new();
        for x in 0..32 {
            for z in 0..32 {
                for y in 251..256 {
                    let b = world.get_block(x, y, z);
                    if let Some(d) = orvale_core::snow_layers::depth_of(b) {
                        out.push(([x, y, z], d));
                    }
                }
            }
        }
        out
    }

    #[test]
    fn snowfall_lays_layers_on_open_tops_that_build_to_the_natural_depth_and_thaw_away() {
        let (mut world, eye) = snow_scene();
        let mut sent = HashSet::new();
        for seed in 1..2000u64 {
            snowfall(
                &mut world,
                &mut sent,
                eye,
                1.0,
                true,
                snow_place,
                seed * 7919,
            );
        }
        let laid = layers_on_floor(&mut world);
        assert!(
            laid.len() > 200,
            "snow settled over the floor: {}",
            laid.len()
        );
        assert!(laid.iter().all(|&(c, d)| {
            c[1] == 251
                && d <= orvale_core::snow_layers::NATURAL_MAX
                && world.get_block(c[0], 250, c[2]) == Block::Stone as BlockId
        }));
        assert!(
            laid.iter().any(|&(_, d)| d >= 2),
            "layers stack up over time"
        );
        // A warm spell thins it away, a layer at a time, and leaves the stone.
        for seed in 1..6000u64 {
            snowfall(
                &mut world,
                &mut sent,
                eye,
                0.0,
                false,
                snow_place,
                seed * 104_729,
            );
        }
        assert!(
            layers_on_floor(&mut world).is_empty(),
            "the thaw melted every layer"
        );
        assert_eq!(world.get_block(16, 250, 16), Block::Stone as BlockId);
    }

    #[test]
    fn snow_does_not_lie_where_it_never_snows_or_in_a_cold_clear_sky() {
        let (mut world, eye) = snow_scene();
        let mut sent = HashSet::new();
        for seed in 1..400u64 {
            snowfall(
                &mut world,
                &mut sent,
                eye,
                1.0,
                true,
                dry_place,
                seed * 7919,
            );
            // Clear and cold: nothing lies and nothing melts.
            snowfall(&mut world, &mut sent, eye, 0.0, true, snow_place, seed * 31);
        }
        assert!(layers_on_floor(&mut world).is_empty());
    }

    #[test]
    fn a_warm_snowfall_lays_nothing_and_snow_under_a_roof_stays_off() {
        let (mut world, eye) = snow_scene();
        let mut sent = HashSet::new();
        // A roof over the whole floor: the first open top from above is the roof's top.
        for x in 0..32 {
            for z in 0..32 {
                world.set_block(x, 254, z, Block::Stone as BlockId);
            }
        }
        for seed in 1..800u64 {
            snowfall(
                &mut world,
                &mut sent,
                eye,
                1.0,
                true,
                snow_place,
                seed * 7919,
            );
        }
        let mut under = 0;
        for x in 0..32 {
            for z in 0..32 {
                for y in 251..254 {
                    let b = world.get_block(x, y, z);
                    under += orvale_core::snow_layers::depth_of(b).is_some() as u32;
                }
            }
        }
        assert_eq!(under, 0, "nothing lies under the roof");
        assert!(
            (0..32).any(
                |x| orvale_core::snow_layers::is_layer(world.get_block(x, 255, 5))
                    || orvale_core::snow_layers::is_layer(world.get_block(x, 255, 9))
                    || orvale_core::snow_layers::is_layer(world.get_block(x, 255, 20))
            ),
            "the roof takes it"
        );
    }

    #[test]
    fn breaking_the_block_under_a_layer_drops_the_layer() {
        let (mut world, _) = snow_scene();
        let mut sent = HashSet::new();
        let layer = orvale_core::snow_layers::item();
        world.set_block(5, 251, 5, layer);
        world.set_block(5, 250, 5, AIR);
        let fell = drop_unsupported(&mut world, &mut sent, [5, 250, 5]);
        assert_eq!(fell, vec![(layer, [5, 251, 5])]);
        assert_eq!(world.get_block(5, 251, 5), AIR);
    }

    #[test]
    fn breaking_the_support_drops_every_lantern_that_leaned_on_it() {
        let (x, z) = (120, 120);
        let mut world = lantern_scene(x, z);
        let mut sent = HashSet::new();
        // One lantern on each side of the stone, one on top, one under it, and one standing on the far ground.
        let around = [
            ([x, 251, z], "lantern"),
            ([x, 249, z], "lantern_hanging"),
            ([x + 1, 250, z], "lantern_wall_w"),
            ([x - 1, 250, z], "lantern_wall_e"),
            ([x, 250, z + 1], "lantern_wall_n"),
            ([x, 250, z - 1], "lantern_wall_s"),
        ];
        for (c, state) in around {
            world.set_block(c[0], c[1], c[2], lantern_id(state));
        }
        world.set_block(x + 3, 250, z, lantern_id("lantern"));
        world.set_block(x + 3, 249, z, Block::Stone as BlockId);
        // A lantern leaning on something else is not touched.
        world.set_block(x, 250, z, AIR);
        let mut fell = drop_unsupported(&mut world, &mut sent, [x, 250, z]);
        fell.sort();
        assert_eq!(fell.len(), 6, "{fell:?}");
        assert!(
            fell.iter().all(|&(id, _)| id == lantern_id("lantern")),
            "each drops the base item"
        );
        for (c, state) in around {
            assert_eq!(world.get_block(c[0], c[1], c[2]), AIR, "{state} fell");
        }
        assert_eq!(
            world.get_block(x + 3, 250, z),
            lantern_id("lantern"),
            "an unrelated lantern stays"
        );
    }

    #[test]
    fn breaking_a_cactus_drops_every_cactus_stacked_above_it() {
        let (x, z) = (40, 140);
        let mut world = lantern_scene(x, z);
        let mut sent = HashSet::new();
        let c = orvale_core::cactus::id();
        for y in 251..254 {
            world.set_block(x, y, z, c);
        }
        world.set_block(x, 251, z, AIR);
        let fell = drop_unsupported(&mut world, &mut sent, [x, 251, z]);
        assert_eq!(fell, vec![(c, [x, 252, z]), (c, [x, 253, z])]);
        assert_eq!(world.get_block(x, 252, z), AIR);
        assert_eq!(world.get_block(x, 253, z), AIR);
    }

    #[test]
    fn a_wall_lantern_falls_when_its_support_across_a_chunk_border_is_broken() {
        // The stone is in the chunk x 1 (x 32), the lantern on its west face in chunk x 0 (x 31).
        let (x, z) = (32, 140);
        let mut world = lantern_scene(x, z);
        let mut sent = HashSet::new();
        world.set_block(x - 1, 250, z, lantern_id("lantern_wall_e"));
        let (lantern_chunk, stone_chunk) = (ChunkPos::new(0, 0, 7, 4), ChunkPos::new(0, 1, 7, 4));
        sent.insert(lantern_chunk);
        sent.insert(stone_chunk);
        world.set_block(x, 250, z, AIR);
        let fell = drop_unsupported(&mut world, &mut sent, [x, 250, z]);
        assert_eq!(fell, vec![(lantern_id("lantern"), [x - 1, 250, z])]);
        assert_eq!(world.get_block(x - 1, 250, z), AIR);
        assert!(
            !sent.contains(&lantern_chunk),
            "the lantern's chunk is meshed again"
        );
    }

    #[test]
    fn a_break_takes_out_one_block_and_remeshes_its_chunk() {
        let mut world = World::new(5, 1 << 28, None);
        let (x, z) = (5, 5);
        clear(&mut world, x, z);
        world.set_block(x, 250, z, Block::Stone as BlockId);
        world.set_block(x, 249, z, Block::Stone as BlockId);
        let mut sent: HashSet<ChunkPos> = HashSet::new();
        let chunk = ChunkPos::new(0, 0, 7, 0);
        sent.insert(chunk);
        let eye = [x as f32 + 0.5, 252.5, z as f32 + 0.5];
        assert!(break_block(
            &mut world,
            &mut sent,
            eye,
            [0.0, -1.0, 0.0],
            None,
            reach(),
            &Default::default()
        )
        .is_some());
        assert_eq!(world.get_block(x, 250, z), AIR, "the aimed block is gone");
        assert_eq!(
            world.get_block(x, 249, z),
            Block::Stone as BlockId,
            "only one block"
        );
        assert!(!sent.contains(&chunk), "its chunk is meshed again");
    }

    #[test]
    fn a_place_with_nothing_in_reach_places_nothing() {
        // Looking straight up at open air: no block is in reach, so no placement, and the world sends no `Placed`.
        // The place sound plays only on that message, so this is why a click with nothing in reach is silent.
        let mut world = World::new(5, 1 << 28, None);
        let (x, z) = (9, 9);
        clear(&mut world, x, z);
        let mut sent: HashSet<ChunkPos> = HashSet::new();
        let eye = [x as f32 + 0.5, 252.5, z as f32 + 0.5];
        let placed = place_block(
            &mut world,
            &mut sent,
            eye,
            [0.0, 1.0, 0.0],
            Block::Stone as BlockId,
            reach(),
        );
        assert_eq!(placed, None);
        assert_eq!(world.get_block(x, 253, z), AIR, "nothing was put down");
    }

    #[test]
    fn a_bed_is_placed_as_two_cells_and_breaks_as_one() {
        let (x, z) = (7, 7);
        let mut world = lantern_scene(x, z);
        for dx in -3..=3 {
            for dz in -3..=3 {
                world.set_block(x + dx, 250, z + dz, Block::Stone as BlockId);
            }
        }
        let mut sent = HashSet::new();
        let bed = orvale_core::beds::base_of(5);
        // Two blocks south of the aimed floor cell, looking north and down at it.
        let eye = [x as f32 + 0.5, 252.62, z as f32 + 2.6];
        let dir = {
            let (dy, dz) = (-1.12f32, -2.1f32);
            let l = (dy * dy + dz * dz).sqrt();
            [0.0, dy / l, dz / l]
        };
        let foot = place_block(&mut world, &mut sent, eye, dir, bed, reach()).expect("bed placed");
        assert_eq!(foot, [x, 251, z - 1]);
        let z = z - 1;
        let head = world.get_block(x, 251, z - 1);
        assert_eq!(
            orvale_core::beds::bed_of(head).map(|(c, b)| (c, b.head)),
            Some((5, true)),
            "the head lies north of the foot"
        );
        // Break the head: the foot goes too, and the drop is the bed item.
        let at_head = [x as f32 + 0.5, 252.62, z as f32 - 1.0 + 1.4];
        let down = [0.0, -0.85f32, -0.53];
        let (id, _) = break_block(
            &mut world,
            &mut sent,
            at_head,
            down,
            None,
            reach(),
            &Default::default(),
        )
        .expect("broken");
        assert_eq!(id, bed);
        assert_eq!(world.get_block(x, 251, z), AIR);
        assert_eq!(world.get_block(x, 251, z - 1), AIR);
    }

    #[test]
    fn a_place_goes_on_the_face_that_is_aimed_at() {
        let mut world = World::new(5, 1 << 28, None);
        let (x, z) = (7, 7);
        clear(&mut world, x, z);
        world.set_block(x, 250, z, Block::Stone as BlockId);
        let mut sent = HashSet::new();
        // Eye 5.5 blocks above the marble's top (y = 251), so the body (feet at 255.0) is clear of the cell at 251.
        let eye = [x as f32 + 0.5, 256.5, z as f32 + 0.5];
        assert!(place_block(
            &mut world,
            &mut sent,
            eye,
            [0.0, -1.0, 0.0],
            PLACE_BLOCK,
            reach()
        )
        .is_some());
        assert_eq!(world.get_block(x, 251, z), PLACE_BLOCK);
        assert_eq!(
            world.get_block(x, 250, z),
            Block::Stone as BlockId,
            "the aimed block stays"
        );
    }

    /// A tilled cell at (x, 250, z) in clear air, dry or wet, with the eye above it looking down.
    fn tilled_scene(x: i32, z: i32, wet: bool) -> (World, [f32; 3]) {
        orvale_core::ground::mark_prop_blocks();
        let mut world = World::new(5, 1 << 28, None);
        clear(&mut world, x, z);
        let (dry, wet_id) = orvale_core::farming::ids();
        world.set_block(x, 250, z, if wet { wet_id } else { dry });
        (world, [x as f32 + 0.5, 256.5, z as f32 + 0.5])
    }

    fn uses(tick: u64, nonce: u64) -> Uses {
        Uses { tick, nonce }
    }

    #[test]
    fn a_seed_is_sown_in_the_open_cell_above_tilled_dirt_only() {
        let (mut world, eye) = tilled_scene(20, 20, false);
        let down = [0.0, -1.0, 0.0];
        let sprout = orvale_core::farming::crop_id(0).unwrap();
        assert_eq!(
            use_on(
                &mut world,
                &mut HashSet::new(),
                eye,
                down,
                UseKind::Plant(0),
                uses(0, 1),
                reach()
            ),
            Some([20, 251, 20])
        );
        assert_eq!(world.get_block(20, 251, 20), sprout);
        // A second seed has no open cell to go in: the sprout is there.
        assert_eq!(
            use_on(
                &mut world,
                &mut HashSet::new(),
                eye,
                down,
                UseKind::Plant(0),
                uses(0, 2),
                reach()
            ),
            None
        );
    }

    #[test]
    fn a_wet_crop_grows_over_the_ticks_and_a_dry_one_does_not() {
        let (mut wet, _) = tilled_scene(21, 21, true);
        let (mut dry, _) = tilled_scene(22, 22, false);
        let sprout = orvale_core::farming::crop_id(0).unwrap();
        wet.set_block(21, 251, 21, sprout);
        dry.set_block(22, 251, 22, sprout);
        let span = orvale_core::crops::TICKS_PER_STAGE * 2;
        let mut t = 0;
        while t < span {
            grow_crops(
                &mut wet,
                &mut HashSet::new(),
                t,
                t + orvale_core::crops::SCAN_TICKS,
            );
            grow_crops(
                &mut dry,
                &mut HashSet::new(),
                t,
                t + orvale_core::crops::SCAN_TICKS,
            );
            t += orvale_core::crops::SCAN_TICKS;
        }
        let stage = |w: &mut World, x: i32, z: i32| {
            orvale_core::farming::crop_stage(w.get_block(x, 251, z)).unwrap()
        };
        assert!(stage(&mut wet, 21, 21) >= 1, "a wet crop grows");
        assert_eq!(stage(&mut dry, 22, 22), 0, "a dry crop waits");
    }

    #[test]
    fn wetness_reaches_near_tiles_before_far_ones() {
        let (mut world, _) = tilled_scene(30, 30, false);
        let (dry, wet) = orvale_core::farming::ids();
        // The water changes at x = 31. The near tile is one block from it, the far tile four, both in its reach.
        let changed = [31, 250, 30];
        world.set_block(changed[0], changed[1], changed[2], Block::Water as BlockId);
        world.set_block(32, 250, 30, dry);
        world.set_block(35, 250, 30, dry);
        let mut jobs: WetJobs = HashMap::new();
        let clock = Instant::now();
        schedule_wetness(&mut world, &mut jobs, changed, clock);
        let near = jobs[&[32, 250, 30]];
        let far = jobs[&[35, 250, 30]];
        assert!(near < far, "the near tile turns first");
        // Nothing is due yet; everything is due after the longest delay.
        assert!(!apply_wetness(
            &mut world,
            &mut HashSet::new(),
            &mut jobs,
            clock
        ));
        let later = far + Duration::from_millis(1);
        assert!(apply_wetness(
            &mut world,
            &mut HashSet::new(),
            &mut jobs,
            later
        ));
        assert!(jobs.is_empty());
        assert_eq!(world.get_block(32, 250, 30), wet);
        assert_eq!(world.get_block(35, 250, 30), wet);
    }

    #[test]
    fn dry_tilled_dirt_with_nothing_in_it_turns_back_to_dirt_within_minutes() {
        let (mut world, _) = tilled_scene(40, 40, false);
        let dirt = orvale_core::blocks::REGISTRY.id_of("dirt").unwrap();
        let mut t = 0;
        let mut reverted_at = None;
        while t < 20 * 60 * 20 {
            grow_crops(
                &mut world,
                &mut HashSet::new(),
                t,
                t + orvale_core::crops::SCAN_TICKS,
            );
            if world.get_block(40, 250, 40) == dirt {
                reverted_at = Some(t);
                break;
            }
            t += orvale_core::crops::SCAN_TICKS;
        }
        assert!(reverted_at.is_some(), "dry tilled dirt reverts");
    }

    #[test]
    fn a_crop_keeps_its_tilled_dirt_from_reverting() {
        let (mut world, _) = tilled_scene(41, 41, false);
        let sprout = orvale_core::farming::crop_id(0).unwrap();
        world.set_block(41, 251, 41, sprout);
        let mut t = 0;
        while t < 20 * 60 * 20 {
            grow_crops(
                &mut world,
                &mut HashSet::new(),
                t,
                t + orvale_core::crops::SCAN_TICKS,
            );
            t += orvale_core::crops::SCAN_TICKS;
        }
        let (dry, _) = orvale_core::farming::ids();
        assert_eq!(
            world.get_block(41, 250, 41),
            dry,
            "a planted cell stays tilled"
        );
    }

    #[test]
    fn trampling_turns_tilled_dirt_back_and_uproots_the_crop() {
        let (mut world, _) = tilled_scene(42, 42, true);
        let sprout = orvale_core::farming::crop_id(0).unwrap();
        world.set_block(42, 251, 42, sprout);
        let dirt = orvale_core::blocks::REGISTRY.id_of("dirt").unwrap();
        assert!(!trample(
            &mut world,
            &mut HashSet::new(),
            [42, 250, 42],
            0.0,
            1
        ));
        assert!(trample(
            &mut world,
            &mut HashSet::new(),
            [42, 250, 42],
            1.0,
            2
        ));
        assert_eq!(world.get_block(42, 250, 42), dirt);
        assert_eq!(world.get_block(42, 251, 42), AIR);
    }

    #[test]
    fn fertilizer_moves_a_crop_on_and_says_how_far() {
        let (mut world, eye) = tilled_scene(23, 23, true);
        let sprout = orvale_core::farming::crop_id(0).unwrap();
        world.set_block(23, 251, 23, sprout);
        let down = [0.0, -1.0, 0.0];
        assert_eq!(
            use_on(
                &mut world,
                &mut HashSet::new(),
                eye,
                down,
                UseKind::Fertilize,
                uses(500, 1),
                reach()
            ),
            Some([23, 251, 23])
        );
        let stage = orvale_core::farming::crop_stage(world.get_block(23, 251, 23)).unwrap();
        assert!((1..=3).contains(&stage), "moved 1 to 3 stages, now {stage}");
    }

    #[test]
    fn bone_meal_moves_a_crop_and_raises_flowers_on_grass_only() {
        // On a crop it acts as fertilizer.
        let (mut world, eye) = tilled_scene(26, 26, true);
        let sprout = orvale_core::farming::crop_id(0).unwrap();
        world.set_block(26, 251, 26, sprout);
        let down = [0.0, -1.0, 0.0];
        let go = |w: &mut World, e, n| {
            use_on(
                w,
                &mut HashSet::new(),
                e,
                down,
                UseKind::BoneMeal,
                uses(900, n),
                reach(),
            )
        };
        assert_eq!(go(&mut world, eye, 1), Some([26, 251, 26]));
        // On grass it raises flowers around the aim, each on turf with open air above.
        orvale_core::ground::mark_prop_blocks();
        let mut world = World::new(5, 1 << 28, None);
        let (x, z) = (30, 30);
        clear(&mut world, x, z);
        let grass = orvale_core::blocks::REGISTRY.id_of("grass").unwrap();
        for dx in -2..=2 {
            for dz in -2..=2 {
                world.set_block(x + dx, 250, z + dz, grass);
            }
        }
        let eye = [x as f32 + 0.5, 256.5, z as f32 + 0.5];
        let at = go(&mut world, eye, 2).expect("flowers grow");
        assert_eq!(at[1], 251);
        let flowers: Vec<&str> = orvale_core::farming::bloom_flowers().collect();
        let mut n = 0;
        for dx in -2..=2 {
            for dz in -2..=2 {
                let id = world.get_block(x + dx, 251, z + dz);
                if id != AIR {
                    n += 1;
                    let name = orvale_core::blocks::def(id).unwrap().name;
                    assert!(flowers.contains(&name), "{name}");
                }
            }
        }
        assert!(n >= 1);
        // Stone is no ground for flowers.
        world.set_block(x, 250, z, Block::Stone as BlockId);
        assert_eq!(go(&mut world, eye, 3), None);
    }

    #[test]
    fn a_plant_goes_on_grass_and_not_on_stone() {
        let mut world = World::new(5, 1 << 28, None);
        let (x, z) = (15, 15);
        clear(&mut world, x, z);
        let tuft = orvale_core::blocks::REGISTRY.id_of("grass_tuft").unwrap();
        // Eye 6.5 above the top of the block at 250, so the cell at 251 is in reach and clear of the body.
        let eye = [x as f32 + 0.5, 256.5, z as f32 + 0.5];
        world.set_block(x, 250, z, Block::Stone as BlockId);
        assert_eq!(
            place_block(
                &mut world,
                &mut HashSet::new(),
                eye,
                [0.0, -1.0, 0.0],
                tuft,
                reach()
            ),
            None,
            "stone is not ground for a plant"
        );
        assert_eq!(world.get_block(x, 251, z), AIR, "nothing was placed");
        world.set_block(x, 250, z, Block::Grass as BlockId);
        assert_eq!(
            place_block(
                &mut world,
                &mut HashSet::new(),
                eye,
                [0.0, -1.0, 0.0],
                tuft,
                reach()
            ),
            Some([x, 251, z])
        );
        assert_eq!(world.get_block(x, 251, z), tuft);
    }

    #[test]
    fn a_place_inside_the_players_own_body_is_refused() {
        let mut world = World::new(5, 1 << 28, None);
        let (x, z) = (9, 9);
        clear(&mut world, x, z);
        world.set_block(x, 250, z, Block::Stone as BlockId);
        let mut sent = HashSet::new();
        // Eye at 252: the feet (1.5 below) reach 250.5, inside the cell at 251, so the placement is refused.
        let eye = [x as f32 + 0.5, 252.0, z as f32 + 0.5];
        assert_eq!(
            place_block(
                &mut world,
                &mut sent,
                eye,
                [0.0, -1.0, 0.0],
                PLACE_BLOCK,
                reach()
            ),
            None
        );
        assert_eq!(world.get_block(x, 251, z), AIR);
    }

    #[test]
    fn an_eye_inside_a_block_has_no_target() {
        let mut world = World::new(5, 1 << 28, None);
        let (x, z) = (13, 13);
        clear(&mut world, x, z);
        world.set_block(x, 250, z, Block::Stone as BlockId);
        // Eye at 250.5 is inside the marble: no face is entered, so nothing is aimed at and nothing breaks.
        let eye = [x as f32 + 0.5, 250.5, z as f32 + 0.5];
        assert!(edit_hit(&mut world, eye, [0.0, 1.0, 0.0], reach()).is_none());
        assert!(break_block(
            &mut world,
            &mut HashSet::new(),
            eye,
            [0.0, 1.0, 0.0],
            None,
            reach(),
            &Default::default()
        )
        .is_none());
        assert_eq!(world.get_block(x, 250, z), Block::Stone as BlockId);
    }

    #[test]
    fn the_aim_reaches_the_reach_stat_and_no_further() {
        let mut world = World::new(5, 1 << 28, None);
        let (x, z) = (11, 11);
        clear(&mut world, x, z);
        world.set_block(x, 250, z, Block::Stone as BlockId);
        let down = [0.0, -1.0, 0.0];
        // Top of the marble is y = 251. Eye at 256.5 is 5.5 away, in reach; eye at 259.0 is 8 away, past the base
        // Reach (7.5), so not.
        assert_eq!(
            edit_hit(
                &mut world,
                [x as f32 + 0.5, 256.5, z as f32 + 0.5],
                down,
                reach()
            )
            .map(|h| h.block),
            Some([x, 250, z])
        );
        assert!(edit_hit(
            &mut world,
            [x as f32 + 0.5, 259.0, z as f32 + 0.5],
            down,
            reach()
        )
        .is_none());
    }

    #[test]
    fn a_change_the_light_cannot_see_relights_nothing() {
        use terrane_core::mesh::{pidx, P};
        // A stone floor: swapping a stone for another opaque block keeps the signature, so no neighbour meshes again.
        let own = ChunkPos::new(0, 0, 1, 0);
        let mut padded = vec![AIR; P * P * P];
        padded[pidx(5, 5, 5)] = Block::Stone as BlockId;
        note_light_sig(own, Some(&crate::mesher::light_sig(&padded)));
        padded[pidx(5, 5, 5)] = Block::Dirt as BlockId;
        note_light_sig(own, Some(&crate::mesher::light_sig(&padded)));
        let mut sent: HashSet<ChunkPos> = [ChunkPos::new(0, -1, 1, 0)].into_iter().collect();
        assert!(!take_relight(&mut sent));
        assert_eq!(sent.len(), 1);
        // An edit far from any light, in a chunk with no signature, takes only the chunks that draw the block.
        let mut sent: HashSet<ChunkPos> = [own, ChunkPos::new(0, 1, 1, 0)].into_iter().collect();
        remesh(&mut sent, [16, 40, 16]);
        assert_eq!(sent.len(), 1);
        forget_lights(own);
    }

    #[test]
    fn a_light_placed_or_a_wall_opened_relights_its_neighbours() {
        use terrane_core::mesh::{pidx, P};
        let own = ChunkPos::new(0, 2, 0, 2);
        let mut padded = vec![AIR; P * P * P];
        padded[pidx(10, 10, 10)] = Block::Stone as BlockId;
        // First mesh of the chunk: nothing to compare with, nothing queued.
        note_light_sig(own, Some(&crate::mesher::light_sig(&padded)));
        let mut sent: HashSet<ChunkPos> = HashSet::new();
        assert!(!take_relight(&mut sent));
        // A lantern placed at the chunk's -x edge (own cell x = 0): the chunk across that face meshes again.
        padded[pidx(1, 6, 7)] = Block::Lantern as BlockId;
        note_light_sig(own, Some(&crate::mesher::light_sig(&padded)));
        let west = ChunkPos::new(0, 1, 0, 2);
        let far = ChunkPos::new(0, 4, 0, 2);
        sent.extend([west, far]);
        assert!(take_relight(&mut sent));
        assert!(!sent.contains(&west), "within reach");
        assert!(sent.contains(&far), "out of reach");
        // The stone broken (a wall opened): its box changes too.
        sent.insert(west);
        padded[pidx(10, 10, 10)] = AIR;
        note_light_sig(own, Some(&crate::mesher::light_sig(&padded)));
        assert!(take_relight(&mut sent));
        forget_lights(own);
    }

    #[test]
    fn a_place_on_a_chunk_edge_remeshes_the_neighbour_too() {
        let mut world = World::new(5, 1 << 28, None);
        // Block at x=31 is the last cell of chunk 0 and touches chunk 1 across the face.
        let (x, z) = (31, 4);
        clear(&mut world, x, z);
        clear(&mut world, x + 1, z);
        world.set_block(x, 250, z, Block::Stone as BlockId);
        let mut sent: HashSet<ChunkPos> = HashSet::new();
        let neighbour = ChunkPos::new(0, 1, 7, 0);
        sent.insert(neighbour);
        // Look sideways along +x from x = 27.5: the cells 27 to 30 are cleared so the aim reaches the marble at 31.
        for cx in 27..=30 {
            world.set_block(cx, 250, z, AIR);
        }
        let eye = [27.5, 250.5, z as f32 + 0.5];
        assert!(break_block(
            &mut world,
            &mut sent,
            eye,
            [1.0, 0.0, 0.0],
            None,
            reach(),
            &Default::default()
        )
        .is_some());
        assert!(!sent.contains(&neighbour));
    }

    #[test]
    fn unbreakable_marble_is_not_broken() {
        let mut world = World::new(5, 1 << 28, None);
        let (x, z) = (5, 5);
        clear(&mut world, x, z);
        world.set_block(x, 250, z, Block::Marble as BlockId);
        let mut sent: HashSet<ChunkPos> = HashSet::new();
        let eye = [x as f32 + 0.5, 252.5, z as f32 + 0.5];
        assert!(break_block(
            &mut world,
            &mut sent,
            eye,
            [0.0, -1.0, 0.0],
            None,
            reach(),
            &Default::default()
        )
        .is_none());
        assert_eq!(
            world.get_block(x, 250, z),
            Block::Marble as BlockId,
            "marble stays"
        );
        assert!(sent.is_empty(), "nothing changed, so nothing is remeshed");
    }
}

/// Horizontal distance in blocks from the camera to the centre of a chunk's footprint (the same measure as
/// `pool::Pool::distance`).
fn chunk_dist(p: ChunkPos, cam: [i32; 3]) -> f32 {
    let s = (terrane_core::CS as i64) << p.lod;
    let dx = p.x as i64 * s + s / 2 - cam[0] as i64;
    let dz = p.z as i64 * s + s / 2 - cam[2] as i64;
    ((dx * dx + dz * dz) as f64).sqrt() as f32
}

#[cfg(test)]
mod hydration_tests {
    use super::*;

    /// A tilled cell high above the terrain, so no generated block is in the way.
    const T: [i32; 3] = [10, 150, 10];

    fn water() -> BlockId {
        Block::Water as BlockId
    }

    #[test]
    fn water_in_reach_turns_tilled_dirt_wet_and_removing_it_dries_it_again() {
        let mut world = World::new(7, 1 << 28, None);
        let mut sent = HashSet::new();
        let (dry, wet) = orvale_core::farming::ids();
        world.set_block(T[0], T[1], T[2], dry);
        // Three blocks east, in the same layer: inside the four-block reach.
        let w = [13, 150, 10];
        world.set_block(w[0], w[1], w[2], water());
        assert!(
            rehydrate(&mut world, &mut sent, w),
            "the tilled cell changed"
        );
        assert_eq!(
            world.get_block(T[0], T[1], T[2]),
            wet,
            "water in reach wets it"
        );
        // The water goes: the tilled cell dries.
        world.set_block(w[0], w[1], w[2], AIR);
        rehydrate(&mut world, &mut sent, w);
        assert_eq!(
            world.get_block(T[0], T[1], T[2]),
            dry,
            "no water in reach dries it"
        );
    }

    #[test]
    fn water_five_blocks_away_leaves_tilled_dirt_dry() {
        let mut world = World::new(7, 1 << 28, None);
        let mut sent = HashSet::new();
        let (dry, _) = orvale_core::farming::ids();
        world.set_block(T[0], T[1], T[2], dry);
        let w = [15, 150, 10];
        world.set_block(w[0], w[1], w[2], water());
        rehydrate(&mut world, &mut sent, w);
        assert_eq!(world.get_block(T[0], T[1], T[2]), dry);
    }
}

/// The other cell of the banner at `cell`, read before `cell` is cleared.
fn banner_partner(world: &mut World, cell: [i32; 3]) -> Option<[i32; 3]> {
    let w = std::cell::RefCell::new(world);
    orvale_core::banners::other_half(cell, &|p| w.borrow_mut().get_block(p[0], p[1], p[2]))
}

#[cfg(test)]
mod leaf_fall_tests {
    use super::*;

    fn is_log(b: BlockId) -> bool {
        let b = terrane_core::block::unvariant(b);
        terrane_core::block::is_tree(b) && !terrane_core::block::is_leaf(b)
    }

    /// Finds a generated tree, fells every log within reach of it, and checks the leaves let go, while a leaf the
    /// player placed stays and nothing falls while a log still touches the last one.
    #[test]
    fn a_tree_with_no_log_left_lets_go_of_its_leaves() {
        let mut world = World::new(5, 1 << 28, None);
        let mut start = None;
        'find: for x in (-160..160).step_by(2) {
            for z in (-160..160).step_by(2) {
                for y in (40..130).rev() {
                    if is_log(world.get_block(x, y, z)) {
                        start = Some([x, y, z]);
                        break 'find;
                    }
                }
            }
        }
        let s = start.expect("seed 5 grows a tree near the origin");
        let mut logs = Vec::new();
        for dx in -12..=12 {
            for dy in -30..=30 {
                for dz in -12..=12 {
                    let c = [s[0] + dx, s[1] + dy, s[2] + dz];
                    if is_log(world.get_block(c[0], c[1], c[2])) {
                        logs.push(c);
                    }
                }
            }
        }
        let (last, rest) = logs.split_last().unwrap();
        for c in rest {
            world.set_block(c[0], c[1], c[2], AIR);
        }
        world.set_block(last[0], last[1], last[2], AIR);
        let fell = orphan_leaves(&mut world, *last);
        assert!(!fell.is_empty(), "a crown with no log under it lets go");
        for (c, _) in &fell {
            assert!(terrane_core::block::is_leaf(
                world.get_block(c[0], c[1], c[2])
            ));
            assert!(!world.is_edited(c[0], c[1], c[2]), "never a placed leaf");
        }
    }

    #[test]
    fn a_leaf_the_player_placed_stays() {
        let mut world = World::new(5, 1 << 28, None);
        for y in 240..=262 {
            for x in -2..=2 {
                for z in -2..=2 {
                    world.set_block(x, y, z, AIR);
                }
            }
        }
        world.set_block(0, 250, 0, terrane_core::block::Block::Leaf as BlockId);
        assert!(orphan_leaves(&mut world, [0, 249, 0]).is_empty());
    }

    /// Reap on a ripe field: every found crop breaks the way an aimed one does. `--nocapture` shows the times.
    #[test]
    fn reaped_crops_break_like_aimed_ones() {
        let mut world = World::new(5, 1 << 28, None);
        let ripe = orvale_core::farming::crop_block(
            orvale_core::crops::Crop::Wheat,
            orvale_core::crops::RIPE,
        )
        .expect("ripe wheat");
        for x in -16..=16 {
            for z in -16..=16 {
                world.set_block(x, 250, z, ripe);
            }
        }
        let t = Instant::now();
        let found =
            orvale_core::reaping::spread([0, 250, 0], orvale_core::reaping::MAX_EXTRA, |c| {
                ripe_crop(world.get_block(c[0], c[1], c[2]))
            });
        let search = t.elapsed();
        let mut sent = HashSet::new();
        let none = terrane_core::dimension::RespawnTable::default();
        let t = Instant::now();
        for &(cell, _) in &found {
            let (block, at) = take_cell(&mut world, &mut sent, cell, &none).expect("taken");
            assert_eq!((block, at), (ripe, cell));
            assert_eq!(world.get_block(cell[0], cell[1], cell[2]), AIR);
        }
        println!(
            "reap {} crops: search {search:?}, break {:?}",
            found.len(),
            t.elapsed()
        );
        assert_eq!(found.len() as u32, orvale_core::reaping::MAX_EXTRA);
    }

    #[test]
    fn respawn_rows_keep_generated_blocks_and_never_player_ones() {
        use terrane_core::dimension::{Respawn, RespawnTable};
        let mut world = World::new(5, 1 << 28, None);
        let (x, z) = (5, 5);
        let y = (0..250)
            .rev()
            .find(|&y| world.get_block(x, y, z) != AIR)
            .expect("ground");
        // Clear what grows above; the ground cell itself stays generated.
        for up in 1..=3 {
            world.set_block(x, y + up, z, AIR);
            world.remove_plant(x, y + up, z);
        }
        let was = world.get_block(x, y, z);
        assert!(!world.is_edited(x, y, z) && orvale_core::breaking::breakable(was));
        let mut t = RespawnTable::default();
        t.set(was, Respawn::Instant);
        let eye = [x as f32 + 0.5, y as f32 + 2.5, z as f32 + 0.5];
        let mut sent = HashSet::new();
        let got = break_block(
            &mut world,
            &mut sent,
            eye,
            [0.0, -1.0, 0.0],
            None,
            reach(),
            &t,
        );
        assert_eq!(got, Some((was, [x, y, z])), "drops as a break");
        assert_eq!(world.get_block(x, y, z), was, "and regrows at once");
        assert!(!world.is_edited(x, y, z), "with no edit saved");
        // The player places the same block: it is theirs now and breaks for good.
        world.set_block(x, y, z, was);
        break_block(
            &mut world,
            &mut sent,
            eye,
            [0.0, -1.0, 0.0],
            None,
            reach(),
            &t,
        );
        assert_eq!(world.get_block(x, y, z), AIR);
    }
}
