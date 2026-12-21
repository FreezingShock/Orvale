# 2026-12-13 Ground blend: wrong-side dirt in mosaics

## Made
- `blend::face_fringe` keeps only the two highest-ranked spiller kinds per face; other edges stay hard.
- Rust stress test over random 7-block layers; mosaic lab patch and two views in the blend audit.

## Verified (and how)
- cargo test -p terrane_core blend: 21 pass; stress shows 0 edges from the wrong block.
- Headless lavapipe before/after of audit_mosaic_*: /mnt/project-files/blend-dirt/.

## Not verified
- Real GPU look. Perf not benched (CPU change per fringed face, tiny).
- Third and fourth kinds now draw no fringe; exact version needs a wider table.

## Next
- If Nate wants it exact: 4-source word, bench load first.
