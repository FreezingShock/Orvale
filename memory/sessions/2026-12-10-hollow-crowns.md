# Hollow crown cores (10 Dec 2026)

## Made
- `tree::clump` drops about a third of the core cells (e <= 0.55), so crowns have air pockets and holes show sky.
- World digest changed; natural sideways-log points in `logs::NATURAL_LOGS` moved to new spots (seed 7).

## Verified
- cargo test terrane_core + orvale_core pass; headless captures bushy-leaves/hollow_*.

## Not verified
- On a GPU. At 80 blocks forests still read as one mass (neighbouring crowns merge); next: mid-distance hole share.
