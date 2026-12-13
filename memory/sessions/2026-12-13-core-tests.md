# Core tests for 13 Dec systems
Made: two bone meal bloom tests (determinism, reach, flower names, tick variation, grass-only) in farming.rs.
Verified: cargo test -p orvale_core --lib farming, 9 pass.
Not verified: enemy levels already covered by creatures/level.rs tests; dyes, cactus/sugarcane break, talisman tally not added (out of time).
Next: tests for dyes, upward break of cactus/sugarcane, talisman tally.

Follow-up: checked the rest. Dyes, sugarcane stack break (breaking_a_cane_takes_every_one_stacked_above_it) and talisman tally (tally == (2,2)) already have tests; no new tests needed. Cactus not checked.
