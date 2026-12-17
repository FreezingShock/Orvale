//! Running git, cargo and the helper scripts from the launcher, without ever showing a console window.
//! The launcher is a windows-subsystem program, so any console child it starts would get a window of its
//! own unless it is told not to. Every child goes through `quiet`.
use orvale_shell::history::{self, Commit};
use orvale_shell::patch_notes;
use orvale_shell::update::{self, Status};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, Instant};

/// Stop a console child from opening its own window (Windows only; a no-op elsewhere).
pub fn quiet(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Messages from background work to the window.
pub enum Event {
    /// The check against origin/main finished.
    Checked(Status),
    /// The update feed: recent commits on origin/main, newest first.
    History(Vec<Commit>),
    /// Player notes from the PR bodies of the same commits (`orvale_shell::patch_notes`).
    Notes(orvale_shell::patch_notes::Notes),
    /// A new stage started, with the overall progress (0 to 1) at its start.
    Stage { label: &'static str, progress: f32 },
    /// One line of output from git or cargo, shown under the bar.
    Line(String),
    /// Progress estimate inside the current stage.
    Progress(f32),
    /// The update finished and the game is built.
    /// `true` when the launcher's own code changed, so the window must restart; `false` for a game-only update.
    Updated(bool),
    /// The pull showed the launcher's own code changed, so the restart step joins the list. Game-only updates never send it.
    NeedsRestart,
    /// The update stopped; the message says where.
    Failed(String),
    /// A panorama bake finished: the new set's folder, or why it failed (the last good set stays).
    Panoramas(Result<std::path::PathBuf, String>),
}

/// Check origin/main without blocking the window, and refresh the update feed. Gives up after 20 seconds, so
/// an offline PC still starts; the feed then comes from the cache the window loaded at start.
pub fn check(root: PathBuf, tx: Sender<Event>) {
    thread::spawn(move || {
        let (done_tx, done_rx) = mpsc::channel();
        let worker_root = root.clone();
        thread::spawn(move || {
            let _ = done_tx.send(fetch_and_count(&worker_root));
        });
        match done_rx.recv_timeout(Duration::from_secs(20)) {
            Ok((status, log, bodies)) => {
                if let Some(text) = log {
                    let _ = history::save_cache(&text);
                    let _ = tx.send(Event::History(history::parse_log(&text)));
                }
                if let Some(text) = bodies {
                    let tsv = patch_notes::tsv_from_log(&text);
                    let _ = patch_notes::save_cache(&tsv);
                    let _ = tx.send(Event::Notes(patch_notes::parse_tsv(&tsv)));
                }
                let _ = tx.send(Event::Checked(status));
            }
            Err(_) => {
                let _ = tx.send(Event::Checked(Status::Offline(
                    "origin did not answer in 20 seconds".into(),
                )));
            }
        }
    });
}

/// The status against origin/main, and the `git log` text when origin was reached.
fn fetch_and_count(root: &Path) -> (Status, Option<String>, Option<String>) {
    // An explicit refspec writes refs/remotes/origin/main even in a single-branch clone, where a bare `fetch origin main`
    // updates only FETCH_HEAD and origin/main is missing or stale (the badge then read "Up to date" 86 commits behind).
    let main = "+refs/heads/main:refs/remotes/origin/main";
    if let Err(e) = git(root, &["fetch", "--quiet", "--tags", "origin", main]) {
        return (Status::Offline(first_line(&e)), None, None);
    }
    let log = git(
        root,
        &[
            "log",
            "origin/main",
            "-n",
            "200",
            history::LOG_FORMAT,
            "--no-merges",
            "--date=format:%Y-%m-%d %H:%M",
        ],
    )
    .ok();
    // The PR bodies of the same commits, for the author's own player notes.
    let bodies = git(
        root,
        &[
            "log",
            "origin/main",
            "-n",
            "200",
            patch_notes::BODY_FORMAT,
            "--no-merges",
        ],
    )
    .ok();
    let status = match git(root, &["rev-list", "--count", "HEAD..origin/main"]) {
        Ok(out) => update::status_from_count(&out),
        Err(e) => Status::Offline(first_line(&e)),
    };
    // Up to date with origin, but the last build of this commit failed: the game on disk is older, so lock Play.
    let status = match (status, git(root, &["rev-parse", "HEAD"])) {
        (Status::UpToDate, Ok(head)) => {
            let built = read_target(root, update::BUILT_HEAD_FILE);
            let failed = read_target(root, update::FAILED_HEAD_FILE);
            if update::build_failed_for(built.as_deref(), failed.as_deref(), &head) {
                Status::NeedsBuild
            } else {
                Status::UpToDate
            }
        }
        (other, _) => other,
    };
    (status, log, bodies)
}

/// The usual install folders for cargo and Homebrew tools. A Mac started from Finder gets a bare PATH without these.
#[cfg(not(windows))]
fn install_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(cargo_home) = std::env::var_os("CARGO_HOME") {
        dirs.push(PathBuf::from(cargo_home).join("bin"));
    }
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(PathBuf::from(home).join(".cargo").join("bin"));
    }
    dirs.push(PathBuf::from("/opt/homebrew/bin"));
    dirs.push(PathBuf::from("/usr/local/bin"));
    dirs
}

/// The launcher's PATH followed by the install folders, for a child process.
#[cfg(not(windows))]
fn search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    dirs.extend(install_dirs());
    dirs
}

/// The program to run for `name`: its full path when it is on PATH or in an install folder, so cargo is found when
/// the launcher was started from Finder. Windows uses the bare name, as it always has. When it is nowhere to be
/// found, the error lists the folders that were searched, so the player can see what the launcher could not reach.
fn tool(name: &str) -> Result<PathBuf, String> {
    #[cfg(windows)]
    {
        Ok(PathBuf::from(name))
    }
    #[cfg(not(windows))]
    {
        let dirs = search_dirs();
        dirs.iter()
            .map(|dir| dir.join(name))
            .find(|path| path.is_file())
            .ok_or_else(|| {
                let looked: Vec<String> = dirs.iter().map(|d| d.display().to_string()).collect();
                format!("{name} was not found. Looked in: {}", looked.join(", "))
            })
    }
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::*;

    /// A Finder-started Mac has a bare PATH. cargo must still be found in ~/.cargo/bin.
    #[test]
    fn cargo_is_found_with_a_bare_path() {
        let Some(home) = std::env::var_os("HOME") else {
            return;
        };
        let cargo = PathBuf::from(home).join(".cargo").join("bin").join("cargo");
        if !cargo.is_file() {
            return;
        }
        std::env::set_var("PATH", "/usr/bin:/bin");
        assert_eq!(tool("cargo").unwrap(), cargo);
        let path = child_path().expect("a PATH for children");
        assert!(std::env::split_paths(&path).any(|d| d.ends_with(".cargo/bin")));
    }
}

/// PATH for a child process, so that tools it starts (the linker, for one) are found too. None on Windows, where the
/// child keeps the launcher's environment.
fn child_path() -> Option<std::ffi::OsString> {
    #[cfg(windows)]
    {
        None
    }
    #[cfg(not(windows))]
    {
        std::env::join_paths(search_dirs()).ok()
    }
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = Command::new(tool("git")?);
    command
        .args(args)
        .current_dir(root)
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null());
    if let Some(path) = child_path() {
        command.env("PATH", path);
    }
    let out = quiet(&mut command)
        .output()
        .map_err(|e| format!("git did not start: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn first_line(text: &str) -> String {
    text.lines()
        .next()
        .unwrap_or("unknown error")
        .trim()
        .to_string()
}

/// Pull origin/main and build the game. The launcher itself is rebuilt later by `relaunch`, because
/// Windows does not let a running exe be overwritten.
pub fn update(root: PathBuf, tx: Sender<Event>) {
    thread::spawn(move || {
        let result = (|| -> Result<bool, String> {
            stage(&tx, STEPS[0], 0.0);
            // Already on main is the usual case; skipping the switch saves a git start (about a second on Windows).
            let on_main = git(&root, &["rev-parse", "--abbrev-ref", "HEAD"])
                .map(|b| b.trim() == "main")
                .unwrap_or(false);
            if !on_main {
                run_streamed(&root, "git", &["switch", "main"], &tx, 0.0, 0.0)?;
            }
            // The commit the last good build was made from, read before the pull moves HEAD.
            let built_before = read_target(&root, update::BUILT_HEAD_FILE);
            stage(&tx, STEPS[1], 0.05);
            let t_pull = Instant::now();
            // The launcher's own check fetched origin/main moments ago. When that is fresh, fast-forward from it with
            // no network round trip; otherwise a normal pull.
            let fresh = std::fs::metadata(root.join(".git").join("FETCH_HEAD"))
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age < Duration::from_secs(120));
            if !(fresh && git(&root, &["merge", "--ff-only", "--quiet", "origin/main"]).is_ok()) {
                run_streamed(&root, "git", &["pull", "--ff-only"], &tx, 0.05, 0.0)?;
            }
            let _ = tx.send(Event::Line(format!(
                "Download took {:.1} s",
                t_pull.elapsed().as_secs_f32()
            )));
            let head = git(&root, &["rev-parse", "HEAD"])?.trim().to_string();
            // The version is read at run time, so it is written before the build decision: a docs-only pull shows
            // its new tag and hash with no rebuild.
            write_version_file(&root)?;
            write_history_file(&root)?;
            // Unknown changes count as a launcher change, so the launcher is rebuilt when we cannot tell.
            let mut launcher_changed = true;
            if let Some(changed) = built_before.and_then(|b| changed_paths(&root, &b, &head)) {
                launcher_changed = changed.iter().any(|p| affects_launcher(p));
                if update::docs_only(&changed.iter().map(String::as_str).collect::<Vec<_>>()) {
                    stage(&tx, "Only notes changed, so nothing needs building", 1.0);
                    return Ok(false);
                }
            }
            if launcher_changed {
                let _ = tx.send(Event::NeedsRestart);
            }
            stage(&tx, STEPS[2], 0.1);
            let t_build = Instant::now();
            let crates = run_streamed(
                &root,
                "cargo",
                &["build", "--release", "-p", "orvale_game"],
                &tx,
                0.1,
                0.8,
            )?;
            let _ = tx.send(Event::Line(format!(
                "Build took {:.1} s",
                t_build.elapsed().as_secs_f32()
            )));
            // Kept for the countdown: the next update's estimate comes from these.
            crate::eta::History::record(
                &root,
                crate::eta::Run {
                    download: t_pull.elapsed().as_secs_f32() - t_build.elapsed().as_secs_f32(),
                    build: t_build.elapsed().as_secs_f32(),
                    crates,
                },
            );
            Ok(launcher_changed)
        })();
        // Record the outcome against the commit now checked out, so a failed build keeps Play locked
        // (`fetch_and_count` reads these files), and a good build clears the failure.
        let head = git(&root, &["rev-parse", "HEAD"]).map(|h| h.trim().to_string());
        if let Ok(head) = head {
            let target = root.join("target");
            let _ = std::fs::create_dir_all(&target);
            match result {
                Ok(launcher_changed) => {
                    // When the launcher's own code changed, the stamp is left out. The start script then sees no
                    // matching build and rebuilds the launcher too, instead of starting the old launcher.
                    if launcher_changed {
                        let _ = std::fs::remove_file(target.join(update::BUILT_HEAD_FILE));
                    } else {
                        let _ = std::fs::write(
                            target.join(update::BUILT_HEAD_FILE),
                            format!("{head}\n"),
                        );
                    }
                    let _ = std::fs::remove_file(target.join(update::FAILED_HEAD_FILE));
                }
                Err(_) => {
                    let _ =
                        std::fs::write(target.join(update::FAILED_HEAD_FILE), format!("{head}\n"));
                }
            }
        }
        let _ = tx.send(match result {
            Ok(launcher_changed) => Event::Updated(launcher_changed),
            Err(e) => Event::Failed(e),
        });
    });
}

/// Whether a changed file is part of the launcher's own build: its crate, the shared shell crate, the workspace
/// manifests or the start scripts. Game content in `orvale_core` is not: the launcher does not depend on it, so most
/// merges no longer rebuild and restart the launcher after an update.
fn affects_launcher(path: &str) -> bool {
    path.starts_with("crates/orvale_launcher/")
        || path.starts_with("crates/orvale_shell/")
        || path.starts_with("scripts/")
        || path == "Cargo.toml"
        || path == "Cargo.lock"
}

/// The files that differ between two commits, or None when git cannot say (a commit it does not have).
fn changed_paths(root: &Path, from: &str, to: &str) -> Option<Vec<String>> {
    let out = git(root, &["diff", "--name-only", from, to]).ok()?;
    Some(out.lines().map(str::to_string).collect())
}

/// Write `target/release/updates.tsv`: the update history of HEAD, in the format the game reads. Written only when the
/// checkout has full history and tags (the same test the build used), so a shallow checkout keeps the build-time copy.
fn write_history_file(root: &Path) -> Result<(), String> {
    let log = git(
        root,
        &[
            "log",
            "-n",
            "1000",
            "--no-merges",
            "--date=format:%Y-%m-%d %H:%M",
            "--format=%h%x09%ad%x09%s%x09%D",
        ],
    )?;
    if log.lines().count() < 50 || !log.contains("tag: v") {
        return Ok(());
    }
    let dir = root.join("target").join("release");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not make {}: {e}", dir.display()))?;
    std::fs::write(
        dir.join(orvale_shell::history::HISTORY_FILE),
        format!("{log}\n"),
    )
    .map_err(|e| format!("Could not write the update history: {e}"))
}

/// Write `target/release/version.txt`: the newest tag and the short hash of HEAD. The game and the launcher read it at
/// run time (`orvale_shell::version`), so the version they show follows the checkout without a rebuild.
fn write_version_file(root: &Path) -> Result<(), String> {
    let tag = git(
        root,
        &["describe", "--tags", "--match", "v[0-9]*", "--abbrev=0"],
    )
    .map(|t| t.trim().trim_start_matches('v').to_string())
    .unwrap_or_default();
    let hash = git(root, &["rev-parse", "--short=7", "HEAD"])?
        .trim()
        .to_string();
    let dir = root.join("target").join("release");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not make {}: {e}", dir.display()))?;
    std::fs::write(
        dir.join(orvale_shell::version::VERSION_FILE),
        orvale_shell::version::file_text(&tag, &hash),
    )
    .map_err(|e| format!("Could not write the version file: {e}"))
}

/// Read a small text file under `target/`, trimmed. Missing files give None.
fn read_target(root: &Path, name: &str) -> Option<String> {
    std::fs::read_to_string(root.join("target").join(name)).ok()
}

/// The update's steps in plain words, in order. The launcher lists them above the button with a tick on each one
/// done; the last runs after this window hands over to the restart script.
pub const STEPS: [&str; 4] = [
    "Getting ready",
    "Downloading the latest changes",
    "Building the game",
    "Restarting the launcher",
];

fn stage(tx: &Sender<Event>, label: &'static str, progress: f32) {
    let _ = tx.send(Event::Stage { label, progress });
}

/// Run a command, forwarding its output lines. `start` and `span` place its progress on the whole bar.
/// Cargo's "Compiling" lines drive the estimate. On failure, the last lines of output go into the error.
fn run_streamed(
    root: &Path,
    program: &str,
    args: &[&str],
    tx: &Sender<Event>,
    start: f32,
    span: f32,
) -> Result<u32, String> {
    let mut command = Command::new(tool(program)?);
    command
        .args(args)
        .current_dir(root)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("CARGO_TERM_COLOR", "never")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(path) = child_path() {
        command.env("PATH", path);
    }
    let mut child = quiet(&mut command)
        .spawn()
        .map_err(|e| format!("could not start {program}: {e}"))?;

    let (line_tx, line_rx) = mpsc::channel::<String>();
    for pipe in [
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
    ]
    .into_iter()
    .flatten()
    {
        let line_tx = line_tx.clone();
        thread::spawn(move || {
            for line in BufReader::new(pipe).lines().map_while(Result::ok) {
                let _ = line_tx.send(line);
            }
        });
    }
    drop(line_tx);

    let mut compiled = 0u32;
    let mut tail: Vec<String> = Vec::new();
    for line in line_rx {
        if update::is_compiling_line(&line) {
            compiled += 1;
            let _ = tx.send(Event::Progress(
                start + span * update::build_fraction(compiled),
            ));
        }
        if !line.trim().is_empty() {
            tail.push(line.clone());
            if tail.len() > 12 {
                tail.remove(0);
            }
            let _ = tx.send(Event::Line(line));
        }
    }
    let status = child
        .wait()
        .map_err(|e| format!("{program} did not finish: {e}"))?;
    if status.success() {
        let _ = tx.send(Event::Progress(start + span));
        Ok(compiled)
    } else {
        Err(format!(
            "{program} {} failed. The last lines:\n{}",
            args.join(" "),
            tail.join("\n")
        ))
    }
}

/// Start the helper that rebuilds the launcher and opens it again. The window that started it keeps the lock until
/// the new launcher says it is ready (see `single::is_ready`), so the helper is not asked to wait. The helper is the same script as
/// the first start (`Orvale.vbs` on Windows, `scripts/update_and_run.sh` elsewhere). The returned child lets the caller see
/// when the script has ended.
pub fn relaunch(root: &Path) -> Result<std::process::Child, String> {
    let mut cmd = if cfg!(windows) {
        let mut c = Command::new("wscript.exe");
        c.arg("//B").arg("//Nologo").arg(root.join("Orvale.vbs"));
        quiet(&mut c);
        c
    } else {
        let mut c = Command::new("sh");
        c.arg(root.join("scripts").join("update_and_run.sh"));
        c
    };
    cmd.env("ORVALE_RELAUNCH", "1")
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("could not restart the launcher: {e}"))
}

/// The argument that tells a launcher to wait for a game to close, and then open again (see `spawn_reopen`).
const REOPEN_ARG: &str = "--reopen-after";

/// Start a launcher that waits until the game with process id `game` has closed, then opens again. It is this program
/// run with `REOPEN_ARG`, so it has no window while it waits. It takes the single-instance lock only once the game
/// has gone, so the usual rules apply: if a launcher is already open by then, it raises that one and exits.
pub fn spawn_reopen(game: u32) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("Could not find the launcher: {e}"))?;
    let mut cmd = Command::new(exe);
    cmd.arg(REOPEN_ARG)
        .arg(game.to_string())
        // A plain start, even if this launcher was itself restarted after an update: it must not hand over a lock.
        .env_remove("ORVALE_RELAUNCH")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    quiet(&mut cmd)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Could not set up the launcher to reopen after the game: {e}"))
}

/// The process id of the game to wait for, if this launcher was started by `spawn_reopen`.
pub fn reopen_after() -> Option<u32> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == REOPEN_ARG {
            return args.next()?.parse().ok();
        }
    }
    None
}

/// Wait until the process `pid` has ended, checking twice a second.
pub fn wait_until_exited(pid: u32) {
    while is_running(pid) {
        thread::sleep(Duration::from_millis(500));
    }
}

/// Whether a process with this id is running. If the check cannot run, it answers no, so nothing waits forever.
#[cfg(windows)]
fn is_running(pid: u32) -> bool {
    let mut cmd = Command::new("tasklist");
    cmd.args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"]);
    let Ok(out) = quiet(&mut cmd).output() else {
        return false;
    };
    // Each row is "image","pid",...: the second field is the id.
    String::from_utf8_lossy(&out.stdout).lines().any(|row| {
        row.split(',')
            .nth(1)
            .is_some_and(|field| field.trim_matches('"') == pid.to_string())
    })
}

#[cfg(not(windows))]
fn is_running(pid: u32) -> bool {
    Command::new("kill")
        .arg("-0")
        .arg(pid.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
