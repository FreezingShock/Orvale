# 2026-12-17 Iron bars stack, Shift-click chains sideways

## Made
- Iron bars stack on iron bars: `place_block_in` treats `iron_bars::is_bars` like a fence (any open cell). Before, the model branch wanted a solid block below and refused bars on bars.
- Shift or crouch + right-click with a chain on a chain lays the new chain square off the clicked face (`chains::sideways`). `Cmd::Place { sneak }` from `app/input.rs`.

## Verified (and how)
- Tests: `iron_bars_stack_on_iron_bars`, `shift_right_click_on_a_chain_side_lays_a_chain_square_off_it` (worker), `shift_clicking_a_chain_side_runs_a_new_chain_square_off_it` (chains). terrane_core, orvale_core, terrane_app lib all pass; orvale_game builds.

## Not verified
- Not played by hand: real Shift key routing in game, and whether crouch already eats Shift for something else on right-click.

## Next
- GPU check of container_lab bars and chains on the PC.
