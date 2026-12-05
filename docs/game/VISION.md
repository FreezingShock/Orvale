# Orvale: vision

Status: **living document.** Owner: Nate. Written 5 Dec 2026 from his decisions that day. Update it whenever Nate decides
something about the game's future. Each line keeps the date it was decided. Lines marked **open** need an answer.

The area plans say how each part is built. This file says what the game should be.

## The feel

- A cozy medieval village in autumn, at the origin. The Orvale look: sunset palette, blue-purple shade (never black),
  Marcellus and Spectral type, the cairn mark.
- Everything is close, and the map feels rich.
- An incremental loop: six skill buttons train six skills, each skill has many stats, gear multiplies them, and new areas open
  as skill levels rise.

## The world

- **Spawn is always the autumn village biome, for every seed** (5 Dec). Today some seeds spawn in marsh, snow or desert, so this
  changes world generation at spawn.
- **Rain in spring: yes** (5 Dec). **No snow tint on desert and steppe in winter** (5 Dec).
- Terrain is endless. Each landmark exists once, on every seed (5 Dec: "unique only").
- **A huge open mining area.** Mining faces run along its walls. Landmarks sit around it, such as a forge and a castle (5 Dec).
- **Fields and barns.** Several fields at different heights, with barns in several different colours. It should look as
  natural as possible (5 Dec).
- **Grass.** Lots of it. Density in the style of Minecraft's grass, made fast enough for many chunks (5 Dec). The leaves
  overhaul is its own plan.
- **Villagers are ambient only**, not saved (5 Dec). The village will change heavily, so village-life details are dropped for now.

## Skills and progression

- Six skills, driven by six buttons: Farming, Foraging, Mining, Combat, Fishing and General. Each skill has many stats
  (`docs/plans/skill-stats.md`, PR #335, replaces the old 50-stat design in PR #95).
- **Unlocks come in groups at low levels**, so a new player learns the processing steps one group at a time. Progression
  should make sense, and every level should be reachable by play (5 Dec).
- **No cap** (5 Dec, "yep no cap"). **Open:** Nate's answer was short. Confirm what it applies to (skill levels, stats, or
  gear) before a plan depends on it.
- **Tool tier does not change swing speed** (5 Dec).

## Items, gilding and talismans

- **Gilded items.** Nate likes gilding, and wants gilding in different colours (5 Dec).
- **More material ideas.** Keep proposing new materials from fruit, vegetables and exotic things (5 Dec, "keep hypothesizing").
  **Open:** Nate's item 4 reads as "get another", so confirm what he wants next.
- **Talismans** can be carried in three places: anywhere in the pack, in a talisman slot, or in the talisman bag in the hub (5 Dec).
- Drops carry their skill and attribute, and the drop tooltip shows them (W05).

## Music and sound

- **Many custom songs**, each a couple of minutes long. They come in slowly, over time, and are chosen by environment and game
  mode (5 Dec). The reference is Minecraft's music and soundtrack.
- **Music plays constantly**, not only in menus (5 Dec).
- **Open:** whether music is on by default, and which loop comes first. The first loop is an autumn one.

## Interface and process

- **Quality presets: three** (5 Dec).
- **Every merge to main gets a version number**, shown in the launcher news panel (5 Dec).
- Layout and look details live in `docs/game/HEARTHBOOK.md` and `docs/game/BUTTONS.md`. This file does not repeat them.

## Decided against

- Snow tint on desert and steppe in winter (5 Dec).
- Tool tier changing swing speed (5 Dec).
- Saved villagers (5 Dec).
