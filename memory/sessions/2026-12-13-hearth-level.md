# Hearth Level system

## Made
- Core: `gameplay/hearth.rs` (curve, rewards, titles, emblems, Hearth Mark data, first-find ledger), `hub/hearth.rs` (task
  groups, level), `Profile.hearth`, `sync_hearth`, `grant_hearth`, `stats::hearth_parts` (Source::Hearth), save lines
  `hearth_find`, five Hearth Mark talismans (data row, no recipe).
- App: level-up toast + effects once a second (`App::hearth_tick`, notify.rs), first-find hooks for kills, catches, crafts
  (Pack grid and Workbench) and biomes; `+lv=N` capture option fills a profile.
- Game: `menu/book/level.rs`: home (ring, title, emblems, next milestone), Ways to Climb + a page per group, Level Rewards +
  five pages (stat boosts, titles, emblems, Hearth Mark, perks), Journey (100 levels in two pages), code-drawn emblems.

## Verified (and how)
- `cargo test --release -p orvale_core -p terrane_core` (new tests for the curve, rewards, stats, save round trip, boundary
  guard), `cargo test -p orvale_game --lib`, `cargo build -p orvale_game`.
- Headless (lavapipe) captures of every page and two tooltips: /mnt/project-files/hearth-level/.

## Not verified
- Not seen on a real GPU or played. The XP numbers are first picks. `terrane_app` tests were left to CI.

## Next
- Bestiary tier XP group; Hearth Mark model look; show title and emblem on the nameplate and profile; a toast toggle;
  a TERRANE_INPUT script that earns a level and checks the toast.

## Update: main merged again, bestiary wired
- Merged main (bestiary #1305, banners #1298); Bestiary tiers (+5) and milestones (+10) are two tasks in the Hunting group. Old `hearth_sources` removed.
- main had two `CLOTH` consts in item_look.rs (banner vs tattered cloth); renamed the tattered one to `TATTER*` so it builds.
