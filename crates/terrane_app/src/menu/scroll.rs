//! The scroll pieces every list in the game's menus shares: wheel input that moves a list one row per notch and stops
//! there, and a bevelled scrollbar that can be dragged, and clicked to jump. A list keeps its own rows and its own
//! scroll position; this module only turns input into rows and draws the bar.
use super::plate::{fill_bevel, stroke_bevel};
use egui::{
    pos2, vec2, Color32, Context, Event, Id, MouseWheelUnit, Painter, Rect, Sense, Stroke, Ui,
};
use orvale_core::theme::{self, Rgb};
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
) -> bool {
    let max = rows.saturating_sub(visible);
    if max == 0 {
        return false;
    }
    let ctx = ui.ctx();
    let grab = Rect::from_center_size(track.center(), vec2(HIT_W, track.height()));
    let resp = ui.interact(grab, id, Sense::click_and_drag());
    let thumb_h = (track.height() * visible as f32 / rows as f32).max(MIN_THUMB);
    let travel = (track.height() - thumb_h).max(1.0);
    let mut changed = false;
    if resp.is_pointer_button_down_on() {
        if let Some(at) = resp.interact_pointer_pos() {
            let t = ((at.y - track.top() - thumb_h / 2.0) / travel).clamp(0.0, 1.0);
            let next = (t * max as f32).round() as usize;
            if next != *target {
                *target = next;
                changed = true;
            }
        }
    }
    let hover = ctx.animate_bool_with_time(
        id.with("hover"),
        resp.hovered() || resp.dragged(),
        theme::MOTION_HOVER_MS as f32 / 1000.0,
    );
    let down = motion::out_cubic(ctx.animate_bool_with_time(
        id.with("down"),
        resp.is_pointer_button_down_on(),
        theme::MOTION_PRESS_MS as f32 / 1000.0,
    ));
    let t = *target as f32 / max as f32;
    let top = track.top() + travel * t;
    let thumb = Rect::from_min_size(
        pos2(track.center().x - BAR_W / 2.0 + 1.5, top + 1.5),
        vec2(BAR_W - 3.0, thumb_h - 3.0),
    );
    // The track is a sharp well inside the frame, and the thumb a bevelled plate that lights on hover and dims on press.
    p.rect_filled(track, 0.0, colour(mix(theme::SHADE, theme::NIGHT, 0.5)));
    p.rect_stroke(
        track,
        0.0,
        Stroke::new(1.0_f32, colour(theme::RULE)),
        egui::StrokeKind::Inside,
    );
    let face = mix(theme::STROKE, theme::PANEL_HI, hover);
    let face = mix(face, dim(face, 14), down);
    fill_bevel(p, thumb, THUMB_CUT, colour(face));
    stroke_bevel(
        p,
        thumb,
        THUMB_CUT,
        colour(mix(theme::STROKE, theme::GLOW, 0.5 * hover)),
    );
    changed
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
