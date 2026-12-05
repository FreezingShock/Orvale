# Launcher, settings file, version and theme

Status: Decided (unless noted under Open)

## Decisions
- Game-only shared code lives in `crates/orvale`: version, settings file, theme tokens. Game logic still sits in `terrane_app` until more of it is built (Decided)
- The launcher is its own small app, `crates/orvale_launcher` (eframe 0.37, glow backend). It starts `terrane_app` beside itself and closes. It has no console on Windows (Decided)
- Settings are one plain text file (`key = value`) in the user's config folder, shared by launcher and game. Values are clamped on read; a missing or bad file gives defaults (Decided)
- Version is `crates/orvale/Cargo.toml`'s version, bumped by hand per milestone, plus the short git hash (`+` if dirty). Shown in launcher and window title (Decided)
- Launcher and game UI colours come from the mockups in `brand/ui-mockups/` (Night, Panel, Ember, Cream, etc.). Marcellus and Spectral (SIL OFL) are bundled in `crates/orvale/assets/fonts/` (Decided)
- Player starts with `Orvale.vbs` (no window) or `scripts/update_and_run.bat`. The binary is still `terrane_app`; renaming it is a later task (Decided)

## Open
- In-game UI text: egui drawn over the wgpu frame, or a small text renderer of our own. The launcher uses egui; the title screen and HUD are not built yet.
- Where saves live. They are `saves/seed_<n>` relative to the working folder, so starting the game from a different folder moves them.
- Title screen text: the in-game text decision is still open. Recorded as its own decision when the title screen is built.

**Why:** the launcher needs one shared place for settings and version, and the game and launcher must read the same file.
**How to apply:** new settings go in `crates/orvale/src/settings.rs` with a clamp and a test. The game reads only the settings it applies.
