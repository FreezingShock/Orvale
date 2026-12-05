# Orvale: roadmap for next week (written 5 Dec 2026)

Status: **plan only.** No workstream has been started from it. Audit of today's merges: `docs/AUDIT_2026-12-05.md`.
Each workstream has its own file, `docs/plans/W01-…` to `W13-…`, written so a Haiku thread can run it alone.

**Vision:** where the game should go is in `docs/game/VISION.md` (living, updated from Nate's decisions). Read it before planning.

## 1. Answer first

- **Main is green where it can run here.** `cargo test --release -p terrane_core -p orvale` passes on Linux. `terrane_app`
  and `orvale_game` pass `cargo check` (after installing ALSA headers in the container). Nothing has been seen running
  on a GPU, Windows or macOS.
- **One real bug found and fixed in this PR:** the `hud_grid` capture preset still used the old bare key `oak_log`
  after save format 2 renamed keys to `orvale:` ids (#319). The preset's grid was empty. Fixed in `frame.rs`.
- **Most of today's visual work has not been looked at on a GPU.** That list is W03, and it should run first on the PC,
  because it decides which of the other plans start from bad ground.
- **Thirteen workstreams in four waves.** Each wave has at most four threads, and no two threads in a wave own the same
  file. Section 4 lists who owns what.

## 2. What is still open when this was written

| PR | What | Status |
| --- | --- | --- |
| #323 | Update-open-prs: "no new commits" counts as current | Auto-merge on, checks running |
| #284 | `cullcount` bin: face and overdraw counts | Auto-merge on, checks running. W12 needs it |
| #274 | Shore memo hashed with a cheap mix | Auto-merge on, checks running. W04 touches `terrain.rs`, so wait for it |
| #324 | Stability and speed plan (`docs/plans/stability-next.md`) | Docs only, open. W04 uses it, does not repeat it |
| #250 | Mac updater: rebuild stale game | Not auto-merge. Needs Nate |
| #95 | Stat and gear loop design doc | Draft. W13 waits for it to merge and for Nate's sign-off |
| #76 | Fine water under coarse ground | Draft, no owner named. Leave alone |

## 3. Standard steps (every workstream)

These are not repeated in each file. Each file lists only what is specific to it.

1. **Read first:** `CLAUDE.md`, the row for your area in `docs/INDEX.md`, the area section in `PITFALLS.md` and the
   "Repo and parallel threads" section. Then the docs named in your file.
2. **Branch from fresh `origin/main`** as `claude/<workstream-slug>`. Check the open PR list first. If a PR owns one of
   your files, stop and tell the coordinator.
3. **Edit only the files in your "Owns" list.** Need another file? Message the coordinator and wait for the owner.
4. **Build and test:**
   - `cargo test --release -p terrane_core -p orvale`
   - `cargo test -p terrane_core --test boundaries` (no new `KNOWN_BREAKS` entries)
   - `cargo check -p terrane_app -p orvale_game` (and build on Windows and Mac through CI)
   - `cargo run --release -p orvale --bin digest` for seeds 7, 2026 and 1 if anything near generation changed. The digests must not change.
5. **Visual change:** add or use the capture presets in the file, run them with `TERRANE_CAPTURE=preset:<names>`, and look
   at every PNG yourself. Say in the PR which checks need a GPU, because a headless Linux capture can miss GPU-only bugs.
6. **Bench** where a file says so: `bench`, `parbench`, `propbench` or `regionbench`. Write down the seed and the core
   count. Ship a speed change only if it gains more than 5 percent.
7. **Log the session:** `memory/sessions/2026-12-DD-<slug>.md` with Made, Verified (and how), Not verified, Next. A
   decision that changes gets a file in `memory/decisions/`. Both go in the same PR.
8. **PR:** open it as a draft, then mark it ready and turn on squash auto-merge (`docs/WORKFLOW.md`). Use the PR body template
   and attribution lines from the project instructions.

## 4. Waves and file ownership

Each wave can run in parallel. A later wave starts when the earlier one has merged.

| Wave | File | Workstream | Owns (files) | Waits for |
| --- | --- | --- | --- | --- |
| 1 | `W01-ids-part-2.md` | Items and content ids, part 2 | `terrane_core/src/ids.rs`, `orvale/src/ids.rs`, `orvale/src/catalog.rs`, `orvale/src/save/codec.rs` | Nothing |
| 1 | `W02-button-hub-save.md` | Button hub: save, tiers, chimes call sites | `orvale/src/buttons/*`, `terrane_app/src/app/character.rs`, `docs/game/BUTTONS.md` | Nothing |
| 1 | `W03-pc-gpu-checks.md` | GPU and PC checks for landed work | None (writes a session log only) | Nothing. Needs the PC |
| 1 | `W04-cold-gen-meshing.md` | Cold generation and meshing speed | `terrane_core/src/world.rs`, `mesh.rs`, `terrain.rs` | #274 and #324 merged |
| 2 | `W05-drops-skills-attributes.md` | Drops carry skills and attributes | `orvale/src/gameplay/loot.rs`, `rarity.rs`, `stat.rs`, `item.rs` | W02 (for the skill data) |
| 2 | `W06-pack-storage.md` | Pack and storage polish | `terrane_app/src/hud/pack.rs`, `hud/model.rs`, `hud/tip.rs`, `orvale/src/gameplay/inventory.rs` | W03 results |
| 2 | `W07-crafting-recipes.md` | Crafting and Recipe Book | `orvale/src/gameplay/recipe.rs`, `gameplay/data.rs`, `terrane_app/src/hud/craft.rs` | W03 results |
| 2 | `W08-sounds.md` | Sounds: chimes, pickup, craft | `orvale/src/sound/*` | Nothing |
| 3 | `W09-hearthbook.md` | Hearthbook skills and layout | `orvale/src/hub/*`, `docs/game/HEARTHBOOK.md` | W02 and W06 |
| 3 | `W11-plant-stall.md` | Plant stall near crops (0.8 to 1.6 s) | `terrane_props/*`, `orvale/src/placement.rs` | W03 (the PC run that shows it) |
| 3 | `W12-overdraw-ab.md` | Overdraw A/B with `cullcount` | `terrane_core/src/bin/cullcount.rs`, a toggle in `terrane_app/src/render/` | #284 merged |
| 4 | `W13-oak-chain.md` | First slice of the stat and gear loop: the Oak chain | `orvale/src/gameplay/reforge.rs`, `gameplay/stat.rs` (after W05) | #95 merged, Nate's sign-off, W05 merged |

**Not written here, owned by its own thread:** the **leaves overhaul** (immersion). The coordinator asked for it
to be planned in its own thread. It is not in these waves, and it must not edit `terrane_props` or the leaves code
until that plan is approved.

**Shared-file rule.** `hud/model.rs` is owned by W06. W07 needs a change there, so it asks the coordinator first.

## 5. Order of work

1. **Wave 1 first.** W03 runs on the PC the same day it is started, so the PC results are back before Wave 2 begins.
2. **W04 waits** for #274 and #324. It is the only Wave 1 workstream that touches the generation code.
3. **Wave 3's W11 waits for W03.** The plant stall needs a real GPU run to confirm it.
4. **W13 is last** and is gated. Do not start it until Nate has signed off the stat and gear design.

## 6. Decisions Nate needs to make (a few, not many)

Answered by Nate on 5 Dec, so these are settled:

- **Force the autumn village biome at spawn for every seed.** Spawn is currently marsh, snow or desert on some seeds.
- **Rain in spring: yes.** No snow tint on desert and steppe in winter.
- **Music: open.** Off by default, one autumn loop first. Nate is not sure yet.
- **Version tag on every merge to main** (for the launcher news panel): yes.
- **Quality presets: three.**
- **Tool tier does not change swing speed.**
- **Villagers are ambient only, not saved.** The village will change heavily, so W10 (village life) is dropped.

Still open:

1. **Button hub tier thresholds** (W02). The proposed numbers are not yet approved.
2. **Stat and gear sign-off** (W13). The design doc is #95. Nate approves it before any code.
3. **Stat model** now follows the button line: 6 skills, each with many stats (`docs/plans/skill-stats.md`, PR #335). Needs reconciling with W05 and W13 once merged.

## 7. Cost notes

- Waves 1 and 2 use the most agent time. Wave 3 is smaller. The checks in W03 cost almost nothing, because they are presets
  run on the PC.
- Each file is written to be run once. If a thread needs more than one pass, it should say why in its session log.

## 8. Nate's 5 Dec items, folded in

Nate's list, with where each one goes. The area threads write their own plans, so this table only points to them.

| Item | What Nate wants | Where it lives |
| --- | --- | --- |
| 1 | Huge open mining area, mining faces on the walls, landmarks such as a forge and a castle | World area plan (world-immersion, coordinator-named). Landmarks are unique (item 2) |
| 2 | Landmarks unique only | `VISION.md`, World |
| 3 | Several fields at different heights, several coloured barns, as natural as possible | World area plan (world-immersion) |
| 4 | Gilded as a crop family in several colours, another top-tier crop beside Gilded Maize from fruit, vegetables or exotic plants | `VISION.md` (decided) and the skill-areas plan |
| 5 | Talismans in the pack, a talisman slot, or the hub talisman bag | Button hub v2 (PR #325) and the Pack plan (W06) |
| 6 | No cap on double-drop chances; above 100% one guaranteed extra drop plus a chance at another | `VISION.md` (decided). Applies to W05 drop rolls |
| 7 | Grouped unlocks at low levels, progression that makes sense | Skill-stats (PR #335) and the skill-areas plan |
| 8 | Lots of grass, Minecraft-style density, performant | Foliage and grass plans (grass-spec). Not in W-files |
| 9 | Many custom songs by environment and game mode, arriving slowly, playing constantly, Minecraft as reference | Sound plan (W08 covers the keys; the music plan is its own, open) |
| 10 | Close PR #95, keep `VISION.md` updated | Done: #95 closed with a comment. `VISION.md` written |

Changes to the waves from this section (applied when the area plans merge): item 4's gilding and item 5's talismans join
the skill-areas and button-hub-v2 plans, and W05 and W13 move under skill-stats.
