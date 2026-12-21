# 2026-12-21 Ice ridge overhaul (tunnel under the tops)
## Made
- ridge_channel no longer carves up to the surface: every stretch is a 3-block-tall gallery (air l+1..l+3) under the mountain's own top; where ground is lower than l+5 a stone-brick roof (l+4) and walls close it; only the valley stays an open bridge with parapet.
- Curved route (`ridge_point`, slow two-wave weave, nil at both lakes).
- Two 2-block natural drops (170 -> 168 -> 166), walkways step down (flush, +1, flush) beside each fall.
## Verified
- cargo test garden_ (86 pass incl. settled water, no floating water, channel continuity on the curve). Headless captures: o_top (tops intact, no ravine), o_in1, o_drop (lanterns, stepped walkway, fall).
## Not verified
- No GPU/PC run. Only some mouths/bridge viewed; window pool follows new level (level_at(n/2)).
## Next
- PC check at the drops (~(5,-146) and (46,-119)), the bridge, the window pool.
