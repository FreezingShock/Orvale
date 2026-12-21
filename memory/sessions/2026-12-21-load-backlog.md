# Load backlog default and near-threads dial (21 Dec 2026)

## Made
- `MESH_BACKLOG` 256 to 2048. `TERRANE_NEAR_THREADS` dial (off). Load marks also print the `startup` line.

## Verified (and how)
- PC (i7-13700, three runs a row, 1869 at e74d620, vsync on): `TERRANE_MESH_BACKLOG=2048` gave all_done 5345 ms
  against 5818, near_done 441 against 434. Upload budget made no difference.
- Memory: nearest-first, the first 2048 messages hold 16 to 40 MB of vertices (seeds 7, 2026, 1; a whole view 155 MB).
  Measured with the engine mesher, not the app's own vertex expand.

## Not verified
- all_done includes the script's wait before PLAY; the time from PLAY is what a player feels and is not yet read.
- `TERRANE_NEAR_THREADS` not timed.

## Next
- PC: defaults vs `TERRANE_NEAR_THREADS=8`; read `play`, `first_frame` from the startup line.
- The app's mesher takes 16 ms a chunk near the player (`mesh` total at near_done), against about 1 ms in `bench`:
  profile `build_one` (vertex expand, plants, leaf cards).
