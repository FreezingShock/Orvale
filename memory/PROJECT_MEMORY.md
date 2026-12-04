# Project memory

**What this is.** Orvale, Nathan's voxel game, on Terrane, his custom voxel engine in Rust. The game's
look is the Orvale look. Repo: GitHub `FreezingShock/Orvale` (public). The PC checkout is `C:\dev\Orvale` and
stays on `main`; threads work in their own worktrees (`C:\dev\orvale-<slug>`). A MacBook Air clone also exists (path in
`docs/WORKFLOW.md`).

**Grand reference.** TikTok clips by @cezoram_, kept locally in `reference/` (frames not in git).
Flat-colored cubes, no textures; the look is lighting, fog and palette.

**How the world is built.** A small world plan from the seed (the spawn village, seven unique landmarks in two
rings, trails), then biomes from climate noise (eleven, ocean included), then height bent toward landmarks and
trails, then each chunk filled independently. Trees and ground plants come from seeded rules, so a chunk never
depends on its neighbours or on load order.

**Where things live online.** In Nathan's Claude account: Voxel Style Lab, Voxel Engine Blueprint, the brand canvas,
and the Orvale look UI mockups canvas (https://claude.ai/artifact/R8GCnFbw9AtmAX51skpFPs). Copies are in
`reference/style-lab/`, `brand/` and `brand/ui-mockups/`.

**How work runs.** A coordinator plus parallel worker threads, one part each, per `docs/WORKFLOW.md`.

**Machines.** Windows PC (i7-13700, RTX 3060 Ti, 16 GB), the main build, test and capture machine. A MacBook Air clone,
which must also build. CI checks Windows and macOS on every PR.

**Current state.** Not kept here. Read `memory/HANDOFF.md` for the summary, the newest file in `memory/sessions/` for
what changed last, and `memory/decisions/` for what was decided.
