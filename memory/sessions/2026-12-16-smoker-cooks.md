# 2026-12-16 Smoker cooks food
Made: containers::Kind::Smoker (layout "Smoker", Filter::Food input, same fuel/output slots as the furnace), smelting::is_food, smoker runs 2 ticks per tick (twice as fast), menu title/heading/height wired in pack.rs and menu/container.rs, busy check in frame.rs. Smoker blocks (any facing) open the menu. Flour recipe source text names the smoker.
Verified: cargo test -p orvale_core -p orvale_game; release build of orvale_game; unit test that the smoker takes food only and mills wheat to flour in half the furnace time.
Not verified: opening the smoker in a running game, menu look, GPU. No lit smoker look (busy block = idle block). Eating is another thread.
Next: a lit smoker face; smoker-only recipes (cutting board).
