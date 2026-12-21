# First view of a world fills coarse first

## Made
- `worker::spawn_fill`: the first view builds with `lod::teleport_order` (ground within 64 blocks, then coarsest to
  finest), like the view after a teleport. `TERRANE_SPAWN_FILL=near` keeps the old nearest-first order.

## Verified (and how)
- Stream check `spawn` (new world, camera still 60 s), 4-core cloud box, seed 7, gen cache off, same binary A/B:
  - view 12: ground with nothing drawn below 20% at 36.7 s -> 27.5 s, below 1% at 44.5 s -> 38.9 s; mean holes 39.5% ->
    27.6%. Fully at the wanted detail 34.4 s -> 41.2 s (fine levels now come last), everything final 44.9 s -> 41.2 s.
  - view 6: below 20% at 8.3 s -> 7.4 s, below 1% 10.2 s -> 10.3 s; full detail 8.2 s -> 11.3 s.
  - Same work: 9,064 meshes (view 12) and 2,680 (view 6) both ways.
- `cargo test --release -p terrane_app --lib`.

## Not verified
- On a real GPU: the whole view now pops in coarse with its rim glow at once, instead of a wave outward from the player.

## Next
- PC A/B with `TERRANE_SPAWN_FILL=near`. If Nate prefers the outward wave, flip the default.
