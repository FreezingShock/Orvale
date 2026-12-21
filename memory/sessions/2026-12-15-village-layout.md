# Village layout and paths (15 Dec 2026)

## Made
- `village_layout.rs`: one table for building lots, farm plots (wheat/barley with water channels), roads, exits and waymarks. village.rs reads it.
- Four fixed marked exits with gates and waymark cairns, merged with world trails.
- Two new crop plots (barley south-west, south) and water channels in all four.

## Verified
- `cargo test -p orvale_core --test village` (10 pass); `villagesheet` top view seed 7.

## Not verified
- In-game look, GPU, other seeds' pictures, villager pathing to the new plots and exits.

## Next
- Houses thread fills `SLOTS`; farm thread plants crops in `FARMS` crop plots (growth stages) and may add pump/tools. Pastures/orchard unchanged.
