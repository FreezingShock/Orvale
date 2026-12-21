# Garden door paths (21 Dec 2026)

## Made
- New `garden_layout/connectors.rs`: from each house, mill, barn and shed gate a three-wide path runs straight along the
  building's facing to the nearest main path, in the path palette (`palette::path`), with a `path_slab` on the lower cell
  wherever the ground steps up one block (half steps). Hooked into `column_impl` (one block in mod.rs); `column_bare`
  walks the network without door paths so there is no recursion.
- The path audit accepts `path_slab` as headroom.

## Verified (and how)
- `cargo test -p orvale_core` passes. Headless capture /mnt/project-files/garden-layout/grower2.png: the grower
  home's door path climbs the terraces on slab steps to the main path.

## Not verified
- Only the grower home was seen. Mills, barns, sheds and the other houses were not captured (cameras in crowns).
- A door path that meets another site stops short (not drawn). No GPU check.

## Next
- Snap each door path; add pot decor with the flower-pot thread; turn the study and weaver.
