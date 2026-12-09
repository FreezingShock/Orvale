//! The scroll pieces every list in the game's menus shares: wheel input that moves a list one row per notch and stops
//! there, and a bevelled scrollbar that can be dragged, and clicked to jump. A list keeps its own rows and its own
//! scroll position; this module only turns input into rows and draws the bar.
use super::plate::{fill_bevel, stroke_bevel};
use egui::{
    pos2, vec2, Color32, Context, Event, Id, MouseWheelUnit, Painter, Rect, Sense, Stroke, Ui,
};
/// An RGB colour, as the menus pass them in.
pub type Rgb = [u8; 3];

/// The look and timings of a scrollbar. The game fills this from its theme, so the engine module names no game colours.
#[derive(Clone, Copy, Debug)]
pub struct BarLook {
    /// The track's well.
    pub well: Rgb,
    /// The track's edge.
    pub rule: Rgb,
    /// The thumb at rest.
    pub thumb: Rgb,
    /// The thumb when the pointer is on it.
    pub lit: Rgb,
    /// The glow the thumb's edge warms to on hover.
    pub glow: Rgb,
    /// How long hover takes to light the thumb, in milliseconds.
    pub hover_ms: u32,
    /// How long a press takes to dim the thumb, in milliseconds.
    pub press_ms: u32,
}
use terrane_ui::motion;

/// Trackpad distance, in points, that moves a list by one row. A mouse notch is one line and always one row, so only
/// the smooth trackpad path is damped: its inertia keeps sending small distances after the finger lifts.
pub const PIXELS_PER_ROW: f32 = 120.0;
/// The drawn width of the scrollbar's track. The thumb sits inside it.
pub const BAR_W: f32 = 10.0;
/// The grab zone of the bar: wider than the track, so the thumb is easy to hit.
const HIT_W: f32 = 18.0;
/// The shortest thumb, in points, so a long list still has something to grab.
const MIN_THUMB: f32 = 24.0;
/// Points a mouse notch moves a menu list: about one row of its text.
pub const NOTCH_PX: f32 = 48.0;
/// The space a list leaves on its right for the bar, so its content never runs under it.
pub const GUTTER: f32 = BAR_W + 12.0;
/// The bevel cut of the thumb: a sharp plate, not a round one.
const THUMB_CUT: f32 = 2.0;

/// Splits the wheel's unsmoothed distance into whole rows, keeping what is left for the next frame. `carry` holds the
/// left-over lines and points; `lines` and `pixels` are this frame's, positive when scrolling down. Returns the rows
/// to move (positive is down) and the new carry.
pub fn step_wheel(carry: (f32, f32), lines: f32, pixels: f32) -> (i32, (f32, f32)) {
    let total_lines = carry.0 + lines;
    let whole_lines = total_lines.trunc();
    let total_px = carry.1 + pixels;
    let whole_px = (total_px / PIXELS_PER_ROW).trunc();
    let left = (
        total_lines - whole_lines,
        total_px - whole_px * PIXELS_PER_ROW,
    );
    ((whole_lines + whole_px) as i32, left)
}

/// The rows a list moves this frame from the wheel, positive when scrolling down. Only counts while `hovered`, so a
/// list does not move when the pointer is elsewhere. Ctrl+wheel is the zoom and is left alone.
pub fn wheel_rows(ctx: &Context, id: Id, hovered: bool) -> i32 {
    let key = id.with("wheel");
    if !hovered {
        ctx.data_mut(|d| d.insert_temp(key, (0.0_f32, 0.0_f32)));
        return 0;
    }
    let (mut lines, mut pixels) = (0.0_f32, 0.0_f32);
    ctx.input(|i| {
        for ev in &i.events {
            if let Event::MouseWheel {
                unit,
                delta,
                modifiers,
                ..
            } = ev
            {
                if modifiers.ctrl || modifiers.command {
                    continue;
                }
                match unit {
                    MouseWheelUnit::Line => lines -= delta.y,
                    MouseWheelUnit::Point => pixels -= delta.y,
                    MouseWheelUnit::Page => lines -= delta.y * 5.0,
                }
            }
        }
    });
    let carry: (f32, f32) = ctx.data(|d| d.get_temp(key)).unwrap_or((0.0, 0.0));
    let (rows, left) = step_wheel(carry, lines, pixels);
    ctx.data_mut(|d| d.insert_temp(key, left));
    rows
}

/// Draws the scrollbar for a list of `rows` rows, `visible` of them showing, in the `track` rectangle, and lets the
/// pointer drag the thumb or jump the thumb to a click on the track. `target` is the list's first visible row and is
/// set in place. Returns true when it changed. The bar is drawn over the list, so call it after the rows.
pub fn bar(
    ui: &Ui,
    p: &Painter,
    id: Id,
    track: Rect,
    rows: usize,
    visible: usize,
    target: &mut usize,
    look: &BarLook,
) -> bool {
    let max = rows.saturating_sub(visible);
    if max == 0 {
        return false;
    }
    let mut t = *target as f32 / max as f32;
    let changed = bar_core(ui, p, id, track, visible as f32 / rows as f32, &mut t, look);
    *target = (t * max as f32).round() as usize;
    changed
}

/// The same bar for a list measured in points: `content` tall, `view` showing, scrolled to `offset`.
pub fn bar_px(
    ui: &Ui,
    p: &Painter,
    id: Id,
    track: Rect,
    content: f32,
    view: f32,
    offset: &mut f32,
    look: &BarLook,
) -> bool {
    let max = (content - view).max(0.0);
    if max <= 0.0 || content <= 0.0 {
        return false;
    }
    let mut t = *offset / max;
    let changed = bar_core(ui, p, id, track, view / content, &mut t, look);
    *offset = t * max;
    changed
}

/// The bar's drawing and pointer work. `frac` is the share of the list that shows, and `t` the position from 0 (top)
/// to 1 (bottom), set in place while the pointer is on the bar.
fn bar_core(
    ui: &Ui,
    p: &Painter,
    id: Id,
    track: Rect,
    frac: f32,
    t: &mut f32,
    look: &BarLook,
) -> bool {
    let ctx = ui.ctx();
    let grab = Rect::from_center_size(track.center(), vec2(HIT_W, track.height()));
    let resp = ui.interact(grab, id, Sense::click_and_drag());
    let thumb_h = (track.height() * frac.clamp(0.0, 1.0)).max(MIN_THUMB);
    let travel = (track.height() - thumb_h).max(1.0);
    let mut changed = false;
    if resp.is_pointer_button_down_on() {
        if let Some(at) = resp.interact_pointer_pos() {
            let next = ((at.y - track.top() - thumb_h / 2.0) / travel).clamp(0.0, 1.0);
            if (next - *t).abs() > f32::EPSILON {
                *t = next;
                changed = true;
            }
        }
    }
    let hover = ctx.animate_bool_with_time(
        id.with("hover"),
        resp.hovered() || resp.dragged(),
        look.hover_ms as f32 / 1000.0,
    );
    let down = motion::out_cubic(ctx.animate_bool_with_time(
        id.with("down"),
        resp.is_pointer_button_down_on(),
        look.press_ms as f32 / 1000.0,
    ));
    let top = track.top() + travel * *t;
    let thumb = Rect::from_min_size(
        pos2(track.center().x - BAR_W / 2.0 + 1.5, top + 1.5),
        vec2(BAR_W - 3.0, thumb_h - 3.0),
    );
    // The track is a sharp well inside the frame, and the thumb a bevelled plate that lights on hover and dims on press.
    p.rect_filled(track, 0.0, colour(look.well));
    p.rect_stroke(
        track,
        0.0,
        Stroke::new(1.0_f32, colour(look.rule)),
        egui::StrokeKind::Inside,
    );
    let face = mix(look.thumb, look.lit, hover);
    let face = mix(face, dim(face, 14), down);
    fill_bevel(p, thumb, THUMB_CUT, colour(face));
    stroke_bevel(
        p,
        thumb,
        THUMB_CUT,
        colour(mix(look.thumb, look.glow, 0.5 * hover)),
    );
    changed
}

/// Wheel distance in points for a list whose notch is `px_per_notch` tall (about one row). A trackpad's distance
/// counts at the same rate: `PIXELS_PER_ROW` of it is one row. Continuous, so a list follows the wheel exactly.
pub fn wheel_px(ctx: &Context, hovered: bool, px_per_notch: f32) -> f32 {
    if !hovered {
        return 0.0;
    }
    let mut total = 0.0_f32;
    ctx.input(|i| {
        for ev in &i.events {
            if let Event::MouseWheel {
                unit,
                delta,
                modifiers,
                ..
            } = ev
            {
                if modifiers.ctrl || modifiers.command {
                    continue;
                }
                total += match unit {
                    MouseWheelUnit::Line => -delta.y * px_per_notch,
                    MouseWheelUnit::Point => -delta.y * px_per_notch / PIXELS_PER_ROW,
                    MouseWheelUnit::Page => -delta.y * px_per_notch * 5.0,
                };
            }
        }
    });
    total
}

/// A scrolling list for a menu: its content goes in `add`, the wheel moves it `px_per_notch` a notch, and the bevelled
/// bar sits in a gutter on the right. egui's own wheel and drag are off, so the list stops where the wheel stops.
/// `id` keeps each list's offset apart. Returns what `add` returns.
pub fn area<R>(
    ui: &mut Ui,
    id: Id,
    max_h: f32,
    px_per_notch: f32,
    look: &BarLook,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let ctx = ui.ctx().clone();
    let key = id.with("offset");
    let mut offset: f32 = ctx.data(|d| d.get_temp(key)).unwrap_or(0.0);
    let hovered = ui.rect_contains_pointer(ui.max_rect());
    offset = (offset + wheel_px(&ctx, hovered, px_per_notch)).max(0.0);
    let out = egui::ScrollArea::vertical()
        .id_salt(id)
        .max_height(max_h)
        .auto_shrink([false, false])
        .scroll_source(egui::scroll_area::ScrollSource::NONE)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .vertical_scroll_offset(offset)
        .show(ui, |ui| {
            ui.set_max_width(ui.available_width() - GUTTER);
            add(ui)
        });
    let inner = out.inner_rect;
    let mut offset = out.state.clamped_offset().y;
    let track = Rect::from_min_max(
        pos2(inner.right() - BAR_W - 4.0, inner.top()),
        pos2(inner.right() - 4.0, inner.bottom()),
    );
    let p = ui.painter().clone();
    bar_px(
        ui,
        &p,
        id.with("bar"),
        track,
        out.content_size.y,
        inner.height(),
        &mut offset,
        look,
    );
    ctx.data_mut(|d| d.insert_temp(key, offset));
    out.inner
}

/// A colour `t` of the way from `a` to `b`, per channel.
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

/// A colour darkened by `by` in each channel, never below zero.
fn dim(c: Rgb, by: u8) -> Rgb {
    c.map(|v| v.saturating_sub(by))
}

fn colour(c: Rgb) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

#[cfg(test)]
mod tests {
    use super::{step_wheel, PIXELS_PER_ROW};

    #[test]
    fn one_mouse_notch_is_one_row_and_no_more() {
        assert_eq!(step_wheel((0.0, 0.0), 1.0, 0.0), (1, (0.0, 0.0)));
        assert_eq!(step_wheel((0.0, 0.0), -1.0, 0.0), (-1, (0.0, 0.0)));
    }

    #[test]
    fn a_fraction_of_a_notch_waits_for_the_rest() {
        let (rows, carry) = step_wheel((0.0, 0.0), 0.5, 0.0);
        assert_eq!(rows, 0);
        assert_eq!(step_wheel(carry, 0.5, 0.0).0, 1);
    }

    #[test]
    fn trackpad_distance_needs_a_full_row_before_it_moves() {
        let mut carry = (0.0, 0.0);
        let mut rows = 0;
        for _ in 0..5 {
            let (r, c) = step_wheel(carry, 0.0, PIXELS_PER_ROW / 5.0);
            rows += r;
            carry = c;
        }
        assert_eq!(rows, 1);
    }

    #[test]
    fn a_long_swipe_moves_by_its_distance_not_by_frames() {
        // Inertia after a flick sends many small frames: the total, not the frame count, sets the rows.
        let mut carry = (0.0, 0.0);
        let mut rows = 0;
        for _ in 0..60 {
            let (r, c) = step_wheel(carry, 0.0, 20.0);
            rows += r;
            carry = c;
        }
        assert_eq!(rows, (60.0 * 20.0 / PIXELS_PER_ROW) as i32);
    }
}
