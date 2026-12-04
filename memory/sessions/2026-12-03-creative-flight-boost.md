# 2026-12-03 Creative flight: no ceiling, Tab boost

- Flight has no height cap: above the world's top chunk (and over unloaded chunks while flying) collision reads air.
- Holding Tab while flying eases in a 6x speed boost (FLY_BOOST) and widens the FOV up to 30%.
- Verified: core test `boost_makes_flight_much_faster`; all core and app tests pass; release build OK.
- Not verified: not played; no wind/streak particles yet; boost feel at 6x untested by Nathan.
