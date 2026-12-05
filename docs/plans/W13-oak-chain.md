# W13: The Oak chain, first slice of the stat and gear loop

Wave 4. **Gated:** do not start until #95 (the design doc) has merged, Nate has signed it off, and W05 has merged. This
is the first vertical slice from `docs/game/STAT_GEAR_LOOP.md`.

## Owns
- `crates/orvale/src/gameplay/reforge.rs`
- `crates/orvale/src/gameplay/stat.rs` (after W05)

## Read first
`docs/game/STAT_GEAR_LOOP.md`, `memory/decisions/2026-12-03-stat-gear-loop.md`, and the interactive page the design links to.
Its numbers are placeholders; use the ones in the design doc, not invented ones.

## Scope of the slice
The Oak family only: one tree action (Chop), Oak Axe, the Swift reforge, and Grain feedback. Nothing else.

## Steps
1. Read the design doc's Oak section. Write the exact numbers you will use in the session log, with the doc's line numbers.
2. Add the Oak stat family to `stat.rs` using W05's `drop_summary` shape. Test that one Chop press adds to the Oak family.
3. Add the Swift reforge in `reforge.rs`. Test that it adds one prefix and does not stack a second.
4. Grain feedback: the press shows a grain count in the toast (`toast` style from `docs/game/TOASTS.md`). Test the count.
5. Do not add the other five families, armour, or accessories in this PR.

## Tests
- `cargo test --release -p orvale stat reforge`

## Capture
Only the toast and the Oak Axe tooltip. `hud_tip_gear`, `chat_lines` (toast style), and a before and after of the Oak Axe.

## Done when
The slice works in tests and in one short play session on the PC, and the session log says what was played.

## Not in scope
The other 49 stats. The other families. Armour, accessories. Any change to the Hearthbook.
