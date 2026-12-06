# 2026-12-06: title streams from the title eye (back-to-title from far away)

## Made
- `app/frame.rs`: `sync_stream_centre` replaces the player-cell send. The world streams round the title's eye on the
  title screen and round the player otherwise. Going back to Title from far away reloads the spawn plaza.
- `app/mod.rs`, `app/chat_keys.rs`: `last_cell` is now `sent_centre`, reset on world start and teleport.
- Capture poses reset `sent_centre`, so the next frame resends the stream centre.

## Verified
- Build `orvale_game` (Linux). Headless capture of `plants_meadow,title_yaw_0+title`: the title shows the spawn plaza,
  no far chunks (`captures` from this run, see /mnt/project-files/orvale/title-panorama/back_to_title_from_far_yaw0.png).
- Title launch timing, sequential, headless, base vs new: chunks_in 435 vs 408 ms, first_frame 826 vs 769 ms (noise level).

## Not verified
- The live Back-to-Title path from a far world. Capture poses set the camera themselves, so the bug path was not
  replayed in a live run.
- Title-ready (settled) time: TERRANE_FRAME_LOG_SETTLED did not write settled lines in the headless runs.
- GPU behaviour on the PC.

## Finding for the panorama load
- `lod::select` raises any radius below MIN_RADIUS (6). `TITLE_VIEW_CHUNKS` = 4 therefore streams 3,056 chunks (1,176 at LOD 0).
- Fewer detail levels for the title: 3 levels = 2,500 chunks, 2 levels = 1,928. Not changed: it needs a visual check.
