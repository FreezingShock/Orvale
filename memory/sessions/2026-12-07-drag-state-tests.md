# Session: held-stack and drag state tests (2026-12-07)

Thread: "Harden the inventory against item bugs", second pass, asked by the coordinator (test only; Pack UI files
are owned by the Pack thread, so no fixes there).

## Made
- `crates/orvale_game/tests/drag_state.rs` (game crate, so the engine boundary guard stays green) (new): 300 seeds x 250 random events over click (pick up and put down),
  press, frame (arms the click-held stack, as `hud::update` does), release on a slot or nothing, and closing the
  Pack with a stack in hand. Checks: the bag is unchanged by every event except an accepted release; a refused drop
  moves nothing; a click while holding is consumed; the slot under a drag is hidden; the material total is unchanged
  over a run. Plus one test that a click-held stack is not put down by the click that picked it up.
- Scripted cases: `docs/workflow/input-scripts/pack_drag_move_stack.input` (drag a stack to another slot) and
  `pack_drag_close_while_held.input` (press, close the Pack with E while holding, release, reopen).

## Verified (and how)
- `cargo test --release -p orvale_game --test drag_state`: 2 passed.
- `cargo fmt --all -- --check`: clean.
- Both drag scripts under Xvfb (headless Linux): PASS, all checks.

## Not verified
- Not run on Windows, Mac or a GPU.
- The integration test stands in for `hud::update` by setting `armed` itself, because `update` needs a live egui
  frame. It does not run the spring animation, so a settle bug in the animation is not covered.
- The scripts check counts, not where the stack landed; the screenshots were not inspected.

## Next
- Give `update` a fixed-step driver so the test can run the landing and return animations to rest.
- Add a position check to the drag scripts (the slot's count, not just the total).
