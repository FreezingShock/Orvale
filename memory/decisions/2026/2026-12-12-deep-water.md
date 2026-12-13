# Deep water: the sea shelves off fast (12 Dec 2026)

Status: Decided (Nathan, 12 Dec 2026, thread "Generate realistic rivers, watersheds and coasts")

- Why: the sea floor followed the continent noise, which falls off very slowly at a coast, so wide bands of water one
  block deep ran along most shores (9.9% of seed 7's sea columns in a 4096-block square) and every one carried foam.
  Lakes had a 1.5-block shelf and rivers 0.7 to 4 blocks of water.
- Decision (Nathan's answers): water at least 2 deep away from the very shore edge; the sea 4 to 6 deep within about
  5 blocks of the shore and 15 to 25 further out; lakes 6 to 18 deep in the middle; big rivers 5 to 8 deep; streams
  are no longer meant to be waded.
- How: `terrain::sea_drop` at the end of `offshore` adds up to `SHELF_DROP` (4.5) blocks just past the shore and sinks
  the floor `SHELF_STEEP` (0.6) times faster further out. Only heights under the sea change, so the coastline, beaches
  and every land test stay put. Lakes: deepest 6 to 18, shelf 2.5. Rivers: `rivernet::DEPTH` 1.4 to 6.0.
- Tests moved: `ocean.rs` allows the steeper floor under the sea (3 blocks per block); `lod_match.rs` gives the sea floor
  its own limit; land limits unchanged.
