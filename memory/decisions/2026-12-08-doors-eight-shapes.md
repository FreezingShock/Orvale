# Doors are eight shapes per wood, no timer

Status: accepted (8 Dec 2026, Nathan asked for doors on every wood).

- A door is a slab on one cell edge with the handle at one end: 4 edges times 2 ends. Open and closed are the same eight shapes, so a swing is a swap that undoes itself and cannot desync under spam. 64 block ids (8 woods), made possible by the u16 id widening (#681).
- Two cells tall, both cells the same block; top half is derived from the block below. One drop.
- A door that shuts on the player stops blocking them until they are out (`block::mark_soft_collider`), instead of pushing them.
- Why not a per-cell state layer: Nathan allowed widening ids, which was simpler and let doors reuse the model system. A state layer is still the better fit for stairs-like families if ids run low again.
