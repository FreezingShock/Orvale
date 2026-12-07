//! The furnace's process: burning fuel and smelting one input into one output, one tick at a time.
//!
//! The tables (what smelts, what burns) are `gameplay::smelting`, which the ore progression owns. This file only
//! runs them. A tick is a fixed step of game time, so the same inputs always give the same output.
//!
//! The rules, in order, each tick:
//! 1. If nothing is burning, and the input has a smelt whose output the output slot can take, one fuel item is
//!    taken from the fuel slot and burns for its ticks. No fuel, or no smelt, means nothing starts.
//! 2. While burning, the burn count goes down by one. If the input has a smelt that fits the output, progress goes
//!    up by one.
//! 3. When progress reaches the smelt's ticks, one input is used up and one output is added. Progress starts again
//!    from zero for the next item.
//! 4. With no smelt for the input, progress resets. The burn still runs out, so fuel is never kept for nothing.

use super::{Container, Process};
use crate::gameplay::inventory::Stack;
use crate::gameplay::inventory::STACK_LIMIT;
use crate::gameplay::smelting;

/// Burn and progress, in ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Smelting {
    /// Ticks of fuel left in the item now burning. Zero means the furnace is out.
    pub burn_left: u32,
    /// Ticks the item now burning gives in all, so the bar can show the fraction left.
    pub burn_total: u32,
    /// Ticks of smelting done on the current item.
    pub progress: u32,
}

/// How many ticks a fuel key burns for, or `None` if it does not burn.
pub fn fuel_ticks(key: &str) -> Option<u32> {
    smelting::fuel_for(key).map(|fuel| fuel.ticks)
}

/// Whether the output slot can take one more of `output`.
fn output_takes(slot: &Option<Stack>, output: &str) -> bool {
    match slot {
        None => true,
        Some(Stack::Material { key, count }) => *key == output && *count < STACK_LIMIT,
        Some(Stack::Gear(_)) => false,
    }
}

/// Advances a furnace by one tick. Does nothing to a container without a smelting process.
pub fn tick(c: &mut Container) {
    let Some(Process::Smelt {
        input,
        fuel,
        output,
    }) = c.layout().process
    else {
        return;
    };
    let Some(mut state) = c.smelting else {
        return;
    };
    let in_key = match &c.slots[input] {
        Some(Stack::Material { key, .. }) => *key,
        _ => "",
    };
    let recipe =
        smelting::smelt_for(in_key).filter(|smelt| output_takes(&c.slots[output], smelt.output));

    // Step 1: light the fuel when there is something to smelt and the furnace is out.
    if state.burn_left == 0 && recipe.is_some() {
        if let Some(Stack::Material { key, count }) = c.slots[fuel].clone() {
            if let Some(ticks) = fuel_ticks(key) {
                state.burn_total = ticks;
                state.burn_left = ticks;
                c.slots[fuel] = if count > 1 {
                    Some(Stack::Material {
                        key,
                        count: count - 1,
                    })
                } else {
                    None
                };
            }
        }
    }

    // Steps 2 and 3: burn, smelt, and finish an item when its time is up.
    if state.burn_left > 0 {
        state.burn_left -= 1;
        match recipe {
            Some(smelt) => {
                state.progress += 1;
                if state.progress >= smelt.ticks {
                    state.progress = 0;
                    take_one(&mut c.slots[input]);
                    add_one(&mut c.slots[output], smelt.output);
                }
            }
            None => state.progress = 0,
        }
    } else {
        // Step 4: nothing to smelt, or out of fuel. Progress holds only while the furnace is lit.
        state.progress = 0;
    }
    c.smelting = Some(state);
}

fn take_one(slot: &mut Option<Stack>) {
    if let Some(Stack::Material { key, count }) = slot.clone() {
        *slot = if count > 1 {
            Some(Stack::Material {
                key,
                count: count - 1,
            })
        } else {
            None
        };
    }
}

fn add_one(slot: &mut Option<Stack>, output: &'static str) {
    *slot = match slot.take() {
        None => Some(Stack::Material {
            key: output,
            count: 1,
        }),
        Some(Stack::Material { key, count }) => Some(Stack::Material {
            key,
            count: count + 1,
        }),
        other => other,
    };
}

#[cfg(test)]
mod tests {
    use super::super::{Container, Kind};
    use super::*;
    use crate::gameplay::smelting::SMELTS;

    fn furnace_with(
        input: Option<(&'static str, u32)>,
        fuel: Option<(&'static str, u32)>,
    ) -> Container {
        let mut c = Container::new(Kind::Furnace);
        if let Some((key, count)) = input {
            c.slots[0] = Some(Stack::Material { key, count });
        }
        if let Some((key, count)) = fuel {
            c.slots[1] = Some(Stack::Material { key, count });
        }
        c
    }

    fn first_smelt() -> &'static smelting::Smelt {
        &SMELTS[0]
    }

    fn first_fuel() -> &'static smelting::Fuel {
        &smelting::FUELS[0]
    }

    #[test]
    fn no_fuel_means_nothing_smelts() {
        let mut c = furnace_with(Some((first_smelt().input, 3)), None);
        for _ in 0..(first_smelt().ticks + 5) {
            tick(&mut c);
        }
        assert_eq!(c.slots[2], None);
        assert_eq!(c.smelting.unwrap().burn_left, 0);
    }

    #[test]
    fn one_fuel_lights_and_one_input_smelts_to_one_output() {
        let s = first_smelt();
        let f = first_fuel();
        let mut c = furnace_with(Some((s.input, 2)), Some((f.key, 1)));
        // First tick lights the fuel (burn_left = ticks, then one burns off).
        tick(&mut c);
        assert_eq!(c.slots[1], None, "the only fuel item was used");
        assert_eq!(c.smelting.unwrap().burn_total, f.ticks);
        for _ in 0..(s.ticks + 2) {
            tick(&mut c);
        }
        assert_eq!(
            c.slots[2],
            Some(Stack::Material {
                key: s.output,
                count: 1
            })
        );
        assert_eq!(
            c.slots[0],
            Some(Stack::Material {
                key: s.input,
                count: 1
            })
        );
    }

    #[test]
    fn output_stacks_up_to_the_limit_and_then_stops() {
        let s = first_smelt();
        let mut c = furnace_with(Some((s.input, 1)), Some(("orvale:oak_log", 1)));
        c.slots[2] = Some(Stack::Material {
            key: s.output,
            count: STACK_LIMIT,
        });
        for _ in 0..(s.ticks * 3) {
            tick(&mut c);
        }
        assert_eq!(
            c.slots[2],
            Some(Stack::Material {
                key: s.output,
                count: STACK_LIMIT
            }),
            "a full output blocks the smelt"
        );
        assert_eq!(
            c.slots[0],
            Some(Stack::Material {
                key: s.input,
                count: 1
            })
        );
    }

    #[test]
    fn a_non_smeltable_input_does_not_burn_fuel() {
        let mut c = furnace_with(Some(("cobble", 4)), Some((first_fuel().key, 3)));
        tick(&mut c);
        assert_eq!(
            c.slots[1],
            Some(Stack::Material {
                key: first_fuel().key,
                count: 3
            })
        );
        assert_eq!(c.smelting.unwrap().burn_left, 0);
    }

    #[test]
    fn the_same_inputs_always_give_the_same_state() {
        let run = || {
            let s = first_smelt();
            let mut c = furnace_with(Some((s.input, 5)), Some((first_fuel().key, 4)));
            for _ in 0..500 {
                tick(&mut c);
            }
            c
        };
        assert_eq!(run(), run());
    }
}
