# 2026-12-13 Recipe gap audit

## Made
- docs/audits/RECIPE_GAPS_2026-12-13.md: sources and uses for every item.
- `hub::recipes::source` text for Water Bucket, XP Bottle, Redspark Dust, Enchanted Book.
- Wood armour recipes (any log + sap: 5+2, 9+3, 7+3, 4+2); stats already existed.
- Test `every_item_has_a_source_but_the_known_gaps` with a `KNOWN_NO_SOURCE` list (honeycomb, ember).

## Verified (and how)
- `cargo test -p orvale_core --lib recipes`: 21 pass.

## Not verified
- Not run in the game; the new source texts were not seen in the Hearthbook.
- Whether #1290 adds a honeycomb source.

## Next
- Honeycomb source, Ember drop, wood armour done; honeycomb needs bee nests (Nate). Remove each from `KNOWN_NO_SOURCE` when fixed.
