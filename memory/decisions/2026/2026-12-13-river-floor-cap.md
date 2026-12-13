# River water capped at the valley floor; no hanging-valley lift

Status: accepted (Nathan, 13 Dec 2026 01:46 UTC: "the waterfalls are too huge and not realistic, waterfalls should
just be used when big height differences occur naturally"; "why are there huge rock walls and big waterfalls?").

- Supersedes the hanging-valley plan (part 3 of the watershed overhaul): streams are never lifted to make drops.
- A channel's water level is capped at the valley floor under it minus BANK (`landform::river_under`). On main after
  the graded valleys (#1159), streams kept levels up to 32 blocks over a lower valley that had cut the ground under
  them, and the bank code built stone walls to hold the water: the rock walls and huge curtains.
- Toggle `TERRANE_RIVER_CAP=off` for A/B.
