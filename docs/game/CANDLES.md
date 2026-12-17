# Candles

Added 17 Dec 2026 (Nate's ask: four stages, every colour plus a natural wax, lit with flint and steel, flame particles
and light). Code: `crates/orvale_core/src/candles.rs`; flames on screen: `crates/terrane_app/src/flame_fx.rs`; flame
points table: `crates/terrane_core/src/flames.rs`.

## Rules

- 17 waxes: natural beeswax (`candle`, warm cream) and one per dye colour (`<colour>_candle`), in `dyes::COLOURS` order.
- One block holds one to four candles. Use a candle on a candle of the same wax to add one, up to four. Breaking takes
  one candle off and drops it; the last one breaks as usual.
- A candle stands on anything that holds a floor lantern: a solid cube, a top slab, a fence post, a top stair.
- Flint and steel (`orvale:flint_and_steel`: 1 flint + 1 iron bar) lights an unlit block. A right click with an empty
  hand snuffs a lit one. Flint and steel is not used up (no durability yet).
- Light: lit states are light sources. Until the lighting overhaul lands they glow at the lantern's level;
  `candles::light_level` gives the wanted levels (6, 8, 10, 12 for one to four candles) for it to read.
- Recipes: 1 wool tuft + 1 sap -> 2 natural candles; 1 natural candle + 1 dye -> 1 candle of that colour.
- Dyed candles carry the COLORFUL tag (`tip_blocks::dye_rgb` reads `_candle`).

## Look

- Fine-voxel models on the 16 grid, no textures. Each candle is a two-by-two pillar: a paler melted rim, a lighter
  stripe down one corner, a darker foot, a charred blue-purple wick. The first candle of a block has a wax drip and a
  little pool at its foot. Heights differ inside a block (7, 5, 4 ...) so a group looks hand-set.
- Lit: a two-voxel flame (pale-gold core, orange tip) in the model, plus particles from `flame_fx`: a flicker of
  glowing cubes that sway to each flame's own beat, a rare ember, and thin blue-purple smoke (never black).
- Cost bound: only the 96 nearest flames within 28 blocks throw particles; past 12 blocks only the flicker, at half
  rate. Pool cap 1600. Bench (4-core cloud box, measured): 400 flames, about 780 particles, update 0.013 ms, draw 0.10
  ms a frame. `TERRANE_FLAME_FX=off` turns it off.
