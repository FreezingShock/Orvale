# Player data store: audit and design

Status: audit done 7 Dec 2026 on `origin/main` 9fff5b1. Design proposed, not yet built. No timings yet.

## 1. Audit: what is stored today, and where

| Player data | Where it lives | Format and keys | Notes |
| --- | --- | --- | --- |
| Bag (36 slots), gear in bag | `saves/seed_<n>/player.sav`, `bag <i> material|gear ...` | Material keys and gear item keys (text) | Slot index is positional. Fine. |
| Hotbar bindings, selected slot | same file, `hotbar <key> <slot>`, `selected` | positional | Fine. |
| Equipment: 6 tools, 4 armour, 4 accessories | same file, `equip`-style lines `tool|armour|accessory <key>` | keys via `Action::key`, `armour_key`, `Trinket::key` | Three different key functions. Arrays are positional in `Equipment` (`tools: [_; 6]` etc.). |
| Stat XP (the 50-era `data::STATS`) | same file, `xp <stat.key> <value>` | stable string key, value f64 | In `Profile.stat_xp: Vec<f64>`, indexed by `data::STATS` order. Lines are key-based, so reorder-safe on disk. |
| Press counts per action | same file, `press <action.key> <n>` | key, but in memory a `[u32; 6]` by `Action::index()` | Positional in memory. |
| Streak | `streak <n>` | single value | Fine. |
| Button ledger: stats, skill XP, skill presses | same file as `button stat.<key>=n`, `button xp.<skill>=n`, `button presses.<skill>=n` | text, key-based | Lives in `Profile.buttons: Ledger` with `[u64; 6]` arrays. Second, parallel progression system next to `stat_xp` (see weakness 2). |
| Legacy ledger | `<config>/buttons/<seed>.txt` | old key=value | Read only when the in-save ledger is all zero (`app/mod.rs` ~758). A new player who has pressed nothing re-reads it each load; harmless but a hidden path. |
| Crafting grid, pose, mode, drops | same file | positional / typed | Fine. |
| Collections (counts and tiers) | Not stored. Derived each frame from `Ledger` press counts through `hub::collection_tier(count)` | derived | No separate state. Good for now. |
| Recipe Book unlocks | Not stored. Recipes are shown from the static `recipe::all()` list | none | There is no unlock state yet. Buffs: none exist yet. |
| Settings | `<config>/settings.txt` | `key = value` | Per install, not per player. Out of scope. |

Save format today: text, header `ORVALE-SAVE 3`, CRC32 over the body, `saved` stamp, `end` line. `MIGRATIONS` runs
v1 to v2 to v3 (`codec.rs`). Store: atomic write through a temp file and rename; one `player.sav.bak` backup of the last
good save; damaged files set aside, never deleted (`save/store.rs`). `Saver` re-encodes the whole body on each autosave
(every 30 s) and compares it with the last body, so an unchanged player costs one encode, not one write.

## 2. Weaknesses (honest)

1. **Positional arrays for keyed data.** `press_counts [u32; 6]`, `Ledger.stats [u64; 6]`, `equipment` arrays, and
   `stat_xp Vec<f64>` all index by an enum or table order. Adding a stat in the middle silently moves every value. The
   disk format is keyed, so the risk is only in memory and in any code that uses an index.
2. **Two progression systems.** `Profile.stat_xp` (the XP lines) and `Profile.buttons` (the ledger) both hold stat
   and skill totals, with different keys and different units (f64 vs u64). Nothing forces them to agree.
3. **Three key-name functions** for actions, armour and trinkets. A new kind of gear needs a new key function and a new
   codec branch.
4. **No dirty flag.** Autosave encodes the whole file to find out whether anything changed. Cheap at today's size, but
   it grows with every new collection.
5. **Collections and recipe unlocks have no stored state.** Fine now. Once tiers must persist, or recipes unlock by
   event, they need a home. Designing that home first avoids a v4 migration for each.
6. **Legacy fallback on load** (above). It should be a one-time migration, not a load-time read.

## 3. Proposed design

One typed record, `PlayerData`, in `orvale_core::save` (no dependencies; cargo-tested).

- **Stable IDs.** Every stat, skill, action, armour piece, trinket, collectable and recipe has a `&'static str` key
  from its table (the data already has these). A dense `Id(u16)` is assigned from the table at startup. The save file
  stores keys. Memory stores `Id`-indexed arrays. The mapping is checked once (a test that every table key is unique).
- **Sections.** `Progress` (stat XP, skill XP, skill presses, action presses, streak), `Bag`, `Hotbar`, `Equipment`,
  `Pose`, `Grid`, `Drops`, `Collections` (counts by item id), `Unlocks` (recipe ids, buff ids). Each section has its own
  `encode`/`decode` and its own dirty bit.
- **One progression store.** Stat and skill totals live in `Progress` once. The button ledger's numbers are views over
  it. Migration v3 to v4 merges `xp.*`, `stat.*`, `presses.*` into the one set. Read side keeps accepting v3.
- **Versioning.** Keep the existing `MIGRATIONS` chain and `VERSION` mechanism. Each new section is a migration step,
  not a rewrite. Unknown keys are skipped, as today, so an older build reads a newer file's known parts.
- **Dirty tracking.** A `u32` generation per section, bumped by the setter methods. `Saver` writes only when a
  generation changed; the body compare is removed. Encoding happens only when something is dirty.
- **Atomic save and backup.** Unchanged from `save/store.rs` (temp file, sync, rename, one `.bak`). Keep it.
- **Compact format.** Keep the text format for this PR series. It is readable, CRC-checked and already small. A binary
  format is a later decision, taken only if the bench shows text parsing costs real time.
- **Fast reads for the UI.** Reads are `Id`-indexed array lookups. Derived views (collection tiers, Hearthbook pages)
  are computed from `Progress` and are not stored.

## 4. PR plan

1. **This PR (docs only):** audit and design. Skips the app builds.
2. **Typed core:** `PlayerData` with the `Id` table, `Progress` section and the unified stat/skill store. Migrates v3
   to v4 and keeps reading v1 to v3. Cargo tests for round trip, migration from every saved fixture, and unknown keys.
   Bench: save and load time on a player with the largest realistic bag, before and after, recorded with core count.
3. **Dirty tracking and Saver:** generation counters, remove the body compare. Test that an unchanged player writes nothing.
4. **Collections and unlocks sections:** only after Nate's decision on how recipes unlock and what tiers store.
   Coordinate with the creative-menu and `/give` threads: they use `orvale_core::gameplay::creative::items()`, so no change
   to that list here.

## 5. Decisions taken in this design

- Keep the text format and the CRC. Binary waits for a bench result.
- Keep the one-backup store. Do not add a rolling history.
- One progression store, not two. The button ledger becomes a view.
- Legacy `buttons/<seed>.txt` read becomes a one-time migration in PR 2 and is removed later.
- No gameplay change in PRs 1 to 3. Values must read back the same as today.

## 6. Not verified

- Save and load timings: none measured yet. PR 2 benches them.
- Whether the legacy-file fallback ever fires for a real player today: not checked on a save with data in it.

## 7. Baseline (added with `savebench`, 7 Dec 2026)

Run: `cargo run --release -p orvale_core --bin savebench`, 4 logical cores (Linux cloud box, Intel Xeon 2.10 GHz), 2000 rounds.
File is 3811 bytes. Encode body 18.6 us, encode file 44.0 us, decode 46.4 us. Relative baseline only; PC and Mac numbers are still to come.

At this size save cost is not a bottleneck. The autosave encode is about 44 us every 30 s. Dirty tracking (PR 3) is justified by
clarity and the growth of collections, not by speed today.
