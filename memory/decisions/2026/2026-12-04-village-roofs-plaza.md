# Spawn village: steep roofs, planted plaza and mixed-tone roads

Status: Decided

- Steep roofs. A `steep` house rises two blocks per block in from the eaves, and its interior under the stepped top is solid roof. The gable ends keep their wall triangle. Solid, so a riser shows as roof and not an open gap. Nine-house village: seven steep, the smithy and barn gentle.
- The plaza centrepiece is a planter round the cairn, six blocks out, not a change to the cairn itself. The cairn's tiers stay within three blocks, so the sight line from spawn stays open.
- Banners and lanterns stand on the plaza's corners and cardinal points, and are kept clear of the spawn camera's line to the cairn (the camera looks from (-4, -4) toward (0, 0), so the banners sit on the far side).
- Roads take mixed tones per cell. This is set by a salted hash of the cell, so it is the same in every chunk.
- Trees and bushes stay inside 40 blocks of spawn, inside the landmark cull radius.
- Test rule: a mixed-paving cell is one whose ground layer (dy 0) is paving and which holds other village blocks. The earlier rule read the cell's bottom layer, which only matched when the ground height aligned with the cell grid.

Digests after this change: seed 7 `5dcf2eb7eceb5abe`, seed 2026 `627984e865058fc9`, seed 1 `95de778b3019a9b5`.
