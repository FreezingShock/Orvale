# Clippy pass on terrane_core (13 Dec)

## Made
Cleared 16 clippy warnings in terrane_core (range `contains`, `is_multiple_of`, `map_or`, hex literal grouping) in art_paint.rs, lod.rs, terrain.rs. No behaviour change.

## Verified (and how)
`cargo clippy -p terrane_core --all-targets` shows no warnings; `cargo test -p terrane_core` passes (359).

## Not verified
Other crates (app, ui, game, launcher): this container lacks alsa headers, so clippy could not build them. Nothing else was linted.

## Next
Run `cargo clippy --workspace --all-targets` on the PC or Mac and clear what remains.
