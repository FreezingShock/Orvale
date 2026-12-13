# Enemy levels and level-gated drop hooks

## Made
- `orvale_core::creatures::level`: distance curve (60-block free radius, 30 blocks a level, cap 100), deterministic
  triangular spread per spawn block and seed, `Scale` (health, damage, XP, speed, reload), band tag and colour.
- `Creature.level`, `scale()`, `max_health()`, `set_level()`; levels set on natural spawns and `/summon`;
  `Creatures::set_level(id, lv)`. Hostile blows, arrows, reload, speed, burn, bar and XP read the scale.
- `orvale_core::creatures::drops`: `Rule`/`When`/`Kill`/`Loot`, one table per kind; deer and hare drops moved onto it
  (same odds); `Struck` now carries `loot` and `level` instead of hide/antler/meat.
- `/summon <creature> [count] [level]`. Nameplate tag in Micro 5 via generic `crowd::Bar.tag`. Preset `mob_levels`.

## Verified (and how)
- `cargo test -p orvale_core` (new tests in level.rs, drops.rs, creatures/tests.rs, commands.rs), `cargo build
  --release -p orvale_game`. Headless capture `mob_levels` (lavapipe) shows "Lv. 1/24/51/88" tags with band colours
  and the scaled health counts: /mnt/project-files/enemy-levels/.

## Not verified
- Not seen on a real GPU or played: whether 30 blocks a level feels right while exploring, and whether Lv. 50+
  mobs are fair against current gear. The red Lv. 75+ tag is low-contrast over orange wood.
- Pre-existing: `cargo fmt --all -- --check` already reports diffs on main in files this PR does not touch.

## Next
- Balance pass once Nate plays far out; level-gated talisman rows in `drops.rs` (one line each).
- Possible: look changes for high levels, knockback resistance, enemy level shown on the info sidebar.
