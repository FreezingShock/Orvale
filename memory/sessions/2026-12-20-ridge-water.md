# 2026-12-20 Ridge water channel (spring pool to reservoir)
## Made
- `Network::ridge_channel` in garden_water.rs: a 2-wide channel at the spring pool's level on a straight line spring centre to reservoir centre. Buried tunnel in high rock (flat brick walkways, chain + hanging lantern every 8), cutting over low ground, bridge with piers over the valley. The reservoir end is a settled fall into the lake. Replaces the dry tunnel of PR 1720.
## Verified
- cargo test garden_ (78 pass, incl. settled water, no floating water, new channel-continuity test). Headless capture of the valley bridge looks right.
## Not verified
- Inside the buried section and portals only by test, not captures; no GPU/PC run. Window waterfall (B) NOT built.
## Next
- Window waterfall on the south face into a small pool; GPU check.
