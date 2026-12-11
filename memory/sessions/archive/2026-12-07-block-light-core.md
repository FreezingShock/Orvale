# Block light core (2026-12-07)

## Made
- Audit of current lantern light (no code change): lanterns are per-pixel in `shader.wgsl` (`lamp_light`), up to 16 nearest lanterns taken from finest-LOD chunks in view (`render/mod.rs` `pack_lamps`), 8 occupancy samples per lantern per fragment (`lamp_visible`), reach 7 blocks. Occlusion uses a 32-cube bit grid around the camera (`light_grid.rs`); lanterns outside it count as unblocked, which is why they show through walls. The grid repacks on chunk changes on the CPU.
- New `crates/terrane_core/src/light.rs`: deterministic bucket-queue flood fill of block light over the padded chunk layout (`mesh::pidx`). Lantern emits 14; air and water and glass cost 1, leaves cost 2, opaque blocks stop light. Border cells accept neighbour seeds so light crosses chunk seams. Not wired into meshing or rendering yet.
- `pub mod light;` in `terrane_core/src/lib.rs`.

## Verified (how)
- `cargo test --lib light` in crates/terrane_core: 7 light tests pass (open-air falloff, zero cut-off, wall blocks, gap, leaf cost, border seed, sealed box, determinism).
- `cargo test` in crates/terrane_core: all suites pass (187 unit tests plus integration suites), on Linux cloud box.

## Not verified
- No GPU run, no PC or Mac run, no screenshots. No bench of mesh, load or frame time. The light is not used by the renderer, so nothing on screen changed.
- Docs the project CLAUDE.md names (`docs/workflow/read-cheaply.md`, `docs/kb/MODULE_MAP.md`) are absent on main at e35dbe2; not checked further.

## Next
- Bake light into mesh per face corner (vertex colour or AO bits) behind a toggle, keep the old lamp loop for comparison.
- Per-chunk cache and incremental re-flood on place and break, with neighbour seeds across borders.
- Remove the per-pixel lamp loop and the 32-cube grid once the baked path matches; bench mesh, load, frame time on the PC; night captures under /mnt/project-files/lighting-overhaul/.
