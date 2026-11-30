# Highland, marsh and steppe use existing palette blocks

Status: Decided

## Decision
The three new biomes reuse blocks already in the palette (WornGrass, Stone, PineGrass, Clay, OliveGrass, Wheat,
Gravel). No block was added. Trees reuse existing species.

## Why
Adding a block changes `block.rs`, the colour table and the renderer's block lists. Starting with existing blocks
keeps this change to the generator.

## Consequences
- Marsh and steppe both lean on existing greens, so they may look close to meadow in the game. Check on the PC.
- A new block for steppe or marsh is a later decision if the look needs it.
