//! The interface's sounds: menus, the Pack, the hotbar, slots, items, chat, commands and levels. Each is a short, soft
//! mix of taps, rustles and small bells, in the Orvale mood: warm, low-passed, never harsh. Nothing here plays a sound
//! on its own; `events` says which event makes which of these.
use super::synth::Part::{self, Band, Crackle, Ping, Pulses, Thump, Warble};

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
    /// The same chime two, four and six semitones higher: grabbing several items in a row climbs.
    ItemPickupRise1,
    ItemPickupRise2,
    ItemPickupRise3,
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
    /// An anvil works an item: a hammer's clang on steel, ringing out.
    AnvilUse,
    /// An enchantment takes: a rising shimmer of small bells over a soft air swell.
    EnchantApply,
    /// A crafting or enchanting table opens: a wooden knock and a light rustle.
    TableOpen,
    /// Arclight Cleave: a fast whoosh with an electric crackle through it.
    ArcCleave,
    /// Frostfall: a burst of ice and its shards shattering.
    Frostfall,
    /// Wildstep: a rush of wind ending in a slash.
    Wildstep,
    /// A sword ability that cannot fire (no mana, on cooldown): a soft fizzle.
    Fizzle,
    /// Lying down in a bed: a soft cloth rustle and the give of the mattress.
    BedLieDown,
    /// Getting up from a bed: the covers thrown back.
    BedWake,
    /// A chest lid swings up: a slow wooden creak and a knock.
    ChestOpen,
    /// A chest lid lands: a dull thud and the clasp's click.
    ChestClose,
    /// A burning furnace pops: a few dry crackles with a soft low knock. A world sound (`Sound::category`).
    FurnaceCrackle,
    /// An XP orb is taken in: a tiny glassy tick, bright and soft, so a stream of orbs sparkles rather than clatters.
    XpOrb,
    /// The player reached a new XP level: a bright rising chord that rings out longer than a skill's level up.
    XpLevelUp,
    /// A menu button, row or tab is pressed: a soft, dull wooden knock, quieter than a slot's tap.
    ButtonClick,
    /// A door swings open: the latch lifting, hinges creaking, the leaf easing off its frame.
    DoorOpen,
    /// A door swings shut: the leaf's thud on the frame and the latch dropping.
    DoorClose,
    /// A trapdoor lifts: a short hinge creak and a light hollow knock of the flap.
    TrapOpen,
    /// A trapdoor drops: a flat wooden clap and the hinge settling.
    TrapClose,
    /// An XP bottle shatters: thin glass cracking, a soft pop, and a scatter of shards.
    BottleShatter,
    /// Painting a glyph cell on a banner: a soft brush dab on cloth.
    BannerPaint,
    /// Clearing a banner: a cloth whisk and a flap.
    BannerClear,
    /// Bone meal sprinkled: a dry, dusty scatter with a faint sparkle.
    BoneMeal,
    /// A crop grows a stage or a flower springs up: a small green pop and a rising leafy rustle.
    Sprout,
    /// An enchant bound to a book: pages riffling shut, a leather press, and a low two-note chime.
    BookBind,
    /// Arrows fletched: a feather swish, a quick thread wrap and a shaft tap.
    Fletch,
    /// A LUCKY FIND toast: a bright sparkle and a quick rising run that lands on a ringing note.
    LuckyFind,
    /// The Hemwheel opens: a soft rising breath of air.
    WheelOpen,
    /// The Keeper's hands rise: a low hum that swells.
    ThinwayHum,
    /// The traced sparks join into one ring: the hum climbs.
    ThinwayRise,
    /// The ring tears open: a soft pop, a bloom of bells and air.
    ThinwaySnap,
    /// A Thinway shuts: the hum falling away with a breath.
    ThinwayClose,
    /// Stepping through a Thinway: a rush of air and a ringing swell.
    ThinwayEnter,
}

impl Ui {
    /// Every interface sound, in the order of `index`.
    pub const ALL: [Ui; 52] = [
        Ui::Hover,
        Ui::MenuOpen,
        Ui::MenuClose,
        Ui::PageTurn,
        Ui::HotbarSwitch,
        Ui::SlotClick,
        Ui::ItemPickup,
        Ui::ItemPickupRise1,
        Ui::ItemPickupRise2,
        Ui::ItemPickupRise3,
        Ui::ItemDrop,
        Ui::ChatOpen,
        Ui::CommandOk,
        Ui::CommandError,
        Ui::LevelUp,
        Ui::CollectionTier,
        Ui::Equip,
        Ui::Unequip,
        Ui::Hurt,
        Ui::AnvilUse,
        Ui::EnchantApply,
        Ui::TableOpen,
        Ui::ArcCleave,
        Ui::Frostfall,
        Ui::Wildstep,
        Ui::Fizzle,
        Ui::BedLieDown,
        Ui::BedWake,
        Ui::ChestOpen,
        Ui::ChestClose,
        Ui::FurnaceCrackle,
        Ui::XpOrb,
        Ui::XpLevelUp,
        Ui::ButtonClick,
        Ui::DoorOpen,
        Ui::DoorClose,
        Ui::TrapOpen,
        Ui::TrapClose,
        Ui::BottleShatter,
        Ui::BannerPaint,
        Ui::BannerClear,
        Ui::BoneMeal,
        Ui::Sprout,
        Ui::BookBind,
        Ui::Fletch,
        Ui::LuckyFind,
        Ui::WheelOpen,
        Ui::ThinwayHum,
        Ui::ThinwayRise,
        Ui::ThinwaySnap,
        Ui::ThinwayClose,
        Ui::ThinwayEnter,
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
            Ui::ItemPickupRise1 => "ui_item_pickup_rise1",
            Ui::ItemPickupRise2 => "ui_item_pickup_rise2",
            Ui::ItemPickupRise3 => "ui_item_pickup_rise3",
            Ui::ItemDrop => "ui_item_drop",
            Ui::ChatOpen => "ui_chat_open",
            Ui::CommandOk => "ui_command_ok",
            Ui::CommandError => "ui_command_error",
            Ui::LevelUp => "ui_level_up",
            Ui::CollectionTier => "ui_collection_tier",
            Ui::Equip => "ui_equip",
            Ui::Unequip => "ui_unequip",
            Ui::Hurt => "ui_hurt",
            Ui::AnvilUse => "ui_anvil_use",
            Ui::EnchantApply => "ui_enchant_apply",
            Ui::TableOpen => "ui_table_open",
            Ui::ArcCleave => "ui_arc_cleave",
            Ui::Frostfall => "ui_frostfall",
            Ui::Wildstep => "ui_wildstep",
            Ui::Fizzle => "ui_fizzle",
            Ui::BedLieDown => "ui_bed_lie_down",
            Ui::BedWake => "ui_bed_wake",
            Ui::ChestOpen => "ui_chest_open",
            Ui::ChestClose => "ui_chest_close",
            Ui::FurnaceCrackle => "ui_furnace_crackle",
            Ui::XpOrb => "ui_xp_orb",
            Ui::XpLevelUp => "ui_xp_level_up",
            Ui::ButtonClick => "ui_button_click",
            Ui::DoorOpen => "ui_door_open",
            Ui::DoorClose => "ui_door_close",
            Ui::TrapOpen => "ui_trap_open",
            Ui::TrapClose => "ui_trap_close",
            Ui::BottleShatter => "ui_bottle_shatter",
            Ui::BannerPaint => "ui_banner_paint",
            Ui::BannerClear => "ui_banner_clear",
            Ui::BoneMeal => "ui_bone_meal",
            Ui::Sprout => "ui_sprout",
            Ui::BookBind => "ui_book_bind",
            Ui::Fletch => "ui_fletch",
            Ui::LuckyFind => "ui_lucky_find",
            Ui::WheelOpen => "ui_wheel_open",
            Ui::ThinwayHum => "ui_thinway_hum",
            Ui::ThinwayRise => "ui_thinway_rise",
            Ui::ThinwaySnap => "ui_thinway_snap",
            Ui::ThinwayClose => "ui_thinway_close",
            Ui::ThinwayEnter => "ui_thinway_enter",
        }
    }

    /// The parts that make this sound. The level and length are set by `sound::Sound`.
    ///
    /// The sounds you hear many times a minute (hover, slots, the hotbar, pages, menus) are soft taps and rustles with
    /// no note in them, so they never nag. Notes are kept for the rare rewards (pickups, levels, tiers, commands),
    /// each with a quiet second partial so it rings like a small bell rather than a beep.
    pub fn parts(self) -> Vec<Part> {
        match self {
            // A faint dry tick, felt more than heard.
            Ui::Hover => vec![band(0.0, 3500.0, 5.0, 0.05, 0.0005, 0.005)],
            // A bag or book opening: a leather rustle with a soft low note under it.
            Ui::MenuOpen => mix(
                [
                    band(0.0, 650.0, 0.7, 0.09, 0.035, 0.05),
                    crackle(0.015, 8, 3000.0, 1.5, 0.018, 0.005, 0.09),
                ],
                [bell(0.03, 392.0, 0.035, 0.10)],
            ),
            // Shutting: a shorter rustle and the soft thump of the cover.
            Ui::MenuClose => vec![
                band(0.0, 650.0, 0.7, 0.07, 0.02, 0.04),
                thump(0.045, 170.0, 95.0, 0.10, 0.03),
            ],
            // A page: a paper swish, rising and falling.
            Ui::PageTurn => vec![
                band(0.0, 2600.0, 0.6, 0.07, 0.05, 0.06),
                crackle(0.0, 14, 4500.0, 1.5, 0.03, 0.005, 0.15),
            ],
            // Scrolling the hotbar: a small wooden tick, with the faintest ring.
            Ui::HotbarSwitch => vec![
                band(0.0, 2200.0, 4.0, 0.06, 0.0005, 0.01),
                Ping {
                    at: 0.0,
                    hz: 1568.0,
                    gain: 0.02,
                    decay: 0.03,
                },
            ],
            // A slot: a wooden tap.
            Ui::SlotClick => vec![
                band(0.0, 1800.0, 3.0, 0.09, 0.0005, 0.012),
                thump(0.0, 420.0, 260.0, 0.05, 0.015),
            ],
            // Into the bag: a little pop and a three-note rise. A chain climbs by whole tones (`pickup_chime`).
            Ui::ItemPickup => pickup_chime(1.0),
            Ui::ItemPickupRise1 => pickup_chime(1.1225),
            Ui::ItemPickupRise2 => pickup_chime(1.2599),
            Ui::ItemPickupRise3 => pickup_chime(std::f32::consts::SQRT_2),
            // Out of the bag: a toss and a soft landing.
            Ui::ItemDrop => vec![
                band(0.0, 700.0, 0.8, 0.07, 0.02, 0.04),
                thump(0.06, 150.0, 80.0, 0.10, 0.04),
            ],
            Ui::ChatOpen => mix(
                [band(0.0, 2800.0, 4.0, 0.04, 0.0005, 0.008)],
                [bell(0.0, 1318.0, 0.04, 0.05)],
            ),
            Ui::CommandOk => mix(
                [],
                [bell(0.0, 659.0, 0.11, 0.08), bell(0.08, 988.0, 0.11, 0.11)],
            ),
            // Refused: two dull knocks, falling. No buzz.
            Ui::CommandError => vec![
                thump(0.0, 230.0, 160.0, 0.15, 0.05),
                thump(0.09, 190.0, 120.0, 0.13, 0.06),
                band(0.0, 600.0, 1.0, 0.04, 0.001, 0.02),
            ],
            Ui::LevelUp => {
                // C5, E5, G5, then C6 ringing out.
                let notes = [523.25, 659.26, 783.99, 1046.5];
                let mut parts: Vec<Part> = Vec::new();
                for (k, &hz) in notes.iter().enumerate() {
                    parts.extend(bell(
                        k as f32 * 0.09,
                        hz,
                        0.12,
                        if k == 3 { 0.3 } else { 0.12 },
                    ));
                }
                parts.push(band(0.27, 6000.0, 0.8, 0.02, 0.05, 0.12));
                parts
            }
            Ui::CollectionTier => {
                // A longer rise than a level up: three soft notes, then an octave bell.
                let mut parts: Vec<Part> = Vec::new();
                for (k, &hz) in [523.25, 659.26, 783.99].iter().enumerate() {
                    parts.extend(bell(k as f32 * 0.1, hz, 0.10, 0.2));
                }
                parts.extend(bell(0.3, 1046.5, 0.12, 0.3));
                parts.extend(bell(0.3, 2093.0, 0.025, 0.15));
                parts
            }
            // Armour on: plates knocking (narrow bands ring like metal), a buckle click, a strap rustle.
            Ui::Equip => vec![
                crackle(0.0, 4, 3600.0, 30.0, 0.06, 0.04, 0.04),
                band(0.0, 2500.0, 3.0, 0.07, 0.0005, 0.01),
                thump(0.0, 210.0, 150.0, 0.08, 0.03),
                band(0.01, 900.0, 0.7, 0.04, 0.02, 0.05),
            ],
            // Armour off: the strap first, then a lighter knock.
            Ui::Unequip => vec![
                band(0.0, 900.0, 0.7, 0.04, 0.02, 0.05),
                crackle(0.04, 3, 3000.0, 30.0, 0.04, 0.03, 0.04),
                thump(0.05, 180.0, 130.0, 0.06, 0.03),
            ],
            // A hammer on an anvil: the strike, the steel's inharmonic rings, and a few sharp bits of scale flying.
            Ui::AnvilUse => mix(
                [
                    thump(0.0, 260.0, 170.0, 0.14, 0.03),
                    band(0.0, 3400.0, 4.0, 0.10, 0.0005, 0.008),
                    crackle(0.005, 5, 4200.0, 30.0, 0.035, 0.05, 0.06),
                    Ping {
                        at: 0.0,
                        hz: 980.0,
                        gain: 0.07,
                        decay: 0.28,
                    },
                    Ping {
                        at: 0.0,
                        hz: 2650.0,
                        gain: 0.04,
                        decay: 0.18,
                    },
                    Ping {
                        at: 0.0,
                        hz: 4310.0,
                        gain: 0.02,
                        decay: 0.10,
                    },
                ],
                [],
            ),
            // A shimmer: five small bells rising on a pentatonic run, over a soft bright swell of air.
            Ui::EnchantApply => {
                let mut parts = vec![band(0.0, 5500.0, 0.8, 0.03, 0.15, 0.15)];
                for (k, &hz) in [1046.5, 1318.5, 1568.0, 1760.0, 2093.0].iter().enumerate() {
                    parts.extend(bell(0.05 + k as f32 * 0.06, hz, 0.05, 0.16));
                }
                parts
            }
            // A table: a hollow wooden knock and a light rustle of the things on it.
            Ui::TableOpen => vec![
                thump(0.0, 190.0, 120.0, 0.12, 0.05),
                band(0.0, 280.0, 5.0, 0.10, 0.001, 0.05),
                band(0.0, 1500.0, 2.0, 0.04, 0.0005, 0.008),
                crackle(0.03, 8, 3500.0, 1.5, 0.02, 0.005, 0.10),
            ],
            // Arclight Cleave: air torn by the blade, and sparks snapping through it (sharp narrow clicks and a fast
            // buzz of tiny pulses).
            Ui::ArcCleave => vec![
                band(0.0, 900.0, 0.8, 0.09, 0.04, 0.06),
                band(0.03, 2200.0, 1.0, 0.05, 0.03, 0.05),
                crackle(0.02, 40, 3200.0, 12.0, 0.04, 0.004, 0.25),
                Pulses {
                    at: 0.04,
                    hz: 2400.0,
                    gain: 0.025,
                    decay: 0.002,
                    count: 20,
                    rate: 90.0,
                    tail: 0.3,
                },
            ],
            // Frostfall: a heavy cold burst, then ice shards tinkling apart.
            Ui::Frostfall => vec![
                thump(0.0, 200.0, 90.0, 0.18, 0.06),
                band(0.0, 4800.0, 2.0, 0.09, 0.0005, 0.01),
                crackle(0.01, 35, 5200.0, 14.0, 0.04, 0.015, 0.35),
                Ping {
                    at: 0.01,
                    hz: 3100.0,
                    gain: 0.035,
                    decay: 0.12,
                },
                Ping {
                    at: 0.04,
                    hz: 4420.0,
                    gain: 0.025,
                    decay: 0.09,
                },
            ],
            // Wildstep: a rush of wind that builds, then the slash.
            Ui::Wildstep => vec![
                band(0.0, 600.0, 0.7, 0.10, 0.09, 0.10),
                band(0.02, 1500.0, 0.9, 0.05, 0.08, 0.08),
                band(0.13, 3000.0, 1.5, 0.08, 0.008, 0.03),
                thump(0.13, 240.0, 150.0, 0.06, 0.03),
            ],
            // The Hemwheel: a short breath of air rising, and a faint wooden tick as it settles.
            Ui::WheelOpen => vec![
                band(0.0, 900.0, 0.7, 0.06, 0.06, 0.07),
                band(0.03, 2200.0, 0.9, 0.025, 0.05, 0.05),
                band(0.10, 2400.0, 4.0, 0.03, 0.0005, 0.01),
            ],
            // The hum: a low warble swelling under a soft air band.
            Ui::ThinwayHum => vec![
                Warble {
                    at: 0.0,
                    from: 98.0,
                    to: 110.0,
                    glide: 0.6,
                    rate: 5.0,
                    wobble: 0.02,
                    gain: 0.10,
                    rise: 0.35,
                    decay: 0.18,
                },
                band(0.05, 500.0, 0.8, 0.04, 0.4, 0.15),
            ],
            // The ring joining: the hum climbs an octave as crackling sparks gather.
            Ui::ThinwayRise => vec![
                Warble {
                    at: 0.0,
                    from: 110.0,
                    to: 220.0,
                    glide: 0.4,
                    rate: 7.0,
                    wobble: 0.025,
                    gain: 0.09,
                    rise: 0.25,
                    decay: 0.08,
                },
                crackle(0.0, 24, 3800.0, 10.0, 0.025, 0.004, 0.4),
            ],
            // The tear: a soft pop, a bloom of air, and two bells a fifth apart ringing out.
            Ui::ThinwaySnap => mix(
                [
                    thump(0.0, 320.0, 140.0, 0.14, 0.04),
                    band(0.0, 1800.0, 0.6, 0.08, 0.01, 0.25),
                    crackle(0.0, 30, 4400.0, 12.0, 0.035, 0.008, 0.3),
                ],
                [
                    bell(0.02, 523.25, 0.08, 0.5),
                    bell(0.02, 783.99, 0.06, 0.45),
                ],
            ),
            // Closing: the hum falling away under a breath.
            Ui::ThinwayClose => vec![
                Warble {
                    at: 0.0,
                    from: 196.0,
                    to: 82.0,
                    glide: 0.4,
                    rate: 6.0,
                    wobble: 0.02,
                    gain: 0.07,
                    rise: 0.02,
                    decay: 0.12,
                },
                band(0.0, 700.0, 0.7, 0.05, 0.03, 0.12),
            ],
            // Through: a rush of air swelling, and a high bell over it.
            Ui::ThinwayEnter => mix(
                [
                    band(0.0, 800.0, 0.6, 0.10, 0.2, 0.15),
                    band(0.05, 2600.0, 0.8, 0.05, 0.18, 0.12),
                ],
                [bell(0.2, 1046.5, 0.07, 0.4)],
            ),
            // A fizzle: a short soft hiss with a few dying sparks.
            Ui::Fizzle => vec![
                band(0.0, 2500.0, 1.0, 0.05, 0.005, 0.05),
                crackle(0.01, 6, 4000.0, 6.0, 0.02, 0.006, 0.12),
                thump(0.0, 180.0, 110.0, 0.04, 0.03),
            ],
            // Lying down: a long cloth swish, the soft weight of the body, the mattress settling.
            Ui::BedLieDown => vec![
                band(0.0, 900.0, 0.6, 0.06, 0.12, 0.10),
                thump(0.18, 110.0, 60.0, 0.10, 0.06),
                band(0.18, 260.0, 0.7, 0.07, 0.01, 0.08),
                crackle(0.05, 10, 2500.0, 1.2, 0.015, 0.006, 0.3),
            ],
            // Waking: the covers thrown back, quick and bright.
            Ui::BedWake => vec![
                band(0.0, 1200.0, 0.6, 0.07, 0.04, 0.07),
                band(0.05, 2400.0, 0.7, 0.03, 0.03, 0.05),
                thump(0.12, 130.0, 80.0, 0.05, 0.04),
            ],
            // A chest lid lifting: hinges creaking up through two pitches, a hollow knock as it comes off the latch.
            Ui::ChestOpen => vec![
                thump(0.0, 190.0, 130.0, 0.08, 0.04),
                band(0.02, 420.0, 6.0, 0.06, 0.08, 0.22),
                band(0.10, 640.0, 7.0, 0.05, 0.08, 0.20),
                crackle(0.04, 6, 2600.0, 9.0, 0.015, 0.004, 0.20),
            ],
            // A lid landing: the wood's thud, a short settle, and the clasp clicking over.
            Ui::ChestClose => vec![
                thump(0.0, 170.0, 70.0, 0.20, 0.08),
                band(0.0, 340.0, 3.0, 0.09, 0.001, 0.07),
                Ping {
                    at: 0.07,
                    hz: 2300.0,
                    gain: 0.04,
                    decay: 0.05,
                },
                band(0.07, 3200.0, 2.0, 0.03, 0.0005, 0.01),
            ],
            // A fire popping: dry crackles at random-feeling gaps over a soft low knock.
            Ui::FurnaceCrackle => vec![
                crackle(0.0, 7, 3600.0, 14.0, 0.05, 0.002, 0.16),
                thump(0.02, 110.0, 70.0, 0.04, 0.05),
                band(0.0, 1800.0, 1.0, 0.015, 0.002, 0.08),
            ],
            // A button: a dull knock with a trace of air, no note, so a run of clicks never nags.
            Ui::ButtonClick => vec![
                band(0.0, 1500.0, 2.5, 0.08, 0.0005, 0.016),
                thump(0.0, 320.0, 190.0, 0.06, 0.02),
            ],
            // A door opening: the latch's click, then two hinge creaks gliding up, a soft knock as the leaf frees.
            Ui::DoorOpen => vec![
                band(0.0, 2600.0, 3.0, 0.05, 0.0005, 0.012),
                thump(0.02, 210.0, 120.0, 0.07, 0.05),
                band(0.05, 380.0, 7.0, 0.05, 0.10, 0.20),
                band(0.16, 560.0, 8.0, 0.04, 0.08, 0.18),
                crackle(0.06, 5, 2200.0, 9.0, 0.012, 0.004, 0.22),
            ],
            // A door closing: the leaf meets the frame with a dull thud, the latch drops over it.
            Ui::DoorClose => vec![
                thump(0.0, 180.0, 70.0, 0.20, 0.09),
                band(0.0, 320.0, 2.5, 0.09, 0.001, 0.07),
                band(0.0, 480.0, 7.0, 0.03, 0.04, 0.12),
                band(0.075, 3000.0, 3.0, 0.045, 0.0005, 0.01),
            ],
            // A trapdoor lifting: a quick creak and a light hollow knock.
            Ui::TrapOpen => vec![
                band(0.0, 520.0, 8.0, 0.045, 0.04, 0.12),
                thump(0.05, 260.0, 150.0, 0.08, 0.05),
                band(0.05, 1400.0, 3.0, 0.04, 0.001, 0.03),
            ],
            // A trapdoor falling shut: a flat clap of wood and the hinge settling.
            Ui::TrapClose => vec![
                band(0.0, 1100.0, 1.6, 0.14, 0.0005, 0.035),
                thump(0.0, 240.0, 110.0, 0.16, 0.06),
                band(0.03, 600.0, 8.0, 0.02, 0.01, 0.08),
            ],
            // A bottle bursting: a glassy snap, a soft pop of released air, and shards pattering down.
            Ui::BottleShatter => vec![
                band(0.0, 4200.0, 2.0, 0.13, 0.0005, 0.03),
                thump(0.0, 300.0, 130.0, 0.09, 0.04),
                crackle(0.02, 14, 5400.0, 10.0, 0.04, 0.006, 0.28),
                Ping {
                    at: 0.0,
                    hz: 3100.0,
                    gain: 0.025,
                    decay: 0.08,
                },
            ],
            // A brush dab: a short, soft, mid band with a little bristle texture.
            Ui::BannerPaint => vec![
                band(0.0, 1800.0, 0.8, 0.07, 0.01, 0.035),
                crackle(0.0, 5, 3800.0, 3.0, 0.02, 0.005, 0.05),
            ],
            // A whisk across cloth, then the banner flapping once.
            Ui::BannerClear => vec![
                band(0.0, 2200.0, 0.6, 0.06, 0.05, 0.07),
                band(0.12, 600.0, 0.9, 0.08, 0.006, 0.04),
                thump(0.12, 120.0, 70.0, 0.05, 0.03),
            ],
            // Dry powder falling: fine, dense, soft grains and a hush, with one faint high glint.
            Ui::BoneMeal => mix(
                [
                    crackle(0.0, 30, 4200.0, 2.5, 0.03, 0.004, 0.3),
                    band(0.0, 3200.0, 0.6, 0.03, 0.04, 0.12),
                ],
                [bell(0.12, 2637.0, 0.025, 0.12)],
            ),
            // A plant springing up: a soft round pop, then a leafy rustle rising in pitch.
            Ui::Sprout => vec![
                thump(0.0, 260.0, 520.0, 0.06, 0.03),
                band(0.02, 1600.0, 1.2, 0.05, 0.06, 0.06),
                band(0.08, 3000.0, 1.0, 0.04, 0.05, 0.06),
                crackle(0.03, 8, 5200.0, 2.5, 0.02, 0.004, 0.18),
            ],
            // Pages riffling shut, a leather cover pressed flat, and a low chime as the enchant takes.
            Ui::BookBind => mix(
                [
                    crackle(0.0, 14, 2600.0, 1.5, 0.04, 0.006, 0.22),
                    thump(0.24, 140.0, 80.0, 0.12, 0.04),
                    band(0.24, 500.0, 1.0, 0.06, 0.003, 0.04),
                ],
                [bell(0.30, 587.0, 0.06, 0.35), bell(0.38, 880.0, 0.05, 0.45)],
            ),
            // A feather drawn quick through the fingers, a few turns of thread, and a tap of the shaft on the bench.
            Ui::Fletch => vec![
                band(0.0, 4400.0, 0.6, 0.05, 0.03, 0.05),
                Pulses {
                    at: 0.1,
                    hz: 1900.0,
                    gain: 0.025,
                    decay: 0.008,
                    count: 4,
                    rate: 22.0,
                    tail: 0.6,
                },
                band(0.3, 1500.0, 3.0, 0.08, 0.0005, 0.02),
                thump(0.3, 400.0, 260.0, 0.04, 0.015),
            ],
            // Luck: a shimmer of tiny bells, a fast pentatonic run up, and a bright note ringing out.
            Ui::LuckyFind => {
                let mut parts = vec![crackle(0.0, 12, 7000.0, 4.0, 0.025, 0.01, 0.25)];
                for (k, &hz) in [1046.5, 1174.7, 1318.5, 1568.0, 1760.0].iter().enumerate() {
                    parts.extend(bell(k as f32 * 0.05, hz, 0.06, 0.1));
                }
                parts.extend(bell(0.27, 2093.0, 0.07, 0.5));
                parts.extend(bell(0.27, 2637.0, 0.03, 0.4));
                parts
            }
            // An orb: one small high bell with a glassy overtone, and a breath of air.
            Ui::XpOrb => mix(
                [band(0.0, 6000.0, 1.0, 0.012, 0.002, 0.03)],
                [
                    bell(0.0, 2349.0, 0.045, 0.07),
                    bell(0.008, 3520.0, 0.02, 0.05),
                ],
            ),
            // An XP level: a quick rising major run into a held chord, over a warm swell.
            Ui::XpLevelUp => {
                let mut parts = vec![band(0.0, 3000.0, 0.7, 0.04, 0.10, 0.35)];
                for (k, &hz) in [784.0, 988.0, 1175.0, 1568.0].iter().enumerate() {
                    parts.extend(bell(k as f32 * 0.07, hz, 0.07, 0.20));
                }
                for &hz in &[1568.0, 1976.0, 2349.0] {
                    parts.extend(bell(0.30, hz, 0.05, 0.55));
                }
                parts
            }
            // Hurt: a body blow, low and short, with a dull crack.
            Ui::Hurt => vec![
                thump(0.0, 170.0, 70.0, 0.33, 0.07),
                band(0.0, 500.0, 0.9, 0.13, 0.002, 0.04),
                band(0.0, 2000.0, 1.0, 0.04, 0.001, 0.01),
            ],
        }
    }
}

/// Plain parts followed by bells, in one list.
/// The pickup pop and three-note rise, every pitch scaled by `k` (1 is the base chime).
fn pickup_chime(k: f32) -> Vec<Part> {
    mix(
        [thump(0.0, 260.0 * k, 520.0 * k, 0.05, 0.025)],
        [
            bell(0.0, 880.0 * k, 0.09, 0.08),
            bell(0.055, 1175.0 * k, 0.09, 0.10),
            bell(0.11, 1568.0 * k, 0.07, 0.14),
        ],
    )
}

fn mix<const A: usize, const B: usize>(parts: [Part; A], bells: [[Part; 2]; B]) -> Vec<Part> {
    parts
        .into_iter()
        .chain(bells.into_iter().flatten())
        .collect()
}

/// A band of noise (see `synth::Part::Band`).
const fn band(at: f32, hz: f32, q: f32, gain: f32, rise: f32, decay: f32) -> Part {
    Band {
        at,
        hz,
        q,
        gain,
        rise,
        decay,
    }
}

/// A pitch-drop thump (see `synth::Part::Thump`).
const fn thump(at: f32, from: f32, to: f32, gain: f32, decay: f32) -> Part {
    Thump {
        at,
        from,
        to,
        gain,
        decay,
    }
}

/// Sharp clicks spread over a window (see `synth::Part::Crackle`).
const fn crackle(at: f32, count: u32, hz: f32, q: f32, gain: f32, decay: f32, window: f32) -> Part {
    Crackle {
        at,
        count,
        hz,
        q,
        gain,
        decay,
        window,
    }
}

/// A small bell: the note, and a quiet partial at 2.76 times it (a bar's second mode) that dies faster, so it rings
/// soft and wooden rather than as a bare sine.
fn bell(at: f32, hz: f32, gain: f32, decay: f32) -> [Part; 2] {
    [
        Ping {
            at,
            hz,
            gain,
            decay,
        },
        Ping {
            at,
            hz: hz * 2.76,
            gain: gain * 0.18,
            decay: decay * 0.4,
        },
    ]
}
