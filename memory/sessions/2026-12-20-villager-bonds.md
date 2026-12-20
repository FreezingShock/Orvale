# 2026-12-20 Villager quest save and friendship
## Made
- `orvale_core::villagers::bond`: `Bond` (quest taken, hand-ins, story, trades), `Level` (Stranger, Acquaintance, Friend, Trusted at 3/9/18 points; 3 per hand-in, 1 per trade), text format `bonds 1`, `warm_line`.
- `terrane_app/src/app/bond_keeper.rs`: reads/writes `villagers.txt` in the world's save folder (0.5 s diff, on seed change, on quit). `Villagers::apply_bonds`/`bonds` keep Garden people by post name, village people by "name/trade".
- Talk: warm line added to the greeting and every second chat from Acquaintance up; a hand-in that raises the level says so (`Facts::points`). Deep shop offers open at Friend as well as after 6 trades (`Villager::familiar`).
## Verified
- `cargo test --release -p orvale_core villagers` pass (53), `cargo build --release -p terrane_app --no-default-features` ok.
## Not verified
- Never seen running; the save round trip across a real quit and the Garden talk box need a GPU/PC run.
## Next
- Level badge in the talk box and trade menu header; rotating quest amounts (item 5) can store its roll in `Bond`.
