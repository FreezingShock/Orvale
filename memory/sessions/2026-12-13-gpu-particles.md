# Instanced particles (13 Dec 2026)

## Made
- `terrane_app/src/gpu_particles.rs` + `vs_box` in actor.wgsl, behind `TERRANE_GPU_PARTICLES=1` (off by default).
  `Frame::cube`/`streak` push one `BoxInst` (centre, kind, three half-axes, rgba; 56 B) instead of 36 vertices.
  The shader rebuilds the same 12 triangles from the vertex index, normals included. Solid boxes draw with the
  solid actors; see-through ones after the CPU's see-through triangles, in the order they were added.
- `water_fx_bench` (ignored) in water_fx.rs: 8 falls near the eye, about 1,000 spray particles.
- Why: the water thread measured on the PC that TERRANE_WATER_FX=off saves 0.4-0.8 ms CPU p50.

## Verified (and how)
- Cloud box, 4 cores, release, about 1,000 particles: draw 0.145-0.160 -> 0.027 ms, upload split 0.09-0.10 -> 0 ms,
  update 0.01 ms (unchanged). CPU total ~0.27 -> ~0.037 ms (~7x); upload 1,127 KB -> 55 KB per frame (~20x).
- Headless captures (ambient off): ability_arclight_50 and pour_beside are pixel-identical between off and on.
  water_mouth and mob_fight differ about as much as two off runs do (water and spray move with frame timing).
  The foam looks the same by eye: /mnt/project-files/gpu-particles/.
- terrane_app lib tests, boundary guard pass.

## Not verified
- No real GPU run. Transparent ordering against soft shadows changed slightly (boxes draw after them).

## Limit and Next
- The rest is `Particle::look` per particle (~25 ns each); the spawn rate in water_fx is not the cost.
- PC bench with both toggles at 0 and 1 (water_mouth, pour_beside, mob presets), then flip the defaults.
