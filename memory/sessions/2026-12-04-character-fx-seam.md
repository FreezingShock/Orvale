# Game seam, first module: the dwarf's effect specs

## Made
- `crates/orvale/src/character_fx.rs`: `Spec` (one particle as the game wants it), `ring`, `dust`, `sparks`, and the dust colours.
  No graphics; it uses `theme` colours and the caller's spin counter.
- `terrane_app/src/app/character.rs`: `Character::dust` and `sparks` turn the specs into the engine's particles
  (`impl From<fx::Spec> for Particle`). The landing and exhaustion effects use `fx::ring` and `fx::DUST`.
- `crates/orvale/tests/character_fx.rs`: counts, lifetimes, colour alternation, spin repeatability.

## Not changed
- Player movement (`player.rs`) is untouched, as the freeze asked. The character model data (`orvale/src/character.rs`)
  is already in orvale.
- `app/character.rs` still imports the orvale crate (its model, theme and the showcase), so it stays on the known-breaks list.

## Verified
- `cargo test --release -p orvale --test character_fx`: 3 pass.
- `cargo build --release -p terrane_app`: builds (Linux). `cargo fmt --all -- --check`: clean. Boundary guard: passes.

## Not verified
- Not compared bit-for-bit with the old particles: the arithmetic keeps the same order, but no before/after run was made.
- Not seen running. The dust and spark effects need a look on the PC.

## Next
- The rest of the character module: the `Character` state and the posing, after a Game trait is defined in the engine
  for the particle and model hooks.
