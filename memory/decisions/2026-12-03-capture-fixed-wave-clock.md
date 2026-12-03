# Capture mode: fixed wave clock, ordered draw maps

Status: Decided

Capture shots must be the same picture on every run, or they cannot show a regression. Two things made them differ:

1. The water and prop animation read the wall clock (`water::Renderer::draw` used the time since the renderer
   started). In capture mode the app now passes a fixed clock, `CAPTURE_WAVE_TIME` (12 s), through `Gpu::clock`. The
   game still uses real time.
2. The water and prop draw lists, the seabed cell map, and the pool's chunk map were `HashMap`s. Rust seeds
   `HashMap` order per process, so draw and build order changed every run. They are `BTreeMap`s now, and
   `ChunkPos` derives `Ord` (terrane_core, no new dependency).

Not the cause: the chunk message drain. `Synced` travels behind the `Mesh` messages, so every chunk sent before it is
drawn before the shot is taken.

Result (lavapipe): spawn, ring_water and underwater are byte-identical across runs with the fixed build. Other presets
are checked in the PR.
