# Flower models: crossed pixel-art cards, three variants a species

Status: Decided (made by the thread, Nate may change it)

- All 16 wild flowers are flat pixel art on a 15 grid, stood up twice as crossed cards (`orvale_core/src/flower_models.rs`).
  Only the two broad faces are meshed, on the middle plane, lit as top faces. `Library::replace` puts them in the world
  library; item icons still use the cells.
- A first try with solid 3D voxel heads looked richer in shape but cost about twice the vertices, so it was dropped.
- Cost: mean 519 vertices full and 278 half a model (old solid flowers 646 and 278). Flower vertices in three sample
  meadow views are within 4% of main.
- Three models a species, picked per cell through `grass_models::variant`.
