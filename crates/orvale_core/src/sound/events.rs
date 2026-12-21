//! The event table: which game event makes which sound. This is the one place to add a sound for an event. The app
//! names an `Event` where the thing happens, and `sound_for` says what it sounds like.
//!
//! The block and body sounds (placing, breaking, walking, landing) keep their own entry points in `sound`, because
//! they depend on the block or the ground. Everything else the player hears is here.
use super::{actions::Act, ui::Ui, Sound};

/// Something in the game that makes a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    ButtonHover,
    MenuOpen,
    MenuClose,
    PageTurn,
    HotbarSwitch,
    SlotClick,
    ItemPickup,
    /// A pickup in a chain: the step (1 to 3) is how many semitone pairs the chime climbs.
    ItemPickupRise(u8),
    ItemDrop,
    ChatOpen,
    CommandOk,
    CommandError,
    LevelUp,
    CollectionTier,
    /// A piece of armour goes on: a metal clink.
    Equip,
    /// A piece of armour comes off: the clink in reverse.
    Unequip,
    /// The player takes damage: a low thud.
    Hurt,
    /// An anvil reforges or repairs an item.
    AnvilUse,
    /// An enchantment is applied.
    EnchantApply,
    /// A crafting or enchanting table's menu opens.
    TableOpen,
    /// A sword ability fires, by ability: Arclight Cleave, Frostfall, Wildstep.
    ArcCleave,
    Frostfall,
    Wildstep,
    /// A sword ability press that cannot fire (no mana, on cooldown).
    Fizzle,
    /// The player lies down in a bed, and gets up again.
    BedLieDown,
    BedWake,
    /// A chest's lid lifts, and lands again.
    ChestOpen,
    ChestClose,
    /// An XP orb reached the player.
    XpOrb,
    /// The player reached a new XP level.
    XpLevelUp,
    /// A menu button, tab or row is pressed.
    ButtonClick,
    /// A door opens, and shuts.
    DoorOpen,
    DoorClose,
    /// A trapdoor opens, and shuts.
    TrapOpen,
    TrapClose,
    /// An XP bottle breaks.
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
    /// The Hemwheel opens.
    WheelOpen,
    /// A Thinway: the hands rise (hum), the ring joins (rise), it tears open (snap), it shuts, it is stepped through.
    ThinwayHum,
    ThinwayRise,
    ThinwaySnap,
    ThinwayClose,
    ThinwayEnter,
    /// Something done by hand (see `actions`).
    Act(Act),
}

/// The sound of crafting `recipe`: fletching for arrows, the slot click for everything else.
pub fn craft_event(recipe: &crate::gameplay::recipe::Recipe) -> Event {
    match recipe.makes {
        crate::gameplay::recipe::Makes::Items { key, .. }
            if crate::bow::arrow_def(key).is_some() =>
        {
            Event::Fletch
        }
        _ => Event::SlotClick,
    }
}

/// The sound an event makes.
pub fn sound_for(event: Event) -> Sound {
    Sound::Ui(match event {
        Event::Act(a) => return Sound::Act(a),
        Event::ButtonHover => Ui::Hover,
        Event::MenuOpen => Ui::MenuOpen,
        Event::MenuClose => Ui::MenuClose,
        Event::PageTurn => Ui::PageTurn,
        Event::HotbarSwitch => Ui::HotbarSwitch,
        Event::SlotClick => Ui::SlotClick,
        Event::ItemPickup => Ui::ItemPickup,
        Event::ItemPickupRise(1) => Ui::ItemPickupRise1,
        Event::ItemPickupRise(2) => Ui::ItemPickupRise2,
        Event::ItemPickupRise(_) => Ui::ItemPickupRise3,
        Event::ItemDrop => Ui::ItemDrop,
        Event::ChatOpen => Ui::ChatOpen,
        Event::CommandOk => Ui::CommandOk,
        Event::CommandError => Ui::CommandError,
        Event::LevelUp => Ui::LevelUp,
        Event::CollectionTier => Ui::CollectionTier,
        Event::Equip => Ui::Equip,
        Event::Unequip => Ui::Unequip,
        Event::Hurt => Ui::Hurt,
        Event::AnvilUse => Ui::AnvilUse,
        Event::EnchantApply => Ui::EnchantApply,
        Event::TableOpen => Ui::TableOpen,
        Event::ArcCleave => Ui::ArcCleave,
        Event::Frostfall => Ui::Frostfall,
        Event::Wildstep => Ui::Wildstep,
        Event::Fizzle => Ui::Fizzle,
        Event::BedLieDown => Ui::BedLieDown,
        Event::BedWake => Ui::BedWake,
        Event::ChestOpen => Ui::ChestOpen,
        Event::ChestClose => Ui::ChestClose,
        Event::XpOrb => Ui::XpOrb,
        Event::XpLevelUp => Ui::XpLevelUp,
        Event::ButtonClick => Ui::ButtonClick,
        Event::DoorOpen => Ui::DoorOpen,
        Event::DoorClose => Ui::DoorClose,
        Event::TrapOpen => Ui::TrapOpen,
        Event::TrapClose => Ui::TrapClose,
        Event::BottleShatter => Ui::BottleShatter,
        Event::BannerPaint => Ui::BannerPaint,
        Event::BannerClear => Ui::BannerClear,
        Event::BoneMeal => Ui::BoneMeal,
        Event::Sprout => Ui::Sprout,
        Event::BookBind => Ui::BookBind,
        Event::Fletch => Ui::Fletch,
        Event::LuckyFind => Ui::LuckyFind,
        Event::WheelOpen => Ui::WheelOpen,
        Event::ThinwayHum => Ui::ThinwayHum,
        Event::ThinwayRise => Ui::ThinwayRise,
        Event::ThinwaySnap => Ui::ThinwaySnap,
        Event::ThinwayClose => Ui::ThinwayClose,
        Event::ThinwayEnter => Ui::ThinwayEnter,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::recipe::{all, Makes};

    #[test]
    fn crafting_arrows_fletches_and_other_crafts_click() {
        let recipes = all();
        let arrow = recipes
            .iter()
            .find(|r| matches!(r.makes, Makes::Items { key, .. } if crate::bow::arrow_def(key).is_some()))
            .expect("an arrow recipe");
        assert_eq!(craft_event(arrow), Event::Fletch);
        let other = recipes
            .iter()
            .find(|r| matches!(r.makes, Makes::Gear(_)))
            .expect("a gear recipe");
        assert_eq!(craft_event(other), Event::SlotClick);
    }
}
