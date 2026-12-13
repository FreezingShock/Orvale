//! Talismans: small charms that add stats while you carry them. They are their own kind of item (`Layer::Talisman`),
//! apart from the four Equipment slots (Necklace, Cloak, Belt, Gloves), which stay worn gear.
//!
//! The rules (Nate, 11 Dec 2026):
//! - A talisman counts while it is in the Talismans bag, anywhere in the Pack's bag, or in the hand (the hand is a
//!   bag slot, so the bag covers it).
//! - Talismans come in families. Only the best rank of a family counts, and the same talisman twice counts once.
//! - The Talismans bag has no slots: it holds up to `capacity` talismans and keeps them sorted, rarest first.
//!   It starts at `START_CAPACITY`; later upgrades add `UPGRADE_STEP` at a time.
//!
//! Each talisman's item (name, recipe, rank as its tier) is in `data::ITEMS`; this table adds what only a talisman
//! has: its family, rarity, stats, model and a line of lore. A test checks the two tables match.

use super::inventory::Stack;
use super::item::{Gear, Layer};
use super::profile::Profile;
use super::rarity::Rarity;
use crate::stats::Stat;

/// How many talismans the bag holds at the start.
pub const START_CAPACITY: usize = 12;
/// How many more each later bag upgrade adds.
pub const UPGRADE_STEP: usize = 3;

/// How many talismans the bag holds at an Enchanting level: `START_CAPACITY`, and `UPGRADE_STEP` more at every tenth
/// level (22 at level 30, 27 at level 50).
pub fn room_for(enchanting_level: u32) -> usize {
    START_CAPACITY + UPGRADE_STEP * (enchanting_level / 10) as usize
}

/// A skill a Crest stands for, with its glyph and colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrestOf {
    Combat,
    Mining,
    Foraging,
    Farming,
    Fishing,
    General,
}

impl CrestOf {
    /// The skill's glyph in Nate's icon font (`glyphs.rs`).
    pub const fn glyph(self) -> &'static str {
        match self {
            CrestOf::Combat => "E050",
            CrestOf::Farming => "E051",
            CrestOf::Fishing => "E052",
            CrestOf::Mining => "E053",
            CrestOf::Foraging => "E054",
            CrestOf::General => "E05A",
        }
    }

    /// The shield's field colour, from the chat palette the skill's stats use.
    pub fn colour(self) -> crate::theme::Rgb {
        use crate::chat_palette::Chat;
        match self {
            CrestOf::Combat => Chat::Red,
            CrestOf::Mining => Chat::Gold,
            CrestOf::Foraging => Chat::DarkGreen,
            CrestOf::Farming => Chat::Yellow,
            CrestOf::Fishing => Chat::DarkAqua,
            CrestOf::General => Chat::Gray,
        }
        .rgb()
    }
}

/// Which model a talisman is drawn with (`talisman_forge`). The rank picks the detail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    Hearth,
    Cairn,
    Fang,
    /// A pair of antlers on a cord.
    Antler,
    /// A fox's brush with a white tip.
    Tail,
    Geode,
    Pick,
    Acorn,
    Sheaf,
    Bobber,
    Pearl,
    Feather,
    Die,
    Eye,
    Sandglass,
    Seedling,
    Spyglass,
    Shard,
    Compass,
    Bell,
    Horn,
    Skep,
    Cone,
    Hammer,
    Lure,
    /// A round stone with an attribute's glyph inlaid in that attribute's colour.
    Sigil(Stat),
    /// A shield in a skill's colour with its glyph.
    Crest(CrestOf),
}

/// What only a talisman has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Talisman {
    pub key: &'static str,
    /// Talismans of one family share a key here; only the best rank counts.
    pub family: &'static str,
    /// 1 is the first rank. Higher ranks of a family replace lower ones.
    pub rank: u8,
    pub rarity: Rarity,
    pub stats: &'static [(Stat, f32)],
    pub model: Model,
    /// One line for the tooltip.
    pub lore: &'static str,
}

const fn t(
    key: &'static str,
    family: &'static str,
    rank: u8,
    rarity: Rarity,
    stats: &'static [(Stat, f32)],
    model: Model,
    lore: &'static str,
) -> Talisman {
    Talisman {
        key,
        family,
        rank,
        rarity,
        stats,
        model,
        lore,
    }
}

use Rarity::{Common, Epic, Legendary, Rare, Uncommon};
use Stat::*;

/// Every talisman, grouped by family, lowest rank first.
pub const ALL: &[Talisman] = &[
    // Hearth: health and its slow return.
    t(
        "orvale:ember_shard",
        "hearth",
        1,
        Common,
        &[(Health, 10.0)],
        Model::Hearth,
        "Still warm from a hearth long cold.",
    ),
    t(
        "orvale:hearth_lantern",
        "hearth",
        2,
        Rare,
        &[(Health, 25.0), (Regeneration, 2.0)],
        Model::Hearth,
        "A caged ember that never quite goes out.",
    ),
    t(
        "orvale:undying_hearth",
        "hearth",
        3,
        Legendary,
        &[(Health, 50.0), (Regeneration, 5.0)],
        Model::Hearth,
        "Its flame has outlived three villages.",
    ),
    // Hearth Mark: handed over by Hearth Level, grows with it (`gameplay/hearth.rs`). Not crafted.
    t(
        "orvale:hearth_mark_1",
        "mark",
        1,
        Common,
        &[(Health, 5.0)],
        Model::Hearth,
        "A thin ring of warm light. It brightens as you do.",
    ),
    t(
        "orvale:hearth_mark_2",
        "mark",
        2,
        Uncommon,
        &[(Health, 10.0)],
        Model::Hearth,
        "The ring has closed. It keeps the days you have lived.",
    ),
    t(
        "orvale:hearth_mark_3",
        "mark",
        3,
        Rare,
        &[(Health, 20.0), (Defense, 3.0)],
        Model::Hearth,
        "A steady glow. The village leans toward it.",
    ),
    t(
        "orvale:hearth_mark_4",
        "mark",
        4,
        Epic,
        &[(Health, 35.0), (Defense, 6.0)],
        Model::Hearth,
        "It burns like a lantern in a hand that has walked far.",
    ),
    t(
        "orvale:hearth_mark_5",
        "mark",
        5,
        Legendary,
        &[(Health, 50.0), (Defense, 10.0), (MagicFind, 5.0)],
        Model::Hearth,
        "The whole of Orvale is in its light.",
    ),
    // Cairn: the stacked stones of the Orvale mark.
    t(
        "orvale:pebble_cairn",
        "cairn",
        1,
        Common,
        &[(Defense, 5.0), (FallGuard, 5.0)],
        Model::Cairn,
        "Three stones, set by a careful hand.",
    ),
    t(
        "orvale:cairn_totem",
        "cairn",
        2,
        Rare,
        &[(Defense, 12.0), (FallGuard, 10.0)],
        Model::Cairn,
        "Moss holds it together better than mortar.",
    ),
    t(
        "orvale:ward_cairn",
        "cairn",
        3,
        Epic,
        &[(Defense, 20.0), (Health, 10.0), (FallGuard, 15.0)],
        Model::Cairn,
        "A ward runs round the middle stone.",
    ),
    // Fang: strength and harder hits.
    t(
        "orvale:wolf_fang",
        "fang",
        1,
        Uncommon,
        &[(Strength, 5.0), (WisdomCombat, 2.0)],
        Model::Fang,
        "Taken fairly, kept proudly.",
    ),
    t(
        "orvale:fang_necklace",
        "fang",
        2,
        Rare,
        &[(Strength, 10.0), (CritDamage, 5.0), (WisdomCombat, 4.0)],
        Model::Fang,
        "Three fangs, three stories.",
    ),
    t(
        "orvale:moon_fang",
        "fang",
        3,
        Legendary,
        &[(Strength, 20.0), (CritDamage, 10.0), (WisdomCombat, 8.0)],
        Model::Fang,
        "It hums when the moon is full.",
    ),
    // Geode: more from every ore.
    t(
        "orvale:cracked_geode",
        "geode",
        1,
        Uncommon,
        &[(MiningFortune, 10.0), (WisdomMining, 2.0)],
        Model::Geode,
        "Split open, and full of promise.",
    ),
    t(
        "orvale:banded_geode",
        "geode",
        2,
        Rare,
        &[(MiningFortune, 20.0), (WisdomMining, 4.0)],
        Model::Geode,
        "Bound in silver so it keeps its shape.",
    ),
    t(
        "orvale:heart_geode",
        "geode",
        3,
        Epic,
        &[(MiningFortune, 35.0), (WisdomMining, 8.0)],
        Model::Geode,
        "Something at its core still beats.",
    ),
    // Delver's Pick: faster mining.
    t(
        "orvale:copper_pick_charm",
        "pick",
        1,
        Common,
        &[(MiningSpeed, 5.0)],
        Model::Pick,
        "Too small to dig, just right to remind.",
    ),
    t(
        "orvale:silver_pick_charm",
        "pick",
        2,
        Uncommon,
        &[(MiningSpeed, 12.0)],
        Model::Pick,
        "A tiny amber set in its haft.",
    ),
    t(
        "orvale:delvers_pick",
        "pick",
        3,
        Rare,
        &[(MiningSpeed, 20.0), (BreakingPower, 5.0)],
        Model::Pick,
        "Worn by those who went deepest.",
    ),
    // Acorn: the forest gives more.
    t(
        "orvale:acorn_charm",
        "acorn",
        1,
        Common,
        &[(ForagingFortune, 5.0), (WisdomForaging, 2.0)],
        Model::Acorn,
        "Every oak starts somewhere.",
    ),
    t(
        "orvale:oakleaf_acorn",
        "acorn",
        2,
        Uncommon,
        &[
            (ForagingFortune, 10.0),
            (ChopPower, 5.0),
            (WisdomForaging, 4.0),
        ],
        Model::Acorn,
        "The leaf never browns.",
    ),
    t(
        "orvale:elder_seed",
        "acorn",
        3,
        Epic,
        &[
            (ForagingFortune, 25.0),
            (ChopPower, 10.0),
            (WisdomForaging, 8.0),
        ],
        Model::Acorn,
        "Planted, it would grow a giant.",
    ),
    // Sheaf: the harvest gives more.
    t(
        "orvale:twine_sheaf",
        "sheaf",
        1,
        Common,
        &[(FarmingFortune, 5.0), (WisdomFarming, 2.0)],
        Model::Sheaf,
        "The first stalks of the year, kept.",
    ),
    t(
        "orvale:harvest_sheaf",
        "sheaf",
        2,
        Uncommon,
        &[(FarmingFortune, 12.0), (WisdomFarming, 4.0)],
        Model::Sheaf,
        "Tied with the festival ribbon.",
    ),
    t(
        "orvale:golden_sheaf",
        "sheaf",
        3,
        Epic,
        &[(FarmingFortune, 30.0), (WisdomFarming, 8.0)],
        Model::Sheaf,
        "Every grain of it is gilded.",
    ),
    // Bobber: faster bites.
    t(
        "orvale:cork_bobber",
        "bobber",
        1,
        Common,
        &[(FishingSpeed, 5.0), (WisdomFishing, 2.0)],
        Model::Bobber,
        "Bobs politely until something bites.",
    ),
    t(
        "orvale:gilded_bobber",
        "bobber",
        2,
        Rare,
        &[(FishingSpeed, 12.0), (WisdomFishing, 4.0)],
        Model::Bobber,
        "The fish come to look at it.",
    ),
    // Pearl: cleaner catches.
    t(
        "orvale:tidal_pearl",
        "pearl",
        1,
        Rare,
        &[
            (FishingSpeed, 5.0),
            (PerfectChance, 3.0),
            (Respiration, 15.0),
        ],
        Model::Pearl,
        "It rolls toward the sea.",
    ),
    t(
        "orvale:dusk_pearl",
        "pearl",
        2,
        Epic,
        &[
            (FishingSpeed, 10.0),
            (PerfectChance, 6.0),
            (Respiration, 30.0),
            (PressureResist, 10.0),
        ],
        Model::Pearl,
        "Pink as the last of the sunset.",
    ),
    // Feather: quicker feet.
    t(
        "orvale:swift_feather",
        "feather",
        1,
        Uncommon,
        &[(Speed, 3.0), (FallGuard, 6.0)],
        Model::Feather,
        "Light enough to lift your step.",
    ),
    t(
        "orvale:wind_plume",
        "feather",
        2,
        Rare,
        &[(Speed, 6.0), (FallGuard, 12.0)],
        Model::Feather,
        "Smells of high places.",
    ),
    t(
        "orvale:gale_wing",
        "feather",
        3,
        Legendary,
        &[(Speed, 12.0), (FallGuard, 20.0)],
        Model::Feather,
        "Three plumes that never stop moving.",
    ),
    // Lucky Die: crits.
    t(
        "orvale:lucky_die",
        "die",
        1,
        Uncommon,
        &[(CritChance, 3.0), (MagicFind, 4.0)],
        Model::Die,
        "It always lands on five.",
    ),
    t(
        "orvale:gilded_die",
        "die",
        2,
        Epic,
        &[(CritChance, 8.0), (MagicFind, 10.0)],
        Model::Die,
        "Its pips glow when it means it.",
    ),
    // Seer's Eye: a deeper well of mana.
    t(
        "orvale:seers_eye",
        "eye",
        1,
        Rare,
        &[(Intelligence, 15.0), (WisdomEnchanting, 4.0)],
        Model::Eye,
        "It watches what you read.",
    ),
    t(
        "orvale:starlit_eye",
        "eye",
        2,
        Epic,
        &[(Intelligence, 30.0), (WisdomEnchanting, 8.0)],
        Model::Eye,
        "Stars turn slowly round it.",
    ),
    // Sandglass: more experience.
    t(
        "orvale:sandglass",
        "sandglass",
        1,
        Rare,
        &[(XpGain, 3.0), (Regeneration, 1.0)],
        Model::Sandglass,
        "Time spent well runs slower.",
    ),
    t(
        "orvale:gilded_sandglass",
        "sandglass",
        2,
        Legendary,
        &[(XpGain, 8.0), (Regeneration, 3.0)],
        Model::Sandglass,
        "Its sand glows as it falls.",
    ),
    // Seedling: the oldest charm; every tenth chop plants a sapling.
    t(
        "orvale:seedling_charm",
        "seedling",
        1,
        Common,
        &[(ForagingFortune, 2.0), (ChopPower, 2.0)],
        Model::Seedling,
        "Every tenth chop, a sapling.",
    ),
    // Spyglass: reach.
    t(
        "orvale:brass_spyglass",
        "spyglass",
        1,
        Uncommon,
        &[(Reach, 0.5), (MagicFind, 3.0)],
        Model::Spyglass,
        "Things look closer than they are.",
    ),
    t(
        "orvale:gilded_spyglass",
        "spyglass",
        2,
        Epic,
        &[(Reach, 1.0), (MagicFind, 6.0)],
        Model::Spyglass,
        "Closer still.",
    ),
    // Blade Shard: heavier crits, faster swings.
    t(
        "orvale:blade_shard",
        "shard",
        1,
        Uncommon,
        &[(CritDamage, 5.0)],
        Model::Shard,
        "The best part of a broken sword.",
    ),
    t(
        "orvale:azure_shard",
        "shard",
        2,
        Rare,
        &[(CritDamage, 12.0), (AttackSpeed, 3.0)],
        Model::Shard,
        "Its edge glows blue in the dark.",
    ),
    // Compass: never lost; quicker feet and better finds.
    t(
        "orvale:brass_compass",
        "compass",
        1,
        Uncommon,
        &[(Speed, 2.0), (MagicFind, 3.0)],
        Model::Compass,
        "It points somewhere worth going.",
    ),
    t(
        "orvale:explorers_compass",
        "compass",
        2,
        Rare,
        &[(Speed, 4.0), (MagicFind, 6.0)],
        Model::Compass,
        "The needle wanders toward treasure.",
    ),
    t(
        "orvale:star_compass",
        "compass",
        3,
        Epic,
        &[(Speed, 6.0), (MagicFind, 10.0), (Reach, 0.5)],
        Model::Compass,
        "Its needle has never once been wrong.",
    ),
    // Bell: a ward that turns hits aside.
    t(
        "orvale:copper_bell",
        "bell",
        1,
        Uncommon,
        &[(Ward, 2.0)],
        Model::Bell,
        "One clear note, and the worst of it passes.",
    ),
    t(
        "orvale:silver_bell",
        "bell",
        2,
        Rare,
        &[(Ward, 4.0), (Defense, 4.0)],
        Model::Bell,
        "Heard from three valleys away.",
    ),
    t(
        "orvale:dusk_bell",
        "bell",
        3,
        Epic,
        &[(Ward, 7.0), (Defense, 8.0), (Health, 10.0)],
        Model::Bell,
        "It rings only when something is near.",
    ),
    // Horn: a call to arms; harder, faster fights.
    t(
        "orvale:bone_horn",
        "horn",
        1,
        Uncommon,
        &[(Strength, 3.0), (WisdomCombat, 2.0)],
        Model::Horn,
        "Cut from a stag's antler, it carries.",
    ),
    t(
        "orvale:silver_horn",
        "horn",
        2,
        Rare,
        &[(Strength, 6.0), (AttackSpeed, 2.0), (WisdomCombat, 4.0)],
        Model::Horn,
        "The valley answers back.",
    ),
    t(
        "orvale:war_horn",
        "horn",
        3,
        Epic,
        &[
            (Strength, 10.0),
            (AttackSpeed, 4.0),
            (CritDamage, 8.0),
            (WisdomCombat, 8.0),
        ],
        Model::Horn,
        "One blast and every banner turns.",
    ),
    // Skep: a hive that pays out in the field.
    t(
        "orvale:straw_skep",
        "skep",
        1,
        Uncommon,
        &[(FarmingFortune, 6.0), (WisdomFarming, 2.0)],
        Model::Skep,
        "Humming faintly, even in a drawer.",
    ),
    t(
        "orvale:honey_skep",
        "skep",
        2,
        Rare,
        &[
            (FarmingFortune, 14.0),
            (WisdomFarming, 4.0),
            (Regeneration, 1.0),
        ],
        Model::Skep,
        "Sweet enough to heal on the smell alone.",
    ),
    t(
        "orvale:golden_skep",
        "skep",
        3,
        Epic,
        &[
            (FarmingFortune, 28.0),
            (WisdomFarming, 8.0),
            (Regeneration, 3.0),
        ],
        Model::Skep,
        "Every comb is full, every flower open.",
    ),
    // Cone: the forest gives more, and the axe bites deeper.
    t(
        "orvale:pine_cone",
        "cone",
        1,
        Uncommon,
        &[(ForagingFortune, 5.0), (ChopPower, 2.0)],
        Model::Cone,
        "Still sticky, still smelling of resin.",
    ),
    t(
        "orvale:sugar_cone",
        "cone",
        2,
        Rare,
        &[
            (ForagingFortune, 10.0),
            (ChopPower, 4.0),
            (WisdomForaging, 3.0),
        ],
        Model::Cone,
        "Its scales open for those who listen.",
    ),
    t(
        "orvale:elder_cone",
        "cone",
        3,
        Epic,
        &[
            (ForagingFortune, 20.0),
            (ChopPower, 8.0),
            (WisdomForaging, 6.0),
        ],
        Model::Cone,
        "One seed in it is older than the village.",
    ),
    // Hammer: harder stone breaks faster.
    t(
        "orvale:tiny_hammer",
        "hammer",
        1,
        Uncommon,
        &[(MiningSpeed, 4.0), (BreakingPower, 2.0)],
        Model::Hammer,
        "Too small to swing, big enough to trust.",
    ),
    t(
        "orvale:sledge_charm",
        "hammer",
        2,
        Rare,
        &[
            (MiningSpeed, 8.0),
            (BreakingPower, 4.0),
            (WisdomMining, 3.0),
        ],
        Model::Hammer,
        "Dwarf-forged, miniature, and humming.",
    ),
    t(
        "orvale:titans_hammer",
        "hammer",
        3,
        Epic,
        &[
            (MiningSpeed, 14.0),
            (BreakingPower, 8.0),
            (WisdomMining, 6.0),
        ],
        Model::Hammer,
        "Every strike is the first of a landslide.",
    ),
    // Lure: faster bites, cleaner catches.
    t(
        "orvale:painted_lure",
        "lure",
        1,
        Uncommon,
        &[(FishingSpeed, 4.0), (PerfectChance, 2.0)],
        Model::Lure,
        "Fish cannot resist a good paint job.",
    ),
    t(
        "orvale:silver_lure",
        "lure",
        2,
        Rare,
        &[
            (FishingSpeed, 8.0),
            (PerfectChance, 4.0),
            (WisdomFishing, 3.0),
        ],
        Model::Lure,
        "It flashes like a fish already caught.",
    ),
    t(
        "orvale:moonlit_lure",
        "lure",
        3,
        Epic,
        &[
            (FishingSpeed, 14.0),
            (PerfectChance, 7.0),
            (WisdomFishing, 6.0),
            (Respiration, 10.0),
        ],
        Model::Lure,
        "Even the deep ones swim up to look.",
    ),
    // Sigils: one stone per attribute, each its own family.
    t(
        "orvale:health_sigil",
        "sigil_health",
        1,
        Uncommon,
        &[(Health, 8.0)],
        Model::Sigil(Health),
        "Carved with the heart.",
    ),
    t(
        "orvale:defense_sigil",
        "sigil_defense",
        1,
        Uncommon,
        &[(Defense, 4.0)],
        Model::Sigil(Defense),
        "Carved with the shield.",
    ),
    t(
        "orvale:strength_sigil",
        "sigil_strength",
        1,
        Uncommon,
        &[(Strength, 4.0)],
        Model::Sigil(Strength),
        "Carved with the fist.",
    ),
    t(
        "orvale:intelligence_sigil",
        "sigil_intelligence",
        1,
        Uncommon,
        &[(Intelligence, 8.0)],
        Model::Sigil(Intelligence),
        "Carved with the book.",
    ),
    t(
        "orvale:speed_sigil",
        "sigil_speed",
        1,
        Uncommon,
        &[(Speed, 2.0)],
        Model::Sigil(Speed),
        "Carved with the stride.",
    ),
    t(
        "orvale:crit_chance_sigil",
        "sigil_crit_chance",
        1,
        Uncommon,
        &[(CritChance, 2.0)],
        Model::Sigil(CritChance),
        "Carved with the star.",
    ),
    t(
        "orvale:crit_damage_sigil",
        "sigil_crit_damage",
        1,
        Uncommon,
        &[(CritDamage, 4.0)],
        Model::Sigil(CritDamage),
        "Carved with the burst.",
    ),
    t(
        "orvale:attack_speed_sigil",
        "sigil_attack_speed",
        1,
        Uncommon,
        &[(AttackSpeed, 2.0)],
        Model::Sigil(AttackSpeed),
        "Carved with the swing.",
    ),
    t(
        "orvale:mining_speed_sigil",
        "sigil_mining_speed",
        1,
        Uncommon,
        &[(MiningSpeed, 5.0)],
        Model::Sigil(MiningSpeed),
        "Carved with the pick.",
    ),
    t(
        "orvale:mining_fortune_sigil",
        "sigil_mining_fortune",
        1,
        Uncommon,
        &[(MiningFortune, 5.0)],
        Model::Sigil(MiningFortune),
        "Carved with the vein.",
    ),
    t(
        "orvale:farming_fortune_sigil",
        "sigil_farming_fortune",
        1,
        Uncommon,
        &[(FarmingFortune, 5.0)],
        Model::Sigil(FarmingFortune),
        "Carved with the ear of wheat.",
    ),
    t(
        "orvale:foraging_fortune_sigil",
        "sigil_foraging_fortune",
        1,
        Uncommon,
        &[(ForagingFortune, 5.0)],
        Model::Sigil(ForagingFortune),
        "Carved with the leaf.",
    ),
    t(
        "orvale:fishing_speed_sigil",
        "sigil_fishing_speed",
        1,
        Uncommon,
        &[(FishingSpeed, 4.0)],
        Model::Sigil(FishingSpeed),
        "Carved with the hook.",
    ),
    t(
        "orvale:regeneration_sigil",
        "sigil_regeneration",
        1,
        Uncommon,
        &[(Regeneration, 1.0)],
        Model::Sigil(Regeneration),
        "Carved with the spiral.",
    ),
    // Crests: one shield per skill, three ranks each.
    t(
        "orvale:combat_crest",
        "crest_combat",
        1,
        Common,
        &[(Strength, 3.0), (CritDamage, 3.0)],
        Model::Crest(CrestOf::Combat),
        "For those who stand their ground.",
    ),
    t(
        "orvale:combat_crest_ii",
        "crest_combat",
        2,
        Rare,
        &[(Strength, 6.0), (CritDamage, 6.0)],
        Model::Crest(CrestOf::Combat),
        "Gilded after the first hard fight.",
    ),
    t(
        "orvale:combat_crest_iii",
        "crest_combat",
        3,
        Legendary,
        &[(Strength, 12.0), (CritDamage, 12.0)],
        Model::Crest(CrestOf::Combat),
        "Crowned by the whole village.",
    ),
    t(
        "orvale:mining_crest",
        "crest_mining",
        1,
        Common,
        &[(MiningSpeed, 3.0), (MiningFortune, 3.0)],
        Model::Crest(CrestOf::Mining),
        "For those who go down.",
    ),
    t(
        "orvale:mining_crest_ii",
        "crest_mining",
        2,
        Rare,
        &[(MiningSpeed, 6.0), (MiningFortune, 6.0)],
        Model::Crest(CrestOf::Mining),
        "Gilded with the first gold found.",
    ),
    t(
        "orvale:mining_crest_iii",
        "crest_mining",
        3,
        Legendary,
        &[(MiningSpeed, 12.0), (MiningFortune, 12.0)],
        Model::Crest(CrestOf::Mining),
        "Crowned in the Deepdelve.",
    ),
    t(
        "orvale:foraging_crest",
        "crest_foraging",
        1,
        Common,
        &[(ChopPower, 3.0), (ForagingFortune, 3.0)],
        Model::Crest(CrestOf::Foraging),
        "For those who know every tree.",
    ),
    t(
        "orvale:foraging_crest_ii",
        "crest_foraging",
        2,
        Rare,
        &[(ChopPower, 6.0), (ForagingFortune, 6.0)],
        Model::Crest(CrestOf::Foraging),
        "Gilded with sap that set hard.",
    ),
    t(
        "orvale:foraging_crest_iii",
        "crest_foraging",
        3,
        Legendary,
        &[(ChopPower, 12.0), (ForagingFortune, 12.0)],
        Model::Crest(CrestOf::Foraging),
        "Crowned beneath a giant tree.",
    ),
    t(
        "orvale:farming_crest",
        "crest_farming",
        1,
        Common,
        &[(FarmingFortune, 5.0)],
        Model::Crest(CrestOf::Farming),
        "For those who rise with the sun.",
    ),
    t(
        "orvale:farming_crest_ii",
        "crest_farming",
        2,
        Rare,
        &[(FarmingFortune, 10.0)],
        Model::Crest(CrestOf::Farming),
        "Gilded after a full harvest.",
    ),
    t(
        "orvale:farming_crest_iii",
        "crest_farming",
        3,
        Legendary,
        &[(FarmingFortune, 20.0)],
        Model::Crest(CrestOf::Farming),
        "Crowned at the harvest festival.",
    ),
    t(
        "orvale:fishing_crest",
        "crest_fishing",
        1,
        Common,
        &[(FishingSpeed, 4.0)],
        Model::Crest(CrestOf::Fishing),
        "For those who wait well.",
    ),
    t(
        "orvale:fishing_crest_ii",
        "crest_fishing",
        2,
        Rare,
        &[(FishingSpeed, 8.0)],
        Model::Crest(CrestOf::Fishing),
        "Gilded with a pearl's shine.",
    ),
    t(
        "orvale:fishing_crest_iii",
        "crest_fishing",
        3,
        Legendary,
        &[(FishingSpeed, 16.0)],
        Model::Crest(CrestOf::Fishing),
        "Crowned by the tide.",
    ),
    t(
        "orvale:hearth_crest",
        "crest_general",
        1,
        Common,
        &[(Health, 5.0), (Intelligence, 5.0)],
        Model::Crest(CrestOf::General),
        "For those who keep the hearth.",
    ),
    t(
        "orvale:hearth_crest_ii",
        "crest_general",
        2,
        Rare,
        &[(Health, 10.0), (Intelligence, 10.0)],
        Model::Crest(CrestOf::General),
        "Gilded by the village.",
    ),
    t(
        "orvale:hearth_crest_iii",
        "crest_general",
        3,
        Legendary,
        &[(Health, 20.0), (Intelligence, 20.0)],
        Model::Crest(CrestOf::General),
        "Crowned at the cairn.",
    ),
    // Stag: hardier. Made from a deer's antlers.
    t(
        "orvale:stag_charm",
        "stag",
        1,
        Uncommon,
        &[(Health, 10.0), (Defense, 3.0)],
        Model::Antler,
        "The stag does not run from the cold.",
    ),
    // Fox Tail: quick on the feet and light on the landing.
    t(
        "orvale:fox_tail_charm",
        "fox_tail",
        1,
        Uncommon,
        &[(Speed, 3.0), (FallGuard, 8.0)],
        Model::Tail,
        "A fox always lands on its feet.",
    ),
];

/// A talisman's data by its item key (with or without the `orvale:` namespace).
pub fn of(key: &str) -> Option<&'static Talisman> {
    let bare = crate::ids::bare(key);
    ALL.iter().find(|t| crate::ids::bare(t.key) == bare)
}

/// Whether a piece of gear is a talisman.
pub fn is_talisman(gear: &Gear) -> bool {
    matches!(gear.def().map(|d| d.layer), Some(Layer::Talisman))
}

/// Where a family first appears in `ALL`: the bag sorts families in this order.
fn family_order(family: &str) -> usize {
    ALL.iter()
        .position(|t| t.family == family)
        .unwrap_or(usize::MAX)
}

/// The order the bag keeps: rarest first, then by family in table order, then the higher rank, then by key.
fn sort_key(
    gear: &Gear,
) -> (
    std::cmp::Reverse<Rarity>,
    usize,
    std::cmp::Reverse<u8>,
    &'static str,
) {
    let t = of(gear.item);
    (
        std::cmp::Reverse(super::rarity::of_gear(gear)),
        t.map_or(usize::MAX, |t| family_order(t.family)),
        std::cmp::Reverse(t.map_or(0, |t| t.rank)),
        gear.item,
    )
}

/// Why the bag refused a talisman. A refused add changes nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum BagError {
    /// The bag is at its capacity.
    Full,
    /// Only talismans go in the bag.
    NotTalisman,
}

/// The Talismans bag: no slots, sorted, up to `capacity` talismans.
#[derive(Clone, Debug, PartialEq)]
pub struct TalismanBag {
    items: Vec<Gear>,
    capacity: usize,
}

impl Default for TalismanBag {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            capacity: START_CAPACITY,
        }
    }
}

impl TalismanBag {
    /// The talismans inside, in the bag's sorted order.
    pub fn items(&self) -> &[Gear] {
        &self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn is_full(&self) -> bool {
        self.items.len() >= self.capacity
    }

    /// Sets the capacity (an upgrade, or a save). Never below what the bag already holds, so nothing is lost.
    pub fn set_capacity(&mut self, n: usize) {
        self.capacity = n.max(self.items.len());
    }

    /// Where `gear` would land if it were put in now: the index it takes in the sorted order. The menu opens this
    /// spot while a talisman is dragged over the bag.
    pub fn landing(&self, gear: &Gear) -> usize {
        let k = sort_key(gear);
        self.items.iter().take_while(|g| sort_key(g) <= k).count()
    }

    /// Puts a talisman in and returns the index it landed at.
    pub fn insert(&mut self, gear: Gear) -> Result<usize, (BagError, Gear)> {
        if !is_talisman(&gear) {
            return Err((BagError::NotTalisman, gear));
        }
        if self.is_full() {
            return Err((BagError::Full, gear));
        }
        let at = self.landing(&gear);
        self.items.insert(at, gear);
        Ok(at)
    }

    /// Takes the talisman at `index` out of the bag.
    pub fn take(&mut self, index: usize) -> Option<Gear> {
        (index < self.items.len()).then(|| self.items.remove(index))
    }

    /// Loads a talisman from a save without the capacity check (the capacity line may come later); `set_capacity`
    /// then keeps it.
    pub fn restore(&mut self, gear: Gear) {
        if is_talisman(&gear) {
            let at = self.landing(&gear);
            self.items.insert(at, gear);
            self.capacity = self.capacity.max(self.items.len());
        }
    }
}

/// Every talisman the player carries, in the order they count: the bag first, then the Pack's bag slots (the hand
/// is one of them).
fn carried(profile: &Profile) -> impl Iterator<Item = &Gear> {
    profile
        .talismans
        .items()
        .iter()
        .chain(
            profile
                .inventory
                .slots()
                .iter()
                .flatten()
                .filter_map(|s| match s {
                    Stack::Gear(g) if is_talisman(g) => Some(g),
                    _ => None,
                }),
        )
}

/// The talismans that count: per family, the highest rank carried (the first one found, if two tie).
pub fn active(profile: &Profile) -> Vec<&Gear> {
    let mut best: Vec<(&'static str, u8, &Gear)> = Vec::new();
    for gear in carried(profile) {
        let Some(t) = of(gear.item) else { continue };
        match best.iter_mut().find(|(f, _, _)| *f == t.family) {
            Some(slot) if t.rank > slot.1 => *slot = (t.family, t.rank, gear),
            Some(_) => {}
            None => best.push((t.family, t.rank, gear)),
        }
    }
    best.into_iter().map(|(_, _, g)| g).collect()
}

/// Whether this exact carried piece is the one that counts for its family. `gear` must be a reference into the
/// profile (the bag or the Pack), so two copies of one talisman tell apart.
pub fn counts(profile: &Profile, gear: &Gear) -> bool {
    active(profile).iter().any(|g| std::ptr::eq(*g, gear))
}

/// The talisman that outranks this one, if a better (or the same) one of its family already counts.
pub fn outranked_by(profile: &Profile, gear: &Gear) -> Option<&'static Talisman> {
    if counts(profile, gear) {
        return None;
    }
    let family = of(gear.item)?.family;
    active(profile)
        .into_iter()
        .filter_map(|g| of(g.item))
        .find(|t| t.family == family)
}

/// One tier of the Sigil Bond: carry this many different sigils to get these stats.
pub struct BondTier {
    pub sigils: usize,
    pub stats: &'static [(Stat, f32)],
}

/// The Sigil Bond. Sigils each count on their own (one family per attribute); gathering several as a set is what
/// this adds on top of their stats. The numbers are first picks for Nate to tune.
pub const BOND: &[BondTier] = &[
    BondTier {
        sigils: 3,
        stats: &[(Stat::Health, 6.0)],
    },
    BondTier {
        sigils: 6,
        stats: &[(Stat::Defense, 4.0), (Stat::Strength, 4.0)],
    },
    BondTier {
        sigils: 9,
        stats: &[(Stat::CritChance, 3.0), (Stat::CritDamage, 8.0)],
    },
];

/// How many sigils count for the Sigil Bond (each is its own family, so this is the distinct sigils carried).
pub fn sigils_counted(profile: &Profile) -> usize {
    active(profile)
        .into_iter()
        .filter_map(|g| of(g.item))
        .filter(|t| matches!(t.model, Model::Sigil(_)))
        .count()
}

/// The talismans that may drop from a creature of this level (the bestiary's level-gated drops, later): ranks climb
/// with the level, rank 2 from level 10 and rank 3 from level 25. Sigils and crests are crafted, not dropped.
pub fn drop_pool(creature_level: u32) -> impl Iterator<Item = &'static Talisman> {
    let top = match creature_level {
        0..=9 => 1,
        10..=24 => 2,
        _ => 3,
    };
    ALL.iter()
        .filter(move |t| t.rank <= top && !matches!(t.model, Model::Sigil(_) | Model::Crest(_)))
}

/// The tiers of the Sigil Bond this profile has reached.
pub fn bond_reached(profile: &Profile) -> impl Iterator<Item = &'static BondTier> {
    let n = sigils_counted(profile);
    BOND.iter().filter(move |t| n >= t.sigils)
}

/// How many talismans count, and how many are carried but outranked.
pub fn tally(profile: &Profile) -> (usize, usize) {
    let counted = active(profile).len();
    (counted, carried(profile).count() - counted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::data;

    #[test]
    fn creature_levels_unlock_higher_ranks_of_dropped_talismans() {
        assert!(drop_pool(1).all(|t| t.rank == 1));
        assert!(drop_pool(10).any(|t| t.rank == 2));
        assert!(drop_pool(24).all(|t| t.rank <= 2));
        assert!(drop_pool(25).any(|t| t.rank == 3));
        assert!(drop_pool(99).all(|t| !matches!(t.model, Model::Sigil(_) | Model::Crest(_))));
    }

    #[test]
    fn the_bag_grows_with_enchanting() {
        assert_eq!(room_for(1), START_CAPACITY);
        assert_eq!(room_for(9), START_CAPACITY);
        assert_eq!(room_for(10), START_CAPACITY + UPGRADE_STEP);
        assert_eq!(room_for(50), START_CAPACITY + 5 * UPGRADE_STEP);
        let mut p = Profile::new();
        p.enchanting.xp = crate::buttons::xp_for(20);
        p.sync_talisman_room();
        assert_eq!(p.talismans.capacity(), room_for(20));
        p.enchanting.xp = 0;
        p.sync_talisman_room();
        assert_eq!(
            p.talismans.capacity(),
            room_for(20),
            "the bag never shrinks"
        );
    }

    #[test]
    fn bond_tiers_climb_and_sigils_are_enough_to_reach_them() {
        let sigils = ALL
            .iter()
            .filter(|t| matches!(t.model, Model::Sigil(_)))
            .count();
        assert!(BOND.windows(2).all(|w| w[0].sigils < w[1].sigils));
        assert!(BOND.last().is_some_and(|t| t.sigils <= sigils));
    }

    #[test]
    fn every_talisman_has_an_item_and_every_talisman_item_has_a_row() {
        for t in ALL {
            let def = data::item(t.key).unwrap_or_else(|| panic!("{} has no item", t.key));
            assert_eq!(def.layer, Layer::Talisman, "{}", t.key);
            assert_eq!(def.tier, t.rank, "{} tier is its rank", t.key);
        }
        for def in data::ITEMS.iter().filter(|d| d.layer == Layer::Talisman) {
            assert!(of(def.key).is_some(), "{} has no talisman row", def.key);
        }
    }

    #[test]
    fn keys_are_unique_and_families_rank_from_one_without_gaps() {
        let mut keys: Vec<&str> = ALL.iter().map(|t| t.key).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), ALL.len());
        let mut families: Vec<&str> = ALL.iter().map(|t| t.family).collect();
        families.dedup();
        for f in families {
            let mut ranks: Vec<u8> = ALL
                .iter()
                .filter(|t| t.family == f)
                .map(|t| t.rank)
                .collect();
            ranks.sort();
            assert_eq!(ranks, (1..=ranks.len() as u8).collect::<Vec<_>>(), "{f}");
            // Ranks of a family are written together, so the bag's family order is stable.
            let first = ALL.iter().position(|t| t.family == f).unwrap();
            assert!(
                ALL[first..first + ranks.len()]
                    .iter()
                    .all(|t| t.family == f),
                "{f} is split"
            );
        }
    }

    #[test]
    fn there_are_many_talismans_and_every_one_adds_a_stat() {
        assert!(ALL.len() >= 60);
        for t in ALL {
            assert!(
                !t.stats.is_empty() && t.stats.iter().all(|(_, v)| *v > 0.0),
                "{}",
                t.key
            );
            assert!(!t.lore.is_empty(), "{}", t.key);
        }
    }

    #[test]
    fn the_bag_sorts_rarest_first_and_refuses_past_capacity_or_non_talismans() {
        let mut bag = TalismanBag::default();
        assert_eq!(bag.capacity(), START_CAPACITY);
        bag.insert(Gear::new("orvale:ember_shard")).unwrap();
        bag.insert(Gear::new("orvale:undying_hearth")).unwrap();
        let at = bag.insert(Gear::new("orvale:cairn_totem")).unwrap();
        assert_eq!(
            at, 1,
            "a Rare lands after the Legendary and before the Common"
        );
        let keys: Vec<&str> = bag.items().iter().map(|g| g.item).collect();
        assert_eq!(
            keys,
            [
                "orvale:undying_hearth",
                "orvale:cairn_totem",
                "orvale:ember_shard"
            ]
        );
        assert!(matches!(
            bag.insert(Gear::new("orvale:oak_axe")),
            Err((BagError::NotTalisman, _))
        ));
        bag.set_capacity(3);
        assert!(matches!(
            bag.insert(Gear::new("orvale:lucky_die")),
            Err((BagError::Full, _))
        ));
        bag.set_capacity(1);
        assert_eq!(bag.capacity(), 3, "capacity never drops below what is held");
        assert_eq!(bag.take(0).map(|g| g.item), Some("orvale:undying_hearth"));
        assert_eq!(bag.len(), 2);
    }

    #[test]
    fn only_the_best_of_a_family_counts_from_the_bag_and_the_pack() {
        let mut p = Profile::new();
        p.talismans.insert(Gear::new("orvale:ember_shard")).unwrap();
        p.inventory
            .add_gear(Gear::new("orvale:hearth_lantern"))
            .unwrap();
        p.inventory
            .add_gear(Gear::new("orvale:hearth_lantern"))
            .unwrap();
        p.inventory.add_gear(Gear::new("orvale:wolf_fang")).unwrap();
        let active: Vec<&str> = active(&p).iter().map(|g| g.item).collect();
        assert_eq!(active, ["orvale:hearth_lantern", "orvale:wolf_fang"]);
        assert_eq!(tally(&p), (2, 2));
        let shard = &p.talismans.items()[0];
        assert!(!counts(&p, shard));
        assert_eq!(
            outranked_by(&p, shard).map(|t| t.key),
            Some("orvale:hearth_lantern")
        );
    }
}
