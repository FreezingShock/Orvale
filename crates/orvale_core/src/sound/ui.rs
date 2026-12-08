//! The interface's sounds: menus, the Pack, the hotbar, slots, items, chat, commands and levels. Each is a short, soft
//! mix of sine chimes and filtered noise, in the Orvale mood: warm, low-passed, never harsh. Nothing here plays a sound
//! on its own; `events` says which event makes which of these.
use super::synth::Part::{self, Chirp, Grains, Noise, Ping, Tone};

/// One interface sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ui {
    /// The pointer moves onto a button: a faint bright tick.
    Hover,
    /// The Pack or the Hearthbook opens: a warm sweep up.
    MenuOpen,
    /// The Pack or the Hearthbook closes: the same sweep down.
    MenuClose,
    /// A Hearthbook page turns: a paper swish.
    PageTurn,
    /// The selected hotbar slot changes: a single soft bell.
    HotbarSwitch,
    /// A slot in the Pack is clicked: a small wooden tap.
    SlotClick,
    /// An item is taken into the bag: a rising three-note chime.
    ItemPickup,
    /// An item is dropped from the bag: a falling sweep with a low thud.
    ItemDrop,
    /// The chat box opens: a quiet bell.
    ChatOpen,
    /// A chat command ran: a bright two-note rise.
    CommandOk,
    /// A chat command failed: a dull, low two-note fall.
    CommandError,
    /// A skill reached a new level: a rising arpeggio that rings out.
    LevelUp,
    /// A collection reached a new tier: a longer, richer arpeggio than a level up.
    CollectionTier,
    /// Armour goes on: a short metal clink with a soft ring under it.
    Equip,
    /// Armour comes off: the clink falling away.
    Unequip,
    /// The player is hurt: a low, short thud with a dull crack over it.
    Hurt,
}

impl Ui {
    /// Every interface sound, in the order of `index`.
    pub const ALL: [Ui; 16] = [
        Ui::Hover,
        Ui::MenuOpen,
        Ui::MenuClose,
        Ui::PageTurn,
        Ui::HotbarSwitch,
        Ui::SlotClick,
        Ui::ItemPickup,
        Ui::ItemDrop,
        Ui::ChatOpen,
        Ui::CommandOk,
        Ui::CommandError,
        Ui::LevelUp,
        Ui::CollectionTier,
        Ui::Equip,
        Ui::Unequip,
        Ui::Hurt,
    ];

    /// The place of this sound in `ALL`, and in the names and cache.
    pub fn index(self) -> usize {
        Ui::ALL.iter().position(|&u| u == self).unwrap_or(0)
    }

    /// The catalogue name of this sound.
    pub fn name(self) -> &'static str {
        match self {
            Ui::Hover => "ui_hover",
            Ui::MenuOpen => "ui_menu_open",
            Ui::MenuClose => "ui_menu_close",
            Ui::PageTurn => "ui_page_turn",
            Ui::HotbarSwitch => "ui_hotbar_switch",
            Ui::SlotClick => "ui_slot_click",
            Ui::ItemPickup => "ui_item_pickup",
            Ui::ItemDrop => "ui_item_drop",
            Ui::ChatOpen => "ui_chat_open",
            Ui::CommandOk => "ui_command_ok",
            Ui::CommandError => "ui_command_error",
            Ui::LevelUp => "ui_level_up",
            Ui::CollectionTier => "ui_collection_tier",
            Ui::Equip => "ui_equip",
            Ui::Unequip => "ui_unequip",
            Ui::Hurt => "ui_hurt",
        }
    }

    /// The parts that make this sound. The level and length are set by `sound::Sound`.
    pub fn parts(self) -> Vec<Part> {
        match self {
            Ui::Hover => vec![
                Ping {
                    at: 0.0,
                    hz: 1046.0,
                    gain: 0.05,
                    decay: 0.02,
                },
                Noise {
                    gain: 0.03,
                    decay: 0.008,
                    cutoff: 6000.0,
                    high: true,
                },
            ],
            Ui::MenuOpen => vec![
                Chirp {
                    from: 330.0,
                    to: 660.0,
                    gain: 0.18,
                    decay: 0.08,
                },
                Ping {
                    at: 0.05,
                    hz: 990.0,
                    gain: 0.08,
                    decay: 0.12,
                },
            ],
            Ui::MenuClose => vec![Chirp {
                from: 660.0,
                to: 330.0,
                gain: 0.16,
                decay: 0.07,
            }],
            Ui::PageTurn => vec![
                Grains {
                    count: 18,
                    gain: 0.08,
                    decay: 0.008,
                    cutoff: 5000.0,
                    window: 0.14,
                },
                Tone {
                    hz: 260.0,
                    gain: 0.05,
                    decay: 0.04,
                },
            ],
            Ui::HotbarSwitch => vec![
                Ping {
                    at: 0.0,
                    hz: 784.0,
                    gain: 0.14,
                    decay: 0.06,
                },
                Noise {
                    gain: 0.05,
                    decay: 0.01,
                    cutoff: 5000.0,
                    high: true,
                },
            ],
            Ui::SlotClick => vec![
                Tone {
                    hz: 1200.0,
                    gain: 0.12,
                    decay: 0.02,
                },
                Noise {
                    gain: 0.12,
                    decay: 0.008,
                    cutoff: 6000.0,
                    high: true,
                },
            ],
            Ui::ItemPickup => vec![
                Ping {
                    at: 0.0,
                    hz: 880.0,
                    gain: 0.14,
                    decay: 0.10,
                },
                Ping {
                    at: 0.06,
                    hz: 1175.0,
                    gain: 0.14,
                    decay: 0.14,
                },
                Ping {
                    at: 0.12,
                    hz: 1568.0,
                    gain: 0.10,
                    decay: 0.18,
                },
            ],
            Ui::ItemDrop => vec![
                Chirp {
                    from: 500.0,
                    to: 220.0,
                    gain: 0.18,
                    decay: 0.08,
                },
                Noise {
                    gain: 0.12,
                    decay: 0.05,
                    cutoff: 900.0,
                    high: false,
                },
            ],
            Ui::ChatOpen => vec![
                Ping {
                    at: 0.0,
                    hz: 1318.0,
                    gain: 0.08,
                    decay: 0.06,
                },
                Noise {
                    gain: 0.05,
                    decay: 0.01,
                    cutoff: 6000.0,
                    high: true,
                },
            ],
            Ui::CommandOk => vec![
                Ping {
                    at: 0.0,
                    hz: 659.0,
                    gain: 0.14,
                    decay: 0.08,
                },
                Ping {
                    at: 0.08,
                    hz: 988.0,
                    gain: 0.14,
                    decay: 0.12,
                },
            ],
            Ui::CommandError => vec![
                Chirp {
                    from: 220.0,
                    to: 140.0,
                    gain: 0.20,
                    decay: 0.18,
                },
                Tone {
                    hz: 98.0,
                    gain: 0.12,
                    decay: 0.08,
                },
            ],
            Ui::LevelUp => {
                // C5, E5, G5, then C6 ringing out.
                let notes = [523.25, 659.26, 783.99, 1046.5];
                notes
                    .iter()
                    .enumerate()
                    .map(|(k, &hz)| Ping {
                        at: k as f32 * 0.09,
                        hz,
                        gain: 0.14,
                        decay: if k == 3 { 0.3 } else { 0.12 },
                    })
                    .chain([Noise {
                        gain: 0.03,
                        decay: 0.12,
                        cutoff: 7000.0,
                        high: true,
                    }])
                    .collect()
            }
            Ui::CollectionTier => {
                // A longer rise than a level up: three soft notes, then an octave bell.
                let mut parts: Vec<Part> = [523.25, 659.26, 783.99]
                    .iter()
                    .enumerate()
                    .map(|(k, &hz)| Ping {
                        at: k as f32 * 0.1,
                        hz,
                        gain: 0.12,
                        decay: 0.2,
                    })
                    .collect();
                parts.push(Ping {
                    at: 0.3,
                    hz: 1046.5,
                    gain: 0.14,
                    decay: 0.3,
                });
                parts.push(Ping {
                    at: 0.3,
                    hz: 2093.0,
                    gain: 0.03,
                    decay: 0.15,
                });
                parts
            }
            Ui::Equip => vec![
                // A bright metal clink: a high tick over two inharmonic rings, so it reads as metal, not a chime.
                Noise {
                    gain: 0.10,
                    decay: 0.012,
                    cutoff: 7000.0,
                    high: true,
                },
                Ping {
                    at: 0.0,
                    hz: 1870.0,
                    gain: 0.12,
                    decay: 0.16,
                },
                Ping {
                    at: 0.02,
                    hz: 2520.0,
                    gain: 0.07,
                    decay: 0.12,
                },
            ],
            Ui::Hurt => vec![
                // A low thud: a falling tone under a short dull crack of noise.
                Ping {
                    at: 0.0,
                    hz: 130.0,
                    gain: 0.30,
                    decay: 0.16,
                },
                Noise {
                    gain: 0.12,
                    decay: 0.05,
                    cutoff: 900.0,
                    high: false,
                },
            ],
            Ui::Unequip => vec![
                // The same clink, falling: a lower ring first, then a softer knock under it.
                Ping {
                    at: 0.0,
                    hz: 1560.0,
                    gain: 0.10,
                    decay: 0.14,
                },
                Ping {
                    at: 0.07,
                    hz: 1040.0,
                    gain: 0.08,
                    decay: 0.16,
                },
                Noise {
                    gain: 0.06,
                    decay: 0.02,
                    cutoff: 2500.0,
                    high: false,
                },
            ],
        }
    }
}
