//! The game mode quick switcher: G opens it on the next mode, each further G moves along, and it applies the
//! choice after a short pause (Escape cancels). The panel rises and fades in, the highlight glides between cards,
//! and a thin bar under the chosen card counts down to the change. A toast confirms the new mode.
use super::App;
use crate::actor::Frame;
use crate::pixel_font as font;
use orvale::mode::GameMode;
use orvale::theme;

/// Seconds without a press before the choice applies.
const APPLY_AFTER: f32 = 1.1;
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

    /// Draw the panel and the toast. `force` shows it fully open (for captures).
    pub(crate) fn draw(
        &self,
        f: &mut Frame,
        screen: [f32; 2],
        current: GameMode,
        force: Option<usize>,
    ) {
        let (shown, glide, sel, idle) = match force {
            Some(s) => (1.0, s as f32, s, 0.45),
            None => (self.shown, self.glide, self.sel, self.idle),
        };
        let s = (screen[1] / 1080.0).clamp(0.7, 2.0);
        if let Some((m, t)) = self.toast {
            let a = (t / 0.4).min(1.0) * ((TOAST_TIME - t) / 0.2).min(1.0);
            let text = format!("GAME MODE: {}", m.name());
            let px = 3.0 * s;
            let w = font::width(&text, px) + 36.0 * s;
            let cx = screen[0] * 0.5;
            let y = 70.0 * s - (1.0 - a) * 12.0 * s;
            f.rect(
                screen,
                [cx - w * 0.5, y],
                [cx + w * 0.5, y + 40.0 * s],
                rgba(theme::NIGHT, 0.82 * a),
            );
            f.rect(
                screen,
                [cx - w * 0.5, y + 38.0 * s],
                [cx + w * 0.5, y + 40.0 * s],
                rgba(theme::EMBER, a),
            );
            font::draw_centred(
                f,
                screen,
                cx,
                y + 10.0 * s,
                px,
                &text,
                rgba(theme::CREAM, a),
                rgba(theme::NIGHT, 0.6 * a),
            );
        }
        if shown < 0.01 {
            return;
        }
        // Smootherstep on the open amount, so the rise starts and settles softly.
        let t = shown * shown * shown * (shown * (shown * 6.0 - 15.0) + 10.0);
        let a = t;
        let card_w = 170.0 * s;
        let card_h = 150.0 * s;
        let gap = 18.0 * s;
        let n = GameMode::ALL.len() as f32;
        let panel_w = n * card_w + (n - 1.0) * gap + 48.0 * s;
        let panel_h = card_h + 130.0 * s;
        let cx = screen[0] * 0.5;
        let top = screen[1] * 0.5 - panel_h * 0.5 + (1.0 - t) * 40.0 * s;
        let left = cx - panel_w * 0.5;
        // Panel: shadow, rim, body, and an ember line along the top.
        f.rect(
            screen,
            [left + 6.0 * s, top + 8.0 * s],
            [left + panel_w + 6.0 * s, top + panel_h + 8.0 * s],
            rgba(theme::NIGHT, 0.45 * a),
        );
        f.rect(
            screen,
            [left - 2.0 * s, top - 2.0 * s],
            [left + panel_w + 2.0 * s, top + panel_h + 2.0 * s],
            rgba(theme::STROKE, 0.9 * a),
        );
        f.rect(
            screen,
            [left, top],
            [left + panel_w, top + panel_h],
            rgba(theme::PANEL, 0.94 * a),
        );
        f.rect(
            screen,
            [left, top],
            [left + panel_w, top + 3.0 * s],
            rgba(theme::EMBER, a),
        );
        font::draw_centred(
            f,
            screen,
            cx,
            top + 20.0 * s,
            3.0 * s,
            "GAME MODE",
            rgba(theme::EMBER, a),
            rgba(theme::NIGHT, 0.7 * a),
        );

        let row_top = top + 58.0 * s;
        let card_x = |i: f32| left + 24.0 * s + i * (card_w + gap);
        // The highlight glides between cards.
        let hx = card_x(glide);
        let lift = 6.0 * s;
        f.rect(
            screen,
            [hx - 4.0 * s, row_top - 4.0 * s - lift],
            [hx + card_w + 4.0 * s, row_top + card_h + 4.0 * s - lift],
            rgba(theme::EMBER, a),
        );
        for (i, m) in GameMode::ALL.iter().enumerate() {
            let near = (1.0 - (glide - i as f32).abs()).clamp(0.0, 1.0);
            let x = card_x(i as f32);
            let y = row_top - lift * near;
            f.rect(
                screen,
                [x, y],
                [x + card_w, y + card_h],
                rgba(if near > 0.5 { theme::HAZE } else { theme::DUSK }, a),
            );
            icon(
                f,
                screen,
                *m,
                [x + card_w * 0.5, y + 56.0 * s],
                30.0 * s * (1.0 + 0.12 * near),
                a,
            );
            let label = if *m == current {
                format!("{} *", m.name())
            } else {
                m.name().to_string()
            };
            font::draw_centred(
                f,
                screen,
                x + card_w * 0.5,
                y + card_h - 34.0 * s,
                2.0 * s,
                &label,
                rgba(
                    if near > 0.5 {
                        theme::CREAM
                    } else {
                        theme::MUTED
                    },
                    a,
                ),
                rgba(theme::NIGHT, 0.6 * a),
            );
        }
        // The chosen card's blurb, the countdown to applying it, and the key hint.
        let m = GameMode::ALL[sel];
        font::draw_centred(
            f,
            screen,
            cx,
            row_top + card_h + 18.0 * s,
            2.0 * s,
            m.blurb(),
            rgba(theme::CREAM, a),
            rgba(theme::NIGHT, 0.6 * a),
        );
        let left_t = (1.0 - idle / APPLY_AFTER).clamp(0.0, 1.0);
        let bw = card_w * left_t;
        let bx = card_x(sel as f32) + (card_w - bw) * 0.5;
        f.rect(
            screen,
            [bx, row_top + card_h + 4.0 * s],
            [bx + bw, row_top + card_h + 7.0 * s],
            rgba(theme::GLOW, a),
        );
        font::draw_centred(
            f,
            screen,
            cx,
            top + panel_h - 24.0 * s,
            2.0 * s,
            "G NEXT   ESC CANCEL",
            rgba(theme::FAINT, a),
            [0; 4],
        );
    }
}

fn rgba(c: [u8; 3], a: f32) -> [u8; 4] {
    [c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8]
}

/// A little block icon per mode, drawn as a flat three-face cube: grass for Survival, a glowing ember block for
/// Creative, a stone with a path for Adventure.
fn icon(f: &mut Frame, screen: [f32; 2], m: GameMode, c: [f32; 2], r: f32, a: f32) {
    let (top, left, right) = match m {
        GameMode::Survival => ([0x7C, 0xA0, 0x4A], [0x8A, 0x60, 0x3E], [0x6E, 0x4C, 0x32]),
        GameMode::Creative => (theme::GLOW, theme::EMBER, theme::EMBER_PRESSED),
        GameMode::Adventure => (theme::STONE_LIGHT, theme::STONE, theme::SLATE),
    };
    // Stacked rows approximate the cube's faces with flat rectangles (pixel-art style).
    let steps = 8;
    for k in 0..steps {
        let t = k as f32 / steps as f32;
        let w = r * (1.0 - (t - 0.5).abs() * 2.0) + r * 0.02;
        let y = c[1] - r * 0.5 + t * r * 0.5;
        f.rect(
            screen,
            [c[0] - w, y],
            [c[0] + w, y + r * 0.5 / steps as f32 + 1.0],
            rgba(top, a),
        );
    }
    f.rect(
        screen,
        [c[0] - r, c[1] - r * 0.25],
        [c[0], c[1] + r * 0.75],
        rgba(left, a),
    );
    f.rect(
        screen,
        [c[0], c[1] - r * 0.25],
        [c[0] + r, c[1] + r * 0.75],
        rgba(right, a),
    );
    if m == GameMode::Adventure {
        f.rect(
            screen,
            [c[0] - r * 0.15, c[1] - r * 0.2],
            [c[0] + r * 0.05, c[1] + r * 0.75],
            rgba(theme::EMBER_SOFT, a),
        );
    }
}

impl App {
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
