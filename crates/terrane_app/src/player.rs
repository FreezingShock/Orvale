//! The player: the eye the camera sits on, the body that walks, swims and falls, and the look (yaw and pitch).
//!
//! The body's physics is `terrane_core::player`. It needs the blocks around it, and those live on the world
//! thread. So the world thread sends the solid and water bits of every finest-level chunk it meshes
//! (`Msg::Solid`), and the body steps against those bits here. That keeps the physics off the world thread and
//! adds no round trip per frame. A chunk the body has not received yet counts as solid, and the body waits
//! until the chunk under its feet has arrived (see `App::update_player`).
use glam::Vec3;
use std::collections::HashMap;
use terrane_core::block::BlockId;
use terrane_core::{
    anim::{Animator, Motion, Pose},
    block::{Block, AIR},
    camera::{Follow, Orbit},
    chunk::{idx, Chunk},
    mesh::occludes,
    player::{
        is_solid, Blocks, Input as BodyInput, EV_AIR_JUMP, EV_JUMP, EV_LAND, EYE_HEIGHT,
        HALF_WIDTH, SPRINT_SPEED,
    },
    ChunkPos, CS, CS3,
};

/// The top of the generated world, in blocks. Everything above is sky.
const TOP: i32 = terrane_core::WORLD_CHUNKS_Y * CS as i32;

/// The gap kept from the body's edges when working out which cells its footprint covers.
const EPS: f32 = 1e-4;

/// Radians of turn per mouse count at a sensitivity of 1.0 (see `Settings::mouse_sensitivity`).
const LOOK_PER_COUNT: f32 = 0.0022;
/// Pitch limit in radians, just short of straight up and down.
const PITCH_LIMIT: f32 = 1.5533; // 89 degrees, as Minecraft allows (90 would flip the up vector)

/// `u64` words in one chunk's bit array: one bit per cell.
pub(crate) const WORDS: usize = CS3 / 64;
const STONE: BlockId = Block::Stone as BlockId;
const WATER: BlockId = Block::Water as BlockId;

/// Which cells of one finest-level chunk are solid, which are water and which block lantern light, one bit per
/// cell in `idx` order. `occ` is the mesher's occlusion rule (see `terrane_core::mesh::occludes`): leaves, glass
/// and water let light through.
pub(crate) struct Bits {
    solid: [u64; WORDS],
    water: [u64; WORDS],
    occ: [u64; WORDS],
    /// Cells whose block has a collision box of its own (a slab, a fence) or a shape rule (a stair, a pane): a bit per
    /// cell, and the block ids in cell order, so the body reads the real block there and collides with its boxes
    /// (`block::collider`, `block::shaped_boxes`). Without this a stair read as a full stone cube.
    part: [u64; WORDS],
    parts: Vec<(u16, BlockId)>,
    /// The highest cell in each column (`x + z * CS`) that stops rain and snow: anything solid (leaves too), any
    /// block with a shape or box of its own (stairs, slabs, fences), or water. 0 when the column is open; else the cell's y + 1, with `TOP_LEAF` or `TOP_WATER` set for what it is.
    tops: [u8; CS * CS],
}

/// In `Bits::tops`: the top cell is leaves.
pub(crate) const TOP_LEAF: u8 = 0x40;
/// In `Bits::tops`: the top cell is water.
pub(crate) const TOP_WATER: u8 = 0x80;

impl Bits {
    /// Read a chunk's cells into bits. Runs on the world thread, once per chunk it meshes.
    pub(crate) fn from_chunk(chunk: &Chunk) -> Box<Bits> {
        let mut bits = Box::new(Bits {
            solid: [0; WORDS],
            water: [0; WORDS],
            occ: [0; WORDS],
            part: [0; WORDS],
            parts: Vec::new(),
            tops: [0; CS * CS],
        });
        for i in 0..CS3 {
            let id = chunk.get(i);
            if terrane_core::block::collider(id).is_some() || terrane_core::block::is_shaped(id) {
                bits.part[i / 64] |= 1 << (i % 64);
                bits.parts.push((i as u16, id));
            }
            if is_solid(id) {
                bits.solid[i / 64] |= 1 << (i % 64);
            } else if terrane_core::block::is_water(id) {
                bits.water[i / 64] |= 1 << (i % 64);
            }
            if occludes(id) {
                bits.occ[i / 64] |= 1 << (i % 64);
            }
            // Cells run x, then z, then y, so a later cell in a column is always higher.
            // Stairs, slabs and fences are prop-shaped for the body (their own boxes) but still keep the rain off: a
            // village roof is made of stairs.
            let water = terrane_core::block::is_water(id);
            let shaped =
                terrane_core::block::collider(id).is_some() || terrane_core::block::is_shaped(id);
            if water || shaped || is_solid(id) {
                let flag = if water {
                    TOP_WATER
                } else if terrane_core::block::is_leaf(id) {
                    TOP_LEAF
                } else {
                    0
                };
                bits.tops[i % (CS * CS)] = ((i / (CS * CS)) as u8 + 1) | flag;
            }
        }
        bits
    }

    fn bit(words: &[u64; WORDS], i: usize) -> bool {
        words[i / 64] & (1 << (i % 64)) != 0
    }
}

/// The blocks the body can see: the bits of every finest-level chunk the world has sent so far.
#[derive(Default)]
pub struct Collision {
    chunks: HashMap<ChunkPos, Box<Bits>>,
    /// While flying, a chunk that has not arrived reads as air, so flight is never stopped by the loading edge.
    pub(crate) unloaded_air: bool,
}

impl Collision {
    /// How many finest-level chunks the table holds.
    pub(crate) fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    pub(crate) fn insert(&mut self, pos: ChunkPos, bits: Box<Bits>) {
        self.chunks.insert(pos, bits);
    }

    pub(crate) fn remove(&mut self, pos: ChunkPos) {
        self.chunks.remove(&pos);
    }

    /// Does the block at (x, y, z) stop lantern light? A chunk that has not arrived counts as open. Used by
    /// `light_grid` to pack the occupancy the shaders test against.
    pub(crate) fn occludes_at(&self, x: i32, y: i32, z: i32) -> bool {
        let (pos, i) = locate(x, y, z);
        self.chunks
            .get(&pos)
            .is_some_and(|bits| Bits::bit(&bits.occ, i))
    }

    /// The surface of the water at a point, or None when the point is not under water: up from the point's cell while
    /// the cells are water (at most 64), the top cell counted full. For a camera that is not the body's eye (capture
    /// poses, the third-person view); the body's own test (`terrane_core::player`) also reads flowing amounts.
    pub(crate) fn water_top_at(&self, p: [f32; 3]) -> Option<f32> {
        let (x, z) = (p[0].floor() as i32, p[2].floor() as i32);
        let mut y = p[1].floor() as i32;
        let water = |y: i32| {
            let (pos, i) = locate(x, y, z);
            self.chunks
                .get(&pos)
                .is_some_and(|bits| Bits::bit(&bits.water, i))
        };
        if !water(y) {
            return None;
        }
        for _ in 0..64 {
            if !water(y + 1) {
                break;
            }
            y += 1;
        }
        Some(y as f32 + 1.0)
    }

    /// The top of the highest cell over column (x, z) that stops rain (solid, leaves or water), searched down from
    /// the world's top, and its `TOP_*` flags. Chunks that have not arrived count as open sky. None when the whole
    /// column is open.
    pub(crate) fn rain_top(&self, x: i32, z: i32) -> Option<(i32, u8)> {
        let c = CS as i32;
        let (cx, cz) = (x.div_euclid(c), z.div_euclid(c));
        let col = (x.rem_euclid(c) + z.rem_euclid(c) * c) as usize;
        for cy in (0..terrane_core::WORLD_CHUNKS_Y).rev() {
            if let Some(b) = self.chunks.get(&ChunkPos::new(0, cx, cy, cz)) {
                let t = b.tops[col];
                if t & 0x3f != 0 {
                    return Some((cy * c + (t & 0x3f) as i32, t & (TOP_LEAF | TOP_WATER)));
                }
            }
        }
        None
    }

    /// A chunk with pseudo-random light-stopping bits, for tests.
    #[cfg(test)]
    pub(crate) fn insert_test_chunk(&mut self, pos: ChunkPos, seed: &mut u64) {
        let mut bits = Box::new(Bits {
            solid: [0; WORDS],
            water: [0; WORDS],
            occ: [0; WORDS],
            part: [0; WORDS],
            parts: Vec::new(),
            tops: [0; CS * CS],
        });
        for w in bits.occ.iter_mut() {
            *seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *w = *seed;
        }
        self.chunks.insert(pos, bits);
    }

    /// The light-stopping bits of the finest-level chunk at `pos`, if it has arrived, one bit per cell in the chunk's
    /// own order. `light_grid` reads a chunk once instead of looking one block up at a time.
    pub(crate) fn occ_bits(&self, pos: ChunkPos) -> Option<&[u64; WORDS]> {
        self.chunks.get(&pos).map(|b| &b.occ)
    }

    /// Is the block at (x, y, z) solid? A chunk that has not arrived counts as air, so a thrown item falls through
    /// unknown terrain until it arrives rather than stopping on it. Used by thrown items (`terrane_core::toss`).
    pub(crate) fn solid_at(&self, x: i32, y: i32, z: i32) -> bool {
        let (pos, i) = locate(x, y, z);
        self.chunks
            .get(&pos)
            .is_some_and(|bits| Bits::bit(&bits.solid, i))
    }

    /// Has the finest-level chunk that holds `feet` arrived, and the one `reach` blocks below it? The body does not
    /// move until both have. `reach` is how far a fall can carry the feet in this frame. Without the second check a
    /// fast fall steps into a chunk that has not arrived, which reads as stone, and lands on it at the chunk's top.
    pub(crate) fn loaded(&self, feet: [f32; 3], reach: f32) -> bool {
        if self.unloaded_air {
            return true;
        }
        self.arrived_at(feet, 0.0) && (reach <= 0.0 || self.arrived_at(feet, reach))
    }

    /// Has the finest-level chunk holding the cell `drop` blocks below `feet` arrived? Nothing is generated above
    /// the world's top or below y = 0 (below is solid by rule), so those always count as arrived.
    fn arrived_at(&self, feet: [f32; 3], drop: f32) -> bool {
        let y = (feet[1] - drop).floor() as i32;
        if !(0..TOP).contains(&y) {
            return true;
        }
        let (pos, _) = locate(feet[0].floor() as i32, y, feet[2].floor() as i32);
        self.chunks.contains_key(&pos)
    }

    /// The height the feet would stand at if the body were set down with its feet at `feet`: the top of the
    /// highest solid block under any cell its footprint covers, from the feet's height down to y = 0. None while
    /// a chunk on the way has not arrived, so the answer is not known yet.
    pub(crate) fn ground_under(&self, feet: [f32; 3]) -> Option<f32> {
        let from = feet[1].floor() as i32;
        let lo = |v: f32| (v - HALF_WIDTH + EPS).floor() as i32;
        let hi = |v: f32| (v + HALF_WIDTH - EPS).floor() as i32;
        let mut top: Option<i32> = None;
        for x in lo(feet[0])..=hi(feet[0]) {
            for z in lo(feet[2])..=hi(feet[2]) {
                let column = self.column_top(x, from, z)?;
                top = Some(top.map_or(column, |t| t.max(column)));
            }
        }
        // A column with no solid block down to y = 0 has the world floor under it, at y = 0.
        Some(top.unwrap_or(-1) as f32 + 1.0)
    }

    /// The highest solid cell in column (x, z) at or below `from`, or -1 when there is none down to y = 0. None when
    /// a chunk on the way has not arrived.
    fn column_top(&self, x: i32, from: i32, z: i32) -> Option<i32> {
        for y in (0..=from).rev() {
            let (pos, i) = locate(x, y, z);
            let bits = self.chunks.get(&pos)?;
            if Bits::bit(&bits.solid, i) {
                return Some(y);
            }
        }
        Some(-1)
    }
}

/// The finest-level chunk holding block (x, y, z), and the cell's index inside it.
fn locate(x: i32, y: i32, z: i32) -> (ChunkPos, usize) {
    let c = CS as i32;
    (
        ChunkPos::new(0, x.div_euclid(c), y.div_euclid(c), z.div_euclid(c)),
        idx(
            x.rem_euclid(c) as usize,
            y.rem_euclid(c) as usize,
            z.rem_euclid(c) as usize,
        ),
    )
}

impl Blocks for Collision {
    /// The core only asks whether a block is solid, water or neither, so the answer is one stone or water
    /// block id, or air. A chunk that has not arrived is stone: the body does not fall into unloaded ground.
    fn block(&mut self, x: i32, y: i32, z: i32) -> BlockId {
        let (pos, i) = locate(x, y, z);
        match self.chunks.get(&pos) {
            // Above the world's top nothing is ever generated: open sky, so flight has no ceiling.
            None if y >= TOP => AIR,
            None if self.unloaded_air => AIR,
            None => STONE,
            Some(bits) if Bits::bit(&bits.part, i) => bits
                .parts
                .binary_search_by_key(&(i as u16), |p| p.0)
                .map_or(STONE, |k| bits.parts[k].1),
            Some(bits) if Bits::bit(&bits.solid, i) => STONE,
            Some(bits) if Bits::bit(&bits.water, i) => WATER,
            Some(_) => AIR,
        }
    }
}

/// The eye's position, yaw (around the Y axis) and pitch (up and down), in blocks and radians, plus the body.
pub struct Player {
    /// The eye, where the camera is. It equals `body.eye()` after each step.
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    /// The body the eye rides on. `fly` on it switches between walking and free flight.
    pub body: terrane_core::player::Player,
    /// Which perspective the camera is in, the one it is leaving, and how far the change has got (0..1).
    pub view: Perspective,
    pub from_view: Perspective,
    pub blend: f32,
    /// Where an interrupted change started from: offset from the head, yaw, pitch and view width.
    from_here: Option<(Vec3, f32, f32, f32)>,
    /// The camera's look direction this frame (it differs from `forward` in the front view).
    pub look: Vec3,
    /// The camera rigs behind and in front of the figure, and the field-of-view factor asked for this frame.
    pub orbit: Orbit,
    pub orbit_front: Orbit,
    pub fov: f32,
    /// Head bob and landing dip are on (the setting `head_bob`). Set from the settings each frame.
    pub head_bob: bool,
    /// Camera feel (`terrane_core::camfeel`): trauma shake, sprint and bow view width, and the bob's ease. It only
    /// acts while `feel_on` (not in a scripted capture, unless asked), and the three settings below shape it.
    pub feel: terrane_core::camfeel::CamFeel,
    pub feel_on: bool,
    pub shake_on: bool,
    pub fov_effects: bool,
    /// The head bob's height scale and the bow's draw, 0 to 1, for the view width.
    pub bob_amount: f32,
    pub bow_pull: f32,
    /// The snappy feel is on (the setting `snappy_feel`): a wider view while sprinting and a smooth step up ledges.
    pub snappy: bool,
    /// Sprint view widening, 0 to 1, eased toward whether the body is sprinting.
    sprint_fov: f32,
    /// How far the first-person eye still sits below where a step up put the body, in blocks. Settles to 0.
    step_off: f32,
    last_feet_y: f32,
    last_grounded: bool,
    /// Mouse look still to apply: yaw and pitch in radians. Only used with smooth look on; raw look applies at once.
    look_pending: (f32, f32),
    /// The walk cycle's phase, in radians, and how far the eye is down from a landing (blocks, decays to 0).
    bob_phase: f32,
    land_dip: f32,
    /// The figure's procedural animation and this frame's pose.
    pub anim: Animator,
    /// One-shot flags for the third-person figure: a swing started, and a hit landed. Cleared by `animate`.
    pub act_strike: bool,
    pub act_hurt: bool,
    /// A block is being broken: the figure's arm keeps swinging.
    pub act_working: bool,
    /// The keyed move playing on the arm this frame (see `app::attack`); rest when none.
    pub act_beat: terrane_core::moves::Beat,
    /// Blocks from the feet to the ground while falling (set by the app), so the figure can brace for a landing.
    pub ground_gap: Option<f32>,
    pub pose: Pose,
}

/// The three camera perspectives, cycled with R: first, behind, front, first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perspective {
    /// Behind and over the shoulder (the default).
    Behind,
    /// From the body's eye.
    First,
    /// In front, looking back at the figure.
    Front,
}

impl Perspective {
    pub fn next(self) -> Perspective {
        match self {
            Perspective::First => Perspective::Behind,
            Perspective::Behind => Perspective::Front,
            Perspective::Front => Perspective::First,
        }
    }
}

/// Seconds a change of perspective takes.
const VIEW_BLEND_TIME: f32 = 0.35;
/// Smooth mouse look: how fast a turn catches up with the mouse, per second (about 40 ms to settle most of it).
const LOOK_SMOOTH_RATE: f32 = 26.0;
/// Head bob: how far the eye rises and falls at a walk or sprint, in blocks, and its rate per unit of speed (radians).
const BOB_HEIGHT: f32 = 0.035;
const BOB_RATE: f32 = 10.5;
/// Landing dip: the eye drops this many blocks per block-per-second of landing speed, up to the cap, and settles back.
const LAND_DIP_PER_SPEED: f32 = 0.006;
const LAND_DIP_MAX: f32 = 0.2;
const LAND_DIP_DECAY: f32 = 9.0;
/// The landing dip settles faster with the snappy feel.
const SNAPPY_LAND_DIP_DECAY: f32 = 14.0;
/// Sprint view: widens the field of view by this fraction at full sprint, and how fast it follows (per second).
const SPRINT_FOV: f32 = 0.08;
const SPRINT_FOV_RATE: f32 = 9.0;
/// A step up a stair or slab is hidden from the first-person eye, which catches up at this rate per second.
const STEP_EASE_RATE: f32 = 16.0;

/// The camera orbits this far above the feet: just over the figure's head.
pub const PIVOT_HEIGHT: f32 = 1.62; // eye height, the pivot Minecraft orbits

/// The body's feet for an eye at `eye`.
fn feet_of(eye: Vec3) -> [f32; 3] {
    [eye.x, eye.y - EYE_HEIGHT, eye.z]
}

impl Player {
    /// A player with its eye at `eye` looking along `yaw` and `pitch`, standing (not flying).
    pub fn new(eye: Vec3, yaw: f32, pitch: f32) -> Player {
        Player {
            pos: eye,
            yaw,
            pitch,
            body: terrane_core::player::Player::new(feet_of(eye)),
            view: Perspective::Behind,
            from_view: Perspective::Behind,
            blend: 1.0,
            from_here: None,
            look: Vec3::X,
            orbit: Orbit::default(),
            orbit_front: Orbit::default(),
            fov: 1.0,
            head_bob: true,
            feel: Default::default(),
            feel_on: true,
            shake_on: true,
            fov_effects: true,
            bob_amount: 1.0,
            bow_pull: 0.0,
            snappy: true,
            sprint_fov: 0.0,
            step_off: 0.0,
            last_feet_y: 0.0,
            last_grounded: false,
            look_pending: (0.0, 0.0),
            bob_phase: 0.0,
            land_dip: 0.0,
            anim: Animator::new(yaw),
            act_strike: false,
            act_hurt: false,
            act_working: false,
            act_beat: terrane_core::moves::REST,
            ground_gap: None,
            pose: Pose::default(),
        }
    }

    /// Put the eye at `eye` and stop the body there: no velocity, not on the ground. Used when the seed
    /// changes and when a capture run puts the camera on a pose. The fly setting is kept.
    /// Keeps the body inside the world border on x and z (`limit`). The camera moves by the same amount, so the view
    /// stays put relative to the body. Called after every step, so walking into the border stops there.
    pub fn keep_inside(&mut self, limit: terrane_core::bounds::Limit) {
        let f = self.body.feet;
        let [x, z] = limit.clamp_xz(f[0], f[2]);
        if x != f[0] {
            self.pos.x += x - f[0];
            self.body.feet[0] = x;
            self.body.vel[0] = 0.0;
        }
        if z != f[2] {
            self.pos.z += z - f[2];
            self.body.feet[2] = z;
            self.body.vel[2] = 0.0;
        }
    }

    pub fn set_eye(&mut self, eye: Vec3) {
        self.pos = eye;
        self.body.feet = feet_of(eye);
        self.body.vel = [0.0; 3];
        self.body.on_ground = false;
        self.body.in_water = false;
        self.orbit.reset();
        self.orbit_front.reset();
        self.blend = 1.0;
        self.look = self.forward();
    }

    /// Move to the next perspective, easing from wherever the camera is now.
    pub fn cycle_view(&mut self) {
        // Pressed again mid-change: start the new change from where the camera is now, not from a view spot,
        // so the camera never jumps. Kept relative to the head so it still follows a moving body.
        self.from_here = (self.blend < 1.0).then(|| {
            let f = self.body.feet;
            let pivot = Vec3::new(f[0], f[1] + PIVOT_HEIGHT, f[2]);
            (
                self.pos - pivot,
                self.look.z.atan2(self.look.x),
                self.look.y.clamp(-1.0, 1.0).asin(),
                self.fov,
            )
        });
        self.from_view = self.view;
        self.view = self.view.next();
        self.blend = 0.0;
    }

    /// Is the figure drawn? Not in first person, once the change into it is mostly done. Flying keeps the figure.
    pub fn figure_visible(&self) -> bool {
        !(self.view == Perspective::First && self.blend > 0.7) && !self.camera_in_figure()
    }

    /// Is the camera inside the figure's own box (feet to just over the hat, a little wider than the body)? Under a
    /// low roof or a canopy the third-person boom pulls the camera in to the pivot over the head, and the screen
    /// filled with the inside of the hat: one flat box colour (PC stream run, 13 Dec 2026). There the figure is left
    /// out, as Minecraft does when its camera ends up inside the player.
    pub fn camera_in_figure(&self) -> bool {
        let f = self.body.feet;
        let p = self.pos;
        let half = 0.6;
        (p.x - f[0]).abs() < half
            && (p.z - f[2]).abs() < half
            && p.y > f[1] - 0.1
            && p.y < f[1] + PIVOT_HEIGHT + 0.5
    }

    /// Is the camera behind or in front of the figure (not at the eye)?
    pub fn third(&self) -> bool {
        self.view != Perspective::First
    }

    /// Stand the body with its feet at `feet_y`, not moving: used once the ground under the spawn has arrived.
    pub fn place_on_ground(&mut self, feet_y: f32) {
        self.body.feet[1] = feet_y;
        self.body.vel = [0.0; 3];
        self.body.on_ground = true;
        self.body.in_water = false;
        self.pos = Vec3::from_array(self.body.eye());
        self.look = self.forward();
    }

    /// Should the camera ease its height toward the body? Only on the ground, where a step up is the height change
    /// worth smoothing. In the air the body's own motion is already smooth, and the ease trails a fall by
    /// speed / 18 blocks: at about 54 blocks per second that passes the core's 3-block cutoff, so the pivot snapped
    /// back every frame and the camera jolted through a fast fall.
    pub fn eases_height(&self) -> bool {
        !self.body.fly && self.body.on_ground
    }

    /// How far the feet can drop in a frame of `dt` seconds, plus one block for the cell they stand on. The chunks
    /// covering that span must have arrived before the body moves (see `Collision::loaded`).
    pub fn fall_reach(&self, dt: f32) -> f32 {
        (-self.body.vel[1]).max(0.0) * dt + 1.0
    }

    /// Advance the body by `dt` seconds against the loaded blocks, then animate the figure and place the camera.
    pub fn step(&mut self, blocks: &mut Collision, input: BodyInput, dt: f32) {
        self.body.step(blocks, input, dt);
        self.animate(dt, input.speed);
        self.place_camera(blocks, dt, input.speed);
    }

    /// Feed this frame's movement to the animator.
    pub fn animate(&mut self, dt: f32, speed_mult: f32) {
        let b = &self.body;
        let ev = b.events;
        let motion = Motion {
            vel: b.vel,
            on_ground: b.on_ground,
            in_water: b.in_water,
            sprinting: b.sprinting,
            sliding: b.sliding,
            crouching: b.crouching,
            flying: b.fly,
            mantle: b.mantle_progress(),
            air_jump: ev & EV_AIR_JUMP != 0,
            jump: ev & EV_JUMP != 0,
            landed: (ev & EV_LAND != 0).then_some(b.land_speed),
            look_yaw: self.anim.facing,
            run_speed: SPRINT_SPEED * speed_mult.max(0.1),
            // The dwarf's hips are 0.4 blocks up (orvale_core::character::PIVOTS).
            leg: 0.4,
            strike: self.act_strike,
            working: self.act_working,
            hurt: self.act_hurt,
            ground_gap: self.ground_gap,
            beat: self.act_beat,
        };
        self.act_strike = false;
        self.act_hurt = false;
        if let (Some(fall), true) = (motion.landed, self.head_bob) {
            self.land_dip = (fall * LAND_DIP_PER_SPEED).min(LAND_DIP_MAX);
        }
        self.pose = self.anim.update(&motion, dt);
    }

    /// Put the camera for this frame: each perspective's spot, eased between the old and new one after R.
    pub fn place_camera(&mut self, blocks: &mut Collision, dt: f32, speed_mult: f32) {
        self.blend = (self.blend + dt / VIEW_BLEND_TIME).min(1.0);
        if self.blend >= 1.0 {
            self.from_here = None;
        }
        let (fwd, right, _) = self.basis();
        let f = self.body.feet;
        // A step up onto a stair or slab moves the feet at once; the eye eases up instead of jolting.
        let rose = f[1] - self.last_feet_y;
        if self.snappy
            && self.last_grounded
            && self.body.on_ground
            && !self.body.fly
            && rose > 0.05
            && rose <= 1.01
        {
            self.step_off += rose;
        }
        self.last_feet_y = f[1];
        self.last_grounded = self.body.on_ground;
        self.step_off *= (-dt * STEP_EASE_RATE).exp();
        if !self.snappy || self.step_off < 0.002 {
            self.step_off = 0.0;
        }
        let want = if self.snappy && self.body.sprinting && !self.body.fly {
            1.0
        } else {
            0.0
        };
        self.sprint_fov += (want - self.sprint_fov) * (1.0 - (-dt * SPRINT_FOV_RATE).exp());
        let run = SPRINT_SPEED * speed_mult.max(0.1);
        let mut speed = self.body.ground_speed() / run;
        if self.body.sliding {
            speed += 0.3;
        }
        let pivot = [f[0], f[1] + PIVOT_HEIGHT, f[2]];
        // Both rigs run every frame, so a change starts from a camera that is already settled.
        let behind = self.orbit.update(
            blocks,
            Follow {
                pivot,
                fwd: fwd.to_array(),
                right: right.to_array(),
                speed,
                smooth_y: self.eases_height(),
            },
            dt,
        );
        let front = self.orbit_front.update(
            blocks,
            Follow {
                pivot,
                fwd: (-fwd).to_array(),
                right: (-right).to_array(),
                speed: speed * 0.5,
                smooth_y: self.eases_height(),
            },
            dt,
        );
        let spot = |v: Perspective| -> (Vec3, f32, f32, f32) {
            match v {
                Perspective::First => {
                    let mut eye = Vec3::from_array(self.body.eye());
                    eye.y -= self.step_off;
                    (eye, self.yaw, self.pitch, 1.0)
                }
                Perspective::Behind => (
                    Vec3::from_array(behind.eye),
                    self.yaw,
                    self.pitch,
                    behind.fov,
                ),
                Perspective::Front => (
                    Vec3::from_array(front.eye),
                    self.yaw + std::f32::consts::PI,
                    -self.pitch,
                    front.fov,
                ),
            }
        };
        let view = self.view;
        let (to_eye, to_yaw, to_pitch, to_fov) = spot(view);
        let (eye, yaw, pitch, fov) = if self.blend >= 1.0 {
            (to_eye, to_yaw, to_pitch, to_fov)
        } else {
            let (a_eye, a_yaw, a_pitch, a_fov) = match self.from_here {
                Some((off, y, p, fv)) => (Vec3::from_array(pivot) + off, y, p, fv),
                None => spot(self.from_view),
            };
            // Smootherstep: no jolt at the start or the end of the change.
            let b = self.blend;
            let t = b * b * b * (b * (b * 6.0 - 15.0) + 10.0);
            let dyaw = (to_yaw - a_yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            (
                a_eye.lerp(to_eye, t),
                a_yaw + dyaw * t,
                a_pitch + (to_pitch - a_pitch) * t,
                a_fov + (to_fov - a_fov) * t,
            )
        };
        self.pos = eye;
        // Head bob: the eye rises and falls with each step, only on the ground and only as fast as the walk.
        // The landing dip settles back over a fraction of a second. Both are off with the head-bob setting.
        self.land_dip *= (-dt
            * if self.snappy {
                SNAPPY_LAND_DIP_DECAY
            } else {
                LAND_DIP_DECAY
            })
        .exp();
        let walking = if self.body.on_ground && !self.body.fly {
            speed.min(1.0)
        } else {
            0.0
        };
        let sprint = self.body.sprinting && speed > 0.3;
        self.feel.step(
            dt,
            sprint,
            self.bow_pull,
            walking,
            self.feel_on && self.fov_effects,
        );
        if self.head_bob {
            self.bob_phase += dt * speed.clamp(0.0, 1.0) * BOB_RATE;
            // With the feel on the bob eases in and out with the walk and has the player's height scale.
            let (weight, scale) = if self.feel_on {
                (self.feel.bob_weight(), self.bob_amount)
            } else {
                (walking, 1.0)
            };
            self.pos.y += BOB_HEIGHT * scale * weight * (2.0 * self.bob_phase).sin();
        }
        self.pos.y -= self.land_dip;
        self.look = Vec3::new(
            yaw.cos() * pitch.cos(),
            pitch.sin(),
            yaw.sin() * pitch.cos(),
        )
        .normalize();
        let feel_fov = if self.feel_on {
            self.feel.fov_factor()
        } else {
            1.0
        };
        self.fov =
            fov * (1.0 + 0.3 * self.body.fly_boost + SPRINT_FOV * self.sprint_fov) * feel_fov;
    }

    /// Add camera trauma (0 to 1) for a heavy event: a hard landing, a slam, a crit. Nothing when the shake is off.
    pub fn bump(&mut self, amount: f32) {
        if self.feel_on && self.shake_on {
            self.feel.hit(amount);
        }
    }

    /// The camera's forward, right and up (the look direction, which the front view turns around).
    pub fn view_basis(&self) -> (Vec3, Vec3, Vec3) {
        let fwd = self.look;
        let right = fwd.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(fwd);
        (fwd, right, up)
    }

    /// Switch between walking and flying.
    pub fn toggle_fly(&mut self) {
        self.body.toggle_fly();
    }

    /// Pass through blocks while flying (no collision). Set by the mode that lets the body go anywhere.
    pub fn set_noclip(&mut self, on: bool) {
        self.body.noclip = on;
    }

    /// Jump to a perspective at once, with no easing, when the mode takes the old one away.
    pub fn snap_view(&mut self, v: Perspective) {
        self.view = v;
        self.from_view = v;
        self.from_here = None;
        self.blend = 1.0;
    }

    /// Is the body flying (no gravity, no collision)?
    pub fn flying(&self) -> bool {
        self.body.fly
    }

    /// The unit direction the eye looks in.
    pub fn forward(&self) -> Vec3 {
        Vec3::new(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        )
        .normalize()
    }

    /// Forward, right and up as unit vectors. Right is level with the ground; up is perpendicular to both.
    pub fn basis(&self) -> (Vec3, Vec3, Vec3) {
        let fwd = self.forward();
        let right = fwd.cross(Vec3::Y).normalize();
        let up = right.cross(fwd);
        (fwd, right, up)
    }

    /// Turn by one mouse motion (`dx`, `dy` in counts). `sensitivity` is the settings' multiplier.
    pub fn look(&mut self, dx: f64, dy: f64, sensitivity: f32) {
        let look = LOOK_PER_COUNT * sensitivity;
        self.yaw += dx as f32 * look;
        self.pitch = (self.pitch - dy as f32 * look).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    }

    /// Smooth look: add a mouse move to the turn still to be applied. `flush_look` eases it in over the frames.
    pub fn queue_look(&mut self, dx: f64, dy: f64, sensitivity: f32) {
        let look = LOOK_PER_COUNT * sensitivity;
        self.look_pending.0 += dx as f32 * look;
        self.look_pending.1 -= dy as f32 * look;
    }

    /// Apply part of the queued turn this frame. With smooth look off, all of it goes in at once, so toggling
    /// the setting never leaves a turn behind.
    pub fn flush_look(&mut self, dt: f32, smooth: bool) {
        let share = if smooth {
            1.0 - (-dt * LOOK_SMOOTH_RATE).exp()
        } else {
            1.0
        };
        let (dyaw, dpitch) = self.look_pending;
        self.yaw += dyaw * share;
        self.pitch = (self.pitch + dpitch * share).clamp(-PITCH_LIMIT, PITCH_LIMIT);
        self.look_pending = ((1.0 - share) * dyaw, (1.0 - share) * dpitch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_figure_hides_while_the_camera_is_inside_it() {
        let mut p = Player::new(Vec3::new(0.5, 61.62, 0.5), 0.0, 0.0);
        p.view = Perspective::Behind;
        p.blend = 1.0;
        let f = p.body.feet;
        p.pos = Vec3::new(f[0], f[1] + PIVOT_HEIGHT, f[2]);
        assert!(!p.figure_visible(), "camera pulled in to the pivot");
        p.pos = Vec3::new(f[0] - 3.5, f[1] + 2.5, f[2]);
        assert!(p.figure_visible(), "camera on its boom");
    }

    #[test]
    fn a_fall_waits_for_the_chunk_it_drops_into() {
        // Only the chunk in row 1 (cells y CS..2·CS) has arrived. Feet 8 blocks above its floor stand in it, so an
        // ordinary step may go. A fall that reaches 10 blocks down would enter row 0, which has not arrived: it must
        // wait, or the unloaded stone would catch the body at the chunk's top.
        let row = CS as f32;
        let mut c = Collision::default();
        c.insert(
            ChunkPos::new(0, 0, 1, 0),
            Bits::from_chunk(&Chunk::uniform(AIR)),
        );
        let feet = [0.5, row + 8.0, 0.5];
        assert!(c.loaded(feet, 0.0));
        assert!(c.loaded(feet, 1.0));
        assert!(
            !c.loaded(feet, 10.0),
            "went on into a chunk that has not arrived"
        );
        // Nothing is generated below y = 0, so a reach down there never waits.
        let low = [0.5, 0.5, 0.5];
        assert!(!c.loaded(low, 0.0), "the feet's own chunk is missing");
        let mut floor = Collision::default();
        floor.insert(
            ChunkPos::new(0, 0, 0, 0),
            Bits::from_chunk(&Chunk::uniform(AIR)),
        );
        assert!(floor.loaded(low, 3.0));
    }

    #[test]
    fn a_stair_is_read_as_its_own_block_so_the_body_climbs_it() {
        // The game path: chunk bits -> Collision -> the core's walk. A stair must reach the core as its real id (a
        // full stone cube would stop the body at the riser). Floor top at y = 10, stairs climbing toward +x.
        orvale_core::stairs::register_shapes();
        let mut chunk = Chunk::uniform(AIR);
        for x in 0..CS {
            for y in 0..CS {
                for z in 0..CS {
                    if y < 10 {
                        chunk.set(idx(x, y, z), STONE);
                    }
                }
            }
        }
        let low = orvale_core::stairs::stair_id(
            0,
            orvale_core::stairs::Stair {
                facing: terrane_core::model::Dir::West,
                half: orvale_core::stairs::Half::Bottom,
            },
        );
        chunk.set(idx(5, 10, 0), low);
        chunk.set(idx(6, 11, 0), low);
        let mut c = Collision::default();
        c.insert(ChunkPos::new(0, 0, 0, 0), Bits::from_chunk(&chunk));
        assert_eq!(
            c.block(5, 10, 0),
            low,
            "the stair reached the core as stone"
        );
        let mut body = terrane_core::player::Player::new([2.5, 10.0, 0.5]);
        let input = terrane_core::player::Input {
            wish: [1.0, 0.0, 0.0],
            ..Default::default()
        };
        let mut top: f32 = body.feet[1];
        for _ in 0..180 {
            body.step(&mut c, input, 1.0 / 60.0);
            top = top.max(body.feet[1]);
        }
        assert!(
            top >= 11.0 - 1e-3,
            "the game path did not climb: highest feet {top}"
        );
    }

    #[test]
    fn collision_reads_solid_and_water_bits_by_cell() {
        let mut chunk = Chunk::uniform(AIR);
        chunk.set(idx(1, 2, 3), STONE);
        chunk.set(idx(4, 5, 6), WATER);
        let mut c = Collision::default();
        c.insert(ChunkPos::new(0, 0, 0, 0), Bits::from_chunk(&chunk));
        assert_eq!(c.block(1, 2, 3), STONE);
        assert_eq!(c.block(4, 5, 6), WATER);
        assert_eq!(c.block(0, 0, 0), AIR);
        // The next chunk over has not arrived: it reads as stone, so the body does not fall into it.
        assert_eq!(c.block(40, 0, 0), STONE);
    }

    #[test]
    fn a_chunk_at_negative_coordinates_maps_to_the_right_cell() {
        let mut chunk = Chunk::uniform(AIR);
        // Block (-1, -1, -1) is the last cell of chunk (-1, -1, -1).
        chunk.set(idx(31, 31, 31), STONE);
        let mut c = Collision::default();
        c.insert(ChunkPos::new(0, -1, -1, -1), Bits::from_chunk(&chunk));
        assert_eq!(c.block(-1, -1, -1), STONE);
        assert_eq!(c.block(-2, -1, -1), AIR); // same chunk, the neighbouring cell
        assert_eq!(c.block(-33, -1, -1), STONE); // chunk (-2, -1, -1) has not arrived
        assert!(c.loaded([-0.5, -0.5, -0.5], 0.0));
        assert!(!c.loaded([-40.0, 0.0, 0.0], 0.0));
    }

    #[test]
    fn the_body_falls_onto_the_real_ground_at_spawn() {
        // Real terrain for seed 7: load the finest chunks in the column under the spawn view, feed their bits to
        // the body the way the world thread does, and let the body fall from the spawn eye.
        let seed = 7;
        let ground = terrane_core::plan::WorldPlan::new(seed).landmarks[0].ground;
        let plan = terrane_core::plan::WorldPlan::new(seed);
        let (eye, yaw, pitch) =
            orvale_core::village::spawn_view(orvale_core::village::plaza_centre(&plan), ground);
        let mut world = terrane_core::world::World::with_plan(
            std::sync::Arc::new(terrane_core::plan::WorldPlan::with_spawn(
                seed,
                &orvale_core::village::SPAWN,
            )),
            256 << 20,
            None,
        );
        let mut collision = Collision::default();
        let g = ground as i32;
        let (cy_lo, cy_hi) = ((g - 40).max(0).div_euclid(32), (g + 20).div_euclid(32));
        for cy in cy_lo..=cy_hi {
            let p = ChunkPos::new(
                0,
                (eye[0].floor() as i32).div_euclid(32),
                cy,
                (eye[2].floor() as i32).div_euclid(32),
            );
            let bits = Bits::from_chunk(world.chunk(p));
            collision.insert(p, bits);
        }
        let mut p = Player::new(Vec3::from_array(eye), yaw, pitch);
        let start = p.body.feet[1];
        let settle = collision
            .ground_under(p.body.feet)
            .expect("spawn column is loaded");
        let input = BodyInput::default();
        for _ in 0..(4.0 * 60.0) as usize {
            p.step(&mut collision, input, 1.0 / 60.0);
        }
        assert!(
            p.body.on_ground,
            "the body did not land: feet at {}",
            p.body.feet[1]
        );
        // The spawn eye is at standing height over the paving, so the body starts on the ground and stays there:
        // no drop from the sky, and not sunk into the paving either.
        assert!(
            (start - p.body.feet[1]).abs() < 0.05,
            "the body moved from {start} to {}: the spawn eye is not at standing height over the ground",
            p.body.feet[1]
        );
        // The height `ground_under` gives for the spawn is where the fall really ends, so the set-down agrees.
        assert!(
            (p.body.feet[1] - settle).abs() < 0.01,
            "the fall ends at {} but ground_under says {settle}",
            p.body.feet[1]
        );
        // The cell under the feet is in a loaded chunk, so the landing is on real terrain, not on the
        // placeholder that unloaded chunks read as.
        let below = p.body.feet[1].floor() as i32 - 1;
        assert!(collision.loaded([p.body.feet[0], below as f32 + 0.5, p.body.feet[2]], 0.0));
    }

    #[test]
    fn ground_under_is_the_top_of_the_highest_solid_cell_in_the_footprint() {
        // Stone at (2, 5, 2) and a taller one at (3, 9, 2). A body at x 2.9 has its footprint (x 2.6 to 3.2) over
        // cells 2 and 3, so the taller block sets the ground: its top, at 10.
        let mut chunk = Chunk::uniform(AIR);
        chunk.set(idx(2, 5, 2), STONE);
        chunk.set(idx(3, 9, 2), STONE);
        let mut c = Collision::default();
        c.insert(ChunkPos::new(0, 0, 0, 0), Bits::from_chunk(&chunk));
        assert_eq!(c.ground_under([2.9, 20.0, 2.5]), Some(10.0));
        // At x 2.1 the footprint (1.8 to 2.4) covers cells 1 and 2 only, so the lower stone sets the ground: 6.
        assert_eq!(c.ground_under([2.1, 20.0, 2.5]), Some(6.0));
        // A chunk on the way is missing: not known yet.
        assert_eq!(c.ground_under([40.5, 20.0, 2.5]), None);
    }

    #[test]
    fn set_eye_puts_the_body_one_eye_height_below_it() {
        let mut p = Player::new(Vec3::new(1.0, 20.0, 2.0), 0.0, 0.0);
        assert_eq!(p.body.feet, [1.0, 20.0 - EYE_HEIGHT, 2.0]);
        p.set_eye(Vec3::new(5.0, 10.0, 6.0));
        assert_eq!(p.pos, Vec3::new(5.0, 10.0, 6.0));
        assert_eq!(p.body.feet, [5.0, 10.0 - EYE_HEIGHT, 6.0]);
    }
}
