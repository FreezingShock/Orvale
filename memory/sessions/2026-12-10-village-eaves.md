# Eaves and doorsteps taken out (10 Dec 2026)

## Made
- PR started as slab eave tips plus a cobble slab stoop. Nathan pinned both on door_cottage.png ("why slabs here"). Both read as weak: the eave slab was a thick flat band with a half-block gap above it, and the stoop was a lone half-block lump in front of a door whose floor is at ground level (no real step up).
- Removed both. Eaves are plain roof stairs again; no stoop. `roof_name` kept for the stair material.
- Test exemption for stairs and slabs in `village_lanterns.rs` stays (stairs still overlap roof blocks).

## Verified
- `cargo test -p orvale_core` passes.

## Not verified
- Not re-captured after removal, not benched, not on a GPU. Only seed 7.

## Next
- Door steps done properly need the door floor raised or a stair up to a raised sill; decide with the house shell. New blocks, least art first: timber beam, hay bale, window shutters, flower box, barrel, hanging sign, well winch.
