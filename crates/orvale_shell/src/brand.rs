//! The brand title as pictures: the name with the sword through its O, made by `brand/logo/build_logo.py`.
//! The game and the launcher decode these and draw them; see `brand/STYLE.md`.

/// The title at 1200 px wide, for the title screen and the loading splash.
pub const TITLE_PNG: &[u8] = include_bytes!("../assets/brand/title.png");
/// The same at 400 px wide, for header rows such as the pause menu and the launcher's top strip.
pub const TITLE_SMALL_PNG: &[u8] = include_bytes!("../assets/brand/title-small.png");
