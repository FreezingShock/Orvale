# Saves

What is kept for each world, where, and how it is written and read back.

## Where

Each world is a folder `saves/seed_<n>/` next to the game (the launcher's "Your worlds" panel lists these folders).
Inside it:

| File | What | Written by |
| --- | --- | --- |
| `d.<x>.<y>.<z>.trn` | Block edits, per 16 by 16 by 16 chunk region (terrane_core `region.rs`) | the world thread, every 30 s, on Back to Title, and on Quit |
| `time.txt` | The world clock, for the launcher's panel | the sky, every 10 s |
| `bed.txt` | The respawn bed: foot cell, head cell and where the feet stand on waking (9 numbers, `save/bed_spawn.rs`) | the window, when a bed is used; deleted when that bed is broken |
| `player.sav` | The player: bag, hotbar, equipment, progress, mode, pose, crafting grid | the window, every 30 s, on Back to Title, on Quit or window close, and before the seed changes |
| `player.sav.bak` | The last good `player.sav` before the current one | written with `player.sav` |
| `player.sav.damaged-<unix>` | A save that could not be read, kept for a person to look at | set aside on load, never deleted |

The folder `saves/` holds `last_world.txt` (the seed the next launch opens) as well.

Saves are never committed (`/saves` is in `.gitignore`).

## What the player file holds

- The world's seed, the game mode, and (when present) the eye position, yaw, pitch and whether the player was flying.
- The bag: each slot a material with its count, or a piece of gear with its prefix.
- The hotbar: which bag slot each of the nine keys points at, and the selected key.
- Equipment: one tool per action, three armour pieces, two accessories.
- Progress: XP per stat, presses per action, and the Perfect streak.
- The 2 by 2 crafting grid.
- The button line's stats, skill XP and press counts, as `button stat.grain=4` lines (no version bump: older
  versions skip the unknown first word).
- Items on the ground, as `drop <x> <y> <z> material <key> <count>` or `drop <x> <y> <z> gear <item> <prefix|->`
  lines. At most 64 per world: the newest are kept. A drop with an item this build lacks is skipped and named in the
  chat. Drops sliding into a merged stack are not saved; the stack they joined is. No version bump: a save with no drop
  lines loads with no drops.

Not saved: the hub's open page, and camera settings (those are in `settings.txt` in the config folder).

## The format

Plain text. Four header lines, then one fact per line, ending with `end`:

```text
ORVALE-SAVE 2
crc 1f2e3d4c
saved 1765000000
seed 2026
mode survival
eye 10.5 64 -3.25
...
end
```

- `ORVALE-SAVE <n>` is the format version. A file with a higher number is refused and never overwritten, so an
  older Orvale cannot damage a newer save.
- `crc` is CRC-32 of every byte after that line. A flipped bit or a cut-short file fails it.
- Item, material, stat, prefix and action keys are stable strings, never list positions, so adding an item never
  shifts an old save. Materials, gear and prefixes are written with the `orvale:` namespace (`orvale:oak_axe`,
  `orvale:swift`). Version 1 saves wrote them bare (`oak_axe`); they still load, and the version 1 to 2 step adds
  the namespace when it reads them. Stat and action keys (`chop`, `grain`) stay bare until their own stage.
- `-` means "none" wherever a key may be absent.

The full list of lines is in the doc comment at the top of `crates/orvale_core/src/save/codec.rs`.

## Reading

- An unknown first word on a line is skipped (it is from a newer minor change).
- A missing line takes its default: no hotbar lines bind the keys in order, no pose keeps the spawn view.
- An item, material, stat or prefix this build does not have is dropped, and the chat says which ones.
- A known line with a value that does not parse is skipped, and the chat says how many.
- A damaged `player.sav` falls back to `player.sav.bak`. The damaged file is set aside. If there is no backup, a new
  player starts and the damaged file is kept.
- A save for another world (its seed does not match its folder) is treated as damaged.

## Writing

1. The new save is written to `player.sav.tmp` and flushed to disk.
2. If the save on disk reads back good, it is renamed to `player.sav.bak`. A damaged one is never copied over the backup.
3. `player.sav.tmp` is renamed to `player.sav`.

A rename is retried a few times, because Windows can refuse one while a scanner holds the file. An unchanged player
is not written again. A failed write is shown once in a toast and tried again at the next autosave.

## One bad file

| What happens | What the game does |
| --- | --- |
| Killed or disk full mid-write | The old file stays (temporary file, then rename). A region's half-added batch is skipped. |
| `player.sav` damaged | Loads `player.sav.bak`; the damaged file is kept. |
| A chest, sign, banner, waypoint, home, bed, placed-block, villager, world list or character file damaged | Kept as `<name>.damaged-<unix>`, replaced by `<name>.bak` (the version before the last write). |
| A region file damaged or gone | `d.x.y.z.trn.bak` (as it was before the last session's first write) fills in what no longer reads. |
| Written by a newer version | Left alone, never written over. |
| Held by another program | Retried, then left alone; nothing is written over it. |
| World list lost | Rebuilt from each folder's `world.txt` (or its player save). A new world never reuses a folder. |

The player is told in a notice and the chat once they are in the world. Not covered: a flipped bit inside a region
record (region files have no checksum), and `time.txt` (a damaged clock restarts the calendar).

## Changing the format

1. Bump `VERSION` in `codec.rs` by one.
2. Add one step to `MIGRATIONS`. Step `n` takes version `n` to `n + 1`, and the list must stay `VERSION - 1` long
   (a test checks it).
3. Never edit a step that has shipped. Add keys only when a missing key has a sensible default.
4. Add a test that loads a save written by the old version. The version 2 fixture is `save/testdata/main_v2.sav`, read by
   `a_version_two_save_from_main_still_reads_back_the_same_player`. Keep it as it is, and add a new fixture per version.

Version 1 is the first versioned format, so `MIGRATIONS` is empty. Tests cover the round trip, a flipped byte, a
cut-short file, a newer version, a missing backup, a save for another world, the migration chain and a failed write.

Lines still planned (not written yet, each waits on its feature): `drop` (3.5, ground drops), `crops.txt` in the world
folder (4.2 crops), `quest` (4.5) and `collected` (4.6, a list of ids, about 20 bytes an id).

## Capture runs

A capture (`TERRANE_CAPTURE`) never reads or writes a player save, so its presets look the same whatever the player
has saved.
