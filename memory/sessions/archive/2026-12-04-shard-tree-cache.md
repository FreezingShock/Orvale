# Shard the tree cache so threads do not queue on one lock

## Made
- `gen.rs`: the tree-column cache is 16 maps, each behind its own lock (`TREE_SHARDS`). The shard is picked from the
  cell's position, so a cell always lives in the same shard. Each shard holds 1/16 of the old cap.

## Verified
- `cargo test --release -p terrane_core`: all pass, including `tests/shared.rs` (threaded batches equal one-at-a-time meshes,
  with trees planted from several threads).
- `parbench 7 1,2,4` on four cores: totals 2.82 s, 1.59 s, 0.82 s; face checksum equal at every count (asserted in the bench).
  No change expected on four cores, and none seen.
- `cargo fmt --all` clean.

## Not verified
- The effect on 8 to 22 threads. Not measurable here. The PC's `parbench` run after the merge decides whether it helped.
- The single lock was a guess from reading. Not proven to be the cause of the flattening on the PC.

## Next
- PC rerun of `parbench 7 1,2,4,6,8,12,16,22` after merge, compared with the numbers from before (total 272 ms at 22 threads).
