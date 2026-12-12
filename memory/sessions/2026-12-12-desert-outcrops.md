# 12 Dec 2026: desert outcrops and more tufts
## Made
Flat andesite outcrop patches on open desert sand (salt DESERT_OUTCROP, terrain.rs cover chain, slope under 2, off trails) and desert tuft density 0.3 to 0.5 (audit finding 2).
## Verified (and how)
terrane_core and orvale_core tests pass (desert coverage test stays under 6%). Lavapipe capture seed 7 plain: /mnt/project-files/worldgen-audit/outcrop_s7_plain.png. Digests: 7 77d86bff6cf974fc, 2026 cbd4135c1d0587d1, 1 010f7ea431938360 (on main without PR 1158).
## Not verified
Real GPU. The patches read dark and blotchy from the air; a lighter rock (calcite or granite) may look better. No new shrub art: only the existing dry tuft.
## Next
Nate's look pick on the patch colour.
