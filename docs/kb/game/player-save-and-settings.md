# Player save, world folders, settings and the button ledger (game)

## Purpose

Keep what the player owns between runs: the player's bag, hotbar, gear, progress and place (per world), the world's clock
and block edits (engine, see `engine/saves.md`), the settings the player chose (one file for the whole install), and the
button ledger (one file per world seed). Every write goes to a temporary file first and is renamed into place, so a crash
leaves the old file or the new one, never half of each.

## Key files and entry points

Player save (`crates/orvale_core/src/save/`):
- `mod.rs`: the save folder and the start decision. `SAVES` = `"saves"`. `AUTOSAVE_EVERY` = 30 seconds. `world_dir(root, seed)`
  gives `saves/seed_<n>/`. `Pose` (eye, yaw, pitch, flying). `Snapshot` (everything the player file holds). `Start` (what
  to do when a world opens: `New`, `Restored { snapshot, notes }`, `Newer { version }`, `Damaged { ... }`). `start(root,
  seed)` reads and decides. `Saver` (`new`, `open`, `writable`, `failing`, `autosave_due`, `save(snapshot)`).
- `codec.rs` (about 1,470 lines): the text format. `MAGIC` = `ORVALE-SAVE`, `VERSION` = 2, `MIGRATIONS` (one step so far,
  `to_canonical_keys`), `encode`, `encode_body`, `decode` (returns `Decoded` or `DecodeError`), `upgrade`, `crc32`.
- `store.rs`: the files. `write_atomic` (temporary file, sync, rename), `write_player`, `read_one`, `set_aside` (moves a
  damaged file aside), `world_dir`. Keeps the last good save as `player.sav.bak`.

Settings (`crates/orvale_shell/src/settings.rs`):
- `Settings` with `from_text`, `to_text`, `clamped`, `fov_rad`, `load`, `save`. One `key = value` per line. Unknown keys
  are ignored, a bad value takes its default, a missing file means defaults. Every value is clamped to a range the game can
  draw (module doc).
- Keys include `vsync`, `fullscreen`, `fov_deg`, `view_distance`, `detail_levels`, `leaf_quality`, `cloud_quality`,
  `mouse_sensitivity`, `invert_y`, `gui_scale`, `master_volume`, `music_volume`, `effects_volume`, `memory_mb`,
  `worker_threads`, `cheats`, `update_channel`, `auto_update`, `game_folder`, `close_on_play`, `show_fps`, and the rebindable
  `key_*` names read by `crates/terrane_app/src/keys.rs`.
- `config_dir()`: Windows `%APPDATA%\Orvale`; macOS `~/Library/Application Support/Orvale`; elsewhere
  `$XDG_CONFIG_HOME/orvale` or `~/.config/orvale`.

Button ledger (`crates/orvale_core/src/buttons/save.rs`): `buttons/<seed>.txt` in the config folder. `key=value` lines. Unknown
lines skipped; missing ones stay zero.

Other config-folder files (from module headers): `launcher.lock` (single launcher, `crates/orvale_launcher/src/single.rs`),
`last_error.txt` (the game's last panic reason, `start_error.rs`), the update history cache (`history.rs`).

## Player file format (version 2, plain text)

Four header lines, then one fact per line, ending with `end`:

```text
ORVALE-SAVE 2
crc 1f2e3d4c
saved 1765000000
seed 2026
...
end
```

Body lines are stable keys: `seed`, `mode`, `slots`, `eye`, `look`, `flying`, `bag <slot> material|gear ...`,
`hotbar <key> <slot>`, `selected <key>`, `equip tool|armour|accessory ...`, `xp <stat> <milli-XP>` (v4: whole thousandths of an XP), `press <action> <count>`,
`streak <count>`, `grid <cell> <material> <count>`. Reading is forgiving: an unknown first word is skipped, a missing line
takes its default, and an item this build does not have is dropped and named in the notes. Only a bad header, a bad
checksum, or a missing `seed` or `end` makes the file unreadable.

The codec's own header comment still says version 1 in one place. `VERSION` in the code is 2, and that is the truth.

## Data flow

Open a world: `save::start(root, seed)` -> `Start::Restored` (load the snapshot into `Profile`, `Pose`, mode) or `New`,
or `Newer` / `Damaged` (nothing written over them).
Autosave: `Saver::autosave_due` every 30 seconds, plus on quit and on Back to Title (`Act::Save`) -> `Saver::save(snapshot)`
-> `store::write_atomic`.
Settings: the game writes changes into the lent `Settings`; the window notices and calls `Settings::save`.

## Invariants and gotchas

- A file with a higher format number is refused and never overwritten. An older build cannot damage a newer save.
- Stable keys, not list positions. A new item or stat never shifts an old save. Materials, gear and prefixes use the
  `orvale:` namespace; version 1 files are upgraded when read (`to_canonical_keys`).
- Never edit a migration step that has shipped. Add a new one.
- Items lying on the ground are not saved (a known gap, `docs/game/SAVES.md`).
- The hub's open page and camera settings are not in the player file.
- `Newer` and `Damaged` leave the file alone, so a crash cannot erase progress. A damaged file is set aside as a copy
  before a new one is written.
- Settings: unknown keys are ignored. Never make a setting that a missing key would break.

## Performance mechanisms and toggles

- Saves are small text (one player file per world). Autosave runs every 30 seconds on the window side, not per frame.
- Writes are atomic renames, so there is no partial write to recover.
- The launcher passes `memory_mb` as `TERRANE_MEMORY_MB` and `worker_threads` as `TERRANE_MESH_THREADS` (`crates/orvale_launcher/src/main.rs`).

## How to test

- `cargo test --release -p orvale_core`: `save/codec.rs` (round trip, checksum, migrations, forward refusal), `save/store.rs`
  (atomic write, set-aside), `settings.rs` (defaults, clamping, unknown keys), `buttons/save.rs`. Find them with
  `grep -rn "#\[test\]" crates/orvale_core/src/save crates/orvale_shell/src/settings.rs`.
- The `codec.rs` tests include `sample()` (a full snapshot) for round trips.
- Launch checks: the launcher and game on the PC (`scripts/update_and_run.bat`) after a save-format change.

## Related decisions

- `memory/decisions/2026/2026-12-04-player-saves.md`: the player is saved per world, in a versioned text file.
- `memory/decisions/2026/2026-12-05-literal-rename.md`: the `orvale:` namespace on saved keys.
- `memory/decisions/2026/2026-12-05-content-catalog.md`
- `memory/decisions/2026/2026-12-04-single-launcher.md`
- `memory/decisions/2026/2026-12-04-random-seed.md` (status not set): a new install opens a random world; Orvale remembers the last one.
- `docs/game/SAVES.md` (the detailed save doc this file summarises).
