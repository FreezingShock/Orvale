# Greedy merge skips empty cells (bit-identical)

Branch `claude/mesh-greedy-skip`, from main after #168.

## Changed
- `mesh.rs`: each layer keeps a 32-bit occupancy mask per row (`occ`), set in `set_bits` and cleared as `greedy` consumes cells. `greedy` visits only set cells, in the same order, instead of testing every cell. Consumed rectangles clear their bits in every row they cover.

## Verified
- Digests (FNV-1a over every chunk's blocks and every mesh quad, in order) match main for seeds 7, 2026 and 1, with inner leaves off and on.
- `cargo test -p terrane_core` passes. fmt clean. Clippy clean on touched files.
- Timing on this 4-core sandbox, `parbench 7 1,4`, three alternating runs. Mesh at 1 thread: median 1.04 s before, 0.96 s after (about 7%). Noisy. The PC's numbers are the judge.

## Notes
- Prepare timing on the sandbox favoured the inline build slightly (median 1.82 s inline against 1.90 s without, five runs each). The PC measured the opposite, so the PC remains the judge for the inline question.
