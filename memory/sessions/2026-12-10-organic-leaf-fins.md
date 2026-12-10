# 2026-12-10 Organic leaf fins, no offset shells

## Made
- Fins (mesh.rs push_fins) take a random yaw and roll per fin from the cell's world hash instead of four fixed
  variants: side spokes 8-40 deg off normal either way, roll up to 35 deg; top/bottom crossed planes at a random yaw,
  65-115 deg apart, each leaning up to 35 deg.
- Quality-3 shells (leaf faces copied 0.3 and 0.6 block outward) are off while fins are on: Nate (10 Dec) said the
  face-parallel planes 1/4 block out look flat and make leaves fat. TERRANE_LEAF_FINS=0 brings fins off, shells back.
- Universal Bushy Leaves (Nate's named reference) could not be read: no public source repo, and modrinth/forgecdn are
  blocked from the cloud box. Its page says it changes the one shared `block/leaves` model by adding extra cubes.

## Verified
- Release build. Headless captures v7_*.png in /mnt/project-files/bushy-leaves/ (left #837 main, right this).

## Not verified
- No GPU run, no frame bench. Quad count: same fin count as #837 (2 per exposed face), minus the shells at quality 3.

## Next
- Read the UBL model if Nate can share it or allow modrinth; PC A/B via the queue.
