//! Feeder ditches: where a crop field's irrigation rows end near a lake, river or the aqueduct, a straight ditch of
//! channel blocks carries the row on to the water, so the channels touch real water and start wet. Where the ground
//! between is lower than the row, the ditch rides on a little soil embankment; at the water end a one-block intake
//! shaft of water runs down to the lake, so the channel is fed from the lake itself.
use super::*;
use std::collections::HashMap;

/// Longest ditch, in blocks.
const MAX_LEN: i32 = 18;

type Stack = Vec<(i32, i32, Cell)>;

fn built() -> &'static HashMap<(i32, i32), Stack> {
    static F: std::sync::OnceLock<HashMap<(i32, i32), Stack>> = std::sync::OnceLock::new();
    F.get_or_init(build)
}

fn channel_axis(c: &Column) -> Option<bool> {
    match c.surface {
        Cell::Hook(h) if h.want == IRRIGATION_CHANNEL.want => Some(false),
        Cell::Hook(h) if h.want == IRRIGATION_CHANNEL_Z.want => Some(true),
        _ => None,
    }
}

/// The top water cell of the water module at a column, searching down from `y`.
fn water_top(x: i32, z: i32, y: i32) -> Option<i32> {
    (y - 14..=y)
        .rev()
        .find(|&yy| crate::garden_water::overlay(x, yy, z) == Some(Cell::Block("water")))
}

fn build() -> HashMap<(i32, i32), Stack> {
    let mut out: HashMap<(i32, i32), Stack> = HashMap::new();
    for x in -BORDER_HALF..=BORDER_HALF {
        for z in -BORDER_HALF..=BORDER_HALF {
            let Some(c) = column(x, z) else { continue };
            if !matches!(c.zone, Zone::HearthRows | Zone::RareBeds) {
                continue;
            }
            let Some(along_z) = channel_axis(&c) else {
                continue;
            };
            let step = if along_z { [0, 1] } else { [1, 0] };
            let hook: &'static Hook = if along_z {
                &IRRIGATION_CHANNEL_Z
            } else {
                &IRRIGATION_CHANNEL
            };
            let y = c.top;
            for sign in [1, -1] {
                let at = |k: i32| (x + step[0] * sign * k, z + step[1] * sign * k);
                // Only from the end of a run, where the row leaves the field.
                let (nx, nz) = at(1);
                if column(nx, nz).is_some_and(|n| channel_axis(&n) == Some(along_z)) {
                    continue;
                }
                let mut cells: Vec<(i32, i32, i32)> = Vec::new();
                let mut hit = None;
                for k in 1..=MAX_LEN {
                    let (px, pz) = at(k);
                    let Some(p) = column(px, pz) else { break };
                    if crate::garden_water::footprint(px, pz)
                        == Some(crate::garden_water::Kind::Water)
                    {
                        hit = Some((px, pz));
                        break;
                    }
                    let free = !matches!(
                        p.zone,
                        Zone::Building
                            | Zone::Plaza
                            | Zone::Rock
                            | Zone::Avenue
                            | Zone::Pond
                            | Zone::Canal
                    );
                    if !free || p.top > y || p.top < y - 2 || out.contains_key(&(px, pz)) {
                        break;
                    }
                    cells.push((px, pz, p.top));
                }
                let (Some((wx, wz)), true) = (hit, cells.len() >= 2) else {
                    continue;
                };
                let Some(yw) = water_top(wx, wz, y) else {
                    continue;
                };
                if yw >= y {
                    continue;
                }
                let last = cells.len() - 1;
                for (i, &(px, pz, top)) in cells.iter().enumerate() {
                    let mut s: Stack = Vec::new();
                    if i == last {
                        // The intake: water from the lake's level up to under the channel.
                        s.push((yw.min(top), y - 1, Cell::Block("water")));
                    } else if top < y {
                        s.push((top + 1, y - 1, Cell::Hook(&GARDEN_SOIL)));
                    }
                    s.push((y, y, Cell::Hook(hook)));
                    out.insert((px, pz), s);
                }
            }
        }
    }
    spillways(&mut out);
    out
}

/// Longest spillway ditch, and the lower run laid below it, in blocks.
const SPILL_LEN: i32 = 14;
const SPILL_LOW: i32 = 4;

/// Channel falls: where a field's channel row ends at the top of a terrace step, the row carries on level to the
/// step and a short lower channel run starts in the very next column, `drop` blocks down (1 to 16), so the water
/// falls from the ditch's end onto the lower run. The cells above the lower run's first block stay clear.
fn spillways(out: &mut HashMap<(i32, i32), Stack>) {
    let mut add: Vec<((i32, i32), Stack)> = Vec::new();
    let mut used: std::collections::HashSet<(i32, i32)> = out.keys().copied().collect();
    for x in -BORDER_HALF..=BORDER_HALF {
        for z in -BORDER_HALF..=BORDER_HALF {
            let Some(c) = column(x, z) else { continue };
            if !matches!(c.zone, Zone::HearthRows | Zone::RareBeds) {
                continue;
            }
            let Some(along_z) = channel_axis(&c) else {
                continue;
            };
            let step = if along_z { [0, 1] } else { [1, 0] };
            let hook: &'static Hook = if along_z {
                &IRRIGATION_CHANNEL_Z
            } else {
                &IRRIGATION_CHANNEL
            };
            let y = c.top;
            for sign in [1, -1] {
                let at = |k: i32| (x + step[0] * sign * k, z + step[1] * sign * k);
                let (nx, nz) = at(1);
                if used.contains(&(nx, nz))
                    || column(nx, nz).is_some_and(|n| channel_axis(&n) == Some(along_z))
                {
                    continue;
                }
                let mut ditch: Vec<(i32, i32, i32)> = Vec::new();
                let mut found = None;
                for k in 1..=SPILL_LEN {
                    let (px, pz) = at(k);
                    let Some(p) = column(px, pz) else { break };
                    let free = !matches!(
                        p.zone,
                        Zone::Building
                            | Zone::Plaza
                            | Zone::Rock
                            | Zone::Avenue
                            | Zone::Pond
                            | Zone::Canal
                    ) && crate::garden_water::footprint(px, pz).is_none()
                        && !used.contains(&(px, pz));
                    if !free {
                        break;
                    }
                    if p.top >= y - 2 && p.top <= y {
                        ditch.push((px, pz, p.top));
                        continue;
                    }
                    // The step: the ground drops here by 3 to 16 blocks.
                    if p.top < y - 2 && p.top >= y - 16 && !ditch.is_empty() {
                        found = Some((k, p.top));
                    }
                    break;
                }
                let Some((k0, y2)) = found else { continue };
                // The lower run: flat, free, at least two cells.
                let mut low: Vec<(i32, i32)> = Vec::new();
                for j in 0..SPILL_LOW {
                    let (px, pz) = at(k0 + j);
                    let ok = column(px, pz).is_some_and(|p| {
                        p.top == y2
                            && !matches!(
                                p.zone,
                                Zone::Building | Zone::Plaza | Zone::Rock | Zone::Avenue
                            )
                    }) && crate::garden_water::footprint(px, pz).is_none()
                        && !used.contains(&(px, pz));
                    if !ok {
                        break;
                    }
                    low.push((px, pz));
                }
                if low.len() < 2 {
                    continue;
                }
                for &(px, pz, top) in &ditch {
                    let mut s: Stack = Vec::new();
                    if top < y {
                        s.push((top + 1, y - 1, Cell::Hook(&GARDEN_SOIL)));
                    }
                    s.push((y, y, Cell::Hook(hook)));
                    used.insert((px, pz));
                    add.push(((px, pz), s));
                }
                for (i, &(px, pz)) in low.iter().enumerate() {
                    let mut s: Stack = vec![(y2, y2, Cell::Hook(hook))];
                    if i == 0 {
                        // Keep the fall's column clear above the lower run's first block.
                        s.push((y2 + 1, y, Cell::Air));
                    }
                    used.insert((px, pz));
                    add.push(((px, pz), s));
                }
            }
        }
    }
    out.extend(add);
}

/// The feeder ditch's cell at (`x`, `y`, `z`), if there is one.
pub(super) fn feeder_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    built()
        .get(&(x, z))?
        .iter()
        .find(|(lo, hi, _)| (*lo..=*hi).contains(&y))
        .map(|&(_, _, c)| c)
}

/// How many feeder columns there are (for the tests).
pub(super) fn feeder_columns() -> usize {
    built().len()
}
