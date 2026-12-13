# Seamless sleep: the dwarf in bed and an orbiting camera (12 Dec 2026)

## Made
- Nate: "make it seamless (the player isn't allowed to move and teleports when able to move again) and make the player
  shown and animate when sleeping ... animate the camera and pan around the player, orbit it around".
- `orvale_core::sleep` rewritten: phases Lying, Dawn, Rising; `Step::Rise` moves the unseen body to the wake cell at the
  start of the climb out, so control returns where the picture is (the old pop came from snapping body and view at the
  end). `Sleep::figure` turns the dwarf about its middle onto its back; breath, head roll, shut eyes, quilt amount.
- `beds::quilt`: a draped quilt in the bed's colour pulled up to the chin (Rest now carries the bed colour).
- `terrane_app/src/app/rest_cam.rs` (no game words): orbit round the bed with wall clearance (uses the now public
  `terrane_core::camera::clear_distance`), and a polar pull between the player's view and the circle.
- `character.rs`: `sleeping_pose` (all joints ease straight, forearms over the belly), `draw_quilt`; the figure is hidden
  while the camera is inside its head. No aim (outline, block card) while in bed.
- Engine `bed::rest_pose` (the old pillow camera) removed.

## Verified (and how)
- cargo test: orvale_core 896, terrane_core 434, terrane_app 331 (new: no frame pops the feet, figure ends on the wake
  cell, dwarf lies flat even from mid-stride, quilt drapes, orbit clearance, pull never crosses the bed). Clippy clean.
- Headless lavapipe run of `bed_sleep.input` (frame waits): climbing in, circling in the room and in the open, dawn,
  climbing out, early leave by W; all PASS. Captures in /mnt/project-files/beds-wool/sleep-v2/.

## Not verified
- Real GPU and real frame rate (the software renderer runs at 2-5 fps, so motion smoothness is judged from the tests,
  not seen). Third-person view going in and out of bed (the blend ends on the live third-person camera; not captured).

## Next
- If Nate wants it: a slower orbit or a fixed side view as a setting; a yawn/stretch on waking.
