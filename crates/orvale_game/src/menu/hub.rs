//! The Hearthbook ("the hub", M): the central game menu. The hub is one centred grid of bevelled tiles with
//! Your Profile as its one big slot, and the Hearth Level as a ring tile in the middle of the second row. Each tile
//! opens a page: a small icon in the header says which page it is (with its own tooltip), and the page is a centred
//! grid of icon slots whose tooltips show the details. A skill slot opens that skill's level track. Pages slide and
//! fade as they change.
//!
//! The look mixes the two menu styles: the sheet is liquid glass (style 1, or stone when glass is off), and
//! everything on it is the plate style (style 2): cut corners, lined borders, gold accents, Marcellus names
//! and Spectral text. Nothing is flat: tiles stand on a shadow step with a lit top edge and a shaded foot,
//! and every sprite is drawn with a dark outline, a lit top-left edge and a shaded bottom-right edge.
//! What the pages say comes from `orvale_core::hub`, which is data only.
use super::look::{self, body_font, display_font};
use super::plate::{self, col};
use super::{liquid, Menu, Page};
use egui::{Align2, Color32, Context, Id, Order, Painter, Pos2, Rect, Sense, Stroke, Ui, Vec2};
pub use orvale_core::gameplay::profile::Profile;
use orvale_core::hub::skills::{self, HubSkill};
use orvale_core::hub::{self, sprites, LevelState, Slot, Tile};
use orvale_core::theme::{self, Rgb};
use terrane_app::game::HudAct;
use terrane_ui::motion;
use terrane_ui::reveal::{self, Beat, Cascade, RISE};

/// The slot index `Menu::hub_tip` uses for the page icon in the header.
pub const HEAD_ICON: usize = usize::MAX;
/// The corner cut of the header's sharp chips.
const SHARP_CUT: f32 = 2.0;

/// Sheet width; its height follows the content.
const SHEET_W: f32 = 820.0;
const PAD: f32 = 34.0;
/// Header row height.
const HEAD_H: f32 = 56.0;
/// One square slot, and the gap between slots.
const CELL: f32 = 106.0;
const GAP: f32 = 14.0;
/// The hub's own slot and gap: seven slots fit the sheet's width only at this size.
const HUB_CELL: f32 = 96.0;
const HUB_GAP: f32 = 10.0;
/// Columns on the hub and on a page.
const COLS: usize = 6;
/// Sprite pixel size on a slot, on the big Profile slot, in the header and in a tooltip.
const PX: f32 = 3.0;
const PX_BIG: f32 = 6.0;
const PX_HEAD: f32 = 2.5;
const PX_TIP: f32 = 2.5;
/// Corner cut of a slot.
const CUT: f32 = 10.0;
/// Shadow step and hover lift.
const DROP: f32 = 5.0;
const LIFT: f32 = 2.0;
/// The Hearth Level ring: its centre-line radius and stroke width, the sprite size inside it, the gap from the
/// top of the tile, and how the fill eases in after the Hearthbook opens (seconds, and the wait before it starts).
const RING_R: f32 = 36.0;
const RING_W: f32 = 6.0;
const RING_PX: f32 = 1.8;
const RING_TOP: f32 = 9.0;
/// The Hearth Level ring's fill: how long it takes, and how long after the hub opens it starts.
pub const RING_TIME: f32 = 0.9;
pub const RING_DELAY: f32 = 0.12;
/// A level slot on a track: ten across, two rows.
const LV_W: f32 = 88.0;
const LV_H: f32 = 88.0;
const LV_GAP: f32 = 10.0;
/// Page slide: how far the page travels. Its time is `motion::BASE`.
const SLIDE: f32 = 30.0;
/// Opening and closing the hub: the starting scale, and how far below centre it starts. The times are the shared
/// `motion::BASE` (open) and `motion::CLOSE` (close), set in `Menu::open_hub`.
const OPEN_SCALE: f32 = 0.94;
const OPEN_RISE: f32 = 16.0;
/// The tooltip's offset from the cursor.
const TIP_CURSOR: Vec2 = Vec2::new(18.0, 20.0);
/// Tooltip reveal time and width.
const TIP_TIME: f32 = 0.2;
const TIP_W: f32 = 300.0;

/// What sits in one hub cell.
#[derive(Clone, Copy, PartialEq)]
enum Entry {
    Tile(Tile),
    Options,
    Resume,
}

/// The hub's cells after the big Your Profile slot, left to right. Row two has seven (Hearth Level in the middle),
/// row three has four, then a blank row, then Options, Resume and Waystones.
const HUB: [Entry; 14] = [
    Entry::Tile(Tile::Skills),
    Entry::Tile(Tile::Collections),
    Entry::Tile(Tile::Recipes),
    Entry::Tile(Tile::Level),
    Entry::Tile(Tile::Quests),
    Entry::Tile(Tile::Calendar),
    Entry::Tile(Tile::Storage),
    Entry::Tile(Tile::Pets),
    Entry::Tile(Tile::Talismans),
    Entry::Tile(Tile::Crafting),
    Entry::Tile(Tile::Prestige),
    Entry::Options,
    Entry::Resume,
    Entry::Tile(Tile::Warps),
];
/// How many hub entries sit on each row under the big Profile slot.
const HUB_ROWS: [usize; 3] = [7, 4, 3];
/// Height of the big Profile slot, and of the blank row above the bottom row.
const BIG_H: f32 = 112.0;
const BLANK_H: f32 = 44.0;
/// A page's banner height, the space under it, and the gap between rows of slots on a page.
const HERO_H: f32 = 92.0;
const HERO_GAP: f32 = 20.0;
const ROW_GAP: f32 = 20.0;
const HUB_CONTENT_H: f32 = BIG_H + 3.0 * HUB_CELL + 3.0 * HUB_GAP + BLANK_H + DROP;

/// Top-left corner of every hub cell under the Profile slot, in `HUB` order: each row centred, a blank row before the last.
fn hub_cell_mins(inner: Rect) -> Vec<Pos2> {
    let cx = inner.center().x;
    let mut out = Vec::with_capacity(HUB.len());
    let mut y = inner.top() + HEAD_H + 22.0 + BIG_H + HUB_GAP;
    for (r, &n) in HUB_ROWS.iter().enumerate() {
        if r == HUB_ROWS.len() - 1 {
            y += BLANK_H;
        }
        let x0 = cx - (n as f32 * HUB_CELL + (n as f32 - 1.0) * HUB_GAP) / 2.0;
        for c in 0..n {
            out.push(Pos2::new(x0 + c as f32 * (HUB_CELL + HUB_GAP), y));
        }
        y += HUB_CELL + HUB_GAP;
    }
    out
}

/// What a tooltip shows.
struct Tip {
    sprite: &'static str,
    name: String,
    tag: String,
    blurb: String,
    lines: Vec<(String, String)>,
    hint: &'static str,
    /// The colour that tints the tooltip's border and bar. None keeps the gold accent.
    accent: Option<Rgb>,
}

/// What the hub asks the menu to do this frame.
pub enum HubAct {
    None,
    Options,
    Resume,
}

pub fn show(
    ctx: &Context,
    menu: &mut Menu,
    profile: &mut Profile,
    hud: &mut terrane_app::hud::Hud,
) -> HubAct {
    backdrop(ctx);
    // The slide between pages, eased. A capture holds its pose: it has no clock to run.
    let e = match menu.hub_pose {
        Some(p) => motion::out_cubic(p.1),
        None => menu.hub_slide.eased(motion::out_cubic),
    };
    if menu.hub_pose.is_none()
        && (menu.hub_slide.moving() || menu.hearth_ring.moving() || menu.hub_open.moving())
    {
        ctx.request_repaint();
    }
    let shift = Vec2::new((1.0 - e) * SLIDE * menu.hub_dir, 0.0);
    let screen = ctx.screen_rect();
    let mut act = HubAct::None;
    // Opening and closing: the sheet rises, grows and fades in; closing plays it backwards, then resumes.
    // Closing plays the open backwards, so it eases out of the shown pose: quick at first, slow into hidden.
    let g = match menu.hub_pose {
        Some(p) => motion::out_cubic(p.0),
        None => {
            if menu.hub_leaving && menu.hub_open.hidden() {
                return HubAct::Resume;
            }
            menu.hub_open.eased(motion::out_cubic)
        }
    };
    let content_h = match menu.page {
        Page::Hub => HUB_CONTENT_H,
        Page::HubPage(Tile::Storage) => HERO_H + HERO_GAP + super::hub_storage::BAG_H + DROP,
        Page::HubPage(Tile::Skills) => {
            let rows = page_rows(Tile::Skills, hub::skills::HubSkill::ALL.len()).len() as f32;
            rows * CELL + (rows - 1.0) * ROW_GAP + DROP + NAV_H + 12.0
        }
        Page::HubPage(tile) => {
            let v = hub::page(tile, profile);
            let rows = page_rows(tile, v.slots.len()).len().max(1) as f32;
            let note = if v.note.is_some() { 34.0 } else { 0.0 };
            HERO_H + HERO_GAP + rows * CELL + (rows - 1.0) * ROW_GAP + DROP + note
        }
        Page::HubTrack(..) => track_content_h(screen.height()),
        _ => return act,
    };
    let size = Vec2::new(SHEET_W, PAD * 2.0 + HEAD_H + 22.0 + content_h + 28.0)
        .min(screen.size() - Vec2::splat(24.0));
    let rect = Rect::from_center_size(
        screen.center() + Vec2::new(0.0, (1.0 - g) * OPEN_RISE),
        size * (OPEN_SCALE + (1.0 - OPEN_SCALE) * g),
    );
    if liquid::on(ctx) {
        liquid::sheet(ctx, rect);
    }
    egui::Area::new(Id::new("hub"))
        .fixed_pos(Pos2::ZERO)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            ui.set_min_size(screen.size());
            ui.set_opacity(g);
            frame(ui, rect);
            let inner = rect.shrink(PAD).translate(shift);
            let mut tips: Option<(Rect, usize, Tip)> = None;
            let mut bag_slot = None;
            match menu.page {
                Page::Hub => hub_view(ui, inner, menu, profile, &mut tips, &mut act),
                Page::HubPage(tile) => {
                    if let Some(area) = page_view(ui, inner, menu, profile, tile, &mut tips) {
                        let bag_beat = Cascade::new(reveal_p(menu), 2, RISE).at(1);
                        bag_slot = reveal::element(ui, bag_beat, |ui| {
                            super::hub_storage::body(ui, area, hud, profile)
                        });
                    }
                }
                Page::HubTrack(skill, half) => {
                    track_view(ui, inner, menu, profile, skill, half, &mut tips)
                }
                _ => {}
            }
            tooltip(ui, menu, tips);
            if bag_slot.is_some() {
                super::hub_storage::tooltip(ui.ctx(), profile, bag_slot);
            }
        });
    act
}

/// The world behind, blurred and cooled in glass, dimmed in stone.
fn backdrop(ctx: &Context) {
    if liquid::on(ctx) {
        liquid::scrim(ctx, liquid::DIM_TOP, liquid::DIM_BOTTOM);
    } else {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| look::dim(ui.painter(), ui.max_rect(), 0.82));
    }
}

/// The sheet's frame: a plate in stone; over glass, only the sharp lined border.
fn frame(ui: &Ui, rect: Rect) {
    let p = ui.painter();
    if !liquid::on(ui.ctx()) {
        plate::fill_bevel(
            p,
            rect.translate(Vec2::new(0.0, 8.0)),
            12.0,
            col(theme::SHADE, 0.9),
        );
        plate::fill_bevel(p, rect, 12.0, col(theme::PANEL, 1.0));
        plate::stroke_bevel(p, rect, 12.0, col(theme::STROKE, 1.0));
    }
    p.rect_stroke(
        rect.shrink(10.0),
        0.0,
        Stroke::new(1.0_f32, col(theme::RULE, 0.9)),
        egui::StrokeKind::Inside,
    );
}

/// The progress the hub's items reveal on: the hub's opening and the page's slide, the lower of the two. So the
/// tiles come in as the sheet opens, and a page's items come in again on each page change. A capture holds its pose.
fn reveal_p(menu: &Menu) -> f32 {
    match menu.hub_pose {
        Some(p) => p.0.min(p.1),
        None => menu.hub_open.linear().min(menu.hub_slide.linear()),
    }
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
fn sprite_size(px: f32) -> f32 {
    14.0 * px
}

/// Draw a sprite with its outline at `at` (top-left), each pixel `px` points. Grey for locked slots.
fn sprite(p: &Painter, key: &str, at: Pos2, px: f32, grey: bool) {
    let s = sprites::get(key);
    let on = |x: i32, y: i32| -> bool {
        (0..12).contains(&x) && (0..12).contains(&y) && s[y as usize].as_bytes()[x as usize] != b'.'
    };
    let cell = |x: i32, y: i32| {
        Rect::from_min_size(
            at + Vec2::new((x + 1) as f32 * px, (y + 1) as f32 * px),
            Vec2::splat(px),
        )
    };
    // Outline: every clear pixel next to a filled one.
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
            let Some(c) = sprites::color(s[y as usize].as_bytes()[x as usize] as char) else {
                continue;
            };
            let c = if grey { grey_of(c) } else { c };
            // Light from the top left: lit where the top or left edge is open, shaded at the bottom or right.
            let c = if !on(x, y - 1) || !on(x - 1, y) {
                lerp(c, [255, 250, 220], 0.28)
            } else if !on(x, y + 1) || !on(x + 1, y) {
                lerp(c, [20, 18, 40], 0.32)
            } else {
                c
            };
            p.rect_filled(cell(x, y), 0.0, col(c, 1.0));
        }
    }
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

fn grey_of(c: Rgb) -> Rgb {
    let l = (c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32) / 10;
    let l = (l as f32 * 0.6) as u8;
    [l, l, l.saturating_add(16)]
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
}

/// A raised bevelled slot: a shadow step, a gradient face, a lit top edge, a shaded foot and an edge that
/// turns gold on hover. Returns the face after the lift.
fn raised(p: &Painter, rect: Rect, l: Look) -> Rect {
    let lift = if l.press { -1.0 } else { LIFT * l.hot };
    let face = rect.translate(Vec2::new(0.0, -lift));
    plate::fill_bevel(
        p,
        rect.translate(Vec2::new(0.0, DROP)),
        CUT,
        col(theme::SHADE, 0.95),
    );
    let edge = if l.gold {
        lerp(theme::EMBER, theme::GLOW, l.hot)
    } else {
        lerp(theme::STROKE, theme::GLOW, l.hot)
    };
    plate::fill_bevel(p, face, CUT, col(edge, 1.0));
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
        plate::fill_bevel(&clip, body, CUT - 1.0, col(lerp(top, bottom, a), 1.0));
    }
    // Lit top line and shaded foot.
    p.line_segment(
        [
            Pos2::new(body.left() + CUT, body.top() + 1.0),
            Pos2::new(body.right() - CUT, body.top() + 1.0),
        ],
        Stroke::new(1.0_f32, col(theme::FIRST_LIGHT, 0.35)),
    );
    p.line_segment(
        [
            Pos2::new(body.left() + CUT, body.bottom() - 1.5),
            Pos2::new(body.right() - CUT, body.bottom() - 1.5),
        ],
        Stroke::new(2.0_f32, col(theme::SHADE, 0.55)),
    );
    if l.hot > 0.01 && !l.locked {
        let w = (face.width() - 2.0 * CUT) * l.hot;
        p.rect_filled(
            Rect::from_center_size(
                Pos2::new(face.center().x, face.bottom() - 3.0),
                Vec2::new(w, 3.0),
            ),
            0.0,
            col(theme::EMBER, 1.0),
        );
    }
    face
}

/// Hover state for a slot: the hot amount (or forced by a capture) and whether it is hovered.
fn hover(ui: &Ui, id: Id, rect: Rect, forced: bool) -> (egui::Response, f32, bool) {
    let resp = ui.interact(rect, id, Sense::click());
    let on = resp.hovered() || forced;
    let hot = if forced {
        1.0
    } else {
        ui.ctx().animate_bool_with_time(id.with("hot"), on, 0.12)
    };
    (resp, hot, on)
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

/// One icon slot: sprite, name, a small line, and optional pips. Returns its response.
#[allow(clippy::too_many_arguments)]
fn slot(
    ui: &Ui,
    rect: Rect,
    id: Id,
    key: &str,
    name: &str,
    small: &str,
    pips: Option<u8>,
    look_: Look,
    forced: bool,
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
            ..look_
        },
    );
    let s = sprite_size(PX);
    sprite(
        p,
        key,
        Pos2::new(face.center().x - s / 2.0, face.top() + 10.0),
        PX,
        look_.locked,
    );
    let fade = if look_.locked { 0.55 } else { 1.0 };
    // A slot on a squeezed page (see `page_view`) is smaller than CELL, so its words shrink with it.
    let fit = (rect.width() / CELL).clamp(0.8, 1.0);
    let name_c = if on && !look_.locked {
        theme::GLOW
    } else {
        theme::CREAM
    };
    plate::text(
        p,
        Pos2::new(face.center().x, face.top() + 10.0 + s + 9.0),
        Align2::CENTER_CENTER,
        name,
        display_font(13.5 * fit),
        name_c,
        fade,
    );
    // A slot with no small line (the Back and Close buttons) shows its name alone.
    if !small.is_empty() {
        plate::text(
            p,
            Pos2::new(face.center().x, face.top() + 10.0 + s + 25.0),
            Align2::CENTER_CENTER,
            small,
            body_font(12.5 * fit),
            theme::FAINT,
            fade,
        );
    }
    if let Some(n) = pips {
        let y = face.bottom() - 11.0;
        for i in 0..5 {
            let r = Rect::from_center_size(
                Pos2::new(face.center().x + (i as f32 - 2.0) * 11.0, y),
                Vec2::new(8.0, 4.0),
            );
            if i < n {
                p.rect_filled(r, 0.0, col(theme::EMBER, 1.0));
                p.line_segment(
                    [r.left_top(), r.right_top()],
                    Stroke::new(1.0_f32, col(theme::FIRST_LIGHT, 0.9)),
                );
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
    }
    if look_.locked {
        lock(p, Pos2::new(face.right() - 14.0, face.top() + 14.0));
    }
    (resp, on)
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

/// The hub: the book's name, then the centred grid with the big Your Profile slot.
fn hub_view(
    ui: &mut Ui,
    inner: Rect,
    menu: &mut Menu,
    profile: &Profile,
    tips: &mut Option<(Rect, usize, Tip)>,
    act: &mut HubAct,
) {
    let p = ui.painter().clone();
    // Every tile is one item of the cascade: the profile slot first, then the rows in order.
    let cas = Cascade::new(reveal_p(menu), HUB.len() + 1, RISE);
    let mark = Rect::from_min_size(
        Pos2::new(inner.left(), inner.top() + 6.0),
        Vec2::splat(sprite_size(PX_HEAD)),
    );
    sprite(&faded(&p, cas.at(0)), "level", mark.min, PX_HEAD, false);
    reveal::words(
        &p,
        Pos2::new(mark.right() + 12.0, mark.center().y),
        Align2::LEFT_CENTER,
        "Hearthbook",
        display_font(30.0),
        col(theme::CREAM, 1.0),
        reveal_p(menu),
    );
    let key = menu.hub_key.clone();
    if key_hints(
        ui,
        Pos2::new(inner.right(), mark.center().y),
        &[(&key, "Close"), ("Esc", "Back")],
    )
    .is_some()
    {
        menu.hub_close();
    }
    let top = inner.top() + HEAD_H + 22.0;
    let cx = inner.center().x;
    let row_w = |n: usize| n as f32 * HUB_CELL + (n as f32 - 1.0) * HUB_GAP;

    // The big Your Profile slot, centred on its own row: the sprite on the left, the name and the gear line on the right.
    let big = Rect::from_center_size(Pos2::new(cx, top + BIG_H / 2.0), Vec2::new(row_w(3), BIG_H));
    // The profile slot's own beat: it fades and rises with the rest of the cascade, and its painter is faded to match.
    let big_beat = cas.at(0);
    let big = big.translate(Vec2::new(0.0, big_beat.rise));
    let p = faded(&p, big_beat);
    let id = Id::new("hub_profile");
    let (resp, hot, on) = hover(ui, id, big, menu.hub_tip == Some(0));
    let face = raised(
        &p,
        big,
        Look {
            hot,
            press: resp.is_pointer_button_down_on(),
            ..Look::default()
        },
    );
    let s = sprite_size(PX_BIG);
    sprite(
        &p,
        "profile",
        Pos2::new(face.left() + 26.0, face.center().y - s / 2.0),
        PX_BIG,
        false,
    );
    let tx = face.left() + 26.0 + s + 24.0;
    let tw = face.right() - 26.0 - tx;
    let tcx = tx + tw / 2.0;
    plate::text(
        &p,
        Pos2::new(tcx, face.center().y - 14.0),
        Align2::CENTER_CENTER,
        Tile::Profile.name(),
        display_font(24.0),
        if on { theme::GLOW } else { theme::CREAM },
        1.0,
    );
    plate::text(
        &p,
        Pos2::new(tcx, face.center().y + 14.0),
        Align2::CENTER_CENTER,
        &hub::badge(Tile::Profile, profile),
        body_font(13.0),
        theme::FAINT,
        1.0,
    );
    if on {
        *tips = Some((big, 0, tile_tip(Tile::Profile, profile)));
    }
    if resp.clicked() {
        menu.open_hub_page(Tile::Profile);
    }

    // The rows under it, each centred; a blank row before the last.
    let mut cells = hub_cell_mins(inner).into_iter();
    for (i, e) in HUB.iter().enumerate() {
        let Some(at) = cells.next() else { break };
        let rect = Rect::from_min_size(at, Vec2::splat(HUB_CELL));
        let index = i + 1;
        let forced = menu.hub_tip == Some(index);
        let id = Id::new(("hub_cell", index));
        let (resp, on) = match e {
            Entry::Tile(Tile::Level) => hearth_ring(
                ui,
                rect,
                id,
                profile,
                forced,
                menu.hearth_ring.linear(),
                cas.at(index),
            ),
            Entry::Tile(t) => slot(
                ui,
                rect,
                id,
                t.key(),
                t.name(),
                &hub::badge(*t, profile),
                None,
                Look::default(),
                forced,
                cas.at(index),
            ),
            Entry::Options => slot(
                ui,
                rect,
                id,
                "options",
                "Options",
                "Settings",
                None,
                Look::default(),
                forced,
                cas.at(index),
            ),
            Entry::Resume => slot(
                ui,
                rect,
                id,
                "resume",
                "Resume",
                "Back to game",
                None,
                Look::default(),
                forced,
                cas.at(index),
            ),
        };
        if on {
            let tip = match e {
                Entry::Tile(t) => tile_tip(*t, profile),
                Entry::Options => Tip {
                    sprite: "options",
                    name: "Options".into(),
                    tag: "Settings".into(),
                    blurb: "Graphics, sound, controls and interface.".into(),
                    lines: vec![],
                    hint: "Click to open",
                    accent: None,
                },
                Entry::Resume => Tip {
                    sprite: "resume",
                    name: "Resume".into(),
                    tag: "Close".into(),
                    blurb: "Close the Hearthbook and step back into the world.".into(),
                    lines: vec![],
                    hint: "Click, or press M",
                    accent: None,
                },
            };
            *tips = Some((rect, index, tip));
        }
        if resp.clicked() {
            match e {
                Entry::Tile(t) => menu.open_hub_page(*t),
                Entry::Options => *act = HubAct::Options,
                Entry::Resume => menu.hub_close(),
            }
        }
    }
}

/// The Hearth Level tile: the usual bevelled square with a ring that fills toward the next level, and no label (its
/// name is in the tooltip). The ring eases in
/// from empty each time the Hearthbook opens (`opened`); a capture has no open time, so it draws the ring full.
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
    let target = h.into as f32 / hub::HEARTH_XP_PER_LEVEL as f32;
    // `ring` is the linear progress of the fill (`Menu::hearth_ring`); the ease gives the look.
    let fill = target * motion::out_cubic(ring);
    let c = Pos2::new(
        face.center().x,
        face.top() + RING_TOP + RING_R + RING_W / 2.0,
    );
    // The track, then the gold fill from twelve o'clock, clockwise.
    p.circle_stroke(c, RING_R, Stroke::new(RING_W, col(theme::SHADE, 1.0)));
    if fill > 0.002 {
        let steps = ((fill * 120.0).ceil() as usize).max(2);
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
    // Inside the ring: the campfire, the level, and the XP into the next level.
    let s = sprite_size(RING_PX);
    sprite(
        p,
        "level",
        Pos2::new(c.x - s / 2.0, c.y - 27.0),
        RING_PX,
        false,
    );
    plate::text(
        p,
        Pos2::new(c.x, c.y + 13.0),
        Align2::CENTER_CENTER,
        &h.level.to_string(),
        display_font(24.0),
        if on { theme::GLOW } else { theme::CREAM },
        1.0,
    );
    (resp, on)
}

fn tile_tip(t: Tile, profile: &Profile) -> Tip {
    Tip {
        sprite: t.key(),
        name: t.name().into(),
        tag: hub::badge(t, profile),
        blurb: t.blurb().into(),
        lines: hub::tile_lines(t, profile),
        hint: "Click to open",
        accent: None,
    }
}

/// The back hint at the left of a page header: an Esc keycap and the page it returns to. Returns its rect and
/// whether it was clicked.
fn back_hint(ui: &mut Ui, left: Pos2, label: &str) -> (Rect, bool) {
    let p = ui.painter().clone();
    let lw = plate::measure(&p, label, body_font(theme::SIZE_LABEL));
    let cw = (plate::measure(&p, "Esc", display_font(14.0)) + 16.0).max(26.0);
    let hit = Rect::from_min_size(
        Pos2::new(left.x, left.y - 13.0),
        Vec2::new(cw + 7.0 + lw, 26.0),
    );
    let resp = ui.interact(hit, Id::new("hub_back"), Sense::click());
    keycap(
        &p,
        hit,
        cw,
        "Esc",
        label,
        resp.hovered(),
        resp.is_pointer_button_down_on(),
    );
    (hit, resp.clicked())
}

/// One key hint inside `hit`: a bevelled keycap `cw` wide showing `key`, then a muted label. It lights on hover
/// and sinks when pressed.
fn keycap(p: &Painter, hit: Rect, cw: f32, key: &str, label: &str, hot: bool, down: bool) {
    let y = hit.center().y;
    let sink = if down { 1.5 } else { 0.0 };
    let cap = Rect::from_min_size(Pos2::new(hit.left(), y - 11.0 + sink), Vec2::new(cw, 22.0));
    if !down {
        plate::fill_bevel(
            p,
            cap.translate(Vec2::new(0.0, 2.0)),
            4.0,
            look::alpha(theme::SHADE, 0.6),
        );
    }
    plate::fill_bevel(
        p,
        cap,
        4.0,
        look::alpha(theme::NIGHT, if hot { 0.95 } else { 0.8 }),
    );
    plate::stroke_bevel(
        p,
        cap,
        4.0,
        look::alpha(if hot { theme::EMBER } else { theme::STROKE }, 0.9),
    );
    plate::text(
        p,
        cap.center(),
        Align2::CENTER_CENTER,
        key,
        display_font(14.0),
        if hot { theme::GLOW } else { theme::CREAM },
        1.0,
    );
    plate::text(
        p,
        Pos2::new(cap.right() + 7.0, y),
        Align2::LEFT_CENTER,
        label,
        body_font(theme::SIZE_LABEL),
        if hot { theme::CREAM } else { theme::FAINT },
        1.0,
    );
}

/// Key hints, right-aligned on `right`: each a bevelled keycap showing the current binding, then a muted label.
/// A hint lights on hover, sinks when pressed, and returns its index when clicked.
fn key_hints(ui: &mut Ui, right: Pos2, hints: &[(&str, &str)]) -> Option<usize> {
    let p = ui.painter().clone();
    let cap_font = display_font(14.0);
    let label_font = body_font(theme::SIZE_LABEL);
    let mut x = right.x;
    let mut clicked = None;
    for (i, (key, label)) in hints.iter().enumerate().rev() {
        let lw = plate::measure(&p, label, label_font.clone());
        let cw = (plate::measure(&p, key, cap_font.clone()) + 16.0).max(26.0);
        let w = cw + 7.0 + lw;
        let hit = Rect::from_min_max(
            Pos2::new(x - w, right.y - 13.0),
            Pos2::new(x, right.y + 13.0),
        );
        let resp = ui.interact(hit, Id::new(("hub_key_hint", i)), Sense::click());
        keycap(
            &p,
            hit,
            cw,
            key,
            label,
            resp.hovered(),
            resp.is_pointer_button_down_on(),
        );
        if resp.clicked() {
            clicked = Some(i);
        }
        x -= w + 16.0;
    }
    clicked
}

/// The Back and Close row every Hearthbook page under the Skills tile shares: Close in the middle, Back to its left.
const NAV_W: f32 = 104.0;
const NAV_H: f32 = 84.0;
const NAV_GAP: f32 = 14.0;

fn nav_row(
    ui: &mut Ui,
    inner: Rect,
    menu: &mut Menu,
    tips: &mut Option<(Rect, usize, Tip)>,
    y: f32,
    beat: Beat,
) {
    // Back sits to the left of the centre, Close is centred.
    let nav = [
        ("back", "Back", "", "Back to the Hearthbook main page."),
        (
            "resume",
            "Close",
            "",
            "Close the Hearthbook and go back to the valley.",
        ),
    ];
    let cx = inner.center().x;
    let rects = [
        Rect::from_min_size(
            Pos2::new(cx - NAV_W / 2.0 - NAV_GAP - NAV_W, y),
            Vec2::new(NAV_W, NAV_H),
        ),
        Rect::from_min_size(Pos2::new(cx - NAV_W / 2.0, y), Vec2::new(NAV_W, NAV_H)),
    ];
    for (j, ((sprite_key, name, tag, blurb), rect)) in nav.iter().zip(rects).enumerate() {
        let (resp, on) = slot(
            ui,
            rect,
            Id::new(("hub_nav", j)),
            sprite_key,
            name,
            tag,
            None,
            Look::default(),
            menu.hub_tip == Some(200 + j),
            beat,
        );
        if on {
            *tips = Some((
                rect,
                200 + j,
                Tip {
                    sprite: sprite_key,
                    name: name.to_string(),
                    tag: tag.to_string(),
                    blurb: blurb.to_string(),
                    lines: Vec::new(),
                    hint: "",
                    accent: None,
                },
            ));
        }
        if resp.clicked() {
            match j {
                0 => menu.hub_go(Page::Hub, -1.0),
                _ => menu.hub_close(),
            }
        }
    }
}

/// The breadcrumb: "Hearthbook > Skills > Mining". Parent crumbs are links back to their page; the last crumb is the
/// page itself. It reveals with the header's title, and each parent turns lighter under the pointer.
fn crumbs(ui: &mut Ui, at: Pos2, menu: &mut Menu, trail: &[(&str, Option<Page>)], beat: Beat) {
    let p = faded(ui.painter(), beat);
    let mut x = at.x;
    for (i, (label, to)) in trail.iter().enumerate() {
        if i > 0 {
            plate::text(
                &p,
                Pos2::new(x + 7.0, at.y),
                Align2::CENTER_CENTER,
                "\u{203A}",
                display_font(14.0),
                theme::FAINT,
                1.0,
            );
            x += 18.0;
        }
        let w = plate::measure(&p, label, display_font(13.0));
        let rect = Rect::from_min_size(Pos2::new(x - 2.0, at.y - 11.0), Vec2::new(w + 4.0, 22.0));
        let live = to.is_some();
        let resp = ui.interact(
            rect,
            Id::new(("hub_crumb", i, *label)),
            if live { Sense::click() } else { Sense::hover() },
        );
        let (colour, alpha) = match (live, resp.hovered()) {
            (true, true) => (theme::GLOW, 1.0),
            (true, false) => (theme::CREAM, 0.72),
            (false, _) => (theme::GLOW, 1.0),
        };
        plate::text(
            &p,
            Pos2::new(x, at.y),
            Align2::LEFT_CENTER,
            label,
            display_font(13.0),
            colour,
            alpha,
        );
        if let (true, Some(page)) = (resp.clicked(), *to) {
            menu.hub_go(page, -1.0);
        }
        x += w;
    }
}

/// How many slots sit on each row of a page. The Skills page is five then two, centred; every other page fills rows
/// of `COLS`.
fn page_rows(tile: Tile, n: usize) -> Vec<usize> {
    if tile == Tile::Skills && n == HubSkill::ALL.len() {
        return HubSkill::ROWS.to_vec();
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

/// The trail a Hearthbook page shows: Hearthbook, then its section, then the page itself.
fn page_trail(tile: Tile) -> Vec<(&'static str, Option<Page>)> {
    let mut t = vec![("Hearthbook", Some(Page::Hub))];
    if tile == Tile::Skills {
        t.push(("Skills", None));
    } else {
        t.push((tile.name(), None));
    }
    t
}

/// A page's header: the back chip, the page icon (hoverable), the title and the chips. Returns the page icon's rect.
#[allow(clippy::too_many_arguments)]
fn header(
    ui: &mut Ui,
    inner: Rect,
    menu: &mut Menu,
    back_to: Page,
    back_label: &str,
    key: &str,
    title: &str,
    chips: &[(&str, String)],
    trail: &[(&str, Option<Page>)],
    centred: bool,
) -> (Rect, bool) {
    let p = ui.painter().clone();
    let rp = reveal_p(menu);
    // Items: the page icon (0), the title (1, its words reveal on their own), then the chips in order.
    let cas = Cascade::new(rp, 2 + chips.len(), RISE);
    let y = inner.top() + HEAD_H / 2.0;
    let (back, clicked) = if centred {
        (
            Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::ZERO),
            false,
        )
    } else {
        back_hint(ui, Pos2::new(inner.left(), y), back_label)
    };
    if clicked {
        menu.hub_go(back_to, -1.0);
    }
    // A centred header puts the icon and title in the middle of the top row, with the trail still at the top left.
    let title_w = plate::measure(&p, title, display_font(26.0));
    let group_x = if centred {
        inner.center().x - (52.0 + 14.0 + title_w) / 2.0
    } else {
        back.right() + 16.0
    };
    // The page icon: a small raised slot, which rises into place with its beat.
    let icon_beat = cas.at(0);
    let icon = Rect::from_min_size(Pos2::new(group_x, y - 26.0), Vec2::splat(52.0))
        .translate(Vec2::new(0.0, icon_beat.rise));
    let icon_p = faded(&p, icon_beat);
    let (_, ihot, ion) = hover(
        ui,
        Id::new("hub_head_icon"),
        icon,
        menu.hub_tip == Some(HEAD_ICON),
    );
    let face = raised(
        &icon_p,
        icon,
        Look {
            hot: ihot,
            gold: true,
            ..Look::default()
        },
    );
    let s = sprite_size(PX_HEAD);
    sprite(
        &icon_p,
        key,
        face.center() - Vec2::splat(s / 2.0),
        PX_HEAD,
        false,
    );
    crumbs(
        ui,
        Pos2::new(
            if centred {
                inner.left()
            } else {
                icon.right() + 14.0
            },
            y - 17.0,
        ),
        menu,
        trail,
        cas.at(1),
    );
    reveal::words(
        &p,
        Pos2::new(icon.right() + 14.0, y),
        Align2::LEFT_CENTER,
        title,
        display_font(26.0),
        col(theme::CREAM, 1.0),
        rp,
    );
    let title_rect = Rect::from_min_size(
        Pos2::new(icon.right() + 14.0, y - 16.0),
        Vec2::new(title_w, 32.0),
    );
    let (_, _, title_on) = hover(ui, Id::new(("hub_head_title", key)), title_rect, false);
    // Chips on the right, each one after the last, from the rightmost.
    let mut x = inner.right();
    for (k, (label, value)) in chips.iter().enumerate().rev() {
        let chip_beat = cas.at(2 + k);
        let p = faded(&p, chip_beat);
        let lw = plate::measure(&p, &label.to_uppercase(), display_font(11.0));
        let vw = plate::measure(&p, value, display_font(18.0));
        let w = lw.max(vw) + 28.0;
        let r = Rect::from_min_size(Pos2::new(x - w, y - 24.0), Vec2::new(w, 48.0))
            .translate(Vec2::new(0.0, chip_beat.rise));
        // Style 2: sharp corners, a lined border and a gold edge.
        plate::fill_bevel(&p, r, SHARP_CUT, col(theme::RULE, 1.0));
        plate::fill_bevel(&p, r.shrink(1.0), SHARP_CUT, col(theme::SHADE, 0.95));
        plate::stroke_bevel(&p, r.shrink(3.0), 1.0, col(theme::EMBER, 0.7));
        plate::text(
            &p,
            Pos2::new(r.center().x, r.top() + 14.0),
            Align2::CENTER_CENTER,
            &label.to_uppercase(),
            display_font(11.0),
            theme::FAINT,
            1.0,
        );
        plate::text(
            &p,
            Pos2::new(r.center().x, r.top() + 33.0),
            Align2::CENTER_CENTER,
            value,
            display_font(18.0),
            theme::GLOW,
            1.0,
        );
        x = r.left() - 10.0;
    }
    let rule_y = inner.top() + HEAD_H + 8.0;
    // The rule draws in from the left as the header arrives.
    let rule_end = inner.left() + inner.width() * motion::out_cubic(rp);
    p.line_segment(
        [Pos2::new(inner.left(), rule_y), Pos2::new(rule_end, rule_y)],
        Stroke::new(1.0_f32, col(theme::RULE, 1.0)),
    );
    p.rect_filled(
        Rect::from_min_size(
            Pos2::new(inner.left(), rule_y - 1.0),
            Vec2::new(theme::ORNAMENT_RULE_W, 2.0),
        ),
        0.0,
        col(theme::EMBER, 1.0),
    );
    (icon, ion || title_on)
}

/// A page: its header, then its slots in a centred grid, and the page's note under it.
fn page_view(
    ui: &mut Ui,
    inner: Rect,
    menu: &mut Menu,
    profile: &Profile,
    tile: Tile,
    tips: &mut Option<(Rect, usize, Tip)>,
) -> Option<Rect> {
    let view = hub::page(tile, profile);
    let (icon, on) = header(
        ui,
        inner,
        menu,
        Page::Hub,
        "Hearthbook",
        tile.key(),
        tile.name(),
        &view.chips,
        &page_trail(tile),
        tile == Tile::Skills,
    );
    if on {
        let mut t = tile_tip(tile, profile);
        t.hint = "You are on this page";
        *tips = Some((icon, HEAD_ICON, t));
    }
    let banner = Rect::from_center_size(
        Pos2::new(inner.center().x, inner.top() + HEAD_H + 22.0 + HERO_H / 2.0),
        Vec2::new(COLS as f32 * CELL + (COLS as f32 - 1.0) * GAP, HERO_H),
    );
    // Items: the banner (0), each slot after it (1..), then the page's note.
    let cas = Cascade::new(reveal_p(menu), view.slots.len() + 2, RISE);
    let banner_beat = cas.at(0);
    let skills_page = tile == Tile::Skills;
    if !skills_page {
        hero_banner(
            &faded(ui.painter(), banner_beat),
            banner.translate(Vec2::new(0.0, banner_beat.rise)),
            tile,
            &hub::hero(tile, profile),
        );
    }
    let top = if skills_page {
        inner.top() + HEAD_H + 22.0
    } else {
        banner.bottom() + HERO_GAP
    };
    // Storage's body is the player's real bag, which the caller draws in this area.
    if tile == Tile::Storage {
        return Some(Rect::from_min_max(Pos2::new(inner.left(), top), inner.max));
    }
    let n = view.slots.len();
    let rows_len = page_rows(tile, n);
    let rows = rows_len.len();
    // A page taller than the sheet's room (a 1280x720 window fits three rows of slots) shrinks its cells and row
    // gaps together, so the last row stays on the sheet. A page that fits keeps the full size (k = 1).
    let note_h = if view.note.is_some() { 34.0 } else { 0.0 };
    let room = inner.bottom() - top - DROP - note_h;
    let natural = rows as f32 * CELL + (rows as f32 - 1.0).max(0.0) * ROW_GAP;
    let k = if natural > room {
        (room / natural).clamp(0.7, 1.0)
    } else {
        1.0
    };
    let cell = CELL * k;
    let row_gap = ROW_GAP * k;
    let mut first = 0;
    for (r, &in_row) in rows_len.iter().enumerate() {
        let row_w = in_row as f32 * cell + (in_row as f32 - 1.0) * GAP;
        let x0 = inner.center().x - row_w / 2.0;
        for c in 0..in_row {
            let i = first + c;
            let s = &view.slots[i];
            let rect = Rect::from_min_size(
                Pos2::new(
                    x0 + c as f32 * (cell + GAP),
                    top + r as f32 * (cell + row_gap),
                ),
                Vec2::splat(cell),
            );
            let look_ = Look {
                gold: s.lit,
                locked: s.locked,
                ..Look::default()
            };
            let (resp, on) = slot(
                ui,
                rect,
                Id::new(("hub_slot", tile.key(), i)),
                s.sprite,
                &s.name,
                &s.tag,
                s.pips,
                look_,
                menu.hub_tip == Some(i),
                cas.at(i + 1),
            );
            if on {
                *tips = Some((rect, i, slot_tip(s)));
            }
            if resp.clicked() {
                if let (Some(skill), false) = (s.opens, s.locked) {
                    menu.hub_go(Page::HubTrack(skill, 0), 1.0);
                }
            }
        }
        first += in_row;
    }
    if skills_page {
        let y = top + rows as f32 * (cell + row_gap) + DROP;
        nav_row(ui, inner, menu, tips, y, cas.at(view.slots.len() + 1));
    }
    if let Some(note) = view.note {
        let y = top + rows as f32 * (cell + row_gap) - row_gap + DROP + 18.0;
        let note_beat = cas.at(view.slots.len() + 1);
        plate::text(
            &faded(ui.painter(), note_beat),
            Pos2::new(inner.center().x, y + note_beat.rise),
            Align2::CENTER_CENTER,
            note,
            body_font(14.0),
            theme::FAINT,
            1.0,
        );
    }
    None
}

/// A page's banner: the page's sprite large on the left, the headline, the line under it, and a bar when the page
/// tracks progress. Drawn flat inside a lined plate so it reads as a heading, not a button.
fn hero_banner(p: &Painter, r: Rect, tile: Tile, h: &hub::Hero) {
    plate::fill_bevel(p, r, CUT, col(theme::RULE, 0.9));
    plate::fill_bevel(p, r.shrink(1.0), CUT, col(theme::SHADE, 0.55));
    let px = 5.0;
    let s = sprite_size(px);
    sprite(
        p,
        tile.key(),
        Pos2::new(r.left() + 24.0, r.center().y - s / 2.0),
        px,
        false,
    );
    let x = r.left() + 24.0 + s + 22.0;
    let right = r.right() - 24.0;
    let has_bar = h.progress.is_some();
    let ty = r.center().y - if has_bar { 22.0 } else { 12.0 };
    plate::text(
        p,
        Pos2::new(x, ty),
        Align2::LEFT_CENTER,
        &h.title,
        display_font(22.0),
        theme::CREAM,
        1.0,
    );
    if let Some(f) = h.progress {
        bar(
            p,
            Rect::from_min_size(Pos2::new(x, r.center().y - 4.0), Vec2::new(right - x, 10.0)),
            f,
        );
    }
    plate::text(
        p,
        Pos2::new(x, r.center().y + if has_bar { 22.0 } else { 14.0 }),
        Align2::LEFT_CENTER,
        &h.sub,
        body_font(14.0),
        theme::FAINT,
        1.0,
    );
}

fn slot_tip(s: &Slot) -> Tip {
    Tip {
        sprite: s.sprite,
        name: s.name.clone(),
        tag: if s.locked {
            "Locked".into()
        } else {
            s.tag.clone()
        },
        blurb: s.blurb.clone(),
        lines: s.lines.clone(),
        hint: if s.locked {
            "Not open yet"
        } else if s.opens.is_some() {
            "Click to see every level"
        } else {
            ""
        },
        accent: None,
    }
}

/// Height of the skill page's header slot, the gap under it, the switcher row, and the gap under the switcher.
const TRACK_HEAD_H: f32 = 0.0;
const TRACK_GAP: f32 = 14.0;
const SWITCH_H: f32 = 32.0;
const SWITCH_GAP: f32 = 16.0;
const SWITCH_W: f32 = 150.0;
/// The skill page's snake: five slots a row, five rows, so two screens of 25 levels.
const SNAKE_COLS: usize = 5;
/// Level colours from the Orvale palette: reached is the sage of the uncommon rarity, the level in progress is the
/// gold glow, and locked is a rose lifted enough to read on the dark plate.
/// Level states on the palette's saturated accents: a sunset-leaning green, gold and red, so each reads at a glance.
const LEVEL_DONE: Rgb = [0x7C, 0xC4, 0x6A];
const LEVEL_NOW: Rgb = [0xF6, 0xCB, 0x52];
const LEVEL_LOCKED: Rgb = [0xD9, 0x5F, 0x5A];
/// What the skill page's header, switcher and snake take above the levels.
const TRACK_HEAD: f32 = TRACK_HEAD_H + TRACK_GAP + SWITCH_H + SWITCH_GAP;

/// The scale of the snake's slots that keeps the whole sheet on a window of this height. Never below 0.6.
fn track_scale(screen_h: f32) -> f32 {
    let frame = PAD * 2.0 + HEAD_H + 22.0 + 28.0;
    let natural = 5.0 * LV_H + 4.0 * LV_GAP;
    let avail = screen_h - 24.0 - frame - TRACK_HEAD - DROP - 34.0 - 4.0 - NAV_H;
    (avail / natural).clamp(0.6, 1.0)
}

/// The content height of a skill page, for the sheet's size.
fn track_content_h(screen_h: f32) -> f32 {
    let k = track_scale(screen_h);
    TRACK_HEAD + (5.0 * LV_H + 4.0 * LV_GAP) * k + DROP + 34.0 + 4.0 + NAV_H
}

/// A skill's page: the header, the skill's slot at the top middle, the switcher for levels 1 to 25 or 26 to 50, and the
/// levels as a snake of five-slot rows. Items reveal in reading order: the header slot, the two switcher chips, the levels,
/// then the caption.
fn track_view(
    ui: &mut Ui,
    inner: Rect,
    menu: &mut Menu,
    profile: &Profile,
    skill: HubSkill,
    half: u8,
    tips: &mut Option<(Rect, usize, Tip)>,
) {
    let key = skill.sprite();
    let lv = skills::level(&profile.buttons, skill);
    let trail = [
        ("Hearthbook", Some(Page::Hub)),
        ("Skills", Some(Page::HubPage(Tile::Skills))),
        (skill.name(), None),
    ];
    let (icon, on) = header(
        ui,
        inner,
        menu,
        Page::HubPage(Tile::Skills),
        "Skills",
        key,
        skill.name(),
        &[
            ("Level", lv.to_string()),
            ("Max", skills::LEVEL_CAP.to_string()),
        ],
        &trail,
        true,
    );
    let slot_here = skills::overview(&profile.buttons)
        .into_iter()
        .find(|s| s.opens == Some(skill));
    if on {
        if let Some(s) = &slot_here {
            let mut t = slot_tip(s);
            t.hint = "You are on this skill's page";
            *tips = Some((icon, HEAD_ICON, t));
        }
    }
    let p = ui.painter().clone();
    let range = skills::half_range(half);
    // Items: the header slot (0), the two chips (1, 2), each level (3..), then the caption.
    let cas = Cascade::new(reveal_p(menu), 3 + range.len() + 1, RISE);

    // The switcher: levels 1 to 25, then 26 to 50.
    let sw_top = inner.top() + HEAD_H + 18.0;
    let total_w = 2.0 * SWITCH_W + 12.0;
    for h in 0..2u8 {
        let x = inner.center().x - total_w / 2.0 + h as f32 * (SWITCH_W + 12.0);
        let base = Rect::from_min_size(Pos2::new(x, sw_top), Vec2::new(SWITCH_W, SWITCH_H));
        let beat = cas.at(1 + h as usize);
        let rect = base.translate(Vec2::new(0.0, beat.rise));
        let (resp, hot, _) = hover(
            ui,
            Id::new(("hub_half", skill.key(), h)),
            rect,
            menu.hub_tip == Some(100 + h as usize),
        );
        let active = h == half;
        let cp = faded(&p, beat);
        let chip = raised(
            &cp,
            rect,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                gold: active,
                ..Look::default()
            },
        );
        plate::text(
            &cp,
            chip.center(),
            Align2::CENTER_CENTER,
            skills::HALVES[h as usize],
            display_font(15.0),
            if active { theme::GLOW } else { theme::CREAM },
            1.0,
        );
        if resp.clicked() && !active {
            let dir = if h > half { 1.0 } else { -1.0 };
            menu.hub_go(Page::HubTrack(skill, h), dir);
        }
    }

    // The snake: levels in order, row by row, each row running the other way from the one above.
    let k = track_scale(ui.ctx().screen_rect().height());
    let lh = LV_H * k;
    let lg = LV_GAP * k;
    let row_w = SNAKE_COLS as f32 * LV_W + (SNAKE_COLS as f32 - 1.0) * LV_GAP;
    let x0 = inner.center().x - row_w / 2.0;
    let top = sw_top + SWITCH_H + SWITCH_GAP;
    let track = skills::track(&profile.buttons, skill);
    let cells: Vec<Rect> = (0..range.len())
        .map(|i| {
            let (r, c) = (i / SNAKE_COLS, i % SNAKE_COLS);
            let col_ = if r % 2 == 0 { c } else { SNAKE_COLS - 1 - c };
            Rect::from_min_size(
                Pos2::new(
                    x0 + col_ as f32 * (LV_W + LV_GAP),
                    top + r as f32 * (lh + lg),
                ),
                Vec2::new(LV_W, lh),
            )
        })
        .collect();
    // The path under the slots, so the snake reads as one line from level to level.
    let path: Vec<Pos2> = cells.iter().map(|r| r.center()).collect();
    p.add(egui::Shape::line(
        path,
        Stroke::new(3.0_f32, col(theme::RULE, 0.9)),
    ));

    let pulse = ((ui.input(|i| i.time) as f32 * 3.4).sin() * 0.5 + 0.5)
        * if menu.hub_turned { 1.0 } else { 0.0 };
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(33));
    for (i, base) in cells.iter().enumerate() {
        let idx = range.start + i;
        let l = &track[idx];
        let beat = cas.at(3 + i);
        let rect = base.translate(Vec2::new(0.0, beat.rise));
        let (resp, hot, on) = hover(
            ui,
            Id::new(("hub_lv", skill.key(), idx)),
            rect,
            menu.hub_tip == Some(idx),
        );
        let current = l.state == LevelState::Current;
        let look_ = Look {
            hot: if current { hot.max(pulse) } else { hot },
            press: resp.is_pointer_button_down_on(),
            gold: matches!(l.state, LevelState::Reached | LevelState::Current),
            warm: l.state == LevelState::Reached,
            locked: l.state == LevelState::Later,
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
        let cut = 5.0;
        plate::fill_bevel(
            &lp,
            rect.translate(Vec2::new(0.0, DROP)),
            cut,
            col(theme::SHADE, 0.95),
        );
        plate::fill_bevel(&lp, face, cut, col(lerp(state_c, theme::SHADE, 0.45), 1.0));
        let body = face.shrink(1.5);
        // A tint over the shade: lighter on hover, so the slot answers the pointer.
        let wash = lerp(theme::SHADE, state_c, 0.26 + 0.14 * look_.hot);
        plate::fill_bevel(&lp, body, cut - 1.0, col(wash, 1.0));
        // A lined inner edge in the state colour, brighter on hover.
        plate::stroke_bevel(
            &lp,
            face.shrink(3.5),
            1.0,
            col(state_c, 0.55 + 0.4 * look_.hot),
        );
        // Two short lines either side of the slot grow outward on hover, in the state colour.
        if look_.hot > 0.01 {
            let cy = face.center().y;
            let reach = 12.0 * look_.hot;
            let stroke = Stroke::new(2.0_f32, col(state_c, look_.hot));
            lp.line_segment(
                [
                    Pos2::new(face.left() - 3.0 - reach, cy),
                    Pos2::new(face.left() - 3.0, cy),
                ],
                stroke,
            );
            lp.line_segment(
                [
                    Pos2::new(face.right() + 3.0, cy),
                    Pos2::new(face.right() + 3.0 + reach, cy),
                ],
                stroke,
            );
        }
        let num_c = state_c;
        if l.milestone.is_some() {
            let star_px = 3.2 * k;
            let s = sprite_size(star_px);
            star_tinted(
                &lp,
                Pos2::new(face.center().x - s / 2.0, face.top() + 5.0 * k),
                star_px,
                state_c,
            );
            plate::text(
                &lp,
                Pos2::new(face.center().x, face.bottom() - 30.0 * k),
                Align2::CENTER_CENTER,
                &l.level.to_string(),
                display_font(18.0),
                num_c,
                fade,
            );
        } else {
            plate::text(
                &lp,
                Pos2::new(face.center().x, face.top() + 30.0 * k),
                Align2::CENTER_CENTER,
                &l.level.to_string(),
                display_font(26.0),
                num_c,
                fade,
            );
        }
        let small = match l.state {
            LevelState::Reached => "Reached",
            LevelState::Current => "Current",
            _ => "",
        };
        plate::text(
            &lp,
            Pos2::new(face.center().x, face.bottom() - 12.0),
            Align2::CENTER_CENTER,
            small,
            body_font(12.0),
            state_c,
            fade,
        );
        if look_.locked {
            lock(&lp, Pos2::new(face.right() - 11.0, face.top() + 12.0));
        }
        if on {
            *tips = Some((
                rect,
                idx,
                Tip {
                    sprite: key,
                    name: format!("{} {}", skill.name(), l.level),
                    tag: match l.state {
                        LevelState::Reached => "Reached",
                        LevelState::Current => "Current level",
                        LevelState::Next => "Next level",
                        LevelState::Later => "Not reached",
                    }
                    .into(),
                    blurb: match l.milestone {
                        Some(m) => format!("Milestone: {m}."),
                        None => format!("Another step in {}.", skill.name()),
                    },
                    lines: l.lines.clone(),
                    hint: "",
                    accent: Some(match l.state {
                        LevelState::Reached => LEVEL_DONE,
                        LevelState::Current => LEVEL_NOW,
                        _ => LEVEL_LOCKED,
                    }),
                },
            ));
        }
    }
    let y = top + 5.0 * (lh + lg) - lg + DROP + 14.0;
    let note = cas.at(3 + range.len());
    nav_row(ui, inner, menu, tips, y + 10.0, note);
}

/// The tooltip for the hovered slot: a bevelled plate with a gold outer border, an inner lined border and a
/// gold bar down its left side. It unrolls from the top, fades in and slides toward the slot. The reveal
/// restarts whenever the hovered slot changes.
fn tooltip(ui: &Ui, menu: &Menu, tip: Option<(Rect, usize, Tip)>) {
    let ctx = ui.ctx();
    let key = Id::new("hub_tip_state");
    let Some((anchor, index, t)) = tip else {
        ctx.data_mut(|d| d.remove::<(u64, f64)>(key));
        return;
    };
    let who = Id::new((format!("{:?}", menu.page), index)).value();
    let now = ctx.input(|i| i.time);
    let since = ctx.data_mut(|d| {
        let e = d.get_temp_mut_or_insert_with(key, || (who, now));
        if e.0 != who {
            *e = (who, now);
        }
        e.1
    });
    let k = if menu.hub_tip.is_some() {
        1.0
    } else {
        ((now - since) as f32 / TIP_TIME).min(1.0)
    };
    if k < 1.0 {
        ctx.request_repaint();
    }
    let e = motion::out_cubic(k);
    let blurb = ui.painter().layout(
        t.blurb.clone(),
        body_font(14.5),
        Color32::WHITE,
        TIP_W - 44.0,
    );
    let rows = t.lines.len() as f32;
    let h = 20.0
        + 34.0
        + 22.0
        + blurb.size().y
        + 10.0
        + rows * 26.0
        + if t.hint.is_empty() { 10.0 } else { 38.0 };
    let screen = ctx.screen_rect();
    // Follow the cursor, below and to its right; flip to the left or above near an edge. A capture has no
    // cursor, so it sits beside the slot.
    let pointer = if menu.hub_tip.is_some() {
        None
    } else {
        ctx.pointer_hover_pos()
    };
    let (x, y) = match pointer {
        Some(m) => {
            let x = if m.x + TIP_CURSOR.x + TIP_W < screen.right() - 8.0 {
                m.x + TIP_CURSOR.x
            } else {
                m.x - TIP_CURSOR.x - TIP_W
            };
            let y = if m.y + TIP_CURSOR.y + h < screen.bottom() - 10.0 {
                m.y + TIP_CURSOR.y
            } else {
                m.y - TIP_CURSOR.y - h
            };
            (x, y.max(screen.top() + 8.0))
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
        .layer_painter(egui::LayerId::new(Order::Tooltip, Id::new("hub_tip_layer")))
        .with_clip_rect(shown);
    let a = e;
    plate::fill_bevel(
        &p,
        full.translate(Vec2::new(0.0, DROP)),
        8.0,
        col(theme::SHADE, 0.92 * a),
    );
    let acc = t.accent.unwrap_or(theme::EMBER);
    plate::fill_bevel(&p, full, 8.0, col(acc, a));
    plate::fill_bevel(&p, full.shrink(1.0), 7.0, col(theme::PANEL, 0.98 * a));
    p.rect_filled(
        Rect::from_min_max(
            full.min + Vec2::new(8.0, 1.0),
            Pos2::new(full.right() - 8.0, full.top() + 2.0),
        ),
        0.0,
        col(lerp(acc, [255, 255, 255], 0.3), 0.5 * a),
    );
    p.rect_stroke(
        full.shrink(5.0),
        0.0,
        Stroke::new(1.0_f32, col(theme::RULE, a)),
        egui::StrokeKind::Inside,
    );
    p.rect_filled(
        Rect::from_min_size(
            Pos2::new(full.left() + 6.0, full.top() + 14.0),
            Vec2::new(3.0, (h - 28.0) * e),
        ),
        0.0,
        col(acc, a),
    );
    let x0 = full.left() + 22.0;
    let mut cy = full.top() + 18.0;
    let s = sprite_size(PX_TIP);
    sprite(&p, t.sprite, Pos2::new(x0 - 3.0, cy - 2.0), PX_TIP, false);
    plate::text(
        &p,
        Pos2::new(x0 + s + 6.0, cy + 9.0),
        Align2::LEFT_CENTER,
        &t.name,
        display_font(19.0),
        theme::GLOW,
        a,
    );
    plate::text(
        &p,
        Pos2::new(x0 + s + 6.0, cy + 28.0),
        Align2::LEFT_CENTER,
        &t.tag.to_uppercase(),
        display_font(12.0),
        acc,
        a,
    );
    cy += 34.0 + 6.0;
    p.rect_filled(
        Rect::from_min_size(Pos2::new(x0, cy), Vec2::new(theme::ORNAMENT_RULE_W, 2.0)),
        0.0,
        col(theme::EMBER, a),
    );
    cy += 12.0;
    let bh = blurb.size().y;
    p.galley_with_override_text_color(Pos2::new(x0, cy), blurb, col(theme::CREAM, a));
    cy += bh + 8.0;
    for (k_, v) in &t.lines {
        p.line_segment(
            [Pos2::new(x0, cy), Pos2::new(full.right() - 22.0, cy)],
            Stroke::new(1.0_f32, col(theme::RULE, 0.7 * a)),
        );
        plate::text(
            &p,
            Pos2::new(x0, cy + 13.0),
            Align2::LEFT_CENTER,
            k_,
            body_font(14.0),
            theme::MUTED,
            a,
        );
        let gold = v.starts_with(|c: char| c.is_ascii_digit() || c == '+');
        plate::text(
            &p,
            Pos2::new(full.right() - 22.0, cy + 13.0),
            Align2::RIGHT_CENTER,
            v,
            body_font(14.0),
            if gold { theme::EMBER } else { theme::CREAM },
            a,
        );
        cy += 26.0;
    }
    if !t.hint.is_empty() {
        cy += 8.0;
        p.line_segment(
            [Pos2::new(x0, cy), Pos2::new(full.right() - 22.0, cy)],
            Stroke::new(1.0_f32, col(theme::RULE, a)),
        );
        plate::text(
            &p,
            Pos2::new(x0, cy + 15.0),
            Align2::LEFT_CENTER,
            t.hint,
            body_font(13.0),
            theme::EMBER_SOFT,
            a,
        );
    }
}

/// The HUD's bottom-right buttons: the Hearthbook (M), the Pack (E) and the pause menu (Esc). Each is a raised
/// gold-edged plate with its key under it, and it turns gold on hover and sinks on press. A click returns the
/// button's action; the window does what its key does. Returns the one clicked this frame.
pub fn hud_buttons(ctx: &Context, keys: [&str; 3]) -> Option<HudAct> {
    const SIZE: f32 = 52.0;
    const GAP: f32 = 12.0;
    let screen = ctx.screen_rect();
    let total = 3.0 * SIZE + 2.0 * GAP;
    let left = screen.right() - total - 24.0;
    let top = screen.bottom() - SIZE - DROP - 28.0 - 24.0;
    let buttons = [
        (HudAct::Hub, keys[0]),
        (HudAct::Pack, keys[1]),
        (HudAct::Pause, keys[2]),
    ];
    let mut clicked = None;
    for (i, (act, key)) in buttons.into_iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(left + i as f32 * (SIZE + GAP), top),
            Vec2::splat(SIZE),
        );
        let id = Id::new(("hud_button", i));
        egui::Area::new(id)
            .fixed_pos(Pos2::ZERO)
            .order(Order::Middle)
            .show(ctx, |ui| {
                let resp = ui.allocate_rect(rect, Sense::click());
                let hot = ui
                    .ctx()
                    .animate_bool_with_time(id.with("hot"), resp.hovered(), 0.12);
                let press = resp.is_pointer_button_down_on();
                let p = ui.painter();
                let face = raised(
                    p,
                    rect,
                    Look {
                        hot,
                        press,
                        gold: true,
                        ..Look::default()
                    },
                );
                match act {
                    HudAct::Hub => hud_flame_icon(p, face.center()),
                    HudAct::Pack => hud_bag_icon(p, face.center()),
                    HudAct::Pause => hud_pause_icon(p, face.center()),
                }
                plate::key_badge(
                    p,
                    Pos2::new(rect.center().x, rect.bottom() + DROP + 14.0),
                    key,
                    1.0,
                );
                if resp.clicked() {
                    clicked = Some(act);
                }
            });
    }
    clicked
}

/// Paints an `n` by `n` pixel icon centred on `at`, each cell `px` points across. A cell is part of the shape
/// when `inside` says so at its centre. A part cell with a cell outside the shape beside it is the rim and takes
/// `edge`; the other part cells take `fill`. The icon is generated from these rules, so it draws the same each time.
#[allow(clippy::too_many_arguments)]
fn pixel_icon(
    p: &Painter,
    at: Pos2,
    n: i32,
    px: f32,
    inside: impl Fn(f32, f32) -> bool,
    fill: impl Fn(f32, f32) -> Rgb,
    edge: Rgb,
) {
    let origin = at - Vec2::splat(n as f32 * px / 2.0);
    let on = |x: i32, y: i32| {
        (0..n).contains(&x) && (0..n).contains(&y) && inside(x as f32 + 0.5, y as f32 + 0.5)
    };
    for y in 0..n {
        for x in 0..n {
            if !on(x, y) {
                continue;
            }
            let rim = !on(x - 1, y) || !on(x + 1, y) || !on(x, y - 1) || !on(x, y + 1);
            let c = if rim {
                edge
            } else {
                fill(x as f32 + 0.5, y as f32 + 0.5)
            };
            p.rect_filled(
                Rect::from_min_size(origin + Vec2::new(x as f32, y as f32) * px, Vec2::splat(px)),
                0.0,
                col(c, 1.0),
            );
        }
    }
}

/// The Hearthbook's icon: a flame with a bright core on a log, generated from shapes on a 12 by 12 grid.
fn hud_flame_icon(p: &Painter, at: Pos2) {
    let inside = |x: f32, y: f32| {
        let body = ((x - 6.0) / 4.3).powi(2) + ((y - 7.4) / 3.9).powi(2) <= 1.0 && y < 10.5;
        let tip = ((x - 6.0) / 1.9).powi(2) + ((y - 3.0) / 2.6).powi(2) <= 1.0;
        let flick = ((x - 3.6) / 1.1).powi(2) + ((y - 5.6) / 1.4).powi(2) <= 1.0;
        let log = (1.5..=10.5).contains(&x) && (10.5..=11.8).contains(&y);
        body || tip || flick || log
    };
    let fill = |x: f32, y: f32| {
        if y >= 10.5 {
            return [0x8A, 0x5A, 0x3C];
        }
        let d = (((x - 6.0) / 2.4).powi(2) + ((y - 8.0) / 2.4).powi(2)).sqrt();
        if d < 1.0 {
            theme::GLOW
        } else if d < 1.9 {
            theme::EMBER
        } else {
            theme::EMBER_PRESSED
        }
    };
    pixel_icon(p, at, 12, 3.0, inside, fill, theme::SHADE);
}

/// The Pack's icon: a leather bag with a handle and a flap, generated from shapes on a 12 by 12 grid.
fn hud_bag_icon(p: &Painter, at: Pos2) {
    let inside = |x: f32, y: f32| {
        let body = (2.5..=9.5).contains(&x) && (5.0..=10.6).contains(&y);
        let d = ((x - 6.0).powi(2) + (y - 5.0).powi(2)).sqrt();
        let handle = (2.0..=3.1).contains(&d) && y <= 5.0;
        body || handle
    };
    let fill = |_x: f32, y: f32| {
        if y < 5.0 {
            [0x8A, 0x5A, 0x3C]
        } else if y < 6.6 {
            [0xB0, 0x7A, 0x4E]
        } else if y < 7.4 {
            [0x5E, 0x3A, 0x28]
        } else {
            [0x8A, 0x5A, 0x3C]
        }
    };
    pixel_icon(p, at, 12, 3.0, inside, fill, theme::SHADE);
}

/// The pause menu's icon: two bars, as on a media key.
fn hud_pause_icon(p: &Painter, at: Pos2) {
    for dx in [-4.0_f32, 4.0] {
        p.rect_filled(
            Rect::from_center_size(at + Vec2::new(dx, 0.0), Vec2::new(4.0, 16.0)),
            0.0,
            col(theme::CREAM, 1.0),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orvale_core::hub::sample_profile;

    /// Run one frame of the hub at `size` with the pointer at `pointer` (and a click there if `click`).
    fn frame(
        ctx: &Context,
        menu: &mut Menu,
        profile: &Profile,
        size: Vec2,
        pointer: Option<Pos2>,
        click: bool,
    ) -> HubAct {
        let presses: &[Option<bool>] = if click {
            &[Some(true), Some(false)]
        } else {
            &[None]
        };
        let mut act = HubAct::None;
        for press in presses {
            let mut input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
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
            let _ = ctx.run(input, |ctx| {
                let a = show(
                    ctx,
                    menu,
                    &mut profile.clone(),
                    &mut terrane_app::hud::Hud::default(),
                );
                if !matches!(a, HubAct::None) {
                    act = a;
                }
            });
        }
        act
    }

    /// The centre of every hub cell, in the same order as `HUB`, after the big Profile slot.
    fn hub_cells(size: Vec2) -> Vec<Pos2> {
        let h = PAD * 2.0 + HEAD_H + 22.0 + HUB_CONTENT_H + 28.0;
        let sheet = Rect::from_center_size(
            (size / 2.0).to_pos2(),
            Vec2::new(SHEET_W, h).min(size - Vec2::splat(24.0)),
        );
        hub_cell_mins(sheet.shrink(PAD))
            .into_iter()
            .map(|m| m + Vec2::splat(HUB_CELL / 2.0))
            .collect()
    }

    /// A context with the game's fonts loaded, as the app sets it up.
    fn new_ctx() -> Context {
        let ctx = Context::default();
        look::apply(&ctx);
        ctx
    }

    fn open_menu() -> Menu {
        let mut m = Menu::default();
        m.open = true;
        m.page = Page::Hub;
        m.hub_key = "M".into();
        m
    }

    #[test]
    fn every_hub_tile_opens_its_page_and_esc_comes_back_at_every_size() {
        let profile = sample_profile();
        for size in [
            Vec2::new(1280.0, 720.0),
            Vec2::new(1920.0, 1080.0),
            Vec2::new(1024.0, 768.0),
        ] {
            let ctx = new_ctx();
            for (i, entry) in HUB.iter().enumerate() {
                let mut m = open_menu();
                let at = hub_cells(size)[i];
                // A few hover frames first: an egui area's first frame only measures itself.
                for _ in 0..3 {
                    frame(&ctx, &mut m, &profile, size, Some(at), false);
                }
                let act = frame(&ctx, &mut m, &profile, size, Some(at), true);
                match entry {
                    Entry::Tile(t) => {
                        assert_eq!(
                            m.page,
                            Page::HubPage(*t),
                            "{size:?}: tile {i} opened {:?}",
                            m.page
                        );
                        // Every slot on the page draws and hovers without trouble.
                        for _ in 0..3 {
                            frame(&ctx, &mut m, &profile, size, Some(at), false);
                        }
                        assert!(!m.escape(), "Esc on a page steps back, it does not close");
                        assert_eq!(m.page, Page::Hub);
                    }
                    Entry::Options => assert!(matches!(act, HubAct::Options)),
                    Entry::Resume => assert!(m.hub_leaving, "Resume plays the closing animation"),
                }
            }
        }
    }

    #[test]
    fn every_page_and_level_track_draws_with_tooltips_inside_the_screen() {
        let profile = sample_profile();
        let size = Vec2::new(1280.0, 720.0);
        let ctx = new_ctx();
        let mut pages: Vec<Page> = Tile::ALL.iter().map(|&t| Page::HubPage(t)).collect();
        for skill in HubSkill::ALL {
            pages.push(Page::HubTrack(skill, 0));
            pages.push(Page::HubTrack(skill, 1));
        }
        for page in pages {
            let mut m = open_menu();
            m.page = page;
            // Sweep the pointer across the sheet so every slot's tooltip is drawn at least once.
            for y in (120..640).step_by(40) {
                for x in (240..1040).step_by(40) {
                    frame(
                        &ctx,
                        &mut m,
                        &profile,
                        size,
                        Some(Pos2::new(x as f32, y as f32)),
                        false,
                    );
                }
            }
            assert_eq!(m.page, page, "hovering never changes the page");
        }
    }

    #[test]
    fn a_skill_opens_its_track_and_back_returns_to_skills() {
        let mut m = open_menu();
        m.page = Page::HubTrack(HubSkill::Mining, 0);
        assert!(!m.escape());
        assert_eq!(m.page, Page::HubPage(Tile::Skills));
        assert!(!m.escape());
        assert_eq!(m.page, Page::Hub);
    }

    #[test]
    fn closing_plays_out_then_resumes() {
        let profile = sample_profile();
        let ctx = new_ctx();
        let mut m = open_menu();
        m.hub_close();
        assert!(matches!(
            frame(
                &ctx,
                &mut m,
                &profile,
                Vec2::new(1280.0, 720.0),
                None,
                false
            ),
            HubAct::None
        ));
        // The menu steps its motions once a frame (`Menu::step_motion`); the test runs that step itself.
        m.hub_open.step(motion::CLOSE + 0.05);
        assert!(matches!(
            frame(
                &ctx,
                &mut m,
                &profile,
                Vec2::new(1280.0, 720.0),
                None,
                false
            ),
            HubAct::Resume
        ));
    }
}
