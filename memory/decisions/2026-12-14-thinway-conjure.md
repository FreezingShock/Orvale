# Hemwheel and Thinway conjuring (first build)

Status: accepted 14 Dec 2026 (Nate asked for the gateway animation in game). Names are the plan's working lore names.

## Decision
- Hold H (bind `gateway`) for 0.15 s: the Hemwheel opens, 8 slots clockwise from Home at the top. The mouse drags a
  pointer (the view holds still); past an 18% dead zone the slot under it lights; letting go picks it, the centre cancels.
- Open slots now: Delverhold (Mining, gold), Mossmere (Foraging and Fishing, green into aqua), Ondra's Garden (Farming,
  yellow). Home is "You are here" on the surface; The Rent (Combat) is sealed; The Gilt, The Hush, The Heart are locked.
- The conjure follows the plan's beats: arms rise 0 to 0.25 s, hands trace circles with spark trails 0.25 to 1.1 s,
  the trails join into a growing ring from 0.7 s, the ring tears open at 1.1 s (pop, bloom), arms lower from 1.4 s.
  The Thinway stands 2.5 blocks ahead, 3 blocks tall, for 10 s, then closes. Hurt before the snap breaks it off.
  5 s cooldown in survival, none in creative.
- Walking in: a 0.6 s wash in the slot's colour and a THINWAY toast. No dimension travel yet.
- First person shows BOTH arms during the conjure only (the held item tucks away). The "item only, no arm" rule stays
  everywhere else. Third person raises the figure's arms in the same circles.
- Not gated on Hearth Level 3 yet (the plan's unlock), so it can be tried at once.

## Split
- Engine: `terrane_core::gateway` (clock, beats, sparks, ring and swirl as still particles), `terrane_core::radial`
  (hold, pick, dead zone), `terrane_app::radial_wheel` (painter), `app/gateway.rs` (state, toggles), `hand.rs`
  `build_conjure`.
- Game: `orvale_core::thinway` (slots), six sounds in `sound/ui.rs` (`K_UI_MORE` keys after the creatures so no older
  sound's seed moved), `notice::Kind::Thinway`, the glue in `app/character.rs`.

## Toggles
- `TERRANE_GATEWAY=0` turns it all off. `TERRANE_GATEWAY_STEP=<s>` steps it a fixed time a frame for filming.
