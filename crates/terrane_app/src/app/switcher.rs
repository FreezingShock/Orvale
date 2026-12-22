//! The game mode quick switcher: G opens it on the next mode, each further G moves along, and it applies the
//! choice after a short pause (Escape cancels). The panel rises and fades in, the highlight glides between cards,
//! and a thin bar under the chosen card counts down to the change. The change shows as a notice (`App::notify`).
use super::App;
use crate::menu::{liquid, look};
use crate::player::Perspective;
use egui::{Align2, Context, Id, LayerId, Order, Pos2, Rect, Stroke, Vec2};
use orvale_core::mode::GameMode;
use orvale_core::theme;
use terrane_ui::glass::Panel;
use terrane_ui::motion::{self, Tween};

/// Seconds without a press before the choice applies.
const APPLY_AFTER: f32 = 1.3;
/// The current mode's card is tinted this green.
const CURRENT_GREEN: [u8; 3] = [0x6F, 0xB0, 0x5A];

#[derive(Default)]
pub(crate) struct Switcher {
    pub(crate) open: bool,
    /// The card chosen, as an index into `GameMode::ALL`.
    pub(crate) sel: usize,
    /// Seconds since the last press.
    idle: f32,
    /// How open the panel is: a shared `motion::Tween`, 0 shut to 1 open. The highlight's place is `glide`, eased.
    shown: Tween,
    /// Where the highlight is (card index, fractional), eased toward the chosen card.
    glide: f32,
    /// A small kick (1 to 0) each time the choice moves, so the chosen glyph hops.
    bump: f32,
}

fn index(m: GameMode) -> usize {
    GameMode::ALL.iter().position(|&x| x == m).unwrap_or(0)
}

impl Switcher {
    /// How many cards there are.
    pub(crate) fn count(&self) -> usize {
        GameMode::ALL.len()
    }

    /// G was pressed while the mode is `current`.
    pub(crate) fn press(&mut self, current: GameMode) {
        if self.open {
            self.step_sel(1);
        } else {
            self.open_on(index(current.next()));
        }
    }

    /// Shift and G: open on the mode before the current one, or move one card back.
    pub(crate) fn press_back(&mut self, current: GameMode) {
        if self.open {
            self.step_sel(-1);
        } else {
            let n = self.count();
            self.open_on((index(current) + n - 1) % n);
        }
    }

    fn open_on(&mut self, sel: usize) {
        self.open = true;
        self.sel = sel;
        if self.shown.linear() < 0.05 {
            self.glide = sel as f32;
        }
        self.idle = 0.0;
    }

    /// Move the choice by `d` cards, wrapping.
    pub(crate) fn step_sel(&mut self, d: i32) {
        let n = self.count() as i32;
        self.select(((self.sel as i32 + d).rem_euclid(n)) as usize);
    }

    /// Choose card `i` (a number key).
    pub(crate) fn select(&mut self, i: usize) {
        if i < self.count() {
            if i != self.sel {
                self.bump = 1.0;
            }
            self.sel = i;
            self.idle = 0.0;
        }
    }

    /// Apply the choice now, without waiting out the countdown (Enter, Space).
    pub(crate) fn confirm(&mut self) {
        self.idle = APPLY_AFTER;
    }

    pub(crate) fn cancel(&mut self) {
        self.open = false;
    }

    /// Advance the animation. Returns a mode to switch to once the pause has passed.
    pub(crate) fn step(&mut self, dt: f32) -> Option<GameMode> {
        let ease = |a: f32, b: f32, rate: f32| a + (b - a) * (1.0 - (-rate * dt).exp());
        self.shown.go(self.open);
        self.shown.step(dt);
        self.glide = ease(self.glide, self.sel as f32, 16.0);
        self.bump = (self.bump - dt * 5.0).max(0.0);
        if self.open {
            self.idle += dt;
            if self.idle >= APPLY_AFTER {
                self.open = false;
                return Some(GameMode::ALL[self.sel]);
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
    bump: f32,
    current: GameMode,
}

/// A capture's fixed state: the picker open on a card.
#[derive(Clone, Copy)]
pub(crate) enum Force {
    Open(usize),
}

impl Switcher {
    pub(crate) fn view(&self, current: GameMode, force: Option<Force>) -> View {
        match force {
            Some(Force::Open(s)) => View {
                shown: 1.0,
                glide: s as f32,
                sel: s,
                idle: 0.45,
                bump: 0.0,
                current,
            },
            None => View {
                shown: self.shown.linear(),
                glide: self.glide,
                sel: self.sel,
                idle: self.idle,
                bump: self.bump,
                current,
            },
        }
    }
}

/// Draw the switcher with egui: the picker as Options glass (rounded glass sheets, Marcellus, gold). Returns
/// the glass panels to draw behind the text; with `glass` false the sheets are painted solid instead.
pub(crate) fn show(ctx: &Context, v: &View, glass: bool) -> Vec<Panel> {
    liquid::begin(ctx, glass);
    liquid::clear_layer(ctx);
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("mode_switcher")));
    let screen = ctx.content_rect();
    if v.shown >= 0.01 {
        // Keep drawing while the panel opens or closes, so the close finishes on time even when nothing else asks
        // for a frame. Without this the empty panel could stay on screen until the next input.
        ctx.request_repaint();
        picker(ctx, &painter, screen, v, glass);
    }
    liquid::clear_layer(ctx);
    liquid::end(ctx)
}

/// The picker: one glass sheet with a row of glass cards, a gold ring gliding to the chosen card, its blurb,
/// the countdown and the key hint.
fn picker(ctx: &Context, p: &egui::Painter, screen: Rect, v: &View, glass: bool) {
    // Smootherstep on the open amount: the sheet rises and grows into place, the text fades in.
    let t = motion::smooth(v.shown);
    let a = t;
    // The blur of glass cannot fade, so the glass goes once the panel is nearly gone. Until then its tint fades
    // with the content (the layer's opacity), so the close leaves no empty panel behind.
    let glass = glass && a >= 0.02;
    if glass {
        liquid::set_layer(ctx, a, 1.0);
    }
    let n = GameMode::ALL.len() as f32;
    let (card_w, card_h, gap, pad) = (150.0, 168.0, 16.0, 26.0);
    let w = n * card_w + (n - 1.0) * gap + pad * 2.0;
    let h = card_h + 176.0;
    let grow = 0.94 + 0.06 * t;
    let centre = screen.center() + Vec2::new(0.0, (1.0 - t) * 30.0);
    let sheet = Rect::from_center_size(centre, Vec2::new(w * grow, h * grow));
    if glass {
        liquid::sheet(ctx, sheet);
        // The trim fades with the panel; the glass does so through its layer.
        let mut trim = p.clone();
        trim.multiply_opacity(a);
        trim.extend(look::trim_shapes(ctx, sheet));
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
        let r = card(i as f32).translate(Vec2::new(0.0, -6.0 * motion::smooth(near)));
        let hue = orvale_core::glyphs::face_hue(orvale_core::glyphs::mode_code(m.key()));
        if glass {
            liquid::tab(ctx, r);
        } else {
            p.rect_filled(r, 8.0, look::alpha(theme::DUSK, 0.6 * a));
        }
        // The chosen card takes a wash of its mode's colour.
        p.rect_filled(r, 8.0, look::alpha(hue, 0.16 * near * a));
        // The mode you are in now has a green edge and a small tag.
        let here = *m == v.current;
        if here {
            p.rect_filled(r, 8.0, look::alpha(CURRENT_GREEN, 0.22 * a));
            p.rect_stroke(
                r,
                8.0,
                Stroke::new(1.0_f32, look::alpha(CURRENT_GREEN, 0.9 * a)),
                egui::StrokeKind::Inside,
            );
        }
        // The key that picks this card, top left.
        p.text(
            Pos2::new(r.left() + 12.0, r.top() + 14.0),
            Align2::LEFT_CENTER,
            format!("{}", i + 1),
            look::display_font(theme::SIZE_CAPTION),
            look::alpha(theme::EMBER, (0.45 + 0.55 * near) * a),
        );
        // The glyph: 4 points a cell on the chosen card, 3 on the others, dimmed toward the glass. It hops when
        // the choice moves onto it.
        let hop = if near > 0.5 { 5.0 * v.bump } else { 0.0 };
        let px = if near > 0.5 { 4.0 } else { 3.0 };
        let shade = terrane_core::color::mix_rgb(theme::DUSK, hue, (0.55 + 0.45 * near) * a);
        crate::menu::sprite::draw_mono_centred(
            p,
            orvale_core::glyphs::glyph(orvale_core::glyphs::mode_code(m.key())),
            shade,
            Pos2::new(r.center().x, r.top() + 66.0 - hop),
            px,
        );
        let name = title_case(m.name());
        let col = look::mix(theme::MUTED, theme::CREAM, near);
        p.text(
            Pos2::new(r.center().x, r.bottom() - 40.0),
            Align2::CENTER_CENTER,
            name,
            look::display_font(theme::SIZE_BUTTON),
            col.gamma_multiply(a),
        );
        if here {
            p.text(
                Pos2::new(r.center().x, r.bottom() - 18.0),
                Align2::CENTER_CENTER,
                "Current",
                look::body_font(theme::SIZE_CAPTION),
                look::alpha(CURRENT_GREEN, a),
            );
        }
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
        look::alpha(
            orvale_core::glyphs::face_hue(orvale_core::glyphs::mode_code(
                GameMode::ALL[v.sel].key(),
            )),
            a,
        ),
    );
    p.text(
        Pos2::new(sheet.center().x, sel.bottom() + 34.0),
        Align2::CENTER_CENTER,
        sentence_case(GameMode::ALL[v.sel].blurb()),
        look::body_font(theme::SIZE_BODY),
        look::alpha(theme::CREAM, a),
    );
    // The keys as two small glass tabs.
    let keys = [("G", "Next"), ("1-4", "Pick"), ("Esc", "Cancel")];
    let (tab_w, tab_h, tab_gap) = (118.0, 30.0, 12.0);
    let y = top + h - 24.0;
    for (i, (key, what)) in keys.iter().enumerate() {
        let x = sheet.center().x + (i as f32 - 1.0) * (tab_w + tab_gap);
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

/// The notice text for a mode change: the plate's tag already says GAME MODE, so just the mode's name.
fn mode_notice(m: GameMode) -> String {
    m.name().to_string()
}

impl App {
    /// A capture's fixed switcher state: `mode_switcher` shows the picker open on Creative.
    pub(super) fn switcher_force(&self) -> Option<Force> {
        let c = self.capture.as_ref().filter(|c| !c.done)?;
        match c.current().name.split('+').next()? {
            "mode_switcher" => Some(Force::Open(1)),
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
    pub(crate) fn take_mode_events(&mut self) -> Vec<orvale_core::mode::ModeChanged> {
        self.mode.drain()
    }

    /// Change the game mode: the body follows it (see `apply_mode_body`), and the change is logged for the chat.
    pub(crate) fn set_mode(&mut self, m: GameMode) {
        if self.mode.set(m) {
            self.apply_mode_body();
            // The one on-screen notice for a mode change (the chat line comes from the mode log).
            let now = self.wave_clock();
            self.mode_toast(m, now);
        }
    }

    /// Give the body what the current mode allows. Spectator flies with no collision, from the first-person eye,
    /// with the Pack closed. Other modes stop flying unless they can fly. Runs on every mode change, and when a
    /// capture pose sets the mode quietly.
    pub(super) fn apply_mode_body(&mut self) {
        let m = self.mode.mode();
        self.player.set_noclip(m.no_clip());
        if m.flight_locked() {
            if !self.player.flying() {
                self.player.toggle_fly();
            }
            self.player.snap_view(Perspective::First);
            if self.hud.pack_open {
                self.close_pack();
            }
        } else if !m.can_fly() && self.player.flying() {
            self.player.toggle_fly();
        }
    }

    /// The mode-change notice, in the mode's own glyph and colour.
    pub(super) fn mode_toast(&mut self, m: GameMode, now: f32) {
        let icon = orvale_core::glyphs::mode_code(m.key());
        self.notify_styled(
            orvale_core::notice::Kind::ModeChange,
            icon,
            orvale_core::notice::nearest(orvale_core::glyphs::face_hue(icon)),
            &mode_notice(m),
            None,
            now,
        );
    }

    /// The `mode_toast` capture: the mode-change notice, as a real switch makes it.
    pub(super) fn mode_toast_preset(&mut self, name: &str) {
        if name.split('+').next() == Some("mode_toast") {
            // The notice alone: a real change here would also land the free capture camera.
            // Placed half a second back, so the shot shows it settled rather than mid-way in.
            let now = self.wave_clock();
            self.mode_toast(GameMode::Adventure, now - 0.5);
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
    fn a_closed_switcher_is_gone_within_half_a_second() {
        // The HUD draws the panel while `shown` is 0.01 or more, so a close must bring it under that quickly.
        let mut s = Switcher::default();
        s.press(GameMode::Creative);
        for _ in 0..40 {
            s.step(1.0 / 60.0);
        }
        assert!(s.shown.linear() > 0.99);
        s.cancel();
        let mut t = 0.0;
        while s.shown.linear() >= 0.01 && t < 2.0 {
            s.step(1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        assert!(s.shown.linear() < 0.01, "still drawn after {t:.2} s");
        assert!(t <= 0.5, "took {t:.2} s to leave");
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

    #[test]
    fn number_keys_arrows_and_shift_move_the_choice() {
        let mut s = Switcher::default();
        s.press(GameMode::Survival);
        s.select(3);
        assert_eq!(GameMode::ALL[s.sel], GameMode::Spectator);
        s.step_sel(1);
        assert_eq!(GameMode::ALL[s.sel], GameMode::Survival);
        s.step_sel(-1);
        assert_eq!(GameMode::ALL[s.sel], GameMode::Spectator);
        s.select(9);
        assert_eq!(GameMode::ALL[s.sel], GameMode::Spectator);
        s.cancel();
        s.press_back(GameMode::Survival);
        assert_eq!(GameMode::ALL[s.sel], GameMode::Spectator);
    }

    #[test]
    fn enter_applies_at_once() {
        let mut s = Switcher::default();
        s.press(GameMode::Survival);
        s.select(2);
        s.confirm();
        assert_eq!(s.step(1.0 / 60.0), Some(GameMode::Adventure));
    }
}
