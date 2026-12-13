# Orvale: vision

Status: **living document.** Items 4 and 6 of 5 Dec are now decided (see below). Owner: Nate. Written 5 Dec 2026 from his decisions that day. Update it whenever Nate decides
something about the game's future. Each line keeps the date it was decided. Lines marked **open** need an answer.

The area plans say how each part is built. This file says what the game should be.

## The feel

- A cozy medieval village in autumn, at the origin. The Orvale look: sunset palette, blue-purple shade (never black),
  Marcellus and Spectral type, the cairn mark.
- Everything is close, and the map feels rich.
- An incremental loop: skill buttons train seven skills (Combat, Mining, Foraging, Farming, Fishing, Enchanting, Carpentry;
  6 Dec), each skill has many stats, gear multiplies them, and new areas open as skill levels rise.

## The world

- **Spawn biome is picked by the seed, and the spawn village is themed to it** (6 Dec, supersedes the 5 Dec "always autumn" line).
  Landmarks still exist once.
- **Rain in spring: yes** (5 Dec). **No snow tint on desert and steppe in winter** (5 Dec).
- Terrain is endless. Each landmark exists once, on every seed (5 Dec: "unique only").
- **A huge open mining area.** Mining faces run along its walls. Landmarks sit around it, such as a forge and a castle (5 Dec).
- **Fields and barns.** Several fields at different heights, with barns in several different colours. It should look as
  natural as possible (5 Dec).
- **Grass.** Lots of it. Density in the style of Minecraft's grass, made fast enough for many chunks (5 Dec). The leaves
  overhaul is its own plan.
- **Villagers are ambient only**, not saved (5 Dec). The village will change heavily, so village-life details are dropped for now.

## Skills and progression

- Seven skills, driven by skill buttons: Combat, Mining, Foraging, Farming, Fishing, Enchanting and Carpentry (6 Dec). Each skill has many stats
  (`docs/plans/skill-stats.md`, PR #335, replaces the old 50-stat design in PR #95).
- **Unlocks come in groups at low levels**, so a new player learns the processing steps one group at a time. Progression
  should make sense, and every level should be reachable by play (5 Dec).
- **No cap on double-drop chances** (5 Dec, decided). This covers Double Ore, Crop, Log and so on. Above 100%, a drop gets one
  guaranteed extra drop, and the remainder is a chance at another. Skill levels and stats are not capped by this.
- **Tool tier does not change swing speed** (5 Dec).

## Items, gilding and talismans

- **Gilded as a crop family** in several colours (5 Dec, decided). Gilded Maize is the first top-tier crop.
- **Another top-tier crop** beside Gilded Maize, drawn from fruits, vegetables or exotic plants (5 Dec, decided). Propose one
  and keep proposing: Nate wants the list to grow.
- **Talismans** can be carried in three places: anywhere in the pack, in a talisman slot, or in the talisman bag in the hub (5 Dec).
- Drops carry their skill and attribute, and the drop tooltip shows them (W05).

## Music and sound

- **Music format: code first** (5 Dec, decided). Songs are score data written in Rust. No audio files for now. Recorded tracks may come later.
- **Many custom songs**, each a couple of minutes long. They come in slowly, over time, and are chosen by environment and game
  mode (5 Dec). The reference is Minecraft's music and soundtrack.
- **Music plays constantly**, not only in menus (5 Dec).
- **Built (13 Dec):** twelve original tracks in `orvale_core::music`, on by default at the Music slider (60%). Title, night,
  dawn, creative and one per biome family; 25 to 70 s of quiet between tracks; a biome or mode change never cuts a track.
  Listening files: `/mnt/project-files/music/`. Unheard by Nate so far: tune by ear.

## Built on 13 Dec 2026

Features that landed in one day. Details live in the area docs and the Codex. Numbers marked as defaults are mine, not yet
Nate's, and none of it was judged by eye on a GPU unless a session log says so.

- **Enchanting**: enchantments, an enchanting table that only enchants (no anvil combine or repair) and grants Enchanting XP.
- **Gear**: leather armour set, spears and new weapon variants; talismans with sigils by family.
- **Dyes** are pouches or bottles, not powder (Nate's pick), with flowers, carpets and stained glass.
- **Creatures**: foxes, hares and deer (hide, antler and meat are plain items), and **enemy levels** 1 to 100 by distance
  from spawn, scaling health and damage with hooks for level-gated drops.
- **Bestiary** page in the Hearthbook with tiers and Magic Find. **Hearth Level** caps at 100, with prefix colours every ten.
- **Building**: banners with a glyph menu, signs with four lines of text, thicker stone walls, polished andesite, granite and
  diorite, stone bricks.
- **World**: graded rivers, waterfalls, Maple Spruce and Cherry Blossom biomes.
- **Music**: see "Music and sound" above.

## Interface and process

- **Quality presets: three** (5 Dec).
- **Every merge to main gets a version number**, shown in the launcher news panel (5 Dec).
- Layout and look details live in `docs/game/HEARTHBOOK.md` and `docs/game/BUTTONS.md`. This file does not repeat them.

## Decided against

- Snow tint on desert and steppe in winter (5 Dec).
- Tool tier changing swing speed (5 Dec).
- Saved villagers (5 Dec).
