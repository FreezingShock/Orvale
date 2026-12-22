//! The Hearthbook, the Pack's second face (M). The Pack is one panel with two faces over the same bag and hotbar: gear
//! and crafting (E), and this book. The Pack (`terrane_app::hud::pack`) owns the panel, the glass and the swap between
//! the faces; the book draws itself into the well the Pack gives it (`BookFrame`), laid out at full size and glued to
//! the well's bottom edge, so it slides down into view as the well grows.
//!
//! Everything here is built on the Pack's own slot: 50 points square with 6 between, nine across. The main page is
//! Your Profile as one wide slot, then rows of icon slots; a page is a header, a one-line banner and a grid of the
//! same slots; a skill's track is a snake of levels, nine to a row. Names, numbers and blurbs are in the tooltips, so
//! a slot is only its icon and, where it has one, a short tag. Pages change vertically: the new page rises into place.
//!
//! The look mixes the two menu styles: the glass is the Pack's (style 1), and everything on it is the plate style
//! (style 2): cut corners, lined borders, gold accents, Marcellus names and Spectral text. What the pages say comes
//! from `orvale_core::hub`, which is data only.
use super::look::{self, body_font, display_font};
use super::plate::{self, col};
use egui::{Align2, Color32, Context, Id, Order, Painter, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use orvale_core::buttons::Skill;
use orvale_core::gameplay::inventory::Stack;
pub use orvale_core::gameplay::profile::Profile;
use orvale_core::hub::accent;
use orvale_core::hub::bags;
use orvale_core::hub::collections::Cat;
use orvale_core::hub::skills::{self, HubSkill};
use orvale_core::hub::{self, sprites, LevelState, Slot, Tile};
use orvale_core::profile_page;
use orvale_core::theme::{self, Rgb};
use terrane_app::game::{BookAct, BookFrame, HudAct};
use terrane_app::hud::model::paint_icon;
use terrane_app::hud::Hud;
use terrane_app::targets;
use terrane_ui::motion::{self, Tween};
use terrane_ui::reveal::{self, Beat, Cascade, RISE};

mod profile;
mod viewer;

/// The slot index `Book::tip` uses for the page icon in the header.
pub const HEAD_ICON: usize = usize::MAX;

/// A held footer tooltip (`+tipfoot1` in a capture): `book.tip` is `FOOT_TIP + slot`.
pub const FOOT_TIP: usize = 5000;
/// The corner cut of the header's sharp chips.
const SHARP_CUT: f32 = 2.0;

/// Wheel distance (points) that scrolls a category by one row.
const SCROLL_STEP: f32 = 40.0;

/// The Pack's slot and the gap between slots: the one size every slot in the book has, and nine fit the well.
const S: f32 = 50.0;
const GAP: f32 = 6.0;
const PITCH: f32 = S + GAP;
/// Slots across a page, and across a track's snake.
const COLS: usize = 9;
/// Space kept around the content inside the well (sides, then top and bottom).
const PAD_X: f32 = 12.0;
const PAD_Y: f32 = 4.0;
/// Header row height, and the room under its rule.
const HEAD_H: f32 = 28.0;
const HEAD_GAP: f32 = 6.0;
/// Sprite pixel size on a slot, in the header, on a banner and in a tooltip. A sprite is 14 pixels with its outline.
const PX: f32 = 2.5;
const PX_HEAD: f32 = 1.5;
const PX_BANNER: f32 = 2.2;
const PX_TIP: f32 = 2.5;
/// Corner cut, shadow step and hover lift of a slot; and the bigger values the HUD's own buttons keep.
const CUT: f32 = 6.0;
const DROP: f32 = 3.0;
const LIFT: f32 = 1.5;
const CUT_BIG: f32 = 10.0;
const DROP_BIG: f32 = 5.0;
const LIFT_BIG: f32 = 2.0;
/// The Hearth Level ring on its tile: the centre-line radius and the stroke width.
const RING_R: f32 = 15.5;
const RING_W: f32 = 3.5;
/// The Hearth Level ring's fill: how long it takes, and how long after the book opens it starts.
pub const RING_TIME: f32 = 0.6;
pub const RING_DELAY: f32 = 0.12;
/// The tooltip's offset from the cursor, its reveal time and its width.
const TIP_CURSOR: Vec2 = Vec2::new(18.0, 20.0);
const TIP_TIME: f32 = 0.2;
const TIP_W: f32 = 300.0;
/// The tooltip header's preview frame, as the item tooltips draw it.
const FRAME: f32 = 42.0;
/// A collection's progress bar for the shared tooltip helper: gold, with its milestone label.
fn collection_bar<'a>(
    label: &'a str,
    have: u64,
    need: u64,
    footer: &'a str,
    second: Option<&'a (String, u64, u64)>,
    rgb: Rgb,
) -> terrane_app::hud::TipBar<'a> {
    // A full bar turns gold; the overall bar of a creature is always gold.
    let rgb = if need > 0 && have >= need {
        theme::GLOW
    } else {
        rgb
    };
    terrane_app::hud::TipBar {
        label: (!label.is_empty()).then_some(label),
        have,
        need,
        rgb,
        percent: false,
        footer: (!footer.is_empty()).then_some(footer),
        second: second.map(|(l, h, n)| (l.as_str(), *h, *n)),
        second_rgb: Some(theme::GLOW),
        heading: second.map(|_| "&aProgress"),
    }
}
/// The one-line banner under a page's header.
const BANNER_H: f32 = 44.0;
const BANNER_GAP: f32 = 8.0;
/// The track's switcher chips.
/// The snake's cell colours, by state.
const LEVEL_DONE: Rgb = [0x7C, 0xC4, 0x6A];
const LEVEL_NOW: Rgb = [0xF6, 0xCB, 0x52];
const LEVEL_LOCKED: Rgb = [0xD9, 0x5F, 0x5A];

/// What sits in one main-page cell.
#[derive(Clone, Copy, PartialEq)]
enum Entry {
    Tile(Tile),
    Options,
    Resume,
}

/// The main page's cells after the wide Your Profile slot, left to right: seven on the first row (the Hearth Level
/// ring in the middle), two on the second, then a short gap, then Options, Resume and Map (which opens the world map).
const MAIN: [Entry; 13] = [
    Entry::Tile(Tile::Skills),
    Entry::Tile(Tile::Collections),
    Entry::Tile(Tile::Recipes),
    Entry::Tile(Tile::Level),
    Entry::Tile(Tile::Quests),
    Entry::Tile(Tile::Calendar),
    Entry::Tile(Tile::Pets),
    Entry::Tile(Tile::Talismans),
    Entry::Tile(Tile::Crafting),
    // Right of the Workbench, so the Workbench sits in the middle of its row (Nate, 13 Dec).
    Entry::Tile(Tile::Bestiary),
    Entry::Options,
    Entry::Resume,
    Entry::Tile(Tile::Map),
];
/// How many main-page entries sit on each row under the Profile slot.
const MAIN_ROWS: [usize; 3] = [7, 3, 3];
/// The gap above the main page's first row (the Pack's header already names the book), and before the last row.
const MAIN_TOP: f32 = 2.0;
/// The room kept under the bottom row's names, above the well's edge.
const MAIN_BOTTOM: f32 = 10.0;
/// The open space under the Workbench row, before Options, Resume and Map. It sets that row apart from the rest,
/// and is kept small so the rows still read as one even grid.
const BLANK_H: f32 = 4.0;
/// The name band under each main-page icon (one line, like the Skills labels but without the tag).
const LABEL_H: f32 = 13.0;
/// The bounds the row gap may take. Below the minimum the rows touch; above the maximum they float apart.
const GAP_MIN: f32 = 1.0;
/// The gap the main page keeps under a row of names, and the smallest its slots shrink to for it.
const MAIN_GAP: f32 = 6.0;
const MAIN_SLOT_MIN: f32 = 42.0;
const GAP_MAX: f32 = 40.0;

/// One page of the book.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BookPage {
    Main,
    Tile(Tile),
    /// One skill's levels. `half` is 0 for levels 1 to 25 and 1 for 26 to 50.
    Track(HubSkill, u8),
    /// One category's items, under the tile it belongs to (Collections).
    Category(Tile, Cat),
    /// One attribute group on Your Profile: General, or one skill's stats (its own subpage, not the Skills page).
    Attrs(Skill),
    /// The Misc attribute page on Your Profile: Speed, Magic Find, Respiration and the Wisdom rows.
    Misc,
    /// One item in the recipe viewer: how it is made, what it is used in, what it costs raw.
    Item(&'static str),
    /// One Collections material: its five milestones.
    Material(&'static str),
    /// The last page down a trail: what one milestone or skill level gives.
    Reward(orvale_core::hub::rewards::Of),
    /// A page under the Hearth Level tile (Ways to Climb, Level Rewards, the Journey).
    Level(level::Lv),
    /// One Bestiary family's creatures.
    Family(orvale_core::gameplay::bestiary::Family),
    /// One creature's ten Bestiary tiers.
    Mob(orvale_core::creatures::Kind),
    /// The Bestiary Milestones.
    BeastMilestones,
    /// A page under Your Bags: the Talismans pouch, the Sack of Sacks, or one sack's contents.
    Bags(bags::Page),
}

/// The book's own state: the page it is on, its page change and its ring. The Pack draws it each frame it shows.
pub struct Book {
    pub page: BookPage,
    /// The page change: 0 just changed, 1 at rest. Rewound on each change, so the new page rises into place.
    slide: Tween,
    /// The Hearth Level ring's fill. It starts a moment after the book opens.
    ring: Tween,
    /// The world clock, copied in each frame, for the Calendar page.
    pub time: terrane_core::sky::WorldTime,
    /// Capture presets only: show this slot hovered with its tooltip open (`HEAD_ICON` is the header icon).
    pub tip: Option<usize>,
    /// True once a page has changed since the book opened. It gates the level track's pulse.
    turned: bool,
    /// Capture presets only: hold the page change at this point (0 to 1).
    pub pose: Option<f32>,
    /// The Workbench's grid and tab. It keeps what the player laid out while the book is open.
    bench: workbench::Bench,
    /// The recipe viewer's search, tab, card and trail.
    viewer: viewer::State,
    /// The item page the book opens on the next time it opens (a search hit from the options menu chose it).
    landing: Option<&'static str>,
    /// A scrolling category's first shown row, the most it can scroll (set by the page as it draws), and the wheel's
    /// leftover distance between steps.
    scroll: std::cell::Cell<usize>,
    scroll_max: std::cell::Cell<usize>,
    scroll_acc: std::cell::Cell<f32>,
    /// A Collections category's shown page (3 rows of 7 each), and how many pages it has (set as it draws).
    coll_page: std::cell::Cell<usize>,
    coll_pages: std::cell::Cell<usize>,
    /// The quest on the Quests page's card, by key (None: the first open one).
    quest: std::cell::Cell<Option<&'static str>>,
    /// The Quests page's quest window (open or not), chapter (0 the Journal, then `quests::LINES`), filter (0 All,
    /// 1 Open, 2 Done) and the Journal's first shown row.
    quest_open: std::cell::Cell<bool>,
    quest_chap: std::cell::Cell<usize>,
    quest_filter: std::cell::Cell<u8>,
    quest_scroll: std::cell::Cell<usize>,
    /// The Calendar page's chosen day (days since the world began) and the season it shows (None: today's).
    cal_day: std::cell::Cell<Option<u64>>,
    cal_season: std::cell::Cell<Option<u32>>,
}

impl Default for Book {
    fn default() -> Book {
        let mut slide = Tween::new(motion::BASE, motion::CLOSE);
        slide.pose(1.0);
        let mut ring = Tween::new(RING_TIME, RING_TIME);
        ring.pose(1.0);
        Book {
            page: BookPage::Main,
            slide,
            ring,
            time: Default::default(),
            tip: None,
            turned: false,
            pose: None,
            bench: Default::default(),
            viewer: Default::default(),
            landing: None,
            scroll: Default::default(),
            scroll_max: Default::default(),
            scroll_acc: Default::default(),
            coll_page: Default::default(),
            coll_pages: Default::default(),
            quest: Default::default(),
            quest_open: Default::default(),
            quest_chap: Default::default(),
            quest_filter: Default::default(),
            quest_scroll: Default::default(),
            cal_day: Default::default(),
            cal_season: Default::default(),
        }
    }
}

impl Book {
    /// The book opens on its main page, its items rising in and its ring filling from empty.
    /// Turns to the Sack of Sacks page (the book is opened and reset first).
    pub fn open_sacks(&mut self) {
        self.go(BookPage::Bags(bags::Page::Sacks));
    }

    pub fn reset(&mut self) {
        self.page = BookPage::Main;
        self.viewer = Default::default();
        self.cal_day.set(None);
        self.cal_season.set(None);
        self.turned = false;
        self.slide = Tween::new(motion::BASE, motion::CLOSE);
        self.slide.pose(0.0);
        self.slide.go(true);
        self.ring = Tween::new(RING_TIME, RING_TIME).delayed(RING_DELAY);
        self.ring.go(true);
        if let Some(key) = self.landing.take() {
            self.go(BookPage::Item(key));
        }
    }

    /// The next time the book opens it lands on this item's page, with Back leading to the Recipes page.
    pub fn land_on(&mut self, key: &'static str) {
        self.landing = Some(key);
    }

    /// Move to `page`: it rises into place, the old one gone at once.
    /// Opens the quest window on `key`; `chapter` also turns the canvas to the quest's chapter.
    pub fn show_quest(&self, key: &'static str, chapter: bool) {
        self.quest.set(Some(key));
        self.quest_open.set(true);
        if chapter {
            if let Some(q) = orvale_core::hub::quests::ALL.iter().find(|q| q.key == key) {
                if let Some(i) = orvale_core::hub::quests::LINES
                    .iter()
                    .position(|l| *l == q.line)
                {
                    self.quest_chap.set(i + 1);
                }
            }
        }
    }

    pub fn go(&mut self, page: BookPage) {
        // Walking from item to item keeps a trail, so Back climbs the chain; any other page forgets it.
        match (self.page, page) {
            (BookPage::Item(a), BookPage::Item(b)) if a == b => return,
            // A recipe opened from a reward page goes back to that page too.
            (
                from @ (BookPage::Item(_)
                | BookPage::Category(Tile::Recipes, _)
                | BookPage::Tile(Tile::Recipes)
                | BookPage::Reward(_)),
                BookPage::Item(_),
            ) => {
                self.viewer.trail.push(from);
                if self.viewer.trail.len() > 40 {
                    self.viewer.trail.remove(0);
                }
            }
            (_, BookPage::Item(_)) => {}
            _ => self.viewer.trail.clear(),
        }
        if matches!(page, BookPage::Item(_)) {
            self.viewer.open_item();
        }
        self.show(page);
    }

    /// The page change itself: the new page rises into place.
    fn show(&mut self, page: BookPage) {
        self.page = page;
        self.scroll.set(0);
        self.scroll_max.set(0);
        self.scroll_acc.set(0.0);
        self.coll_page.set(0);
        self.coll_pages.set(1);
        self.slide.pose(0.0);
        self.slide.go(true);
        self.turned = true;
    }

    /// One step back (Esc): a track to its skills, an attribute page to Your Profile, a page to the main page. False on the main page.
    pub fn back(&mut self) -> bool {
        match self.page {
            BookPage::Main => false,
            // Esc in the Recipes page's search first clears what was typed, then leaves the page.
            BookPage::Tile(Tile::Recipes)
                if !self.viewer.query.borrow().is_empty() || self.viewer.stars.get() =>
            {
                self.viewer.query.borrow_mut().clear();
                self.viewer.stars.set(false);
                self.scroll.set(0);
                self.viewer.changed();
                true
            }
            BookPage::Item(_) => {
                // Back climbs the trail one page; with none left it returns to the Recipes page.
                let to = self
                    .viewer
                    .trail
                    .pop()
                    .unwrap_or(BookPage::Tile(Tile::Recipes));
                self.show(to);
                true
            }
            BookPage::Tile(_) => {
                self.go(BookPage::Main);
                true
            }
            BookPage::Track(..) => {
                self.go(BookPage::Tile(Tile::Skills));
                true
            }
            BookPage::Category(tile, _) => {
                self.go(BookPage::Tile(tile));
                true
            }
            BookPage::Attrs(_) | BookPage::Misc => {
                self.go(BookPage::Tile(Tile::Profile));
                true
            }
            BookPage::Material(key) => {
                let cat = orvale_core::hub::collections::cat_of(key).unwrap_or(Cat::Mining);
                self.go(BookPage::Category(Tile::Collections, cat));
                true
            }
            BookPage::Reward(of) => {
                self.go(rewards::parent(of));
                true
            }
            BookPage::Level(l) => {
                self.go(l.parent());
                true
            }
            BookPage::Bags(bags::Page::Sack(_)) => {
                self.go(BookPage::Bags(bags::Page::Sacks));
                true
            }
            BookPage::Bags(_) => {
                self.go(BookPage::Tile(Tile::Talismans));
                true
            }
            BookPage::Family(_) | BookPage::BeastMilestones => {
                self.go(BookPage::Tile(Tile::Bestiary));
                true
            }
            BookPage::Mob(kind) => {
                self.go(BookPage::Family(
                    orvale_core::gameplay::bestiary::entry(kind).family,
                ));
                true
            }
        }
    }
}

impl Book {
    /// Capture presets only: set the recipe viewer's search, star list, tab and card from the `+` parts of a preset name.
    pub fn capture_viewer(&mut self, name: &str) {
        for part in name.split('+').skip(1) {
            if let Some(q) = part.strip_prefix("q=") {
                *self.viewer.query.borrow_mut() = q.replace('_', " ");
            } else if part == "stars" {
                self.viewer.stars.set(true);
            } else if let Some(t) = part.strip_prefix("tab=").and_then(viewer::Tab::from_key) {
                self.viewer.tab.set(t);
            } else if let Some(c) = part.strip_prefix("card=").and_then(|c| c.parse().ok()) {
                self.viewer.card.set(c);
            } else if let Some(c) = part.strip_prefix("chap=") {
                // The Quests page: `+chap=garden` a chapter, `+win=garden_settled` the quest window, `+filter=done`.
                use orvale_core::hub::quests::LINES;
                if let Some(i) = LINES.iter().position(|l| l.name().eq_ignore_ascii_case(c)) {
                    self.quest_chap.set(i + 1);
                }
            } else if let Some(k) = part.strip_prefix("win=") {
                if let Some(q) = orvale_core::hub::quests::ALL.iter().find(|q| q.key == k) {
                    self.show_quest(q.key, false);
                }
            } else if let Some(f) = part.strip_prefix("filter=") {
                self.quest_filter.set(
                    ["all", "open", "done"]
                        .iter()
                        .position(|n| *n == f)
                        .unwrap_or(0) as u8,
                );
            }
        }
    }
}

/// The page a capture preset name asks for: empty is the main page, a tile's key is its page, and `track_<skill>`
/// (with `_2` for levels 26 to 50) is a skill's levels. Anything else falls back to the main page.
pub fn page_named(name: &str) -> BookPage {
    if let Some(rest) = name.strip_prefix("bestiary_") {
        // `bestiary_undead` a family, `bestiary_mob_zombie` a creature's tiers, `bestiary_milestones` the milestones.
        use orvale_core::gameplay::bestiary::Family;
        if rest == "milestones" {
            return BookPage::BeastMilestones;
        }
        if let Some(k) = rest
            .strip_prefix("mob_")
            .and_then(orvale_core::creatures::Kind::from_name)
        {
            return BookPage::Mob(k);
        }
        return Family::from_key(rest).map_or(BookPage::Main, BookPage::Family);
    }
    if let Some(rest) = name.strip_prefix("bags_") {
        // `bags_pouch`, `bags_sacks`, `bags_sack_mining`: the pages under Your Bags.
        return match rest {
            "pouch" => BookPage::Bags(bags::Page::Pouch),
            "sacks" => BookPage::Bags(bags::Page::Sacks),
            _ => rest
                .strip_prefix("sack_")
                .and_then(orvale_core::gameplay::sack::SackKind::from_key)
                .map_or(BookPage::Main, |k| BookPage::Bags(bags::Page::Sack(k))),
        };
    }
    if let Some(rest) = name.strip_prefix("cat_") {
        // `cat_collections_combat`: a tile, then its category.
        let (tile, cat) = rest.split_once('_').unwrap_or((rest, ""));
        return match (Tile::from_key(tile), Cat::from_key(cat)) {
            (Some(t), Some(c)) => BookPage::Category(t, c),
            _ => BookPage::Main,
        };
    }
    if let Some(rest) = name.strip_prefix("reward_") {
        // `reward_coal_3`: a material's milestone III; `reward_level_mining_10`: Mining's level 10.
        use orvale_core::hub::rewards::Of;
        let (head, n) = rest.rsplit_once('_').unwrap_or((rest, ""));
        let n: u8 = n.parse().unwrap_or(1);
        if let Some(skill) = head.strip_prefix("level_").and_then(HubSkill::from_key) {
            return BookPage::Reward(Of::Level(skill, n.max(1)));
        }
        // `reward_tier_zombie_3`: the Zombie's tier III; `reward_bestiary_2`: Bestiary milestone II.
        if let Some(k) = head
            .strip_prefix("tier_")
            .and_then(orvale_core::creatures::Kind::from_name)
        {
            return BookPage::Reward(Of::Tier(k, n.max(1)));
        }
        if head == "bestiary" {
            return BookPage::Reward(Of::Bestiary(n.max(1)));
        }
        return orvale_core::hub::collections::find(head).map_or(BookPage::Main, |k| {
            BookPage::Reward(Of::Milestone(k, n.saturating_sub(1)))
        });
    }
    if let Some(rest) = name.strip_prefix("material_") {
        // `material_coal`: one Collections material's milestone page.
        return orvale_core::hub::viewer::resolve(rest)
            .filter(|k| orvale_core::hub::collections::cat_of(k).is_some())
            .map_or(BookPage::Main, BookPage::Material);
    }
    if let Some(rest) = name.strip_prefix("item_") {
        // `item_iron_ingot`: one item in the recipe viewer (the `orvale:` name is added when the key has none).
        return viewer::resolve_page(rest);
    }
    if let Some(rest) = name.strip_prefix("level_") {
        // `level_climb`, `level_group_2`, `level_rewards`, `level_kind_1`, `level_journey_2`: the Hearth Level's pages.
        use level::Lv;
        let (head, n) = rest.rsplit_once('_').unwrap_or((rest, ""));
        let n: u8 = n.parse().unwrap_or(0);
        return BookPage::Level(match (rest, head) {
            ("climb", _) => Lv::Climb,
            ("rewards", _) => Lv::Rewards,
            (_, "group") => Lv::Group(n),
            (_, "kind") => Lv::Kind(n),
            (_, "journey") => Lv::Journey(n.saturating_sub(1)),
            _ => return BookPage::Tile(Tile::Level),
        });
    }
    if name == "attrs_misc" {
        return BookPage::Misc;
    }
    if let Some(rest) = name.strip_prefix("attrs_") {
        // `attrs_combat`: one attribute group on Your Profile.
        let skill = match rest {
            "general" => Skill::General,
            "combat" => Skill::Combat,
            "mining" => Skill::Mining,
            "foraging" => Skill::Foraging,
            "farming" => Skill::Farming,
            "fishing" => Skill::Fishing,
            _ => return BookPage::Main,
        };
        return BookPage::Attrs(skill);
    }
    if let Some(skill) = name.strip_prefix("track_") {
        let (name, half) = match skill.strip_suffix("_2") {
            Some(n) => (n, 1),
            None => (skill, 0),
        };
        return HubSkill::from_key(name).map_or(BookPage::Main, |s| BookPage::Track(s, half));
    }
    Tile::from_key(name).map_or(BookPage::Main, BookPage::Tile)
}

/// The dark gray "+" before a reward amount (chat palette dark gray, Nate 10 Dec): one value for the milestone tooltip
/// and the reward pages.
pub(super) const DARK_PLUS: Color32 = Color32::from_rgb(0x55, 0x55, 0x55);

/// What the views asked for this frame.
#[derive(Default)]
struct Nav {
    to: Option<BookPage>,
    act: Option<BookAct>,
    /// A Workbench control was pressed; applied to the Workbench state after the page is drawn.
    bench: Option<workbench::Act>,
    /// An item's star was pressed in the recipe viewer; applied to the profile after the page is drawn.
    star: Option<(&'static str, bool)>,
    /// A recipe card's "Fill the Pack grid" was pressed: the recipe's key, and whether shift was held (fill the most).
    pack_fill: Option<(&'static str, bool)>,
    /// An emblem was picked on the Emblems page (index into the emblems); applied to the profile after the page is drawn.
    emblem: Option<usize>,
    /// A page arrow on a paged Collections category: -1 previous, +1 next.
    step: Option<i8>,
    /// A sack control was pressed; applied to the profile after the page is drawn.
    bag: Option<BagAct>,
    /// The quest window's Track button was pressed for this quest; applied to the profile after the page is drawn.
    quest_track: Option<&'static str>,
}

/// What a Your Bags control asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BagAct {
    /// Put the Pack's materials into the sacks.
    Insert,
    /// Take everything out of the sack on the page (every sack on the Sack of Sacks page).
    Pickup,
    /// Take a stack of this material out of its sack; true takes all that fits.
    Take(&'static str, bool),
}

mod calendar;
mod companions;
mod level;
mod quests;
mod rewards;
mod talismans;
mod workbench;

/// What the tooltip is for this frame: the slot's rectangle, its index and what it says.
type Tips = Option<(Rect, usize, Tip)>;

/// Whether the book takes clicks this frame (the Pack sets it; it is off while the faces swap).
fn live(ui: &Ui) -> bool {
    ui.ctx()
        .data(|d| d.get_temp::<bool>(Id::unique("book_live")))
        .unwrap_or(true)
}

fn sense(ui: &Ui) -> Sense {
    if live(ui) {
        Sense::click()
    } else {
        Sense::hover()
    }
}

/// The progress the book's items reveal on: how far the well has opened and the page's rise, the lower of the two.
fn reveal_p(book: &Book, alpha: f32) -> f32 {
    let slide = book.pose.unwrap_or_else(|| book.slide.linear());
    alpha.clamp(0.0, 1.0).min(slide)
}

/// What a tooltip shows.
struct Tip {
    sprite: &'static str,
    name: String,
    tag: String,
    blurb: String,
    lines: Vec<(String, String)>,
    hint: String,
    /// The colour that tints the tooltip's border and bar. None keeps the gold accent.
    accent: Option<Rgb>,
    /// A real item drawn in place of the sprite (a recipe's output).
    item: Option<Stack>,
    /// A progress bar under the lines: label, amount held, amount for the next step (gold).
    bar: Option<(String, u64, u64)>,
    /// A milestone's rewards: attribute rows with the stat's icon.
    rewards: Vec<orvale_core::hub::SlotReward>,
    /// A second tag pill beside the tag, and icon rows (glyph, name, value) under the lines.
    tag2: Option<String>,
    counts: Vec<(&'static str, String, String)>,
    /// A second progress bar in the same divider (a creature's overall progress).
    bar2: Option<(String, u64, u64)>,
    /// The progress bar's colour (a creature's colour); None is gold.
    bar_rgb: Option<Rgb>,
}

/// `p` with `beat`'s fade applied: everything painted through it fades by `beat.alpha`.
fn faded(p: &Painter, beat: Beat) -> Painter {
    let mut q = p.clone();
    q.multiply_opacity(beat.alpha);
    q
}

fn lerp(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m =
        |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t.clamp(0.0, 1.0)).round() as u8;
    [m(0), m(1), m(2)]
}

/// The pixel size of a sprite drawn `px` wide, outline included.
/// The skill glyph keys that have a profile skill, and their skills, for the colour of a glyph.
const SKILL_KEYS: [(&str, Skill); 6] = [
    ("skill_general", Skill::General),
    ("skill_combat", Skill::Combat),
    ("skill_farming", Skill::Farming),
    ("skill_fishing", Skill::Fishing),
    ("skill_mining", Skill::Mining),
    ("skill_foraging", Skill::Foraging),
];

/// The wash behind a skill tile: the glyph's own colour, so the tint matches the icon it sits behind. General gets a
/// light cream tint (its glyph is white, so the wash must be visible on the slate), Special its gold.
fn wash_of(key: &str) -> Option<Rgb> {
    match key {
        "skill_general" => Some([236, 228, 206]),
        "skill_special" => Some(orvale_core::chat_palette::Chat::Gold.rgb()),
        _ if glyph_for(key).is_some() => Some(glyph_hue(key)),
        _ => None,
    }
}

/// The pixel glyph for a key: a skill's glyph, or a Hearthbook home tile's (`glyphs::tile_code`). None for the rest.
fn glyph_for(key: &str) -> Option<&'static orvale_core::glyphs::Glyph> {
    orvale_core::glyphs::skill_glyph(key)
        // `glyph_E05B`: any glyph by its code (the Hearth Level pages use these).
        .or_else(|| key.strip_prefix("glyph_").map(orvale_core::glyphs::glyph))
        .or_else(|| orvale_core::glyphs::tile_code(key).map(orvale_core::glyphs::glyph))
        .or_else(|| orvale_core::glyphs::bestiary_code(key).map(orvale_core::glyphs::glyph))
}

/// The colour of a Hearthbook home tile's glyph (the chat colour the tile is drawn in). Chosen per tile, one colour each.
fn home_hue(key: &str) -> Option<Rgb> {
    use orvale_core::chat_palette::Chat;
    Some(match key {
        "skills" | "resume" => Chat::Red.rgb(),
        "collections" | "quests" => Chat::Gold.rgb(),
        "recipes" | "crafting" | "workbench" => Chat::Yellow.rgb(),
        "level" | "pets" => Chat::Green.rgb(),
        "calendar" | "warps" | "map" => Chat::Blue.rgb(),
        // Your Profile wears General's glyph (E05A) in General's colour, so the two read as one thing.
        "profile" => return Some(glyph_hue("skill_general")),
        "storage" => Chat::Gray.rgb(),
        "talismans" | "heirlooms" => Chat::LightPurple.rgb(),
        "options" => Chat::White.rgb(),
        _ => return None,
    })
}

/// The colour of a skill glyph: its skill's chat colour (the profile tiles' colour). Enchanting, Carpentry and Special
/// are not profile skills yet, so each gets its own chat colour.
fn glyph_hue(key: &str) -> Rgb {
    use orvale_core::chat_palette::Chat;
    match key {
        "skill_enchanting" => Chat::LightPurple.rgb(),
        "skill_carpentry" => Chat::Blue.rgb(),
        "skill_special" => Chat::Gold.rgb(),
        "skill_misc" => profile_page::misc_hue(),
        _ if key.starts_with("glyph_") => glyph_code_hue(&key[6..]),
        // The Bestiary: the paw, each family and each creature in its own chat colour.
        _ if orvale_core::hub::bestiary::colour_of(key).is_some() => {
            orvale_core::hub::bestiary::colour_of(key).unwrap_or(theme::STONE)
        }
        _ => home_hue(key).unwrap_or_else(|| {
            SKILL_KEYS
                .iter()
                .find(|(k, _)| *k == key)
                .map_or(theme::STONE, |(_, s)| profile_page::skill_hue(*s))
        }),
    }
}

/// The colour of a glyph drawn by its code: the stat glyphs wear their attribute's colour, the rest gold.
fn glyph_code_hue(code: &str) -> Rgb {
    use orvale_core::chat_palette::Chat;
    match code {
        "E010" | "E05B" => Chat::Red.rgb(),
        "E068" | "E02F" | "E030" => Chat::Green.rgb(),
        // Your Bags: Deposit All, Withdraw, the Sack of Sacks and the Flower Sack.
        "E0B0" => Chat::Yellow.rgb(),
        "E0B1" => Chat::Gold.rgb(),
        "E0B2" => Chat::Gray.rgb(),
        "E0B3" => Chat::Red.rgb(),
        _ => Chat::Gold.rgb(),
    }
}

fn sprite_size(px: f32) -> f32 {
    14.0 * px
}

/// Draw a sprite with its outline at `at` (top-left), each pixel `px` points. Grey for locked slots. The art is the
/// one the Pack's gear slots draw too (`terrane_app::menu::sprite`), so an empty slot looks the same in both.
fn sprite(p: &Painter, key: &str, at: Pos2, px: f32, grey: bool) {
    // The skill icons are Nate's own glyphs (14 by 14), drawn flat in the skill's colour at a whole-number scale, in
    // the same footprint as the 12 pixel sprite with its outline.
    if let Some(g) = glyph_for(key) {
        let hue = glyph_hue(key);
        let tint = if grey { [110, 108, 120] } else { hue };
        let cell = px.floor().max(1.0);
        // Centre the glyph's ink in the sprite's footprint (the shared helper, not a per-slot offset).
        let centre = at + Vec2::splat(sprite_size(px) / 2.0);
        terrane_app::menu::sprite::draw_mono_centred(p, g, tint, centre, cell);
        return;
    }
    let s = profile_page::icon(key).unwrap_or_else(|| sprites::get(key));
    terrane_app::menu::sprite::draw(p, s, sprites::color, at, px, grey);
}

/// `sprite`, with a soft colour halo behind a skill glyph (the large header and category icons). The halo is centred
/// on the glyph's ink, the same point `sprite` centres the glyph on, so the two line up. Other sprites are unchanged.
fn sprite_lit(p: &Painter, key: &str, at: Pos2, px: f32, grey: bool) {
    if !grey && orvale_core::glyphs::skill_glyph(key).is_some() {
        let centre = at + Vec2::splat(sprite_size(px) / 2.0);
        terrane_app::menu::sprite::draw_glow(
            p,
            centre,
            sprite_size(px) * 0.62,
            glyph_hue(key),
            0.9,
        );
    }
    sprite(p, key, at, px, grey);
}

/// The milestone star in one tint, drawn like `sprite`: the same dark outline and the same light from the top left,
/// so it has the icons' edges but takes the level's state colour.
fn star_tinted(p: &Painter, at: Pos2, px: f32, tint: Rgb) {
    let s = sprites::get("star");
    let on = |x: i32, y: i32| -> bool {
        (0..12).contains(&x) && (0..12).contains(&y) && s[y as usize].as_bytes()[x as usize] != b'.'
    };
    let cell = |x: i32, y: i32| {
        Rect::from_min_size(
            at + Vec2::new((x + 1) as f32 * px, (y + 1) as f32 * px),
            Vec2::splat(px),
        )
    };
    for y in -1..13 {
        for x in -1..13 {
            if !on(x, y) && (on(x - 1, y) || on(x + 1, y) || on(x, y - 1) || on(x, y + 1)) {
                p.rect_filled(
                    cell(x, y),
                    0.0,
                    Color32::from_rgba_unmultiplied(12, 14, 26, 235),
                );
            }
        }
    }
    for y in 0..12 {
        for x in 0..12 {
            if !on(x, y) {
                continue;
            }
            let c = if !on(x, y - 1) || !on(x - 1, y) {
                lerp(tint, [255, 250, 220], 0.28)
            } else if !on(x, y + 1) || !on(x + 1, y) {
                lerp(tint, [20, 18, 40], 0.32)
            } else {
                tint
            };
            p.rect_filled(cell(x, y), 0.0, col(c, 1.0));
        }
    }
}

/// How a raised slot is drawn.
#[derive(Clone, Copy, Default)]
struct Look {
    /// 0 at rest, 1 hovered.
    hot: f32,
    press: bool,
    /// Gold edge: worn, ready, reached.
    gold: bool,
    /// Warm face: a reached level.
    warm: bool,
    locked: bool,
    /// A locked slot still shows its item, dimmed.
    ghost: bool,
    /// A number in the bottom-right corner (Jersey 10, with a drop shadow).
    badge: Option<u32>,
    /// An edge colour shown even on a locked slot (a milestone's status).
    status: Option<Rgb>,
    /// The smaller cut a header chip uses.
    small: bool,
    /// The bigger slot the HUD's own buttons keep.
    big: bool,
    /// A skill's accent hue: a faint tint behind the icon and a thin edge. None for slots that are not skills.
    accent: Option<Rgb>,
    /// The rarity colour of a Collections slot's item. Drawn only while the slot is unlocked.
    rarity: Option<Rgb>,
}

/// A raised bevelled slot: a shadow step, a gradient face, a lit top edge, a shaded foot and an edge that
/// turns gold on hover. Returns the face after the lift.
fn raised(p: &Painter, rect: Rect, l: Look) -> Rect {
    let (cut, drop, lift_k) = if l.big {
        (CUT_BIG, DROP_BIG, LIFT_BIG)
    } else if l.small {
        (4.0, 2.0, 1.0)
    } else {
        (CUT, DROP, LIFT)
    };
    let lift = if l.press { -1.0 } else { lift_k * l.hot };
    let face = rect.translate(Vec2::new(0.0, -lift));
    plate::fill_bevel(
        p,
        rect.translate(Vec2::new(0.0, drop)),
        cut,
        col(theme::SHADE, 0.95),
    );
    let edge = if let Some(c) = l.status {
        lerp(c, theme::GLOW, l.hot)
    } else if l.gold {
        lerp(theme::EMBER, theme::GLOW, l.hot)
    } else {
        lerp(theme::STROKE, theme::GLOW, l.hot)
    };
    plate::fill_bevel(p, face, cut, col(edge, 1.0));
    let body = face.shrink(1.0);
    let (top, bottom) = if l.warm {
        ([0x5A, 0x4A, 0x3C], [0x33, 0x30, 0x40])
    } else {
        (
            lerp([0x3D, 0x44, 0x63], [0x48, 0x50, 0x74], l.hot),
            theme::PANEL,
        )
    };
    // The face: a top-to-bottom gradient, as stacked bands inside the bevel.
    let bands = 8;
    for i in 0..bands {
        let a = i as f32 / bands as f32;
        let b = (i + 1) as f32 / bands as f32;
        let band = Rect::from_min_max(
            Pos2::new(body.left(), body.top() + body.height() * a),
            Pos2::new(body.right(), body.top() + body.height() * b + 0.5),
        );
        let clip = p.with_clip_rect(band.intersect(p.clip_rect()));
        plate::fill_bevel(&clip, body, cut - 1.0, col(lerp(top, bottom, a), 1.0));
    }
    // Shaded foot. The gradient runs right up to the outer bevel: no separate top line, which read as a flat strip.
    p.line_segment(
        [
            Pos2::new(body.left() + cut, body.bottom() - 1.5),
            Pos2::new(body.right() - cut, body.bottom() - 1.5),
        ],
        Stroke::new(2.0_f32, col(theme::SHADE, 0.55)),
    );
    if l.hot > 0.01 && !l.locked {
        let w = (face.width() - 2.0 * cut) * l.hot;
        p.rect_filled(
            Rect::from_center_size(
                Pos2::new(face.center().x, face.bottom() - 3.0),
                Vec2::new(w, 3.0),
            ),
            0.0,
            col(theme::EMBER, 1.0),
        );
    }
    if let Some(rar) = l.rarity.filter(|_| l.ghost && !l.locked) {
        // A Collections slot shows its item's rarity once it is unlocked, in the same look as the Pack's slots.
        terrane_app::hud::hotbar::paint_rarity(
            p,
            face,
            cut,
            rar,
            1.0,
            terrane_app::hud::hotbar::RARITY_LOOK,
        );
    } else if let Some(a) = l.accent {
        // The skill's hue: a faint wash behind the icon, and a thin inset edge in the same hue.
        // The wash follows the slot's bevel, so its corners are cut like the slot's own.
        plate::fill_bevel(p, face.shrink(1.5), cut - 1.0, col(a, 0.12 + 0.08 * l.hot));
        plate::stroke_bevel(p, face.shrink(2.0), cut, col(a, 0.7 + 0.25 * l.hot));
    }
    face
}

/// A small padlock, centred on `at`.
fn lock(p: &Painter, at: Pos2) {
    p.rect_stroke(
        Rect::from_center_size(at + Vec2::new(0.0, -2.5), Vec2::new(5.0, 6.0)),
        0.0,
        Stroke::new(1.5_f32, col(theme::STONE_LIGHT, 0.9)),
        egui::StrokeKind::Middle,
    );
    p.rect_filled(
        Rect::from_center_size(at + Vec2::new(0.0, 2.0), Vec2::new(9.0, 7.0)),
        0.0,
        col(theme::STONE_LIGHT, 0.9),
    );
}

/// A carved progress bar with a gold fill.
fn bar(p: &Painter, r: Rect, fill: f32) {
    plate::fill_bevel(p, r, 3.0, col(theme::SHADE, 0.95));
    let f = fill.clamp(0.0, 1.0);
    if f > 0.0 {
        let inner = r.shrink(2.0);
        let fr = Rect::from_min_size(
            inner.min,
            Vec2::new((inner.width() * f).max(4.0), inner.height()),
        );
        plate::fill_bevel(p, fr, 2.0, col(theme::EMBER, 1.0));
        p.line_segment(
            [
                Pos2::new(fr.left() + 2.0, fr.top() + 0.5),
                Pos2::new(fr.right() - 2.0, fr.top() + 0.5),
            ],
            Stroke::new(1.0_f32, col(theme::FIRST_LIGHT, 0.9)),
        );
    }
    plate::stroke_bevel(p, r, 3.0, col(theme::RULE, 1.0));
}

/// Hover state for a slot: the hot amount (or forced by a capture) and whether it is hovered. While the book is
/// not live (the faces are swapping) nothing lights, so a pointer sweeping past does not flicker the slots.
fn hover(ui: &Ui, id: Id, rect: Rect, forced: bool) -> (egui::Response, f32, bool) {
    let resp = ui.interact(rect, id, sense(ui));
    let on = (resp.hovered() && live(ui)) || forced;
    let hot = if forced {
        1.0
    } else {
        ui.ctx().animate_bool_with_time(id.with("hot"), on, 0.12)
    };
    (resp, hot, on)
}

/// One icon slot, the Pack's size: the sprite, and under it a short tag (or progress pips). Its name and details are
/// in its tooltip. Returns its response.
#[allow(clippy::too_many_arguments)]
fn slot(
    ui: &Ui,
    rect: Rect,
    id: Id,
    key: &str,
    small: &str,
    pips: Option<u8>,
    look_: Look,
    forced: bool,
    beat: Beat,
    item: Option<&Stack>,
) -> (egui::Response, bool) {
    let rect = rect.translate(Vec2::new(0.0, beat.rise));
    let (resp, hot, on) = hover(ui, id, rect, forced);
    let painter = faded(ui.painter(), beat);
    let p = &painter;
    let face = raised(
        p,
        rect,
        Look {
            hot,
            press: resp.is_pointer_button_down_on(),
            ..look_
        },
    );
    // A skill glyph tile is icon only: its name and level sit in the caption under it, so the icon is centred in the
    // tile with no text or pips inside.
    let glyph = glyph_for(key).is_some();
    let has_small = !glyph && (!small.is_empty() || pips.is_some()) && look_.badge.is_none();
    let s = sprite_size(PX);
    let top = if has_small {
        face.top() + 2.0
    } else {
        face.center().y - s / 2.0
    };
    match item.filter(|_| !look_.locked || look_.ghost) {
        // A recipe shows the real item it makes, the same icon the crafting Recipe Book draws.
        Some(stack) => {
            let mut q = p.clone();
            if look_.locked {
                q.multiply_opacity(0.4);
            }
            paint_icon(
                &q,
                Rect::from_center_size(
                    Pos2::new(face.center().x, top + s / 2.0),
                    Vec2::splat(30.0),
                ),
                stack,
            )
        }
        None => sprite(
            p,
            key,
            Pos2::new(face.center().x - s / 2.0, top),
            PX,
            look_.locked,
        ),
    }
    let fade = if look_.locked { 0.55 } else { 1.0 };
    if let Some(n) = look_.badge {
        // The corner number reads like a bag stack's count: Jersey 10 in cream over a dark drop shadow.
        let font = terrane_app::menu::look::number_font(22.0);
        let text = n.to_string();
        let at = Pos2::new(face.right() - 4.0, face.bottom() - 3.0);
        let ink = col(
            if look_.locked {
                theme::MUTED
            } else {
                theme::CREAM
            },
            1.0,
        );
        p.text(
            at + Vec2::new(1.5, 1.5),
            Align2::RIGHT_BOTTOM,
            &text,
            font.clone(),
            col(theme::SHADE, 1.0),
        );
        p.text(at, Align2::RIGHT_BOTTOM, &text, font, ink);
    } else if let Some(n) = pips.filter(|_| !glyph) {
        let y = face.bottom() - 6.0;
        for i in 0..5 {
            let r = Rect::from_center_size(
                Pos2::new(face.center().x + (i as f32 - 2.0) * 8.0, y),
                Vec2::new(6.0, 3.0),
            );
            if i < n {
                p.rect_filled(r, 0.0, col(look_.accent.unwrap_or(theme::EMBER), fade));
            } else {
                p.rect_filled(r, 0.0, col(theme::SHADE, 1.0));
                p.rect_stroke(
                    r,
                    0.0,
                    Stroke::new(1.0_f32, col(theme::RULE, 1.0)),
                    egui::StrokeKind::Inside,
                );
            }
        }
    } else if !small.is_empty() && !glyph {
        // The tag shrinks to fit the slot.
        let size = 10.5;
        let w = plate::measure(p, small, body_font(size));
        let fit = ((S - 8.0) / w).min(1.0);
        plate::text(
            p,
            Pos2::new(face.center().x, face.bottom() - 7.5),
            Align2::CENTER_CENTER,
            small,
            body_font(size * fit),
            if on && !look_.locked {
                theme::GLOW
            } else {
                theme::FAINT
            },
            fade,
        );
    }
    if look_.locked {
        lock(p, Pos2::new(face.right() - 9.0, face.top() + 9.0));
    }
    (resp, on)
}

/// The Hearth Level tile: the usual slot with a ring that fills toward the next level and the level inside it. The
/// ring eases in from empty each time the book opens (`ring`, the linear progress of its fill).
fn hearth_ring(
    ui: &Ui,
    rect: Rect,
    id: Id,
    profile: &Profile,
    forced: bool,
    ring: f32,
    beat: Beat,
) -> (egui::Response, bool) {
    let rect = rect.translate(Vec2::new(0.0, beat.rise));
    let (resp, hot, on) = hover(ui, id, rect, forced);
    let painter = faded(ui.painter(), beat);
    let p = &painter;
    let face = raised(
        p,
        rect,
        Look {
            hot,
            press: resp.is_pointer_button_down_on(),
            ..Look::default()
        },
    );
    let h = hub::hearth_level(profile);
    let target = h.fill();
    let fill = target * motion::out_cubic(ring);
    let c = face.center();
    // The track, then the gold fill from twelve o'clock, clockwise.
    p.circle_stroke(c, RING_R, Stroke::new(RING_W, col(theme::SHADE, 1.0)));
    if fill > 0.002 {
        let steps = ((fill * 80.0).ceil() as usize).max(2);
        let pts: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let a = -std::f32::consts::FRAC_PI_2
                    + std::f32::consts::TAU * fill * i as f32 / steps as f32;
                c + Vec2::new(a.cos(), a.sin()) * RING_R
            })
            .collect();
        p.add(egui::Shape::line(
            pts,
            Stroke::new(RING_W, col(theme::EMBER, 1.0)),
        ));
    }
    plate::text(
        p,
        c + Vec2::new(0.0, 0.5),
        Align2::CENTER_CENTER,
        &h.level.to_string(),
        display_font(15.0),
        if on { theme::GLOW } else { theme::CREAM },
        1.0,
    );
    (resp, on)
}

fn tile_tip(t: Tile, profile: &Profile) -> Tip {
    Tip {
        tag2: None,
        counts: Vec::new(),
        bar2: None,
        bar_rgb: None,
        sprite: t.key(),
        name: t.name().into(),
        tag: hub::badge(t, profile),
        blurb: t.blurb().into(),
        lines: hub::tile_lines(t, profile),
        hint: "Click to open".into(),
        accent: None,
        item: None,
        bar: None,
        rewards: Vec::new(),
    }
}

/// The rarity of a Collections slot's item (a material, or one of its milestones), None for any other slot.
fn collection_rarity(s: &Slot) -> Option<orvale_core::gameplay::rarity::Rarity> {
    s.stack
        .as_ref()
        .filter(|_| s.opens_material.is_some() || s.hint.is_some())
        .map(orvale_core::gameplay::rarity::of)
}

fn slot_tip(s: &Slot) -> Tip {
    Tip {
        tag2: s.tag2.clone(),
        counts: s.counts.clone(),
        bar2: s.progress2.clone(),
        bar_rgb: s
            .bestiary
            .as_ref()
            .and_then(|_| orvale_core::hub::bestiary::colour_of(s.sprite)),
        sprite: s.sprite,
        name: s.name.clone(),
        tag: if let Some(r) = collection_rarity(s) {
            // A Collections tooltip names its item's rarity in the tag.
            r.name().into()
        } else if s.locked && s.bestiary.is_none() {
            "Locked".into()
        } else {
            s.tag.clone()
        },
        blurb: s.blurb.clone(),
        lines: s.lines.clone(),
        hint: if let Some(h) = s.hint {
            h
        } else if s.opens_material.is_some() {
            "Click to view!"
        } else if s.locked {
            "Not open yet"
        } else if s.opens.is_some() {
            "Click to see every level"
        } else if s.opens_material.is_some() {
            "Click to view!"
        } else {
            ""
        }
        .into(),
        accent: accent::of_sprite(s.sprite),
        item: s.stack.clone(),
        bar: s.progress.clone(),
        rewards: s.rewards.clone(),
    }
}

/// The room kept at the foot of every page for the Back and Close slots.
/// A skill's level tile on the Track page. The page's footer is a home-size tile with its name, so the three rows of
/// levels are a little smaller (44 with 4 between) to end above it.
const TRACK_S: f32 = 44.0;
const TRACK_GAP: f32 = 4.0;
const TRACK_PITCH: f32 = TRACK_S + TRACK_GAP;
/// No labels under the footer slots (Nate, 18 Dec): only the home page names its tiles, which saves a row's worth of room.
const FOOT_H: f32 = S + 4.0;
const FOOT_SLOT: f32 = S;
const FOOT_GAP: f32 = 14.0;

/// The two slots at the foot of a page, in the same raised-slot style as the HUD's buttons: Close (an X) in the centre,
/// which shuts the whole Pack, and Back (an arrow) in the slot to its left, which goes up one page, to `back`. They
/// rise in with the page's last beat.
/// One slot at the foot of a book page.
#[derive(Clone, Copy)]
enum FootSlot {
    /// An arrow that goes to the page it names.
    Back(BookPage),
    /// An X that shuts the whole Pack.
    Close,
    /// A switch icon that goes to another page; its hover label names that page.
    Switch(BookPage, &'static str),
    /// An arrow glyph that turns the page of a paged category by this much (E060 left, E061 right). False when there is
    /// no page that way: it stays in place, dimmed.
    Step(i8, bool),
    /// One tile that flips between the two pages of a category with exactly two (the two-way arrows, E069); the
    /// number is the step a click takes.
    Toggle(i8),
    /// Your Bags: put the Pack's materials into the sacks.
    Insert,
    /// Your Bags: take the sack's items out into the Pack.
    Pickup,
}

/// The two slots at the foot of a page: Back (an arrow) and Close (an X), centred as a pair.
fn footer(ui: &mut Ui, inner: Rect, back: BookPage, nav: &mut Nav, beat: Beat) {
    footer_slots(
        ui,
        inner,
        &[FootSlot::Back(back), FootSlot::Close],
        nav,
        beat,
    );
}

/// Back's glyph: Resume's arrow (E046) turned to point left. Each row of E046 read right to left.
const GO_BACK: orvale_core::glyphs::Glyph = [
    "............XX",
    "............XX",
    "........XXXXXX",
    "........XXXXXX",
    "....XXXXXXXXXX",
    "....XXXXXXXXXX",
    "XXXXXXXXXXXXXX",
    "XXXXXXXXXXXXXX",
    "....XXXXXXXXXX",
    "....XXXXXXXXXX",
    "........XXXXXX",
    "........XXXXXX",
    "............XX",
    "............XX",
];

/// Where each footer slot sits, in slot widths from the centre: Close is always the centred one, Back stands to its
/// left, and the page arrows, the page toggle and the switch stand to its right.
fn foot_offsets(slots: &[FootSlot]) -> Vec<f32> {
    let (mut left, mut right) = (-1.0_f32, 1.0_f32);
    slots
        .iter()
        .map(|s| match s {
            FootSlot::Close => 0.0,
            FootSlot::Back(_) => {
                left -= 1.0;
                left + 1.0
            }
            _ => {
                right += 1.0;
                right - 1.0
            }
        })
        .collect()
}

/// A footer slot's hue: Back green, Close red, and the arrows that page or switch aqua.
fn foot_hue(s: &FootSlot) -> Rgb {
    use orvale_core::chat_palette::Chat;
    match s {
        FootSlot::Back(_) => Chat::Green.rgb(),
        FootSlot::Close => Chat::Red.rgb(),
        FootSlot::Insert => Chat::Yellow.rgb(),
        FootSlot::Pickup => Chat::Gold.rgb(),
        _ => Chat::Aqua.rgb(),
    }
}

/// A footer button's tooltip: title, key, lines. Footer buttons carry no labels, so this is their name.
fn foot_tip(slot: &FootSlot, live: bool) -> (String, Option<&'static str>, Vec<String>) {
    match slot {
        FootSlot::Back(to) => (
            "Go Back".into(),
            None,
            vec![
                format!("Return to {}.", back_name(*to)),
                "Your place on this page is kept.".into(),
            ],
        ),
        FootSlot::Close => (
            "Close".into(),
            Some("M"),
            vec![
                "Close the Hearthbook and return to the game.".into(),
                "Everything is saved as you go.".into(),
            ],
        ),
        FootSlot::Switch(_, name) => (
            format!("Switch to {name}"),
            None,
            vec![format!("Show the {name} half of this page.")],
        ),
        FootSlot::Toggle(_) => (
            "Other Page".into(),
            None,
            vec!["Flip to the other page of this list.".into()],
        ),
        FootSlot::Step(d, _) => {
            let (t, l) = if *d < 0 {
                ("Previous Page", "Go back one page.")
            } else {
                ("Next Page", "Go forward one page.")
            };
            let mut lines = vec![l.to_string()];
            if !live {
                lines.push("There is no page that way.".into());
            }
            (t.into(), None, lines)
        }
        FootSlot::Insert => (
            "Deposit All".into(),
            None,
            vec![
                "Move every item in your Pack that a sack accepts into its sack.".into(),
                "Stops per item when a sack is full; the rest stays in your Pack.".into(),
            ],
        ),
        FootSlot::Pickup => (
            "Withdraw".into(),
            None,
            vec![
                "Take stored items back into your Pack: one sack on its page, every sack here."
                    .into(),
                "Stops when your Pack is full.".into(),
            ],
        ),
    }
}

/// The name of the page a Go Back button returns to, for its tooltip.
fn back_name(to: BookPage) -> &'static str {
    match to {
        BookPage::Main => "the Hearthbook home",
        BookPage::Tile(_) => "the previous page",
        _ => "the previous page",
    }
}

/// The slots at the foot of a page, centred as a row of Hearthbook tiles: the home row's square and name band, with the
/// name under each tile. Back (a green arrow, Resume's glyph mirrored) and Close (a red X, the cross glyph) draw their
/// glyph; the paging and switch arrows keep their line strokes. They rise in with the page's last beat.
fn footer_slots(ui: &mut Ui, inner: Rect, slots: &[FootSlot], nav: &mut Nav, beat: Beat) {
    let p = faded(ui.painter(), beat);
    let top = inner.bottom() - FOOT_H + 2.0 + beat.rise;
    let offsets = foot_offsets(slots);
    for (i, slot) in slots.iter().enumerate() {
        let left = inner.center().x + offsets[i] * (FOOT_SLOT + FOOT_GAP) - FOOT_SLOT / 2.0;
        let rect = Rect::from_min_size(Pos2::new(left, top), Vec2::splat(FOOT_SLOT));
        let mut hue = foot_hue(slot);
        // A page arrow with no page that way stays in place, dimmed and dead.
        let live = !matches!(slot, FootSlot::Step(_, false));
        if !live {
            hue = [hue[0] / 3, hue[1] / 3, hue[2] / 3];
        }
        let key = match slot {
            FootSlot::Back(_) => "Back",
            FootSlot::Close => "Close",
            FootSlot::Switch(_, _) => "Switch",
            FootSlot::Insert => "Insert",
            FootSlot::Pickup => "Pickup",
            FootSlot::Step(d, _) => {
                if *d < 0 {
                    "Previous page"
                } else {
                    "Next page"
                }
            }
            FootSlot::Toggle(_) => "Other page",
        };
        let (resp, hot, on) = hover(ui, Id::unique(("book_foot", key, i)), rect, false);
        // Every footer panel takes its glyph's hue, as the category tiles take their skill's hue.
        let face = raised(
            &p,
            rect,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                accent: Some(hue),
                ..Look::default()
            },
        );
        let c = face.center();
        // Every mark is a glyph: one flat colour from the slot's hue, the shadow drawn by the renderer.
        let mark = match slot {
            FootSlot::Back(_) => Some(&GO_BACK),
            FootSlot::Close => Some(orvale_core::glyphs::glyph("2716")),
            FootSlot::Step(d, _) => Some(orvale_core::glyphs::glyph(if *d < 0 {
                "E060"
            } else {
                "E061"
            })),
            FootSlot::Switch(_, _) | FootSlot::Toggle(_) => {
                Some(orvale_core::glyphs::glyph("E069"))
            }
            FootSlot::Insert => Some(orvale_core::glyphs::glyph("E0B0")),
            FootSlot::Pickup => Some(orvale_core::glyphs::glyph("E0B1")),
        };
        if let Some(g) = mark {
            terrane_app::menu::sprite::draw_mono_centred(&p, g, hue, c, PX.floor().max(1.0));
        }
        let held = ui
            .ctx()
            .data(|d| d.get_temp::<Option<usize>>(Id::unique("book_foot_hold")))
            .flatten()
            == Some(i);
        if (resp.hovered() && self::live(ui)) || held {
            let at = if held {
                Some(rect.center() + Vec2::new(0.0, -8.0))
            } else {
                ui.ctx().input(|x| x.pointer.hover_pos())
            };
            if let Some(at) = at {
                let (title, key, lines) = foot_tip(slot, live);
                let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
                terrane_app::hud::show_label_tip(
                    ui.ctx(),
                    &terrane_app::hud::LabelTip {
                        title: &title,
                        title_rgb: hue,
                        key,
                        lines: &lines,
                        accent: hue,
                        bar: None,
                    },
                    at,
                );
            }
        }
        if resp.clicked() && live {
            match slot {
                FootSlot::Back(to) | FootSlot::Switch(to, _) => nav.to = Some(*to),
                FootSlot::Close => nav.act = Some(BookAct::Close),
                FootSlot::Step(d, _) | FootSlot::Toggle(d) => nav.step = Some(*d),
                FootSlot::Insert => nav.bag = Some(BagAct::Insert),
                FootSlot::Pickup => nav.bag = Some(BagAct::Pickup),
            }
        }
    }
}

/// What a header reports: its icon's rectangle, and whether the pointer is on the icon or the title.
struct Head {
    icon: Rect,
    icon_on: bool,
}

/// The height of a header whose icon stands over its title (a page's), against `HEAD_H` for the one-line kind.
const HEAD_STACK_H: f32 = 70.0;

/// A header: the page icon and the page's name, centred (the icon over the name when `stacked`, side by side
/// otherwise), and the chips at the top right; a rule under it that draws in from the left.
#[allow(clippy::too_many_arguments)]
fn head(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    title: &str,
    stacked: bool,
    chips: &[(&str, String)],
    key: &str,
    rp: f32,
    hue: Option<Rgb>,
) -> Head {
    let p = ui.painter().clone();
    let cas = Cascade::new(rp, 2 + chips.len(), RISE);
    let y = inner.top() + HEAD_H / 2.0;
    let head_h = if stacked { HEAD_STACK_H } else { HEAD_H };
    // The page icon: a raised slot, which rises into place with its beat.
    let icon_beat = cas.at(0);
    let (side, px) = if stacked {
        (40.0, 2.4)
    } else {
        (26.0, PX_HEAD)
    };
    let title_font = display_font(if stacked { 19.0 } else { 20.0 });
    let tw = plate::measure(&p, title, title_font.clone());
    let icon_left = if stacked {
        inner.center().x - side / 2.0
    } else {
        inner.center().x - (side + 10.0 + tw) / 2.0
    };
    let icon_top = if stacked {
        inner.top() + 2.0
    } else {
        y - side / 2.0
    };
    let icon = Rect::from_min_size(Pos2::new(icon_left, icon_top), Vec2::splat(side))
        .translate(Vec2::new(0.0, icon_beat.rise));
    let icon_p = faded(&p, icon_beat);
    let (_, ihot, ion) = hover(
        ui,
        Id::unique("book_head_icon"),
        icon,
        book.tip == Some(HEAD_ICON),
    );
    let face = raised(
        &icon_p,
        icon,
        Look {
            hot: ihot,
            gold: true,
            small: !stacked,
            accent: hue,
            ..Look::default()
        },
    );
    let s = sprite_size(px);
    sprite_lit(
        &icon_p,
        key,
        face.center() - Vec2::splat(s / 2.0),
        px,
        false,
    );
    let (tpos, talign) = if stacked {
        (
            Pos2::new(inner.center().x, icon.bottom() + 14.0),
            Align2::CENTER_CENTER,
        )
    } else {
        (Pos2::new(icon.right() + 10.0, y), Align2::LEFT_CENTER)
    };
    reveal::words(
        &p,
        tpos,
        talign,
        title,
        title_font,
        col(theme::CREAM, 1.0),
        rp,
    );
    // Chips on the right, each one after the last, from the rightmost: a small label and its value on one line.
    let mut rx = inner.right();
    for (k, (label, value)) in chips.iter().enumerate().rev() {
        let beat = cas.at(2 + k);
        let cp = faded(&p, beat);
        let label = label.to_uppercase();
        let lw = plate::measure(&cp, &label, display_font(10.5));
        let vw = plate::measure(&cp, value, display_font(16.0));
        let w = lw + 6.0 + vw + 16.0;
        let r = Rect::from_min_size(Pos2::new(rx - w, y - 12.0), Vec2::new(w, 24.0))
            .translate(Vec2::new(0.0, beat.rise));
        plate::fill_bevel(&cp, r, SHARP_CUT, col(theme::RULE, 1.0));
        plate::fill_bevel(&cp, r.shrink(1.0), SHARP_CUT, col(theme::SHADE, 0.95));
        plate::text(
            &cp,
            Pos2::new(r.left() + 8.0, r.center().y),
            Align2::LEFT_CENTER,
            &label,
            display_font(10.5),
            theme::FAINT,
            1.0,
        );
        plate::text(
            &cp,
            Pos2::new(r.right() - 8.0, r.center().y),
            Align2::RIGHT_CENTER,
            value,
            display_font(16.0),
            theme::GLOW,
            1.0,
        );
        rx = r.left() - 8.0;
    }
    // The divider grows out from under the title as the header arrives.
    look::divider(
        &p,
        Pos2::new(inner.center().x, inner.top() + head_h + 2.0),
        inner.width() * motion::out_cubic(rp),
    );
    Head { icon, icon_on: ion }
}

/// The name a main-page cell shows under its icon.
/// The name under a main-page slot. Three tiles use a short form, so each name fits its tile at the 14 px minimum;
/// their page titles keep the full name.
fn main_name(e: Entry) -> &'static str {
    match e {
        Entry::Tile(Tile::Recipes) => "Recipes",
        Entry::Tile(Tile::Level) => "Level",
        Entry::Tile(Tile::Pets) => "Pets",
        Entry::Tile(t) => t.name(),
        Entry::Options => "Options",
        Entry::Resume => "Resume",
    }
}

/// Where the main page puts its slots in `inner`: the wide Profile slot, then every cell of `MAIN` in order. The rows
/// keep their gap while the well is short and spread out a little when it is tall.
fn main_layout(inner: Rect) -> (Rect, Vec<Rect>) {
    // Each icon row carries its name band under it. The rows share one gap that fills the well's height: the room
    // left after the profile slot, the three icon rows with their bands, the blank row and a top and bottom margin,
    // split across the three gaps. The block is then centred in the well.
    //
    // In a short well (a 720 line window) the slots give up a few points first, so a row's names never touch the slots
    // of the row under them.
    let spare = inner.height() - MAIN_TOP - MAIN_BOTTOM - BLANK_H - 3.0 * (LABEL_H + MAIN_GAP);
    let side = (spare / 4.0).floor().clamp(MAIN_SLOT_MIN, S);
    let row_h = side + LABEL_H;
    let content = side + 3.0 * row_h + BLANK_H;
    // The bottom row's names keep `MAIN_BOTTOM` clear of the well's edge (they sat on it, 10 Dec). When the well is
    // too short for every gap, the gaps close first and the block starts at the top, so nothing hangs off the bottom.
    let room = inner.height() - content - MAIN_TOP - MAIN_BOTTOM;
    let vg = (room / 3.0).clamp(GAP_MIN, GAP_MAX);
    let used = content + 3.0 * vg;
    let top =
        inner.top() + MAIN_TOP + ((inner.height() - MAIN_TOP - MAIN_BOTTOM - used) / 2.0).max(0.0);
    // Seven columns across the full width: the first row fills them, the shorter rows take the middle ones, and the
    // Profile slot spans the middle three. The column gap is the same wherever the row sits.
    let cols = MAIN_ROWS[0];
    let pitch = (inner.width() - side) / (cols as f32 - 1.0);
    let col_x = |c: usize| inner.left() + c as f32 * pitch;
    let mut y = top;
    let mid = (cols - 3) / 2;
    let profile = Rect::from_min_max(
        Pos2::new(col_x(mid), y),
        Pos2::new(col_x(mid + 2) + side, y + side),
    );
    y += side + vg;
    let mut cells = Vec::with_capacity(MAIN.len());
    for (r, &n) in MAIN_ROWS.iter().enumerate() {
        if r == MAIN_ROWS.len() - 1 {
            y += BLANK_H;
        }
        // A row centres on the middle column; an even row sits half a column over, so it centres too.
        let first = (cols - n) as f32 / 2.0;
        for c in 0..n {
            cells.push(Rect::from_min_size(
                Pos2::new(inner.left() + (first + c as f32) * pitch, y),
                Vec2::splat(side),
            ));
        }
        y += row_h + vg;
    }
    (profile, cells)
}

/// The main page: the book's name, the wide Your Profile slot, then the rows of icon slots.
fn main_view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
    hub_key: &str,
) {
    let p = ui.painter().clone();
    // Every slot is one item of the cascade: the profile slot first, then the rows in order.
    let cas = Cascade::new(rp, MAIN.len() + 1, RISE);

    let (profile_rect, cells) = main_layout(inner);
    // The wide Your Profile slot: the sprite on the left, the name and the gear line beside it.
    let big_beat = cas.at(0);
    let big = profile_rect.translate(Vec2::new(0.0, big_beat.rise));
    let bp = faded(&p, big_beat);
    let (resp, hot, on) = hover(ui, Id::unique("book_profile"), big, book.tip == Some(0));
    let face = raised(
        &bp,
        big,
        Look {
            hot,
            press: resp.is_pointer_button_down_on(),
            ..Look::default()
        },
    );
    let s = sprite_size(PX);
    sprite(
        &bp,
        "profile",
        Pos2::new(face.left() + 7.0, face.center().y - s / 2.0),
        PX,
        false,
    );
    let tx = face.left() + 7.0 + s + 6.0;
    let clip = bp.with_clip_rect(face.shrink(2.0).intersect(bp.clip_rect()));
    plate::text(
        &clip,
        Pos2::new(tx, face.center().y - 8.0),
        Align2::LEFT_CENTER,
        Tile::Profile.name(),
        display_font(15.0),
        if on { theme::GLOW } else { theme::CREAM },
        1.0,
    );
    plate::text(
        &clip,
        Pos2::new(tx, face.center().y + 9.0),
        Align2::LEFT_CENTER,
        &hub::badge(Tile::Profile, profile),
        body_font(11.5),
        theme::FAINT,
        1.0,
    );
    if on {
        *tips = Some((big, 0, tile_tip(Tile::Profile, profile)));
    }
    if resp.clicked() {
        nav.to = Some(BookPage::Tile(Tile::Profile));
    }
    // The rows under it, each centred; a gap before the last.
    for (i, &e) in MAIN.iter().enumerate() {
        {
            let rect = cells[i];
            let index = i + 1;
            let forced = book.tip == Some(index);
            let id = Id::unique(("book_cell", index));
            let beat = cas.at(index);
            let (resp, on) = match e {
                Entry::Tile(Tile::Level) => hearth_ring(
                    ui,
                    rect,
                    id,
                    profile,
                    forced,
                    book.pose.map_or_else(|| book.ring.linear(), |_| 1.0),
                    beat,
                ),
                Entry::Tile(t) => {
                    let badge = hub::badge(t, profile);
                    let small = if badge.chars().count() <= 5 {
                        badge
                    } else {
                        String::new()
                    };
                    slot(
                        ui,
                        rect,
                        id,
                        t.key(),
                        &small,
                        None,
                        Look::default(),
                        forced,
                        beat,
                        None,
                    )
                }
                Entry::Options => slot(
                    ui,
                    rect,
                    id,
                    "options",
                    "",
                    None,
                    Look::default(),
                    forced,
                    beat,
                    None,
                ),
                Entry::Resume => slot(
                    ui,
                    rect,
                    id,
                    "resume",
                    "",
                    None,
                    Look::default(),
                    forced,
                    beat,
                    None,
                ),
            };
            // The name under the icon, moving with it and lit with it.
            let lp = faded(&p, beat);
            let lr = rect.translate(Vec2::new(0.0, beat.rise));
            plate::text(
                &lp,
                Pos2::new(lr.center().x, lr.bottom() + LABEL_H / 2.0 + 1.0),
                Align2::CENTER_CENTER,
                main_name(e),
                display_font(theme::MIN_TEXT),
                if on { theme::GLOW } else { theme::CREAM },
                1.0,
            );
            if on {
                let tip = match e {
                    Entry::Tile(t) => tile_tip(t, profile),
                    Entry::Options => Tip {
                        tag2: None,
                        counts: Vec::new(),
                        bar2: None,
                        bar_rgb: None,
                        sprite: "options",
                        name: "Options".into(),
                        tag: "Settings".into(),
                        blurb: "Graphics, sound, controls and interface.".into(),
                        lines: vec![],
                        hint: "Click to open".into(),
                        accent: None,
                        item: None,
                        bar: None,
                        rewards: Vec::new(),
                    },
                    Entry::Resume => Tip {
                        tag2: None,
                        counts: Vec::new(),
                        bar2: None,
                        bar_rgb: None,
                        sprite: "resume",
                        name: "Resume".into(),
                        tag: "Close".into(),
                        blurb: "Close the Pack and step back into the world.".into(),
                        lines: vec![],
                        hint: format!("Click, or press {}", hub_key),
                        accent: None,
                        item: None,
                        bar: None,
                        rewards: Vec::new(),
                    },
                };
                *tips = Some((rect, index, tip));
            }
            if resp.clicked() {
                match e {
                    // The Map tile has no page: it shuts the Pack and opens the world map.
                    Entry::Tile(Tile::Map) => nav.act = Some(BookAct::Map),
                    Entry::Tile(t) => nav.to = Some(BookPage::Tile(t)),
                    Entry::Options => nav.act = Some(BookAct::Options),
                    Entry::Resume => nav.act = Some(BookAct::Close),
                }
            }
        }
    }
}

/// How a page is laid out and what it shows around its grid.
struct PageSpec {
    /// The tile this page belongs to (a category's parent).
    tile: Tile,
    title: String,
    key: &'static str,
    /// The header icon's tooltip. None when the header has none.
    icon_tip: Option<Tip>,
    /// A line under the header, such as "Collections > Combat".
    crumb: Option<String>,
    /// The page's accent: a category's skill hue, None for neutral.
    hue: Option<Rgb>,
    /// Where Back goes.
    back: BookPage,
    /// The one-line banner under the header, for a tile's page.
    banner: Option<Tile>,
    /// The band under each slot for its name and tag (0 for none).
    label_h: f32,
    /// The slots spread across the full width on one row (the Skills page).
    spread: bool,
    /// Slots per row. None fills rows of `COLS` from the left, or centres a single row.
    rows: Option<Vec<usize>>,
    /// Rows start at the page's left edge instead of centred (a category's items).
    align_left: bool,
    /// More rows than fit scroll with the wheel (a Recipe Book category).
    scrolls: bool,
    /// Keys the slots' ids, so two pages never share one.
    id: String,
    /// Your Bags: the footer carries Insert and Pick Up beside Back and Close.
    bag_foot: bool,
}

fn tile_spec(tile: Tile, profile: &Profile) -> PageSpec {
    let mut icon_tip = tile_tip(tile, profile);
    icon_tip.hint = "You are on this page".into();
    PageSpec {
        tile,
        title: tile.name().into(),
        key: tile.key(),
        icon_tip: Some(icon_tip),
        crumb: None,
        hue: None,
        back: BookPage::Main,
        banner: (!matches!(tile, Tile::Skills | Tile::Collections)).then_some(tile),
        label_h: match tile {
            Tile::Skills => 40.0,
            Tile::Collections | Tile::Recipes | Tile::Bestiary | Tile::Talismans => 28.0,
            _ => 0.0,
        },
        spread: matches!(tile, Tile::Skills | Tile::Talismans),
        rows: match tile {
            Tile::Skills => Some(vec![HubSkill::ALL.len()]),
            Tile::Collections => Some(vec![Cat::ALL.len()]),
            Tile::Recipes => Some(vec![4, 3]),
            // The families, then the Milestones slot, on one row (two rows push the header out of the page).
            Tile::Bestiary => Some(vec![orvale_core::gameplay::bestiary::Family::ALL.len() + 1]),
            _ => None,
        },
        align_left: false,
        scrolls: false,
        id: tile.key().into(),
        bag_foot: false,
    }
}

/// A page under Your Bags drawn with the ordinary page grid: the Sack of Sacks (`sack` None) or one sack's contents.
/// Its footer carries Insert and Pick Up, and Back goes up one page.
fn bags_spec(page: bags::Page, profile: &Profile) -> PageSpec {
    let mut spec = tile_spec(Tile::Talismans, profile);
    spec.bag_foot = true;
    spec.banner = None;
    spec.label_h = 40.0;
    spec.key = bags::SACK_OF_SACKS;
    match page {
        bags::Page::Sacks => {
            spec.title = "Sack of Sacks".into();
            spec.back = BookPage::Tile(Tile::Talismans);
            spec.id = "bags_sacks".into();
        }
        bags::Page::Sack(k) => {
            spec.title = k.name().into();
            spec.key = k.glyph();
            spec.back = BookPage::Bags(bags::Page::Sacks);
            spec.label_h = 0.0;
            spec.spread = false;
            spec.id = format!("bags_sack_{}", k.key());
        }
        bags::Page::Pouch => {}
    }
    spec
}

fn category_spec(tile: Tile, cat: Cat, profile: &Profile) -> PageSpec {
    let lines = hub::category_page(tile, cat, profile).chips;
    let tip = Tip {
        tag2: None,
        counts: Vec::new(),
        bar2: None,
        bar_rgb: None,
        sprite: cat.sprite(),
        name: cat.name().into(),
        tag: String::new(),
        blurb: cat.blurb().into(),
        lines: lines.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        hint: "You are on this page".into(),
        accent: None,
        item: None,
        bar: None,
        rewards: Vec::new(),
    };
    PageSpec {
        tile,
        title: cat.name().into(),
        key: cat.sprite(),
        icon_tip: Some(tip),
        // Collections pages carry no breadcrumb (Nate, 10 Dec); Back and Close navigate.
        crumb: (tile != Tile::Collections).then(|| format!("{} > {}", tile.name(), cat.name())),
        hue: accent::of_cat(cat),
        back: BookPage::Tile(tile),
        banner: None,
        label_h: 0.0,
        spread: false,
        rows: (tile == Tile::Collections).then(|| {
            let n = hub::category_page(tile, cat, profile).slots.len();
            let mut rows = vec![7; n / 7];
            if !n.is_multiple_of(7) {
                rows.push(n % 7);
            }
            rows
        }),
        align_left: tile != Tile::Collections,
        scrolls: tile == Tile::Recipes,
        id: format!("{}_{}", tile.key(), cat.key()),
        bag_foot: false,
    }
}

/// One Collections material's page: its five milestones in a single row, Back to the skill's materials.
fn material_spec(key: &'static str) -> PageSpec {
    let cat = orvale_core::hub::collections::cat_of(key).unwrap_or(Cat::Mining);
    let name = orvale_core::gameplay::collection::ladder_for(key).map_or(key, |(n, _)| n);
    let tip = Tip {
        tag2: None,
        counts: Vec::new(),
        bar2: None,
        bar_rgb: None,
        sprite: cat.sprite(),
        name: name.into(),
        tag: String::new(),
        blurb: format!("Every milestone of {name}."),
        lines: Vec::new(),
        hint: "You are on this page".into(),
        accent: None,
        item: orvale_core::hub::viewer::resolve(key).map(orvale_core::hub::viewer::stack_of),
        bar: None,
        rewards: Vec::new(),
    };
    PageSpec {
        tile: Tile::Collections,
        title: name.into(),
        key: cat.sprite(),
        icon_tip: Some(tip),
        crumb: None,
        hue: accent::of_cat(cat),
        back: BookPage::Category(Tile::Collections, cat),
        banner: None,
        label_h: 0.0,
        spread: false,
        rows: Some(vec![5]),
        align_left: false,
        scrolls: false,
        id: format!("material_{key}"),
        bag_foot: false,
    }
}

/// A header tooltip for a Bestiary page: its glyph, name and line.
fn beast_tip(sprite: &'static str, name: &str, blurb: &str) -> Tip {
    Tip {
        tag2: None,
        counts: Vec::new(),
        bar2: None,
        bar_rgb: None,
        sprite,
        name: name.into(),
        tag: String::new(),
        blurb: blurb.into(),
        lines: Vec::new(),
        hint: "You are on this page".into(),
        accent: orvale_core::hub::bestiary::colour_of(sprite),
        item: None,
        bar: None,
        rewards: Vec::new(),
    }
}

/// Rows of up to seven, as the Collections category pages lay out.
fn rows_of_seven(n: usize) -> Vec<usize> {
    let mut rows = vec![7; n / 7];
    if n % 7 > 0 {
        rows.push(n % 7);
    }
    rows
}

/// A Bestiary family's page: its creatures seven to a row, each named under its glyph. Back goes to the Bestiary.
fn family_spec(f: orvale_core::gameplay::bestiary::Family) -> PageSpec {
    let n = orvale_core::gameplay::bestiary::of_family(f).count();
    PageSpec {
        tile: Tile::Bestiary,
        title: f.name().into(),
        key: f.sprite(),
        icon_tip: Some(beast_tip(f.sprite(), f.name(), f.blurb())),
        crumb: None,
        hue: Some(f.colour().rgb()),
        back: BookPage::Tile(Tile::Bestiary),
        banner: None,
        label_h: 28.0,
        spread: false,
        rows: Some(rows_of_seven(n)),
        align_left: false,
        scrolls: false,
        id: format!("bestiary_{}", f.key()),
        bag_foot: false,
    }
}

/// One creature's page: its ten tiers in two rows of five. Back goes to its family.
fn mob_spec(kind: orvale_core::creatures::Kind) -> PageSpec {
    let e = orvale_core::gameplay::bestiary::entry(kind);
    PageSpec {
        tile: Tile::Bestiary,
        title: kind.name().into(),
        key: e.sprite,
        icon_tip: Some(beast_tip(e.sprite, kind.name(), e.blurb)),
        crumb: None,
        hue: Some(e.colour.rgb()),
        back: BookPage::Family(e.family),
        banner: None,
        label_h: 0.0,
        spread: false,
        rows: Some(vec![5, 5]),
        align_left: false,
        scrolls: false,
        id: format!("bestiary_mob_{}", e.sprite),
        bag_foot: false,
    }
}

/// The Bestiary Milestones page: every milestone, six to a row. Back goes to the Bestiary.
fn beast_milestones_spec() -> PageSpec {
    let n = orvale_core::gameplay::bestiary::MILESTONES as usize;
    PageSpec {
        tile: Tile::Bestiary,
        title: "Bestiary Milestones".into(),
        key: orvale_core::hub::bestiary::SPRITE,
        icon_tip: Some(beast_tip(
            orvale_core::hub::bestiary::SPRITE,
            "Bestiary Milestones",
            "A milestone every five creature tiers: Health and Hearth XP for each.",
        )),
        crumb: None,
        hue: orvale_core::hub::bestiary::colour_of(orvale_core::hub::bestiary::SPRITE),
        back: BookPage::Tile(Tile::Bestiary),
        banner: None,
        label_h: 0.0,
        spread: false,
        rows: Some(vec![n.div_ceil(2), n / 2]),
        align_left: false,
        scrolls: false,
        id: "bestiary_milestones".into(),
        bag_foot: false,
    }
}

/// The page a Bestiary slot opens.
fn beast_page(link: orvale_core::hub::bestiary::Link) -> BookPage {
    use orvale_core::hub::bestiary::Link;
    use orvale_core::hub::rewards::Of;
    match link {
        Link::Family(f) => BookPage::Family(f),
        Link::Mob(k) => BookPage::Mob(k),
        Link::Milestones => BookPage::BeastMilestones,
        Link::Tier(k, t) => BookPage::Reward(Of::Tier(k, t)),
        Link::Milestone(n) => BookPage::Reward(Of::Bestiary(n)),
    }
}

/// How many slots sit on each row of a page, from its spec.
fn page_rows(spec: &PageSpec, n: usize) -> Vec<usize> {
    if let Some(rows) = &spec.rows {
        if rows.iter().sum::<usize>() == n {
            return rows.clone();
        }
    }
    let mut out = Vec::new();
    let mut left = n;
    while left > 0 {
        let k = left.min(COLS);
        out.push(k);
        left -= k;
    }
    out
}

/// The one-line banner under a header: the page's sprite, its headline and the line under it, and a bar when the page
/// tracks progress. Drawn flat inside a lined plate so it reads as a heading, not a button.
fn banner(p: &Painter, r: Rect, tile: Tile, h: &hub::Hero) {
    plate::fill_bevel(p, r, CUT, col(theme::RULE, 0.9));
    plate::fill_bevel(p, r.shrink(1.0), CUT, col(theme::SHADE, 0.55));
    let s = sprite_size(PX_BANNER);
    sprite(
        p,
        tile.key(),
        Pos2::new(r.left() + 8.0, r.center().y - s / 2.0),
        PX_BANNER,
        false,
    );
    let x = r.left() + 8.0 + s + 10.0;
    let right = r.right() - 12.0;
    let clip = p.with_clip_rect(r.shrink(1.0).intersect(p.clip_rect()));
    plate::text(
        &clip,
        Pos2::new(x, r.center().y - 9.0),
        Align2::LEFT_CENTER,
        &h.title,
        display_font(17.0),
        theme::CREAM,
        1.0,
    );
    plate::text(
        &clip,
        Pos2::new(x, r.center().y + 10.0),
        Align2::LEFT_CENTER,
        &h.sub,
        body_font(12.5),
        theme::FAINT,
        1.0,
    );
    if let Some(f) = h.progress {
        bar(
            p,
            Rect::from_min_size(
                Pos2::new(right - 120.0, r.center().y - 4.0),
                Vec2::new(120.0, 8.0),
            ),
            f,
        );
    }
}

/// A page: its header, a crumb or a one-line banner, then its slots in rows, and the page's note under them.
fn page_view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    spec: PageSpec,
    view: hub::PageView,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let n = view.slots.len();
    let rows_len = page_rows(&spec, n);
    let rows = rows_len.len();
    let label_h = spec.label_h;
    let note_h = if view.note.is_some() { 22.0 } else { 0.0 };
    let crumb_h = match (spec.crumb.is_some(), spec.scrolls) {
        (false, _) => 0.0,
        // A scrolling page keeps its crumb to 20 so two rows of slots fit above the footer.
        (true, true) => 20.0,
        (true, false) => 22.0,
    };
    // A row is its slots and, when they have labels, the labels under them; rows are GAP apart.
    let row_h = S + label_h;
    let row_pitch = row_h + GAP;
    // A scrolling page shows only the rows that fit between its crumb and its footer.
    let (first_row, shown_rows) = if spec.scrolls && rows > 0 {
        let top_of_grid = inner.top() + HEAD_STACK_H + HEAD_GAP + crumb_h;
        // The footer slots start 3 below the top of their strip. The grid stops 4 above them, so its last label band
        // never runs under Back and Close.
        let fit = ((inner.bottom() - FOOT_H - 1.0 - top_of_grid + GAP) / row_pitch).floor();
        // A Collections category shows two rows to a page; a third row goes on the next page (Nate, 18 Dec).
        let cap = if spec.tile == Tile::Collections {
            2
        } else {
            usize::MAX
        };
        let fit = (fit.max(1.0) as usize).min(rows).min(cap);
        // Pages instead of a scroll: `fit` rows to a page, the arrows by Close turn it.
        let pages = rows.div_ceil(fit);
        book.coll_pages.set(pages);
        let pg = book.coll_page.get().min(pages - 1);
        book.coll_page.set(pg);
        (pg * fit, fit.min(rows - pg * fit))
    } else {
        (0, rows)
    };
    let grid_h = if shown_rows == 0 {
        0.0
    } else {
        shown_rows as f32 * row_h + (shown_rows as f32 - 1.0) * GAP
    };
    let top0 = inner.top() + HEAD_STACK_H + HEAD_GAP;
    let room = inner.bottom() - FOOT_H - top0;
    // The banner goes when a tall page has no room for it. Skills' counts are the header's chips.
    let banner_on = spec.banner.is_some() && BANNER_H + BANNER_GAP + grid_h + note_h <= room;
    let h = head(
        ui,
        inner,
        book,
        &spec.title,
        true,
        &view.chips,
        spec.key,
        rp,
        spec.hue,
    );
    if h.icon_on {
        if let Some(t) = spec.icon_tip {
            *tips = Some((h.icon, HEAD_ICON, t));
        }
    }
    let used = if banner_on {
        BANNER_H + BANNER_GAP
    } else {
        0.0
    } + crumb_h
        + grid_h
        + note_h;
    // A category's items start at the top; a tile's page centres its grid in the room.
    let top = if spec.align_left {
        top0
    } else {
        top0 + ((room - used) * 0.4).max(0.0)
    };
    // Items: the banner (0), each slot after it (1..), the page's note, then the footer.
    let cas = Cascade::new(rp, n + 3, RISE);
    let mut grid_top = top;
    if banner_on {
        if let Some(tile) = spec.banner {
            let b = cas.at(0);
            banner(
                &faded(ui.painter(), b),
                Rect::from_min_size(
                    Pos2::new(inner.left(), top + b.rise),
                    Vec2::new(inner.width(), BANNER_H),
                ),
                tile,
                &hub::hero(tile, profile),
            );
            grid_top += BANNER_H + BANNER_GAP;
        }
    }
    if let Some(crumb) = &spec.crumb {
        let b = cas.at(0);
        plate::text(
            &faded(ui.painter(), b),
            Pos2::new(inner.center().x, grid_top + b.rise + crumb_h / 2.0),
            Align2::CENTER_CENTER,
            crumb,
            body_font(13.0),
            spec.hue.unwrap_or(theme::GLOW),
            1.0,
        );
        grid_top += crumb_h;
    }
    let mut first = 0;
    for (r, &in_row) in rows_len.iter().enumerate() {
        if r < first_row || r >= first_row + shown_rows {
            first += in_row;
            continue;
        }
        let r = r - first_row;
        let row_w = in_row as f32 * S + (in_row as f32 - 1.0) * GAP;
        let x0 = if spec.align_left {
            inner.left()
        } else {
            inner.center().x - row_w / 2.0
        };
        // A spread row gives each slot an equal share of the full width instead.
        let share = inner.width() / in_row as f32;
        for c in 0..in_row {
            let i = first + c;
            let s = &view.slots[i];
            let left = if spec.spread {
                inner.left() + share * (c as f32 + 0.5) - S / 2.0
            } else {
                x0 + c as f32 * PITCH
            };
            let rect = Rect::from_min_size(
                Pos2::new(left, grid_top + r as f32 * row_pitch),
                Vec2::splat(S),
            );
            let look_ = Look {
                gold: s.lit,
                locked: s.locked,
                ghost: s.ghost,
                badge: s.badge,
                status: s.status,
                // Common shows nothing, as on the hotbar and bag: a grey glow read like a progress bar.
                rarity: collection_rarity(s)
                    .filter(|r| {
                        s.opens_material.is_some()
                            && *r != orvale_core::gameplay::rarity::Rarity::Common
                    })
                    .map(|r| r.colour()),
                accent: wash_of(s.sprite),
                ..Look::default()
            };
            let (resp, on) = slot(
                ui,
                rect,
                Id::unique(("book_slot", spec.id.as_str(), i)),
                s.sprite,
                if s.pips.is_some() { "" } else { &s.tag },
                s.pips,
                look_,
                book.tip == Some(i),
                cas.at(i + 1),
                s.stack.as_ref(),
            );
            if on {
                *tips = Some((rect, i, slot_tip(s)));
            }
            if label_h > 0.0 {
                let lp = faded(ui.painter(), cas.at(i + 1));
                let cx = rect.center().x;
                let dim = if s.locked { 0.5 } else { 1.0 };
                plate::text(
                    &lp,
                    Pos2::new(cx, rect.bottom() + label_h * 0.3),
                    Align2::CENTER_CENTER,
                    &s.name,
                    display_font(13.0),
                    theme::CREAM,
                    dim,
                );
                if let Some(bags::Link::Open(bags::Page::Sack(kind))) = s.bag {
                    // A sack shows its level as a roman numeral on a pill in its rarity's colour.
                    let level = orvale_core::gameplay::sack::level(profile, kind);
                    let rarity = orvale_core::gameplay::sack::rarity_of(level);
                    // Common reads as gray here (its own colour is near white, which would lose the numeral).
                    let rgb = if rarity == orvale_core::gameplay::rarity::Rarity::Common {
                        [0x8A, 0x8A, 0x92]
                    } else {
                        rarity.colour()
                    };
                    tier_pill(
                        &lp,
                        Pos2::new(cx, rect.bottom() + label_h - 11.0),
                        &s.tag,
                        rgb,
                    );
                } else {
                    plate::text(
                        &lp,
                        Pos2::new(cx, rect.bottom() + label_h * 0.7),
                        Align2::CENTER_CENTER,
                        &s.tag,
                        body_font(12.0),
                        if s.lit { theme::GLOW } else { theme::FAINT },
                        dim,
                    );
                }
            }
            if resp.clicked()
                && (!s.locked
                    || s.opens_material.is_some()
                    || s.opens_milestone.is_some()
                    || s.bestiary.is_some())
            {
                if let Some(link) = s.bag {
                    match link {
                        bags::Link::Open(page) => nav.to = Some(BookPage::Bags(page)),
                        bags::Link::Take(key) => {
                            let all = ui.input(|i| i.modifiers.shift);
                            nav.bag = Some(BagAct::Take(key, all));
                        }
                    }
                } else if let Some(link) = s.bestiary {
                    nav.to = Some(beast_page(link));
                } else if let Some(skill) = s.opens {
                    nav.to = Some(BookPage::Track(skill, 0));
                } else if let Some((key, i)) = s.opens_milestone {
                    nav.to = Some(BookPage::Reward(orvale_core::hub::rewards::Of::Milestone(
                        key, i,
                    )));
                } else if let Some(key) = s.opens_material {
                    nav.to = Some(BookPage::Material(key));
                } else if let Some(cat) = s.opens_category {
                    nav.to = Some(BookPage::Category(spec.tile, cat));
                } else if let (Tile::Recipes, Some(stack)) = (spec.tile, &s.stack) {
                    // A recipe in the Recipe Book opens in the viewer.
                    nav.to = Some(BookPage::Item(viewer::key_of(stack)));
                }
            }
        }
        first += in_row;
    }
    if let Some(note) = view.note {
        let y = grid_top + grid_h + 4.0 + note_h / 2.0;
        let b = cas.at(n + 1);
        plate::text(
            &faded(ui.painter(), b),
            Pos2::new(inner.center().x, y + b.rise),
            Align2::CENTER_CENTER,
            note,
            body_font(12.5),
            theme::FAINT,
            1.0,
        );
    }
    if (spec.tile == Tile::Collections || spec.scrolls || spec.bag_foot)
        && book.coll_pages.get() > 1
    {
        let pg = book.coll_page.get();
        let pages = book.coll_pages.get();
        let mut slots = vec![FootSlot::Back(spec.back), FootSlot::Close];
        if spec.bag_foot {
            slots.extend([FootSlot::Insert, FootSlot::Pickup]);
        }
        // Two pages flip with one two-way tile; more than two get Previous and Next, right of Close (Nate, 18 Dec).
        if pages == 2 {
            slots.push(FootSlot::Toggle(if pg == 0 { 1 } else { -1 }));
        } else {
            slots.push(FootSlot::Step(-1, pg > 0));
            slots.push(FootSlot::Step(1, pg + 1 < pages));
        }
        footer_slots(ui, inner, &slots, nav, cas.at(n + 2));
    } else if spec.bag_foot {
        let slots = [
            FootSlot::Back(spec.back),
            FootSlot::Close,
            FootSlot::Insert,
            FootSlot::Pickup,
        ];
        footer_slots(ui, inner, &slots, nav, cas.at(n + 2));
    } else {
        footer(ui, inner, spec.back, nav, cas.at(n + 2));
    }
}

/// A level badge: a roman numeral in the number face (Jersey 10) on a bevelled, outlined pill filled with the rarity's
/// colour, the way an enchant's level sits in its tooltip chip.
fn tier_pill(p: &Painter, centre: Pos2, text: &str, rgb: Rgb) {
    let font = terrane_app::menu::look::number_font(22.0);
    let w = plate::measure(p, text, font.clone()) + 14.0;
    let r = Rect::from_center_size(centre, Vec2::new(w.max(30.0), 20.0));
    plate::fill_bevel(p, r, 3.0, col(rgb, 1.0));
    plate::stroke_bevel(p, r, 3.0, col(lerp(rgb, theme::SHADE, 0.55), 1.0));
    plate::stroke_bevel(
        p,
        r.shrink(2.0),
        2.0,
        col(lerp(rgb, [255, 255, 255], 0.25), 0.55),
    );
    // The pixel font's glyphs sit about a point low in their line box: lift the ink to the pill's middle.
    let centre = centre + Vec2::new(0.0, -1.0);
    let shadow = centre + Vec2::new(1.0, 1.0);
    p.text(
        shadow,
        Align2::CENTER_CENTER,
        text,
        font.clone(),
        col(theme::SHADE, 0.9),
    );
    p.text(centre, Align2::CENTER_CENTER, text, font, Color32::WHITE);
}

/// A skill's levels: the switcher between levels 1 to 25 and 26 to 50, then the snake of levels, nine to a row, each
/// row running the other way from the one above.
fn track_view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    skill: HubSkill,
    half: u8,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let key = skill.sprite();
    let lv = skills::level(profile, skill);
    let h = head(
        ui,
        inner,
        book,
        skill.name(),
        false,
        &[
            ("Level", lv.to_string()),
            ("Max", skills::LEVEL_CAP.to_string()),
        ],
        key,
        rp,
        wash_of(key),
    );
    if h.icon_on {
        if let Some(s) = skills::overview(profile)
            .into_iter()
            .find(|s| s.opens == Some(skill))
        {
            let mut t = slot_tip(&s);
            t.hint = "You are on this skill's page".into();
            *tips = Some((h.icon, HEAD_ICON, t));
        }
    }
    let p = ui.painter().clone();
    let range = skills::half_range(half);
    // Items: the two switcher chips (0, 1), then each level.
    let cas = Cascade::new(rp, 3 + range.len(), RISE);

    // The snake: levels in order, row by row, each row running the other way from the one above.
    let row_w = COLS as f32 * TRACK_S + (COLS as f32 - 1.0) * TRACK_GAP;
    let x0 = inner.center().x - row_w / 2.0;
    let top = inner.top() + HEAD_H + HEAD_GAP + 2.0;
    let track = skills::track(profile, skill);
    let cells: Vec<Rect> = (0..range.len())
        .map(|i| {
            let (r, c) = (i / COLS, i % COLS);
            let col_ = if r % 2 == 0 { c } else { COLS - 1 - c };
            Rect::from_min_size(
                Pos2::new(x0 + col_ as f32 * TRACK_PITCH, top + r as f32 * TRACK_PITCH),
                Vec2::splat(TRACK_S),
            )
        })
        .collect();
    // The path under the slots, so the snake reads as one line from level to level.
    let path: Vec<Pos2> = cells.iter().map(|r| r.center()).collect();
    faded(&p, cas.at(2)).add(egui::Shape::line(
        path,
        Stroke::new(2.0_f32, col(theme::RULE, 0.9)),
    ));

    let pulse = ((ui.input(|i| i.time) as f32 * 3.4).sin() * 0.5 + 0.5)
        * if book.turned { 1.0 } else { 0.0 };
    if book.turned
        && track[range.clone()]
            .iter()
            .any(|l| l.state == LevelState::Current)
    {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(33));
    }
    for (i, base) in cells.iter().enumerate() {
        let idx = range.start + i;
        let l = &track[idx];
        let beat = cas.at(2 + i);
        let rect = base.translate(Vec2::new(0.0, beat.rise));
        let (resp, hot, on) = hover(
            ui,
            Id::unique(("book_lv", skill.key(), idx)),
            rect,
            book.tip == Some(idx),
        );
        let current = l.state == LevelState::Current;
        let look_ = Look {
            hot: if current { hot.max(pulse) } else { hot },
            press: resp.is_pointer_button_down_on(),
            gold: matches!(l.state, LevelState::Reached | LevelState::Current),
            warm: l.state == LevelState::Reached,
            locked: l.state == LevelState::Later,
            ..Look::default()
        };
        let lp = faded(&p, beat);
        let fade = if look_.locked { 0.5 } else { 1.0 };
        // Reached is green, the level in progress gold, and everything still locked red.
        let state_c = match l.state {
            LevelState::Reached => LEVEL_DONE,
            LevelState::Current => LEVEL_NOW,
            _ => LEVEL_LOCKED,
        };
        // Lift on hover (or press) like the other slots, then a beveled plate in the state colour.
        let lift = if look_.press { -1.0 } else { LIFT * look_.hot };
        let face = rect.translate(Vec2::new(0.0, -lift));
        let cut = 4.0;
        plate::fill_bevel(
            &lp,
            rect.translate(Vec2::new(0.0, DROP)),
            cut,
            col(theme::SHADE, 0.95),
        );
        plate::fill_bevel(&lp, face, cut, col(lerp(state_c, theme::SHADE, 0.45), 1.0));
        let body = face.shrink(1.0);
        let wash = lerp(theme::SHADE, state_c, 0.26 + 0.14 * look_.hot);
        plate::fill_bevel(&lp, body, cut - 1.0, col(wash, 1.0));
        plate::stroke_bevel(
            &lp,
            face.shrink(2.5),
            1.0,
            col(state_c, 0.55 + 0.4 * look_.hot),
        );
        // Two short lines either side of the slot grow outward on hover, in the state colour.
        if look_.hot > 0.01 {
            let cy = face.center().y;
            let reach = 4.0 * look_.hot;
            let stroke = Stroke::new(2.0_f32, col(state_c, look_.hot));
            lp.line_segment(
                [
                    Pos2::new(face.left() - 2.0 - reach, cy),
                    Pos2::new(face.left() - 2.0, cy),
                ],
                stroke,
            );
            lp.line_segment(
                [
                    Pos2::new(face.right() + 2.0, cy),
                    Pos2::new(face.right() + 2.0 + reach, cy),
                ],
                stroke,
            );
        }
        if l.milestone.is_some() {
            let star_px = 1.7;
            let s = sprite_size(star_px);
            star_tinted(
                &lp,
                Pos2::new(face.center().x - s / 2.0, face.top() + 1.0),
                star_px,
                state_c,
            );
            plate::text(
                &lp,
                Pos2::new(face.center().x, face.bottom() - 10.0),
                Align2::CENTER_CENTER,
                &l.level.to_string(),
                display_font(14.0),
                state_c,
                fade,
            );
        } else {
            plate::text(
                &lp,
                face.center(),
                Align2::CENTER_CENTER,
                &l.level.to_string(),
                display_font(19.0),
                state_c,
                fade,
            );
        }
        if look_.locked {
            lock(&lp, Pos2::new(face.right() - 8.0, face.top() + 8.0));
        }
        if on {
            *tips = Some((
                rect,
                idx,
                Tip {
                    tag2: None,
                    counts: Vec::new(),
                    bar2: None,
                    bar_rgb: None,
                    sprite: key,
                    name: format!("{} {}", skill.name(), l.level),
                    tag: match l.state {
                        LevelState::Reached => "Reached",
                        LevelState::Current => "Next level",
                        LevelState::Later => "Not reached",
                    }
                    .into(),
                    blurb: match l.milestone {
                        Some(m) => format!("Milestone: {m}."),
                        None => format!("Another step in {}.", skill.name()),
                    },
                    lines: l.lines.clone(),
                    hint: "Click to see its rewards".into(),
                    accent: Some(state_c),
                    item: None,
                    bar: None,
                    rewards: Vec::new(),
                },
            ));
        }
        if resp.clicked() {
            nav.to = Some(BookPage::Reward(orvale_core::hub::rewards::Of::Level(
                skill,
                l.level as u8,
            )));
        }
    }
    let other = 1 - half;
    footer_slots(
        ui,
        inner,
        &[
            FootSlot::Back(BookPage::Tile(Tile::Skills)),
            FootSlot::Close,
            FootSlot::Switch(
                BookPage::Track(skill, other),
                skills::HALVES[other as usize],
            ),
        ],
        nav,
        cas.at(2 + range.len()),
    );
}

impl Book {
    /// Draw the book into the Pack's well for this frame, and return what the player asked for. It is laid out in
    /// `frame.rect` at full size and clipped to `frame.clip`; it takes clicks only while `frame.live`.
    pub fn draw(
        &mut self,
        ctx: &Context,
        frame: BookFrame,
        hud: &mut Hud,
        profile: &mut Profile,
    ) -> BookAct {
        // The key that opens the book, as the player bound it (Settings). The Resume tip names it.
        let hub_key = hud.hub_key.clone();
        // A right-click on a recipe in the crafting window turns the book to that item's page.
        if let Some(key) = hud.book_jump.take() {
            if key == terrane_app::hud::BENCH_JUMP {
                // The crafting table: the book opens on its Workbench page.
                self.go(BookPage::Tile(Tile::Crafting));
            } else if let Some(q) = orvale_core::hub::quests::ALL.iter().find(|q| q.key == key) {
                // A scripted `quest open <key>`: the Quests page with that quest's window open.
                self.go(BookPage::Tile(Tile::Quests));
                self.show_quest(q.key, true);
            } else if let Some(key) = orvale_core::hub::viewer::resolve(key) {
                self.go(BookPage::Item(key));
            }
        }
        let dt = ctx.input(|i| i.stable_dt).min(0.1);
        if self.pose.is_none() {
            self.slide.step(dt);
            // The ring waits for the well to be open, so its fill is seen.
            if frame.alpha > 0.5 {
                self.ring.step(dt);
            }
            if self.slide.moving() || self.ring.moving() {
                ctx.request_repaint();
            }
        }
        hub::set_now(self.time);
        ctx.data_mut(|d| d.insert_temp(Id::unique("book_live"), frame.live));
        let rp = reveal_p(self, frame.alpha);
        let inner = frame.rect.shrink2(Vec2::new(PAD_X, PAD_Y));
        let mut nav = Nav::default();
        let mut tips: Tips = None;
        // The wheel steps a category with more rows than fit, one row a notch.
        if frame.live
            && matches!(
                self.page,
                BookPage::Category(Tile::Recipes, _) | BookPage::Tile(Tile::Recipes)
            )
        {
            let over = ctx
                .pointer_hover_pos()
                .is_some_and(|pos| frame.rect.contains(pos));
            if over {
                let acc = self.scroll_acc.get() + ctx.input(|i| i.smooth_scroll_delta.y);
                let steps = (acc / SCROLL_STEP).trunc();
                self.scroll_acc.set(acc - steps * SCROLL_STEP);
                if steps != 0.0 {
                    let top = self.coll_pages.get().max(1) as f32 - 1.0;
                    let next = (self.coll_page.get() as f32 - steps).clamp(0.0, top);
                    self.coll_page.set(next as usize);
                }
            }
        }
        // On an item page the wheel turns the recipe cards, one a notch.
        if frame.live && matches!(self.page, BookPage::Item(_)) {
            let over = ctx
                .pointer_hover_pos()
                .is_some_and(|pos| frame.rect.contains(pos));
            if over {
                let acc = self.scroll_acc.get() + ctx.input(|i| i.smooth_scroll_delta.y);
                let steps = (acc / SCROLL_STEP).trunc();
                self.scroll_acc.set(acc - steps * SCROLL_STEP);
                if steps != 0.0 {
                    let next = (self.viewer.card.get() as f32 - steps).max(0.0) as usize;
                    self.viewer.card.set(next);
                    self.viewer.changed();
                }
            }
        }
        let book: &Book = self;
        // The Your Profile page gives the Pack a cutout for the player figure; every other page gives none.
        let mut figure = None;
        // The search box has the keyboard: the game must not also play the keys typed into it.
        let mut typing = false;
        let creative = hud.creative_mode;
        egui::Area::new(Id::unique("hud_book"))
            .fixed_pos(frame.rect.min)
            .order(Order::Middle)
            .fade_in(false)
            .show(ctx, |ui| {
                ui.set_clip_rect(frame.clip.intersect(ui.clip_rect()));
                ui.set_min_size(frame.rect.size());
                ui.set_opacity(frame.alpha.clamp(0.0, 1.0));
                match book.page {
                    BookPage::Main => {
                        main_view(ui, inner, book, profile, rp, &mut nav, &mut tips, &hub_key)
                    }
                    BookPage::Tile(Tile::Profile) => {
                        figure = Some(profile::view(ui, inner, book, hud, profile, rp, &mut nav));
                    }
                    BookPage::Attrs(skill) => {
                        profile::attrs_view(ui, inner, book, profile, skill, rp, &mut nav);
                    }
                    BookPage::Misc => {
                        profile::misc_view(ui, inner, book, profile, rp, &mut nav);
                    }
                    BookPage::Tile(Tile::Crafting) => {
                        workbench::view(ui, inner, book, hud, profile, rp, &mut nav, &mut tips)
                    }
                    BookPage::Tile(Tile::Calendar) => {
                        calendar::view(ui, inner, book, profile, rp, &mut nav, &mut tips)
                    }
                    BookPage::Tile(Tile::Level) => {
                        level::home(ui, inner, book, profile, rp, &mut nav, &mut tips)
                    }
                    BookPage::Level(level::Lv::Climb) => {
                        level::climb(ui, inner, book, profile, rp, &mut nav, &mut tips)
                    }
                    BookPage::Level(level::Lv::Group(i)) => {
                        level::group(ui, inner, book, profile, i, rp, &mut nav)
                    }
                    BookPage::Level(level::Lv::Rewards) => {
                        level::rewards_home(ui, inner, book, profile, rp, &mut nav, &mut tips)
                    }
                    BookPage::Level(level::Lv::Kind(i)) => {
                        level::kind(ui, inner, book, profile, i, rp, &mut nav, &mut tips)
                    }
                    BookPage::Level(level::Lv::Journey(i)) => {
                        level::journey(ui, inner, book, profile, i, rp, &mut nav, &mut tips)
                    }
                    BookPage::Tile(Tile::Quests) => {
                        profile.guide |= orvale_core::hub::first_hour::OPENED_QUESTS;
                        quests::view(ui, inner, book, profile, rp, &mut nav, &mut tips)
                    }
                    BookPage::Tile(Tile::Pets) => {
                        companions::view(ui, inner, book, hud, profile, rp, &mut nav, &mut tips)
                    }
                    BookPage::Tile(Tile::Talismans) => {
                        // Your Bags: pick the Talismans pouch or the Sack of Sacks.
                        let spec = tile_spec(Tile::Talismans, profile);
                        let view = bags::home(profile);
                        page_view(
                            ui, inner, book, profile, spec, view, rp, &mut nav, &mut tips,
                        )
                    }
                    BookPage::Bags(bags::Page::Pouch) => {
                        talismans::view(ui, inner, book, hud, profile, rp, &mut nav, &mut tips)
                    }
                    BookPage::Bags(bags::Page::Sacks) => {
                        let spec = bags_spec(bags::Page::Sacks, profile);
                        let view = bags::sacks(profile);
                        page_view(
                            ui, inner, book, profile, spec, view, rp, &mut nav, &mut tips,
                        )
                    }
                    BookPage::Bags(bags::Page::Sack(kind)) => {
                        let mut spec = bags_spec(bags::Page::Sack(kind), profile);
                        let mut view = bags::sack(profile, kind);
                        // Two rows of seven a page, so the footer's four slots clear them; the arrows by Close turn it.
                        let per = 7 * 2;
                        let pages = view.slots.len().div_ceil(per).max(1);
                        book.coll_pages.set(pages);
                        let pg = book.coll_page.get().min(pages - 1);
                        book.coll_page.set(pg);
                        view.slots = view.slots.into_iter().skip(pg * per).take(per).collect();
                        spec.rows = Some(rows_of_seven(view.slots.len()));
                        spec.id = format!("{}_p{pg}", spec.id);
                        page_view(
                            ui, inner, book, profile, spec, view, rp, &mut nav, &mut tips,
                        )
                    }
                    BookPage::Tile(Tile::Recipes) => {
                        typing = viewer::home(
                            ui, inner, book, profile, creative, rp, &mut nav, &mut tips,
                        );
                    }
                    BookPage::Item(key) => {
                        viewer::item(
                            ui, inner, book, profile, creative, key, rp, &mut nav, &mut tips,
                        );
                    }
                    BookPage::Tile(t) => {
                        let spec = tile_spec(t, profile);
                        let view = hub::page(t, profile);
                        page_view(
                            ui, inner, book, profile, spec, view, rp, &mut nav, &mut tips,
                        )
                    }
                    BookPage::Track(s, h) => {
                        track_view(ui, inner, book, profile, s, h, rp, &mut nav, &mut tips)
                    }
                    BookPage::Material(key) => match hub::material_page(key, profile) {
                        Some(view) => {
                            let spec = material_spec(key);
                            page_view(
                                ui, inner, book, profile, spec, view, rp, &mut nav, &mut tips,
                            )
                        }
                        None => nav.to = Some(BookPage::Main),
                    },
                    BookPage::Reward(of) => {
                        rewards::view(ui, inner, book, profile, of, rp, &mut nav, &mut tips)
                    }
                    BookPage::Family(f) => {
                        let view = orvale_core::hub::bestiary::family(profile, f);
                        page_view(
                            ui,
                            inner,
                            book,
                            profile,
                            family_spec(f),
                            view,
                            rp,
                            &mut nav,
                            &mut tips,
                        )
                    }
                    BookPage::Mob(k) => {
                        let view = orvale_core::hub::bestiary::mob(profile, k);
                        page_view(
                            ui,
                            inner,
                            book,
                            profile,
                            mob_spec(k),
                            view,
                            rp,
                            &mut nav,
                            &mut tips,
                        )
                    }
                    BookPage::BeastMilestones => {
                        let view = orvale_core::hub::bestiary::milestones(profile);
                        page_view(
                            ui,
                            inner,
                            book,
                            profile,
                            beast_milestones_spec(),
                            view,
                            rp,
                            &mut nav,
                            &mut tips,
                        )
                    }
                    BookPage::Category(t, c) => {
                        let mut spec = category_spec(t, c, profile);
                        let mut view = hub::category_page(t, c, profile);
                        if t == Tile::Collections {
                            // Two rows of seven a page (Nate, 18 Dec); the switcher right of Close turns it.
                            let per = 7 * 2;
                            let pages = view.slots.len().div_ceil(per).max(1);
                            book.coll_pages.set(pages);
                            let pg = book.coll_page.get().min(pages - 1);
                            book.coll_page.set(pg);
                            view.slots = view.slots.into_iter().skip(pg * per).take(per).collect();
                            spec.rows = Some(rows_of_seven(view.slots.len()));
                            spec.id = format!("{}_p{pg}", spec.id);
                        }
                        page_view(
                            ui, inner, book, profile, spec, view, rp, &mut nav, &mut tips,
                        )
                    }
                }
            });
        // The figure is drawn only with liquid glass, as the Pack's own cutout is: the solid panel would cover it.
        hud.preview_rect = figure.filter(|_| terrane_app::menu::liquid::on(ctx));
        hud.menu_typing = typing && frame.live;
        ctx.data_mut(|d| {
            d.insert_temp(
                Id::unique("book_foot_hold"),
                self.tip
                    .and_then(|t| t.checked_sub(FOOT_TIP))
                    .filter(|i| *i < 8),
            )
        });
        if frame.live {
            tooltip(ctx, self.tip.is_some(), format!("{:?}", self.page), tips);
        } else {
            tooltip(ctx, false, String::new(), None);
        }
        if let Some(act) = nav.bench.take() {
            self.bench.apply(act, hud, profile);
        }
        if let Some(act) = nav.bag.take() {
            use orvale_core::gameplay::sack;
            let only = match self.page {
                BookPage::Bags(bags::Page::Sack(k)) => Some(k),
                _ => None,
            };
            match act {
                BagAct::Insert => {
                    // On one sack's page Insert fills that sack; on the Sack of Sacks it fills all five.
                    sack::insert_inventory(profile, only);
                }
                BagAct::Pickup => {
                    sack::pickup_all(profile, only);
                }
                BagAct::Take(key, all) => {
                    let n = if all {
                        u32::MAX
                    } else {
                        orvale_core::gameplay::inventory::stack_limit(key)
                    };
                    sack::take(profile, key, n);
                }
            }
        }
        if let Some(i) = nav.emblem.take() {
            profile.hearth.emblem = Some(i);
        }
        if let Some(key) = nav.quest_track.take() {
            orvale_core::hub::quests::toggle_track(profile, key);
        }
        if let Some((key, on)) = nav.star.take() {
            profile.collections.set_favourite(key, on);
        }
        // "Fill the Pack grid": the Pack turns back to its gear face with the crafting window open and the grid filled
        // for the recipe (or, when the bag is short, the recipe picked so the window shows what is missing).
        if let Some((key, max)) = nav.pack_fill.take() {
            if let Some(r) = orvale_core::gameplay::recipe::by_key(key) {
                terrane_app::hud::craft::fill_pack(hud, profile, &r, max);
                hud.craft_open = true;
                hud.set_book_open(false);
            }
        }
        if let Some(d) = nav.step {
            let top = self.coll_pages.get().max(1) - 1;
            self.coll_page
                .set((self.coll_page.get() as i64 + d as i64).clamp(0, top as i64) as usize);
        }
        if let Some(page) = nav.to {
            self.go(page);
        }
        nav.act.unwrap_or(BookAct::None)
    }
}

/// The height of a tooltip's reward rows: a "Rewards" title unless the rows open with their own heading, a heading
/// row 26 and every other row 22.
fn rewards_height(rows: &[orvale_core::hub::SlotReward]) -> f32 {
    use orvale_core::hub::SlotReward;
    if rows.is_empty() {
        return 0.0;
    }
    let title = if matches!(rows[0], SlotReward::Head(_) | SlotReward::HeadCentre(_)) {
        0.0
    } else {
        26.0
    };
    title
        + rows
            .iter()
            .map(|r| match r {
                SlotReward::Head(_) | SlotReward::HeadCentre(_) => 26.0,
                _ => 22.0,
            })
            .sum::<f32>()
}

/// The tooltip for the hovered slot: a bevelled plate with a gold outer border, an inner lined border and a
/// gold bar down its left side. It unrolls from the top, fades in and slides toward the slot. The reveal
/// restarts whenever the hovered slot changes.
fn tooltip(ctx: &Context, forced: bool, page_key: String, tip: Tips) {
    let key = Id::unique("hub_tip_state");
    let Some((anchor, index, t)) = tip else {
        ctx.data_mut(|d| d.remove::<(u64, f64)>(key));
        return;
    };
    let who = Id::unique((&page_key, index)).value();
    let e = terrane_app::menu::tooltip::timed_reveal(ctx, key, who, forced, TIP_TIME);
    let lay = ctx.layer_painter(egui::LayerId::new(
        Order::Tooltip,
        Id::unique("hub_tip_layer"),
    ));
    // A blurb with chat colour codes (a creature's "&a15 Zombies&f") is drawn tagged, the rest plain.
    let tagged_blurb = t.blurb.contains('&');
    let blurb = if tagged_blurb {
        crate::hud_tip::tagged_galley(&lay, &t.blurb, 14.5, TIP_W - 44.0, theme::CREAM)
    } else {
        lay.layout(
            t.blurb.clone(),
            body_font(14.5),
            Color32::WHITE,
            TIP_W - 44.0,
        )
    };
    let rows = t.lines.len() as f32;
    let h = 20.0
        + FRAME
        + 20.0
        + blurb.size().y
        + 10.0
        + rows * 26.0
        + if t.counts.is_empty() {
            0.0
        } else {
            26.0 + 22.0 * t.counts.len() as f32
        }
        + rewards_height(&t.rewards)
        + t.bar.as_ref().map_or(0.0, |(l, h, n)| {
            (if t.bar2.is_some() { 6.0 } else { 0.0 })
                + crate::hud_tip_bar::tip_progress_height(&collection_bar(
                    l,
                    *h,
                    *n,
                    &t.hint,
                    t.bar2.as_ref(),
                    t.bar_rgb.unwrap_or(theme::GLOW),
                ))
        })
        + if t.bar.is_some() {
            0.0
        } else if t.hint.is_empty() {
            10.0
        } else {
            38.0
        };
    let screen = ctx.content_rect();
    // Follow the cursor, below and to its right; flip to the left or above near an edge. A capture has no
    // cursor, so it sits beside the slot.
    let pointer = if forced {
        None
    } else {
        ctx.pointer_hover_pos()
    };
    let (x, y) = match pointer {
        Some(m) => {
            // Follows the pointer with the shared easing, flipped and clamped at the screen edge.
            let at = terrane_app::menu::tooltip::follow_pos(
                ctx,
                Id::unique("hub_tip_pos"),
                m,
                Vec2::new(TIP_W, h),
                TIP_CURSOR,
            );
            (at.x, at.y)
        }
        None => {
            let right = anchor.right() + 14.0 + TIP_W < screen.right() - 8.0;
            let x = if right {
                anchor.right() + 14.0 - 10.0 * (1.0 - e)
            } else {
                anchor.left() - 14.0 - TIP_W + 10.0 * (1.0 - e)
            };
            (
                x,
                anchor
                    .top()
                    .min(screen.bottom() - h - 10.0)
                    .max(screen.top() + 8.0),
            )
        }
    };
    let x = x.clamp(
        screen.left() + 8.0,
        (screen.right() - TIP_W - 8.0).max(screen.left() + 8.0),
    );
    let full = Rect::from_min_size(Pos2::new(x, y), Vec2::new(TIP_W, h));
    let shown = Rect::from_min_max(
        full.min,
        Pos2::new(full.right() + 2.0, full.top() + (h + DROP) * e + 1.0),
    );
    let p = ctx
        .layer_painter(egui::LayerId::new(
            Order::Tooltip,
            Id::unique("hub_tip_layer"),
        ))
        .with_clip_rect(shown);
    let a = e;
    // A Collections tooltip (its item has a bar or rewards) takes its item's rarity: the frame, the corner ornaments and
    // the title, as the item's own tooltip draws them.
    let rarity = t
        .item
        .as_ref()
        .filter(|_| t.bar.is_some() || !t.rewards.is_empty())
        .map(orvale_core::gameplay::rarity::of);
    let acc = rarity.map_or(t.accent.unwrap_or(theme::EMBER), |r| r.colour());
    let title_rgb = rarity.map_or(theme::GLOW, |r| {
        terrane_app::menu::tooltip::mix(r.colour(), [255, 255, 255], 0.38)
    });
    terrane_app::menu::plate::tooltip_plate(&p, full, a, acc, acc);
    if let Some(r) = rarity {
        crate::hud_tip_frame::ornaments(&p, full, r);
    }
    // No side bar: the bevelled border in the tooltip's hue carries the accent, and the title's own rule marks the head.
    let x0 = full.left() + 22.0;
    let mut cy = full.top() + 18.0;
    // The preview is the item tooltips' frame: a dark fill, a gloss, a light outline and an inner accent line.
    let s = FRAME;
    let frame = Rect::from_min_size(Pos2::new(x0 - 3.0, cy - 2.0), Vec2::splat(FRAME));
    {
        let dark = terrane_app::menu::tooltip::mix(acc, [0, 0, 0], 0.62);
        let light = terrane_app::menu::tooltip::mix(acc, [255, 255, 255], 0.38);
        terrane_app::menu::plate::fill_bevel(&p, frame, 6.0, col(dark, a));
        p.rect_filled(
            Rect::from_min_max(
                frame.min + Vec2::splat(3.0),
                Pos2::new(frame.right() - 3.0, frame.center().y),
            ),
            0.0,
            Color32::from_white_alpha((20.0 * a) as u8),
        );
        terrane_app::menu::plate::stroke_bevel(&p, frame, 6.0, col(light, a));
        terrane_app::menu::plate::stroke_bevel(&p, frame.shrink(3.0), 4.0, col(acc, a));
    }
    match &t.item {
        Some(stack) => paint_icon(&p, frame.shrink(7.0), stack),
        None => sprite(
            &p,
            t.sprite,
            frame.center() - Vec2::splat(sprite_size(PX_TIP) / 2.0),
            PX_TIP,
            false,
        ),
    }
    // A creature's name wears its family's colour.
    let name_rgb = t
        .tag2
        .as_deref()
        .and_then(|n| {
            orvale_core::gameplay::bestiary::Family::ALL
                .into_iter()
                .find(|f| f.name() == n)
        })
        .map_or(title_rgb, |f| f.colour().rgb());
    plate::text(
        &p,
        Pos2::new(x0 + s + 4.0, cy + 11.0),
        Align2::LEFT_CENTER,
        &t.name,
        display_font(19.0),
        name_rgb,
        a,
    );
    // The kind label is the toolkit's bevelled pill, the same as the rarity and kind pills on every tooltip.
    let tag = t.tag.to_uppercase();
    let pill_w = terrane_app::menu::tooltip::pill_width(&p, &tag, false);
    let pill_rect =
        Rect::from_min_size(Pos2::new(x0 + s + 4.0, cy + 24.0), Vec2::new(pill_w, 17.0));
    // With a second pill (a creature's family) the tier wears the title's colour and the family the accent.
    let tier_c = if t.tag2.is_some() { title_rgb } else { acc };
    let ink = terrane_app::menu::tooltip::mix(tier_c, [255, 255, 255], 0.9);
    let dark = terrane_app::menu::tooltip::mix(tier_c, [0, 0, 0], 0.6);
    terrane_app::menu::tooltip::pill(&p, pill_rect, &tag, tier_c, ink, dark);
    if let Some(t2) = &t.tag2 {
        let t2 = t2.to_uppercase();
        let w2 = terrane_app::menu::tooltip::pill_width(&p, &t2, false);
        let r2 = Rect::from_min_size(
            Pos2::new(pill_rect.right() + 6.0, cy + 24.0),
            Vec2::new(w2, 17.0),
        );
        let ink2 = terrane_app::menu::tooltip::mix(acc, [255, 255, 255], 0.9);
        let dark2 = terrane_app::menu::tooltip::mix(acc, [0, 0, 0], 0.6);
        terrane_app::menu::tooltip::pill(&p, r2, &t2, acc, ink2, dark2);
    }
    cy += FRAME + 10.0;
    let bh = blurb.size().y;
    if tagged_blurb {
        p.galley(Pos2::new(x0, cy), blurb, Color32::WHITE);
    } else {
        p.galley_with_override_text_color(Pos2::new(x0, cy), blurb, col(theme::CREAM, a));
    }
    cy += bh + 8.0;
    for (k_, v) in &t.lines {
        if !k_.is_empty() {
            p.line_segment(
                [Pos2::new(x0, cy), Pos2::new(full.right() - 22.0, cy)],
                Stroke::new(1.0_f32, col(theme::RULE, 0.7 * a)),
            );
        }
        plate::text(
            &p,
            Pos2::new(x0, cy + 13.0),
            Align2::LEFT_CENTER,
            k_,
            body_font(terrane_app::menu::tooltip::LINE_SIZE),
            theme::MUTED,
            a,
        );
        if v.contains('&') {
            // Chat colour codes (`&8+&b5 Hearth XP`): drawn tagged, right-aligned.
            let g = crate::hud_tip::tagged_galley(
                &p,
                v,
                terrane_app::menu::tooltip::LINE_SIZE,
                f32::INFINITY,
                theme::CREAM,
            );
            let at = Pos2::new(
                full.right() - 22.0 - g.size().x,
                cy + 13.0 - g.size().y / 2.0,
            );
            p.galley(at, g, Color32::WHITE);
        } else {
            let gold = v.starts_with(|c: char| c.is_ascii_digit() || c == '+');
            // A long value (a skill's "The Combat button by the plaza") shrinks to the room the key label leaves, so
            // it never runs over the key on the same row. It shrinks by at most 30%.
            let size = terrane_app::menu::tooltip::LINE_SIZE;
            let key_w = lay
                .layout_no_wrap(k_.clone(), body_font(size), col(theme::MUTED, 1.0))
                .size()
                .x;
            let room = (full.right() - 22.0) - (x0 + key_w + 14.0);
            let val_w = lay
                .layout_no_wrap(v.clone(), body_font(size), col(theme::CREAM, 1.0))
                .size()
                .x;
            let size = if room > 0.0 && val_w > room {
                (size * room / val_w).max(size * 0.7)
            } else {
                size
            };
            plate::text(
                &p,
                Pos2::new(full.right() - 22.0, cy + 13.0),
                Align2::RIGHT_CENTER,
                v,
                body_font(size),
                if gold { theme::EMBER } else { theme::CREAM },
                a,
            );
        }
        cy += 26.0;
    }
    if !t.counts.is_empty() {
        let right = full.right() - 22.0;
        // The heading above the icon rows: `[ Stats ]` on the dividers' fading rule.
        crate::hud_tip_bar::heading_divider(
            &p,
            x0,
            right,
            cy,
            "&aStats",
            orvale_core::chat_palette::Chat::Green.rgb(),
            a,
        );
        cy += 26.0;
        for (code, name, value) in &t.counts {
            use orvale_core::chat_palette::Chat;
            let c = if *code == "E026" {
                Chat::Red
            } else {
                Chat::Gray
            }
            .rgb();
            let rgb = Color32::from_rgb(c[0], c[1], c[2]);
            terrane_app::menu::tooltip::stat_row(
                &p,
                x0,
                cy,
                orvale_core::glyphs::glyph(code),
                x0 + 22.0,
                name,
                rgb,
                &[(value.clone(), rgb)],
                right,
            );
            cy += 22.0;
        }
    }
    if !t.rewards.is_empty() {
        use orvale_core::hub::SlotReward;
        let right = full.right() - 22.0;
        if !matches!(
            t.rewards[0],
            SlotReward::Head(_) | SlotReward::HeadCentre(_)
        ) {
            // "Rewards" sits in the shared divider, `[ Rewards ]` with a fading rule either side, centred.
            crate::hud_tip_bar::heading_divider(
                &p,
                x0,
                right,
                cy,
                "&6Rewards",
                orvale_core::chat_palette::Chat::Gold.rgb(),
                a,
            );
            cy += 26.0;
        }
        for r in &t.rewards {
            match r {
                SlotReward::Head(text) => {
                    // A section of its own ("Zombie Bonuses", "Tier V Rewards"): a rule, then the heading in green.
                    p.line_segment(
                        [Pos2::new(x0, cy), Pos2::new(right, cy)],
                        Stroke::new(1.0_f32, col(theme::RULE, 0.7 * a)),
                    );
                    plate::text(
                        &p,
                        Pos2::new(x0, cy + 13.0),
                        Align2::LEFT_CENTER,
                        text,
                        body_font(terrane_app::menu::tooltip::LINE_SIZE),
                        orvale_core::chat_palette::Chat::Green.rgb(),
                        a,
                    );
                    cy += 26.0;
                    continue;
                }
                SlotReward::Line(text) if text.contains('\u{E062}') => {
                    // "before -> after": the arrow is a pixel glyph, drawn between two tagged runs.
                    let (a, b) = text.split_once('\u{E062}').unwrap_or((text, ""));
                    let size = terrane_app::menu::tooltip::LINE_SIZE;
                    let ga = crate::hud_tip::tagged_galley(
                        &p,
                        a.trim_end(),
                        size,
                        f32::INFINITY,
                        theme::CREAM,
                    );
                    let wa = ga.size().x;
                    p.galley(Pos2::new(x0 + 22.0, cy + 2.0), ga, Color32::WHITE);
                    let ax = x0 + 22.0 + wa + 4.0;
                    terrane_app::menu::sprite::draw_mono(
                        &p,
                        orvale_core::glyphs::glyph("E062"),
                        crate::hud_tip_compare::tone(1.0),
                        Pos2::new(ax, cy + 3.0),
                        1.0,
                    );
                    let gb = crate::hud_tip::tagged_galley(
                        &p,
                        b.trim_start(),
                        size,
                        f32::INFINITY,
                        theme::CREAM,
                    );
                    p.galley(Pos2::new(ax + 14.0 + 3.0, cy + 2.0), gb, Color32::WHITE);
                }
                SlotReward::Line(text) => {
                    let g = crate::hud_tip::tagged_galley(
                        &p,
                        text,
                        terrane_app::menu::tooltip::LINE_SIZE,
                        right - x0 - 22.0,
                        theme::CREAM,
                    );
                    p.galley(Pos2::new(x0 + 22.0, cy + 2.0), g, Color32::WHITE);
                }
                SlotReward::Stat { stat, name, amount } => {
                    let c = Color32::from_rgb(0, 0, 0);
                    let rgb = orvale_core::profile_page::tint(stat.info().name);
                    let _ = c;
                    terrane_app::menu::tooltip::stat_row(
                        &p,
                        x0,
                        cy,
                        stat.icon(),
                        x0 + 22.0,
                        name,
                        Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                        &[(
                            format!("+{}", crate::hud_tip_bar::commas(u64::from(*amount))),
                            Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                        )],
                        right,
                    );
                }
                SlotReward::StatGain { stat, name, amount } => {
                    let rgb = orvale_core::profile_page::tint(stat.info().name);
                    let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                    terrane_app::menu::tooltip::stat_row(
                        &p,
                        x0,
                        cy,
                        stat.icon(),
                        x0 + 22.0,
                        name,
                        c,
                        &[(
                            format!("+{}", crate::hud_tip_bar::commas(u64::from(*amount))),
                            c,
                        )],
                        right,
                    );
                }
                SlotReward::StatStep {
                    stat,
                    name,
                    from,
                    to,
                } => {
                    let rgb = orvale_core::profile_page::tint(stat.info().name);
                    crate::hud_tip_compare::paint_step_row(
                        &p,
                        x0,
                        cy,
                        stat.icon(),
                        x0 + 22.0,
                        name,
                        Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                        *from,
                        *to,
                        right,
                    );
                }
                SlotReward::Recipe(name) => {
                    let g = crate::hud_tip::tagged_galley(
                        &p,
                        &format!("&9{name} &7Recipe"),
                        terrane_app::menu::tooltip::LINE_SIZE,
                        f32::INFINITY,
                        theme::CREAM,
                    );
                    p.galley(Pos2::new(x0 + 22.0, cy + 2.0), g, Color32::WHITE);
                }
                SlotReward::HearthXpStep { from, to } => {
                    crate::hud_tip_compare::paint_hearth_xp_step_row(
                        &p,
                        x0,
                        cy,
                        x0 + 22.0,
                        *from,
                        *to,
                        right,
                    );
                }
                SlotReward::HearthXpRow(n) => {
                    crate::hud_tip_compare::paint_hearth_xp_row(&p, x0, cy, x0 + 22.0, *n, right);
                }
                SlotReward::HeadCentre(text) => {
                    crate::hud_tip_bar::heading_divider(
                        &p,
                        x0,
                        right,
                        cy,
                        &format!("&a{text}"),
                        orvale_core::chat_palette::Chat::Green.rgb(),
                        a,
                    );
                    cy += 26.0;
                    continue;
                }
                SlotReward::HearthXp(n) => {
                    let g = crate::hud_tip::tagged_galley(
                        &p,
                        &format!("&8+&b{n} Hearth XP"),
                        terrane_app::menu::tooltip::LINE_SIZE,
                        f32::INFINITY,
                        theme::CREAM,
                    );
                    p.galley(Pos2::new(x0 + 22.0, cy + 2.0), g, Color32::WHITE);
                }
            }
            cy += 22.0;
        }
    }
    if let Some((label, have, need)) = &t.bar {
        if t.bar2.is_some() {
            cy += 6.0;
        }
        let bar = collection_bar(
            label,
            *have,
            *need,
            &t.hint,
            t.bar2.as_ref(),
            t.bar_rgb.unwrap_or(theme::GLOW),
        );
        let id = Id::unique(("collection_bar", &t.name));
        cy += crate::hud_tip_bar::tip_progress(
            &p,
            ctx,
            id,
            Pos2::new(x0, cy),
            full.width() - 44.0,
            &bar,
        );
    }
    if !t.hint.is_empty() && t.bar.is_none() {
        cy += 8.0;
        p.line_segment(
            [Pos2::new(x0, cy), Pos2::new(full.right() - 22.0, cy)],
            Stroke::new(1.0_f32, col(theme::RULE, a)),
        );
        if crate::hud_tip_bar::is_cta(&t.hint) {
            crate::hud_tip_bar::draw_cta(&p, full.center().x, cy + 15.0, &t.hint, a);
        } else {
            plate::text(
                &p,
                Pos2::new(full.center().x, cy + 15.0),
                Align2::CENTER_CENTER,
                &t.hint,
                body_font(13.0),
                theme::EMBER_SOFT,
                a,
            );
        }
    }
}

/// The HUD's bottom-right buttons: the map, the Hearthbook (M), the Pack (E), the pause menu (Esc) and the game mode
/// switcher (G, showing the current mode's glyph). Each is a raised
/// gold-edged plate with its key under it, and it turns gold on hover and sinks on press. A click returns the
/// button's action; the window does what its key does. Returns the one clicked this frame.
pub fn hud_buttons(ctx: &Context, keys: [&str; 7], mode_glyph: &str) -> Option<HudAct> {
    // Seven square plates, 34 each, so the row is no wider than the six 38 point plates were. The gap is one fifth of a plate (7.6), the glyph (about 21, 1.5 points a cell) sits in a 26 well with 2 of
    // air all round, and a key cap may be as wide as the plate plus a gap less 4, so neighbours never touch.
    const SIZE: f32 = 34.0;
    const GAP: f32 = SIZE * 0.2;
    let screen = ctx.content_rect();
    let total = 7.0 * SIZE + 6.0 * GAP;
    let left = screen.right() - total - 24.0;
    let top = screen.bottom() - SIZE - DROP_BIG - 28.0 - 24.0;
    let buttons = [
        (HudAct::Map, keys[0]),
        (HudAct::Hub, keys[1]),
        (HudAct::Pack, keys[2]),
        (HudAct::Pause, keys[3]),
        (HudAct::Mode, keys[4]),
        (HudAct::Conjure, keys[5]),
        (HudAct::Sacks, keys[6]),
    ];
    let mut clicked = None;
    for (i, (act, key)) in buttons.into_iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(left + i as f32 * (SIZE + GAP), top),
            Vec2::splat(SIZE),
        );
        let id = Id::unique(("hud_button", i));
        // The bag and sack buttons tell the pickup flight where they are, and read back how hard icons land on them.
        use terrane_app::hud::streak;
        let shared = match act {
            HudAct::Sacks => Some((streak::SACK_RECT, streak::SACK_KNOCK)),
            HudAct::Pack => Some((streak::BAG_RECT, streak::BAG_KNOCK)),
            _ => None,
        };
        let knock = shared.map_or(0.0, |(place, knock)| {
            ctx.data_mut(|d| d.insert_temp(Id::new(place), rect));
            ctx.data(|d| d.get_temp::<f32>(Id::new(knock)))
                .unwrap_or(0.0)
        });
        let rect = rect.translate(Vec2::new(0.0, 2.0 * knock));
        // The area starts at its own button: from the screen's corner, the last button's area lay over all the others and
        // only that one took the pointer.
        egui::Area::new(id)
            .fixed_pos(rect.min)
            .constrain(false)
            .order(Order::Middle)
            .show(ctx, |ui| {
                targets::note(ui.ctx(), rect, || format!("hud/{act:?}").to_lowercase());
                let resp = ui.allocate_rect(rect, Sense::click());
                let hot = ui
                    .ctx()
                    .animate_bool_with_time(id.with("hot"), resp.hovered(), 0.12)
                    .max(knock);
                let press = resp.is_pointer_button_down_on();
                let p = ui.painter();
                let face = raised(
                    p,
                    rect,
                    Look {
                        hot,
                        press,
                        gold: true,
                        big: true,
                        ..Look::default()
                    },
                );
                // A darker well behind the glyph, so the colour sits on a calm ground.
                plate::fill_bevel(
                    p,
                    face.shrink(6.0),
                    3.0,
                    Color32::from_rgba_unmultiplied(22, 26, 44, 128),
                );
                match act {
                    HudAct::Hub => hud_glyph(p, face.center(), "E05C"),
                    HudAct::Sacks => hud_glyph(p, face.center(), "E0B2"),
                    HudAct::Pack => hud_glyph(p, face.center(), "E05E"),
                    HudAct::Pause => hud_glyph(p, face.center(), "E05F"),
                    HudAct::Map => hud_glyph(p, face.center(), "E05D"),
                    // Conjure shows the Sweep glyph in dark purple (`face_hue`).
                    HudAct::Conjure => hud_glyph(p, face.center(), "E023"),
                    // The mode button shows the glyph of the mode you are in, in that mode's colour.
                    HudAct::Mode => hud_glyph(p, face.center(), mode_glyph),
                }
                if !key.is_empty() {
                    plate::key_cap_max(
                        p,
                        Pos2::new(rect.center().x, rect.bottom() + DROP_BIG + 14.0),
                        key,
                        1.0,
                        SIZE + GAP - 4.0,
                    );
                }
                if resp.hovered() {
                    let (code, title, line) = match act {
                        HudAct::Map => ("E05D", "Map", "Open the world map."),
                        HudAct::Hub => ("E05C", "Hearthbook", "Skills, quests, recipes and more."),
                        HudAct::Sacks => (
                            "E0B2",
                            "Sack of Sacks",
                            "Your five sacks of materials. Pickups swing in here.",
                        ),
                        HudAct::Pack => ("E05E", "Pack", "Your bag, gear and crafting."),
                        HudAct::Pause => ("E05F", "Pause", "Options, saving and quitting."),
                        HudAct::Mode => (mode_glyph, "Game mode", "Switch between the game modes."),
                        HudAct::Conjure => (
                            "E023",
                            "Conjure",
                            "Open the portal wheel. Pick a Hold, then press the key.",
                        ),
                    };
                    let hue = orvale_core::glyphs::face_hue(code);
                    if let Some(at) = ui.ctx().input(|i| i.pointer.hover_pos()) {
                        terrane_app::hud::show_label_tip(
                            ui.ctx(),
                            &terrane_app::hud::LabelTip {
                                title,
                                title_rgb: hue,
                                key: (!key.is_empty()).then_some(key),
                                lines: &[line],
                                accent: hue,
                                bar: None,
                            },
                            at,
                        );
                    }
                }
                if resp.clicked() {
                    clicked = Some(act);
                }
            });
    }
    clicked
}

/// A HUD button's glyph: in the colour of what it opens (`glyphs::face_hue`), two points a cell (28 across, a bit over
/// half of the 52 point plate), centred on `at`.
fn hud_glyph(p: &Painter, at: Pos2, code: &str) {
    let hue = orvale_core::glyphs::face_hue(code);
    terrane_app::menu::sprite::draw_mono_centred(p, orvale_core::glyphs::glyph(code), hue, at, 1.5);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::look;
    use orvale_core::hub::sample_profile;

    /// The room the Pack lends the book at its full size (the Pack's well: 522 wide, 256 plus the growth tall).
    fn room(height: f32) -> BookFrame {
        let rect = Rect::from_min_size(Pos2::new(380.0, 130.0), Vec2::new(522.0, height));
        BookFrame {
            rect,
            clip: rect,
            alpha: 1.0,
            live: true,
        }
    }

    fn new_ctx() -> Context {
        let ctx = Context::default();
        look::apply(&ctx);
        ctx
    }

    /// Run one frame of the book with the pointer at `pointer` (and a click there if `click`).
    fn run(
        ctx: &Context,
        book: &mut Book,
        frame: BookFrame,
        pointer: Option<Pos2>,
        click: bool,
    ) -> BookAct {
        let presses: &[Option<bool>] = if click {
            &[Some(true), Some(false)]
        } else {
            &[None]
        };
        let mut act = BookAct::None;
        let mut profile = sample_profile();
        let mut hud = Hud::default();
        for press in presses {
            let mut input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
                ..Default::default()
            };
            if let Some(p) = pointer {
                input.events.push(egui::Event::PointerMoved(p));
                if let Some(pressed) = press {
                    input.events.push(egui::Event::PointerButton {
                        pos: p,
                        button: egui::PointerButton::Primary,
                        pressed: *pressed,
                        modifiers: Default::default(),
                    });
                }
            }
            let mut out = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx();
                let a = book.draw(ctx, frame, &mut hud, &mut profile);
                if a != BookAct::None {
                    act = a;
                }
            });
            // No renderer takes the texture uploads here; epaint 0.38 panics if they are dropped unhandled.
            out.textures_delta.clear();
        }
        act
    }

    fn inner_of(frame: BookFrame) -> Rect {
        frame.rect.shrink2(Vec2::new(PAD_X, PAD_Y))
    }

    #[test]
    fn every_hud_button_takes_its_own_click() {
        use HudAct::*;
        let ctx = new_ctx();
        let keys = ["N", "M", "E", "Esc", "G", "H", ""];
        let frame = |at: Pos2, press: Option<bool>| {
            let mut input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0))),
                ..Default::default()
            };
            input.events.push(egui::Event::PointerMoved(at));
            if let Some(pressed) = press {
                input.events.push(egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                });
            }
            let mut got = None;
            let mut out = ctx.run_ui(input, |ui| got = hud_buttons(ui.ctx(), keys, "E05C"));
            out.textures_delta.clear();
            got
        };
        // The centres of the seven plates: 34 wide, 6.8 apart, ending 24 from the right edge.
        for (i, act) in [Map, Hub, Pack, Pause, Mode, Conjure, Sacks]
            .into_iter()
            .enumerate()
        {
            let at = Pos2::new(1239.0 - 40.8 * (6 - i) as f32, 640.0);
            for press in [None, None, Some(true)] {
                assert_eq!(frame(at, press), None);
            }
            assert_eq!(frame(at, Some(false)), Some(act), "button {i}");
        }
    }

    #[test]
    fn the_main_labels_stay_inside_the_well() {
        for height in [262.0, 280.0, 300.0] {
            let inner = inner_of(room(height));
            let (_, cells) = main_layout(inner);
            let last = cells.last().unwrap();
            // The name is centred LABEL_H / 2 + 1 below the slot, at 11 points; half its line height (about 6) reaches
            // further down.
            let text_bottom = last.bottom() + LABEL_H / 2.0 + 1.0 + 6.0;
            assert!(
                text_bottom <= inner.bottom(),
                "{height}: label at {text_bottom}, well ends {}",
                inner.bottom()
            );
        }
    }

    #[test]
    fn every_main_slot_does_its_thing_at_every_room_height() {
        for height in [262.0, 280.0, 300.0] {
            let frame = room(height);
            let (_, cells) = main_layout(inner_of(frame));
            let ctx = new_ctx();
            for (i, entry) in MAIN.iter().enumerate() {
                let mut book = Book::default();
                let at = cells[i].center();
                // A few hover frames first: an egui area's first frame only measures itself.
                for _ in 0..3 {
                    run(&ctx, &mut book, frame, Some(at), false);
                }
                let act = run(&ctx, &mut book, frame, Some(at), true);
                match entry {
                    Entry::Tile(Tile::Map) => {
                        assert_eq!(act, BookAct::Map, "{height}: the Map tile opens the map");
                        assert_eq!(book.page, BookPage::Main);
                    }
                    Entry::Tile(t) => {
                        assert_eq!(book.page, BookPage::Tile(*t), "{height}: slot {i}");
                        assert!(book.back(), "Esc on a page steps back");
                        assert_eq!(book.page, BookPage::Main);
                    }
                    Entry::Options => assert_eq!(act, BookAct::Options),
                    Entry::Resume => assert_eq!(act, BookAct::Close),
                }
            }
        }
    }

    #[test]
    fn the_main_slots_stay_inside_the_room_and_clear_of_each_other() {
        for height in [256.0, 262.0, 280.0, 300.0] {
            let inner = inner_of(room(height));
            let (profile, cells) = main_layout(inner);
            let mut all = vec![profile];
            all.extend(cells);
            for (i, r) in all.iter().enumerate() {
                assert!(
                    r.min.x >= inner.min.x && r.max.x <= inner.max.x && r.max.y <= inner.max.y,
                    "{height}: slot {i} {r:?} outside {inner:?}"
                );
                for (j, o) in all.iter().enumerate().skip(i + 1) {
                    assert!(!r.intersects(*o), "{height}: slots {i} and {j} overlap");
                }
            }
        }
    }

    #[test]
    fn every_page_and_level_track_draws_with_tooltips_inside_the_screen() {
        let frame = room(300.0);
        let ctx = new_ctx();
        let mut pages: Vec<BookPage> = Tile::ALL.iter().map(|&t| BookPage::Tile(t)).collect();
        for cat in Cat::ALL {
            pages.push(BookPage::Category(Tile::Collections, cat));
        }
        for key in ["cobble", "orvale:oak_log", "orvale:wool", "orvale:pearl"] {
            pages.push(BookPage::Material(
                orvale_core::hub::viewer::resolve(key).unwrap(),
            ));
        }
        for cat in Cat::RECIPES {
            pages.push(BookPage::Category(Tile::Recipes, cat));
        }
        for skill in HubSkill::ALL {
            pages.push(BookPage::Track(skill, 0));
            pages.push(BookPage::Track(skill, 1));
        }
        // The recipe viewer: an item with one recipe, a many-use material, a furnace smelt and a block with none.
        for key in ["orvale:oak_axe", "orvale:oak_log", "glass", "grass"] {
            pages.push(BookPage::Item(key));
        }
        for page in pages {
            let mut book = Book::default();
            book.page = page;
            // The item pages are drawn on every tab, so the tooltips of cards and raw slots are swept too.
            if matches!(page, BookPage::Item(_)) {
                for tab in [viewer::Tab::Used, viewer::Tab::Raw, viewer::Tab::Made] {
                    book.viewer.tab.set(tab);
                    for y in (frame.rect.top() as i32..frame.rect.bottom() as i32).step_by(23) {
                        for x in (frame.rect.left() as i32..frame.rect.right() as i32).step_by(23) {
                            run(
                                &ctx,
                                &mut book,
                                frame,
                                Some(Pos2::new(x as f32, y as f32)),
                                false,
                            );
                        }
                    }
                }
            }
            // Sweep the pointer across the well so every slot's tooltip is drawn at least once.
            for y in (frame.rect.top() as i32..frame.rect.bottom() as i32).step_by(14) {
                for x in (frame.rect.left() as i32..frame.rect.right() as i32).step_by(14) {
                    run(
                        &ctx,
                        &mut book,
                        frame,
                        Some(Pos2::new(x as f32, y as f32)),
                        false,
                    );
                }
            }
            assert_eq!(book.page, page, "hovering never changes the page");
        }
    }

    #[test]
    fn back_climbs_the_item_trail_then_the_recipes_page_then_the_main_page() {
        let mut book = Book::default();
        book.go(BookPage::Tile(Tile::Recipes));
        book.go(BookPage::Item("plank"));
        book.go(BookPage::Item("plank"));
        book.go(BookPage::Item("orvale:oak_log"));
        assert_eq!(
            book.viewer.trail.len(),
            2,
            "the same item twice is one step"
        );
        assert!(book.back());
        assert_eq!(book.page, BookPage::Item("plank"));
        assert!(book.back());
        assert_eq!(book.page, BookPage::Tile(Tile::Recipes));
        assert!(book.back());
        assert_eq!(book.page, BookPage::Main);
        assert!(book.viewer.trail.is_empty());
    }

    #[test]
    fn an_item_opened_from_a_recipe_category_goes_back_to_that_category() {
        let mut book = Book::default();
        book.go(BookPage::Category(Tile::Recipes, Cat::Mining));
        book.go(BookPage::Item("orvale:oak_axe"));
        assert!(book.back());
        assert_eq!(book.page, BookPage::Category(Tile::Recipes, Cat::Mining));
    }

    #[test]
    fn escape_in_the_search_clears_it_before_leaving_the_page() {
        let mut book = Book::default();
        book.go(BookPage::Tile(Tile::Recipes));
        *book.viewer.query.borrow_mut() = "oak".into();
        assert!(book.back());
        assert_eq!(book.page, BookPage::Tile(Tile::Recipes));
        assert!(book.viewer.query.borrow().is_empty());
        assert!(book.back());
        assert_eq!(book.page, BookPage::Main);
    }

    #[test]
    fn opening_the_book_forgets_the_search_and_the_trail() {
        let mut book = Book::default();
        book.go(BookPage::Tile(Tile::Recipes));
        *book.viewer.query.borrow_mut() = "oak".into();
        book.go(BookPage::Item("plank"));
        book.reset();
        assert!(book.viewer.query.borrow().is_empty());
        assert!(book.viewer.trail.is_empty());
        assert_eq!(book.page, BookPage::Main);
    }

    #[test]
    fn a_search_hit_lands_the_book_on_the_item_and_back_leads_to_the_recipes_page() {
        let mut book = Book::default();
        book.land_on("orvale:oak_axe");
        book.reset();
        assert_eq!(book.page, BookPage::Item("orvale:oak_axe"));
        assert!(book.back());
        assert_eq!(book.page, BookPage::Tile(Tile::Recipes));
        // The landing is used once: the next opening starts on the main page.
        book.reset();
        assert_eq!(book.page, BookPage::Main);
    }

    #[test]
    fn the_search_lists_results_and_scrolls_by_the_rows_it_cannot_show() {
        let ctx = new_ctx();
        let frame = room(300.0);
        let mut book = Book::default();
        book.go(BookPage::Tile(Tile::Recipes));
        // The test profile is a survival one, so it knows a few dozen items: count what the search finds.
        *book.viewer.query.borrow_mut() = "e".into();
        let found = orvale_core::hub::viewer::search(&sample_profile(), false, "e").len();
        assert!(found > 0);
        run(&ctx, &mut book, frame, None, false);
        run(&ctx, &mut book, frame, None, false);
        assert_eq!(
            book.coll_pages.get(),
            found.div_ceil(COLS).div_ceil(2),
            "{found} results, nine to a row, two rows to a page"
        );
    }

    #[test]
    fn a_capture_name_picks_an_item_page_and_its_tab() {
        assert_eq!(page_named("item_plank"), BookPage::Item("plank"));
        assert_eq!(page_named("item_oak_axe"), BookPage::Item("orvale:oak_axe"));
        assert_eq!(page_named("item_nothing_like_it"), BookPage::Main);
        let mut book = Book::default();
        book.capture_viewer("hud_book_item_plank+tab=raw+card=2");
        assert_eq!(book.viewer.tab.get(), viewer::Tab::Raw);
        assert_eq!(book.viewer.card.get(), 2);
        book.capture_viewer("hud_book_recipes+q=oak_axe");
        assert_eq!(*book.viewer.query.borrow(), "oak axe");
    }

    /// Clicks across the page on a grid of points until the book leaves `from`; returns where it went.
    fn click_until_it_leaves(from: BookPage) -> Option<BookPage> {
        let frame = room(256.0);
        let inner = inner_of(frame);
        let ctx = new_ctx();
        let mut y = inner.top() + 40.0;
        while y < inner.bottom() - 50.0 {
            let mut x = inner.left() + 8.0;
            while x < inner.right() {
                let mut book = Book {
                    page: from,
                    ..Default::default()
                };
                let at = Pos2::new(x, y);
                for _ in 0..3 {
                    run(&ctx, &mut book, frame, Some(at), false);
                }
                run(&ctx, &mut book, frame, Some(at), true);
                if book.page != from {
                    return Some(book.page);
                }
                x += 14.0;
            }
            y += 14.0;
        }
        None
    }

    #[test]
    fn a_milestone_and_a_level_open_their_reward_pages_and_back_returns() {
        use orvale_core::hub::rewards::Of;
        let to = click_until_it_leaves(BookPage::Material("cobble"));
        assert!(
            matches!(to, Some(BookPage::Reward(Of::Milestone("cobble", _)))),
            "{to:?}"
        );
        let to = click_until_it_leaves(BookPage::Track(HubSkill::Mining, 1));
        let Some(BookPage::Reward(of @ Of::Level(HubSkill::Mining, n))) = to else {
            panic!("{to:?}");
        };
        assert!(n > 25, "the second half's levels: {n}");
        let mut book = Book {
            page: BookPage::Reward(of),
            ..Default::default()
        };
        assert!(book.back());
        assert_eq!(book.page, BookPage::Track(HubSkill::Mining, 1));
        book.page = BookPage::Reward(Of::Milestone("cobble", 2));
        // A recipe opened from the reward page steps back to it, then to the material.
        book.go(BookPage::Item("orvale:slate_boots"));
        assert!(book.back());
        assert_eq!(book.page, BookPage::Reward(Of::Milestone("cobble", 2)));
        assert!(book.back());
        assert_eq!(book.page, BookPage::Material("cobble"));
    }

    #[test]
    fn capture_names_pick_reward_pages() {
        use orvale_core::hub::rewards::Of;
        assert_eq!(
            page_named("reward_coal_3"),
            BookPage::Reward(Of::Milestone("orvale:coal", 2))
        );
        assert_eq!(
            page_named("reward_cobble_1"),
            BookPage::Reward(Of::Milestone("cobble", 0))
        );
        assert_eq!(
            page_named("reward_level_farming_5"),
            BookPage::Reward(Of::Level(HubSkill::Farming, 5))
        );
        assert_eq!(page_named("reward_nothing_2"), BookPage::Main);
    }

    #[test]
    fn a_category_goes_back_to_its_grid_then_the_main_page() {
        let mut book = Book::default();
        book.page = BookPage::Category(Tile::Collections, Cat::Mining);
        assert!(book.back());
        assert_eq!(book.page, BookPage::Tile(Tile::Collections));
        assert!(book.back());
        assert_eq!(book.page, BookPage::Main);
    }

    #[test]
    fn a_track_goes_back_to_skills_then_the_main_page_then_nowhere() {
        let mut book = Book::default();
        book.page = BookPage::Track(HubSkill::Mining, 0);
        assert!(book.back());
        assert_eq!(book.page, BookPage::Tile(Tile::Skills));
        assert!(book.back());
        assert_eq!(book.page, BookPage::Main);
        assert!(!book.back(), "Esc on the main page is left to the Pack");
    }

    #[test]
    fn the_book_takes_no_clicks_while_the_faces_swap() {
        let mut frame = room(300.0);
        frame.live = false;
        let (_, cells) = main_layout(inner_of(frame));
        let ctx = new_ctx();
        let mut book = Book::default();
        let at = cells[0].center();
        for _ in 0..3 {
            run(&ctx, &mut book, frame, Some(at), false);
        }
        run(&ctx, &mut book, frame, Some(at), true);
        assert_eq!(book.page, BookPage::Main);
    }

    #[test]
    fn capture_names_pick_their_page() {
        assert_eq!(page_named(""), BookPage::Main);
        assert_eq!(page_named("skills"), BookPage::Tile(Tile::Skills));
        assert_eq!(page_named("attrs_combat"), BookPage::Attrs(Skill::Combat));
        assert_eq!(page_named("attrs_misc"), BookPage::Misc);
        assert_eq!(page_named("attrs_nope"), BookPage::Main);
        assert_eq!(
            page_named("track_mining_2"),
            BookPage::Track(HubSkill::Mining, 1)
        );
        assert_eq!(
            page_named("cat_collections_combat"),
            BookPage::Category(Tile::Collections, Cat::Combat)
        );
        assert_eq!(page_named("nonsense"), BookPage::Main);
        use level::Lv;
        assert_eq!(page_named("level"), BookPage::Tile(Tile::Level));
        assert_eq!(page_named("level_climb"), BookPage::Level(Lv::Climb));
        assert_eq!(page_named("level_group_3"), BookPage::Level(Lv::Group(3)));
        assert_eq!(page_named("level_kind_2"), BookPage::Level(Lv::Kind(2)));
        assert_eq!(
            page_named("level_journey_2"),
            BookPage::Level(Lv::Journey(1))
        );
    }
}
