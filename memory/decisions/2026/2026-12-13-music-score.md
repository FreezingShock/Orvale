# Music: an original score made in code, streamed from its own thread
Status: accepted (13 Dec 2026)

Nate asked for calm, nostalgic music with the pacing of the classic sandbox soundtracks: slow fade-ins, long quiet
between tracks, some tracks tied to the mode. Built as `crates/orvale_core/src/music/` (outside `sound/`, which the
sound thread owns; the only shared change is `Audio::has_device` and `Audio::add_stream` in `sound/playback.rs`).

- **Score as data.** Each track is two or three hand-written motifs plus sections of chords and textures
  (`score.rs`). The arranger performs the accompaniment from the chords with a fixed seed, so a track is the same piece
  every time. Melodies are original; none quotes or imitates another game's music.
- **Instruments.** Felt piano from damped resonators (two strings on the low partials, stretched partials, a soft
  hammer knock), pad and bass from small wavetables, a celesta-like bell. An eight-line feedback-delay hall (5.2 s) and
  a slow tape wow. No samples, no files.
- **Streaming, not pre-rendering.** A `music` thread renders 2048-frame blocks at most 8 ahead (~0.37 s) into a
  rodio stream on the existing mixer. Measured: 1.0% of one core while playing (Linux container, release), nothing
  at load, about 50 KB of buffers. The game thread does one compare a frame and a lock only on a change.
- **Director.** Places Title / World / Off. Tracks fit by title/world, creative-only, time of day, biomes, seasons,
  rain; never one of the last three. Gaps: first world track after 12-30 s, then 25-70 s between tracks, title 6-14 s.
  A place change fades out over 4 s; biome and mode changes only steer the next pick.
- **Off switches.** Music slider at 0, or `TERRANE_MUSIC=off` for a run.
- **Open, by ear:** overall level (`music::LEVEL` 0.8, slider default 60%), gap lengths, reverb amount (`WET`).
