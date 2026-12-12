# Creatures

Nate's picks (12 Dec 2026, thread "Build zombies, skeletons and sheep"). Sheep came first, with the whole loop.
Zombies and skeletons come next, in later PRs from the same thread.

## Code

| Part | Where |
| --- | --- |
| Bodies: box collision, gravity, step up one block, swimming, knockback, ray against a box, ledge probe | `terrane_core::entity` (engine, generic) |
| Coarse model for distance (2x2x2 voxels merged) | `terrane_core::anim::Rig::coarse` |
| Drawing many figures: two levels of detail, culling, blob shadows, hit flash, health bars, damage numbers | `terrane_app::crowd` |
| The creatures: herds, spawning, AI, hits, shears | `orvale_core::creatures` (`mod.rs`, `sheep.rs`, `spawn.rs`, `look.rs`, `damage.rs`) |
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

`mobbench` (4-core cloud box, 12 Dec): 12 sheep cost 1.6 µs a frame on average, 48 cost 6.0 µs. The coarse model
draws an eighth of the voxels past 22 blocks. Nothing is drawn past 96 blocks or behind the camera. Shadows only
within 40 blocks.

## Coming next (this thread)

- Zombie: 60 health, hits for 8. Skeleton: 45 health, real arrows you can see and dodge, 10 damage, keeps 6 to 10
  blocks away and strafes.
- Both spawn at night on the surface or in darkness, outside the plaza and village, at least 60 blocks from spawn.
  Caps of 6 zombies and 4 skeletons within 48 blocks. They burn and die at sunrise. No drops, Combat XP only.
- Their hits go through Ward, Defense and Fall Guard.
