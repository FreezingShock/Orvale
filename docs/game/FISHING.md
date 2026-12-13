# Fishing

Nate's ask (13 Dec 2026): a fishing rod, cast and bobber physics on water, a bite and reel loop, fish per biome as
items, Fishing XP. Fish are items only (cooked in a furnace like meat, never eaten). References from Nate: thin dark
sagging line, small cube bobber with a red band and a hook under it, bubble rings round the bobber.

## Play

Right-click with a Fishing Rod (3 sticks, 1 wool, 1 iron bar) casts; the bobber flies in an arc and lands. On water it
floats and bobs, then after 4 to 12 s (shorter with Fishing Speed) a fish nibbles (quick dips, small ring and bubbles),
then bites (the bobber is dragged under, a splash and a ring). Right-click during the 1.1 s bite lands the fish; any
other click reels the line in empty. A missed bite floats again. A cast onto land rests there ("Cast it onto water");
past 28 blocks the line goes slack and comes back. Putting the rod away or dying drops the line; a menu pauses it.

A catch is a raw fish of the water's biome (or a Pearl, 2%, 6% in the sea, more with Treasure Chance). It lands at your
feet, counts for its Fishing Collection, gives Fishing skill XP (3, 5 for an uncommon fish, 9 for a pearl) and a few
player XP orbs.

## Fish

| Biome | Fish (weight) |
| --- | --- |
| Ocean, Beach | Dusk Cod 60, Sunset Bream 40 |
| Meadow | Meadow Carp 55, Amber Perch 45 |
| Steppe | Carp 50, Perch 30, Dune Catfish 20 |
| Forest | Brook Trout 45, Perch 40, Carp 15 |
| Autumn | Perch 50, Trout 30, Reed Pike 20 |
| Pine Forest | Trout 55, Frost Char 45 |
| Snow | Char 70, Trout 30 |
| Highland | Char 55, Trout 45 |
| Desert | Catfish 70, Carp 30 |
| Marsh | Pike 50, Carp 25, Catfish 25 |

Each fish has a raw and a cooked item (`orvale:raw_<name>`, `orvale:cooked_<name>`), furnace recipe 100 ticks.

## Where it lives

| Part | Where |
| --- | --- |
| Rules: the line (`Line::step`, phases, events), fish tables, XP, sag | `orvale_core::fishing` |
| Splash, ring and bubble particles | `orvale_core::fishing_fx` (the shared `terrane_core::particles`) |
| Bobber and line-segment models | `creatures::humanoid::bobber`, `line_segment` (drawn as crowd figures like arrows) |
| Rod and fish icons, held models | `item_forge::fishing_rod`, `item_forge::fish`; looks in `item_look.rs` |
| Cast, reel, catch, drawing | `terrane_app/src/app/character.rs`, section "The player's fishing" |
| Items, recipe, smelts, rarity, collections | `gameplay/data.rs`, `smelting.rs`, `rarity.rs`, `collection.rs` |

Add a fish: one row in `FISH`, an index in a biome's `pool`, plus a material pair in `data.rs`, a smelt, rarity rows and
collection rows (the tests fail until each exists).

## Checks

Presets `fish_float`, `fish_nibble`, `fish_bite` (seed 7 shore, rod in hand, a held line on the water ahead).

## Not done

The rod tip is estimated from the aim, not read from the held model. The line has no river current drift. Dawn and
dusk bite bonuses, junk catches, bait and rod tiers are not built.
