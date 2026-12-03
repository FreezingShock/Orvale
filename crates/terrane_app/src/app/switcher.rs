//! The game mode quick switcher: G opens it on the next mode, each further G moves along, and it applies the
//! choice after a short pause (Escape cancels). The panel rises and fades in, the highlight glides between cards,
//! and a thin bar under the chosen card counts down to the change. A toast confirms the new mode.
use super::App;
use crate::menu::{liquid, look};
use egui::{Align2, Color32, Context, Id, LayerId, Order, Pos2, Rect, Shape, Stroke, Vec2};
use orvale::mode::GameMode;
use orvale::theme;
use terrane_ui::glass::Panel;

/// Seconds without a press before the choice applies.
const APPLY_AFTER: f32 = 1.1;
/// The current mode's card is tinted this green.
const CURRENT_GREEN: [u8; 3] = [0x6F, 0xB0, 0x5A];
/// Seconds the confirmation toast stays.
const TOAST_TIME: f32 = 1.8;

#[derive(Default)]
pub(crate) struct Switcher {
    pub(crate) open: bool,
    /// The card chosen, as an index into `GameMode::ALL`.
    pub(crate) sel: usize,
    /// Seconds since the last press.
    idle: f32,
    /// Eased: how open the panel is (0..1) and where the highlight is (card index, fractional).
    shown: f32,
    glide: f32,
    /// The toast: its mode and seconds left.
    toast: Option<(GameMode, f32)>,
}

fn index(m: GameMode) -> usize {
    GameMode::ALL.iter().position(|&x| x == m).unwrap_or(0)
}

impl Switcher {
    /// G was pressed while the mode is `current`.
    pub(crate) fn press(&mut self, current: GameMode) {
        if self.open {
            self.sel = (self.sel + 1) % GameMode::ALL.len();
        } else {
            self.open = true;
            self.sel = index(current.next());
            if self.shown < 0.05 {
                self.glide = self.sel as f32;
            }
        }
        self.idle = 0.0;
    }

    pub(crate) fn cancel(&mut self) {
        self.open = false;
    }

    /// Advance the animation. Returns a mode to switch to once the pause has passed.
    pub(crate) fn step(&mut self, dt: f32) -> Option<GameMode> {
        let ease = |a: f32, b: f32, rate: f32| a + (b - a) * (1.0 - (-rate * dt).exp());
        self.shown = ease(
            self.shown,
            if self.open { 1.0 } else { 0.0 },
            if self.open { 14.0 } else { 10.0 },
        );
        self.glide = ease(self.glide, self.sel as f32, 16.0);
        if let Some((_, t)) = self.toast.as_mut() {
            *t -= dt;
        }
        if matches!(self.toast, Some((_, t)) if t <= 0.0) {
            self.toast = None;
        }
        if self.open {
            self.idle += dt;
            if self.idle >= APPLY_AFTER {
                self.open = false;
                let m = GameMode::ALL[self.sel];
                self.toast = Some((m, TOAST_TIME));
                return Some(m);
            }
        }
        None
    }
}

/// What the switcher shows this frame, taken from its state (or forced, for captures).
pub(crate) struct View {
    shown: f32,
    glide: f32,
    sel: usize,
    idle: f32,
    current: GameMode,
    toast: Option<(GameMode, f32)>,
}

/// A capture's fixed state: the picker open on a card, or the toast mid-way.
#[derive(Clone, Copy)]
pub(crate) enum Force {
    Open(usize),
    Toast(GameMode),
}

impl Switcher {
    pub(crate) fn view(&self, current: GameMode, force: Option<Force>) -> View {
        match force {
            Some(Force::Open(s)) => View {
                shown: 1.0,
                glide: s as f32,
                sel: s,
                idle: 0.45,
                current,
                toast: None,
            },
            Some(Force::Toast(m)) => View {
                shown: 0.0,
                glide: 0.0,
                sel: 0,
                idle: 0.0,
                current,
                toast: Some((m, TOAST_TIME * 0.5)),
            },
            None => View {
                shown: self.shown,
                glide: self.glide,
                sel: self.sel,
                idle: self.idle,
                current,
                toast: self.toast,
            },
        }
    }
}

/// Draw the switcher with egui: the picker as Options glass (rounded glass sheets, Marcellus, gold), the toast
/// in the stone style (cut corners, a lined border, serif type). Returns the glass panels to draw behind the
/// text; with `glass` false the sheets are painted solid instead.
pub(crate) fn show(ctx: &Context, v: &View, glass: bool) -> Vec<Panel> {
    liquid::begin(ctx, glass);
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("mode_switcher")));
    let screen = ctx.screen_rect();
    if let Some((m, t)) = v.toast {
        toast(&painter, screen, m, t);
    }
    if v.shown >= 0.01 {
        picker(ctx, &painter, screen, v, glass);
    }
    liquid::end(ctx)
}

/// "Game mode: Adventure" at the top: a dark stone plate with cut corners, a thin stroke and an inner gold line.
fn toast(p: &egui::Painter, screen: Rect, m: GameMode, t: f32) {
    let a = (t / 0.4).min(1.0) * ((TOAST_TIME - t) / 0.2).min(1.0);
    let label = p.layout_no_wrap(
        "GAME MODE".into(),
        look::display_font(theme::SIZE_LABEL),
        look::alpha(theme::EMBER, a),
    );
    let name = p.layout_no_wrap(
        title_case(m.name()),
        look::display_font(theme::SIZE_HEADING),
        look::alpha(theme::CREAM, a),
    );
    // Even spacing: the same gap either side of the diamond, and wider padding at the ends.
    let gap = 26.0;
    let pad = 30.0;
    let w = label.size().x + gap + name.size().x + pad * 2.0;
    let h = 46.0;
    let top = 58.0 - (1.0 - a) * 10.0;
    let r = Rect::from_min_size(Pos2::new(screen.center().x - w * 0.5, top), Vec2::new(w, h));
    let c = theme::PANEL_CHAMFER;
    look::chamfer_fill(
        p,
        r.translate(Vec2::new(0.0, 4.0)),
        c,
        look::alpha(theme::SHADE, 0.5 * a),
    );
    look::chamfer_fill(p, r, c, look::alpha(theme::NIGHT, 0.92 * a));
    look::chamfer_line(
        p,
        r,
        c,
        Stroke::new(1.0_f32, look::alpha(theme::STROKE, 0.8 * a)),
    );
    look::chamfer_line(
        p,
        r.shrink(theme::PANEL_FRAME_INSET),
        c * 0.6,
        Stroke::new(1.0_f32, look::alpha(theme::EMBER, 0.45 * a)),
    );
    let x = r.left() + pad;
    let cy = r.center().y;
    // The small label sits on the name's baseline rather than its centre.
    let name_top = cy - name.size().y * 0.5;
    let base = name_top + name.size().y * 0.78;
    let label_top = base - label.size().y * 0.78;
    p.galley(Pos2::new(x, label_top), label.clone(), Color32::WHITE);
    // A small gold diamond between the label and the name.
    let dx = x + label.size().x + gap * 0.5;
    // Level with the middle of the label's capitals.
    let dy = label_top + label.size().y * 0.45;
    p.add(Shape::convex_polygon(
        vec![
            Pos2::new(dx, dy - 3.5),
            Pos2::new(dx + 3.5, dy),
            Pos2::new(dx, dy + 3.5),
            Pos2::new(dx - 3.5, dy),
        ],
        look::alpha(theme::EMBER, a),
        Stroke::NONE,
    ));
    p.galley(
        Pos2::new(x + label.size().x + gap, name_top),
        name,
        Color32::WHITE,
    );
}

/// The picker: one glass sheet with a row of glass cards, a gold ring gliding to the chosen card, its blurb,
/// the countdown and the key hint.
fn picker(ctx: &Context, p: &egui::Painter, screen: Rect, v: &View, glass: bool) {
    // Smootherstep on the open amount: the sheet rises and grows into place, the text fades in.
    let s = v.shown;
    let t = s * s * s * (s * (s * 6.0 - 15.0) + 10.0);
    let a = t;
    let n = GameMode::ALL.len() as f32;
    let (card_w, card_h, gap, pad) = (150.0, 150.0, 16.0, 26.0);
    let w = n * card_w + (n - 1.0) * gap + pad * 2.0;
    let h = card_h + 170.0;
    let grow = 0.94 + 0.06 * t;
    let centre = screen.center() + Vec2::new(0.0, (1.0 - t) * 30.0);
    let sheet = Rect::from_center_size(centre, Vec2::new(w * grow, h * grow));
    if glass {
        liquid::sheet(ctx, sheet);
    } else {
        p.rect_filled(
            sheet,
            liquid::PANEL_RADIUS,
            look::alpha(theme::PANEL, 0.94 * a),
        );
    }
    let left = sheet.left() + (sheet.width() - w) * 0.5;
    let top = sheet.top() + (sheet.height() - h) * 0.5;
    p.text(
        Pos2::new(sheet.center().x, top + 30.0),
        Align2::CENTER_CENTER,
        "Gamemode Switcher",
        look::display_font(theme::SIZE_HEADING),
        look::alpha(theme::CREAM, a),
    );
    // A short gold rule under the title, as on the Options sheet.
    let rule_y = top + 50.0;
    p.line_segment(
        [
            Pos2::new(sheet.center().x - theme::ORNAMENT_RULE_W * 0.5, rule_y),
            Pos2::new(sheet.center().x + theme::ORNAMENT_RULE_W * 0.5, rule_y),
        ],
        Stroke::new(1.5_f32, look::alpha(theme::EMBER, a)),
    );

    let row = top + 70.0;
    let card = |i: f32| {
        Rect::from_min_size(
            Pos2::new(left + pad + i * (card_w + gap), row),
            Vec2::new(card_w, card_h),
        )
    };
    for (i, m) in GameMode::ALL.iter().enumerate() {
        let near = (1.0 - (v.glide - i as f32).abs()).clamp(0.0, 1.0);
        let r = card(i as f32).translate(Vec2::new(0.0, -4.0 * near));
        if glass {
            liquid::tab(ctx, r);
        } else {
            p.rect_filled(r, 8.0, look::alpha(theme::DUSK, 0.6 * a));
        }
        // The mode you are in now is a green card.
        if *m == v.current {
            p.rect_filled(r, 8.0, look::alpha(CURRENT_GREEN, 0.38 * a));
            p.rect_stroke(
                r,
                8.0,
                Stroke::new(1.0_f32, look::alpha(CURRENT_GREEN, 0.9 * a)),
                egui::StrokeKind::Inside,
            );
        }
        icon(
            p,
            *m,
            Pos2::new(r.center().x, r.top() + 58.0),
            26.0 * (1.0 + 0.12 * near),
            a,
        );
        let name = title_case(m.name());
        let col = look::mix(theme::MUTED, theme::CREAM, near);
        p.text(
            Pos2::new(r.center().x, r.bottom() - 30.0),
            Align2::CENTER_CENTER,
            name,
            look::display_font(theme::SIZE_BUTTON),
            col.gamma_multiply(a),
        );
    }
    // The gold ring glides between cards.
    let ring = card(v.glide).translate(Vec2::new(0.0, -4.0)).expand(3.0);
    p.rect_stroke(
        ring,
        10.0,
        Stroke::new(2.0_f32, look::alpha(theme::EMBER, a)),
        egui::StrokeKind::Outside,
    );

    // The countdown to applying the choice: a gold bar under the chosen card that shrinks to its centre.
    let sel = card(v.sel as f32);
    let left_t = (1.0 - v.idle / APPLY_AFTER).clamp(0.0, 1.0);
    let bw = sel.width() * left_t;
    p.rect_filled(
        Rect::from_min_size(
            Pos2::new(sel.center().x - bw * 0.5, sel.bottom() + 8.0),
            Vec2::new(bw, 3.0),
        ),
        1.5,
        look::alpha(theme::GLOW, a),
    );
    p.text(
        Pos2::new(sheet.center().x, sel.bottom() + 34.0),
        Align2::CENTER_CENTER,
        sentence_case(GameMode::ALL[v.sel].blurb()),
        look::body_font(theme::SIZE_BODY),
        look::alpha(theme::CREAM, a),
    );
    // The keys as two small glass tabs.
    let keys = [("G", "Next"), ("Esc", "Cancel")];
    let (tab_w, tab_h, tab_gap) = (118.0, 30.0, 12.0);
    let y = top + h - 24.0;
    for (i, (key, what)) in keys.iter().enumerate() {
        let x = sheet.center().x + (i as f32 - 0.5) * (tab_w + tab_gap);
        let r = Rect::from_center_size(Pos2::new(x, y), Vec2::new(tab_w, tab_h));
        if glass {
            liquid::tab(ctx, r);
        } else {
            p.rect_filled(r, 8.0, look::alpha(theme::DUSK, 0.6 * a));
        }
        p.text(
            Pos2::new(r.left() + 14.0, r.center().y),
            Align2::LEFT_CENTER,
            *key,
            look::display_font(theme::SIZE_CAPTION),
            look::alpha(theme::EMBER, a),
        );
        p.text(
            Pos2::new(r.right() - 14.0, r.center().y),
            Align2::RIGHT_CENTER,
            *what,
            look::body_font(theme::SIZE_CAPTION),
            look::alpha(theme::CREAM, a),
        );
    }
}

/// "ADVENTURE" as "Adventure".
fn title_case(s: &str) -> String {
    s.split(' ')
        .map(|w| {
            let lower = w.to_lowercase();
            let mut c = lower.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// "BREAK AND PLACE FREELY" as "Break and place freely".
fn sentence_case(s: &str) -> String {
    let lower = s.to_lowercase();
    let mut c = lower.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// A little block per mode, drawn as a flat three-face cube: grass for Survival, a glowing ember block for
/// Creative, a stone with a path for Adventure.
fn icon(p: &egui::Painter, m: GameMode, c: Pos2, r: f32, a: f32) {
    let (top, left, right) = match m {
        GameMode::Survival => ([0x7C, 0xA0, 0x4A], [0x8A, 0x60, 0x3E], [0x6E, 0x4C, 0x32]),
        GameMode::Creative => (theme::GLOW, theme::EMBER, theme::EMBER_PRESSED),
        GameMode::Adventure => ([0xE0, 0x6A, 0x5A], [0xB8, 0x45, 0x3C], [0x8E, 0x33, 0x2E]),
    };
    let poly = |pts: Vec<Pos2>, col: [u8; 3]| {
        Shape::convex_polygon(pts, look::alpha(col, a), Stroke::NONE)
    };
    let (x, y) = (c.x, c.y);
    p.add(poly(
        vec![
            Pos2::new(x, y - r),
            Pos2::new(x + r, y - r * 0.5),
            Pos2::new(x, y),
            Pos2::new(x - r, y - r * 0.5),
        ],
        top,
    ));
    p.add(poly(
        vec![
            Pos2::new(x - r, y - r * 0.5),
            Pos2::new(x, y),
            Pos2::new(x, y + r),
            Pos2::new(x - r, y + r * 0.5),
        ],
        left,
    ));
    p.add(poly(
        vec![
            Pos2::new(x, y),
            Pos2::new(x + r, y - r * 0.5),
            Pos2::new(x + r, y + r * 0.5),
            Pos2::new(x, y + r),
        ],
        right,
    ));
    if m == GameMode::Adventure {
        p.add(poly(
            vec![
                Pos2::new(x - r * 0.12, y - r * 0.5 - r * 0.06),
                Pos2::new(x + r * 0.12, y - r * 0.5 + r * 0.06),
                Pos2::new(x + r * 0.12, y + r * 0.06 + r * 0.06),
                Pos2::new(x - r * 0.12, y + r * 0.06 - r * 0.06),
            ],
            theme::EMBER_SOFT,
        ));
    }
}

impl App {
    /// A capture's fixed switcher state: `mode_switcher` shows the picker open on Creative, `mode_toast` the
    /// toast for Adventure.
    pub(super) fn switcher_force(&self) -> Option<Force> {
        let c = self.capture.as_ref().filter(|c| !c.done)?;
        match c.current().name.split('+').next()? {
            "mode_switcher" => Some(Force::Open(1)),
            "mode_toast" => Some(Force::Toast(GameMode::Adventure)),
            _ => None,
        }
    }

    /// Step the switcher and apply a chosen mode.
    pub(super) fn switcher_step(&mut self, dt: f32) {
        if let Some(m) = self.switcher.step(dt) {
            self.set_mode(m);
        }
    }

    /// The mode changes since the last call, oldest first, for the chat's system lines
    /// (`ModeChanged::message`). Nothing reads them yet; the chat thread will.
    #[allow(dead_code)]
    pub(crate) fn take_mode_events(&mut self) -> Vec<orvale::mode::ModeChanged> {
        self.mode.drain()
    }

    /// Change the game mode: flight stops outside Creative, and the change is logged for the chat.
    pub(crate) fn set_mode(&mut self, m: GameMode) {
        if self.mode.set(m) && !m.can_fly() && self.player.flying() {
            self.player.toggle_fly();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn g_opens_on_the_next_mode_and_applies_after_a_pause() {
        let mut s = Switcher::default();
        s.press(GameMode::Survival);
        assert!(s.open);
        assert_eq!(GameMode::ALL[s.sel], GameMode::Creative);
        s.press(GameMode::Survival);
        assert_eq!(GameMode::ALL[s.sel], GameMode::Adventure);
        let mut got = None;
        for _ in 0..120 {
            if let Some(m) = s.step(1.0 / 60.0) {
                got = Some(m);
            }
        }
        assert_eq!(got, Some(GameMode::Adventure));
        assert!(!s.open);
    }

    #[test]
    fn escape_cancels() {
        let mut s = Switcher::default();
        s.press(GameMode::Creative);
        s.cancel();
        for _ in 0..120 {
            assert!(s.step(1.0 / 60.0).is_none());
        }
    }
}
