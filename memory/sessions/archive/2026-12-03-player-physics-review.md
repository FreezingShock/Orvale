# Player physics review: water exit, and edge tests

## Made
- `player.rs`: a body in water can now step up a one-block ledge. Before, step-up was allowed only on
  ground, so a swimmer could not climb out onto a shore that sat one block above the water.
  The step is still accepted only when it gets further than the plain move, and it is still refused in
  mid-air, so a jump into a wall does not pop the body onto a ledge.
- Four new tests, each run against the code before the fix where a bug was expected:
  - `walks_out_of_the_water_up_onto_a_shore_one_block_high`: failed before the fix, passes after it.
  - `a_thin_floor_stops_a_fall_at_full_speed`: a one-block floor stops a fall at terminal speed.
  - `a_body_over_an_edge_stays_up_until_it_is_clear_of_the_block`: the body holds while part of it is still over a block.
  - `a_wall_on_a_chunk_border_stops_the_body_on_both_sides`: uses a real `World`, with a wall at x = 32 across a chunk border.

## Verified
- `cargo test --release -p terrane_core`: 45 pass (19 in `player`).
- `cargo test --release --workspace --exclude terrane_core` on this branch (before the change): all pass.
- `cargo clippy --release -p terrane_core --all-targets`: no warnings in `player.rs`.
- `rustfmt --edition 2021` on `player.rs`. Main's `main.rs` and `memory.rs` still fail `cargo fmt --check`; not this PR.

## Not verified
- Not run in the game. The water exit and the feel of jumping out are untested by play.
- Corner cases are covered by the axis-by-axis slide and the tests above, not by an exhaustive search.

## Checked and left alone
- Shallow water: water is whole blocks, so a body standing in water always has its centre in water too.
  "Swimming" therefore matches "standing in water", and a separate shallow-water rule is not needed.
- Holding jump on the ground still hops on each landing. That is a design choice; see the decision file.

## Next
- Wire into `terrane_app` once the main.rs split merges.
