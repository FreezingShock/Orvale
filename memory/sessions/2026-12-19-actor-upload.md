# Cheaper actor upload (19 Dec 2026)

## Made
- `actor::solid_first`: the solid-then-see-through split of the frame's triangles in one pass, and no copy at all when nothing
  is see-through (the frame is written as it stands). Same for instanced boxes. Test `solid_first_matches_the_two_pass_loop`
  compares it with the old two-pass loop on random frames (identical order and split).

## Verified (how)
- PC char_prof (main 20c5eb16, farm storm, inst): `upload` was the one big part of the character span, 0.86 -> 2.94 ms mean
  through the storm; drop geometry (body, shine, halo) each under 0.8 ms worst.
- Cloud captures cleave, frostfall, night with `TERRANE_FIXED_CLOCK=1`: byte-identical to before. terrane_app tests pass.

## Not verified
- The PC saving (needs an idle-PC rerun of scripts/drop_stress.ps1: compare `upload` in the char_prof lines).

## Next
- If `upload` is still the largest part: split solid and see-through verts at push time, so no scan is needed.
