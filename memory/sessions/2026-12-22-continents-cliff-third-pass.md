# Continents: stripes, slabs, stalactites, thin rock

## Made
- Beds with uneven thickness, fading seams, upright joints and calm patches.
- Saw-toothed lips and hollow roofs, bites a few blocks deep over faces, crooked and more frequent broken blocks.
- Cone stalactites in clusters; no lip over a narrow slot; wider gorges; less one-column noise on plateau faces.
- `cliffs::trim` removes one-block webs and fins. The loose-rock search only visits columns still unreached.

## Verified (and how)
- `cargo test --release -p terrane_core -p orvale_core`, clippy `-D warnings`.
- Before and after renders at the PC's nine poses (seeds 7 and 1).
- 864 chunks at cliff sites, five runs each: median 5.15 s on main, 5.34 s here (noisy box, no real difference).

## Not verified
- No real GPU. Stalactites were not seen clearly in any render. Far levels of detail still differ from near ones.

## Next
- Nathan's style pick, then delete the other. A PC load run near the cliffs.

## Lessons
- Check the base picture is from the build you think
