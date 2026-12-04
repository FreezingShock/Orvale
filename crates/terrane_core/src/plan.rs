//! The world plan: a tiny description of the whole world, computed once from the seed
//! before any chunk exists. Chunks consult it, so they can be built in any order and still agree.
use crate::{
    content::{SpawnContent, NO_SPAWN},
    noise::*,
    salt,
    terrain::base_height,
    SEA,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    SpawnPlaza,
    WatchTower,
    GreatArch,
    ElderTree,
    StoneRing,
    Ziggurat,
    Lighthouse,
    Obelisk,
}
/// The seven landmarks beyond spawn. Each appears exactly once per world.
pub const UNIQUE: [Kind; 7] = [
    Kind::StoneRing,
    Kind::ElderTree,
    Kind::WatchTower,
    Kind::GreatArch,
    Kind::Lighthouse,
    Kind::Ziggurat,
    Kind::Obelisk,
];

#[derive(Clone, Debug)]
pub struct Landmark {
    pub kind: Kind,
    pub x: i32,
    pub z: i32,
    /** ground is flattened inside this radius */
    pub radius: f32,
    /** height the ground is pulled to */
    pub ground: f32,
}
/// Furthest, in blocks, that the trail wander can move a point. Its noise is 0..=1 per axis, scaled by 60
/// and centred, so each axis moves at most 30 and the diagonal at most 30 * sqrt(2), about 42.4.
const WANDER_REACH: f32 = 44.0;
pub struct WorldPlan {
    pub seed: u64,
    /// The spawn plaza's content (see `content`). `new` leaves it empty; `with_spawn` sets the game's.
    pub spawn: &'static dyn SpawnContent,
    pub landmarks: Vec<Landmark>,
    /** pairs of landmark indices joined by a trail */
    pub routes: Vec<(usize, usize)>,
}

impl Kind {
    pub fn radius(self) -> f32 {
        match self {
            Kind::SpawnPlaza => 40.0,
            Kind::Ziggurat => 44.0,
            Kind::ElderTree => 30.0,
            Kind::StoneRing => 30.0,
            _ => 22.0,
        }
    }
    /// Distance, in multiples of the radius, where the ground stops bending toward the landmark's height.
    /// Inside 1.0 the ground is flat; the spawn plaza eases out over a long ramp so its edge never cliffs.
    pub fn blend_outer(self) -> f32 {
        match self {
            Kind::SpawnPlaza => 3.5,
            _ => 2.4,
        }
    }
    /// Distance, in multiples of the radius, inside which the ground is exactly the landmark's height.
    /// The spawn plaza's flat pad reaches past its disc, so the paving never sits on the ramp.
    pub fn blend_flat(self) -> f32 {
        match self {
            Kind::SpawnPlaza => 1.4,
            _ => 1.0,
        }
    }
    /// Trees are never planted closer than this to the landmark's centre.
    pub fn clear_radius(self) -> f32 {
        match self {
            // Trees start 52 rim-blocks out (about 44 real blocks at the widest wander), just past the village's farthest
            // field, so a trunk never grows into a village block.
            Kind::SpawnPlaza => 52.0,
            _ => self.radius() * 1.15,
        }
    }
    /// How well a candidate site suits this landmark. Higher is better.
    fn score(self, ground: f32) -> f32 {
        let above = ground - SEA as f32;
        match self {
            Kind::Lighthouse => -(above - 3.0).abs(), // wants the shoreline
            Kind::WatchTower | Kind::Obelisk => above.min(120.0), // wants high ground
            _ => -(above - 14.0).abs(),               // wants gentle lowland
        }
    }
}
impl Landmark {
    /// Distance from the centre in blocks, as this landmark's rim sees it. The spawn plaza's rim is not a
    /// circle: its distance is divided by a slow wave in the angle, so the flat pad, the tree clearing and
    /// the treeline all wander by up to 18% (about 10 blocks at the pad). The wave's phases are fixed, so the
    /// shape is the same for every seed and every chunk. Other landmarks are round.
    pub fn rim_distance(&self, x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - self.x as f32, z - self.z as f32);
        let d = (dx * dx + dz * dz).sqrt();
        if self.kind != Kind::SpawnPlaza {
            return d;
        }
        let a = dz.atan2(dx);
        // Four waves: three slow lobes, and two faster ones so the rim is never one smooth arc.
        let wave = 0.45 * (3.0 * a + 1.3).sin()
            + 0.3 * (5.0 * a + 4.1).sin()
            + 0.2 * (7.0 * a + 2.2).sin()
            + 0.12 * (11.0 * a + 0.7).sin()
            + 0.08 * (17.0 * a + 5.3).sin();
        d / (1.0 + 0.16 * wave)
    }
    /// Whether a tree candidate at (x, z) may be planted. `roll` is a hash in [0, 1) for this candidate.
    /// The spawn plaza thins its forest edge over 22 blocks past its clearing, so the treeline is not a wall.
    pub fn tree_allowed(&self, x: i32, z: i32, roll: f32) -> bool {
        let d = self.rim_distance(x as f32, z as f32);
        let clear = self.kind.clear_radius();
        if d <= clear {
            return false;
        }
        if self.kind == Kind::SpawnPlaza {
            return roll < smoothstep(clear, clear + 22.0, d);
        }
        true
    }
}
/// Average land height over a landmark's footprint, so one bump under the centre cannot bury or strand it.
fn site_ground(seed: u64, x: i32, z: i32, radius: f32) -> f32 {
    let mut sum = base_height(seed, x as f32, z as f32);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        sum += base_height(
            seed,
            x as f32 + a.cos() * radius * 0.7,
            z as f32 + a.sin() * radius * 0.7,
        );
    }
    sum / 9.0
}
impl WorldPlan {
    pub fn new(seed: u64) -> Self {
        // Spawn sits at the origin. If the origin would be sea, the plaza raises its own island.
        let spawn_ground = site_ground(seed, 0, 0, Kind::SpawnPlaza.radius())
            .max(SEA as f32 + 6.0)
            .round();
        let mut landmarks = vec![Landmark {
            kind: Kind::SpawnPlaza,
            x: 0,
            z: 0,
            radius: Kind::SpawnPlaza.radius(),
            ground: spawn_ground,
        }];
        let mut routes = vec![];
        // Rings outward from spawn: 3 landmarks about 600 blocks out, then 4 about 1300 out.
        for (i, kind) in UNIQUE.iter().enumerate() {
            let (ring, slot, slots) = if i < 3 { (1, i, 3) } else { (2, i - 3, 4) };
            let dist0 = if ring == 1 { 600.0 } else { 1300.0 };
            let mut best: Option<(f32, Landmark)> = None;
            for attempt in 0..24 {
                // try 24 sites, keep the one that suits it best
                let r1 = rand(seed ^ salt::LANDMARK_RING_ANGLE, i as i32, attempt);
                let r2 = rand(seed ^ salt::LANDMARK_RING_DIST, i as i32, attempt);
                let angle = (slot as f32 + 0.15 + 0.7 * r1) / slots as f32 * std::f32::consts::TAU
                    + ring as f32 * 0.9;
                let dist = dist0 * (0.8 + 0.4 * r2);
                let (x, z) = ((angle.cos() * dist) as i32, (angle.sin() * dist) as i32);
                let ground = site_ground(seed, x, z, kind.radius());
                let s = kind.score(ground);
                if best.as_ref().is_none_or(|b| s > b.0) {
                    best = Some((
                        s,
                        Landmark {
                            kind: *kind,
                            x,
                            z,
                            radius: kind.radius(),
                            ground: ground.max(SEA as f32 + 2.0).round(),
                        },
                    ));
                }
            }
            landmarks.push(best.unwrap().1);
        }
        // Trails: every landmark links to its nearest neighbour that is closer to spawn.
        for i in 1..landmarks.len() {
            let me = &landmarks[i];
            let my_d = ((me.x as f32).powi(2) + (me.z as f32).powi(2)).sqrt();
            let mut near = (0, f32::MAX);
            for (j, o) in landmarks.iter().enumerate() {
                let od = ((o.x as f32).powi(2) + (o.z as f32).powi(2)).sqrt();
                if j == i || od >= my_d {
                    continue;
                }
                let d = (((me.x - o.x) as f32).powi(2) + ((me.z - o.z) as f32).powi(2)).sqrt();
                if d < near.1 {
                    near = (j, d);
                }
            }
            routes.push((near.0, i));
        }
        Self {
            seed,
            spawn: &NO_SPAWN,
            landmarks,
            routes,
        }
    }
    /// The same plan with the game's spawn content. The plan itself does not depend on the content.
    pub fn with_spawn(seed: u64, spawn: &'static dyn SpawnContent) -> Self {
        Self {
            spawn,
            ..Self::new(seed)
        }
    }
    /// `trail_distance`, answered only where it can matter: the exact value when it is under `limit`,
    /// and `f32::MAX` otherwise. The wander moves a point by at most `WANDER_REACH` blocks, so a point
    /// farther than `limit + WANDER_REACH` from every trail is skipped before the wander noise is sampled.
    /// The terrain asks with `limit` = 12, where every answer it uses is a comparison against a value under 12.
    pub fn trail_distance_within(&self, x: f32, z: f32, limit: f32) -> f32 {
        let reach = limit + WANDER_REACH;
        let near = self.routes.iter().any(|&(a, b)| {
            let (a, b) = (&self.landmarks[a], &self.landmarks[b]);
            let (ax, az, bx, bz) = (a.x as f32, a.z as f32, b.x as f32, b.z as f32);
            let (dx, dz) = (bx - ax, bz - az);
            let t = (((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
            ((x - ax - dx * t).powi(2) + (z - az - dz * t).powi(2)).sqrt() <= reach
        });
        if near {
            self.trail_distance(x, z)
        } else {
            f32::MAX
        }
    }
    /// Distance in blocks from (x, z) to the nearest trail centre line, with a gentle wander.
    pub fn trail_distance(&self, x: f32, z: f32) -> f32 {
        let (wx, wz) = (
            x + (fbm(self.seed ^ salt::TRAIL_WARP_X, x * 0.01, z * 0.01, 2) - 0.5) * 60.0,
            z + (fbm(self.seed ^ salt::TRAIL_WARP_Z, x * 0.01, z * 0.01, 2) - 0.5) * 60.0,
        );
        let mut best = f32::MAX;
        for &(a, b) in &self.routes {
            let (a, b) = (&self.landmarks[a], &self.landmarks[b]);
            let (ax, az, bx, bz) = (a.x as f32, a.z as f32, b.x as f32, b.z as f32);
            let (dx, dz) = (bx - ax, bz - az);
            let t = (((wx - ax) * dx + (wz - az) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
            let d = ((wx - ax - dx * t).powi(2) + (wz - az - dz * t).powi(2)).sqrt();
            if d < best {
                best = d;
            }
        }
        best
    }
}
