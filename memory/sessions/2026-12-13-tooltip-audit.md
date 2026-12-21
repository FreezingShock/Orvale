# Tooltip and UI consistency audit (13 Dec 2026)

## Made
- Audit page `docs/audits/AUDIT_TOOLTIPS_2026-12-13.md` (findings and open list).
- Fixes in orvale_core: `tip::material_tag`, `material_lines`, bow tag and damage line, `kind` says SPEAR, `tip_blocks::family_name`, single-rank family text. Test module `wording_tests`.

## Verified
- Read all 563 tooltips through `codexdump`. `cargo test --release -p orvale_core` passes (1014 tests).

## Not verified
- No capture of the painted tooltips (headless run not done), not seen on a GPU. Text only.

## Next
- PC capture of spear, bow, arrow, dye, sigil, crest tips. Decide the open items in the audit page (Oak Axe, food text).
