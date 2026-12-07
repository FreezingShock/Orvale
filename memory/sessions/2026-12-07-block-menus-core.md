# Block menus: core logic and per-world storage (7 Dec 2026)

## Made
- `orvale_core::containers`: openable block menus as data. `Kind` (Chest, Furnace), `Layout` (slots with label, filter, grid cell, optional smelt process), `Container` (slots plus furnace burn/progress).
- Filters: `Any` (chest), `Input` (furnace input, only what `smelting` smelts), `Fuel` (only fuel), `TakeOnly` (output: nothing can be put in).
- Shift-click routing: bag to container (top up partial stacks, then first empty accepting slot); container to bag from any slot. Stacks cap at 99.
- `containers::furnace`: deterministic tick (light fuel, burn, smelt, finish, hold/reset progress).
- `containers::store`: `saves/seed_<n>/containers.dat`, text, strict read, atomic write. Separate from `player.sav`, so the v5 player format is untouched.
- `gameplay::smelting.rs`: copied verbatim from the ore thread's branch `claude/furnace-stage0` so the furnace uses their tables. Identical content, so the later merge of that PR should be clean.

## Verified
- `cargo test --release -p orvale_core --no-default-features`: all pass (26 new tests in containers).
- `cargo test --release -p terrane_core`: pass.
- `cargo fmt --all` clean.
- Not compiled for Windows or Mac in this session.

## Not verified
- Nothing rendered. No panel, right-click, keybind, block ids, or save wiring into the window loop yet.
- Furnace smelt output is untested against real recipes: `SMELTS` has iron and gold ore, which are not registered as materials yet.
- Alloys (Forge, two inputs) not built. The furnace has 3 slots, so alloys need a separate block.

## Next
- Block ids for Chest and Furnace, right-click open (respect keybinds), panel drawn from `Layout`, shift-click wired, persistence hooked into save/load, break drops contents.
- TERRANE_INPUT scripts and screenshots under /mnt/project-files/block-menus/.
- Forge block for alloys (two inputs).
