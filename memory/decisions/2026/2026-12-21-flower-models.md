# Flower models: crossed pixel-art cards, three variants a species

Status: Decided (made by the thread, Nate may change it)

- All 16 wild flowers are flat pixel art on a 15 grid, stood up twice as crossed cards (`orvale_core/src/flower_models.rs`).
  Only the two broad faces are meshed, on the middle plane, lit as top faces. `Library::replace` puts them in the world
  library; item icons still use the cells.
- A first try with solid 3D voxel heads looked richer in shape but cost about twice the vertices, so it was dropped.
- Cost: mean 589 vertices full and 279 half a model (old solid flowers 646 and 278). Every head and bud off the
  middle column has a short card of its own across the drawing, so none thins to a line seen edge-on (PC check of
  #1801, 21 Dec). Without those cards the full mean was 519. The half mesh leaves them out. Flower vertices in three sample
  meadow views were within 4% of main before those cards (not recounted since).
- Three models a species, picked per cell through `grass_models::variant`.
