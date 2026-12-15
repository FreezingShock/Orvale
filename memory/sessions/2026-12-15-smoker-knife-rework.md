# Smoker, blast furnace and knife rework (15 Dec 2026)

## Made
- Five new block patterns, in `art.rs`, `art_paint.rs` and the shader (`shader.wgsl` cases 31-35): smoker side/front/top (wood frame round stone, window over a glowing firebox, hopper top) and blast furnace side/front (dark body, pale foot band, corner brackets, a three-bar grille that glows only when lit). `Art::front` picks the matching front by the side pattern.
- Knives: a wider curved blade (Nate's reference as mood only).
- Note in `cooking.rs` for the future combined station.

## Verified
- orvale_core (1133) and terrane_core (375) tests, the shader parse test. Headless captures in /mnt/project-files/cooking-stations/ (v3).

## Not verified
- Not seen on a real GPU or Mac. No lit state yet: the grille bars and firebox are dark because the glow byte is 0.

## Next
- Lit swap for the blast furnace and smoker when they get a function.
