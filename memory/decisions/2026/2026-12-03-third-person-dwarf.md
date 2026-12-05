# Third person and the dwarf figure

Status: Decided (Nathan, 3 Dec 2026)

- The game starts in third person. R cycles behind, first person, front, with eased blends.
- Nothing clips into blocks: the camera pulls in, fly mode collides (noclip only as a debug flag).
- Movement: sprint with a stamina bar, slide, mantle, double jump. Ground speed takes a multiplier for stats.
- Figures are fine voxels posed procedurally on the CPU each frame; engine pieces in terrane_core (anim, camera),
  dwarf data in crates/orvale.
