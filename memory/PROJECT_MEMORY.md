# Project memory

**What this is.** Orvale, Nathan's voxel game, on Terrane, his custom voxel engine in Rust. The game's
look is the Farcairn direction. Repo: GitHub `FreezingShock/Orvale` (public), local `C:\dev\Terrane`.

**Grand reference.** TikTok clips by @cezoram_, kept locally in `reference/` (frames not in git).
Flat-colored cubes, no textures; the look is lighting, fog and palette.

**How the world is built.** A small world plan from the seed (spawn plaza, unique landmarks in rings,
trails), then biomes from climate noise, then height bent toward landmarks and trails, then each chunk
filled independently.

**Where things live online.** In Nathan's Claude account: Voxel Style Lab, Voxel Engine Blueprint, the
brand canvas, and the Farcairn UI mockups canvas (https://claude.ai/artifact/R8GCnFbw9AtmAX51skpFPs).
Copies are in `reference/style-lab/`, `brand/` and `brand/ui-mockups/`.

**How work runs.** A coordinator plus parallel worker threads, one part each, per `docs/WORKFLOW.md`.

**Machines.** Windows PC (i7-13700, RTX 3060 Ti, 16 GB) and a laptop (recorded as a Mac; confirm).
Both must build.
