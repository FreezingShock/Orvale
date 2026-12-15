//! Where everything in the spawn village stands: the one table the other village modules build into.
//!
//! This file is data only. `village.rs` reads it to paint ground, roads, fences and buildings; the house
//! templates fill a `BuildingSlot`, and the farm code fills a `Farm`. Moving a thing means editing this file.
//! All coordinates are blocks from spawn (x east, z south). Everything must stay within `LAYOUT_RADIUS` of spawn,
//! because the landmark pass only samples that far (`Kind::SpawnPlaza.radius()`).
//!
//! Districts: the plaza (disc, radius 13) and the closed ring road (radius 21.5) are the hub. Outside the ring
//! the houses sit in a loose circle, the farmland lies north-west, south-west, south-east and south (crop plots
//! with a water channel each), and four marked exits run out to the wild.

/// The landmark pass samples this far from spawn; nothing in the village may stand past it.
pub const LAYOUT_RADIUS: f32 = 40.0;

/// An inclusive rectangle of columns.
#[derive(Clone, Copy)]
pub struct Rect {
    pub x0: i32,
    pub x1: i32,
    pub z0: i32,
    pub z1: i32,
}

impl Rect {
    pub fn has(&self, x: i32, z: i32) -> bool {
        (self.x0..=self.x1).contains(&x) && (self.z0..=self.z1).contains(&z)
    }
    /// The ring one block outside the rectangle: its fence, hedge or rim.
    pub fn ring(&self, x: i32, z: i32) -> bool {
        let out = Rect {
            x0: self.x0 - 1,
            x1: self.x1 + 1,
            z0: self.z0 - 1,
            z1: self.z1 + 1,
        };
        out.has(x, z) && !self.has(x, z)
    }
}

/// What a building is for. The house templates choose the interior from this.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Tavern,
    Smithy,
    Chapel,
    Cottage,
    TimberCottage,
    SmallCottage,
    Barn,
    Farmhouse,
    MillersHouse,
}

/// One building lot. `w` and `d` are the largest footprint (before the turn) a template may use here; `rot` is the
/// number of quarter turns that point the door at the plaza. Every lot touches the ring road through its door path.
#[derive(Clone, Copy)]
pub struct BuildingSlot {
    pub role: Role,
    pub cx: i32,
    pub cz: i32,
    pub w: i32,
    pub d: i32,
    pub rot: i32,
}

/// The nine lots, in the order of `village::HOUSES`.
pub const SLOTS: [BuildingSlot; 9] = [
    BuildingSlot {
        role: Role::Tavern,
        cx: -22,
        cz: -8,
        w: 9,
        d: 7,
        rot: 1,
    },
    BuildingSlot {
        role: Role::Smithy,
        cx: 8,
        cz: -24,
        w: 7,
        d: 6,
        rot: 2,
    },
    BuildingSlot {
        role: Role::Chapel,
        cx: 24,
        cz: -14,
        w: 6,
        d: 8,
        rot: 3,
    },
    BuildingSlot {
        role: Role::Cottage,
        cx: 16,
        cz: 16,
        w: 5,
        d: 6,
        rot: 0,
    },
    BuildingSlot {
        role: Role::TimberCottage,
        cx: -14,
        cz: 20,
        w: 6,
        d: 5,
        rot: 0,
    },
    BuildingSlot {
        role: Role::SmallCottage,
        cx: -30,
        cz: 12,
        w: 4,
        d: 5,
        rot: 1,
    },
    BuildingSlot {
        role: Role::Barn,
        cx: 27,
        cz: 14,
        w: 7,
        d: 6,
        rot: 3,
    },
    BuildingSlot {
        role: Role::Farmhouse,
        cx: -35,
        cz: -8,
        w: 5,
        d: 5,
        rot: 1,
    },
    BuildingSlot {
        role: Role::MillersHouse,
        cx: 34,
        cz: -20,
        w: 5,
        d: 5,
        rot: 3,
    },
];

/// What a farm lot holds. Crop plots are tilled dirt with a water channel; the farm code plants them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FarmKind {
    Wheat,
    Barley,
    Orchard,
    Pasture,
    Pond,
}

/// A farm lot: its rectangle, the one gap in its ring where the road comes in, what it holds, whether its ring is a
/// hedge (true) or a fence (false), and for crop plots the water channel inside it (a row the tilled rows lie beside;
/// water hydrates the dirt within four blocks, so every row of the plot is wet).
#[derive(Clone, Copy)]
pub struct Farm {
    pub rect: Rect,
    pub gate: (i32, i32),
    pub kind: FarmKind,
    pub hedge: bool,
    pub water: Option<Rect>,
}

impl Farm {
    pub const fn is_crop(&self) -> bool {
        matches!(self.kind, FarmKind::Wheat | FarmKind::Barley)
    }
}

const fn r(x0: i32, x1: i32, z0: i32, z1: i32) -> Rect {
    Rect { x0, x1, z0, z1 }
}

/// The farmland. Crop plots are 9 wide and 7 or 8 deep with their water channel across the middle.
pub const FARMS: [Farm; 7] = [
    // North-west wheat, gate on its east side.
    Farm {
        rect: r(-27, -19, -29, -23),
        gate: (-18, -26),
        kind: FarmKind::Wheat,
        hedge: false,
        water: Some(r(-27, -19, -26, -26)),
    },
    // North-east orchard.
    Farm {
        rect: r(14, 26, -32, -25),
        gate: (13, -29),
        kind: FarmKind::Orchard,
        hedge: false,
        water: None,
    },
    // South-east wheat, hedged, gate on its west side.
    Farm {
        rect: r(20, 30, 20, 27),
        gate: (19, 24),
        kind: FarmKind::Wheat,
        hedge: true,
        water: Some(r(20, 30, 23, 24)),
    },
    // South-west barley, gate on its east side.
    Farm {
        rect: r(-30, -22, 20, 28),
        gate: (-21, 24),
        kind: FarmKind::Barley,
        hedge: false,
        water: Some(r(-30, -22, 24, 24)),
    },
    // East pasture.
    Farm {
        rect: r(31, 39, -9, -2),
        gate: (30, -5),
        kind: FarmKind::Pasture,
        hedge: false,
        water: None,
    },
    // Pond north of the smithy.
    Farm {
        rect: r(-2, 2, -39, -36),
        gate: (0, -35),
        kind: FarmKind::Pond,
        hedge: false,
        water: None,
    },
    // South barley, off the south spoke.
    Farm {
        rect: r(-8, 2, 30, 36),
        gate: (-3, 29),
        kind: FarmKind::Barley,
        hedge: false,
        water: Some(r(-8, 2, 33, 33)),
    },
];

/// Hay stacks in the pasture: inclusive rectangles.
pub const HAY: [(i32, i32, i32, i32); 2] = [(36, 37, -8, -7), (33, 34, -3, -2)];

/// A road: its polyline and whether it is cobbled near the plaza (true) or dirt all the way (false).
pub type Road = (&'static [(f32, f32)], bool);

/// Roads from the disc's edge out to a farm gate.
pub const ROADS: [Road; 7] = [
    (&[(-10.0, -10.0), (-15.0, -18.0), (-18.0, -26.0)], true),
    (&[(10.0, -10.0), (12.0, -20.0), (12.0, -29.0)], true),
    (&[(10.0, 10.0), (14.0, 20.0), (18.0, 24.0)], true),
    (
        &[(-10.0, 10.0), (-15.0, 15.0), (-20.0, 20.0), (-20.0, 24.0)],
        false,
    ),
    (&[(13.0, -2.0), (22.0, -5.0), (29.0, -5.0)], false),
    (&[(0.0, -13.0), (0.0, -22.0), (0.0, -34.0)], true),
    // South lane: from the south spoke's end to the south barley's gate.
    (&[(0.0, 21.0), (-2.0, 26.0), (-3.0, 29.0)], false),
];

/// Short cobbled spokes from the plaza's edge to the ring.
pub const SPOKES: [Road; 2] = [
    (&[(-13.0, 0.0), (-21.5, 0.0)], true),
    (&[(0.0, 13.0), (0.0, 21.5)], true),
];

/// The marked exits: bearings (radians, 0 = east, pi/2 = south) of four roads that always run out of the village,
/// whatever the world's trails do. Each has a gate (two timber posts with lanterns) and waymarks (small cairns with a
/// lantern) along it, so a player standing in the plaza can always find the way out. They sit in the gaps between
/// buildings and farms. A world trail arriving within `EXIT_MERGE` of one takes its place.
pub const FIXED_EXITS: [f32; 4] = [3.141_592_7, 0.14, 1.22, -1.92];
pub const EXIT_MERGE: f32 = 0.3;

/// Waymark radii along an exit (blocks from spawn) and the side of the road each stands on.
pub const WAYMARKS: [(f32, f32); 3] = [(25.0, 2.4), (30.0, -2.4), (35.0, 2.4)];
