# Creatures: sheep first, then zombies and skeletons

Status: Decided (Nate's answers to 12 questions, 12 Dec 2026 02:17 UTC, thread "Build zombies, skeletons and sheep")

## Decision
- Order: sheep first with the full loop (spawn, AI, hits, drops, health bars), then zombie and skeleton.
- Plain names: Zombie, Skeleton, Sheep.
- Wool: a kill drops 1 to 2; Shears give 1 to 3 and the fleece regrows while grazing; bushes stop dropping wool.
- Fleece in natural shades (cream, grey, brown, rare dusk blue-purple). Dyeing later.
- Hostiles drop nothing, Combat XP only. Skeleton arrows are real, visible and dodgeable (Nate left this open; my pick).
- Movement is local steering: step up one block, no ledge drops, re-route when stuck. Skeletons keep 6 to 10 blocks
  away and strafe. Hostiles burn and die at sunrise.
- Sheep: loose herds, graze, flee when hit, follow a player holding wheat. Herds of 2 to 4 in grassy biomes,
  deterministic per 32-block cell, respawn timer.
- Hostile spawning: night surface or darkness, outside plaza and village, 60+ blocks from spawn; caps 6 zombies and
  4 skeletons within 48 blocks.
- Numbers: zombie 60 health, hit 8; skeleton 45 health, arrow 10; sheep 20 health.

## My calls
- Engine gets the generic parts (`terrane_core::entity`, `Rig::coarse`, `terrane_app::crowd`); the game owns kinds,
  AI and spawning (`orvale_core::creatures`).
- Creatures are not saved; they come back from the seed. Caps 12 sheep, 48 creatures.
- Health bars and damage numbers above a creature show for 4 s after a hit or while it is aimed at.
- `/summon sheep [n]` (cheats) for tests.

## Part 2: zombie and skeleton (my calls)
- Zombie: notices by sight within 24 blocks or through walls within 10; runs 2.6 b/s; swing 8, every 1.1 s, push 5;
  steps round a block for 1.2 s after 0.5 s stuck; may step down 2 blocks while hunting (1 otherwise).
- Skeleton: notices by sight within 20; keeps 6 to 10 blocks, strafes; draw 0.9 s, reload 1.9 to 2.7 s.
- Arrows: 24 b/s, gravity 16, low arc, half lead plus spread so strafing dodges; 10 damage, push 2.5; stick 4 s.
- Caps count every hostile alive (stricter than "within 48", same result near the player, no night-long growth).
- Burning: open sky and daylight over 0.4; dies within 5 s; shade and water save it. Hostiles hunt only a survival
  player who is alive and not in a menu.
- Darkness spawning needs a spot three blocks under the generated surface with a three-block roof: waits for caves.
