//! The forge hall behind the character screen: a rotunda where the characters stand on a ring round a forge fire, a
//! corridor, and a smaller founding chamber where a new character is made. It is an authored zone (`terrane_core::zone`)
//! in the far south-west corner of the world, beyond anywhere a player walks, so it costs nothing until the screen opens
//! and never reaches a world save. Every dimension below is in blocks, local to the zone's corner (x, z from 0 to 127,
//! y from 0 to 95). The floor of both rooms is at y = 8. A saved copy (see `structure`) replaces this build.

use crate::blocks::REGISTRY;
use std::sync::Arc;
use terrane_core::block::BlockId;
use terrane_core::zone::{LazyZone, Zone};

/// The corner chunk of the zone and its size in chunks (128 x 96 x 128 blocks).
pub const MIN: [i32; 3] = [-781, 0, -781];
pub const DIMS: [i32; 3] = [4, 3, 4];
/// The block at the zone's lowest corner.
pub const ORIGIN: [i32; 3] = [MIN[0] * 32, 0, MIN[2] * 32];
/// The floor level (the top of the floor blocks is at this y).
pub const FLOOR: i32 = 8;
/// The rotunda's middle and inner radius, local.
pub const ROTUNDA: [i32; 2] = [40, 64];
pub const ROTUNDA_R: f32 = 30.0;
/// The founding chamber's middle and inner radius, local.
pub const CHAMBER: [i32; 2] = [106, 64];
pub const CHAMBER_R: f32 = 17.0;
/// The radius of the ring the characters stand on, round the fire.
pub const RING_R: f32 = 6.5;

/// The world position (block corner) of a local point.
pub fn world(local: [f32; 3]) -> [f32; 3] {
    [
        ORIGIN[0] as f32 + local[0],
        ORIGIN[1] as f32 + local[1],
        ORIGIN[2] as f32 + local[2],
    ]
}

/// Where character `i` of `n` stands on the ring, in world coordinates (feet), and the way it faces (radians, outward
/// from the fire). Slot 0 is at the south of the ring; the slots go round.
pub fn ring_spot(i: usize, n: usize) -> ([f32; 3], f32) {
    let a = std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * i as f32 / n.max(1) as f32;
    let (s, c) = a.sin_cos();
    (
        world([
            ROTUNDA[0] as f32 + 0.5 + c * RING_R,
            FLOOR as f32 + 1.0,
            ROTUNDA[1] as f32 + 0.5 + s * RING_R,
        ]),
        a,
    )
}

/// The lazily built zone the world serves.
pub fn lazy_zone() -> Arc<LazyZone> {
    Arc::new(LazyZone::new(MIN, DIMS, default_zone))
}

fn id(name: &str) -> BlockId {
    REGISTRY
        .id_of(name)
        .unwrap_or_else(|| panic!("hall block {name}"))
}

/// The hall as built in code.
pub fn default_zone() -> Zone {
    let mut z = Zone::new(MIN, DIMS);
    Hall::new(&mut z).build();
    z
}

struct Hall<'a> {
    z: &'a mut Zone,
}

/// Distance in the floor plane from (x, z) to (cx, cz), measured to the middle of the cell.
fn dist(x: i32, z: i32, c: [i32; 2]) -> f32 {
    let (dx, dz) = (x as f32 - c[0] as f32, z as f32 - c[1] as f32);
    (dx * dx + dz * dz).sqrt()
}

/// The angle of (x, z) round `c`, 0 to 360 degrees, 0 at +x, counting towards +z.
fn angle(x: i32, z: i32, c: [i32; 2]) -> f32 {
    let a = (z as f32 - c[1] as f32)
        .atan2(x as f32 - c[0] as f32)
        .to_degrees();
    a.rem_euclid(360.0)
}

/// How far two angles are apart, in degrees (0 to 180).
fn apart(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

impl<'a> Hall<'a> {
    fn new(z: &'a mut Zone) -> Self {
        Self { z }
    }

    fn put(&mut self, x: i32, y: i32, zz: i32, name: &str) {
        let b = id(name);
        self.z.set(ORIGIN[0] + x, ORIGIN[1] + y, ORIGIN[2] + zz, b);
    }

    fn put_id(&mut self, x: i32, y: i32, zz: i32, b: BlockId) {
        self.z.set(ORIGIN[0] + x, ORIGIN[1] + y, ORIGIN[2] + zz, b);
    }

    fn fill(&mut self, a: [i32; 3], b: [i32; 3], name: &str) {
        let blk = id(name);
        for x in a[0].min(b[0])..=a[0].max(b[0]) {
            for y in a[1].min(b[1])..=a[1].max(b[1]) {
                for zz in a[2].min(b[2])..=a[2].max(b[2]) {
                    self.put_id(x, y, zz, blk);
                }
            }
        }
    }

    /// A room: the walls and dome of one rotunda, hollowed, with its floor and details.
    fn shell(&mut self, c: [i32; 2], r: f32, wall: f32, wall_top: i32, name_wall: &str) {
        let blk = id(name_wall);
        let spring = wall_top as f32;
        let outer = r + wall;
        let reach = outer.ceil() as i32 + 1;
        for x in c[0] - reach..=c[0] + reach {
            for zz in c[1] - reach..=c[1] + reach {
                let d = dist(x, zz, c);
                if d > outer {
                    continue;
                }
                // The wall, up to the springing of the dome.
                if d > r {
                    for y in FLOOR..=wall_top {
                        self.put_id(x, y, zz, blk);
                    }
                }
                // The dome: a shell of a sphere centred at the springing height.
                for y in wall_top..wall_top + outer.ceil() as i32 + 1 {
                    let h = (y - wall_top) as f32;
                    let r3 = (d * d + h * h).sqrt();
                    if r3 > r && r3 <= outer {
                        self.put_id(x, y, zz, blk);
                    }
                }
            }
        }
    }

    fn build(&mut self) {
        // The plinth under everything: a plaza of smooth basalt, so the hall stands on something from the windows.
        self.fill([0, 0, 0], [127, FLOOR - 1, 127], "smooth_basalt");
        self.rotunda();
        self.chamber();
        self.corridor();
    }

    fn rotunda(&mut self) {
        let c = ROTUNDA;
        let r = ROTUNDA_R;
        self.shell(c, r, 6.0, 30, "deepslate_bricks");
        // Floor: concentric bands with gold rings, five dark spokes to the five character spots, and a checker field.
        let reach = r as i32 + 1;
        for x in c[0] - reach..=c[0] + reach {
            for zz in c[1] - reach..=c[1] + reach {
                let d = dist(x, zz, c);
                if d > r {
                    continue;
                }
                let a = angle(x, zz, c);
                let spoke = (0..5).any(|i| apart(a, 90.0 + 72.0 * i as f32) < 3.2);
                let floor =
                    if (d - 9.5).abs() < 0.6 || (d - 22.0).abs() < 0.6 || (d - 29.2).abs() < 0.5 {
                        "gold_block"
                    } else if d < 3.4 {
                        "coal_block"
                    } else if d < 9.0 {
                        if spoke {
                            "dark_brick"
                        } else {
                            "polished_andesite"
                        }
                    } else if d < 22.0 {
                        if spoke && d > 10.0 {
                            "dark_brick"
                        } else if (x + zz) % 2 == 0 {
                            "deepslate_tiles"
                        } else {
                            "smooth_deepslate"
                        }
                    } else if (d * 0.5) as i32 % 2 == 0 {
                        "polished_andesite"
                    } else {
                        "stone_brick"
                    };
                self.put(x, FLOOR - 1, zz, floor);
            }
        }
        // The forge fire in the middle: a stone basin, embers, an anvil and a mantle of gold.
        for x in c[0] - 5..=c[0] + 5 {
            for zz in c[1] - 5..=c[1] + 5 {
                let d = dist(x, zz, c);
                if (3.0..4.3).contains(&d) {
                    self.put(x, FLOOR, zz, "stone_brick_wall");
                    if d > 3.8 {
                        self.put(x, FLOOR + 1, zz, "stone_brick_wall");
                    }
                } else if d < 3.0 {
                    let ember = if (x * 7 + zz * 13) % 5 == 0 {
                        "glow_stone"
                    } else {
                        "redspark_block"
                    };
                    self.put(x, FLOOR - 1, zz, "coal_block");
                    self.put(x, FLOOR, zz, ember);
                }
            }
        }
        self.put(c[0], FLOOR + 1, c[1], "furnace_lit");
        self.put(c[0], FLOOR + 2, c[1], "glow_stone");
        self.put(c[0] + 7, FLOOR, c[1] + 7, "anvil_z");
        // Pilasters: ten half-columns round the wall, each with a base, a shaft and a gold capital.
        for k in 0..10 {
            let a = 18.0 + 36.0 * k as f32;
            for x in c[0] - 31..=c[0] + 31 {
                for zz in c[1] - 31..=c[1] + 31 {
                    let d = dist(x, zz, c);
                    if !(r - 2.2..=r + 0.5).contains(&d) {
                        continue;
                    }
                    let da = apart(angle(x, zz, c), a);
                    let half = (1.6 / d.max(1.0)).to_degrees();
                    if da > half {
                        continue;
                    }
                    for y in FLOOR..=29 {
                        let blk = if y <= FLOOR + 1 {
                            "stone_brick"
                        } else if y >= 28 {
                            "gold_block"
                        } else if y >= 26 {
                            "deepslate_bricks"
                        } else {
                            "smooth_basalt"
                        };
                        self.put(x, y, zz, blk);
                    }
                }
            }
        }
        // Windows between the pilasters: a tall slot through the wall with glass and bars, arched at the top.
        for k in 0..10 {
            let a = 36.0 * k as f32;
            for x in c[0] - 37..=c[0] + 37 {
                for zz in c[1] - 37..=c[1] + 37 {
                    let d = dist(x, zz, c);
                    if !(r - 0.5..=r + 6.5).contains(&d) {
                        continue;
                    }
                    let da = apart(angle(x, zz, c), a);
                    let half = (2.2 / d.max(1.0)).to_degrees();
                    if da > half {
                        continue;
                    }
                    for y in 15..=27 {
                        let arch = y <= 24 || da < half * (1.0 - (y - 24) as f32 / 4.0);
                        if arch {
                            self.put(
                                x,
                                y,
                                zz,
                                if d < r + 1.5 {
                                    "iron_bars_block"
                                } else {
                                    "glass"
                                },
                            );
                        }
                    }
                }
            }
        }
        // Five niches at the characters' angles, each with a banner of its skill's colour, lit above.
        let wools = [
            "purple_wool",
            "green_wool",
            "red_wool",
            "yellow_wool",
            "cyan_wool",
        ];
        for (i, wool) in wools.iter().enumerate() {
            let a = 90.0 + 72.0 * i as f32;
            for x in c[0] - 37..=c[0] + 37 {
                for zz in c[1] - 37..=c[1] + 37 {
                    let d = dist(x, zz, c);
                    if !(r - 1.0..=r + 3.6).contains(&d) {
                        continue;
                    }
                    let da = apart(angle(x, zz, c), a);
                    let half = (4.4 / d.max(1.0)).to_degrees();
                    if da > half {
                        continue;
                    }
                    for y in FLOOR..=22 {
                        self.put(x, y, zz, "air");
                    }
                    // A back wall of the skill's wool, a gold frame and a light on top.
                    if d > r + 2.2 {
                        for y in FLOOR + 1..=21 {
                            let edge = da > half * 0.72 || y == 21;
                            self.put(x, y, zz, if edge { "gold_block" } else { wool });
                        }
                    }
                    if d > r + 1.0 && da < half * 0.4 {
                        self.put(x, 23, zz, "glow_stone");
                    }
                }
            }
            // A step up into the niche.
            for x in c[0] - 37..=c[0] + 37 {
                for zz in c[1] - 37..=c[1] + 37 {
                    let d = dist(x, zz, c);
                    if (r - 1.0..=r + 3.0).contains(&d)
                        && apart(angle(x, zz, c), a) < (4.4 / d.max(1.0)).to_degrees()
                    {
                        self.put(x, FLOOR, zz, "polished_andesite");
                    }
                }
            }
        }
        // Dome ribs along ten meridians, with a ring of gold at the crown and hanging lanterns on iron rods.
        for k in 0..10 {
            let a = 36.0 * k as f32;
            for x in c[0] - 31..=c[0] + 31 {
                for zz in c[1] - 31..=c[1] + 31 {
                    let d = dist(x, zz, c);
                    if d > r - 0.0 {
                        continue;
                    }
                    let half = (1.4 / d.max(1.0)).to_degrees();
                    if apart(angle(x, zz, c), a) > half {
                        continue;
                    }
                    for y in 30..=62 {
                        let h = (y - 30) as f32;
                        let r3 = (d * d + h * h).sqrt();
                        if (r - 1.4..=r).contains(&r3) {
                            self.put(x, y, zz, "smooth_basalt");
                        }
                    }
                }
            }
        }
        for k in 0..10 {
            let a = (18.0 + 36.0 * k as f32).to_radians();
            let (x, zz) = (
                c[0] + (a.cos() * 21.0) as i32,
                c[1] + (a.sin() * 21.0) as i32,
            );
            // The dome's inner surface at radius 21 sits at y = 30 + sqrt(30^2 - 21^2).
            let top = 30 + ((r * r - 21.0 * 21.0).sqrt()) as i32;
            for y in top - 8..top {
                self.put(x, y, zz, "iron_bars_block");
            }
            self.put(x, top - 9, zz, "lantern_hanging");
        }
        // The oculus: a round opening at the crown, glazed.
        for x in c[0] - 6..=c[0] + 6 {
            for zz in c[1] - 6..=c[1] + 6 {
                let d = dist(x, zz, c);
                if d < 5.5 {
                    for y in 58..=70 {
                        self.put(x, y, zz, "air");
                    }
                    if d >= 0.0 {
                        self.put(x, 66, zz, "glass");
                    }
                }
            }
        }
        // The doorway east: a round-headed opening into the corridor.
        for x in c[0] + 28..=c[0] + 38 {
            for zz in c[1] - 3..=c[1] + 3 {
                for y in FLOOR..=FLOOR + 9 {
                    let top_ok = y <= FLOOR + 6 || (zz - c[1]).abs() <= 2;
                    if top_ok {
                        self.put(x, y, zz, "air");
                    }
                }
            }
        }
    }

    fn corridor(&mut self) {
        let (x0, x1) = (ROTUNDA[0] + 30, CHAMBER[0] - CHAMBER_R as i32 - 1);
        let z = ROTUNDA[1];
        // Walls and roof, then the hollow, then the floor strip and lamps.
        self.fill(
            [x0, FLOOR, z - 4],
            [x1, FLOOR + 11, z + 4],
            "deepslate_bricks",
        );
        self.fill([x0, FLOOR, z - 3], [x1, FLOOR + 9, z + 3], "air");
        self.fill(
            [x0, FLOOR - 1, z - 3],
            [x1, FLOOR - 1, z + 3],
            "polished_andesite",
        );
        self.fill(
            [x0, FLOOR - 1, z - 1],
            [x1, FLOOR - 1, z + 1],
            "purple_wool",
        );
        for x in (x0 + 2..=x1 - 2).step_by(6) {
            for s in [-3, 3] {
                self.put(x, FLOOR + 4, z + s, "lantern_wall_n");
                self.put(x, FLOOR + 3, z + s, "smooth_basalt");
            }
        }
        self.fill([x0, FLOOR + 10, z - 3], [x1, FLOOR + 10, z + 3], "air");
    }

    fn chamber(&mut self) {
        let c = CHAMBER;
        let r = CHAMBER_R;
        self.shell(c, r, 4.0, 18, "deepslate_bricks");
        let reach = r as i32 + 1;
        for x in c[0] - reach..=c[0] + reach {
            for zz in c[1] - reach..=c[1] + reach {
                let d = dist(x, zz, c);
                if d > r {
                    continue;
                }
                let a = angle(x, zz, c);
                let rune = d > 11.0 && d < 12.2 && (a / 15.0).fract() < 0.34;
                let floor = if (d - 8.6).abs() < 0.55 || (d - 16.4).abs() < 0.5 {
                    "gold_block"
                } else if rune {
                    "glow_stone"
                } else if d < 8.0 {
                    "polished_andesite"
                } else if (x + zz) % 2 == 0 {
                    "deepslate_tiles"
                } else {
                    "smooth_deepslate"
                };
                self.put(x, FLOOR - 1, zz, floor);
                // The raised plinth in the middle: two steps of polished stone.
                if d < 8.0 {
                    self.put(x, FLOOR, zz, "polished_andesite");
                }
                if d < 5.6 {
                    self.put(x, FLOOR + 1, zz, "smooth_basalt");
                    self.put(
                        x,
                        FLOOR + 1,
                        zz,
                        if d < 1.6 {
                            "gold_block"
                        } else {
                            "polished_andesite"
                        },
                    );
                }
            }
        }
        // Eight pilasters and eight small windows.
        for k in 0..8 {
            let a = 22.5 + 45.0 * k as f32;
            let w = 45.0 * k as f32;
            for x in c[0] - 22..=c[0] + 22 {
                for zz in c[1] - 22..=c[1] + 22 {
                    let d = dist(x, zz, c);
                    let ang = angle(x, zz, c);
                    if (r - 1.8..=r + 0.5).contains(&d)
                        && apart(ang, a) < (1.4 / d.max(1.0)).to_degrees()
                    {
                        for y in FLOOR..=17 {
                            let b = if y >= 16 {
                                "gold_block"
                            } else {
                                "smooth_basalt"
                            };
                            self.put(x, y, zz, b);
                        }
                    }
                    if (r - 0.5..=r + 4.5).contains(&d)
                        && apart(ang, w) < (1.6 / d.max(1.0)).to_degrees()
                    {
                        // The east niche (w = 0) is the hearth instead, below.
                        if k != 0 {
                            for y in 12..=17 {
                                self.put(
                                    x,
                                    y,
                                    zz,
                                    if d < r + 1.5 {
                                        "iron_bars_block"
                                    } else {
                                        "glass"
                                    },
                                );
                            }
                        }
                    }
                }
            }
        }
        // The great hearth in the east wall: an arched opening lined with fire, a gold mantle and a stone chimney.
        for x in c[0] + 15..=c[0] + 22 {
            for zz in c[1] - 4..=c[1] + 4 {
                for y in FLOOR..=FLOOR + 9 {
                    let top_ok = y <= FLOOR + 6 || (zz - c[1]).abs() <= 2;
                    if top_ok && x <= c[0] + 20 {
                        self.put(x, y, zz, "air");
                    }
                }
            }
        }
        for zz in c[1] - 3..=c[1] + 3 {
            self.put(c[0] + 19, FLOOR - 1, zz, "coal_block");
            self.put(
                c[0] + 19,
                FLOOR,
                zz,
                if zz % 2 == 0 {
                    "furnace_lit_w"
                } else {
                    "redspark_block"
                },
            );
            self.put(c[0] + 19, FLOOR + 1, zz, "glow_stone");
        }
        for zz in c[1] - 5..=c[1] + 5 {
            self.put(c[0] + 15, FLOOR + 8, zz, "gold_block");
        }
        // The doorway west, where the corridor arrives.
        for x in c[0] - 22..=c[0] - 14 {
            for zz in c[1] - 3..=c[1] + 3 {
                for y in FLOOR..=FLOOR + 9 {
                    if y <= FLOOR + 6 || (zz - c[1]).abs() <= 2 {
                        self.put(x, y, zz, "air");
                    }
                }
            }
        }
        // The oculus of the dome.
        for x in c[0] - 4..=c[0] + 4 {
            for zz in c[1] - 4..=c[1] + 4 {
                if dist(x, zz, c) < 3.5 {
                    for y in 33..=40 {
                        self.put(x, y, zz, "air");
                    }
                    self.put(x, 36, zz, "glass");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hall_builds_with_a_floor_and_open_air_above_it() {
        let z = default_zone();
        let (ox, oz) = (ORIGIN[0], ORIGIN[2]);
        let solid = |x: i32, y: i32, zz: i32| z.get(ox + x, y, oz + zz) != 0;
        // Standing room on the ring in the rotunda and on the plinth in the chamber.
        assert!(solid(ROTUNDA[0] + 5, FLOOR - 1, ROTUNDA[1] + 5));
        assert!(!solid(ROTUNDA[0] + 5, FLOOR, ROTUNDA[1] + 5));
        assert!(!solid(ROTUNDA[0] + 5, FLOOR + 6, ROTUNDA[1] + 5));
        assert!(solid(CHAMBER[0] + 10, FLOOR - 1, CHAMBER[1]));
        // The corridor joins the two rooms at head height.
        for x in ROTUNDA[0] + 30..CHAMBER[0] - 17 {
            assert!(!solid(x, FLOOR + 1, ROTUNDA[1]), "corridor blocked at {x}");
            assert!(!solid(x, FLOOR + 5, ROTUNDA[1]), "corridor low at {x}");
        }
    }

    #[test]
    fn every_ring_spot_stands_inside_the_rotunda() {
        for n in 1..=6 {
            for i in 0..n {
                let (p, _) = ring_spot(i, n);
                let (lx, lz) = (p[0] - ORIGIN[0] as f32, p[2] - ORIGIN[2] as f32);
                let d =
                    ((lx - ROTUNDA[0] as f32).powi(2) + (lz - ROTUNDA[1] as f32).powi(2)).sqrt();
                assert!(d < ROTUNDA_R - 4.0);
            }
        }
    }
}
