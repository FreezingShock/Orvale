# Sword abilities and one particle system (12 Dec 2026)

## Made
- `terrane_core::particles`: the one particle system. `Particle` builder (glow, streak, stretch, opacity, delay,
  size curve), `Pool` (cap 900, drops the oldest in batches, `density` for a quality setting), `Burst` over a `Shape`
  (point, ring, ball, arc, line, disc) placed by a `Place`, and `Cue`/`Timeline` that fire bursts at a move's share.
  Deterministic hash spreads.
- `actor::Frame::particles` draws cubes or oriented `streak` boxes and fades particles near the camera (no giant cubes
  in the chase view). Old `actor::Particles` removed; `character_fx` (dust, sprout, sparks, debris, winded, slide
  trail, skill burst) moved onto the pool.
- `orvale_core::sword_ability`: Arclight Cleave, Frostfall, Wildstep (moves, cues, dash, mana, cooldown, damage,
  reach, text). Edge sparks on every glowing sword while striking. Slam landing ring.
- Ability key X (`sword_ability`), mana spend/regen in `health.rs`, hotbar cooldown shade, ability line in the item
  tooltip (`tip.rs` gear_content, drawn by the tooltip thread's renderer).
- Captures `ability_<name>_<pct>`, `hud_tip_ability`; script lines `wield`, `expect mana`; script
  `sword_abilities.input`.

## Verified (and how)
- `cargo test --release` for terrane_core (with boundaries), orvale_core (783) and terrane_app (323): all pass.
  Clippy terrane_core clean.
- Headless lavapipe captures of every ability at 4 points, and `hud_tip_ability`.
- `sword_abilities.input` (Linux, lavapipe): 5 of 5 PASS (Wildstep moved 5.75 blocks; mana 52, 20; Frostfall refused).
- Bench `particles_bench` (ignored test in actor.rs, 600 particles, 4-core cloud box): main step 0.0030 ms and draw
  0.075 ms per frame; this branch step 0.0031 to 0.0039 ms and draw 0.062 to 0.083 ms (cubes), 0.069 to 0.087 ms
  with a quarter as streaks. Within run-to-run noise.

## Follow-up (sounds)
- After #1051: cast sounds `Event::ArcCleave`/`Frostfall`/`Wildstep` in `sword_ability()`, `Event::Fizzle` in `fizzle()`. Build clean, terrane_app tests pass, `sword_abilities.input` 5/5 PASS. Not heard (headless run has no audio).

## Follow-up (tooltip icons)
- After #1057: `Ability.icon` (Arclight E029, Frostfall E006, Wildstep E022, drawn gold) and chat-tagged descriptions (&b blocks, &a durations, &e percentages, &d effects, never &f). Test `icons_are_real_glyphs_and_text_never_goes_white`. Checked with a `hud_tip_ability` capture (TERRANE_TIP_EXPAND=1).

## Not verified
- Not seen on a real GPU (PC or Mac). Not played by hand; live timing of the cleave crescent only seen in presets.
- No sounds yet (sound thread owns them); no damage (no creatures).

## Next
- PC GPU check of `ability_*` presets and `sword_abilities.input`.
- Enchant effects as particle recipes on `terrane_core::particles`.

## Player notes
- Hold the Glow Steel, Rime or Verdant Sword and press X. Mana (blue bar) refills over time.
