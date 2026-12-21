# Creatures

Nate's picks (12 Dec 2026, thread "Build zombies, skeletons and sheep"). Sheep came first, with the whole loop
(#1065); zombies and skeletons followed.

## Code

| Part | Where |
| --- | --- |
| Bodies: box collision, gravity, step up one block, swimming, knockback, ray against a box, ledge probe | `terrane_core::entity` (engine, generic) |
| Coarse model for distance (2x2x2 voxels merged) | `terrane_core::anim::Rig::coarse` |
| Drawing many figures: two levels of detail, culling, blob shadows, hit flash, health bars, damage numbers | `terrane_app::crowd` |
| The creatures: herds, spawning, AI, hits, shears | `orvale_core::creatures` (`mod.rs`, `sheep.rs`, `spawn.rs`, `look.rs`, `damage.rs`) |
| Hostile levels and what they scale; kill drop tables with level conditions | `orvale_core::creatures::level`, `orvale_core::creatures::drops` |
| Glue: world view, strikes, abilities, wool, sounds, `/summon` | `app/frame.rs` (creature section), `character.rs`, `input.rs`, `chat_keys.rs` |

Creatures are fine voxels (0.1 block) on the same rig and `actor::Frame` path as the dwarf. They think on a fixed
1/30 s tick. Ones more than 32 blocks away think every third tick. They are never saved: they come back from the seed.

## Sheep

- 20 health. Walks at 1.1 blocks per second, runs at 3.4 when it flees. 2 Combat XP per kill.
- Herds of 2 to 4 sheep. Each 32-block cell of the world may hold one herd (34% of cells), at a spot and size picked
  from the seed. A herd only appears on grassy ground: Meadow, Forest, Autumn, Steppe, Highland and Pine Forest.
  Never in desert, at sea, or within 18 blocks of the plaza. In a forest the herd stands on the forest floor.
- Spawning looks every second for herd cells within 56 blocks. A creature 80 blocks away is removed. A herd that lost
  sheep comes back smaller until 5 minutes have passed.
- Caps: 12 sheep at once and 48 creatures in all.
- Behaviour: wanders, grazes, glances round and calls now and then. Loose herds: a sheep more than 6 blocks from its
  herd walks back towards it. Steps up one block, never walks off a drop over 3.5 blocks, keeps out of water.
- Hit: it flashes red, gets knocked back and runs. Herd mates within 10 blocks scatter too.
- A player holding wheat within 10 blocks draws sheep; they stop about 2 blocks away.
- Fleece: cream (60%), grey (18%), brown (17%), and a rare dusk blue-purple (5%). Dyeing comes later.

## Wool

- Shears (iron, 2 iron bars) on a sheep: 1 to 3 wool. The sheep is shorn. While it grazes, each graze has a 34% chance to
  regrow the fleece.
- A kill drops 1 or 2 wool, none if it was shorn.
- Bushes no longer drop wool.

## Damage

Melee hit = (5 + weapon power) x (1 + Strength / 100), and x (1 + Crit Damage / 100) on a crit (Crit Chance rolls).
Only Fight tools add weapon power. Melee reaches 3.5 blocks and needs the creature under the crosshair; a block in front
stops it. Knockback is 5 (2 more on a crit). Sword abilities hit with their own damage (Frostfall 240, Arclight Cleave
180, Wildstep 150), scaled by Strength, never crit, and knock back 8. Frostfall hits all round; the others hit a cone
in front.

## Performance

`mobbench` (4-core cloud box, 12 Dec): 12 sheep cost 1.6 µs a frame on average, 48 cost about 6 to 9 µs, and a
night fight (12 sheep, 6 zombies, 4 skeletons shooting) costs 3.1 µs. The coarse model
draws an eighth of the voxels past 22 blocks. Nothing is drawn past 96 blocks or behind the camera. Shadows only
within 40 blocks.

## Zombie and skeleton

- **Zombie:** 60 health, 8 Combat XP. A Delver lost to the deep: faded blue tunic, moss-grey skin, ember eyes. It
  notices a player it can see within 24 blocks, or hears one within 10 through a wall, and walks at them at 2.6 blocks
  a second (a sprinting player outruns it). Close in, it raises both arms and brings them down: 8 damage, a push of 5
  blocks a second, a swing every 1.1 s. Blocked for half a second, it tries a way round for 1.2 s. It gives up past
  34 blocks.
- **Skeleton:** 45 health, 10 Combat XP. Bone-cream with pale teal sockets and a bow. It notices a player it can see
  within 20 blocks and keeps 6 to 10 blocks away: it backs off when closer, comes in when further, and strafes from
  side to side in between, switching every 1.4 to 3 s. It draws for 0.9 s, then shoots, then waits 1.9 to 2.7 s.
- **Arrows:** real projectiles at 24 blocks a second under gravity (16 blocks a second squared), aimed on the low arc
  at where the player will be, but only half way, with a little spread. A player who strafes or jumps can dodge
  them. An arrow does 10 damage and pushes 2.5 blocks a second. It sticks in blocks for 4 s.
- **Hits on the player** go through Ward, then Defense, then the health bar (the same path as falls). The push is a
  real knockback, so a push off a ledge lands as a fall, with Fall Guard.
- **Spawning:** at night (daylight under 0.3), one try per kind each second, 22 to 44 blocks from the player, on dry
  open ground. In darkness (three or more blocks under the generated surface, under a roof of three blocks) at any
  hour; that waits for caves. Never within 60 blocks of spawn, which keeps the plaza and the village clear. Caps: 6
  zombies and 4 skeletons. The cap counts every one alive, so it always holds within 48 blocks of the player.
- **Sunrise:** under open sky while daylight is over 0.4, a hostile catches fire and burns away within 5 s. Shade
  (a roof, a tree crown) and water keep it alive.
- **Drops (Nate, 13 Dec):** zombies 0-2 Rotting Flesh and Tattered Cloth (40%); skeletons 1-2 Bone and 0-2
  Arrows; both a rare Ember (2%) from Lv. 10 up. Combat XP as before. Bestiary Magic Find can double each drop
  (docs/game/BESTIARY.md).
- **Crowds:** overlapping bodies push apart a little each tick.
- `/summon zombie [n]`, `/summon skeleton [n]` (cheats).

## Feel (creature polish, 12 Dec)

- **Flinch:** every hit rocks the body back, snaps the head back and squashes the figure a little, easing out over
  0.38 s (`look::flinch`, `Gait::hurt`), on top of the red flash and the knockback.
- **Stagger:** a hit zombie stops thinking and walking for 0.26 s, a skeleton for 0.34 s, with a loose grip so the push
  carries. Sheep do not stagger, they bolt. Timers pause while it staggers, so a hit also delays the swing or the shot a
  little. Damage, health and speeds are unchanged.
- **Hit chips:** a spray of chips in the creature's own colour (fleece, tunic, bone) on every hit, more and higher on a
  kill, plus bright sparks on a crit (`fx::hit_chips`, the one particle system).
- **Death:** it speeds up as it topples, lands a little past flat and settles (`look::fall`). The zombie falls straight
  back with its arms flung up. The skeleton goes down on its side with the skull lolling and the limbs loose.
- **Zombie walk:** a shamble: the right leg drags, the body leans into the hunt, and the blow throws the body forward as
  the arms come down.
- **Skeleton shot:** a glint at the bow 0.35 s before the arrow leaves (`Event::Nock`), then the bow arm kicks and the
  string hand snaps back. Arrows leave a faint mote trail (`Event::Trail`) so their path reads against the sky. Speed,
  lead and spread are unchanged.
- **Sheep:** grazing has a chew and now and then a tug that lifts the head. Fleeing sheep bound: longer reach, higher bob,
  head thrown up.

## Sounds

From the sound thread's creature set (`sound::Creature`): calls (bleat, groan, rattle), hurt and death for each
kind, shears, bow, arrow hit and the burn. Panned across the view and quieter with distance, silent past 40 blocks.
Nobody has heard them on real speakers yet.

## Hares and deer (13 Dec 2026)

Nate's picks: add hares and deer; drops are hide, antler and meat, and the meat can be cooked. No Scarab for now.

- **Where:** they share the sheep's herd slots. The slot's salt and the biome under it pick the species
  (`creatures::species`): Pine Forest 60% deer and 10% hares, Highland 45% and 15%, Forest and Autumn 30% and 15%,
  Steppe 5% and 40%, Meadow 30% hares and no deer. The rest are sheep. Hare herds are 1 to 2, deer herds 1 to 3.
  Caps: 12 sheep, 8 hares, 8 deer (48 creatures in all).
- **Hare:** 8 health, 1 Combat XP, walks 1.3, bolts at 5.6 blocks a second. Skittish: it runs once a player comes within
  about 5 to 7 blocks (each hare has its own nerve). Bounds with the front legs together, then the hind pair.
- **Deer:** 40 health, 4 Combat XP, walks 1.3, runs 5.0. Runs once a player comes within about 9 to 13 blocks. Branched
  antlers in fine voxels.
- **Drops** (on a kill, none from a shorn-style variant): deer give 1 to 2 Hide, 0 to 2 Antler and 1 to 3 Raw Venison.
  Hares give 0 or 1 Hide and 1 to 2 Raw Rabbit.
- **Cooking:** a furnace smelts Raw Venison to Cooked Venison (120 ticks) and Raw Rabbit to Cooked Rabbit (100 ticks).
  There is no eating yet, so cooked meat is an item only.
- **Sounds:** hares are silent, deer reuse the sheep's call, hurt and death until the sound thread gives them a voice.
- `/summon hare`, `/summon deer`; capture preset `mob_wild`.

## Levels (13 Dec 2026, Nate's picks)

Every creature has a level from Lv. 1 to Lv. 100, set once when it spawns: zombies and skeletons by the table below, sheep,
hares, deer and foxes by the same distance rule with the passive table (15 Dec).

- **Where it comes from.** The flat distance from the world origin (the spawn plaza). Inside 60 blocks it is Lv. 1;
  past that the smooth level rises one per 30 blocks, so Lv. 10 is about 330 blocks out, Lv. 50 about 1,530 and Lv. 100
  about 3,030. Each creature strays from that smooth level by up to about two levels either way (a triangular roll:
  most land within one), hashed from the block it spawns on and the seed, so levels feel like a natural range and the
  same spot always gives the same levels. Ground far past Lv. 100 always rolls 100.
- **What it scales** (`level::Scale`, one table): health +4% a level (Lv. 100 zombie about 298 HP), damage +2.5% a
  level (zombie blow and skeleton arrow; Lv. 100 zombie about 28, arrow about 35), Combat XP and the XP orbs +3% a
  level, move speed up to +15% at Lv. 100, skeleton reload up to 20% shorter at Lv. 100. Burning in daylight takes the
  same share of health at any level.
- **Passive creatures (15 Dec).** `level::Scale::passive`: health +2% a level (Lv. 100 deer about 2.98 times its health),
  Combat-style XP +3% a level (the same as hostiles), and drops +0.5% a level, Fortune-style: a drop count `n` becomes
  `n * (1 + 0.005 * (Lv - 1))`, the whole part guaranteed and the fraction the chance of one more (`drops::fortune`,
  `drops::fortune_count`; wool too). Lv. 100 averages about 1.5 of each drop. Speed, damage and the visual size do not
  change for passives. Lv. 1 draws nothing extra, so old rolls are unchanged. Hostile drops are unchanged.
- **Nameplate.** "Lv. 12 Zombie": the tag is in the pixel number font (Jersey 10), coloured by band: cream 1-24, gold
  25-49, orange 50-74, red 75-100 (`level::tag`). Passive nameplates show it too. The engine's `crowd::Bar` takes a
  generic `tag` (text and colour).
- **Testing.** `/summon <creature> [count] [level]` sets a level for every creature. Capture presets `mob_levels`
  (hostiles, one of each band) and `mob_levels_passive` (sheep Lv. 1, hare Lv. 24, deer Lv. 51, fox Lv. 88).
- **Spawn eggs.** None exist in the repo yet, so nothing to change there.

## Drops

`creatures::drops` holds one table of `Rule`s per kind: an item key, a count range, a chance, and a `When` (min and
max level today; biome, time of day or weapon go there later with an always-true default). `Struck.loot` carries what a
kill rolled; the app drops each entry as an item. Deer and hares moved onto the table unchanged; wool stays in the
creature code (fleece colour, shorn). Hostiles drop Rotting Flesh, Tattered Cloth, Bone and Arrows, and Ember is the first level-gated row (Lv. 10+). A
level-gated drop is one row, for example in `SKELETON`:

```rust
Rule::sometimes("orvale:some_talisman", 0.02).only(When::level(20)),
```

A rule whose conditions fail draws no random number, so adding a gated row never changes the other rows' rolls below
its level. The tests in `drops.rs` prove the gate with a hidden test table.

## Foxes (13 Dec)
Fox: 16 HP, skittish 10, cap 6, herds of 1-2 in PineForest/Forest/Autumn (some Highland/Steppe). Calm foxes creep at hares within 9 blocks and pounce; the hare bolts unharmed. Drops 60% one hide (`drops::FOX`). Preset `mob_fox`. Code: `sheep::fox_hunt`, `look::fox`, `fox_share` in creatures/mod.rs.

### Maple Spruce foxes (15 Dec)
Same `Kind::Fox` (shared drops and Bestiary entry), a fox-only coat `Fleece::Maple`: deep russet with plum-purple stockings, not in `Fleece::ALL` so sheep never get it. Maple Spruce Forest holds 40% fox slots, and fox herds there are all Maple. Grassy biomes now include MapleSpruce, so sheep appear there too. Preset `mob_fox_maple` puts the red foxes on the left beside the maple ones. Not seen on a GPU. Code: `fox_coat`, `fox_share`, `look::fox`, `LookKey::index` (three fox models).

## Chickens and pigs (15 Dec)
Two passive farm kinds, built like the sheep, hare, deer and fox (same herd slots, AI, levels from #1413, Bestiary Wild family).
- Chicken: 6 HP, skittish 6, cap 10, herds up to 4, fine voxels at 0.055 (about 0.6 blocks). Three hens (white, brown, speckled grey; `Fleece::Cream/Brown/Grey`). Wings beat when it flees. Drops 1 raw chicken, 1-2 feathers, 40% egg.
- Pig: 20 HP, skittish 5, cap 8, herds up to 3, voxel 0.085 (about 1 block long). Drops 1-3 raw pork, 30% hide.
- Spawns: after the fox roll, `farm_share(biome)` hands some of the remaining sheep slots to pigs and chickens (Meadow 20/25, Forest 20/10, Autumn 15/10, MapleSpruce 10/5, Steppe 5/15, PineForest 5/0 percent).
- Items (items only, no eating): raw/cooked chicken, raw/cooked pork (furnace), egg. Glyphs E0A7 (chicken), E0A8 (pig). Sounds `chicken_*`, `pig_*` (keys continue at `K_CREATURE_MORE`, `limit::KEYS` 232). Preset `mob_farm`, `/summon chicken|pig`.
- Not seen on a GPU; wing spread sign, pig leg stance and the sounds are unverified.

## Farm animals and paddocks (21 Dec 2026)

- **One table:** `creatures::livestock::LIVESTOCK` has a row per farm kind: what it eats and what it gives (`Fleece`,
  an `Item` after a delay, or `Nothing`). Sheep, chickens and pigs are in it. A cow or a goat joins with a `Kind`, a row
  here, and a name in `garden_layout::livestock::PADDOCKS`; the feeding and laying code does not name kinds.
- **Feeding:** right-click a farm animal with wheat (one wheat used outside Creative). A fed sheep's fleece grows back at
  once; a hen lays an egg five seconds later (`Event::Laid`); a pig leaves a Fertilizer 8 s later. An animal stays full 90 s.
- **Pens:** `Creatures::set_pens` takes `PenSpec`s (middle, floor, radius, animals). Animals of a pen are stocked while
  the player is near, keep to the pen's middle (`Creature::home`), and come back after being killed once the player
  returns. The app sets the Garden's pens (`garden_layout::livestock::pens`) in the Garden and none elsewhere.
- **Paddock:** `garden_layout::livestock` is a fenced 9 by 9 yard (`Kind::Paddock` site, r 6) with a gate, hay, a trough,
  a pool with a lantern and a lean-to. It stands at (-60, 92), south of the west barn, on the barn's floor level.
- **Capture:** a view named `pens...` in `tools/snap.sh` lets the pens stock and run.
