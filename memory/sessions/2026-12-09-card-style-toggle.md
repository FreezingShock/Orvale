# 9 Dec 2026: soft leaf cards behind a toggle

## Made
- `TERRANE_CARD_STYLE=soft`: 6 cards per leaf cell (was 4), tilt 0.2 to 0.6 rad (was 0.5 to 1.1), and no extra close-range holes (card kind 6 in `fs_leaf`). Default is unchanged.

## Verified (and how)
- Headless `leaves_close` on lavapipe, default vs soft: `/mnt/project-files/render-audit/leaves_close_cards_default_vs_soft.png`. Soft shows fewer sky gaps and reads as a mass; sheared streaks remain at the silhouette.

## Not verified
- Nothing on a real GPU. Quad count per leaf cell goes up by half in soft mode, so a PC frame-time check is needed before it could become the default.

## Next
- Nate's pick (default, soft, or the solid faces near the eye); then a PC A/B of leaves_close and leaves_forest_edge with and without the variable.
