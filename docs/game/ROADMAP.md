# Orvale: where the game can go next

> **Order of work: see `docs/game/PRIORITIES.md`** (decided by Nate, 10 Dec). The stable render and streaming gate comes
> first, then entities, then underground. The top-5 ranking below is an older proposal and is superseded where they differ.

> **Update 13 Dec 2026:** the entities step of the order of work has started. Landed that day: enchanting, leather armour and
> spears, talismans and sigils, bottled dyes, stained glass, foxes, hares and deer, enemy levels by distance, the Bestiary,
> Hearth Level (cap 100), banners, sign text, stone walls, music, graded rivers and waterfalls. See `VISION.md` "Built on
> 13 Dec 2026". The stability gate (LOD seams, unloading) is still the first priority; graded rivers cost about 28% world
> load on the PC, so perf work on them is open. G14 is partly fixed: VISION is current to 13 Dec.

Status: **proposal, docs only.** Written 10 Dec 2026 for Nate. Nothing here is decided until Nate says so in a
`VISION.md` line or a decision file. Each item says what it is, why it matters, what it depends on, and how we would know
it worked.

Sources are marked [S1] to [S3] (see the end). Anything with no source is my judgement from the repo docs and project
memory, and is marked as such. I did not run the game or read the renderer code for this pass. The bug hunt and the GPU
audit are separate threads.

## Top 5 picks

1. **Measure and fix the frame-time and load budget first.** The creative menu drops the game to 9 to 17 fps on the PC
   (project memory, 9 Dec). Chunk load and map feed still lag (worst map feed about 2.1 s). Every later change needs a number
   to beat. Cost: small to medium. Payoff: the game feels fast, and every other pick gets measurable.
2. **Far terrain as LOD, not a bigger render distance.** Distant Horizons shows the pattern: render far terrain at coarse
   detail, so the view reaches 256+ chunks at low cost [S1]. Orvale already has LOD rings and a crossfade. The next step is
   a coarse far layer that is cheap to draw. This is the biggest single change to "the map feels rich" and "terrain is
   endless". Cost: large. Do it after pick 1.
3. **One UI system: one painter per widget, one type scale, one rule for text.** Nate's ask names inconsistent GUI, cluttered
   text and mixed styling. The docs already show the problem: a second tooltip painter has been caught by drift checks, and
   menu rules live in several files. A single type scale (Marcellus for headings, Spectral for body) and a short list of
   panel parts would fix most of it. Cost: medium. Payoff: fewer one-off fixes, faster new menus.
4. **Processing chains and a recipe book, Create-style.** Create's appeal is visible multi-step processing: crush, press,
   mix, deploy, and each step is a machine you can see and read [S3]. Its JEI integration puts recipes and machine use
   in-game [S3]. Orvale has a crafting grid and a Recipe Book already, and Nate's skill-unlock groups (early unlocks only
   process things) fit this shape well. Cost: medium to large. Payoff: a clear progression path that is readable.
5. **Deepdelve caves and zones, with soft tiers.** Caves are parked (open question 1). Mining is the skill with the most
   room to grow, and the Deepdelve (big cavern, walls with mining faces, a forge and a castle) is the exploration hook that
   modded play leans on. The zone planner plan (`docs/plans/skill-areas.md`) already has the primitives. Cost: large.
   Needs Nate's answer on caves first.

Why this order: picks 1 and 2 are about how the game runs. Picks 3 to 5 are about how it plays. Nate asked for both, but
the play picks are worth little on a game that stutters, and every play pick adds content that the renderer has to draw.

## Where the game is now

### Engine and rendering
- wgpu 30 and egui 0.38 are on main (`crates/terrane_app/Cargo.toml`, `crates/terrane_ui/Cargo.toml`). The older project
  note that says "wgpu pinned to 24" is out of date. Fix it when the rendering-perf note is next edited.
- Streaming has LOD rings, a reveal gate, and a pool that keeps shown ground shown (`streaming-lod` memory, 7-8 Dec).
  Teleports and seed switches were hitching; the 8 Dec render audit cleared the streaming hitch on main 050df11 (PC run).
- Quads: leaves were 56% of quads (5 Dec PC audit) and 915k of 1.63M (6 Dec leaf audit). Leaf cards (#350, #351) and
  volumetric bushes (#343) are the current attempts. The deeper canopy layer is still open.
- Grass: meadow about 52% planted, forest 39%, marsh 56%, desert and beach 3 to 4% (4 Dec, measured on ae2f694). The
  clump proposal is written up but not built.
- Chunk generation: 3,056 chunks cost 32.6 G instructions (7 Dec callgrind). Mesh-side targets are named (`seabed::water_depths`,
  `mesh_padded_opts`). Loading speed is the complaint Nate named.
- Block art is code-generated per face (24 patterns). That is the rule now, and it works without image files.

### Game
- Seven skills: Combat, Mining, Foraging, Farming, Fishing, Enchanting, Carpentry (game-design memory, 6-7 Dec).
  Enchanting is cosmetic for now.
- Live systems: farming, doors for eight woods, crafting grid with shift-click, stat tooltips, armour and equipment slots
  on the profile, Hearthbook skill pages, reforge prefixes, chest and furnace blocks, chain ores.
- Not yet: stairs and slabs wait on widening block ids from u8 to u16. Talismans, caves, Gilded crops and the Deepdelve are
  designed but not built.

### Known problems (from the repo and memory, not a fresh audit)
- Creative menu fps: 9 to 17 fps with the menu open (9 Dec, PC).
- Plant stall of 0.8 to 1.6 s near crops, not located on a Mac span run (open).
- Map feed worst lag about 2.1 s, source not yet found (`streaming-lod`, 8 Dec).
- Mac: egui texture crash fixed in #822; hosted-Mac launch smoke fails with a wgpu out-of-memory error, and no Mac launch
  check exists (9 Dec).
- Most 7-8 Dec visuals (map, armour models, item style, tooltips) are not yet seen on a GPU.
- Doc drift: `docs/game/VISION.md` still says six skills, six buttons, and "spawn is always autumn". Memory says seven skills,
  and spawn follows the seed's biome. One of them is wrong, and Nate should say which. I have not changed VISION.md here.

## Gap list

Rendering and performance
- G1. No frame-time budget written down per scene (menu, village, far view, creative). Add one, and a bench preset for each.
- G2. The menu probably redraws the world each frame (9-17 fps with the creative menu; the cause is not yet confirmed). Cache the backdrop, or dim less of the world.
  The look changes if the backdrop is cached: Nate must OK that.
- G3. Leaves are the biggest quad cost and still have holes at lod 1+ (8 Dec). Needs a GPU check, not just a headless one.
- G4. Load time: chunk gen and meshing dominate. No cache for generated columns beyond the gencache. Measure first, then cache.
- G5. Headless captures use a software renderer (about 3 fps on the cloud box). GPU-only bugs need a PC or Mac run, so the
  pipeline must always end in a GPU check.

GUI and text
- G6. Type scale is not written down. Pick one scale and put it in `docs/game/PLATE_STYLE.md`.
- G7. Tooltips, plates and menus each have their own painter rules. Merge the shared parts into one module before adding
  more (see `docs/kb/PATTERNS.md`).
- G8. Some text is clustered: stat rows, item tooltips with long breakdowns, and the Hearthbook headers. Cap line length and
  use the same row height everywhere.
- G9. Terminology: "Orvale look" is the name; the retired name must not appear in new text (already a rule).

Gameplay and progression
- G10. Skill unlock groups are designed (early unlocks process things) but the level thresholds for tiers still need
  Nate's numbers (open question 2).
- G11. Enchanting has no function. Either give it one or fold it into another skill before players reach it.
- G12. Block ids are u8 until the u16 widening lands. Stairs and slabs wait on it.
- G13. Gilded crops and a second top-tier crop are decided in principle but not designed in detail.

Process
- G14. `VISION.md` and the rendering-perf note are out of date (see above). Keep one source per fact.
- G15. Balance numbers live in several files (`BALANCE.md`, `BUTTONS.md`, memory). One table would help.

## Reference notes

- Distant Horizons is a level-of-detail mod: far terrain is drawn at coarser detail, so the view reaches 256+ chunks with a
  modest cost [S1]. Its own FAQ lists the cost levers as the CPU load setting, distant generation and the graphics preset, and says
  LODs are saved client-side and sent to clients on a server [S1]. Lesson for Orvale: keep far detail as a separate, cheap
  layer, and make the cost adjustable.
- Sodium and Iris: Sodium is the renderer, and Iris loads shader packs on top of it. Iris supports Fabric and NeoForge, not
  Forge, and it warns that some rendering mods are incompatible [S2]. Lesson for Orvale: one stable render path is worth
  more than many options. Shader support is not a goal for now, so the lesson is about keeping the renderer simple and
  predictable.
- Create: automation is a chain of visible machines that process items step by step, plus moving contraptions and
  trains, with JEI showing recipes in-game [S3]. Lesson for Orvale: make each processing step something you can see and
  read, and show recipes in the Hearthbook.

## Suggested next steps (for Nate to choose)

1. Approve the top-5 order, or move one pick up or down.
2. Answer open question 1 (caves) before pick 5 starts.
3. Say which VISION line is right: six or seven skills, and spawn by seed or always autumn.
4. Run the planned PC bench queue, so pick 1 has numbers before code changes.

## Sources
- [S1] Distant Horizons, CurseForge project page: https://www.curseforge.com/minecraft/mc-mods/distant-horizons
- [S2] Iris Shaders, project site (Sodium included, loader and compatibility notes): https://irisshaders.dev/
- [S3] Create mod, community wiki overview: https://create.fandom.com/wiki/Overview
- Repo: `Cargo.toml` pins in `crates/terrane_app/Cargo.toml` and `crates/terrane_ui/Cargo.toml`; `docs/game/VISION.md`.
- Project memory (rendering-perf, streaming-lod, game-design, open-questions), read 10 Dec 2026.

## Known, parked: torn region files on a kill mid-write (9 Dec 2026)

- `crates/terrane_core/src/region.rs`: a normal save appends a batch to the `.trn` file in place. A kill during that write
  can leave a partial batch at the end. The reader keeps the readable part and sets the damaged copy aside, so the game
  loads partly. The whole-file rewrite path uses temp-then-rename but does not `sync_all` before the rename.
- Parked by Nathan's decision: saves don't matter for now. Not redesigned. The fix would be an fsync on the rewrite path and
  a per-batch checksum on the append path, or a rewrite on load when the tail is damaged.
- Verified by reading the code (9 Dec). Not reproduced with a kill test.
