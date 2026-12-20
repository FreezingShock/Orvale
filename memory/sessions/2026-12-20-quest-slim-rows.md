# Two quest rows on a short screen (20 Dec 2026)

## Made
- New slim quest row (36 pt: name, arrow or pin, pixel count on one line, thin bar below). `fit` folds both quest rows to slim when two full rows (66 pt) would not fit, before it trims or drops anything. Two slim rows fit at 1280x720.
- Tests: short plate shows two slim rows; tighter plate keeps one; rising errand stays.

## Verified
- orvale_game lib tests pass. Headless hud_info_side at 1280x720: two slim rows.

## Not verified
- PC GPU look.

## Next
- PC rerun of pin + corn at 720p.
