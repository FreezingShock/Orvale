//! The Hemwheel's slots and the Thinway each one opens: names, skill, colours and glyphs. The Keeper's hands lift a
//! hem of the Veil and a Thinway stands open onto a Hold (`docs/game/LORE.md`; plan of 14 Dec,
//! `memory/decisions/2026-12-14-thinway-conjure.md`). The Holds are not built yet: walking through shows a toast.
//!
//! The engine draws the wheel (`terrane_app::radial_wheel`) and the gateway (`terrane_core::gateway`); this file is
//! what fills them. Names are working lore names and may change.
use crate::theme::{self, Rgb};

/// Why a slot cannot be picked now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    /// It is where you stand (Home, on the surface).
    Here,
    /// Not opened in this build: the line says why.
    Sealed(&'static str),
}

/// One slot of the Hemwheel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hold {
    pub key: &'static str,
    pub name: &'static str,
    /// The skill line under the name.
    pub skill: &'static str,
    /// The rim and sparks, in the skill's colour.
    pub rim: Rgb,
    /// The heart of the swirl: the far side's sky.
    pub heart: Rgb,
    /// The glyph code (`glyphs::glyph`), a skill glyph where the Hold has one.
    pub glyph: &'static str,
    pub lock: Option<Lock>,
}

const LOCKED: Rgb = theme::STROKE;

/// The eight slots, clockwise from the top.
pub const HOLDS: [Hold; 8] = [
    Hold {
        key: "home",
        name: "Home",
        skill: "the surface",
        rim: theme::EMBER,
        heart: [0xE0, 0x7A, 0x5F],
        glyph: "E067",
        lock: Some(Lock::Here),
    },
    Hold {
        key: "delverhold",
        name: "Delverhold",
        skill: "Mining",
        rim: [0xFF, 0xAA, 0x00],
        heart: [0x3A, 0x24, 0x52],
        glyph: "E053",
        lock: None,
    },
    Hold {
        key: "mossmere",
        name: "Mossmere",
        skill: "Foraging · Fishing",
        rim: [0x00, 0xAA, 0x00],
        heart: [0x55, 0xFF, 0xFF],
        glyph: "E054",
        lock: None,
    },
    Hold {
        key: "ondras_garden",
        name: "Ondra's Garden",
        skill: "Farming",
        rim: [0xFF, 0xFF, 0x55],
        heart: [0xF6, 0xB0, 0x6A],
        glyph: "E051",
        lock: None,
    },
    Hold {
        key: "the_rent",
        name: "The Rent",
        skill: "Combat",
        rim: [0xFF, 0x55, 0x55],
        heart: [0x2A, 0x10, 0x18],
        glyph: "E050",
        lock: Some(Lock::Sealed("Sealed for now")),
    },
    Hold {
        key: "the_gilt",
        name: "The Gilt",
        skill: "unknown fold",
        rim: LOCKED,
        heart: theme::NIGHT,
        glyph: "E066",
        lock: Some(Lock::Sealed("Not yet found")),
    },
    Hold {
        key: "the_hush",
        name: "The Hush",
        skill: "unknown fold",
        rim: LOCKED,
        heart: theme::NIGHT,
        glyph: "E066",
        lock: Some(Lock::Sealed("Not yet found")),
    },
    Hold {
        key: "the_heart",
        name: "The Heart",
        skill: "sealed",
        rim: LOCKED,
        heart: theme::NIGHT,
        glyph: "E066",
        lock: Some(Lock::Sealed("Sealed")),
    },
];

/// The line under a slot's name on the wheel: the skill, or why it is shut.
pub fn note(h: &Hold) -> &'static str {
    match h.lock {
        None => h.skill,
        Some(Lock::Here) => "You are here",
        Some(Lock::Sealed(why)) => why,
    }
}

/// Whether a slot can be conjured: inside a dimension only Home (Nate, 18 Dec), elsewhere the open Holds.
pub fn open_in(h: &Hold, in_dimension: bool) -> bool {
    if in_dimension {
        h.key == "home"
    } else {
        h.lock.is_none()
    }
}

/// `note`, inside a dimension: Home leads to the surface, the other Holds wait until you are home.
pub fn note_in(h: &Hold, in_dimension: bool) -> &'static str {
    match (in_dimension, h.key) {
        (true, "home") => h.skill,
        (true, _) if h.lock.is_none() => "Go home first",
        _ => note(h),
    }
}

/// The toast when a Thinway is walked through: the Holds are not built yet.
pub fn arrival_toast(h: &Hold) -> String {
    format!(
        "The Thinway to {} holds, but the far side is not built yet",
        h.name
    )
}

/// Seconds before the wheel can conjure again (creative waits for nothing).
pub const COOLDOWN: f32 = 5.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// The same promise in a real Garden world: breaking sampled cells restores them with no edit saved, and a cell the
    /// player placed breaks for good.
    #[test]
    fn broken_garden_cells_come_back_in_a_real_world() {
        use terrane_core::{block::AIR, dimension::break_block};
        let mut world = terrane_core::world::World::new(GARDEN_SEED, 1 << 28, None)
            .with_blocks(dimension_blocks(1).expect("blocks"));
        let table = respawn_table(1);
        let (mut kinds, mut checked) = (std::collections::BTreeSet::new(), 0);
        for x in (-96..=96).step_by(64) {
            for z in (-96..=96).step_by(64) {
                for y in (100..170).step_by(3) {
                    let id = world.get_block(x, y, z);
                    if id == AIR
                        || crate::blocks::def(id).is_some_and(|d| d.name.contains("water"))
                        || table.get(id) != terrane_core::dimension::Respawn::Instant
                    {
                        continue;
                    }
                    assert!(break_block(&mut world, &table, x, y, z, AIR), "{id}");
                    assert_eq!(world.get_block(x, y, z), id);
                    assert!(!world.is_edited(x, y, z));
                    kinds.insert(id);
                    checked += 1;
                }
            }
        }
        assert!(
            checked > 20 && kinds.len() > 3,
            "{checked} cells, {} kinds",
            kinds.len()
        );
        let (x, y, z) = (0, 100, 0);
        world.set_block(x, y, z, crate::blocks::REGISTRY.id_of("stone").unwrap());
        assert!(!break_block(&mut world, &table, x, y, z, AIR));
        assert_eq!(world.get_block(x, y, z), AIR);
    }

    /// Nate, 18 Dec: the whole Garden map is breakable and replaces itself. Every kind of block the layout makes (sampled
    /// over the whole island) can be broken by hand and, bar crops (replanted) and logs (a sapling), comes back.
    #[test]
    fn every_block_kind_of_the_garden_layout_breaks_and_restores() {
        use terrane_core::dimension::Respawn;
        let blocks = dimension_blocks(1).expect("garden blocks");
        let table = respawn_table(1);
        let half = crate::garden_layout::BORDER_HALF;
        let mut seen = std::collections::BTreeSet::new();
        let mut out = vec![0; 300];
        for x in (-half..=half).step_by(3) {
            for z in (-half..=half).step_by(3) {
                blocks(x, z, 0, 1, &mut out);
                seen.extend(out.iter().copied());
            }
        }
        assert!(
            seen.len() > 40,
            "the layout uses many kinds ({})",
            seen.len()
        );
        for id in seen {
            let name = crate::blocks::def(id).map_or("?", |d| d.name);
            if id == terrane_core::block::AIR || name.contains("water") {
                continue;
            }
            assert!(
                crate::breaking::breakable(id),
                "{name} can be broken in the Garden"
            );
            let crop = crate::farming::crop_of(id).is_some();
            let log = {
                let b = terrane_core::block::unvariant(id);
                terrane_core::block::is_tree(b) && !terrane_core::block::is_leaf(b)
            };
            let fruit = crate::orchard::is_fruiting(id) || crate::orchard::is_stem(id);
            let want = if crop || log || fruit || crate::cherry_bush::is_bush(id) {
                Respawn::Never
            } else {
                Respawn::Instant
            };
            assert_eq!(table.get(id), want, "{name}");
        }
    }

    #[test]
    fn eight_slots_with_real_glyphs_and_three_open() {
        assert_eq!(HOLDS.len(), 8);
        assert_eq!(HOLDS.iter().filter(|h| h.lock.is_none()).count(), 3);
        for h in HOLDS {
            assert!(
                crate::glyphs::GLYPHS.iter().any(|(c, _, _)| *c == h.glyph),
                "{}",
                h.key
            );
        }
    }
}

/// The designer table of blocks that regrow when broken, for dimension `id` (0 = the main world). Data only: the
/// rows are authored per block (Nate, 17 Dec), and a block not listed never respawns. Player-placed or changed cells
/// never regrow, whatever the table says (the break path checks).
pub fn respawn_table(id: u32) -> terrane_core::dimension::RespawnTable {
    let t = terrane_core::dimension::RespawnTable::default();
    match id {
        // Ondra's Garden: the rows live in `garden_rules::INSTANT_BLOCKS`.
        1 => crate::garden_rules::respawn_table(&crate::blocks::REGISTRY),
        _ => t,
    }
}
/// How far the top bar's dimension tab pushes the cards under the pill down, in points (0 at home). The sky step sets it
/// each frame; the biome, block and tier cards add it to their top.
pub fn bar_extra() -> f32 {
    f32::from_bits(BAR_EXTRA.load(std::sync::atomic::Ordering::Relaxed))
}

/// See `bar_extra`.
pub fn set_bar_extra(v: f32) {
    BAR_EXTRA.store(v.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

static BAR_EXTRA: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The Hold whose dimension has this id (the one the player is standing in), for the top bar's tab.
pub fn hold_of_dimension(id: u32) -> Option<&'static Hold> {
    HOLDS
        .iter()
        .find(|h| dimension(h).is_some_and(|d| d.id == id))
}

/// The Hold a Thinway leads to as a dimension of its own, or `None` while that Hold is not built (walking through
/// shows the toast). Ondra's Garden is the first: a fixed seed, the same on every world, a square of `garden_layout::BORDER_HALF`, saved in
/// `dim_garden` inside the world's folder. Its blocks come from `garden_layout` (`dimension_blocks`).
pub fn dimension(h: &Hold) -> Option<terrane_core::dimension::DimensionSpec> {
    match h.key {
        "ondras_garden" => Some(terrane_core::dimension::DimensionSpec {
            id: 1,
            seed: GARDEN_SEED,
            // 0: the main world's budget (Nate, 17 Dec: same budget on the MacBook).
            budget: 0,
            // The Garden map's own border; its spawn is at the origin, well inside.
            limit: Some(terrane_core::bounds::Limit::square(
                crate::garden_layout::BORDER_HALF,
            )),
            save_dir: "dim_garden".into(),
        }),
        _ => None,
    }
}

/// The Garden's seed: fixed, so every world has the same Garden and its generation cache is shared.
pub const GARDEN_SEED: u64 = crate::garden_layout::FIXED_SEED;

/// How far above a column's top the Garden's tallest landmark reaches; above that a column is all air.
const LANDMARK_UP: i32 = 64;

/// The blocks of an authored dimension, for `World::with_blocks`: the Garden's fixed map (`garden_layout`), its cell
/// names resolved to block ids once. A hook whose block is not in the table yet takes its fallback. `None` for a
/// world generated as terrain.
pub fn dimension_blocks(id: u32) -> Option<terrane_core::gen::BlockFn> {
    if id != 1 {
        return None;
    }
    let ids: std::collections::HashMap<&'static str, terrane_core::block::BlockId> =
        crate::ids::BLOCK_NAMES
            .iter()
            .enumerate()
            .map(|(i, n)| (*n, i as terrane_core::block::BlockId))
            .collect();
    let air = terrane_core::block::AIR;
    Some(std::sync::Arc::new(move |x, z, y0, step, out| {
        let has = |n: &str| ids.contains_key(n);
        let id_of = |c: crate::garden_layout::Cell| {
            c.name(&has)
                .and_then(|n| ids.get(n).copied())
                .unwrap_or(air)
        };
        // Each column is worked out once; cells well above its top are air (landmarks rise at most `LANDMARK_UP`).
        let Some(c) = crate::garden_layout::column(x, z) else {
            // Open void is air, except where water leaves the island and falls to the world floor.
            if crate::garden_water::network().touches(x, z) {
                for (i, b) in out.iter_mut().enumerate() {
                    *b = id_of(crate::garden_layout::cell(x, y0 + i as i32 * step, z));
                }
            } else {
                out.fill(air);
            }
            return;
        };
        let mut cells = crate::garden_layout::ColumnCells::new(&c, x, z);
        // Cells repeat down a column (soil, stone, water), so the last name looked up is usually the next one.
        let mut last = (crate::garden_layout::Cell::Air, air);
        for (i, b) in out.iter_mut().enumerate() {
            let y = y0 + i as i32 * step;
            // Below `c.bottom` is void, except for fill the water module puts under reshaped ground: `cell_in` knows.
            *b = if y > c.top + LANDMARK_UP {
                air
            } else {
                let cell = cells.at(y);
                if cell != last.0 {
                    last = (cell, id_of(cell));
                }
                last.1
            };
        }
    }))
}

/// Blocks from the way home that arrivals stand: they step out of it (Nate, 21 Dec: walk in, pop out the other side).
pub const ARRIVE_BACK: f32 = terrane_core::gateway::EXIT;
/// Where a scripted walk home starts: close enough that the world behind the portal is loading.
pub const APPROACH_BACK: f32 = 14.0;
/// The home portal's colours inside a dimension (Nate, 18 Dec: gray), for the fixed one and a conjured one.
pub const HOME_RIM: Rgb = [0xA4, 0xA4, 0xAC];
pub const HOME_HEART: Rgb = [0x6C, 0x6C, 0x76];
/// The return portal always stands open (Nate, 21 Dec). The world behind it is loaded when the player comes this close
/// (blocks, level), about three seconds at a sprint, and let go past `RETURN_FAR`.
pub const RETURN_NEAR: f32 = 20.0;
pub const RETURN_FAR: f32 = 30.0;

/// The Garden's return portal cell, which is also where arrivals come in (Nate, 18 Dec: one spot on the island's
/// edge).
fn garden_portal() -> [i32; 3] {
    crate::garden_layout::RETURN_PORTAL
}

/// The way inward from a portal cell: toward the island's middle (the origin), or south when it sits on the middle.
fn inward(x: f32, z: f32) -> [f32; 2] {
    let len = x.hypot(z);
    if len < 1.0 {
        [0.0, 1.0]
    } else {
        [-x / len, -z / len]
    }
}

/// The way home in a dimension (Nate, 18 Dec): a fixed portal that always stands open and sends them to the world spawn. Its feet centre and the way it faces (inward, over the island).
pub fn dimension_return(id: u32) -> Option<([f32; 3], [f32; 3])> {
    (id == 1).then(|| {
        let [x, y, z] = garden_portal();
        let (x, z) = (x as f32 + 0.5, z as f32 + 0.5);
        let [dx, dz] = inward(x, z);
        ([x, y as f32, z], [dx, 0.0, dz])
    })
}

/// Where a dimension's arrivals stand: eye, yaw and pitch. They come out of the portal: `ARRIVE_BACK` blocks in front
/// of it, facing the island with the portal behind them, so the whole island lies ahead.
pub fn dimension_spawn(id: u32) -> Option<([f32; 3], f32, f32)> {
    let ([px, py, pz], [dx, _, dz]) = dimension_return(id)?;
    let (x, z) = (px + dx * ARRIVE_BACK, pz + dz * ARRIVE_BACK);
    Some(([x, py + 1.62, z], dz.atan2(dx), -0.1))
}

/// Below this height a player in the dimension has fallen off its island: they are put back at the arrival spot.
pub fn dimension_void_y(id: u32) -> Option<f32> {
    (id == 1).then_some(crate::garden_layout::VOID_RESCUE_Y as f32)
}

/// A spot `APPROACH_BACK` blocks in front of the return portal, facing it: where a test walks home from.
pub fn return_approach(id: u32) -> Option<([f32; 3], f32)> {
    let ([px, py, pz], [dx, _, dz]) = dimension_return(id)?;
    Some((
        [px + dx * APPROACH_BACK, py, pz + dz * APPROACH_BACK],
        (-dz).atan2(-dx),
    ))
}

#[cfg(test)]
mod dimension_tests {
    use super::*;

    #[test]
    fn garden_spawn_stands_on_ground_inside_the_border() {
        let g = dimension_blocks(1).expect("garden blocks");
        let f = |x: i32, y: i32, z: i32| {
            let mut out = [terrane_core::block::AIR; 1];
            g(x, z, y, 1, &mut out);
            out[0]
        };
        let [x, y, z] = crate::garden_layout::SPAWN;
        // The arrival spot stands on ground too, clear of the return portal.
        let (eye, _, _) = dimension_spawn(1).unwrap();
        let (ax, ay, az) = (
            eye[0].floor() as i32,
            (eye[1] - 1.62).floor() as i32,
            eye[2].floor() as i32,
        );
        assert_ne!(
            f(ax, ay - 1, az),
            terrane_core::block::AIR,
            "ground under the arrival"
        );
        assert_eq!(f(ax, ay, az), terrane_core::block::AIR);
        assert!(APPROACH_BACK < RETURN_NEAR);
        assert_ne!(
            f(x, y - 1, z),
            terrane_core::block::AIR,
            "ground under the spawn"
        );
        assert_eq!(f(x, y, z), terrane_core::block::AIR, "feet in air");
        let lim = dimension(&HOLDS[3]).unwrap().limit.unwrap();
        assert!(lim.contains_block(x, z));
    }

    #[test]
    fn garden_columns_match_the_layout_cell_by_cell() {
        let g = dimension_blocks(1).unwrap();
        let ids = crate::ids::BLOCK_NAMES;
        let has = |n: &str| ids.contains(&n);
        for (x, z) in [
            (0, 198),
            (0, 186),
            (5, 0),
            (-120, 30),
            (90, -150),
            (300, 0),
            (6, 198),
            // Water falling off the edge over open void, and the ground dug under the south lake.
            (-201, -85),
            (51, -205),
            (-92, 99),
        ] {
            // The whole height the layout uses (the island sits at GROUND_Y 128 since #1617).
            let mut col = [terrane_core::block::AIR; (crate::garden_layout::TOP_Y + 16) as usize];
            g(x, z, 0, 1, &mut col);
            for (y, &b) in col.iter().enumerate() {
                let want = crate::garden_layout::cell(x, y as i32, z)
                    .name(&has)
                    .and_then(|n| ids.iter().position(|m| *m == n))
                    .map_or(terrane_core::block::AIR, |i| {
                        i as terrane_core::block::BlockId
                    });
                assert_eq!(b, want, "({x}, {y}, {z})");
            }
        }
    }

    /// `LANDMARK_UP` must cover everything the layout builds above a column's top (trees, spires), or the
    /// dimension would cut it off. Coarse grid over the whole island.
    #[test]
    fn landmarks_fit_under_the_column_cutoff() {
        let has = |_: &str| true;
        for x in (-260..=260).step_by(3) {
            for z in (-260..=260).step_by(3) {
                let Some(c) = crate::garden_layout::column(x, z) else {
                    continue;
                };
                for y in c.top + LANDMARK_UP + 1..=crate::garden_layout::TOP_Y + 16 {
                    assert!(
                        crate::garden_layout::cell(x, y, z).name(&has).is_none(),
                        "block above the cutoff at ({x}, {y}, {z})"
                    );
                }
            }
        }
    }
}
