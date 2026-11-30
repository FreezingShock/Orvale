Orvale is Nathan's voxel game. It runs on Terrane, his custom voxel engine in Rust. Keep the two apart:
Terrane is the engine (crates terrane_core and terrane_app, docs/engine/), Orvale is the game (docs/game/,
brand/, and later crates/orvale). Engine code never contains game names, UI text or story.

Code: GitHub FreezingShock/Orvale (public). Local checkout C:\dev\Terrane on the Windows PC
(i7-13700, RTX 3060 Ti, 16 GB); a laptop also works on it. Both Windows and Mac must build.

Every thread, before changing anything, reads CLAUDE.md, PITFALLS.md, every file in memory/decisions/, the
newest file in memory/sessions/, and the docs for its part. Then it follows docs/WORKFLOW.md: branch from a fresh
main, build, test (cargo test for terrane_core, build terrane_app, and where there is a screen run the game
with TERRANE_NOPAUSE=1 and take a screenshot), open a PR with auto-merge (squash), log the session in
a new file in memory/sessions/ in the same PR, and once merged tell the coordinator so the test machine runs
update_and_run.bat and Nathan tries it. Threads each own one part's files; two threads never edit the same file.
Never push or force-push main; never commit secrets, saves or the reference frames.

Fixed points unless Nathan changes them:
- All Rust. Graphics through wgpu, pinned to 24 until the app is confirmed running. No C++.
- terrane_core has no dependencies and no graphics, and must keep passing cargo test.
- No textures. Flat palette colors, grid-snapped shadows, fog into sky color, blue-purple shade never black.
- Blocks for terrain, fine voxels (about 1/10 block) for props and critters. Editing at block scale.
- Generation is deterministic from the seed and independent of chunk load order.
- Spawn in a landmark plaza at the origin. Terrain is endless. Other landmarks each exist once.
- Orvale's look is the "Orvale look" (formerly Farcairn): sunset palette, Marcellus and Spectral type, cairn mark.
- The @cezoram_ frames are for technique and mood only. Do not copy that game's characters or assets.

Current priorities, in order: confirm the app runs and looks right on the PC, detail-level seams and
transitions, terrain generation and landmarks, shadows, water pass.

How to work with Nathan: lead with the answer, then the reasoning. Be direct about what is weak and how to
fix it. Make technical decisions yourself and list them briefly. Give complete code, not fragments. Explain a
graphics term the first time it appears. Say plainly when something was not compiled or not seen running;
green CI means it compiles, not that it looks right. Check crate versions before naming them. Recommend
threads when asked; start the ones he names.
