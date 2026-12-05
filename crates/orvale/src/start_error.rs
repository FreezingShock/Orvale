//! The reason the game last stopped with an error, written to a file so the launcher can show it.
//!
//! A GUI build of the game hides its panic text, so the game's panic hook writes the reason to `last_error.txt` in
//! the settings folder before the panic goes on. A normal quit removes the file, so only a crash that ended the game
//! is left. The launcher reads the file once: when the game has closed with a non-zero exit code, or on its next
//! start. It shows the reason, then deletes the file.
use std::{
    fs, panic,
    path::{Path, PathBuf},
};

/// The file's name, in the settings folder (`settings::config_dir`).
pub const FILE_NAME: &str = "last_error.txt";

/// Where the file is kept, or None when the platform has no settings folder.
pub fn path() -> Option<PathBuf> {
    crate::settings::config_dir().map(|dir| dir.join(FILE_NAME))
}

/// Write the reason and the place it happened to `file`, creating its folder. False when the write fails.
pub fn write_to(file: &Path, reason: &str, place: &str) -> bool {
    if let Some(dir) = file.parent() {
        let _ = fs::create_dir_all(dir);
    }
    fs::write(file, format!("{reason}\n\nWhere: {place}\n")).is_ok()
}

/// Read the reason in `file` and delete the file. None when there is no file, or it is empty.
pub fn take_from(file: &Path) -> Option<String> {
    let text = fs::read_to_string(file).ok();
    let _ = fs::remove_file(file);
    let text = text?.trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// Delete the file, after a normal quit. A missing file is fine.
pub fn clear() {
    if let Some(file) = path() {
        let _ = fs::remove_file(file);
    }
}

/// Install the panic hook that records every panic, on any thread, and then runs the hook that was there before, so
/// the console still shows the panic. A panic the engine catches still writes the file; it is removed on a normal quit.
pub fn install_panic_hook() {
    let Some(file) = path() else {
        return;
    };
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let reason = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Orvale stopped unexpectedly.".to_string()
        };
        let place = info.location().map_or_else(
            || "unknown".to_string(),
            |l| format!("{}:{}", l.file(), l.line()),
        );
        write_to(&file, &reason, &place);
        previous(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("orvale_start_error_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir.join(FILE_NAME)
    }

    #[test]
    fn a_written_reason_is_read_once_and_then_removed() {
        let file = scratch("once");
        assert!(write_to(
            &file,
            "No graphics adapter found.",
            "render/setup.rs:17"
        ));
        let text = take_from(&file).expect("the reason is read");
        assert!(text.starts_with("No graphics adapter found."));
        assert!(text.contains("Where: render/setup.rs:17"));
        assert!(!file.exists(), "reading the reason removes the file");
        assert_eq!(take_from(&file), None, "a second read finds nothing");
    }

    #[test]
    fn a_panic_on_another_thread_is_recorded_in_the_settings_folder() {
        let dir = scratch("hook").parent().unwrap().to_path_buf();
        // Set before the hook is installed, so the hook writes into this folder.
        // The settings folder is read from XDG_CONFIG_HOME on Linux, so the test writes into its own folder.
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        install_panic_hook();
        let _ = std::thread::spawn(|| panic!("the test panic")).join();
        let file = path().expect("a settings folder");
        assert!(
            file.starts_with(&dir),
            "the file is in the test folder: {file:?}"
        );
        let text = take_from(&file).expect("the panic is recorded");
        assert!(text.starts_with("the test panic"), "recorded: {text}");
        assert!(
            text.contains("start_error.rs"),
            "the place is recorded: {text}"
        );
    }

    #[test]
    fn an_empty_file_gives_no_reason() {
        let file = scratch("empty");
        fs::write(&file, "  \n").unwrap();
        assert_eq!(take_from(&file), None);
        assert!(!file.exists());
    }
}
