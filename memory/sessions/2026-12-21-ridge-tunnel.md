# The ice ridge river runs through a tunnel (21 Dec 2026)

Nate: "replace the mountain top and make the tunnel go through the mountain, not slice through it."

## Made
- Cause: `overlay` clears every cell above a water column up to the old ground, so the three-wide river was a slot up to
  33 blocks deep along the whole tunnel, though the walkway beside it had a ceiling. The earlier log was wrong to say the
  tops were intact.
- `Col::roof`: the last open cell over tunnel water. Above it the mountain is left alone, or a rock hump is heaped where
  the ground is too thin (the low saddle and the small hill by the reservoir, which had a flat brick lid).
- Both ends of each tunnel are arched bare rock. The valley between the ridge and the small hill stays an open bridge.
- The waterfall is fed by a three to five wide arm of the river that comes out of a cave mouth. It drops 28 blocks (was 8)
  over broken ledges, with no boulders in the water.

## Verified (and how)
- New tests: `the_ridge_river_never_sees_the_sky_inside_the_mountain` and
  `the_ridge_fall_is_fed_by_the_river_in_the_tunnel`. The full `orvale_core` suite and `all_garden_water_is_settled` pass.
- Headless captures before and after: from the air, both mouths, inside, the drops, the hill, the fall and the path.

## Not verified
- Real GPU look, and walking the tunnel in play.

## Next
- PC check of the views in the pull request.
