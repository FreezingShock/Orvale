//! The sounds of things the player does with their hands: farming, water, fire, eating, fishing, gates, pressure
//! plates and running out of air. They are world sounds (the World slider), made in code like the rest.
use super::synth::Part::{self, Band, Crackle, Ping, Thump, Warble};

/// One hand action's sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// A hoe turns the soil over.
    Till,
    /// Seeds pressed into a furrow.
    Sow,
    /// A bucket dips and fills.
    Scoop,
    /// A bucket pours out.
    Pour,
    /// Flint on steel, and the wick catching.
    Ignite,
    /// A flame pinched out.
    Snuff,
    /// One bite of food.
    Bite,
    /// The last bite going down.
    Gulp,
    /// A fishing line thrown out.
    Cast,
    /// A fish mouthing the bobber.
    Nibble,
    /// A fish takes it: the line snaps tight.
    Strike,
    /// The line wound in.
    Reel,
    /// A fence gate swings open.
    GateOpen,
    /// A fence gate knocks shut on its latch.
    GateClose,
    /// A pressure plate sinks.
    PlateDown,
    /// A pressure plate springs back.
    PlateUp,
    /// Bubbles: the air is running out.
    LowAir,
    /// A breath drawn on surfacing.
    Gasp,
}

impl Act {
    pub const ALL: [Act; 18] = [
        Act::Till,
        Act::Sow,
        Act::Scoop,
        Act::Pour,
        Act::Ignite,
        Act::Snuff,
        Act::Bite,
        Act::Gulp,
        Act::Cast,
        Act::Nibble,
        Act::Strike,
        Act::Reel,
        Act::GateOpen,
        Act::GateClose,
        Act::PlateDown,
        Act::PlateUp,
        Act::LowAir,
        Act::Gasp,
    ];

    /// The catalogue name.
    pub fn name(self) -> &'static str {
        match self {
            Act::Till => "act_till",
            Act::Sow => "act_sow",
            Act::Scoop => "act_scoop",
            Act::Pour => "act_pour",
            Act::Ignite => "act_ignite",
            Act::Snuff => "act_snuff",
            Act::Bite => "act_bite",
            Act::Gulp => "act_gulp",
            Act::Cast => "act_cast",
            Act::Nibble => "act_nibble",
            Act::Strike => "act_strike",
            Act::Reel => "act_reel",
            Act::GateOpen => "act_gate_open",
            Act::GateClose => "act_gate_close",
            Act::PlateDown => "act_plate_down",
            Act::PlateUp => "act_plate_up",
            Act::LowAir => "act_low_air",
            Act::Gasp => "act_gasp",
        }
    }

    /// How loud the clip is rendered: often-heard and small things stay under a block's break.
    pub(super) fn level(self) -> f32 {
        // Set against `examples/sound_levels`: everyday work sits well under a block's break.
        match self {
            Act::Pour | Act::Scoop | Act::Ignite | Act::Till => 0.5,
            Act::Gasp => 0.55,
            Act::GateClose | Act::Strike | Act::Cast => 0.75,
            Act::Bite | Act::Sow => 0.7,
            Act::PlateDown | Act::LowAir => 0.8,
            Act::Nibble | Act::PlateUp => 1.0,
            Act::Reel => 1.3,
            _ => 0.9,
        }
    }

    pub(super) fn parts(self) -> Vec<Part> {
        let band = |at, hz, q, gain, rise, decay| Band {
            at,
            hz,
            q,
            gain,
            rise,
            decay,
        };
        let thump = |at, from, to, gain, decay| Thump {
            at,
            from,
            to,
            gain,
            decay,
        };
        let grains = |at, count, hz, q, gain, decay, window| Crackle {
            at,
            count,
            hz,
            q,
            gain,
            decay,
            window,
        };
        // A water drop or bubble: a short sine gliding up.
        let drop = |at, from, to, gain, decay| Warble {
            at,
            from,
            to,
            glide: 0.04,
            rate: 0.0,
            wobble: 0.0,
            gain,
            rise: 0.004,
            decay,
        };
        match self {
            Act::Till => vec![
                thump(0.0, 130.0, 65.0, 0.30, 0.04),
                band(0.0, 520.0, 0.8, 0.22, 0.01, 0.05),
                grains(0.03, 26, 1300.0, 1.4, 0.10, 0.006, 0.16),
            ],
            Act::Sow => vec![
                grains(0.0, 9, 2600.0, 2.0, 0.09, 0.004, 0.09),
                thump(0.09, 110.0, 70.0, 0.20, 0.025),
                band(0.09, 700.0, 1.0, 0.10, 0.005, 0.025),
            ],
            Act::Scoop => vec![
                band(0.0, 900.0, 0.8, 0.18, 0.06, 0.08),
                drop(0.06, 300.0, 620.0, 0.09, 0.05),
                drop(0.15, 380.0, 760.0, 0.07, 0.04),
                grains(0.02, 14, 2000.0, 3.0, 0.05, 0.008, 0.2),
            ],
            Act::Pour => vec![
                band(0.0, 1300.0, 0.7, 0.17, 0.05, 0.12),
                band(0.05, 500.0, 0.9, 0.14, 0.05, 0.10),
                grains(0.03, 34, 2200.0, 3.0, 0.07, 0.009, 0.35),
                drop(0.30, 420.0, 700.0, 0.05, 0.03),
            ],
            Act::Ignite => vec![
                grains(0.0, 6, 5200.0, 2.5, 0.16, 0.003, 0.05),
                grains(0.07, 5, 4600.0, 2.5, 0.14, 0.003, 0.04),
                band(0.12, 650.0, 0.6, 0.16, 0.12, 0.14),
                grains(0.2, 8, 1800.0, 3.0, 0.05, 0.006, 0.3),
            ],
            Act::Snuff => vec![
                band(0.0, 3200.0, 0.8, 0.12, 0.004, 0.06),
                band(0.01, 900.0, 0.8, 0.07, 0.01, 0.05),
            ],
            Act::Bite => vec![
                thump(0.0, 200.0, 110.0, 0.14, 0.02),
                band(0.0, 1500.0, 1.2, 0.14, 0.001, 0.022),
                grains(0.005, 16, 2600.0, 1.8, 0.11, 0.004, 0.07),
                grains(0.11, 8, 1200.0, 1.6, 0.06, 0.006, 0.06),
            ],
            Act::Gulp => vec![
                drop(0.0, 240.0, 130.0, 0.14, 0.04),
                band(0.0, 450.0, 1.5, 0.08, 0.01, 0.03),
                drop(0.11, 150.0, 260.0, 0.10, 0.03),
            ],
            Act::Cast => vec![
                band(0.0, 900.0, 1.4, 0.12, 0.07, 0.05),
                band(0.06, 2100.0, 2.0, 0.08, 0.06, 0.07),
                grains(0.08, 18, 3800.0, 6.0, 0.035, 0.003, 0.25),
            ],
            Act::Nibble => vec![
                drop(0.0, 700.0, 1100.0, 0.07, 0.025),
                drop(0.08, 600.0, 900.0, 0.05, 0.025),
            ],
            Act::Strike => vec![
                thump(0.0, 260.0, 90.0, 0.26, 0.04),
                drop(0.0, 450.0, 1200.0, 0.11, 0.06),
                band(0.01, 1700.0, 1.0, 0.14, 0.004, 0.05),
                Ping {
                    at: 0.05,
                    hz: 1320.0,
                    gain: 0.07,
                    decay: 0.08,
                },
            ],
            Act::Reel => (0..7)
                .map(|i| grains(i as f32 * 0.045, 2, 3000.0, 4.0, 0.09, 0.003, 0.006))
                .collect(),
            Act::GateOpen => vec![
                band(0.0, 2400.0, 3.0, 0.09, 0.001, 0.012),
                Warble {
                    at: 0.03,
                    from: 190.0,
                    to: 270.0,
                    glide: 0.16,
                    rate: 34.0,
                    wobble: 0.08,
                    gain: 0.06,
                    rise: 0.04,
                    decay: 0.05,
                },
                band(0.03, 800.0, 4.0, 0.08, 0.04, 0.06),
                thump(0.19, 170.0, 110.0, 0.12, 0.025),
            ],
            Act::GateClose => vec![
                thump(0.0, 180.0, 90.0, 0.30, 0.04),
                band(0.0, 750.0, 2.0, 0.17, 0.001, 0.035),
                band(0.07, 2600.0, 3.0, 0.09, 0.001, 0.012),
                thump(0.09, 150.0, 100.0, 0.10, 0.02),
            ],
            Act::PlateDown => vec![
                thump(0.0, 150.0, 80.0, 0.20, 0.03),
                band(0.0, 1900.0, 3.0, 0.14, 0.001, 0.014),
            ],
            Act::PlateUp => vec![band(0.0, 2700.0, 3.0, 0.12, 0.001, 0.012)],
            Act::LowAir => vec![
                drop(0.0, 260.0, 520.0, 0.10, 0.05),
                drop(0.13, 320.0, 700.0, 0.08, 0.04),
                drop(0.21, 420.0, 880.0, 0.06, 0.03),
            ],
            Act::Gasp => vec![
                band(0.0, 1100.0, 1.6, 0.15, 0.22, 0.06),
                band(0.0, 2400.0, 2.0, 0.07, 0.22, 0.05),
                drop(0.0, 500.0, 900.0, 0.03, 0.04),
            ],
        }
    }
}
