//! Drawing for live compare tooltips (`orvale_core::gameplay::tip_compare`): the "vs" line under the header and the
//! delta on the right of each stat row, an arrow icon from Nate's glyph set (E062 up, E063 down) and the amount in
//! the Jersey 10 value font, green when the piece is better and red when it is worse (chat palette).

use egui::{pos2, Color32, Painter, Pos2};
use orvale_core::chat_palette::Chat;
use orvale_core::gameplay::tip_compare::{Compare, Delta};
use orvale_core::glyphs::glyph;
use terrane_app::hud::colour;
use terrane_app::menu::look::{digit_runs_width, paint_digit_runs};
use terrane_app::menu::sprite::draw_mono;
use terrane_app::menu::tooltip::{mix, AMOUNT_SIZE};

/// The gap between a row's amount and its delta arrow, and between the arrow and the delta's number.
const GAP_AMOUNT: f32 = 1.0;
const GAP_ARROW: f32 = 3.0;
/// The arrow glyph's width.
const ARROW: f32 = 14.0;

/// The room the delta column takes on the right of the rows: the gap, the arrow and the widest number, so the arrows
/// line up in one column right after the amounts and nothing is wasted on the right.
pub fn column_w(p: &Painter, k: &Compare) -> f32 {
    let widest = k
        .deltas
        .iter()
        .map(|d| {
            let runs = [(
                orvale_core::stats::amount_text(d.stat, d.diff),
                Color32::WHITE,
            )];
            digit_runs_width(p, &runs, AMOUNT_SIZE)
        })
        .fold(0.0_f32, f32::max);
    GAP_AMOUNT + ARROW + GAP_ARROW + widest
}

/// The colour of a change: green for more, red for less.
pub fn tone(diff: f32) -> [u8; 3] {
    if diff >= 0.0 {
        Chat::Green.rgb()
    } else {
        Chat::Red.rgb()
    }
}

/// One stat's delta with its left edge at `left` (just right of the row's amount) and its row top at `y`: the arrow,
/// then the number. `flash` is the seconds since the row came in: the delta starts bright white and settles to its
/// colour.
pub fn paint_delta(p: &Painter, left: f32, y: f32, d: &Delta, flash: f32) {
    let rgb = tone(d.diff);
    let glow = (1.0 - flash / 0.5).clamp(0.0, 1.0);
    // Only the number flashes; the arrow stays the pure chat green or red, so a loss never reads pale.
    let main = mix(rgb, [255, 255, 255], 0.5 * glow);
    let text = orvale_core::stats::amount_text(d.stat, d.diff);
    let runs = [(text, colour(main))];
    let left = left.round() + GAP_AMOUNT;
    let code = if d.diff >= 0.0 { "E062" } else { "E063" };
    draw_mono(p, glyph(code), rgb, pos2(left, y + 3.0), 1.0);
    let tx = left + ARROW + GAP_ARROW;
    let mid = y + 10.0;
    let dark = [(
        runs[0].0.clone(),
        Color32::from_rgba_unmultiplied(0, 0, 0, 160),
    )];
    paint_digit_runs(p, pos2(tx + 1.0, mid + 1.0), &dark, AMOUNT_SIZE, None);
    paint_digit_runs(p, pos2(tx, mid), &runs, AMOUNT_SIZE, None);
}

/// "vs Held Iron Sword": what the deltas are against, in the faint grey with the place and the name picked out.
pub fn vs_line(p: &Painter, at: Pos2, k: &Compare) {
    let src = format!("&8vs &7{} &f{}", k.place.word(), k.against);
    crate::hud_tip::paint_tagged(p, at, &src, terrane_app::menu::tooltip::LINE_SIZE);
}

/// A reward row that stacks on the tier before it, `from` then the green gain arrow then `to`, drawn like a stat row:
/// the stat's glyph, its name, a dotted leader and the values on the right. The arrow sits tight between the two numbers
/// (one blank digit slot or two of room, no more), as in the compare tooltips.
#[allow(clippy::too_many_arguments)]
pub fn paint_step_row(
    p: &Painter,
    x: f32,
    y: f32,
    icon: &terrane_app::menu::sprite::Mono,
    name_x: f32,
    name: &str,
    name_colour: Color32,
    from: u32,
    to: u32,
    right: f32,
) {
    let size = AMOUNT_SIZE;
    // The room between the numbers is blank spaces (an invisible run), measured in the number face.
    let space = digit_runs_width(
        p,
        &[
            (" ".to_string(), Color32::WHITE),
            ("0".to_string(), Color32::WHITE),
        ],
        size,
    ) - digit_runs_width(p, &[("0".to_string(), Color32::WHITE)], size);
    let space = space.max(1.0);
    let slots = ((ARROW + 6.0) / space).ceil().max(1.0);
    let gap = slots * space;
    let blank = " ".repeat(slots as usize);
    let runs = [
        (format!("+{from}"), name_colour),
        (blank, name_colour),
        (format!("+{to}"), name_colour),
    ];
    terrane_app::menu::tooltip::stat_row(p, x, y, icon, name_x, name, name_colour, &runs, right);
    let to_w = digit_runs_width(p, &[(format!("+{to}"), name_colour)], size);
    let ax = (right - to_w - gap / 2.0 - ARROW / 2.0).round();
    draw_mono(p, glyph("E062"), tone(1.0), pos2(ax, y + 3.0), 1.0);
}

/// Hearth XP as a stat row: its glyph, "Hearth XP" in aqua, a dotted leader and "+5" on the right.
pub fn paint_hearth_xp_row(p: &Painter, x: f32, y: f32, name_x: f32, n: u32, right: f32) {
    let c = Chat::Aqua.rgb();
    let col = Color32::from_rgb(c[0], c[1], c[2]);
    terrane_app::menu::tooltip::stat_row(
        p,
        x,
        y,
        glyph("E03D"),
        name_x,
        "Hearth XP",
        col,
        &[(
            format!("+{}", crate::hud_tip_bar::commas(u64::from(n))),
            col,
        )],
        right,
    );
}

/// Hearth XP that stacks on the tier before: the same row as `paint_hearth_xp_row`, `+from` then the arrow then `+to`.
pub fn paint_hearth_xp_step_row(
    p: &Painter,
    x: f32,
    y: f32,
    name_x: f32,
    from: u32,
    to: u32,
    right: f32,
) {
    let c = Chat::Aqua.rgb();
    paint_step_row(
        p,
        x,
        y,
        glyph("E03D"),
        name_x,
        "Hearth XP",
        Color32::from_rgb(c[0], c[1], c[2]),
        from,
        to,
        right,
    );
}
