# Profile and Pack gear blocks match (10 Dec 2026)

## Made
- Shared `pack::section_title`; Pack and Your Profile titles use it. Profile gear block rebuilt on Pack constants with
  the Pack's blanks and glass window, centred; footer moved under the attributes on this page.

## Verified (and how)
- Captures `hud_pack` and `hud_book_profile` at 1280x720 (xvfb + lavapipe), side by side:
  /mnt/project-files/menu-overhaul/pack_vs_profile.png. terrane_app 295 and orvale_game 27 tests pass.

## Not verified
- Real GPU look of the glass window in the Profile frame.

## Next
- Shared label-tip content (hud_label_tip.rs) for tab and face tips.
