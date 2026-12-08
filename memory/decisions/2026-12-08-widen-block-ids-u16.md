# Widen block ids to u16

Status: Decided (Nate, 8 Dec 2026, in thread): block ids go from u8 to u16. Saves and worlds may break; no migration.

## What changed
- `terrane_core::block::BlockId` is `u16`; `ID_SPACE` is 65536. Per-id tables in block.rs are sized to ID_SPACE.
- Quad packing (mesh.rs): block at bits 32-47; water depth moved to bits 48-55 (the AO key uses the same bits for solids).
- Chunk palettes hold `BlockId`. Region files are `TRN6`: 2-byte palette entries, 4-byte overrides (was `TRN5`, 3 bytes).
- Vertex colour carries the id's high bits in spare green and blue bits; the GPU art table is a storage buffer (65536 entries, 1 MB), not a uniform.
- Crack stage and tool tier stay u8 (they are 0 to 9 and small); only block ids widened.

## Why
172 of 256 ids were used. Stairs (80), doors (64) and about 18 terrain blocks were waiting on the ceiling.

## Not decided here
Rendering on the GPU is not yet confirmed (see the session note).
