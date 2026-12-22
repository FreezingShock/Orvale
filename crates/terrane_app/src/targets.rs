//! Named places on the screen for scripts (`TERRANE_INPUT`): a control notes its rect under a name each time it is
//! drawn, and `tap <name>` or `hover <name>` finds it there, whatever the window's size or the layout around it.
//! Nothing is noted unless a script runs, so a played game pays one flag read per control.
use egui::{Context, Id, Pos2, Rect};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static ON: AtomicBool = AtomicBool::new(false);

/// The rects noted so far, each with the UI pass that drew it.
type Noted = HashMap<String, (Rect, u64)>;

/// Start noting. Called when a script starts.
pub fn enable() {
    ON.store(true, Relaxed);
}

/// A label as a target's name: lower case, with a dash for anything that is not a letter or a digit.
pub fn slug(label: &str) -> String {
    let dashed: String = label
        .chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    dashed.trim_matches('-').to_string()
}

/// Note that the control called `name()` is drawn at `rect`, in points.
pub fn note(ctx: &Context, rect: Rect, name: impl FnOnce() -> String) {
    if !ON.load(Relaxed) {
        return;
    }
    let pass = ctx.cumulative_pass_nr();
    let name = name();
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Noted>(Id::unique("script_targets"))
            .insert(name, (rect, pass));
    });
}

/// The middle of the control called `name`, in points, if the last pass drew it.
pub fn find(ctx: &Context, name: &str) -> Option<Pos2> {
    let pass = ctx.cumulative_pass_nr();
    let (rect, seen) = ctx.data(|d| {
        d.get_temp::<Noted>(Id::unique("script_targets"))
            .and_then(|n| n.get(name).copied())
    })?;
    (seen + 1 >= pass && rect.is_positive()).then(|| rect.center())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_is_found_while_it_is_drawn() {
        enable();
        let ctx = Context::default();
        let r = Rect::from_min_size(Pos2::new(10.0, 20.0), egui::vec2(30.0, 40.0));
        let _ = ctx.run_ui(Default::default(), |ui| {
            note(ui.ctx(), r, || slug("Back to Title"));
        });
        assert_eq!(find(&ctx, "back-to-title"), Some(r.center()));
        for _ in 0..3 {
            let _ = ctx.run_ui(Default::default(), |_| {});
        }
        assert_eq!(find(&ctx, "back-to-title"), None);
    }
}
