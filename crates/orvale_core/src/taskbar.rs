//! The Windows taskbar identity of Orvale. The launcher, the game and the Orvale shortcuts all set the same
//! AppUserModelID, so a shortcut pinned to the taskbar (its `.lnk` carries the same ID, see tools/make_shortcut.ps1)
//! groups with the running launcher and game instead of opening a second icon beside it.
//! On other systems every function here does nothing.

/// The ID shared by the launcher, the game and the shortcuts. Changing it breaks existing pins, so keep it fixed.
pub const APP_ID: &str = "Orvale.Orvale";

/// Set the process's AppUserModelID. Call once, first thing in `main`, before any window is created.
#[cfg(windows)]
pub fn set_app_id() {
    use std::os::windows::ffi::OsStrExt;
    extern "system" {
        fn SetCurrentProcessExplicitAppUserModelID(app_id: *const u16) -> i32;
    }
    let wide: Vec<u16> = std::ffi::OsStr::new(APP_ID)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // An HRESULT; a failure only means the taskbar groups by the exe path instead, so it is ignored.
    unsafe {
        SetCurrentProcessExplicitAppUserModelID(wide.as_ptr());
    }
}

/// Nothing to set off Windows.
#[cfg(not(windows))]
pub fn set_app_id() {}
