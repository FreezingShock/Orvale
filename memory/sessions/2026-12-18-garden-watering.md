# 2026-12-18 Garden watering

## Made
- `farming::hydrated_by(cell, block_at)`: tilled dirt stays wet from water or an irrigation channel (same layer or one below, radius 4, as before) or a sprinkler (same layer or one above, because it stands on the ground beside the field).
- The world thread's five wetness checks use it; `schedule_wetness` also scans one layer below the changed cell so placing or breaking a sprinkler re-wets or dries nearby soil.
- Unit test `channel_and_sprinkler_water_like_water`.

## Verified
- `cargo test --release -p orvale_core` passes; `orvale_game` builds.

## Not verified
- Not run in game: no capture of a sprinkler next to a field. The lab places blocks without scheduling wetness, so a scripted check needs a place action.
- `crops::hydrated` (village farms) is unchanged.

## Next
- Compost heap behaviour. Then rich soil growth bonus (crops thread).
