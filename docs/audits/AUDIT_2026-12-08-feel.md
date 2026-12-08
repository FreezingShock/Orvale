# Audit: how the game feels, 8 Dec 2026

Scope (Nate's ask, 8 Dec): movement and camera, block break and place feedback, held-item motion, UI response, frame pacing and loading, audio cues, small rendering wins. Excludes the polish list (`AUDIT_2026-12-08-polish-list.md`), the farming files, tooltip.rs, the number font (#613), rarity and hotbar, hand poses (#602), and the movement script.

Method: read and grep only, on `origin/main` 794eba6. Nothing was run in the game. "Read from code" means the claim comes from the source, not from a play or a capture.

Already in place, so not on this list: sprint field of view (Orbit `fov`, `camera.rs:89`), footsteps and landing sounds by surface and fall force, break and place sounds by material, crack stages (10) on the aimed block, slide and mantle dust, the menu hover and click sounds, the sheen on buttons, a steady frame pacer (`pacing.rs`), coyote time and jump buffer (`player.rs:66-69`).

## Ranked list

Sizes: S is under half a day, M is one PR with a test or capture, L is several PRs. "Ship now" means it is in a PR from this thread today.

| # | Item | Size | Status |
|---|------|------|--------|
| 1 | Mining gives no per-hit feedback: the crack stage advances in silence, and the only sound is the final break | S | Shipped: mining hit tick (this PR, sound not yet heard) |
| 2 | A block break has no debris: the block vanishes with a sound, no puff of its material | M | Next |
| 3 | A hard landing has no camera response: the eye does not dip, so a 10-block fall reads the same as a step | S | Next |
| 4 | Mouse look is raw: `Player::look` applies the delta with no smoothing or acceleration curve, so a flick stops dead | S | Ask Nate (taste) |
| 5 | No camera head bob while walking. The figure animates, the eye does not | S | Ask Nate (can cause motion sickness; needs a setting) |
| 6 | Placing a block has a sound but no puff, the same gap as item 2 in reverse | S | After 2 |
| 7 | Hit pause (a 40 ms freeze on the break) is absent. It would add weight but it stalls the mining timer, so it needs care | M | Deferred |
| 8 | The hotbar slot does not punch when its item is used or picked up | S | Deferred to the hotbar thread (owns the file) |
| 9 | Menu hovers have a sound but no motion change on the slot border when the pointer enters a slot | S | Deferred (tooltip and slot files are owned by others) |
| 10 | Load: a new chunk pops in at full detail; there is no fade-in from the fog | M | Needs a GPU check first |
| 11 | Frame time spikes at chunk switches (78 to 270 ms, `open-questions.md`) are the biggest stutter. The cause is not yet traced | L | Needs a PC run |
| 12 | Footstep rate is not tied to the walk cycle, so fast walks can step in between sprint and walk sounds | S | Read from code only |
| 13 | There is no sound for the sprint bar running out (the exhaust ring plays a visual only) | S | Read from code only |
| 14 | The title panorama camera has no ease-in from the title's first frame | S | Read from code only |
| 15 | Render: the shadow map is redrawn every frame even when the sun has not moved (sky.rs keeps it stepped, so a cache is possible) | M | Needs a perf bench |

## Planned from this audit

- **Item 1, mining hit tick (shipped, see the PR).** Each crack stage change plays one soft tap of the block's own material, at a third of the world volume. It uses the existing `Sound::Place` voice, so no new sound file or synth part is needed.

## Not verified

- No game run, no capture and no sound check. Every claim is from reading the code. Item 1 needs a listen on the PC and the Mac.
- Item 11 and item 10 come from earlier notes, not from this audit.

## Next

- Item 2 (debris) and item 3 (landing dip) are the next two small PRs. Both are in the same `frame`/`character` files; they go in order, one PR each.
- Nate decides items 4 and 5 (taste and comfort).
