# Snow layers replace the flat snow cover

Status: accepted (Nathan, 14 Dec 2026: the flat white cover on every top face looked wrong; wants a snow layer block,
"a white/purplish carpet" one eighth tall, stackable by right-click to a full block, laid by the weather at random on flat
blocks and leaves, only in nearby chunks).

- Seven blocks, `snow_layer` .. `snow_layer_seven`, each a cut of the snow block (`mark_span_block`, `2n` sixteenths), drawn by
  the mesher with the snow's art (no prop layer, no new art). Eight layers are the snow block. Appended last in `blocks::DEFS`.
- Using a layer on a layer adds one; the seventh becomes the snow block. A break peels one layer and drops one layer (the
  carpets' rule). Breaking the block under a layer drops the layer.
- Weather: `Weather::snow_bursts` (app) sends `Cmd::Snowfall` every ~0.6 s (faster in heavy snow); the world thread
  (`worker::snowfall`) picks one loaded chunk column within 2 chunks of the player and tries 24-120 random columns in it, so a
  burst is one remesh. It lays on the first open top from the top of the loaded column: a whole solid cube, a leaf block or a
  layer (`snow_layers::lay`), to `NATURAL_MAX` = 4 layers. Biome per column decides: never-snow biomes get none; cold season or an
  always-snow biome lays; a warm clear spell thaws a layer at a time (not in always-snow biomes). Never loads a chunk.
- Natural layers are ordinary edits, so they are saved; a player's own stacks melt in the same warm spell.
- Old cover: the shader's flat settled cover is off by default; `TERRANE_SNOW_SHADER=on` keeps it, `TERRANE_SNOW_LAYERS=off`
  restores the old look completely. The shader file is untouched.
- Open: layers are 2n/16 deep and collide at that height (the body steps up each); Minecraft's lone layer is walk-through.
