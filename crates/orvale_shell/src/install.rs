//! The installed copy of Orvale (the Windows, Mac and Linux installers), as opposed to a build from a git checkout.
//!
//! A checkout keeps `saves/`, `cache/` and `captures/` in the folder the game runs from. An installed copy cannot: an
//! update replaces its whole program folder, and a Linux AppImage or a Mac app bundle is read-only. So a packaged build
//! moves into the player's own Orvale folder (`settings::config_dir`) as it starts, and every relative path follows.
//!
//! Packaged builds are made with the `packaged` feature (`tools/installer/build.sh`). Without it nothing here does anything.

/// True in the builds that go into an installer.
pub const PACKAGED: bool = cfg!(feature = "packaged");

/// Set once a program has moved, so the ones it starts stay in the folder it gives them (the carousel's bake runs the
/// game in a scratch folder).
const MOVED: &str = "ORVALE_IN_USER_FOLDER";

/// Work from the player's Orvale folder. Call it first in `main`, before any thread starts or file is opened. Does
/// nothing in a build from a checkout.
pub fn enter_user_folder() {
    if !PACKAGED || std::env::var_os(MOVED).is_some() {
        return;
    }
    let moved = crate::settings::config_dir()
        .ok_or_else(|| std::io::Error::other("no user config folder found"))
        .and_then(|dir| {
            std::fs::create_dir_all(&dir)?;
            std::env::set_current_dir(&dir)
        });
    match moved {
        Ok(()) => std::env::set_var(MOVED, "1"),
        // Playing on would write worlds into the program folder, and the next update would delete them.
        Err(e) => {
            eprintln!("Orvale could not open its save folder: {e}");
            std::process::exit(1);
        }
    }
}
