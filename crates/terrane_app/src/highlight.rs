//! Highlighted props: which library prop ids draw with the outline-and-glint look, and in what colour.
//!
//! Anything (a quest, a capture, a command) calls `set` with a list of `(prop id, rgba)`; the renderer picks the new
//! list up on its next frame (`take`) and hands it to `terrane_props::PropLayer::set_highlights`. The list is kept as is
//! until the next `set`, so a highlight costs nothing on the CPU while it stays the same. `clear` turns it off.
//!
//! The look's parts follow the enchant look's Options (outline, glint; `hud::model::shine_parts`).
//! `TERRANE_HIGHLIGHT=off` turns the passes off whatever is set (an A/B switch for benches).
use std::sync::Mutex;

static PENDING: Mutex<Option<Vec<(u32, [u8; 4])>>> = Mutex::new(None);
/// Counts every `set`, so a caller that keeps a highlight on (a quest's) can tell someone else replaced the list.
static EPOCH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// How many times `set` has been called.
pub fn epoch() -> u64 {
    EPOCH.load(std::sync::atomic::Ordering::Relaxed)
}

/// Highlights these prop ids in these colours (rgb, and the strongest alpha), replacing what was highlighted.
pub fn set(list: Vec<(u32, [u8; 4])>) {
    EPOCH.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(list);
}

/// Turns every highlight off.
pub fn clear() {
    set(Vec::new());
}

/// The list set since the last call, if any (the renderer calls this once a frame).
pub(crate) fn take() -> Option<Vec<(u32, [u8; 4])>> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// Whether the highlight passes may draw (`TERRANE_HIGHLIGHT=off` or `0` turns them off).
pub(crate) fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        !matches!(
            std::env::var("TERRANE_HIGHLIGHT").as_deref(),
            Ok("off") | Ok("0")
        )
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_set_list_is_taken_once() {
        super::set(vec![(4, [1, 2, 3, 255])]);
        assert_eq!(super::take(), Some(vec![(4, [1, 2, 3, 255])]));
        assert_eq!(super::take(), None);
    }
}
