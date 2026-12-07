//! The furnace's logic: one input, one fuel, one output and a progress bar. Pure logic: no graphics.
//!
//! A smelt takes its input through `SMELTS` (ticks to finish), and burns fuel from `FUELS` (ticks each item lasts).
//! Progress only moves while the furnace is burning, and the output stops the furnace when it is full. The alloy
//! steps in the ore plan (`docs/plans/ore-progression.md`) burn Sunbrass Ingot as fuel, so `FUELS` is a table, not
//! a coal rule.

/// One smelt: an input material, what it makes, and how many ticks it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Smelt {
    pub input: &'static str,
    pub output: &'static str,
    pub ticks: u32,
}

/// One fuel: a material and how many ticks one of it burns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fuel {
    pub key: &'static str,
    pub ticks: u32,
}

/// Smelts. Iron and gold are the first two metals; the alloys follow the ore plan's tiers.
pub const SMELTS: &[Smelt] = &[
    Smelt {
        input: "orvale:iron_ore",
        output: "orvale:iron_ingot",
        ticks: 200,
    },
    Smelt {
        input: "orvale:gold_ore",
        output: "orvale:gold_ingot",
        ticks: 240,
    },
];

/// Fuels. Coal lumps are the first fuel; later tiers add their own ingots here.
pub const FUELS: &[Fuel] = &[
    Fuel {
        key: "orvale:coal_lump",
        ticks: 800,
    },
    Fuel {
        key: "orvale:oak_log",
        ticks: 300,
    },
];

/// A stack in one of the furnace's three slots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub key: &'static str,
    pub count: u32,
}

/// The furnace state. `burn` counts down the fuel item burning now; `progress` counts up to the smelt's ticks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Furnace {
    pub input: Option<Slot>,
    pub fuel: Option<Slot>,
    pub output: Option<Slot>,
    pub burn: u32,
    pub progress: u32,
}

/// Most of one item a slot holds. Matches the bag's stack limit.
pub const STACK_LIMIT: u32 = 64;

/// The smelt for an input, if any.
pub fn smelt_for(input: &str) -> Option<&'static Smelt> {
    SMELTS.iter().find(|s| s.input == input)
}

/// The fuel for a key, if any.
pub fn fuel_for(key: &str) -> Option<&'static Fuel> {
    FUELS.iter().find(|f| f.key == key)
}

impl Furnace {
    /// True while a fuel item is burning.
    pub fn is_burning(&self) -> bool {
        self.burn > 0
    }

    /// Can `slot` take this key now? The input only takes a smelt, the fuel only a fuel, and the output only a
    /// matching output or an empty slot.
    pub fn accepts(&self, key: &str) -> bool {
        self.output.is_none() || self.output.as_ref().is_some_and(|o| o.key == key)
    }

    /// Advance one tick. Returns true when the output changed (an item was made).
    pub fn tick(&mut self) -> bool {
        // Start burning a fuel item when the furnace has work and no fire.
        if self.burn == 0 && self.can_smelt() {
            if let Some(f) = self.fuel.as_ref().and_then(|f| fuel_for(f.key)) {
                self.burn = f.ticks;
                self.take_one_fuel();
            }
        }
        if self.burn == 0 {
            return false;
        }
        self.burn -= 1;
        let Some(smelt) = self.input.as_ref().and_then(|i| smelt_for(i.key)) else {
            self.progress = 0;
            return false;
        };
        if !self.can_smelt() {
            self.progress = 0;
            return false;
        }
        self.progress += 1;
        if self.progress < smelt.ticks {
            return false;
        }
        self.progress = 0;
        self.take_one_input();
        self.put_output(smelt.output);
        true
    }

    /// True when the input has a smelt and the output has room for one more of it.
    fn can_smelt(&self) -> bool {
        let Some(input) = self.input.as_ref() else {
            return false;
        };
        let Some(smelt) = smelt_for(input.key) else {
            return false;
        };
        match &self.output {
            None => true,
            Some(o) => o.key == smelt.output && o.count < STACK_LIMIT,
        }
    }

    fn take_one_input(&mut self) {
        take_one(&mut self.input);
    }

    fn take_one_fuel(&mut self) {
        take_one(&mut self.fuel);
    }

    fn put_output(&mut self, key: &'static str) {
        match &mut self.output {
            Some(o) => o.count += 1,
            None => self.output = Some(Slot { key, count: 1 }),
        }
    }
}

fn take_one(slot: &mut Option<Slot>) {
    if let Some(s) = slot {
        s.count = s.count.saturating_sub(1);
        if s.count == 0 {
            *slot = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stocked(input: u32, fuel: u32) -> Furnace {
        Furnace {
            input: Some(Slot {
                key: "orvale:iron_ore",
                count: input,
            }),
            fuel: (fuel > 0).then(|| Slot {
                key: "orvale:coal_lump",
                count: fuel,
            }),
            ..Furnace::default()
        }
    }

    #[test]
    fn one_iron_ore_and_one_coal_make_one_iron_ingot() {
        let mut f = stocked(1, 1);
        let mut made = 0;
        for _ in 0..1000 {
            if f.tick() {
                made += 1;
            }
        }
        assert_eq!(made, 1);
        assert_eq!(
            f.output,
            Some(Slot {
                key: "orvale:iron_ingot",
                count: 1
            })
        );
        assert!(f.input.is_none());
        assert_eq!(f.fuel, None, "one coal burns for 800 ticks and is used");
    }

    #[test]
    fn no_fuel_no_progress() {
        let mut f = stocked(1, 0);
        for _ in 0..500 {
            assert!(!f.tick());
        }
        assert_eq!(f.progress, 0);
        assert!(f.input.is_some());
    }

    #[test]
    fn a_full_output_stops_the_smelt() {
        let mut f = stocked(2, 1);
        f.output = Some(Slot {
            key: "orvale:iron_ingot",
            count: STACK_LIMIT,
        });
        for _ in 0..1000 {
            f.tick();
        }
        assert_eq!(f.input.as_ref().map(|i| i.count), Some(2));
        assert_eq!(f.output.as_ref().map(|o| o.count), Some(STACK_LIMIT));
    }

    #[test]
    fn a_non_smeltable_input_never_moves() {
        let mut f = Furnace {
            input: Some(Slot {
                key: "orvale:oak_log",
                count: 1,
            }),
            fuel: Some(Slot {
                key: "orvale:coal_lump",
                count: 1,
            }),
            ..Furnace::default()
        };
        for _ in 0..500 {
            assert!(!f.tick());
        }
        assert!(f.output.is_none());
    }

    #[test]
    fn every_smelt_output_is_distinct_from_its_input() {
        for s in SMELTS {
            assert_ne!(s.input, s.output);
            assert!(s.ticks > 0);
        }
    }
}
