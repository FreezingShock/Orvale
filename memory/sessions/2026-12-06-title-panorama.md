# 2026-12-06: title panorama check (no visual fix found)

## Made
- `capture.rs`: presets `title_yaw_<deg>+title` pin the title camera's yaw per shot (`title_yaw_0`, `_90`, `_180`, `_270`).
- `app/frame.rs`: `title_yaw` reads the yaw from the current capture pose when it has that name.
- `docs/pitfalls/look-and-rendering.md`: note on the `+` build label and the new presets.

## Verified
- `cargo build --release -p orvale_game --locked` (Linux). Note: the game binary is `orvale_game`'s `terrane_app` bin, so `-p terrane_app` does not rebuild it.
- Headless capture (Xvfb, software Vulkan) of the four pinned yaws on main 979e39a plus this change: all four clean. Footer reads `979e39a+` (tree dirty from this change, as expected).
- Earlier, on ce5682a: four yaws, a live run to 40 s, and leaf quality 0 and 3 were all clean headless.

## Not verified
- The reported slabs on Nate's PC: his build was `ce5682a+` (dirty). Not reproduced on clean main. The GPU run from a clean worktree was paused (PC focus issue, PR 379) and is not done.
- Title panorama load time and look: not changed.

## Next
- Once PR 379 is confirmed, run the four `title_yaw_*` presets on the PC GPU from a clean worktree, and check the footer has no `+`.
