//! The tooltip progress bar (Nate, 10 Dec): a beveled trapezoid track with a label plate above it and a divider with
//! a royal divider, in the tooltip's palette. It takes any `have` and `need`, so collections, skills or anything
//! else with a goal can use it. On hover-open the fill eases in and the left number counts up; the numbers are set
//! in Jersey 10 (whole-pixel size) with a shadow so they read on both the fill and the empty track.

use egui::{pos2, vec2, Align2, Color32, Context, Id, Painter, Pos2, Shape, Stroke};
use orvale_core::theme;
use terrane_app::hud::{colour, TipBar};
use terrane_app::menu::look::{digits_width, paint_digits};
use terrane_app::menu::tooltip::mix;
use terrane_ui::motion;

/// Seconds the fill and the count take to settle.
const TIME: f32 = 0.9;
/// A gap longer than this between two draws means the tip was closed, so the animation starts again.
const REOPEN_GAP: f64 = 0.25;
const DIVIDER_H: f32 = 18.0;
/// Space between the bar and the divider under it.
const BAR_GAP: f32 = 6.0;
const PLATE_H: f32 = 20.0;
const PLATE_GAP: f32 = 2.0;
const BAR_H: f32 = 24.0;
/// How far each end of the bar slants in.
const SLANT: f32 = 8.0;
const NUM_SIZE: f32 = 22.0;
/// The optional `Progress: 52%` line above the label.
const PERCENT_H: f32 = 20.0;
/// The padding between the two bars of one divider.
const SECOND_PAD: f32 = 10.0;
/// The optional footer line under a second divider (`Click to view!`).
const FOOTER_H: f32 = 18.0;

/// The one call-to-action line under every slot tooltip (`Click to view!`): bold, yellow (chat code e), centred.
/// Every hover card's CTA goes through this, so they all look the same.
pub fn is_cta(text: &str) -> bool {
    text.starts_with("Click") || text.starts_with(CTA_MARK)
}

/// A tooltip line starting with this marker is a CTA: drawn centred by `draw_cta` instead of left-aligned.
pub const CTA_MARK: &str = "&^";

/// The CTA text of a marked line (`&^Click to paint it!`), or None for an ordinary line.
pub fn marked_cta(line: &str) -> Option<&str> {
    line.strip_prefix(CTA_MARK)
}

/// The CTA's text with its closing `!` added when missing.
pub fn cta_text(text: &str) -> String {
    let t = text.trim_end();
    if t.ends_with(['!', '.', '?']) {
        t.trim_end_matches('.').to_owned() + if t.ends_with('.') { "!" } else { "" }
    } else {
        format!("{t}!")
    }
}

/// Draws a CTA line centred on `centre_x`, its text's middle at `cy`, at `alpha` (0..=1).
pub fn draw_cta(p: &egui::Painter, centre_x: f32, cy: f32, text: &str, alpha: f32) {
    let c = orvale_core::chat_palette::Chat::Yellow.rgb();
    let col =
        Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (alpha.clamp(0.0, 1.0) * 255.0) as u8);
    let g = p.layout_no_wrap(cta_text(text), terrane_app::hud::tip_bold(14.0), col);
    let pos = pos2(centre_x - g.size().x / 2.0, cy - g.size().y / 2.0);
    p.galley(pos, g, Color32::WHITE);
}

/// The height `tip_progress` uses, so a tooltip can size itself before drawing.
pub fn tip_progress_height(bar: &TipBar) -> f32 {
    DIVIDER_H
        + BAR_H
        + if bar.label.is_some() {
            PLATE_H + PLATE_GAP
        } else {
            0.0
        }
        + if bar.percent { PERCENT_H } else { 0.0 }
        + if bar.second.is_some() {
            SECOND_PAD + PLATE_H + PLATE_GAP + BAR_H
        } else {
            0.0
        }
        + if bar.footer.is_some() {
            BAR_GAP + DIVIDER_H + FOOTER_H
        } else {
            0.0
        }
}

/// A number with thousands commas: `52704` -> `52,704`.
pub fn commas(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Compact form for a total: `5,000`, `100K`, `1.7M`, `2B`.
pub fn compact(n: u64) -> String {
    fn scaled(n: u64, unit: u64, suffix: &str) -> String {
        let tenths = n * 10 / unit;
        if tenths.is_multiple_of(10) {
            format!("{}{suffix}", tenths / 10)
        } else {
            format!("{}.{}{suffix}", tenths / 10, tenths % 10)
        }
    }
    match n {
        1_000_000_000.. => scaled(n, 1_000_000_000, "B"),
        1_000_000.. => scaled(n, 1_000_000, "M"),
        10_000.. => scaled(n, 1_000, "K"),
        _ => commas(n),
    }
}

/// Eased 0 to 1 since the tip opened. Restarts when `id` is drawn after a gap, which means the tip had closed.
fn reveal(ctx: &Context, id: Id) -> f32 {
    let now = ctx.input(|i| i.time);
    let start = ctx.data_mut(|d| {
        let e = d.get_temp_mut_or_insert_with::<(f64, f64)>(id, || (now, now));
        if now - e.1 > REOPEN_GAP {
            e.0 = now;
        }
        e.1 = now;
        e.0
    });
    // A capture has no hover to open the tip with, so it shows the settled bar.
    let k = if std::env::var_os("TERRANE_CAPTURE").is_some() {
        1.0
    } else {
        ((now - start) as f32 / TIME).clamp(0.0, 1.0)
    };
    if k < 1.0 {
        ctx.request_repaint();
    }
    motion::out_cubic(k)
}

/// Keeps the part of the convex polygon where `a*x + b*y <= c`.
fn clip(poly: &[Pos2], a: f32, b: f32, c: f32) -> Vec<Pos2> {
    let side = |p: Pos2| a * p.x + b * p.y - c;
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let (sp, sq) = (side(p), side(q));
        if sp <= 0.0 {
            out.push(p);
        }
        if (sp < 0.0) != (sq < 0.0) && (sp - sq).abs() > f32::EPSILON {
            out.push(p + (q - p) * (sp / (sp - sq)));
        }
    }
    out
}

fn fill(p: &Painter, poly: Vec<Pos2>, c: Color32) {
    if poly.len() >= 3 {
        p.add(Shape::convex_polygon(poly, c, Stroke::NONE));
    }
}

fn diamond(p: &Painter, c: Pos2, r: f32, col: Color32) {
    p.add(Shape::convex_polygon(
        vec![
            c + vec2(0.0, -r),
            c + vec2(r, 0.0),
            c + vec2(0.0, r),
            c + vec2(-r, 0.0),
        ],
        col,
        Stroke::NONE,
    ));
}

/// The divider: one gold diamond with a lit core in the middle, and a rule either side that fades out toward its
/// outer end. Pixel-snapped so the rules and the diamond share one middle line.
pub(crate) fn divider(p: &Painter, at: Pos2, width: f32, rgb: [u8; 3]) {
    let cx = (at.x + width / 2.0).floor() + 0.5;
    let y = (at.y + 6.0).floor() + 0.5;
    let rule = mix(rgb, theme::RULE, 0.3);
    let (gap, steps) = (13.0, 24);
    let reach = width / 2.0 - gap;
    for side in [-1.0_f32, 1.0] {
        for i in 0..steps {
            let (t0, t1) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
            p.line_segment(
                [
                    pos2(cx + side * (gap + reach * t0), y),
                    pos2(cx + side * (gap + reach * t1), y),
                ],
                Stroke::new(1.0_f32, colour(rule).gamma_multiply((1.0 - t0).powf(1.3))),
            );
        }
    }
    // A bracket at each line's inner end, framing the diamond: `[ <> ]`.
    let ink = Stroke::new(1.0_f32, colour(rgb));
    for side in [-1.0_f32, 1.0] {
        let bx = cx + side * gap;
        p.line_segment([pos2(bx, y - 4.0), pos2(bx, y + 4.0)], ink);
        for dy in [-4.0_f32, 4.0] {
            p.line_segment([pos2(bx, y + dy), pos2(bx - side * 3.0, y + dy)], ink);
        }
    }
    diamond(p, pos2(cx, y), 5.5, colour(mix(rgb, [0, 0, 0], 0.45)));
    diamond(p, pos2(cx, y), 4.5, colour(rgb));
    diamond(p, pos2(cx, y), 2.5, colour(mix(rgb, [255, 255, 255], 0.55)));
}

/// One label plate and its track with the numbers, top at `y`, `width` wide from `left`; returns the y below the bar.
#[allow(clippy::too_many_arguments)]
fn draw_bar(
    p: &Painter,
    left: f32,
    width: f32,
    mut y: f32,
    label: Option<&str>,
    have: u64,
    need: u64,
    rgb: [u8; 3],
    k: f32,
) -> f32 {
    let at = pos2(left, y);
    let cx = left + width / 2.0;
    let frac = if need == 0 {
        1.0
    } else {
        (have as f64 / need as f64).clamp(0.0, 1.0) as f32
    };
    // Label plate: a trapezoid, narrow at the top and wide at the bottom, over the middle of the bar.
    if let Some(label) = label {
        // The last word of a numeral (VIII, 12) is set in the pixel face, the rest in the display face.
        let upper = label.to_uppercase();
        let (words, num) = match upper.rsplit_once(' ') {
            Some((a, b)) if !b.is_empty() && b.chars().all(|c| "IVXLCDM0123456789".contains(c)) => {
                (format!("{a} "), b.to_owned())
            }
            _ => (upper.clone(), String::new()),
        };
        let cream = colour([0xFF, 0xF4, 0xCC]);
        let g = p.layout_no_wrap(words, terrane_app::hud::display(15.0), cream);
        let nw = digits_width(p, &num, NUM_SIZE, cream);
        let w = g.size().x + nw + 44.0;
        let (l, r) = (cx - w / 2.0, cx + w / 2.0);
        let s = 7.0;
        let outer = [
            pos2(l + s, y),
            pos2(r - s, y),
            pos2(r, y + PLATE_H),
            pos2(l, y + PLATE_H),
        ];
        fill(p, outer.to_vec(), colour(mix(rgb, [0, 0, 0], 0.55)));
        let slope = s / PLATE_H;
        let side = 2.0 * (1.0 + slope * slope).sqrt();
        let ed = |t: f32| s - slope * t; // inset of the slanted side at depth t
        let inner = [
            pos2(l + ed(2.0) + side, y + 2.0),
            pos2(r - ed(2.0) - side, y + 2.0),
            pos2(r - ed(PLATE_H - 2.0) - side, y + PLATE_H - 2.0),
            pos2(l + ed(PLATE_H - 2.0) + side, y + PLATE_H - 2.0),
        ];
        fill(p, inner.to_vec(), colour([20, 22, 36]));
        let x0 = cx - (g.size().x + nw) / 2.0;
        let gw = g.size().x;
        p.galley(
            pos2(x0, y + (PLATE_H - g.size().y) / 2.0),
            g,
            Color32::WHITE,
        );
        if !num.is_empty() {
            paint_digits(
                p,
                pos2(x0 + gw, y + PLATE_H / 2.0),
                Align2::LEFT_CENTER,
                &num,
                NUM_SIZE,
                cream,
            );
        }
        y += PLATE_H + PLATE_GAP;
    }

    // Track: a trapezoid, wide at the top and slanted in at the bottom, in a bevelled rim.
    let (l, r) = (at.x, at.x + width);
    let rim = [
        pos2(l, y),
        pos2(r, y),
        pos2(r - SLANT, y + BAR_H),
        pos2(l + SLANT, y + BAR_H),
    ];
    fill(p, rim.to_vec(), colour(mix(rgb, [0, 0, 0], 0.45)));
    // The inner track is the rim moved in by `m` along its slanted sides, so the rim keeps one even width.
    let m = 2.0;
    let slope = SLANT / BAR_H;
    let side = m * (1.0 + slope * slope).sqrt();
    let edge = |t: f32| SLANT * t / BAR_H; // how far the slanted side has moved in at depth t
    let (t0, t1) = (m, BAR_H - m);
    let track = [
        pos2(l + edge(t0) + side, y + t0),
        pos2(r - edge(t0) - side, y + t0),
        pos2(r - edge(t1) - side, y + t1),
        pos2(l + edge(t1) + side, y + t1),
    ];
    fill(p, track.to_vec(), colour([22, 24, 38]));
    // The fill reaches `frac` of the track's width, eased in by `k`.
    let fx = track[0].x + (track[1].x - track[0].x) * frac * k;
    if frac * k > 0.0 {
        let body = clip(&track, 1.0, 0.0, fx);
        fill(p, body.clone(), colour(mix(rgb, [0, 0, 0], 0.25)));
        let lit = clip(&body, 0.0, 1.0, y + m + 4.0);
        fill(p, lit, colour(mix(rgb, [255, 255, 255], 0.12)));
        let top = clip(&body, 0.0, 1.0, y + m + 1.5);
        fill(p, top, colour(mix(rgb, [255, 255, 255], 0.4)));
    }

    // The numbers, centred as they will end up, so the count grows inside a fixed slot and nothing shifts.
    let have = (have as f64 * k as f64).round() as u64;
    let pale = |t: f32| colour(mix(rgb, [255, 255, 255], t));
    let (sep, total) = (" / ".to_owned(), compact(need));
    let final_left = commas(have);
    let wl = digits_width(p, &final_left, NUM_SIZE, Color32::WHITE);
    let ws = digits_width(p, &sep, NUM_SIZE, Color32::WHITE);
    let wt = digits_width(p, &total, NUM_SIZE, Color32::WHITE);
    let mut x = cx - (wl + ws + wt) / 2.0;
    let row_y = y + BAR_H / 2.0;
    for (text, w, c) in [
        (commas(have), wl, Color32::WHITE),
        (sep, ws, pale(0.9)),
        (total, wt, pale(0.75)),
    ] {
        // Right-aligned in its slot: the count grows leftward and stays against the slash.
        let (ax, anchor) = (x + w, Align2::RIGHT_CENTER);
        paint_digits(
            p,
            pos2(ax + 2.0, row_y + 2.0),
            anchor,
            &text,
            NUM_SIZE,
            Color32::from_black_alpha(190),
        );
        paint_digits(p, pos2(ax, row_y), anchor, &text, NUM_SIZE, c);
        x += w;
    }

    y + BAR_H
}

/// Draws the bar with its top-left at `at`, `width` wide, and returns the height used. `id` names the bar for the
/// animation: draw the same `id` every frame the tip is open.
pub fn tip_progress(p: &Painter, ctx: &Context, id: Id, at: Pos2, width: f32, bar: &TipBar) -> f32 {
    let k = reveal(ctx, id);
    let rgb = bar.rgb;
    let frac = if bar.need == 0 {
        1.0
    } else {
        (bar.have as f64 / bar.need as f64).clamp(0.0, 1.0) as f32
    };

    let cx = at.x + width / 2.0;
    match bar.heading {
        Some(text) => heading_divider(p, at.x, at.x + width, at.y - 7.0, text, rgb, 1.0),
        None => divider(p, at, width, rgb),
    }
    let mut y = at.y + DIVIDER_H;

    if bar.percent {
        let shown = (frac * 100.0 * k).floor() as u32;
        let head = p.layout_no_wrap(
            "Progress: ".to_owned(),
            terrane_app::hud::tip_body(14.0),
            colour(theme::FAINT),
        );
        let hw = head.size().x;
        let num = format!("{shown}%");
        let nw = digits_width(p, &num, NUM_SIZE, Color32::WHITE);
        let x0 = cx - (hw + nw) / 2.0;
        let mid = y + PERCENT_H / 2.0 - 1.0;
        p.galley(pos2(x0, mid - head.size().y / 2.0), head, Color32::WHITE);
        let c = colour(mix(rgb, [255, 255, 255], 0.2));
        paint_digits(
            p,
            pos2(x0 + hw, mid + 1.0),
            Align2::LEFT_CENTER,
            &num,
            NUM_SIZE,
            c,
        );
        y += PERCENT_H;
    }

    y = draw_bar(p, at.x, width, y, bar.label, bar.have, bar.need, rgb, k);
    if let Some((label, have, need)) = bar.second {
        y += SECOND_PAD;
        y = draw_bar(
            p,
            at.x,
            width,
            y,
            Some(label),
            have,
            need,
            bar.second_rgb.unwrap_or(rgb),
            k,
        );
    }
    if let Some(text) = bar.footer {
        divider(p, pos2(at.x, y + BAR_GAP), width, rgb);
        draw_cta(
            p,
            at.x + width / 2.0,
            y + BAR_GAP + DIVIDER_H + 9.0,
            text,
            1.0,
        );
    }
    tip_progress_height(bar)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_numbers() {
        assert_eq!(commas(52704), "52,704");
        assert_eq!(commas(7), "7");
        assert_eq!(compact(100_000), "100K");
        assert_eq!(compact(1_700_000), "1.7M");
        assert_eq!(compact(5_000), "5,000");
        assert_eq!(compact(2_000_000_000), "2B");
    }
}

/// A section heading drawn as a divider with the text in the middle: `[ text ]`, a bracket at each end of the text and a rule
/// either side that fades out toward the edges (the progress dividers' look, text in place of the diamond). `src` is the
/// heading in chat colour codes; `left` and `right` are the card's content edges, `top` the row top (the row is 26 high).
pub fn heading_divider(
    p: &Painter,
    left: f32,
    right: f32,
    top: f32,
    src: &str,
    rgb: [u8; 3],
    alpha: f32,
) {
    heading_divider_in(p, left, right, top, src, rgb, alpha, theme::CREAM);
}

/// `heading_divider` with the untagged text in `base` instead of cream (a card whose heading wears its item's rarity).
#[allow(clippy::too_many_arguments)]
pub fn heading_divider_in(
    p: &Painter,
    left: f32,
    right: f32,
    top: f32,
    src: &str,
    rgb: [u8; 3],
    alpha: f32,
    base: [u8; 3],
) {
    let galley = crate::hud_tip::tagged_galley(
        p,
        src,
        terrane_app::menu::tooltip::LINE_SIZE,
        f32::INFINITY,
        base,
    );
    let (tw, th) = (galley.size().x, galley.size().y);
    let mid = ((left + right) / 2.0).floor();
    let y = (top + 13.0).floor() + 0.5;
    let rule = mix(rgb, theme::RULE, 0.3);
    let gap = tw / 2.0 + 10.0;
    let reach = (right - left) / 2.0 - gap;
    let steps = 24;
    // The fading rule as one mesh of 1-point quads on the pixel row, one per step (same steps, same colours): a
    // feathered line segment per step cost ~3x the tessellation (perf audit, 17 Dec). `TERRANE_DIVIDER_MESH=0` puts the
    // segments back for a before-and-after check.
    if divider_mesh() {
        let mut m = egui::Mesh::default();
        for side in [-1.0_f32, 1.0] {
            for i in 0..steps {
                let (t0, t1) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
                let (a, b) = (
                    mid + side * (gap + reach * t0),
                    mid + side * (gap + reach * t1),
                );
                let r = egui::Rect::from_min_max(pos2(a.min(b), y - 0.5), pos2(a.max(b), y + 0.5));
                m.add_colored_rect(r, colour(rule).gamma_multiply(alpha * (1.0 - t0).powf(1.3)));
            }
        }
        p.add(Shape::mesh(m));
    }
    for side in [-1.0_f32, 1.0] {
        if divider_mesh() {
            break;
        }
        for i in 0..steps {
            let (t0, t1) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
            p.line_segment(
                [
                    pos2(mid + side * (gap + reach * t0), y),
                    pos2(mid + side * (gap + reach * t1), y),
                ],
                Stroke::new(
                    1.0_f32,
                    colour(rule).gamma_multiply(alpha * (1.0 - t0).powf(1.3)),
                ),
            );
        }
    }
    let ink = Stroke::new(1.0_f32, colour(rgb).gamma_multiply(alpha));
    for side in [-1.0_f32, 1.0] {
        let bx = mid + side * gap;
        p.line_segment([pos2(bx, y - 4.0), pos2(bx, y + 4.0)], ink);
        for dy in [-4.0_f32, 4.0] {
            p.line_segment([pos2(bx, y + dy), pos2(bx - side * 3.0, y + dy)], ink);
        }
    }
    // The words fade with the rules.
    let mut words = p.clone();
    words.multiply_opacity(alpha);
    words.galley(
        pos2(mid - tw / 2.0, y - th / 2.0 - 0.5),
        galley,
        Color32::WHITE,
    );
}

/// Whether `heading_divider` draws its rule as one mesh (default on; `TERRANE_DIVIDER_MESH=0` turns it off). Read once.
fn divider_mesh() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_DIVIDER_MESH").as_deref() != Ok("0"))
}
