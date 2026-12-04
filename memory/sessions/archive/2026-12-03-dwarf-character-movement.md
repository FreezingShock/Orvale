# Third-person dwarf, movement and camera

## Made
- `terrane_core/player.rs`: sprint with stamina (about 6 s; empty bar locks sprint until 35%), slide (C or left Ctrl at a run,
  boost then friction, slide-jump keeps speed), mantle (hold Space into a ledge up to 2.3 blocks), one air jump,
  coyote time 0.1 s, jump buffer 0.12 s, hard landings slow you briefly, `Input::speed` multiplier for stats,
  `events` bits for effects. Fly mode now collides with blocks; `noclip` is a debug flag, off by default.
- `terrane_core/anim.rs`: procedural animation for a seven-joint figure (walk/run gait by distance, lean, bank into
  turns, squash on landing, flip on air jump, slide, swim, mantle poses, footstep events).
- `terrane_core/camera.rs`: third-person orbit with shoulder offset, pulls in on blocks (never inside one), FOV widens
  with speed, shake on hard landings.
- `orvale/character.rs`: four dwarves in fine voxels (Delver, Forgewright, Warden, Elder).
- `terrane_app/actor.rs` + `actor.wgsl`: CPU-posed figures, particles, soft blob shadows and screen quads; the shader
  is `shader.wgsl` + `actor.wgsl`, so sun, shadow map, fog and underwater tint are shared, not copied.
- `terrane_app/app/character.rs`: dust and spark effects, sprint bar (Orvale look, fades when full, rose while
  exhausted), crosshair, capture showcases. `player.rs`: three perspectives cycled with R (behind, first, front),
  eased 0.35 s blends. Starts in third person. Near plane 0.3 -> 0.1.
- Capture presets: `dwarf_lineup`, `dwarf_lineup_far`, `dwarf_action`, `dwarf_third_person`.

## Verified
- `cargo test --release` for terrane_core (60), terrane_app, orvale: pass. New tests cover each move, the camera
  pull-in, fly collision, animation, rig matrices and the shader (naga validate).
- Captures under Xvfb (software Vulkan): all four presets render; dwarves, lamp glow, blob shadows and the sprint
  bar show.

## Not verified
- Not played. Movement feel, the numbers, the camera blend, the effects in motion and the R cycle are untested by hand.
- Figures do not cast into the sun's shadow map (blob shadow only). Body collision is still 1.8 tall; dwarves are 1.5.
- Third-person dig ray starts at the camera, so reach is shorter than in first person.
- A view blend can pass the camera through a block for a fraction of a second (only the end spots are checked).
- Near plane 0.1 may add far z-fighting; check far views on the PC.

## Next
- Play test on the PC and tune. Feed `Character::speed` from `orvale::gameplay` action speed. Character picker.
