//! Where everything in the spawn village stands: the one table the other village modules build into.
//!
//! This file is data only. `village.rs` reads it to paint ground, roads, fences and buildings; the house
//! templates fill a `BuildingSlot`, and the farm code fills a `Farm`. Moving a thing means editing this file.
//! All coordinates are blocks from spawn (x east, z south). Everything must stay within `LAYOUT_RADIUS` of spawn,
//! because the landmark pass only samples that far (`Kind::SpawnPlaza.radius()`).
//!
//! Districts: the plaza (disc, radius 13) and the closed ring road (radius 21.5) are the hub. Outside the ring
//! the houses sit in a loose circle, the farmland lies in the corners (crop plots with water channels), and four marked exits run out to the wild.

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

/// The nine lots, in the order of `village::HOUSES`. Sizes are the houses thread's (w x d before the turn; the door is
/// on the w side facing the plaza; the chapel's 3x3 bell tower stands outside its back corner). Each lot's door faces
/// one of the four avenues (`rot` 0 north, 1 east, 2 south, 3 west) and stands 3 blocks off its axis, so the front yard
/// runs straight to the marble. Lots start 24 blocks out (outside the ring road) and end inside `LAYOUT_RADIUS`.
pub const SLOTS: [BuildingSlot; 9] = [
    BuildingSlot {
        role: Role::Tavern,
        cx: -31,
        cz: -8,
        w: 13,
        d: 9,
        rot: 2,
    },
    BuildingSlot {
        role: Role::Smithy,
        cx: 8,
        cz: -29,
        w: 9,
        d: 8,
        rot: 3,
    },
    BuildingSlot {
        role: Role::Chapel,
        cx: 29,
        cz: -10,
        w: 9,
        d: 13,
        rot: 2,
    },
    BuildingSlot {
        role: Role::Cottage,
        cx: -8,
        cz: -28,
        w: 7,
        d: 8,
        rot: 1,
    },
    BuildingSlot {
        role: Role::TimberCottage,
        cx: 7,
        cz: 28,
        w: 8,
        d: 7,
        rot: 3,
    },
    BuildingSlot {
        role: Role::SmallCottage,
        cx: -7,
        cz: 28,
        w: 6,
        d: 6,
        rot: 1,
    },
    BuildingSlot {
        role: Role::Barn,
        cx: 30,
        cz: 8,
        w: 10,
        d: 8,
        rot: 0,
    },
    BuildingSlot {
        role: Role::Farmhouse,
        cx: -28,
        cz: 7,
        w: 7,
        d: 7,
        rot: 0,
    },
    // The miller's house stands in the north-east corner between the chapel and the smithy, door to the south.
    BuildingSlot {
        role: Role::MillersHouse,
        cx: 19,
        cz: -23,
        w: 7,
        d: 7,
        rot: 2,
    },
];

impl BuildingSlot {
    /// The lot's footprint with its yard (2 blocks) as an inclusive box, before any prop is placed: the bell tower included.
    pub fn bounds(&self, margin: i32) -> Rect {
        let (hx, hz) = if self.rot % 2 == 1 {
            (self.d, self.w)
        } else {
            (self.w, self.d)
        };
        let tower = if self.role == Role::Chapel && margin >= 0 {
            3
        } else {
            0
        };
        let m = margin + 2 + tower;
        Rect {
            x0: self.cx - hx / 2 - m,
            x1: self.cx + hx / 2 + m,
            z0: self.cz - hz / 2 - m,
            z1: self.cz + hz / 2 + m,
        }
    }
}

/// The four avenues: marble paths along the axes from the plaza's disc out through the village to its gates. Half
/// width of the marble core, and of the cobble trim beside it; they start at `AVENUE_FROM` blocks from the cairn.
pub const AVENUE_CORE: i32 = 1;
pub const AVENUE_TRIM: i32 = 2;
pub const AVENUE_FROM: i32 = 13;
/// Where the marble ends, at the gate (`GATE_R` is 35). A short road carries on a few blocks and fades.
pub const AVENUE_TO: i32 = 34;
/// Each avenue passes under a marble archway this far from the cairn (just outside the ring road).
pub const ARCH_AT: i32 = 24;

/// The column's place on an avenue: its distance along the axis and across it, when it lies within `half` blocks of one
/// and past the plaza's disc.
pub fn avenue(x: i32, z: i32, half: i32) -> Option<(i32, i32)> {
    if z.abs() <= half && (AVENUE_FROM..=AVENUE_TO).contains(&x.abs()) {
        return Some((x.abs(), z));
    }
    if x.abs() <= half && (AVENUE_FROM..=AVENUE_TO).contains(&z.abs()) {
        return Some((z.abs(), x));
    }
    None
}

/// Whether a prop (a tree, bush, bed or bench) may not stand at (`x`, `z`): on a lot or its yard, on a farm and its
/// fence, or on an avenue. `margin` widens each by that many blocks (a tree's canopy needs room).
pub fn reserved(x: i32, z: i32, margin: i32) -> bool {
    if SLOTS.iter().any(|s| s.bounds(margin).has(x, z)) {
        return true;
    }
    if FARMS.iter().any(|f| {
        let q = f.rect;
        Rect {
            x0: q.x0 - 1 - margin,
            x1: q.x1 + 1 + margin,
            z0: q.z0 - 1 - margin,
            z1: q.z1 + 1 + margin,
        }
        .has(x, z)
    }) {
        return true;
    }
    avenue(x, z, AVENUE_TRIM + margin).is_some()
}

/// What a farm lot holds. Crop plots are tilled dirt with water channels; `village_farm` plants them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FarmKind {
    Wheat,
    Barley,
    Orchard,
    Pasture,
    Pond,
}

/// A farm lot: its rectangle, the one gap in its ring where the road comes in, what it holds, whether its ring is a
/// hedge (true) or a fence (false). A crop plot's gate row decides where its water channels run (`village_farm::row_of`:
/// three rows north and two south of the gate row), so the gate must open on a side with those rows inside the plot.
#[derive(Clone, Copy)]
pub struct Farm {
    pub rect: Rect,
    pub gate: (i32, i32),
    pub kind: FarmKind,
    pub hedge: bool,
}

impl Farm {
    pub const fn is_crop(&self) -> bool {
        matches!(self.kind, FarmKind::Wheat | FarmKind::Barley)
    }
}

const fn r(x0: i32, x1: i32, z0: i32, z1: i32) -> Rect {
    Rect { x0, x1, z0, z1 }
}

/// The farmland, in the corners' open ground. Crop plots are 9 or 11 wide and 7 or 9 deep with the gate on a side row.
/// The north-east corner holds the miller's house instead of the old orchard; the pond sits north of the north-west cottage.
pub const FARMS: [Farm; 4] = [
    // North-west wheat, gate on its east side.
    Farm {
        rect: r(-27, -19, -29, -23),
        gate: (-18, -26),
        kind: FarmKind::Wheat,
        hedge: false,
    },
    // South-east wheat, hedged, gate on its west side.
    Farm {
        rect: r(20, 30, 20, 27),
        gate: (19, 24),
        kind: FarmKind::Wheat,
        hedge: true,
    },
    // South-west barley, gate on its east side.
    Farm {
        rect: r(-30, -22, 20, 28),
        gate: (-21, 24),
        kind: FarmKind::Barley,
        hedge: false,
    },
    // Pond north of the north-west cottage, gate on its south side.
    Farm {
        rect: r(-12, -8, -38, -35),
        gate: (-10, -34),
        kind: FarmKind::Pond,
        hedge: false,
    },
];

/// Hay stacks in the pasture: inclusive rectangles.
pub const HAY: [(i32, i32, i32, i32); 2] = [(36, 37, -8, -7), (33, 34, -3, -2)];

/// A road: its polyline and whether it is cobbled near the plaza (true) or dirt all the way (false).
pub type Road = (&'static [(f32, f32)], bool);

/// Roads from the disc's edge out to a farm gate. The four avenues replace the old spokes.
pub const ROADS: [Road; 4] = [
    (&[(-10.0, -10.0), (-15.0, -18.0), (-18.0, -26.0)], true),
    (&[(10.0, 10.0), (14.0, 20.0), (18.0, 24.0)], true),
    (
        &[(-10.0, 10.0), (-15.0, 15.0), (-20.0, 20.0), (-20.0, 24.0)],
        false,
    ),
    // North lane: from the north avenue to the pond's gate.
    (&[(0.0, -31.0), (-5.0, -33.0), (-10.0, -34.0)], false),
];

/// The marked exits: bearings (radians, 0 = east, pi/2 = south) of the four avenues' roads, which always run out of the
/// village through a gate (two timber posts with lanterns), whatever the world's trails do. A world trail arriving
/// within `EXIT_MERGE` of one takes its place; other trails add their own roads.
pub const FIXED_EXITS: [f32; 4] = [
    std::f32::consts::PI,
    0.0,
    std::f32::consts::FRAC_PI_2,
    -std::f32::consts::FRAC_PI_2,
];
pub const EXIT_MERGE: f32 = 0.3;
