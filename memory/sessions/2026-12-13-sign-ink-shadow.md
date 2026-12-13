# Sign writing readable in sun and shade (13 Dec 2026)

## Made
- `sign_view::world_ui` draws a one-point shadow under the writing in the opposite ink (cream under plum, plum under cream). The ink rule is unchanged (plum on the palest woods, cream on the rest).
- Checked what is left of the block-families work: stone walls (#1200, with polished stones, slabs and stairs) and sign text (#1211) are both merged. The terrain-slab worry in the stone-walls log is stale: `carpentry::all_slabs` marks them and `every_slab_block_is_an_engine_slab_with_its_base` covers them.

## Verified
- Headless lavapipe run of `sign_text.input` (all PASS), screenshots in /mnt/project-files/sign-walls/. Before: oak board in shade measured about (90,62,55) against a palette of (207,164,104), so the lit board is far darker than its palette. Picking ink by palette contrast (tried first) made oak plum on dark brown and unreadable; reverted. With the shadow, cream on shaded oak reads well.
- `cargo test --release -p orvale_core -p terrane_app` passes.

## Not verified
- Full-sun look of cream-on-oak with the shadow (capture was at 9 AM, in shade). Real GPU. Wall signs in a capture (the script could not aim at a vertical face; the writing-face geometry is covered by the unit test for all 8 states). Real key routing on PC/Mac, IME.

## Next
- PC/Mac hands-on: type on a sign at noon, one wall sign, one birch sign. Sign text in the Codex.
