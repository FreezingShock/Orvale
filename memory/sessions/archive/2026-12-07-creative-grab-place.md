# 7 Dec 2026: Creative grab and place, and the source slot after a one-item pickup

## Made
- Right-click pickup from a stack leaves the rest visible in its slot (`hides` no longer hides a click-held source).
- Creative grid: a left click takes a full stack into a creative hand, a right click takes one. Items show no count.
- Creative hotbar row: click grabs from or places into a cell; right click places one.
- Closing the Pack or creative window returns the creative hand to the bag.
- A click-held stack's pointer ghost is drawn bare (icon and count, no plate), so the source slot's count shows underneath.
- Input script `docs/workflow/input-scripts/creative_grab_place.input`.

## Verified
- `cargo test -p terrane_app --lib hud`: 88 pass. One layout test fails (`the_pack_clears_the_hotbar_at_common_sizes`); it also fails on main without this change.
- Headless `creative_grab_place.input` at 1280x720 with cheats on: both checks pass; shots show the 99 stack placed whole in hotbar 1, one piece of gear placed by right click in hotbar 2.
- Bag count after a right-click pickup from 99 is 98 (`expect count autumn_leaf 98`).

## Not verified
- The bare ghost covers the centre of the source cell; the source's count sits in the corner and stays readable (checked on the 98 shot).
- Not seen on GPU or Windows/Mac.

## Next
- Nothing open from this change.
