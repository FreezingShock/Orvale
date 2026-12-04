# Drops overhaul (4 Dec 2026)

What changed
- Each item's drop mesh (model boxes with hidden faces removed, outline shell, clear depth copy) is built once and cached.
- Rarity rim is an inverted hull over a few tight y-bands (blocks and small items use their bounding box), with
  faces between stacked bands removed. A clear copy writes depth so neither rim nor halo shows through the model.
- Culling: past 40 blocks, behind the camera, and at most 96 drops drawn (nearest kept). Detail levels at 12 and
  22 blocks drop the heap copies, halo and pool, then draw a single proxy box.
- Merging: same-item drops within 1 block merge every 0.2 s (gear never, stack limit kept). The newer one slides
  into the older, which pops. Stacks show 2 or 3 copies by count.
- Breaking scatters the drop out of the block in a direction hashed from the cell; a bonus drop goes the other way.

Verified
- hud tests (36) and boundaries pass. Bench (Linux 4-core CPU, 256 drops, 96 drawn): 3.2 ms to 0.87 ms per frame,
  160k to 46k triangles.
- Headless capture hud_drops: rims now tight; grass rim is stepped, not a cage.

Not verified
- The merge slide/pop animation was not seen running (tests only). Frame cost on the PC GPU not measured.
- hud_drops_close preset framing is poor (looks at the floor).
