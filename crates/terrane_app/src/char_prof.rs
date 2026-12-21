//! Splits the `character` frame span into its parts (`TERRANE_CHAR_PROFILE=1`, off by default; costs one `Instant` read per
//! part when on, one branch when off). Every 2 seconds it prints the mean and worst milliseconds of each part to stderr:
//! `char_prof creatures 0.31/1.20 drops 0.44/2.10 ...`. For a profile of what the span is spent on, before deciding
//! what to optimise.
use std::cell::RefCell;
use std::time::Instant;

fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_CHAR_PROFILE").is_ok_and(|v| v == "1"))
}

#[derive(Default)]
struct State {
    last: Option<Instant>,
    parts: Vec<(&'static str, f64, f64, u32)>,
    printed: Option<Instant>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// Starts a frame's laps.
pub fn begin() {
    if on() {
        STATE.with(|s| s.borrow_mut().last = Some(Instant::now()));
    }
}

/// Charges the time since the last lap (or `begin`) to `name`.
pub fn lap(name: &'static str) {
    if !on() {
        return;
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let now = Instant::now();
        let Some(last) = s.last.replace(now) else {
            return;
        };
        let ms = (now - last).as_secs_f64() * 1e3;
        match s.parts.iter_mut().find(|p| p.0 == name) {
            Some(p) => {
                p.1 += ms;
                p.2 = p.2.max(ms);
                p.3 += 1;
            }
            None => s.parts.push((name, ms, ms, 1)),
        }
    });
}

/// Prints and clears the totals when 2 seconds have passed.
pub fn report() {
    if !on() {
        return;
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let now = Instant::now();
        let since = *s.printed.get_or_insert(now);
        if (now - since).as_secs_f32() < 2.0 {
            return;
        }
        s.printed = Some(now);
        let line: Vec<String> = s
            .parts
            .iter()
            .map(|(n, sum, max, k)| format!("{n} {:.2}/{:.2}", sum / f64::from(*k), max))
            .collect();
        eprintln!("char_prof (mean/worst ms) {}", line.join(" "));
        s.parts.clear();
    });
}
