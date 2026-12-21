//! Toasts: short notices that show for a few seconds and then leave, such as an announcement, a level-up or
//! a game mode change. This file holds the rules: how many show at once, when each one enters, holds and
//! leaves, how the stack closes up when one goes, how a repeat merges into the one showing, and how the stack
//! waits while something covers it. No window and no dependencies; the app draws what `Stack::views` returns,
//! and the tests here run the stack through streams and bursts.
//!
//! Times are seconds on the app's clock. The stack never trusts the clock: a time that goes back or is not
//! a number counts as no time passing. Heights and offsets are in the app's own units (points).

use std::collections::VecDeque;

/// Toasts on screen at once that are not leaving. A newer one pushes the oldest out.
pub const MAX_VISIBLE: usize = 3;
/// Toasts alive at once, leaving ones included. Past this, the ones already fading are dropped.
pub const MAX_LIVE: usize = 6;
/// Seconds a toast takes to enter.
pub const ENTER: f32 = 0.38;
/// Seconds a small toast stays fully shown before it leaves on its own.
pub const HOLD: f32 = 3.0;
/// The longest a toast with a lot to read is held.
pub const HOLD_MAX: f32 = 8.0;
/// Seconds a toast takes to leave on its own.
pub const EXIT: f32 = 0.34;
/// Seconds the oldest takes to leave when a newer toast pushes it out.
pub const EXIT_FAST: f32 = 0.16;
/// How quickly the stack closes up after a toast leaves: the share of the gap closed per second, exponential.
pub const GLIDE: f32 = 14.0;
/// Space between two toasts.
pub const GAP: f32 = 8.0;

/// A small figure in a toast: an icon code the app knows how to draw, its colour, and a short text such as an
/// amount, in its own colour.
#[derive(Clone, Debug, PartialEq)]
pub struct Chip {
    pub icon: String,
    pub icon_rgb: [u8; 3],
    pub text: String,
    pub text_rgb: [u8; 3],
}

/// What the caller asks to show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    /// The label above the title, in capitals, such as `LEVEL UP`.
    pub tag: String,
    /// The title.
    pub text: String,
    /// Further lines under the title, already wrapped. Empty for a small toast.
    pub body: Vec<String>,
    /// The icon code of the toast's mark, known to the app.
    pub icon: String,
    /// The toast's colour.
    pub accent: [u8; 3],
    /// Figures drawn under the text, such as stat changes.
    pub chips: Vec<Chip>,
    /// How tall the app draws it.
    pub height: f32,
}

/// One toast in the stack.
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    /// Unique for the life of the stack.
    pub id: u64,
    pub card: Card,
    /// How many times the same card has been asked for while it showed.
    pub count: u32,
    born: f32,
    /// When the hold began: `born`, or the latest repeat.
    since: f32,
    /// How long it holds.
    hold: f32,
    /// When leaving began and how long it takes. None while the toast is still on screen.
    leave: Option<(f32, f32)>,
    /// Where the toast belongs, measured down from the top of the stack. Leaving toasts keep their last place
    /// while they fade, so the others close up around them.
    top: f32,
    /// Where it is drawn now, gliding towards `top`.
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
    /// Where the toast is drawn, down from the top of the stack.
    pub y: f32,
    /// Progress of the entrance, 0 to 1.
    pub enter: f32,
    /// Progress of the exit, 0 (still here) to 1 (gone).
    pub exit: f32,
    /// The share of the hold still left, 1 down to 0.
    pub left: f32,
    /// Seconds since the toast first showed.
    pub age: f32,
    /// Seconds since the latest repeat (or since it first showed).
    pub since: f32,
}

/// How long a card is held: longer when there is more to read.
pub fn hold_for(card: &Card) -> f32 {
    let chips = if card.chips.is_empty() { 0.0 } else { 0.8 };
    (HOLD + card.body.len() as f32 * 1.1 + chips).min(HOLD_MAX)
}

/// The stack: every toast alive, oldest first.
#[derive(Clone, Debug, Default)]
pub struct Stack {
    toasts: VecDeque<Toast>,
    next_id: u64,
    last: Option<f32>,
}

impl Stack {
    /// Show a toast. It enters at once, and the oldest visible one leaves fast if there are too many. The same
    /// card as one still showing does not enter again: that one counts it and holds afresh.
    pub fn push(&mut self, card: Card, now: f32) -> u64 {
        let now = finite_or(now, self.last.unwrap_or(0.0));
        let repeat = self.toasts.iter_mut().find(|t| {
            t.leave.is_none()
                && t.card.tag == card.tag
                && t.card.text == card.text
                && t.card.body == card.body
                && t.card.chips == card.chips
        });
        if let Some(t) = repeat {
            t.count = t.count.saturating_add(1);
            t.since = now;
            let id = t.id;
            self.update(now);
            return id;
        }
        self.next_id += 1;
        let id = self.next_id;
        let top = self.bottom();
        let hold = hold_for(&card);
        self.toasts.push_back(Toast {
            id,
            card,
            count: 1,
            born: now,
            since: now,
            hold,
            leave: None,
            top,
            glide: top,
        });
        self.update(now);
        id
    }

    /// Where the next toast would go: under every toast that is not leaving.
    fn bottom(&self) -> f32 {
        self.toasts
            .iter()
            .filter(|t| t.leave.is_none())
            .map(|t| t.card.height + GAP)
            .sum()
    }

    /// Something covers the toasts: time stands still for them, so nothing is missed. Call this instead of
    /// `update` on those frames.
    pub fn wait(&mut self, now: f32) {
        let now = finite_or(now, self.last.unwrap_or(0.0));
        let dt = match self.last {
            Some(last) if now > last => now - last,
            _ => 0.0,
        };
        self.last = Some(now);
        for t in self.toasts.iter_mut() {
            t.born += dt;
            t.since += dt;
            if let Some((start, _)) = t.leave.as_mut() {
                *start += dt;
            }
        }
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
            if t.leave.is_none() && now - t.since >= t.hold {
                t.leave = Some((t.since + t.hold, EXIT));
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
        // Places: the visible toasts, oldest at the top.
        let mut top = 0.0;
        for t in self.toasts.iter_mut() {
            if t.leave.is_none() {
                t.top = top;
                top += t.card.height + GAP;
            }
        }
        // Glide every toast toward its place. The share closed is exponential, so it is smooth at any frame rate.
        let k = 1.0 - (-GLIDE * dt).exp();
        for t in self.toasts.iter_mut() {
            t.glide += (t.top - t.glide) * k;
        }
    }

    /// The toasts to draw at `now`, oldest first.
    pub fn views(&self, now: f32) -> Vec<View<'_>> {
        let now = finite_or(now, self.last.unwrap_or(0.0));
        self.toasts
            .iter()
            .map(|t| {
                let exit = match t.leave {
                    Some((start, len)) => ((now - start) / len).clamp(0.0, 1.0),
                    None => 0.0,
                };
                View {
                    toast: t,
                    y: t.glide,
                    enter: ((now - t.born) / ENTER).clamp(0.0, 1.0),
                    exit,
                    left: (1.0 - (now - t.since) / t.hold).clamp(0.0, 1.0),
                    age: (now - t.born).max(0.0),
                    since: (now - t.since).max(0.0),
                }
            })
            .collect()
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

    fn card(text: &str) -> Card {
        Card {
            tag: "NOTE".into(),
            text: text.into(),
            height: 60.0,
            ..Card::default()
        }
    }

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
        s.push(card("Level 4"), 0.0);
        assert_eq!(s.views(0.0)[0].enter, 0.0);
        assert!(s.views(ENTER / 2.0)[0].enter > 0.0);
        assert_eq!(s.views(HOLD / 2.0)[0].exit, 0.0);
        // Leaves at HOLD, is gone once EXIT has passed.
        s.update(HOLD + 0.01);
        assert!(s.views(HOLD + 0.01)[0].toast.leaving());
        s.update(HOLD + EXIT + 0.01);
        assert!(s.is_empty());
    }

    #[test]
    fn progress_stays_between_zero_and_one() {
        let mut s = Stack::default();
        s.push(card("x"), 0.0);
        let mut t = 0.0;
        while t < HOLD + EXIT + 1.0 {
            s.update(t);
            for v in s.views(t) {
                for p in [v.enter, v.exit, v.left] {
                    assert!((0.0..=1.0).contains(&p), "progress {p} at {t}");
                }
                assert!(v.y.is_finite());
            }
            t += 1.0 / 60.0;
        }
    }

    #[test]
    fn at_most_three_are_visible_and_the_newest_stay() {
        let mut s = Stack::default();
        let ids: Vec<u64> = (0..10)
            .map(|i| s.push(card(&format!("n{i}")), 0.0))
            .collect();
        s.update(0.0);
        assert_eq!(visible_ids(&s), ids[7..].to_vec());
    }

    #[test]
    fn the_oldest_leaves_faster_than_a_natural_exit() {
        let mut s = Stack::default();
        let first = s.push(card("a"), 0.0);
        s.push(card("b"), 0.0);
        s.push(card("c"), 0.0);
        s.push(card("d"), 0.0);
        let pushed_out = s.toasts.iter().find(|t| t.id == first).unwrap();
        assert_eq!(pushed_out.leave, Some((0.0, EXIT_FAST)));
        const _: () = assert!(EXIT_FAST < EXIT);
    }

    #[test]
    fn the_stack_has_no_holes_and_closes_up_by_height() {
        let mut s = Stack::default();
        let first = s.push(card("a"), 0.0);
        s.update(0.0);
        let mut tall = card("b");
        tall.height = 120.0;
        s.push(tall, 2.0);
        s.push(card("c"), 2.5);
        let tops: Vec<f32> = s.toasts.iter().map(|t| t.top).collect();
        assert_eq!(tops, vec![0.0, 68.0, 196.0]);
        let mut t = 2.5f32;
        while t < 4.2 {
            t += 1.0 / 60.0;
            s.update(t);
        }
        assert!(s.toasts.iter().all(|x| x.id != first));
        let drawn: Vec<f32> = s.views(t).iter().map(|v| v.y).collect();
        assert!(drawn[0].abs() < 0.5 && (drawn[1] - 128.0).abs() < 0.5);
    }

    #[test]
    fn a_repeat_counts_and_holds_afresh() {
        let mut s = Stack::default();
        let a = s.push(card("No arrows"), 0.0);
        let b = s.push(card("No arrows"), 2.0);
        assert_eq!(a, b);
        assert_eq!(s.live(), 1);
        assert_eq!(s.toasts[0].count, 2);
        s.update(HOLD + 1.0);
        assert!(!s.toasts[0].leaving());
    }

    #[test]
    fn a_covered_stack_waits() {
        let mut s = Stack::default();
        s.push(card("World not saved"), 0.0);
        s.update(1.0);
        for i in 1..=60 {
            s.wait(1.0 + i as f32);
        }
        s.update(61.1);
        assert!(!s.toasts[0].leaving());
        assert!((s.views(61.1)[0].age - 1.1).abs() < 0.01);
    }

    #[test]
    fn more_to_read_holds_longer_up_to_a_cap() {
        let mut c = card("x");
        assert_eq!(hold_for(&c), HOLD);
        c.body = vec!["one".into(); 2];
        assert!(hold_for(&c) > HOLD);
        c.body = vec!["one".into(); 40];
        assert_eq!(hold_for(&c), HOLD_MAX);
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
            s.push(card(&format!("stream {frame}")), t);
            s.update(t);
            max_live = max_live.max(s.live());
            assert!(s.visible() <= MAX_VISIBLE);
            assert!(s.live() <= MAX_LIVE);
            for v in s.views(t) {
                assert!(v.y.is_finite() && v.enter.is_finite() && v.exit.is_finite());
            }
            t += dt;
        }
        assert!(max_live <= MAX_LIVE);
    }

    #[test]
    fn a_burst_of_two_hundred_in_one_instant_is_capped() {
        let mut s = Stack::default();
        for i in 0..200 {
            s.push(card(&format!("burst {i}")), 1.0);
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
                s.push(card("x"), t);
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
        s.push(card("a"), 10.0);
        s.update(10.5);
        s.update(f32::NAN);
        s.update(9.0);
        s.push(card("b"), f32::INFINITY);
        for v in s.views(f32::NAN) {
            assert!(v.y.is_finite() && v.enter.is_finite());
        }
        assert!(s.visible() <= MAX_VISIBLE);
    }

    #[test]
    fn ids_are_unique_and_increase() {
        let mut s = Stack::default();
        let a = s.push(card("a"), 0.0);
        let b = s.push(card("b"), 0.0);
        assert!(b > a);
    }

    #[test]
    fn the_glide_closes_most_of_the_gap_in_half_a_second() {
        let mut s = Stack::default();
        s.push(card("a"), 0.0);
        s.push(card("b"), 0.0);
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
