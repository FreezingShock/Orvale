//! The recipe viewer, in the style of JEI and EMI. It is two pages of the Hearthbook:
//!
//! - **Recipes** (the old Recipe Book tile): a search box, the seven skill categories, and a star list. Typing finds
//!   any item the player knows; the results are item slots, two rows at a time, scrolled by the wheel.
//! - **An item**: what it is, and three tabs. *Made* lists every way to make it, *Used* every recipe, smelt and fuel it
//!   goes into, and *Raw* what it costs in raw materials all the way down. Every ingredient is a button that opens that
//!   item, so a chain can be followed down and Back walks it up again (`State::trail`). A crafting card can be sent to
//!   the Workbench's grid, and the star keeps an item on the Recipes page.
//!
//! The data is `orvale_core::hub::viewer`; this file only draws it. Where a thing already existed it is reused: the
//! raised slot, the book's tooltip, the header and footer, the cascade of beats.
use super::*;
use orvale_core::hub::viewer::{self, Card, ItemView, Part};
use std::cell::{Cell, RefCell};

/// The item page's tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Made,
    Used,
    Raw,
}

impl Tab {
    pub fn from_key(k: &str) -> Option<Tab> {
        match k {
            "made" => Some(Tab::Made),
            "used" => Some(Tab::Used),
            "raw" => Some(Tab::Raw),
            _ => None,
        }
    }
}

/// What the viewer remembers while the book is open.
pub struct State {
    /// The search text. A `RefCell` because the pages draw from `&Book`, as the scroll position does.
    pub query: RefCell<String>,
    /// The Recipes page lists the starred items instead of the categories.
    pub stars: Cell<bool>,
    pub tab: Cell<Tab>,
    /// The card shown on the Made or Used tab.
    pub card: Cell<usize>,
    /// 0 to 1: how far the cards (or the results) have come in since the last change. Rewound on each change.
    flip: Cell<f32>,
    /// The pages Back returns to while an item page is open, newest last.
    pub trail: Vec<BookPage>,
}

impl Default for State {
    fn default() -> State {
        State {
            query: RefCell::new(String::new()),
            stars: Cell::new(false),
            tab: Cell::new(Tab::Made),
            card: Cell::new(0),
            flip: Cell::new(1.0),
            trail: Vec::new(),
        }
    }
}

impl State {
    /// A change to what the page lists: the new content comes in again.
    pub fn changed(&self) {
        self.flip.set(0.0);
    }

    /// A new item page opens on its Made tab, at its first card.
    pub fn open_item(&self) {
        self.tab.set(Tab::Made);
        self.card.set(0);
        self.changed();
    }
}

/// How long the cards and results take to come in.
const FLIP_SECS: f32 = 0.2;
/// The gap above the page's body, under the header.
const BODY_TOP: f32 = 4.0;
/// The search box and the Starred chip share this height.
const SEARCH_H: f32 = 28.0;
const STAR_W: f32 = 92.0;
/// Rows of results that fit.
const RESULT_ROWS: usize = 2;
/// Tooltip indices, apart from the slot indices of the other pages.
const IN_TIP: usize = 100;
const OUT_TIP: usize = 200;
const STAR_TIP: usize = 300;
const RES_TIP: usize = 400;
const FAV_TIP: usize = 399;
/// The item page's left column, and the gap before the cards.
const LEFT_W: f32 = 150.0;
/// The item card's big icon plate.
const BIG: f32 = 64.0;
const LEFT_GAP: f32 = 18.0;
const TAB_H: f32 = 24.0;
const BOX_TOP: f32 = 34.0;
const BOX_H: f32 = 124.0;
/// The arrow's room between the inputs and the output.
const ARROW_W: f32 = 40.0;
const PLUS_W: f32 = 12.0;

/// Steps the flip and returns its eased value (1 at rest). A capture pose holds it at rest.
fn flip(book: &Book, ui: &Ui) -> f32 {
    let f = book.viewer.flip.get();
    if book.pose.is_some() {
        return 1.0;
    }
    if f < 1.0 {
        let dt = ui.ctx().input(|i| i.stable_dt).min(0.1);
        book.viewer.flip.set((f + dt / FLIP_SECS).min(1.0));
        ui.ctx().request_repaint();
    }
    motion::out_cubic(book.viewer.flip.get())
}

fn flip_beat(f: f32, lift: f32) -> Beat {
    Beat {
        alpha: f,
        rise: (1.0 - f) * lift,
    }
}

/// The key of a real item stack, the one the viewer's tables use.
pub fn key_of(stack: &Stack) -> &'static str {
    match stack {
        Stack::Material { key, .. } => key,
        Stack::Gear(g) => g.item,
    }
}

/// The page a capture preset's `item_<name>` asks for: the item's page, or the main page for a name that is no item.
pub fn resolve_page(name: &str) -> BookPage {
    viewer::resolve(name).map_or(BookPage::Main, BookPage::Item)
}

/// The search box: a bevelled plate with a magnifier, the text, and a clear button. Returns whether it has the keyboard.
/// It takes the keyboard on a click (not on open, so the book's keys keep working until the player chooses to type).
fn search_box(ui: &mut Ui, r: Rect, book: &Book, beat: Beat, shown: usize) -> bool {
    let p = faded(ui.painter(), beat);
    let r = r.translate(Vec2::new(0.0, beat.rise));
    let id = Id::unique("book_search");
    let focused = ui.ctx().memory(|m| m.has_focus(id));
    let over = ui.rect_contains_pointer(r) && live(ui);
    let hot = ui
        .ctx()
        .animate_bool_with_time(id.with("hot"), focused || over, 0.12);
    plate::fill_bevel(&p, r, SHARP_CUT + 2.0, col(theme::SHADE, 0.95));
    plate::stroke_bevel(
        &p,
        r,
        SHARP_CUT + 2.0,
        col(
            lerp(
                theme::RULE,
                theme::EMBER,
                if focused { 1.0 } else { 0.6 * hot },
            ),
            1.0,
        ),
    );
    // The magnifier: a ring and a handle.
    let g = Pos2::new(r.left() + 16.0, r.center().y - 1.0);
    let ink = col(if focused { theme::GLOW } else { theme::FAINT }, 1.0);
    p.circle_stroke(g, 5.0, Stroke::new(1.8_f32, ink));
    p.line_segment(
        [g + Vec2::new(3.6, 3.6), g + Vec2::new(8.0, 8.0)],
        Stroke::new(2.2_f32, ink),
    );
    let mut q = book.viewer.query.borrow_mut();
    let before = q.clone();
    let text_rect = Rect::from_min_max(
        Pos2::new(r.left() + 30.0, r.top()),
        Pos2::new(r.right() - 74.0, r.bottom()),
    );
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect));
    let edit = egui::TextEdit::singleline(&mut *q)
        .id(id)
        .font(body_font(15.0))
        .text_color(col(theme::CREAM, 1.0))
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::symmetric(4, 6))
        .desired_width(text_rect.width());
    let resp = child.add_sized(text_rect.size(), edit);
    if q.is_empty() {
        plate::text(
            &p,
            Pos2::new(text_rect.left() + 4.0, r.center().y),
            Align2::LEFT_CENTER,
            "Search every item you know",
            body_font(14.0),
            theme::FAINT,
            0.8,
        );
    } else {
        // How many items matched, and a clear button.
        plate::text(
            &p,
            Pos2::new(r.right() - 30.0, r.center().y),
            Align2::RIGHT_CENTER,
            &format!("{shown}"),
            body_font(13.0),
            theme::GLOW,
            1.0,
        );
        let x =
            Rect::from_center_size(Pos2::new(r.right() - 15.0, r.center().y), Vec2::splat(20.0));
        let (xr, xhot, _) = hover(ui, Id::unique("book_search_clear"), x, false);
        let c = x.center();
        let s = Stroke::new(2.0_f32, col(lerp(theme::FAINT, theme::GLOW, xhot), 1.0));
        p.line_segment([c + Vec2::new(-4.0, -4.0), c + Vec2::new(4.0, 4.0)], s);
        p.line_segment([c + Vec2::new(-4.0, 4.0), c + Vec2::new(4.0, -4.0)], s);
        if xr.clicked() {
            q.clear();
        }
    }
    if *q != before {
        book.scroll.set(0);
        book.viewer.changed();
    }
    // Enter opens the first hit: the search's one-key answer.
    if resp.lost_focus() && ui.ctx().input(|i| i.key_pressed(egui::Key::Enter)) {
        ui.ctx()
            .data_mut(|d| d.insert_temp(Id::unique("book_search_enter"), true));
    }
    focused
}

/// A raised chip with a label, for the tabs and the star list. Returns whether it was clicked.
#[allow(clippy::too_many_arguments)]
pub(super) fn chip(
    ui: &Ui,
    p: &Painter,
    rect: Rect,
    id: Id,
    label: &str,
    suffix: &str,
    on: bool,
    font: egui::FontId,
    forced: bool,
) -> (egui::Response, bool) {
    let (resp, hot, hovered) = hover(ui, id, rect, forced);
    let face = raised(
        p,
        rect,
        Look {
            hot,
            press: resp.is_pointer_button_down_on(),
            gold: on,
            warm: on,
            small: true,
            ..Look::default()
        },
    );
    // The name is Marcellus; a count after it is Spectral, whose figures read as figures (Marcellus draws a 1 as an I).
    let ink = if on || hovered {
        theme::GLOW
    } else {
        theme::CREAM
    };
    let lw = plate::measure(p, label, font.clone());
    let sw = if suffix.is_empty() {
        0.0
    } else {
        plate::measure(p, suffix, body_font(font.size)) + 5.0
    };
    let left = face.center().x - (lw + sw) / 2.0;
    let y = face.center().y - 1.0;
    plate::text(
        p,
        Pos2::new(left, y),
        Align2::LEFT_CENTER,
        label,
        font.clone(),
        ink,
        1.0,
    );
    if !suffix.is_empty() {
        plate::text(
            p,
            Pos2::new(left + lw + 5.0, y),
            Align2::LEFT_CENTER,
            suffix,
            body_font(font.size),
            if on || hovered {
                theme::GLOW
            } else {
                theme::EMBER
            },
            1.0,
        );
    }
    (resp, hovered)
}

/// The Recipes page: the header, the search box with the Starred chip, then the categories, the results of the search,
/// or the starred items, and the foot. Returns the search box's keyboard state, for the engine to stop playing keys.
#[allow(clippy::too_many_arguments)]
pub fn home(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    creative: bool,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) -> bool {
    let spec = tile_spec(Tile::Recipes, profile);
    let page = hub::page(Tile::Recipes, profile);
    let query = book.viewer.query.borrow().clone();
    let searching = !query.trim().is_empty();
    let stars = book.viewer.stars.get() && !searching;
    let results = if searching {
        viewer::search(profile, creative, &query)
    } else if stars {
        viewer::favourites(profile, creative)
    } else {
        Vec::new()
    };
    let n_stars = profile.collections.favourites().count();
    let cas = Cascade::new(rp, 5, RISE);
    let h = head(
        ui,
        inner,
        book,
        &spec.title,
        false,
        &page.chips,
        spec.key,
        rp,
        spec.hue,
    );
    if h.icon_on {
        if let Some(t) = spec.icon_tip {
            *tips = Some((h.icon, HEAD_ICON, t));
        }
    }
    let top = inner.top() + HEAD_H + HEAD_GAP + BODY_TOP;
    let f = flip(book, ui);
    // The search box, and the Starred chip beside it.
    let box_rect = Rect::from_min_size(
        Pos2::new(inner.left(), top),
        Vec2::new(inner.width() - STAR_W - 8.0, SEARCH_H),
    );
    let focused = search_box(ui, box_rect, book, cas.at(0), results.len());
    let star_rect = Rect::from_min_size(
        Pos2::new(inner.right() - STAR_W, top),
        Vec2::new(STAR_W, SEARCH_H),
    );
    {
        let b = cas.at(0);
        let p = faded(ui.painter(), b);
        let (resp, _) = chip(
            ui,
            &p,
            star_rect.translate(Vec2::new(0.0, b.rise)),
            Id::unique("book_star_list"),
            "Starred",
            &n_stars.to_string(),
            stars,
            display_font(14.0),
            false,
        );
        if resp.clicked() {
            book.viewer.stars.set(!book.viewer.stars.get());
            book.viewer.query.borrow_mut().clear();
            book.scroll.set(0);
            book.viewer.changed();
        }
    }
    let body_top = top + SEARCH_H + 10.0;
    if searching || stars {
        results_grid(
            ui,
            inner,
            book,
            profile,
            creative,
            &results,
            body_top,
            f,
            cas.at(1),
            nav,
            tips,
        );
        if results.is_empty() {
            let b = flip_beat(f, 6.0);
            plate::text(
                &faded(ui.painter(), b),
                Pos2::new(inner.center().x, body_top + 40.0 + b.rise),
                Align2::CENTER_CENTER,
                if stars {
                    "Nothing starred yet. Open an item and press its star."
                } else {
                    "No item you know matches that."
                },
                body_font(14.0),
                theme::FAINT,
                1.0,
            );
        }
    } else {
        categories(ui, inner, book, &page, body_top, cas.at(1), nav, tips);
    }
    // Enter, in the box, opens the first result.
    let entered = ui
        .ctx()
        .data_mut(|d| d.remove_temp::<bool>(Id::unique("book_search_enter")))
        .unwrap_or(false);
    if entered {
        if let Some(first) = results.first() {
            nav.to = Some(BookPage::Item(first.key));
        }
    }
    footer(ui, inner, BookPage::Main, nav, cas.at(4));
    focused
}

/// The seven skill categories in one row, each a slot with its name and count under it. A click opens the category's
/// list of recipes.
#[allow(clippy::too_many_arguments)]
fn categories(
    ui: &Ui,
    inner: Rect,
    book: &Book,
    page: &hub::PageView,
    top: f32,
    beat: Beat,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let n = page.slots.len();
    let w = n as f32 * S + (n as f32 - 1.0) * GAP;
    let x0 = inner.center().x - w / 2.0;
    for (i, s) in page.slots.iter().enumerate() {
        let rect = Rect::from_min_size(Pos2::new(x0 + i as f32 * PITCH, top + 4.0), Vec2::splat(S));
        let (resp, on) = slot(
            ui,
            rect,
            Id::unique(("book_slot", "recipes", i)),
            s.sprite,
            "",
            None,
            Look {
                gold: s.lit,
                accent: accent::of_sprite(s.sprite),
                ..Look::default()
            },
            book.tip == Some(i),
            beat,
            None,
        );
        if on {
            *tips = Some((rect, i, slot_tip(s)));
        }
        let lp = faded(ui.painter(), beat);
        let cx = rect.center().x;
        plate::text(
            &lp,
            Pos2::new(cx, rect.bottom() + 8.5 + beat.rise),
            Align2::CENTER_CENTER,
            &s.name,
            display_font(13.0),
            theme::CREAM,
            1.0,
        );
        plate::text(
            &lp,
            Pos2::new(cx, rect.bottom() + 21.0 + beat.rise),
            Align2::CENTER_CENTER,
            &s.tag,
            body_font(12.0),
            if s.lit { theme::GLOW } else { theme::FAINT },
            1.0,
        );
        if resp.clicked() {
            if let Some(cat) = s.opens_category {
                nav.to = Some(BookPage::Category(Tile::Recipes, cat));
            }
        }
    }
}

/// Search results or starred items: item slots nine across, two rows at a time, scrolled by the wheel.
#[allow(clippy::too_many_arguments)]
fn results_grid(
    ui: &Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    creative: bool,
    hits: &[viewer::Hit],
    top: f32,
    f: f32,
    beat: Beat,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let rows = hits.len().div_ceil(COLS);
    book.scroll_max.set(rows.saturating_sub(RESULT_ROWS));
    let first_row = book.scroll.get().min(rows.saturating_sub(RESULT_ROWS));
    book.scroll.set(first_row);
    let w = COLS as f32 * S + (COLS as f32 - 1.0) * GAP;
    let x0 = inner.center().x - w / 2.0;
    let _ = (profile, creative);
    for r in 0..RESULT_ROWS {
        let row = first_row + r;
        for c in 0..COLS {
            let i = row * COLS + c;
            let Some(hit) = hits.get(i) else { break };
            // Each slot comes in a little after the one before it, left to right, on every change.
            let stagger = ((f * 1.6) - (r * COLS + c) as f32 * 0.03).clamp(0.0, 1.0);
            let b = Beat {
                alpha: stagger * beat.alpha,
                rise: (1.0 - stagger) * 8.0 + beat.rise,
            };
            let rect = Rect::from_min_size(
                Pos2::new(x0 + c as f32 * PITCH, top + r as f32 * PITCH),
                Vec2::splat(S),
            );
            let tag = if hit.made + hit.used == 0 {
                String::new()
            } else {
                format!("{}·{}", hit.made, hit.used)
            };
            let (resp, on) = slot(
                ui,
                rect,
                Id::unique(("book_result", hit.key)),
                "recipes",
                &tag,
                None,
                Look {
                    gold: profile.collections.is_favourite(hit.key),
                    ..Look::default()
                },
                book.tip == Some(RES_TIP + i) || (book.tip == Some(FAV_TIP) && i == 0),
                b,
                Some(&hit.stack),
            );
            if on {
                let mut t = slot_tip(&viewer::hit_slot(hit));
                t.hint = "Click to see how it is made and used".into();
                *tips = Some((rect, RES_TIP + i, t));
            }
            if resp.clicked() {
                nav.to = Some(BookPage::Item(hit.key));
            }
        }
    }
    if rows > RESULT_ROWS {
        // A thin track and thumb at the right edge show where the wheel has scrolled to.
        let fp = faded(ui.painter(), beat);
        let grid_h = RESULT_ROWS as f32 * S + (RESULT_ROWS as f32 - 1.0) * GAP;
        let track =
            Rect::from_min_size(Pos2::new(inner.right() - 4.0, top), Vec2::new(3.0, grid_h));
        fp.rect_filled(track, 0.0, col(theme::SHADE, 1.0));
        let thumb_h = (grid_h * RESULT_ROWS as f32 / rows as f32).max(12.0);
        let at = (grid_h - thumb_h) * first_row as f32 / (rows - RESULT_ROWS) as f32;
        fp.rect_filled(
            Rect::from_min_size(
                Pos2::new(track.left(), track.top() + at),
                Vec2::new(3.0, thumb_h),
            ),
            0.0,
            col(theme::GLOW, 1.0),
        );
    }
}

/// The item page: the item and its star on the left, the tabs and the card on the right.
#[allow(clippy::too_many_arguments)]
pub fn item(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    creative: bool,
    key: &'static str,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let view = viewer::item_view(profile, creative, key);
    let cas = Cascade::new(rp, 4, RISE);
    let h = head(ui, inner, book, &view.name, false, &[], "recipes", rp, None);
    if h.icon_on {
        *tips = Some((
            h.icon,
            HEAD_ICON,
            Tip {
                tag2: None,
                counts: Vec::new(),
                bar2: None,
                bar_rgb: None,
                sprite: "recipes",
                name: "Recipes".into(),
                tag: String::new(),
                blurb: "Every way to make this, and everything it goes into.".into(),
                lines: Vec::new(),
                hint: "You are on this page".into(),
                accent: None,
                item: None,
                bar: None,
                rewards: Vec::new(),
            },
        ));
    }
    let top = inner.top() + HEAD_H + HEAD_GAP;
    let f = flip(book, ui);
    left_column(ui, inner, book, profile, &view, top, cas.at(0), nav, tips);

    // The tabs, and under them the card.
    let rx = inner.left() + LEFT_W + LEFT_GAP;
    let rw = inner.right() - rx;
    let tab = book.viewer.tab.get();
    let cards: &[Card] = match tab {
        Tab::Made => &view.made,
        Tab::Used => &view.used,
        Tab::Raw => &[],
    };
    let count = cards.len();
    let card_i = book.viewer.card.get().min(count.saturating_sub(1));
    book.viewer.card.set(card_i);
    tabs(ui, rx, rw, top, book, &view, card_i, count, cas.at(1));
    let box_rect = Rect::from_min_size(Pos2::new(rx, top + BOX_TOP), Vec2::new(rw, BOX_H));
    let cb = cas.at(2);
    let swap = flip_beat(f, 8.0);
    let b = Beat {
        alpha: cb.alpha * swap.alpha,
        rise: cb.rise + swap.rise,
    };
    let bp = faded(ui.painter(), cb);
    let br = box_rect.translate(Vec2::new(0.0, cb.rise));
    plate::fill_bevel(&bp, br, 4.0, col(theme::SHADE, 0.55));
    plate::stroke_bevel(&bp, br, 4.0, col(theme::RULE, 0.9));
    match tab {
        Tab::Raw => raw_card(ui, br, book, &view, b, nav, tips),
        _ if count == 0 => empty_card(
            ui,
            br,
            &view,
            tab,
            if tab == Tab::Made {
                view.hidden_made
            } else {
                view.hidden_used
            },
            b,
        ),
        _ => card_view(ui, br, book, &cards[card_i], key, b, nav, tips),
    }
    // How many recipes are still hidden, short and to the right along the foot of the box, so it never runs into a
    // card's note (a smelt's time sits at the foot's left).
    let hidden = match tab {
        Tab::Made => view.hidden_made,
        Tab::Used => view.hidden_used,
        Tab::Raw => 0,
    };
    if hidden > 0 {
        plate::text(
            &faded(ui.painter(), b),
            Pos2::new(br.right() - 12.0, br.bottom() - 11.0 + b.rise - cb.rise),
            Align2::RIGHT_CENTER,
            &format!(
                "{hidden} more {} to find",
                if hidden == 1 { "recipe" } else { "recipes" }
            ),
            body_font(12.0),
            theme::FAINT,
            1.0,
        );
    }
    let back = book
        .viewer
        .trail
        .last()
        .copied()
        .unwrap_or(BookPage::Tile(Tile::Recipes));
    footer_slots(
        ui,
        inner,
        &[
            FootSlot::Back(back),
            FootSlot::Switch(BookPage::Tile(Tile::Recipes), "Search"),
            FootSlot::Close,
        ],
        nav,
        cas.at(3),
    );
}

/// The left column: the item's slot, its rarity and kind, the star, and where it comes from in the world.
#[allow(clippy::too_many_arguments)]
fn left_column(
    ui: &Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    view: &ItemView,
    top: f32,
    beat: Beat,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let p = faded(ui.painter(), beat);
    let slot_rect = Rect::from_min_size(
        Pos2::new(inner.left() + 2.0, top + 8.0 + beat.rise),
        Vec2::splat(BIG),
    );
    let face = raised(
        &p,
        slot_rect,
        Look {
            gold: true,
            ..Look::default()
        },
    );
    paint_icon(
        &p,
        Rect::from_center_size(face.center(), Vec2::splat(BIG - 16.0)),
        &view.stack,
    );
    let tint = view.rarity.colour();
    let tx = slot_rect.right() + 10.0;
    plate::text(
        &p,
        Pos2::new(tx, slot_rect.top() + 10.0),
        Align2::LEFT_CENTER,
        view.rarity.name(),
        display_font(14.0),
        tint,
        1.0,
    );
    plate::text(
        &p,
        Pos2::new(tx, slot_rect.top() + 28.0),
        Align2::LEFT_CENTER,
        view.kind,
        body_font(13.0),
        theme::FAINT,
        1.0,
    );
    // Seven pips, one per rarity tier: filled up to this item's.
    for i in 0..7 {
        let c = Pos2::new(tx + 4.0 + i as f32 * 10.0, slot_rect.top() + 46.0);
        let on = i <= view.rarity as usize;
        if on {
            p.circle_filled(c, 3.5, col(tint, 1.0));
        } else {
            p.circle_stroke(c, 3.0, Stroke::new(1.0_f32, col(theme::FAINT, 0.8)));
        }
    }
    // The skill chip and the star share the row under the icon.
    let row_y = slot_rect.bottom() + 8.0;
    // The star: gold when the item is on the list, a ring when it is not.
    let on_list = profile.collections.is_favourite(view.key);
    let star_rect = Rect::from_center_size(
        Pos2::new(inner.left() + LEFT_W - 12.0, row_y + 11.0),
        Vec2::splat(24.0),
    );
    let (resp, hot, hovered) = hover(
        ui,
        Id::unique("book_item_star"),
        star_rect,
        book.tip == Some(STAR_TIP),
    );
    let sface = raised(
        &p,
        star_rect,
        Look {
            hot,
            press: resp.is_pointer_button_down_on(),
            gold: on_list,
            warm: on_list,
            small: true,
            ..Look::default()
        },
    );
    star_shape(
        &p,
        sface.center() + Vec2::new(0.0, 0.5),
        8.5,
        on_list,
        if on_list { theme::GLOW } else { theme::FAINT },
    );
    if hovered {
        *tips = Some((
            star_rect,
            STAR_TIP,
            Tip {
                tag2: None,
                counts: Vec::new(),
                bar2: None,
                bar_rgb: None,
                sprite: "star",
                name: if on_list { "Starred" } else { "Star this item" }.into(),
                tag: String::new(),
                blurb: "Starred items are kept on the Recipes page, under Starred.".into(),
                lines: Vec::new(),
                hint: if on_list {
                    "Click to remove"
                } else {
                    "Click to star"
                }
                .into(),
                accent: None,
                item: None,
                bar: None,
                rewards: Vec::new(),
            },
        ));
    }
    if resp.clicked() {
        nav.star = Some((view.key, !on_list));
    }
    // The skill: a sharp pill in its hue (General stays neutral).
    let hue = accent::of_cat(view.skill).unwrap_or(accent::NEUTRAL);
    let label = view.skill.name();
    let chip_w = (label.len() as f32 * 7.2 + 18.0).min(LEFT_W - 36.0);
    let chip = Rect::from_min_size(
        Pos2::new(inner.left() + 2.0, row_y),
        Vec2::new(chip_w, 22.0),
    );
    p.rect_filled(chip, 0.0, col(hue, 0.22));
    p.rect_stroke(
        chip,
        0.0,
        Stroke::new(1.0_f32, col(hue, 0.9)),
        egui::StrokeKind::Inside,
    );
    plate::text(
        &p,
        chip.center(),
        Align2::CENTER_CENTER,
        label,
        display_font(12.0),
        theme::CREAM,
        1.0,
    );
    // How to get it and how much it is used, wrapped to the column.
    let galley = p.layout(
        view.summary.clone(),
        body_font(12.5),
        col(theme::CREAM, 1.0),
        LEFT_W - 4.0,
    );
    p.galley(
        Pos2::new(inner.left() + 2.0, row_y + 30.0),
        galley,
        col(theme::CREAM, 1.0),
    );
}

/// A five-point star centred on `c`: filled gold when on, an outline when off.
fn star_shape(p: &Painter, c: Pos2, r: f32, filled: bool, ink: Rgb) {
    let pts: Vec<Pos2> = (0..10)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let rr = if i % 2 == 0 { r } else { r * 0.46 };
            c + Vec2::new(a.cos(), a.sin()) * rr
        })
        .collect();
    if filled {
        p.add(egui::Shape::convex_polygon(
            pts.clone(),
            col(ink, 1.0),
            Stroke::new(1.0_f32, col(theme::EMBER, 1.0)),
        ));
    } else {
        p.add(egui::Shape::closed_line(
            pts,
            Stroke::new(1.5_f32, col(ink, 1.0)),
        ));
    }
}

/// The tabs (Made, Used, Raw) and, on a tab with several cards, the pager.
#[allow(clippy::too_many_arguments)]
fn tabs(
    ui: &Ui,
    rx: f32,
    rw: f32,
    top: f32,
    book: &Book,
    view: &ItemView,
    card_i: usize,
    count: usize,
    beat: Beat,
) {
    let p = faded(ui.painter(), beat);
    let tab = book.viewer.tab.get();
    let mut x = rx;
    for (t, label, n) in [
        (Tab::Made, "Made", Some(view.made.len())),
        (Tab::Used, "Used", Some(view.used.len())),
        (Tab::Raw, "Raw", None),
    ] {
        let suffix = n.map_or(String::new(), |n| n.to_string());
        let w = plate::measure(&p, label, display_font(13.5))
            + if suffix.is_empty() {
                0.0
            } else {
                plate::measure(&p, &suffix, body_font(13.5)) + 5.0
            }
            + 22.0;
        let rect = Rect::from_min_size(Pos2::new(x, top + 2.0 + beat.rise), Vec2::new(w, TAB_H));
        let (resp, _) = chip(
            ui,
            &p,
            rect,
            Id::unique(("book_tab", label)),
            label,
            &suffix,
            tab == t,
            display_font(13.5),
            false,
        );
        if resp.clicked() && tab != t {
            book.viewer.tab.set(t);
            book.viewer.card.set(0);
            book.viewer.changed();
        }
        x += w + 6.0;
    }
    if tab != Tab::Raw && count > 1 {
        // The pager at the right end: previous, "2 / 3", next. Both wrap round.
        let label = format!("{} / {}", card_i + 1, count);
        let lw = plate::measure(&p, &label, body_font(13.0));
        let next = Rect::from_min_size(
            Pos2::new(rx + rw - TAB_H, top + 2.0 + beat.rise),
            Vec2::splat(TAB_H),
        );
        let prev = next.translate(Vec2::new(-(TAB_H + lw + 14.0), 0.0));
        plate::text(
            &p,
            Pos2::new((prev.right() + next.left()) / 2.0, prev.center().y),
            Align2::CENTER_CENTER,
            &label,
            body_font(13.0),
            theme::GLOW,
            1.0,
        );
        for (r, id, glyph, step) in [(prev, "prev", "‹", count - 1), (next, "next", "›", 1)] {
            let (resp, _) = chip(
                ui,
                &p,
                r,
                Id::unique(("book_pager", id)),
                glyph,
                "",
                false,
                display_font(18.0),
                false,
            );
            if resp.clicked() {
                book.viewer.card.set((card_i + step) % count);
                book.viewer.changed();
            }
        }
    }
}

/// The size an input slot takes so a card with `n` inputs fits `width`: the Pack's 50, shrunk down to 34.
fn slot_size(n: usize, width: f32, out_extra: f32) -> f32 {
    let fixed = ARROW_W + out_extra + (n.saturating_sub(1)) as f32 * PLUS_W;
    (((width - fixed) / (n as f32 + 1.0)) - 4.0).clamp(34.0, S)
}

/// One item slot on a card: raised, the icon, an optional count under it and a click that opens the item.
#[allow(clippy::too_many_arguments)]
fn part_slot(
    ui: &Ui,
    p: &Painter,
    rect: Rect,
    id: Id,
    part: &Part,
    here: bool,
    big: bool,
    forced: bool,
    tip_idx: usize,
    show_have: bool,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let (resp, hot, on) = hover(ui, id, rect, forced);
    let short = show_have && part.have < part.count;
    let face = raised(
        p,
        rect,
        Look {
            hot,
            press: resp.is_pointer_button_down_on() && !here,
            gold: big || (show_have && !short),
            ..Look::default()
        },
    );
    paint_icon(
        p,
        Rect::from_center_size(face.center(), Vec2::splat(rect.width() * 0.62)),
        &part.stack,
    );
    if part.count > 1 {
        plate::text(
            p,
            Pos2::new(face.right() - 4.0, face.bottom() - 3.0),
            Align2::RIGHT_BOTTOM,
            &part.count.to_string(),
            body_font(13.0),
            theme::CREAM,
            1.0,
        );
    }
    if show_have {
        // Under the slot, what the bag holds against what the card takes: green when it is enough, red when it is not.
        plate::text(
            p,
            Pos2::new(rect.center().x, rect.bottom() + 11.0),
            Align2::CENTER_CENTER,
            &format!("{} in bag", part.have),
            body_font(12.0),
            if short { LEVEL_LOCKED } else { LEVEL_DONE },
            1.0,
        );
    }
    if on {
        let mut t = slot_tip(&viewer::part_slot(part));
        t.hint = if here {
            "You are looking at this".into()
        } else {
            "Click to look it up".into()
        };
        *tips = Some((rect, tip_idx, t));
    }
    if resp.clicked() && !here {
        nav.to = Some(BookPage::Item(part.key));
    }
}

/// One recipe card: the inputs, an arrow and the output, the station and its note, and the Workbench button.
#[allow(clippy::too_many_arguments)]
fn card_view(
    ui: &Ui,
    r: Rect,
    book: &Book,
    card: &Card,
    this: &'static str,
    b: Beat,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let p = faded(ui.painter(), b);
    let r = r.translate(Vec2::new(0.0, b.rise - 0.0));
    let n = card.inputs.len();
    let pad = 14.0;
    let width = r.width() - 2.0 * pad;
    let sz = slot_size(n, width, 6.0);
    let out_sz = (sz + 6.0).min(S + 4.0);
    let total = n as f32 * sz + n.saturating_sub(1) as f32 * PLUS_W + ARROW_W + out_sz;
    let top = r.top() + 12.0 + (S - sz) / 2.0;
    let mut x = r.center().x - total / 2.0;
    let show_have = true;
    for (i, part) in card.inputs.iter().enumerate() {
        let rect = Rect::from_min_size(Pos2::new(x, top), Vec2::splat(sz));
        part_slot(
            ui,
            &p,
            rect,
            Id::unique(("book_in", i)),
            part,
            viewer_same(part.key, this),
            false,
            book.tip == Some(IN_TIP + i),
            IN_TIP + i,
            show_have,
            nav,
            tips,
        );
        x += sz;
        if i + 1 < n {
            plate::text(
                &p,
                Pos2::new(x + PLUS_W / 2.0, rect.center().y),
                Align2::CENTER_CENTER,
                "+",
                display_font(16.0),
                theme::FAINT,
                1.0,
            );
            x += PLUS_W;
        }
    }
    // The arrow, and over it a spark on a smelt.
    let ay = top + sz / 2.0;
    let ink = col(
        if card.output.is_some() {
            theme::GLOW
        } else {
            theme::FAINT
        },
        1.0,
    );
    let stroke = Stroke::new(2.5_f32, ink);
    let ax0 = x + 8.0;
    let ax1 = x + ARROW_W - 8.0;
    p.line_segment([Pos2::new(ax0, ay), Pos2::new(ax1, ay)], stroke);
    if card.output.is_some() {
        p.line_segment([Pos2::new(ax1, ay), Pos2::new(ax1 - 6.0, ay - 6.0)], stroke);
        p.line_segment([Pos2::new(ax1, ay), Pos2::new(ax1 - 6.0, ay + 6.0)], stroke);
    }
    x += ARROW_W;
    if let Some(out) = &card.output {
        let rect =
            Rect::from_min_size(Pos2::new(x, top + (sz - out_sz) / 2.0), Vec2::splat(out_sz));
        part_slot(
            ui,
            &p,
            rect,
            Id::unique("book_out"),
            out,
            viewer_same(out.key, this),
            true,
            book.tip == Some(OUT_TIP),
            OUT_TIP,
            false,
            nav,
            tips,
        );
    }
    // The station and its note, left, and the Workbench button, right.
    let ly = r.top() + 12.0 + S + 28.0;
    // With both buttons shown they name the stations, so the label is the short "Crafting" and never runs under them.
    let both = card
        .craft_key
        .and_then(orvale_core::gameplay::recipe::by_key)
        .is_some_and(|r| orvale_core::gameplay::recipe::fits_pack(&r));
    plate::text(
        &p,
        Pos2::new(r.left() + pad, ly),
        Align2::LEFT_CENTER,
        if both { "Crafting" } else { card.station },
        display_font(14.0),
        theme::GLOW,
        1.0,
    );
    if !card.note.is_empty() {
        plate::text(
            &p,
            Pos2::new(r.left() + pad, ly + 17.0),
            Align2::LEFT_CENTER,
            &card.note,
            body_font(13.0),
            theme::FAINT,
            1.0,
        );
    }
    if let Some(key) = card.craft_key {
        let w = 118.0;
        let rect = Rect::from_min_size(
            Pos2::new(r.right() - pad - w, ly - 12.0),
            Vec2::new(w, 24.0),
        );
        let (resp, _) = chip(
            ui,
            &p,
            rect,
            Id::unique("book_to_bench"),
            "To the Workbench",
            "",
            card.ready,
            display_font(12.5),
            false,
        );
        if resp.clicked() {
            nav.bench = Some(workbench::Act::Fill(key));
            nav.to = Some(BookPage::Tile(Tile::Crafting));
        }
        // The Pack's 2 by 2 grid takes any recipe with four kinds or fewer: fill it and turn back to the Pack.
        if both {
            let pw = 104.0;
            let prect = Rect::from_min_size(
                Pos2::new(rect.left() - 8.0 - pw, rect.top()),
                Vec2::new(pw, 24.0),
            );
            let (resp, _) = chip(
                ui,
                &p,
                prect,
                Id::unique("book_to_pack"),
                "Fill Pack grid",
                "",
                card.ready,
                display_font(12.5),
                false,
            );
            if resp.clicked() {
                let shift = ui.input(|i| i.modifiers.shift);
                nav.pack_fill = Some((key, shift));
            }
        }
    }
}

fn viewer_same(a: &str, b: &str) -> bool {
    orvale_core::ids::same_key(a, b)
}

/// The Raw tab: what the item costs in raw materials, as slots with what the bag holds under each.
fn raw_card(
    ui: &Ui,
    r: Rect,
    book: &Book,
    view: &ItemView,
    b: Beat,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let p = faded(ui.painter(), b);
    let r = r.translate(Vec2::new(0.0, b.rise));
    if view.raw.is_empty() {
        let line = if view.made.is_empty() {
            "It is a raw material: nothing makes it."
        } else {
            "Nothing to add up."
        };
        plate::text(
            &p,
            r.center(),
            Align2::CENTER_CENTER,
            line,
            body_font(14.0),
            theme::FAINT,
            1.0,
        );
        return;
    }
    plate::text(
        &p,
        Pos2::new(r.left() + 14.0, r.top() + 14.0),
        Align2::LEFT_CENTER,
        &format!("One {}, all the way down", view.name),
        display_font(14.0),
        theme::GLOW,
        1.0,
    );
    let n = view.raw.len();
    let width = r.width() - 28.0;
    let sz = if n > 6 { 36.0 } else { 44.0 };
    let per_row = ((width + 8.0) / (sz + 8.0)).floor().max(1.0) as usize;
    for (i, part) in view.raw.iter().enumerate() {
        let (row, col_i) = (i / per_row, i % per_row);
        let in_row = per_row.min(n - row * per_row);
        let row_w = in_row as f32 * sz + (in_row as f32 - 1.0) * 8.0;
        let x0 = r.center().x - row_w / 2.0;
        let rect = Rect::from_min_size(
            Pos2::new(
                x0 + col_i as f32 * (sz + 8.0),
                r.top() + 30.0 + row as f32 * (sz + 18.0),
            ),
            Vec2::splat(sz),
        );
        part_slot(
            ui,
            &p,
            rect,
            Id::unique(("book_raw", i)),
            part,
            false,
            false,
            book.tip == Some(IN_TIP + i),
            IN_TIP + i,
            true,
            nav,
            tips,
        );
    }
}

/// A tab with nothing on it: where the item comes from instead, or that nothing uses it.
fn empty_card(ui: &Ui, r: Rect, view: &ItemView, tab: Tab, hidden: usize, b: Beat) {
    let p = faded(ui.painter(), b);
    let r = r.translate(Vec2::new(0.0, b.rise));
    let (head, line) = match tab {
        Tab::Made => match view.gathered {
            Some(src) => ("Found, not made", src.to_string()),
            None => (
                "Not made from other items",
                "It comes from the world, or from a villager.".to_string(),
            ),
        },
        _ if hidden > 0 => (
            "Nothing you know uses it yet",
            "Gather more materials to find what it goes into.".to_string(),
        ),
        _ => (
            "Nothing uses it",
            "No recipe, furnace or fuel takes it.".to_string(),
        ),
    };
    plate::text(
        &p,
        r.center() + Vec2::new(0.0, -10.0),
        Align2::CENTER_CENTER,
        head,
        display_font(16.0),
        theme::CREAM,
        1.0,
    );
    plate::text(
        &p,
        r.center() + Vec2::new(0.0, 12.0),
        Align2::CENTER_CENTER,
        &line,
        body_font(13.5),
        theme::FAINT,
        1.0,
    );
}
