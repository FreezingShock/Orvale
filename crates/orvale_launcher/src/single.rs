//! One launcher at a time. The first launcher holds an exclusive lock on `launcher.lock` in the config folder. The
//! lock belongs to the operating system, so it ends with the process, even after a crash, and no stale-lock check
//! is needed. A second launcher asks the first to show itself by writing `launcher.raise`; the first one watches for
//! that file, removes it, and brings its window forward.
//!
//! A relaunch after an update (`process::relaunch` sets `ORVALE_RELAUNCH`) can start while the old launcher is still
//! closing. Such a launcher waits up to `RELAUNCH_WAIT` for the lock instead of giving up.

use orvale::settings;
use std::fs::{File, OpenOptions, TryLockError};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const LOCK: &str = "launcher.lock";
const RAISE: &str = "launcher.raise";
/// How long a relaunch waits for the previous launcher to let go of the lock.
const RELAUNCH_WAIT: Duration = Duration::from_secs(10);
/// How often the running launcher checks for a raise request.
const POLL: Duration = Duration::from_millis(250);

/// What this process may do: run as the one launcher (holding the lock, if the lock could be made), or give way.
pub enum Claim {
    /// The lock is ours. The file must stay alive for as long as the launcher runs. `None` when there is no config
    /// folder to lock in, in which case the launcher runs without the check.
    Owner(Option<File>),
    /// Another launcher is running.
    Taken,
}

fn lock_path() -> Option<PathBuf> {
    settings::config_dir().map(|dir| dir.join(LOCK))
}

/// Open the lock file, creating the config folder if needed. None if there is no config folder or it cannot be opened.
fn open_lock() -> Option<File> {
    let path = lock_path()?;
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&path)
        .ok()
}

/// Take the lock back once, without waiting. Used when a restart that released it failed to start.
pub fn reclaim() -> Option<File> {
    let file = open_lock()?;
    file.try_lock().ok().map(|()| file)
}

/// Take the lock, or report that another launcher has it.
pub fn claim() -> Claim {
    if lock_path().is_none() {
        return Claim::Owner(None);
    }
    let Some(file) = open_lock() else {
        return Claim::Owner(None);
    };
    let relaunch = std::env::var_os("ORVALE_RELAUNCH").is_some();
    let started = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Claim::Owner(Some(file)),
            Err(TryLockError::WouldBlock) => {
                if !relaunch || started.elapsed() >= RELAUNCH_WAIT {
                    return Claim::Taken;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            // The lock cannot be made on this system: run without it rather than refuse to start.
            Err(TryLockError::Error(_)) => return Claim::Owner(None),
        }
    }
}

/// Ask the running launcher to show its window.
pub fn ask_to_raise() {
    if let Some(dir) = settings::config_dir() {
        let _ = std::fs::write(dir.join(RAISE), b"raise");
    }
}

/// Watch for raise requests on a thread of its own, so it still works while the window is minimised. egui's context
/// can send viewport commands from any thread.
pub fn watch(ctx: eframe::egui::Context) {
    let Some(dir) = settings::config_dir() else {
        return;
    };
    let request = dir.join(RAISE);
    std::thread::spawn(move || loop {
        if request.exists() && std::fs::remove_file(&request).is_ok() {
            use eframe::egui::ViewportCommand;
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            ctx.request_repaint();
        }
        std::thread::sleep(POLL);
    });
}
