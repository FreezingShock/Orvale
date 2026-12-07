# Lantern light fades in and out and reaches coarser LODs

Status: Decided (both on by default; each has a toggle to turn it off).

- Coarse-LOD chunks now keep their lanterns (`TERRANE_LAMP_FAR=0` restores finest-only).
- Each lantern carries a fade weight (0 to 1, eases over 0.6 s). The shader and the prop shader scale by it, instead
  of the old on/off test at 0.5. `TERRANE_LAMP_FADE=0` snaps (old behaviour).
- Still 16 slots and the same reach (7 blocks). Slots fill wanted-nearest first, fading-out lanterns after.
