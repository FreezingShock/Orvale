# Hall edits and underside cap (16 Dec)
## Made
- worker.rs `edit_hit` and every placement guard required y >= 1 (old world floor), so nothing below y 0 could be broken or placed, including the hall at -408. Now the floor is `LOWEST_EDIT_Y` = BUILD_MIN_Y + 1 (bed_edits too).
- world.rs: removed the "empty chunk under -64 reads solid" hack, so the natural floor's underside is one merged quad per chunk (test `the_underside_of_a_solid_chunk_is_one_quad`).
## Verified
- terrane_core tests pass (377). Not compiled: terrane_app (no alsa on the cloud box); CI builds it.
## Not verified
- On a GPU: breaking/placing at the hall and outside the border, and the look from under the map.
- LOD-low-until-F6 cause not found. F6 starts a NEW world with a random seed (seed.rs random()); it does not change the open save's seed.
## Next
- PC run with TERRANE_STREAM_LOG=1 / TERRANE_STREAM_CHECK=all after launch to see which rings are stale.
