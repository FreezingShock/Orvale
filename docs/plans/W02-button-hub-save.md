# W02: Button hub: save, tiers, chime call sites

Wave 1. Goal: the six button skills save with the world and show their tiers. Follow-up to #285 (the button line).

Why: `orvale/src/buttons/save.rs` already writes `buttons/<seed>.txt` in the config folder, but the #285 plan lists "save"
as a follow-up. Check whether it is wired in, then finish it.

## Owns
- `crates/orvale/src/buttons/*` (mod, layout, look, save)
- `crates/terrane_app/src/app/character.rs` (the ButtonLine section only)
- `docs/game/BUTTONS.md`

## Read first
`docs/game/BUTTONS.md`, `docs/game/SAVES.md`, `memory/sessions/2026-12-05-*` for the button line.

## Steps
1. Check where `buttons::save::load` and the save function are called. Write the answer in the session log. If a press
   does not save, add a save on press (write once per press batch, not every frame) and on quit.
2. Add a round-trip test in `buttons/save.rs`: a ledger with stats, XP and presses written and read back the same. Add a
   test that an unknown line is skipped and a missing file gives a fresh ledger.
3. Tiers: each skill has a tier that unlocks at a level. Read the current rule in `buttons/mod.rs`. Put the thresholds in
   one table (a `const` array) so they are easy to change. Proposed: tier 1 at level 0, tier 2 at 5, tier 3 at 15,
   tier 4 at 40. **Nate picks the numbers** (see roadmap section 6). Until he does, keep the current behaviour.
4. Chimes: do not write sound code. Call `sound::play` with the keys `button_press` and `tier_up`. W08 owns the sound
   module and adds those keys. If they are missing, the call must do nothing and must not panic.
5. Keep the 0.25 s cap on every input (the input cap in `buttons/mod.rs`). Do not change it.

## Tests
- `cargo test --release -p orvale buttons`
- `cargo test -p terrane_core --test boundaries` (the button code is in the game crate, so no new `KNOWN_BREAKS`)

## Capture and bench
- `plaza`, `stand_plaza` and `hud_title` to check the button line is where it was.
- `+open` on the Hearthbook skills screen is W09's job. Do not check it here.

## Done when
A press is saved and reloaded in a new run (test). Tiers come from one table. The session log says whether the save path
was already wired on `main`.

## Not in scope
Hearthbook skill pages (W09). Chime sounds (W08). The stat and gear loop (W13).
