# Flower models: 15 grid, three variants a species

Status: Decided (made by the thread, Nate may change it)

- All 16 wild flowers are drawn in `orvale_core/src/flower_models.rs` on a 15 grid (about one block-art pixel a cell),
  replacing the 10-grid models in `sprites.rs`. Stems are one cell; heads are layered pixel masks.
- Three models a species, picked per cell through `grass_models::variant`, so pots and patches vary.
- No colour jitter on flowers, so greedy meshing merges their faces.
- Cost accepted: a flower is about twice the vertices of the old one (mean 640 -> 1280 greedy vertices); the Meadow
  census goes from 595 to 712 vertices per planted column. Frame time on a GPU is not measured.
