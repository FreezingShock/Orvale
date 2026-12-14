//! Toasts: short notices that show for a few seconds and then leave, such as an announcement, a level-up or
//! a game mode change. This file holds the rules: how many show at once, when each one enters, holds and
//! leaves, how the stack closes up when one goes, and how the oldest go faster when new ones arrive. No
//! window and no dependencies; the app draws what `Stack::views` returns, and the tests here run the
//! stack through streams and bursts.
//!
//! Times are seconds on the app's clock. The stack never trusts the clock: a time that goes back or is not
//! a number counts as no time passing.

use std::collections::VecDeque;

/// Toasts on screen at once that are not leaving. A newer one pushes the oldest out.
pub const MAX_VISIBLE: usize = 3;
/// Toasts alive at once, leaving ones included. Past this, the ones already fading are dropped.
pub const MAX_LIVE: usize = 6;
/// Seconds a toast takes to enter.
pub const ENTER: f32 = 0.22;
/// Seconds a toast stays fully shown before it leaves on its own.
pub const HOLD: f32 = 3.0;
/// Seconds a toast takes to leave on its own.
pub const EXIT: f32 = 0.30;
/// Seconds the oldest takes to leave when a newer toast pushes it out.
pub const EXIT_FAST: f32 = 0.12;
/// How quickly the stack closes up after a toast leaves: the share of the gap closed per second, exponential.
pub const GLIDE: f32 = 14.0;

/// What a toast looks like: which accent it wears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// A plain notice.
    Plain,
    /// Something good happened: a level, a milestone, a reward.
    Gain,
    /// Something to watch: a warning or a failure.
    Warn,
    /// A notice in its own colour (a level-up in its title's colour).
    Tinted([u8; 3]),
    /// A rare find: a lucky extra drop.
    Rare,
}

/// A small figure after a toast's text: an icon code the app knows how to draw, its colour, and a short text such
/// as an amount, in its own colour.
#[derive(Clone, Debug, PartialEq)]
pub struct Chip {
    pub icon: String,
    pub icon_rgb: [u8; 3],
    pub text: String,
    pub text_rgb: [u8; 3],
}

/// One toast in the stack.
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    /// Unique for the life of the stack.
    pub id: u64,
    /// The label before the text, in capitals, such as `LEVEL UP`.
    pub tag: String,
    pub text: String,
    pub tone: Tone,
    /// There is a longer breakdown in the chat, and the toast says so.
    pub has_detail: bool,
    /// Figures drawn after the text, such as stat changes. Empty for most toasts.
    pub chips: Vec<Chip>,
    born: f32,
    /// When leaving began and how long it takes. None while the toast is still on screen.
    leave: Option<(f32, f32)>,
    /// Where the toast sits in the stack, counted from the top: 0 is the top slot. Leaving toasts keep their
    /// last slot while they fade, so the others close up around them.
    pub slot: usize,
    /// Where the toast is drawn now, in slots, gliding towards `slot`.
    glide: f32,
}

impl Toast {
    /// True once leaving has begun.
    pub fn leaving(&self) -> bool {
        self.leave.is_some()
    }
}

/// One toast as the app draws it at a given moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View<'a> {
    pub toast: &'a Toast,
    /// Where the toast is drawn, in slots from the top. Fractional while it glides.
    pub slot: f32,
    /// How visible it is, 0 to 1.
    pub alpha: f32,
    /// How far it has slid in or out to the side, 0 when settled. Positive moves right.
    pub slide: f32,
}

/// The stack: every toast alive, oldest first.
#[derive(Clone, Debug, Default)]
pub struct Stack {
    toasts: VecDeque<Toast>,
    next_id: u64,
    last: Option<f32>,
}

impl Stack {
    /// Show a toast. It enters at once, and the oldest visible one leaves fast if there are too many.
    /// Call `update` after pushing to apply the rules.
    pub fn push(&mut self, tag: &str, text: &str, tone: Tone, has_detail: bool, now: f32) -> u64 {
        self.push_chips(tag, text, tone, has_detail, Vec::new(), now)
    }

    /// `push` with figures after the text.
    pub fn push_chips(
        &mut self,
        tag: &str,
        text: &str,
        tone: Tone,
        has_detail: bool,
        chips: Vec<Chip>,
        now: f32,
    ) -> u64 {
        let now = finite_or(now, self.last.unwrap_or(0.0));
        self.next_id += 1;
        let id = self.next_id;
        let slot = self.visible();
        self.toasts.push_back(Toast {
            id,
            tag: tag.to_string(),
            text: text.to_string(),
            tone,
            has_detail,
            chips,
            born: now,
            leave: None,
            slot,
            glide: slot as f32,
        });
        self.update(now);
        id
    }

    /// Apply the rules at `now`: expire toasts whose hold is over, push out the oldest when there are too
    /// many, drop the fading ones when there are too many alive, close up the stack, and glide.
    pub fn update(&mut self, now: f32) {
        let now = finite_or(now, self.last.unwrap_or(0.0));
        let dt = match self.last {
            Some(last) if now > last => (now - last).min(0.5),
            _ => 0.0,
        };
        self.last = Some(now);

        // A toast that has held long enough leaves on its own.
        for t in self.toasts.iter_mut() {
            if t.leave.is_none() && now - t.born >= HOLD {
                t.leave = Some((t.born + HOLD, EXIT));
            }
        }
        // Too many on screen: the oldest that is not leaving goes fast.
        while self.visible() > MAX_VISIBLE {
            if let Some(t) = self.toasts.iter_mut().find(|t| t.leave.is_none()) {
                t.leave = Some((now, EXIT_FAST));
            } else {
                break;
            }
        }
        // Too many alive: drop the ones already fading, oldest first.
        while self.toasts.len() > MAX_LIVE {
            match self.toasts.iter().position(|t| t.leave.is_some()) {
                Some(i) => {
                    self.toasts.remove(i);
                }
                None => break,
            }
        }
        // Toasts whose leave is over are gone.
        self.toasts.retain(|t| match t.leave {
            Some((start, len)) => now - start < len,
            None => true,
        });
        // Slots: the visible toasts, oldest at the top.
        let mut slot = 0;
        for t in self.toasts.iter_mut() {
            if t.leave.is_none() {
                t.slot = slot;
                slot += 1;
            }
        }
        // Glide every toast toward its slot. The share closed is exponential, so it is smooth at any frame rate.
        let k = 1.0 - (-GLIDE * dt).exp();
        for t in self.toasts.iter_mut() {
            t.glide += (t.slot as f32 - t.glide) * k;
        }
    }

    /// The toasts to draw at `now`, top to bottom, with where each one sits and how visible it is.
    pub fn views(&self, now: f32) -> Vec<View<'_>> {
        let now = finite_or(now, self.last.unwrap_or(0.0));
        let mut out: Vec<View> = self
            .toasts
            .iter()
            .map(|t| {
                let (alpha, slide) = match t.leave {
                    Some((start, len)) => {
                        let p = ((now - start) / len).clamp(0.0, 1.0);
                        (1.0 - ease_in(p), ease_in(p) * 0.5)
                    }
                    None => {
                        let p = ((now - t.born) / ENTER).clamp(0.0, 1.0);
                        (ease_out(p), (1.0 - ease_out(p)))
                    }
                };
                View {
                    toast: t,
                    slot: t.glide,
                    alpha,
                    slide,
                }
            })
            .collect();
        out.sort_by_key(|v| v.toast.id);
        out
    }

    /// Toasts alive now, leaving ones included.
    pub fn live(&self) -> usize {
        self.toasts.len()
    }

    /// Toasts on screen that are not leaving.
    pub fn visible(&self) -> usize {
        self.toasts.iter().filter(|t| t.leave.is_none()).count()
    }

    /// Whether anything is alive.
    pub fn is_empty(&self) -> bool {
        self.toasts.is_empty()
    }
}

/// Ease-out cubic: fast at first, settling. Used for the entrance.
pub fn ease_out(p: f32) -> f32 {
    1.0 - (1.0 - p.clamp(0.0, 1.0)).powi(3)
}

/// Ease-in quadratic: gentle at first, quicker at the end. Used for leaving.
pub fn ease_in(p: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    p * p
}

fn finite_or(v: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn visible_ids(s: &Stack) -> Vec<u64> {
        s.toasts
            .iter()
            .filter(|t| !t.leaving())
            .map(|t| t.id)
            .collect()
    }

    #[test]
    fn a_toast_enters_holds_and_leaves() {
        let mut s = Stack::default();
        s.push("LEVEL UP", "Level 4", Tone::Gain, false, 0.0);
        s.update(0.0);
        assert_eq!(s.views(0.0)[0].alpha, 0.0);
        assert!((s.views(ENTER / 2.0)[0].alpha) > 0.0);
        assert_eq!(s.views(HOLD / 2.0)[0].alpha, 1.0);
        // Leaves at HOLD, is gone once EXIT has passed.
        s.update(HOLD + 0.01);
        assert!(s.views(HOLD + 0.01)[0].toast.leaving());
        s.update(HOLD + EXIT + 0.01);
        assert!(s.is_empty());
    }

    #[test]
    fn alpha_stays_between_zero_and_one() {
        let mut s = Stack::default();
        s.push("NOTE", "x", Tone::Plain, false, 0.0);
        let mut t = 0.0;
        while t < HOLD + EXIT + 1.0 {
            s.update(t);
            for v in s.views(t) {
                assert!((0.0..=1.0).contains(&v.alpha), "alpha {} at {t}", v.alpha);
                assert!(v.slide.is_finite());
            }
            t += 1.0 / 60.0;
        }
    }

    #[test]
    fn at_most_three_are_visible_and_the_newest_stay() {
        let mut s = Stack::default();
        let ids: Vec<u64> = (0..10)
            .map(|i| s.push("NOTE", &format!("n{i}"), Tone::Plain, false, 0.0))
            .collect();
        s.update(0.0);
        assert_eq!(visible_ids(&s), ids[7..].to_vec());
    }

    #[test]
    fn the_oldest_leaves_faster_than_a_natural_exit() {
        let mut s = Stack::default();
        let first = s.push("NOTE", "a", Tone::Plain, false, 0.0);
        s.push("NOTE", "b", Tone::Plain, false, 0.0);
        s.push("NOTE", "c", Tone::Plain, false, 0.0);
        s.push("NOTE", "d", Tone::Plain, false, 0.0);
        let pushed_out = s.toasts.iter().find(|t| t.id == first).unwrap();
        assert_eq!(pushed_out.leave, Some((0.0, EXIT_FAST)));
        const _: () = assert!(EXIT_FAST < EXIT);
    }

    #[test]
    fn slots_are_contiguous_from_the_top_and_the_stack_closes_up() {
        let mut s = Stack::default();
        // The first leaves alone at HOLD (3.0 s). The others are pushed later, so they are still held then.
        let first = s.push("NOTE", "a", Tone::Plain, false, 0.0);
        s.update(0.0);
        s.push("NOTE", "b", Tone::Plain, false, 2.0);
        s.push("NOTE", "c", Tone::Plain, false, 2.5);
        s.update(2.5);
        let slots: Vec<usize> = s
            .toasts
            .iter()
            .filter(|t| !t.leaving())
            .map(|t| t.slot)
            .collect();
        assert_eq!(slots, vec![0, 1, 2]);

        // Step frame by frame past the first one's leave (HOLD + EXIT = 3.3 s). The other two close up to 0 and 1.
        let mut t = 2.5f32;
        while t < 3.6 {
            t += 1.0 / 60.0;
            s.update(t);
        }
        assert!(
            s.toasts.iter().all(|x| x.id != first),
            "the first toast is gone"
        );
        let settled: Vec<(usize, f32)> = s
            .views(t)
            .iter()
            .filter(|v| !v.toast.leaving())
            .map(|v| (v.toast.slot, v.slot))
            .collect();
        assert_eq!(settled.len(), 2);
        for (slot, drawn) in settled {
            assert!(
                (drawn - slot as f32).abs() < 0.01,
                "slot {slot} is drawn at {drawn}"
            );
        }
    }

    #[test]
    fn a_constant_stream_stays_bounded_for_a_minute() {
        // Brute test: pushes at 60 a second, for a minute, one frame at a time. The screen never shows more
        // than MAX_VISIBLE, the stack never holds more than MAX_LIVE, and every number stays finite.
        let mut s = Stack::default();
        let dt = 1.0 / 60.0;
        let mut t = 0.0f32;
        let mut max_live = 0;
        for frame in 0..3600 {
            s.push("NOTE", "stream", Tone::Plain, frame % 5 == 0, t);
            s.update(t);
            max_live = max_live.max(s.live());
            assert!(s.visible() <= MAX_VISIBLE);
            assert!(s.live() <= MAX_LIVE);
            for v in s.views(t) {
                assert!(v.slot.is_finite() && v.alpha.is_finite() && v.slide.is_finite());
            }
            t += dt;
        }
        assert!(max_live <= MAX_LIVE);
    }

    #[test]
    fn a_burst_of_two_hundred_in_one_instant_is_capped() {
        let mut s = Stack::default();
        for i in 0..200 {
            s.push("NOTE", &format!("burst {i}"), Tone::Warn, true, 1.0);
        }
        s.update(1.0);
        assert!(s.visible() <= MAX_VISIBLE);
        assert!(s.live() <= MAX_LIVE);
        assert_eq!(s.views(1.0).len(), s.live());
    }

    #[test]
    fn bursts_and_pauses_clear_out_completely() {
        let mut s = Stack::default();
        let mut t = 0.0f32;
        for burst in 0..20 {
            for _ in 0..(burst % 7 + 1) {
                s.push("NOTE", "x", Tone::Gain, false, t);
            }
            for _ in 0..30 {
                t += 1.0 / 30.0;
                s.update(t);
            }
        }
        // After the last burst, nothing new arrives and everything leaves.
        t += HOLD + EXIT + 1.0;
        s.update(t);
        assert!(s.is_empty());
    }

    #[test]
    fn a_clock_that_goes_back_or_is_not_a_number_changes_nothing_badly() {
        let mut s = Stack::default();
        s.push("NOTE", "a", Tone::Plain, false, 10.0);
        s.update(10.5);
        s.update(f32::NAN);
        s.update(9.0);
        s.push("NOTE", "b", Tone::Plain, false, f32::INFINITY);
        for v in s.views(f32::NAN) {
            assert!(v.slot.is_finite() && v.alpha.is_finite());
        }
        assert!(s.visible() <= MAX_VISIBLE);
    }

    #[test]
    fn ids_are_unique_and_increase() {
        let mut s = Stack::default();
        let a = s.push("NOTE", "a", Tone::Plain, false, 0.0);
        let b = s.push("NOTE", "b", Tone::Plain, false, 0.0);
        assert!(b > a);
    }

    #[test]
    fn the_glide_closes_most_of_the_gap_in_half_a_second() {
        let mut s = Stack::default();
        s.push("NOTE", "a", Tone::Plain, false, 0.0);
        s.push("NOTE", "b", Tone::Plain, false, 0.0);
        // Make slot 1 jump to slot 0 by hand: the top toast leaves.
        s.toasts[0].leave = Some((0.0, EXIT));
        s.update(0.0);
        let start = s.toasts[1].glide;
        let mut t = 0.0;
        for _ in 0..30 {
            t += 1.0 / 60.0;
            s.update(t);
        }
        let now = s.toasts[0].glide;
        assert!(
            now < start * 0.2,
            "start {start}, after half a second {now}"
        );
    }
}
