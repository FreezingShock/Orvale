# Companion follows the player in the world (12 Dec 2026)

## Made
- `terrane_app/src/follow.rs`: generic float-beside motion. Exponential damping (`1 - exp(-rate*dt)`, frame-rate
  independent), max lag 2.5 blocks, snap when the anchor jumps > 10 blocks or a frame gap > 0.5 s, sine bob, facing
  damped the short way round. Anchored at the body's eye (no head bob) and the yaw only, so looking up/down never swings it.
- `hud::model::Pet`: draws the active companion's model (open faces only, no item rim) at 0.46 blocks (0.32 small),
  cached per companion, skipped within 0.45 blocks of the camera, on the title and while sleeping. F1 leaves it.
- `companion::Show` (shown/hidden, right/left, normal/small, bob/still), saved as `companion_show` (only when not default).
- Pen page: two compact rows of those options under the side column; stats stop early so the perks line never overlaps.
- Script line `side <item>`; script `docs/workflow/input-scripts/pet_follow.input` (walk, `/tp`, turn).
- Models: owl perch removed (it floats now), tortoise legs re-joined (the shell's flat cut took their middles),
  hedgehog and mole feet two voxels tall, mole paws reach the body.

## Verified (and how)
- `follow::` unit tests (frame-rate independence, snap, max lag, gap, short turn). Codec round trip with options.
  Boundary guard. Headless lavapipe run of `pet_follow.input` (seed 7): fox beside the right shoulder, beside the player
  on the frame right after `/tp 400 90 -300`. Pen page screenshot at 1280x720.
- Bench (`pet_bench`, 4-core cloud box, CPU only): 13-22 us per frame, 940-1584 triangles, per companion.

## Not verified
- Real GPU look and feel of the smoothing (PC check after merge). During a fast mouse turn the pet can pass through the
  player's head in third person (it swings round the anchor with lag).

## Next
- Optional: wing flap for owl, bee and drake; a soft shadow under the pet.
