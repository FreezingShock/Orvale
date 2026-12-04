# Remove underwater light shafts

Nate saw the U2 shafts (PR #42) running and asked for them removed. Reverted the shaft code in `water.rs` and
`water.wgsl` and the `underwater_shafts` preset. The earlier session log went with the revert; it is in git history.
Roadmap U2 is dropped for now. Verified: builds and water tests pass (see PR).
