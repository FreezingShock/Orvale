# Battery saver is opt-in on every platform
Status: accepted (coordinator relay for Nathan, 11 Dec 2026)

`auto_battery_saver` defaulted on for macOS, so an 8 GB Air on battery ran at a 30 fps cap with cloud shadows off. Default is now off everywhere; the Options toggles still work. A settings.txt that already says `auto_battery_saver = true` keeps it: flip it in Options > Saver on battery.
Chunk budget left at 192 MB for 8 GB or less (chunk data in view is ~16 MB; no evidence the cap is the bottleneck). Memory toggles (TERRANE_LEAF_INDEXED, LAZY_CARDS, POOL_TRIM) stay off: look-identity is not verified on a Mac.
