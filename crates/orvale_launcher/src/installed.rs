//! Updates for an installed copy of Orvale (the `installer` feature), through Velopack: ask the download folder for a
//! newer version, download it, and let Velopack's updater swap the program folder once this window has closed. The
//! player's worlds are in their own folder (`orvale_shell::install`), so a swap never touches them.
//!
//! A build from a checkout compiles the empty versions at the bottom and keeps updating with git and cargo (`process`).

/// Where a player gets Orvale by hand, when the updater cannot do it.
pub const DOWNLOAD_PAGE: &str = "https://freezingshock.github.io/Orvale/#download";

#[cfg(feature = "installer")]
pub use velo::*;

#[cfg(feature = "installer")]
mod velo {
    use crate::process::{stage, Event, INSTALLED_STEPS};
    use orvale_shell::settings;
    use orvale_shell::update::Status;
    use std::path::PathBuf;
    use std::sync::mpsc::{self, Sender};
    use std::sync::Mutex;
    use std::thread;
    use std::time::Duration;
    use velopack::sources::{FileSource, HttpSource};
    use velopack::{UpdateCheck, UpdateInfo, UpdateManager, VelopackApp};

    /// The files of the version players have: one GitHub release with a fixed tag, filled by `.github/workflows/installers.yml`.
    const FEED: &str = "https://github.com/FreezingShock/Orvale/releases/download/players";
    /// Replaces `FEED` (a folder or an address), to try an update before it is published.
    const FEED_VAR: &str = "ORVALE_UPDATE_FEED";
    /// The version last handed to the updater. Finding it still on offer at the next start means it did not install.
    const TRIED: &str = "update_tried.txt";

    /// The download that `install_and_restart` installs.
    static READY: Mutex<Option<UpdateInfo>> = Mutex::new(None);

    /// Answer the calls the installer makes to this program (after an install, before an uninstall), which end the
    /// process, then carry on. A finished download is not installed here: the player presses Update for that.
    pub fn startup() {
        let app = VelopackApp::build().set_auto_apply_on_startup(false);
        #[cfg(windows)]
        let app = app.set_app_user_model_id(orvale_shell::taskbar::APP_ID);
        let mut app = app;
        app.run();
    }

    fn manager() -> Result<UpdateManager, velopack::Error> {
        let feed = std::env::var(FEED_VAR).unwrap_or_else(|_| FEED.into());
        if feed.starts_with("http") {
            UpdateManager::new(HttpSource::new(feed), None, None)
        } else {
            UpdateManager::new(FileSource::new(feed), None, None)
        }
    }

    fn tried_path() -> Option<PathBuf> {
        settings::config_dir().map(|dir| dir.join(TRIED))
    }

    fn look() -> Status {
        let Ok(manager) = manager() else {
            return Status::NoRepo;
        };
        match manager.check_for_updates() {
            Ok(UpdateCheck::UpdateAvailable(found)) => {
                let version = found.TargetFullRelease.Version.clone();
                let tried = tried_path().and_then(|p| std::fs::read_to_string(p).ok());
                if tried.is_some_and(|t| t.trim() == version) {
                    Status::UpdateStuck(version)
                } else {
                    Status::NewVersion(version)
                }
            }
            Ok(_) => {
                if let Some(path) = tried_path() {
                    let _ = std::fs::remove_file(path);
                }
                Status::UpToDate
            }
            Err(e) => Status::Offline(e.to_string()),
        }
    }

    /// Look for a newer version without blocking the window. Gives up after 20 seconds, like the checkout's check.
    pub fn check(tx: Sender<Event>) {
        thread::spawn(move || {
            let (done_tx, done_rx) = mpsc::channel();
            thread::spawn(move || done_tx.send(look()));
            let status = done_rx
                .recv_timeout(Duration::from_secs(20))
                .unwrap_or_else(|_| Status::Offline("no answer in 20 seconds".into()));
            let _ = tx.send(Event::Checked(status));
        });
    }

    /// Download the newer version, reporting progress. Velopack checks the file against the feed's SHA-256.
    pub fn update(tx: Sender<Event>) {
        thread::spawn(move || {
            let _ = tx.send(Event::NeedsRestart);
            let result = download(&tx);
            let _ = tx.send(match result {
                Ok(()) => Event::Updated(true),
                Err(e) => {
                    eprintln!("update: {e}");
                    Event::Failed("The download stopped. Check the internet connection.".into())
                }
            });
        });
    }

    fn download(tx: &Sender<Event>) -> Result<(), String> {
        let text = |e: velopack::Error| e.to_string();
        let manager = manager().map_err(text)?;
        let UpdateCheck::UpdateAvailable(found) = manager.check_for_updates().map_err(text)? else {
            return Err("there is no newer version on offer".into());
        };
        stage(tx, INSTALLED_STEPS[1], 0.02);
        let (percent_tx, percent_rx) = mpsc::channel::<i16>();
        let window = tx.clone();
        let reader = thread::spawn(move || {
            for percent in percent_rx {
                let _ = window.send(Event::Progress(0.02 + 0.96 * f32::from(percent) / 100.0));
            }
        });
        let done = manager.download_updates(&found, Some(percent_tx));
        let _ = reader.join();
        done.map_err(text)?;
        *READY.lock().unwrap_or_else(|e| e.into_inner()) = Some(*found);
        Ok(())
    }

    /// Start Velopack's updater, which waits for this process to end, installs the download and opens Orvale again.
    /// The caller closes the window straight after.
    pub fn install_and_restart() -> Result<(), String> {
        install(true)
    }

    fn install(restart: bool) -> Result<(), String> {
        let ready = READY.lock().unwrap_or_else(|e| e.into_inner()).take();
        let found = ready.ok_or("The download is gone. Press Update again.")?;
        if let Some(path) = tried_path() {
            let _ = std::fs::write(path, &found.TargetFullRelease.Version);
        }
        manager()
            .and_then(|m| {
                m.wait_exit_then_apply_updates(&found, !restart, restart, Vec::<String>::new())
            })
            .map_err(|e| format!("Could not start the update: {e}"))
    }

    /// `--install-check` and `--install-update`: test an installed copy with no window (`tools/installer/test.sh`). Both
    /// write `install_check.txt` in the player's folder, since a Windows program without a console cannot print. The
    /// second also downloads the version on offer and installs it once this process ends. Returns the exit code, or None
    /// for a normal start.
    pub fn command(game: Option<PathBuf>) -> Option<i32> {
        let wants = |name: &str| std::env::args().any(|a| a == name);
        let update = wants("--install-update");
        if !update && !wants("--install-check") {
            return None;
        }
        let version = manager().map_or_else(
            |e| format!("not installed ({e})"),
            |m| m.get_current_version_as_string(),
        );
        let result = if update {
            let (tx, _rx) = mpsc::channel();
            match download(&tx) {
                Ok(()) => install(false),
                Err(e) => Err(e),
            }
        } else {
            Ok(())
        };
        let report = format!(
            "version={version}\nfolder={}\ngame={}\nupdate={:?}\nresult={result:?}\n",
            std::env::current_dir().unwrap_or_default().display(),
            game.is_some_and(|g| g.is_file()),
            if update { None } else { Some(look()) },
        );
        let _ = std::fs::write("install_check.txt", &report);
        print!("{report}");
        Some(i32::from(result.is_err()))
    }
}

#[cfg(not(feature = "installer"))]
pub fn startup() {}

#[cfg(not(feature = "installer"))]
pub fn check(_: std::sync::mpsc::Sender<crate::process::Event>) {}

#[cfg(not(feature = "installer"))]
pub fn update(_: std::sync::mpsc::Sender<crate::process::Event>) {}

#[cfg(not(feature = "installer"))]
pub fn install_and_restart() -> Result<(), String> {
    Err("Only an installed copy updates this way.".into())
}

#[cfg(not(feature = "installer"))]
pub fn command(_: Option<std::path::PathBuf>) -> Option<i32> {
    None
}
