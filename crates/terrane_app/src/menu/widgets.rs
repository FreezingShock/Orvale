//! The game's own controls: stone buttons, toggles, sliders with a stone knob, tabs and headings.
//! Each one is painted here, so the menus share one shape language (the rustic pass in
//! `docs/game/ORVALE_LOOK.md`). `force` shows a control in a given state without pointer input;
//! the gallery uses it to capture every state headless.
use super::liquid;
use super::look::{
    alpha, bevel, chamfer_fill, chamfer_line, color, display, display_font, mix, rule,
};
use egui::{Align2, Key, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};
use orvale_core::theme;

/// What a control looks like right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Rest,
    Hover,
    Press,
    Disabled,
}

/// A stone button is the plain one. A primary button is the one the page is about (Play, Resume).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Primary,
    Stone,
    /// A bind that clashes with another: a dark red stone with red type.
    Clash,
}

/// The state a control is shown in: the forced one if there is one, else what the pointer says.
fn state_of(resp: &Response, enabled: bool, force: Option<State>) -> State {
    force.unwrap_or(if !enabled {
        State::Disabled
    } else if resp.is_pointer_button_down_on() {
        State::Press
    } else if resp.hovered() {
        State::Hover
    } else {
        State::Rest
    })
}

/// Animated 0 to 1 over `ms` milliseconds. A forced state skips the animation, so captures never
/// catch a half transition.
fn hot_amount(ui: &Ui, id: egui::Id, on: bool, forced: bool, ms: u32) -> f32 {
    if forced {
        if on {
            1.0
        } else {
            0.0
        }
    } else {
        ui.ctx().animate_bool_with_time(id, on, ms as f32 / 1000.0)
    }
}

/// How long the light sweep takes to cross a button, in seconds.
const SHEEN_SECS: f64 = 0.42;

/// The sweep's progress, 0 to 1, from the moment the pointer came onto the control. It restarts on each new hover, so
/// every hover shows one gleam. None when no sweep is running, and always None for a forced state, so captures stay still.
fn sheen_progress(ui: &Ui, id: egui::Id, hovered: bool, forced: bool) -> Option<f32> {
    if forced {
        return None;
    }
    let key = id.with("sheen");
    let now = ui.input(|i| i.time);
    let (was, since): (bool, f64) = ui
        .ctx()
        .data(|d| d.get_temp(key))
        .unwrap_or((false, -1.0e9));
    let since = if hovered && !was {
        ui.ctx().data_mut(|d| d.insert_temp(key, (true, now)));
        now
    } else {
        if !hovered && was {
            ui.ctx().data_mut(|d| d.insert_temp(key, (false, since)));
        }
        since
    };
    let t = ((now - since) / SHEEN_SECS) as f32;
    if hovered && (0.0..1.0).contains(&t) {
        ui.ctx().request_repaint();
        Some(terrane_ui::motion::smooth(t))
    } else {
        None
    }
}

/// Paints one pale band across a button face, slanted like the bevel, from its left edge to its right. Drawn inside the
/// face's clip so it never leaves the button.
fn paint_sheen(painter: &egui::Painter, body: Rect, t: f32) {
    let band = body.width() * 0.32;
    let skew = body.height() * 0.5;
    // The band starts fully left of the face and ends fully past its right edge.
    let x = body.left() - band + t * (body.width() + band);
    let top = body.top();
    let bottom = body.bottom();
    let fade = (1.0 - (t - 0.5).abs() * 2.0).clamp(0.0, 1.0);
    let c = egui::Color32::from_white_alpha((56.0 * fade) as u8);
    painter.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(x + skew, top),
            Pos2::new(x + band + skew, top),
            Pos2::new(x + band, bottom),
            Pos2::new(x, bottom),
        ],
        c,
        Stroke::NONE,
    ));
}

/// A focus ring: 2 px `FIRST_LIGHT`, 3 px outside the control. Drawn only when the keyboard has it.
fn focus_ring(painter: &egui::Painter, r: Rect, radius: f32) {
    painter.rect_stroke(
        r.expand(4.0),
        radius + 4.0,
        Stroke::new(2.0_f32, color(theme::FIRST_LIGHT)),
        egui::StrokeKind::Middle,
    );
}

/// The colour of a stone button's hover rules: orange at rest, and cream as the face turns orange on hover, so the
/// rules stay visible on it.
fn rule_colour(hot: f32) -> theme::Rgb {
    let t = hot.clamp(0.0, 1.0);
    let lerp = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    let (e, c) = (theme::EMBER, theme::CREAM);
    [lerp(e[0], c[0]), lerp(e[1], c[1]), lerp(e[2], c[2])]
}

/// The two rules either side of a button's label. They grow out from the text as `grow` goes from 0 to 1, and
/// shrink back the same way when the pointer leaves. Each starts solid at the text and fades to nothing at its
/// outer end. The growth eases in and out, so it starts and stops smoothly.
fn label_rules(
    painter: &egui::Painter,
    body: Rect,
    text_w: f32,
    grow: f32,
    lead: f32,
    c: theme::Rgb,
) {
    let g = grow.clamp(0.0, 1.0);
    if g <= 0.0 {
        return;
    }
    let g = g * g * (3.0 - 2.0 * g);
    let gap = 10.0;
    // Stop short of the corner rivets, which sit 7 px in, and of any icon: `lead` is how far in the rules must stay.
    let reach = ((body.width() - text_w) * 0.5 - gap - 8.0_f32.max(lead)).max(0.0);
    let len = reach * g;
    let y = body.center().y;
    let cx = body.center().x;
    for dir in [-1.0_f32, 1.0] {
        let inner = cx + dir * (text_w * 0.5 + gap);
        let outer = inner + dir * len;
        fade_rule(painter, Pos2::new(inner, y), Pos2::new(outer, y), 2.0, c);
    }
}

/// A horizontal rule from `a` to `b`, `thickness` tall, solid at `a` and transparent at `b`.
fn fade_rule(painter: &egui::Painter, a: Pos2, b: Pos2, thickness: f32, c: theme::Rgb) {
    let col =
        |t: f32| egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (t * 255.0).round() as u8);
    let h = thickness * 0.5;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(Pos2::new(a.x, a.y - h), col(1.0));
    mesh.colored_vertex(Pos2::new(b.x, b.y - h), col(0.0));
    mesh.colored_vertex(Pos2::new(b.x, b.y + h), col(0.0));
    mesh.colored_vertex(Pos2::new(a.x, a.y + h), col(1.0));
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

/// How far along the diagonal a point is: 0 at the top left corner, 1 at the bottom right.
fn diagonal(rect: Rect, p: Pos2) -> f32 {
    let x = (p.x - rect.left()) / rect.width().max(1.0);
    let y = (p.y - rect.top()) / rect.height().max(1.0);
    ((x + y) * 0.5).clamp(0.0, 1.0)
}

/// A colour halfway between `c` and `to`, keeping `c`s alpha.
fn halfway(c: egui::Color32, to: theme::Rgb) -> egui::Color32 {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    let m = |x: u8, y: u8| ((x as u16 + y as u16) / 2) as u8;
    egui::Color32::from_rgba_unmultiplied(m(r, to[0]), m(g, to[1]), m(b, to[2]), a)
}

/// The face of a button, tinted from the top left corner. It starts clear there and reaches half the orange
/// overlay at the bottom right (more on hover). Drawn over the face, under the label. A secondary button uses a
/// lighter tint: over dark glass the full amount turns the face muddy brown, so it keeps only a faint warm corner.
fn face_gradient(painter: &egui::Painter, body: Rect, pts: &[Pos2], hot: f32, primary: bool) {
    let top = if primary {
        0.22 + 0.28 * hot
    } else {
        0.10 + 0.22 * hot
    };
    let col = |p: Pos2| {
        let a = (diagonal(body, p) * top * 255.0).round() as u8;
        egui::Color32::from_rgba_unmultiplied(theme::EMBER[0], theme::EMBER[1], theme::EMBER[2], a)
    };
    let n = pts.len() as u32;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(body.center(), col(body.center()));
    for p in pts {
        mesh.colored_vertex(*p, col(*p));
    }
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// The outline of a button as a ring that changes colour from the top left: the button's edge colour there, and
/// halfway into the orange overlay at the bottom right. The ring is 1.5 points wide.
/// `corner` gives the outline of a rectangle for a corner size.
fn edge_gradient(
    painter: &egui::Painter,
    body: Rect,
    corner: fn(Rect, f32) -> Vec<Pos2>,
    size: f32,
    edge: egui::Color32,
    hot: f32,
) {
    let w = 1.5;
    let outer = corner(body, size);
    let inner = corner(body.shrink(w), (size - w).max(0.5));
    let far = halfway(edge, theme::BRAND_GOLD);
    let col = |p: Pos2| {
        let t = diagonal(body, p);
        let [r0, g0, b0, a0] = edge.to_srgba_unmultiplied();
        let [r1, g1, b1, a1] = far.to_srgba_unmultiplied();
        let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
        let a = mix(a0, a1) as f32 * (0.7 + 0.3 * hot);
        egui::Color32::from_rgba_unmultiplied(mix(r0, r1), mix(g0, g1), mix(b0, b1), a as u8)
    };
    let n = outer.len();
    let mut mesh = egui::Mesh::default();
    for i in 0..n {
        mesh.colored_vertex(outer[i], col(outer[i]));
        mesh.colored_vertex(inner[i], col(inner[i]));
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let (o0, i0, o1, i1) = (
            2 * i as u32,
            2 * i as u32 + 1,
            2 * j as u32,
            2 * j as u32 + 1,
        );
        mesh.add_triangle(o0, o1, i1);
        mesh.add_triangle(o0, i1, i0);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// How far down and right the dark shadow under a label sits, in points. A label on the orange hover face needs it.
const SHADOW_DROP: f32 = 1.5;

/// Left room for an icon inside a button: the label rules stop short of it. Title buttons draw their icon in it.
pub const ICON_LEAD: f32 = 50.0;

/// Where the face of a button from `button_lead` is this frame: it has moved with the hover lift and the press. Read
/// it after the button is drawn, and draw anything that sits on the button (an icon) inside this rect, not `resp.rect`.
pub fn face_rect(resp: &Response) -> Rect {
    resp.ctx
        .data(|d| d.get_temp::<Rect>(resp.id.with("face")))
        .unwrap_or(resp.rect)
}

/// The clash tone: a dark red stone with red type, for a bind another action also uses.
const CLASH_REST: theme::Rgb = [0x5A, 0x22, 0x2A];
const CLASH_OVER: theme::Rgb = [0x72, 0x2C, 0x36];
const CLASH_PRESSED: theme::Rgb = [0x42, 0x18, 0x20];
const CLASH_WORD: theme::Rgb = [0xFF, 0x8E, 0x8E];

/// A stone button of the given width. Returns the response; `clicked()` says it was pressed.
pub fn button(
    ui: &mut Ui,
    label: &str,
    tone: Tone,
    width: f32,
    enabled: bool,
    force: Option<State>,
) -> Response {
    button_lead(ui, label, tone, width, enabled, force, 0.0)
}

/// A button whose label rules stop `lead` points in from each edge, for a button with an icon.
pub fn button_lead(
    ui: &mut Ui,
    label: &str,
    tone: Tone,
    width: f32,
    enabled: bool,
    force: Option<State>,
    lead: f32,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    // The slot holds the face, its lift and its shadow, so a hover never pushes the layout.
    let slot_h = theme::LIFT + theme::BUTTON_HEIGHT + theme::SHADOW_STEP;
    let (slot, resp) = ui.allocate_exact_size(Vec2::new(width, slot_h), sense);
    crate::targets::note(ui.ctx(), slot, || crate::targets::slug(label));
    let state = state_of(&resp, enabled, force);
    let forced = force.is_some();
    let hot = hot_amount(
        ui,
        resp.id.with("hot"),
        matches!(state, State::Hover | State::Press),
        forced,
        theme::MOTION_HOVER_MS,
    );
    // The press sinks with an ease-out: it drops fast on the first frames, then settles, so a click reads as a
    // physical push rather than a slow fade. The forced state still lands exactly at its end value.
    let sink = terrane_ui::motion::out_cubic(hot_amount(
        ui,
        resp.id.with("down"),
        state == State::Press,
        forced,
        theme::MOTION_PRESS_MS,
    ));
    let chamfer = theme::BUTTON_CHAMFER;
    // A primary button stands on a darker step: the face is shorter by that step, and the step shows below it.
    let primary = tone == Tone::Primary;
    // The resting face sits `LIFT` below the top of the slot, so a hover can rise without leaving it.
    let base = Rect::from_min_size(
        slot.min + Vec2::new(0.0, theme::LIFT),
        Vec2::new(width, theme::BUTTON_HEIGHT),
    );
    // Only a hover lifts; a press sinks. Each is its own animation, so the two never cancel out.
    let lift = hot_amount(
        ui,
        resp.id.with("lift"),
        state == State::Hover,
        forced,
        theme::MOTION_HOVER_MS,
    );
    let (rest, over, pressed, word) = match tone {
        Tone::Primary => (
            theme::EMBER,
            theme::GLOW,
            theme::EMBER_PRESSED,
            theme::NIGHT,
        ),
        Tone::Stone => (theme::DUSK, theme::HAZE, theme::NIGHT, theme::CREAM),
        Tone::Clash => (CLASH_REST, CLASH_OVER, CLASH_PRESSED, CLASH_WORD),
    };
    let (fill, ink, edge) = match state {
        State::Disabled => (
            alpha(theme::DUSK, 0.45),
            alpha(theme::FAINT, 0.55),
            alpha(theme::STROKE, 0.5),
        ),
        State::Press => (
            alpha(pressed, 1.0),
            alpha(if primary { word } else { rule_colour(hot) }, 1.0),
            alpha(theme::BRAND_GOLD_LIGHT, 1.0),
        ),
        _ => (
            mix(rest, over, hot),
            // Stone labels turn orange on hover, eased with `hot`. A primary label keeps its dark ink on its orange face.
            if primary {
                alpha(word, 1.0)
            } else {
                mix(word, theme::EMBER, hot)
            },
            mix(theme::BRAND_GOLD, theme::BRAND_GOLD_LIGHT, hot),
        ),
    };
    let body = base.translate(Vec2::new(
        0.0,
        sink * theme::BUTTON_PRESS_DROP - lift * theme::LIFT,
    ));
    // Kept for `face_rect`, so an icon drawn on the button moves with its face.
    ui.ctx()
        .data_mut(|d| d.insert_temp(resp.id.with("face"), body));
    // The light sweep that crosses the face once on each new hover.
    let sheen = sheen_progress(
        ui,
        resp.id,
        state == State::Hover || state == State::Press,
        forced,
    );
    if liquid::on(ui.ctx()) {
        // Liquid glass: the face is glass, and the label, ember tick and focus ring are drawn as on stone.
        liquid::button(ui, body.intersect(ui.clip_rect()), tone, state, hot);
        let painter = ui.painter();
        if state != State::Disabled {
            let round = super::look::round_points;
            let r = liquid::BUTTON_RADIUS;
            face_gradient(painter, body, &round(body, r), hot, primary);
            edge_gradient(painter, body, round, r, edge, hot);
            if let Some(t) = sheen {
                paint_sheen(&painter.with_clip_rect(body), body, t);
            }
        }
        let text = label.to_uppercase();
        let text_w = painter
            .layout_no_wrap(text.clone(), display_font(theme::SIZE_BUTTON), ink)
            .size()
            .x;
        label_rules(
            painter,
            body,
            text_w,
            hot,
            lead,
            if primary { word } else { rule_colour(hot) },
        );
        painter.text(
            body.center() + Vec2::splat(SHADOW_DROP),
            Align2::CENTER_CENTER,
            &text,
            display_font(theme::SIZE_BUTTON),
            alpha(theme::SHADE, if primary { 0.0 } else { 0.85 }),
        );
        painter.text(
            body.center(),
            Align2::CENTER_CENTER,
            text,
            display_font(theme::SIZE_BUTTON),
            ink,
        );
        if resp.has_focus() && state != State::Disabled {
            focus_ring(painter, body, liquid::BUTTON_RADIUS);
        }
        return resp;
    }
    let painter = ui.painter();
    // The hard shadow, stepped below the resting face. A disabled control casts a shorter one.
    let drop = if state == State::Disabled {
        theme::SHADOW_STEP * 0.4
    } else {
        theme::SHADOW_STEP
    };
    chamfer_fill(
        painter,
        base.translate(Vec2::new(0.0, drop)),
        chamfer,
        alpha(theme::SHADE, 1.0),
    );
    if primary && state != State::Disabled {
        // The darker step under Play, which the face sits on and sinks onto when pressed.
        chamfer_fill(
            painter,
            body.translate(Vec2::new(0.0, theme::BUTTON_STEP)),
            chamfer,
            alpha(theme::EMBER_PRESSED, 1.0),
        );
    }
    chamfer_fill(painter, body, chamfer, fill);
    if state != State::Disabled {
        let cut = super::look::chamfer_points;
        face_gradient(painter, body, &cut(body, chamfer), hot, primary);
        edge_gradient(painter, body, cut, chamfer, edge, hot);
        if let Some(t) = sheen {
            paint_sheen(&painter.with_clip_rect(body), body, t);
        }
    }
    // A lit top edge and a shaded foot, so the face reads as a raised block.
    bevel(painter, body, chamfer, edge, 0.20 + 0.10 * hot);
    // A fine inner line, which brightens on hover, so the face reads as cut stone.
    chamfer_line(
        painter,
        body.shrink(3.0),
        2.0,
        Stroke::new(1.0_f32, alpha(theme::CREAM, 0.08 + 0.06 * hot)),
    );
    // Rivets in the four corners.
    let rivet = if primary {
        alpha(theme::NIGHT, 0.35)
    } else {
        alpha(theme::STONE, 0.7)
    };
    let inset = 7.0;
    for p in [
        body.left_top() + Vec2::splat(inset),
        Pos2::new(body.right() - inset, body.top() + inset),
        Pos2::new(body.left() + inset, body.bottom() - inset),
        body.right_bottom() - Vec2::splat(inset),
    ] {
        painter.circle_filled(p, 1.8, rivet);
    }
    let text = label.to_uppercase();
    let text_w = painter
        .layout_no_wrap(text.clone(), display_font(theme::SIZE_BUTTON), ink)
        .size()
        .x;
    label_rules(
        painter,
        body,
        text_w,
        hot,
        lead,
        if primary { word } else { rule_colour(hot) },
    );
    painter.text(
        body.center() + Vec2::splat(SHADOW_DROP),
        Align2::CENTER_CENTER,
        &text,
        display_font(theme::SIZE_BUTTON),
        alpha(theme::SHADE, if primary { 0.0 } else { 0.85 }),
    );
    painter.text(
        body.center(),
        Align2::CENTER_CENTER,
        text,
        display_font(theme::SIZE_BUTTON),
        ink,
    );
    if resp.has_focus() && state != State::Disabled {
        focus_ring(painter, body, chamfer);
    }
    resp
}

/// A labelled on/off switch across the available width. Clicking the row flips `value`. Returns
/// true when it changed.
pub fn toggle(ui: &mut Ui, label: &str, value: &mut bool, force: Option<State>) -> bool {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), theme::TARGET_MIN),
        Sense::click(),
    );
    crate::targets::note(ui.ctx(), rect, || crate::targets::slug(label));
    let forced = force.is_some();
    let mut changed = false;
    if resp.clicked() && !forced {
        *value = !*value;
        changed = true;
    }
    let hovered = force == Some(State::Hover) || resp.hovered();
    let t = if forced {
        if *value {
            1.0
        } else {
            0.0
        }
    } else {
        ui.ctx()
            .animate_bool_with_time(resp.id.with("switch"), *value, 0.18)
    };
    let hot = hot_amount(
        ui,
        resp.id.with("hot"),
        hovered,
        forced,
        theme::MOTION_HOVER_MS,
    );
    let painter = ui.painter();
    painter.text(
        Pos2::new(rect.left() + 2.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(theme::SIZE_BODY),
        alpha(theme::CREAM, 1.0),
    );
    let track = Rect::from_min_size(
        Pos2::new(rect.right() - 54.0, rect.center().y - 13.0),
        Vec2::new(54.0, 26.0),
    );
    let edge = mix(theme::STROKE, theme::EMBER_SOFT, hot);
    if liquid::on(ui.ctx()) {
        liquid::bar(
            ui.ctx(),
            track.intersect(ui.clip_rect()),
            liquid::track_tint(t),
        );
    } else {
        // The track is cut into the panel: a lit lip above the hole, a stepped shadow under the rim.
        painter.rect_filled(
            track.translate(Vec2::new(0.0, 2.0)),
            13.0,
            alpha(theme::SHADE, 1.0),
        );
        painter.rect_filled(track, 13.0, mix(theme::SHADE, theme::EMBER, t));
        painter.rect_filled(
            track.shrink(2.0),
            11.0,
            mix(theme::DUSK, theme::EMBER_SOFT, t),
        );
        painter.rect_stroke(
            track,
            13.0,
            Stroke::new(1.0_f32, edge),
            egui::StrokeKind::Inside,
        );
    }
    let knob_x = egui::lerp((track.left() + 13.0)..=(track.right() - 13.0), t);
    let knob = Pos2::new(knob_x, track.center().y);
    if hot > 0.0 {
        painter.circle_filled(knob, 17.0, alpha(theme::EMBER, 0.20 * hot));
    }
    if !liquid::on(ui.ctx()) {
        painter.circle_filled(knob + Vec2::new(0.0, 2.5), 10.0, alpha(theme::SHADE, 1.0));
    }
    painter.circle_filled(knob, 10.0, mix(theme::MUTED, theme::NIGHT, t));
    if resp.has_focus() {
        focus_ring(painter, track, 13.0);
    }
    changed
}

/// A slider with a stone knob. `value` is shown as `shown` in the top right. Returns the new value
/// when the player moves it.
///
/// The rail is `SLIDER_TRACK_H` tall. A press anywhere within `SLIDER_GRAB_PAD` of it jumps the knob
/// there, and a drag that starts in that zone keeps the knob, wherever the pointer goes. With the
/// keyboard focus on it, the arrow keys step the value.
#[allow(clippy::too_many_arguments)]
pub fn slider(
    ui: &mut Ui,
    label: &str,
    value: f64,
    range: (f64, f64),
    step: Option<f64>,
    shown: &str,
    force: Option<State>,
) -> Option<f64> {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 64.0),
        Sense::click_and_drag(),
    );
    let (lo, hi) = range;
    let top = rect.top() + 43.0;
    let track = Rect::from_min_max(
        Pos2::new(rect.left() + 10.0, top),
        Pos2::new(rect.right() - 10.0, top + theme::SLIDER_TRACK_H),
    );
    let grab = track.expand2(Vec2::new(0.0, theme::SLIDER_GRAB_PAD));
    let press_at = ui.input(|i| i.pointer.press_origin());
    let grabbed = force.is_none()
        && resp.is_pointer_button_down_on()
        && press_at.is_some_and(|p| grab.contains(p));
    let dragging = force == Some(State::Press) || grabbed;
    if force.is_none() && resp.clicked() {
        resp.request_focus();
    }
    let mut out = None;
    if grabbed {
        if let Some(pos) = resp.interact_pointer_pos() {
            let frac = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0) as f64;
            let mut v = lo + frac * (hi - lo);
            if let Some(s) = step {
                v = lo + ((v - lo) / s).round() * s;
            }
            let v = v.clamp(lo, hi);
            if (v - value).abs() > 1e-9 {
                out = Some(v);
            }
        }
    }
    if resp.has_focus() && force.is_none() {
        let s = step.unwrap_or((hi - lo) / 50.0);
        let (down, up) = ui.input(|i| {
            (
                i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::ArrowUp),
            )
        });
        let delta = if up {
            s
        } else if down {
            -s
        } else {
            0.0
        };
        if delta != 0.0 {
            let v = (value + delta).clamp(lo, hi);
            if (v - value).abs() > 1e-9 {
                out = Some(v);
            }
        }
    }
    let shown_value = out.unwrap_or(value);
    let t = ((shown_value - lo) / (hi - lo)).clamp(0.0, 1.0) as f32;
    let hovered = matches!(force, Some(State::Hover) | Some(State::Press)) || resp.hovered();
    let hot = hot_amount(
        ui,
        resp.id.with("hot"),
        hovered || dragging,
        force.is_some(),
        theme::MOTION_HOVER_MS,
    );
    let knob_x = track.left() + track.width() * t;
    let painter = ui.painter();
    painter.text(
        Pos2::new(rect.left() + 2.0, rect.top() + 8.0),
        Align2::LEFT_TOP,
        label,
        egui::FontId::proportional(theme::SIZE_BODY),
        alpha(theme::CREAM, 1.0),
    );
    painter.text(
        Pos2::new(rect.right() - 2.0, rect.top() + 8.0),
        Align2::RIGHT_TOP,
        shown,
        egui::FontId::proportional(theme::SIZE_BODY),
        if dragging {
            color(theme::FIRST_LIGHT)
        } else {
            color(theme::EMBER)
        },
    );
    // Ticks every tenth of the range, under the rail: above it they ran through the label and the value.
    for i in 0..=10 {
        let x = track.left() + track.width() * (i as f32 / 10.0);
        painter.line_segment(
            [
                Pos2::new(x, track.bottom() + 5.0),
                Pos2::new(x, track.bottom() + 9.0),
            ],
            Stroke::new(1.0_f32, color(theme::RULE)),
        );
    }
    // Rail: dusk, filled up to the knob in ember.
    let filled = Rect::from_min_max(track.min, Pos2::new(knob_x, track.max.y));
    if liquid::on(ui.ctx()) {
        liquid::bar(
            ui.ctx(),
            track.intersect(ui.clip_rect()),
            liquid::track_tint(0.0),
        );
        liquid::bar(
            ui.ctx(),
            filled.intersect(ui.clip_rect()),
            (theme::EMBER, 0.78),
        );
    } else {
        // The rail is a groove cut into the panel: a stepped shadow under its lip, then the dark bed.
        painter.rect_filled(
            track.translate(Vec2::new(0.0, 2.0)),
            2.0,
            alpha(theme::SHADE, 1.0),
        );
        painter.rect_filled(track, 2.0, alpha(theme::SHADE, 1.0));
        painter.rect_stroke(
            track,
            2.0,
            Stroke::new(1.0_f32, color(theme::STROKE)),
            egui::StrokeKind::Inside,
        );
        painter.rect_filled(filled, 2.0, alpha(theme::EMBER, 1.0));
        // A lit lip along the top of the filled part.
        painter.line_segment(
            [filled.left_top(), Pos2::new(knob_x, track.top())],
            Stroke::new(1.0_f32, alpha(theme::FIRST_LIGHT, 0.45)),
        );
    }
    // The knob is a small stone: cream face, ember underside. It grows while the pointer is on it.
    let size = theme::SLIDER_KNOB + (theme::SLIDER_KNOB_ACTIVE - theme::SLIDER_KNOB) * hot;
    let knob = Rect::from_center_size(
        Pos2::new(knob_x, track.center().y),
        Vec2::new(size * 0.62, size),
    );
    if hot > 0.0 {
        painter.circle_filled(knob.center(), size * 0.6, alpha(theme::EMBER, 0.18 * hot));
    }
    if !liquid::on(ui.ctx()) {
        chamfer_fill(
            painter,
            knob.translate(Vec2::new(0.0, 3.0)),
            3.0,
            alpha(theme::SHADE, 1.0),
        );
    }
    if liquid::on(ui.ctx()) {
        liquid::bar(
            ui.ctx(),
            knob.intersect(ui.clip_rect()),
            (theme::CREAM, 0.80),
        );
    } else {
        chamfer_fill(painter, knob, 3.0, alpha(theme::CREAM, 1.0));
    }
    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(knob.left(), knob.bottom() - 4.0),
            knob.right_bottom(),
        ),
        0.0,
        alpha(theme::EMBER_SOFT, 1.0),
    );
    chamfer_line(
        painter,
        knob,
        3.0,
        Stroke::new(1.0_f32, alpha(theme::NIGHT, 1.0)),
    );
    if resp.has_focus() && force.is_none() {
        focus_ring(painter, track, 2.0);
    }
    out
}

/// How long the selected plate takes to slide to another tab.
const TAB_SLIDE_SECS: f32 = 0.14;

/// One tab in a side rail. Returns true when it was clicked.
pub fn tab(ui: &mut Ui, label: &str, selected: bool, force: Option<State>) -> bool {
    tab_lead(ui, label, selected, force, 0.0).0
}

/// A tab with `lead` points of room before its label, for an icon the caller draws. Returns whether it was clicked
/// and the tab's rect. The icon belongs at `rect.left() + 28.0`, vertically centred.
pub fn tab_lead(
    ui: &mut Ui,
    label: &str,
    selected: bool,
    force: Option<State>,
    lead: f32,
) -> (bool, Rect) {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), theme::TARGET_MIN),
        Sense::click(),
    );
    crate::targets::note(ui.ctx(), rect, || {
        format!("tab/{}", crate::targets::slug(label))
    });
    let hovered = force == Some(State::Hover) || resp.hovered();
    let painter = ui.painter();
    if hovered && !selected && !liquid::on(ui.ctx()) {
        chamfer_fill(painter, rect, 4.0, alpha(theme::HAZE, 0.45));
    }
    if selected {
        // The plate slides from the tab it was on. One value per rail, keyed by the rail's left edge, so tabs clicked
        // in quick succession just change where it is heading.
        let slide = egui::Id::unique(("tab_slide", rect.left() as i32));
        let top = ui
            .ctx()
            .animate_value_with_time(slide, rect.top(), TAB_SLIDE_SECS);
        let rect = rect.translate(Vec2::new(0.0, top - rect.top()));
        if liquid::on(ui.ctx()) {
            liquid::tab(ui.ctx(), rect.intersect(ui.clip_rect()));
        } else {
            // A raised tab: a stepped shadow under it, a lit top edge, and the dusk face.
            painter.rect_filled(
                rect.translate(Vec2::new(0.0, 3.0)),
                4.0,
                alpha(theme::SHADE, 1.0),
            );
            chamfer_fill(painter, rect, 4.0, alpha(theme::DUSK, 1.0));
            bevel(painter, rect, 4.0, alpha(theme::STROKE, 1.0), 0.20);
        }
        // The mark of a selected tab: a gold diamond by the label, and a gold foot rule that fades to the right.
        super::plate::diamond(
            painter,
            Pos2::new(rect.left() + 9.0, rect.center().y),
            3.5,
            alpha(theme::EMBER, 1.0),
        );
        fade_rule(
            painter,
            Pos2::new(rect.left() + 6.0, rect.bottom() - 1.0),
            Pos2::new(rect.right() - 6.0, rect.bottom() - 1.0),
            1.5,
            theme::EMBER,
        );
    }
    let text = if selected {
        theme::EMBER
    } else if hovered {
        theme::CREAM
    } else {
        theme::MUTED
    };
    painter.text(
        Pos2::new(rect.left() + 18.0 + lead, rect.center().y),
        Align2::LEFT_CENTER,
        label.to_uppercase(),
        display_font(theme::SIZE_BUTTON),
        alpha_color(text),
    );
    if resp.has_focus() {
        focus_ring(painter, rect, 4.0);
    }
    (resp.clicked() && force.is_none(), rect)
}

fn alpha_color(c: theme::Rgb) -> egui::Color32 {
    alpha(c, 1.0)
}

/// A section heading in ember display type, with a rule under it.
pub fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(display(text, theme::SIZE_HEADING, theme::EMBER));
    rule(ui, theme::RULE);
    ui.add_space(6.0);
}
