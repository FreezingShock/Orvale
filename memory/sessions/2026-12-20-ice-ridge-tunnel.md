# Ice ridge tunnel (20 Dec 2026)

## Made
- Mockup of the ridge connection (A/B/C) on /mnt/project-files/ice-ridge/ridge_mockup.png.
- `garden_layout/tunnel.rs`: a straight bore into the snowy north ridge from the pass between the spring pool (170) and the hill reservoir (166): mouth (47,-117) to a round chamber at (10,-138), floor y169 (stone-brick walking strip, stone either side), three blocks of air, stone-brick portal frame, a chain and hanging lantern on the walls every eight blocks, flat ground. Cut only where the ridge is at least five over the floor, so the outside is untouched (test `the_ridge_tunnel_is_buried_and_flat`).
- Hooked into `garden_layout::overlay` (first in the chain, y 168-174 only).

## Verified
- garden tests pass; headless captures in /mnt/project-files/ice-ridge/ (t_inside, t_mouth show floor, lanterns on chains, portal frame; views.txt).

## Not verified
- Chamber and outside views not reviewed closely; GPU; the tunnel stops in its chamber (no connection to the spring pool or the reservoir yet: A and C in the mockup need the ground between to be cut and the water edges finished). The pass between B and C is open ground.

## Next
- Continue from the chamber to the spring pool (A) and a gate at the reservoir (C); decide the ridge walkway.
