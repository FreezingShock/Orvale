# Session: original calm music (13 Dec 2026)

## Made
- `orvale_core::music`: theory (notes, chords, melody text), score + arranger, felt piano / pad / bass / bell engine,
  hall reverb + tape, director, `Music` stream, and `stream::Player` (thread + rodio stream; silent stub without
  `playback`).
- Twelve original tracks (`tracks.rs`), 148-177 s each: Hearthlight (title), Long Grass, Under Bough, Lantern Hours
  (night), Saltwind, Amber Fold (autumn), Kindle and Snow (snow/winter), Dune Hour, Builder's Morning (creative),
  Reed and Mist (marsh/rain), Cairn Wind, First Light (dawn, title).
- Wiring: `App::music_frame` (character.rs) each frame from `frame()`; `Settings::music_gain`; Options music tip text.
- `examples/music_render.rs`: every track to WAV with cost, `--journey` (title then world), `--stems N` (balance).
- `sound/playback.rs`: `has_device`, `add_stream` (told the sound thread).

## Verified (and how)
- `cargo test --release -p orvale_core music`: 13 tests (chords, melodies, every biome x hour x mode has a track,
  creative tracks stay in creative, no repeats, fades, whole tracks finite and under 0.9 peak).
- `cargo check -p terrane_app` with the playback feature (alsa installed in the container).
- Render cost 1.0% of one core; peaks 0.31-0.56, RMS -24 to -29 dBFS. Stem balance: piano about 4.5 dB over pad.
- Spectrogram and jump scans: no clicks; the low-frequency spikes were loud low piano notes (lowest roll note softened).

## Not verified
- Nobody has heard it. No run in the real game on a device; level against the ambience is a guess.
- Mac/Windows audio thread behaviour only through CI compile.

## Next
- Nate listens (`/mnt/project-files/music/`), then tune LEVEL, gaps, WET, tempo or swap motifs he dislikes.
- More night and forest tracks (forest at night has only two candidates), a menu-only second theme, underground later.
- Now-playing line in the debug overlay (`Player::now_playing`).
