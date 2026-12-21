//! Rotation audit: every direction-bearing block the registry has must turn with a building (`rotate::turn_name`), and
//! turning must compose (docs/world/BUILDING.md section 12). Kept in its own file with its own `KNOWN` lists, which only shrink.
use super::rotate::{turn_name, Facing};
use crate::blocks::REGISTRY;

const E: Facing = Facing::East;
const N: Facing = Facing::North;
const W: Facing = Facing::West;
const S: Facing = Facing::South;

fn names() -> Vec<&'static str> {
    (0..REGISTRY.len() as u16)
        .filter_map(|i| REGISTRY.get(i).map(|d| d.name))
        .collect()
}

/// A quarter turn four times is the identity, two quarter turns are a half turn, and every result is a real block.
#[test]
fn turning_composes_and_stays_in_the_registry() {
    let mut bad = Vec::new();
    for n in names() {
        let e1 = turn_name(n, E);
        let e2 = turn_name(e1, E);
        let e3 = turn_name(e2, E);
        let e4 = turn_name(e3, E);
        if e4 != n {
            bad.push(format!("{n}: four quarter turns give {e4}"));
        }
        if e2 != turn_name(n, N) || e3 != turn_name(n, W) || turn_name(n, S) != n {
            bad.push(format!("{n}: turns do not compose ({e1} {e2} {e3})"));
        }
        for t in [e1, e2, e3] {
            if REGISTRY.id_of(t).is_none() {
                bad.push(format!("{n}: turns into {t}, which is not a block"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} problems, first: {:?}",
        bad.len(),
        &bad[..bad.len().min(8)]
    );
}

/// Every block whose name carries a direction must change when the building turns, so a builder can write the
/// south-facing name and trust `turn_name`. A name that stays put is either missing from `turned()` or symmetric;
/// symmetric ones are listed here with the reason.
#[test]
fn directional_blocks_all_turn() {
    // Blocks that look direction-named but are the same from every side, or that no building places.
    const SYMMETRIC_OR_UNUSED: &[&str] = &[];
    let dir_suffix = ["_e", "_w", "_n", "_s", "_east", "_west", "_north", "_south"];
    let families = [
        "_stair_",
        "_door",
        "_trapdoor",
        "_fence_gate",
        "_sign",
        "lantern_wall",
        "ladder",
    ];
    let mut bad = Vec::new();
    for n in names() {
        let looks_directional = dir_suffix.iter().any(|s| n.ends_with(s))
            || n.chars().last().is_some_and(|c| c.is_ascii_digit())
                && families.iter().any(|f| n.contains(f))
            || families.iter().any(|f| n.contains(f));
        if !looks_directional || SYMMETRIC_OR_UNUSED.contains(&n) {
            continue;
        }
        // Gates and beams only change on a quarter turn, everything else on a half turn too; some shapes are
        // symmetric under one of the two, so try both.
        if turn_name(n, E) == n && turn_name(n, N) == n {
            bad.push(n.to_string());
        }
    }
    assert!(
        bad.is_empty(),
        "{} direction-named blocks do not turn: {:?}",
        bad.len(),
        bad
    );
}
