# 2026-12-20 Ridge window waterfall (B)
## Made
- `Network::window_fall` (garden_water.rs): from the ridge channel, a one-wide water bore leaves the buried stretch toward the mountain's south face (shortest cut, 6-30 long, picked by sample), and the water falls out of the face into a 3x3 plunge pool (settled fall by `settle`). Chosen cut: sample 116, 26 blocks, pool near (-4,-116), surf 162.
## Verified
- cargo test garden_ (83 pass incl. settled water). Headless capture /mnt/project-files/ice-ridge/win/w_pool.png shows the fall into the pool.
## Not verified
- No GPU/PC run. The pool is now seated in rock (no brick pedestal); the 26-block bore is long and not walked in game.
## Next
- PC frame of the window and pool; maybe shorten the bore by moving the window to a nearer face.
