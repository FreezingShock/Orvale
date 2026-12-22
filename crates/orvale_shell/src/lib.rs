//! Orvale's launcher-facing pieces, shared by the launcher and the game: version, settings file, update history,
//! patch notes and changelog, crash reports and start errors, graphics presets, memory budget, the Orvale look
//! tokens and fonts, the window icon and the taskbar id.
//!
//! The launcher depends on this crate only (not `orvale_core`), so a merge that changes game content leaves the
//! launcher's build untouched and the launcher does not rebuild and restart itself after an update
//! (`orvale_launcher::process::affects_launcher`). `orvale_core` re-exports every module here under its old path.
pub mod brand;
pub mod changelog;
pub mod chat_palette;
pub mod crash_report;
pub mod glyph_set;
pub mod graphics_preset;
pub mod history;
pub mod icon;
pub mod install;
pub mod memory;
pub mod numerals;
pub mod patch_notes;
pub mod seasons;
pub mod settings;
pub mod sound_category;
pub mod start_error;
pub mod taskbar;
pub mod theme;
pub mod update;
pub mod updates;
pub mod version;
