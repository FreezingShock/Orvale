//! The numeral style tooltips use (Roman or Arabic), a setting the settings file applies on load. It lives here so
//! `settings` needs no game code; `orvale_core::gameplay::enchant` re-exports it.
use std::sync::atomic::{AtomicBool, Ordering};

static ROMAN: AtomicBool = AtomicBool::new(true);

/// Sets the numeral style the tooltips use.
pub fn set_roman(on: bool) {
    ROMAN.store(on, Ordering::Relaxed);
}

/// Whether tooltips use Roman numerals.
pub fn roman_numerals() -> bool {
    ROMAN.load(Ordering::Relaxed)
}
