//! One launcher at a time. The first launcher holds an exclusive lock on `launcher.lock` in the config folder. The
//! lock belongs to the operating system, so it ends with the process, even after a crash, and no stale-lock check
//! is needed. A second launcher asks the first to show itself by writing `launcher.raise`; the first one watches for
//! that file, removes it, and brings its window forward.
//!
//! An update restarts the launcher as a hand-over. The old window keeps the lock through the whole rebuild, so a
//! launch during the rebuild only brings its "Updating" window forward. The restart script (`process::relaunch`, which
//! sets `ORVALE_RELAUNCH`) rebuilds Orvale and opens the new launcher. Before the new launcher takes the lock, it writes
//! `launcher.ready`. The old window sees that marker, lets go of the lock and closes, and the new launcher takes the
//! lock at once. A relaunch waits up to `RELAUNCH_WAIT` for the lock, in case the old window is slow to let go.

use orvale_shell::settings;
use std::fs::{File, OpenOptions, TryLockError};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const LOCK: &str = "launcher.lock";
const RAISE: &str = "launcher.raise";
const READY: &str = "launcher.ready";
/// How long a relaunch waits for the previous launcher to let go of the lock.
const RELAUNCH_WAIT: Duration = Duration::from_secs(10);
/// How often the running launcher checks for a raise request.
const POLL: Duration = Duration::from_millis(250);

/// Whether this process holds the lock right now. The raise watcher acts only while it does, so a window that has
/// let go of the lock does not take a raise request meant for the new launcher.
static HOLDING: AtomicBool = AtomicBool::new(false);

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

/// Let go of the lock, so a restarted launcher can take it. The window that held it stops answering raise requests.
pub fn release(lock: Option<File>) {
    HOLDING.store(false, Ordering::SeqCst);
    drop(lock);
}

/// Take the lock, or report that another launcher has it. A relaunch first says it is ready, so the window it
/// restarts from can let go, and then waits up to `RELAUNCH_WAIT` for the lock.
pub fn claim() -> Claim {
    if lock_path().is_none() {
        return Claim::Owner(None);
    }
    let relaunch = std::env::var_os("ORVALE_RELAUNCH").is_some();
    if relaunch {
        mark_ready();
    }
    let Some(file) = open_lock() else {
        return Claim::Owner(None);
    };
    let started = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => {
                HOLDING.store(true, Ordering::SeqCst);
                return Claim::Owner(Some(file));
            }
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

/// Say that a relaunched launcher is waiting for the lock. The window that started the restart lets go on seeing it.
pub fn mark_ready() {
    if let Some(dir) = settings::config_dir() {
        let _ = std::fs::write(dir.join(READY), b"ready");
    }
}

/// Remove the "ready" marker before a restart, so one left by an earlier restart cannot release the lock early.
pub fn clear_ready() {
    if let Some(path) = settings::config_dir().map(|dir| dir.join(READY)) {
        let _ = std::fs::remove_file(path);
    }
}

/// Whether a relaunched launcher has said it is ready since the last `clear_ready`.
pub fn is_ready() -> bool {
    settings::config_dir().is_some_and(|dir| dir.join(READY).exists())
}

/// Watch for raise requests on a thread of its own, so it still works while the window is minimised. egui's context
/// can send viewport commands from any thread.
pub fn watch(ctx: eframe::egui::Context) {
    let Some(dir) = settings::config_dir() else {
        return;
    };
    let request = dir.join(RAISE);
    std::thread::spawn(move || loop {
        if HOLDING.load(Ordering::SeqCst)
            && request.exists()
            && std::fs::remove_file(&request).is_ok()
        {
            use eframe::egui::ViewportCommand;
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            ctx.request_repaint();
        }
        std::thread::sleep(POLL);
    });
}
