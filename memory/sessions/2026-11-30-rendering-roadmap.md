# 2026-11-30: rendering roadmap (thread `claude/project-thread-2bye48`)

## Made
- `docs/engine/RENDERING_ROADMAP.md`: the design for transparency (leaf cutout, glass pass), detailed sprites
  through `terrane_props`, and the underwater pipeline. Split into sections U1 to U4 (underwater, priority first),
  S1 to S6 and S11, each with its files, a brief, and its dependencies. Hand-offs to the shadows, water, seams and
  main.rs-split threads are listed.
- `memory/decisions/2026-11-30-rendering-roadmap.md`: the decisions and the open questions.
- Checked in the code: `Globals.cam.w` is written as 0 in `main.rs` and read by no shader, so the underwater flag
  can use it without a new binding. `PrimitiveState::default()` means no culling anywhere.

## Verified
- Read `CLAUDE.md`, `PITFALLS.md`, `docs/WORKFLOW.md`, `FINE_VOXELS.md`, `PERFORMANCE.md`, the decisions and the
  rendering code (`main.rs`, `water.rs`, `water.wgsl`, `shader.wgsl`, `mesh.rs`, `block.rs`).
- Docs-only change: no code built. `grep` confirmed the `cam.w` and culling facts above.

## Not verified
- Every cost in the roadmap is an estimate from reading the code. Nothing measured.
- No section has been compiled or seen running. Nate's underwater capture (`underwater.png`) was viewed, not measured.
- The 48.6 degree critical angle is the standard value for water, not from a project source.

## Next
1. Nate answers the underwater colour question (teal versus the blue-purple rule).
2. Start U1 (underwater depth fog) first, then U2, U3, U4. Start S1 and S2 in parallel.
