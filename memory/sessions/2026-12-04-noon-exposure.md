# Noon exposure fix (4 Dec 2026)

After #140, PC captures showed midday too pale: a high, near-white sun struck top faces head on and washed the
plaza to white. The high sun is now warm (0.80, 0.66, 0.50) and reaches that colour later (sun height 0.70), the
summer boost is 6% (was 12%), and the day sky ambient is a little lower.

Verified: headless lavapipe captures of noon_village, season_summer and sky_golden; compared with the pre-#140
noon_village PC capture. Not verified: the PC GPU look after this change.
