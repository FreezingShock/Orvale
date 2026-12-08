# The dwarf figure, its effects, and sound (game)

## Purpose

The player's figure (the dwarf) as seen in third person and in the Pack's preview; the first-person hand; the dust and
spark effects of movement; and the world's sound (footsteps, breaks, placements, landings) made in code with no sound
files. The engine supplies the rig and its procedural animation; the game supplies the look and the sounds.

## Key files and entry points

Figure (`crates/orvale_core/src/character.rs`):
- Module doc: the dwarves, built from fine voxels (a tenth of a block) in the Orvale look's flat colours. Each kind is a
  `terrane_core::anim::Rig`, so the engine's procedural animation moves it. About 1.5 blocks tall; model units are voxels,
  +y up, +z forward, feet on y = 0.
- `Kind` (the dwarves there are to play, e.g. `Delver`), and the parts built for each (helm with lamp, beard, tunic).
- Joints come from `terrane_core::anim` (`HIPS`, `TORSO`, `HEAD`, `ARM_L`, `ARM_R`, `LEG_L`, `LEG_R`).

Effects (`crates/orvale_core/src/character_fx.rs`): dust and spark particle specs. The engine turns each spec into one of its
particles (`From<Spec> for Particle` in `terrane_app`), so this file needs no graphics.

App (`crates/terrane_app/src/`):
- `app/character.rs` (about 1,290 lines): the figure on screen, its movement effects, camera kicks, the sprint bar, the
  button line's draw (`draw_buttons`, see `game/stats-and-buttons.md`), and the capture showcases that stand dwarves on the
  plaza for mockup shots.
- `app/hand.rs`: the first-person hand. The same arm the third-person figure wears, posed on its own: a raise when the view
  switches to first person, a walk bob. Drawn in its own pass with depth cleared (`rendering/pipeline.md`).
- `hud/preview.rs`: the figure shown in the Pack.
- `player.rs` (app) and `terrane_core::anim` for the animation maths (see `engine/player-camera-picking.md`).

Sound (`crates/orvale_core/src/sound/`):
- `mod.rs`: what a block sounds like when placed, broken, walked on or landed on. A footstep or landing takes its surface from
  the block under the feet (grass, dirt, stone, wood, sand, snow or gravel). A footstep is quieter than a break, a sprint
  louder than a walk, a landing grows with the fall. No audio device here.
- `synth.rs`: clips made in code (sine tones, filtered noise bursts, grains), mixed from a seed. Returns samples only.
  Sample rate constant at the top of the file.
- `ui.rs`: the interface sounds (`Ui`: hover, menu open and close, page turn, hotbar switch, slot click, item pickup and drop, chat open, command ok and error, level up, collection tier), made from `Chirp` and `Ping` parts as well as tones and noise.
- `events.rs`: the event table. `Event` names what happened; `sound_for` says what it sounds like. Add a game event here, not in the app.
- `cache.rs`: the clip cache. Each sound has 3 variants (picked at random per play), footsteps and landings have 4 loudness buckets. `warm` renders everything on a background thread (`sound_prewarm`, on by default).
- `limit.rs`: voice limits. How many sounds may play at once, and how soon the same sound may start again. A dropped sound
  never changes the game.
- `playback.rs`: rodio output behind the `playback` feature. Without it, a silent stub with the same methods.
- The game's feature wiring: `crates/orvale_core/Cargo.toml` (`playback = ["dep:rodio"]`), and `terrane_app` default feature
  `audio = ["orvale_core/playback"]`. Linux builds without ALSA use `--no-default-features` (`docs/pitfalls/build-and-run.md`).

## Data flow

Movement (`terrane_core::player` events: jump, land, slide start and end, mantle, exhausted) -> the app turns events into
dust and sparks (`character_fx`), sound requests (`sound`), and camera kicks (`terrane_core::camera`).
Sound request -> `limit` says yes or no -> `synth` clip (made once, cached) -> `playback` plays it.

## Invariants and gotchas

- Sound never changes the game. A block breaks with or without its sound. CI and capture runs cannot judge sound; say so in any report.
- Figure and hand share sleeve and skin colours. Change both together.
- The figure is fine voxels on the prop grid, not blocks. Its size must stay near 1.5 blocks or the camera and collision
  (1.8 tall) will look wrong.
- The sound clips are generated, so the game ships no audio files. Keep it that way.
- Two volume sliders follow the category: `Sound::category()` is World (blocks, footsteps, landings) or UI (buttons, the interface). Options has Master, Music, World and UI. Settings keys `effects_volume` (World) and `ui_volume` keep their names in the file.
- Each play varies its pitch (up to 4%, a playback speed) and level (up to 8% down) from a seeded generator.
- Procedural animation is tuned by feel. Its constants are not physics; check with the gait captures.

## Performance mechanisms and toggles

- Clips are synthesised once and cached; playback mixes at most the limit's voice count.
- Figure parts are meshed once per rig (`actor::Model` in `terrane_app`), and only the poses change per frame.
- Effects are small particle specs, capped by the engine's particle system.
- Headless builds: `--no-default-features` or capture runs produce silent audio, by design.

## How to test

- `cargo test --release -p orvale_core` covers `character_fx` (`tests/character_fx.rs`), `sound` and the `limit` sound tests, and
  the `sound_wavs` example (`cargo run --release -p orvale_core --example sound_wavs`) writes clips for listening.
- The animation tests live in `crates/terrane_core/src/anim.rs` (find them with `grep -n "#\[test\]"`).
- Look: `dwarf_third_person`, `dwarf_lineup`-style, `dwarf_flight`, `dwarf_fly_chase`, `dwarf_walk` and `dwarf_run` (eight
  frames each), `hand_swing`, `hand_hold_axe`, and `item_feel`. A gait change needs a side-by-side on the PC.

## Related decisions

- `memory/decisions/2026/2026-12-03-third-person-dwarf.md`
- `memory/decisions/2026/2026-12-04-first-person-hand-remap.md`: the narrow view by remap, not a second projection.
- `memory/decisions/2026/2026-12-04-procedural-sound.md`: procedural clips, one playback crate, in the app only.
- `memory/decisions/2026/2026-12-04-sound-in-game-crate.md`: sound lives in the game crate, with one voice limiter.
- `memory/decisions/2026/2026-12-04-fall-physics.md`
- `docs/game/GAME.md` (the game's own notes)
