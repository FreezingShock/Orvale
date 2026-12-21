# Onion crop
## Made
- Crop::Onion (8 stage blocks onion_sprout..onion_crop, ROOT_CROP_DEFS 32->40), onion_models.rs (4 plants per cell, hollow quills over a swelling bulb, ripe quills tallest and bowed), sprites crop_onion_<stage>[_b] (sway and per-stage aim boxes through the shared rules), items orvale:onion and orvale:onion_seeds (icons, 1 onion -> 2 seeds, collection ladder like corn, Uncommon rarity, creative order, Farming Sack, recipe viewer hint, hud lists).
- CROP_RULES row: growth 1.1, rich 1.4. Stage XP and the replant deduction apply through the shared rules.
- Farm lab row z=13, views farm_lab_onion_stages and farm_lab_onion_ripe. Garden picks crops by hash over Crop::ALL, so onion fields appear on their own; corn cell floor in the audit lowered 600 -> 450 and an onion audit (>=300) added.
## Verified
- orvale_core lib tests (1393 pass), release app built, captured headless on lavapipe, looked at both shots (/mnt/project-files/garden-crops/).
## Not verified
- Not run on a GPU. The ripe view is aimed at the row edge; onion quills are single-cell columns, may look thin. Vertex cost not benched.
- Uncommon rarity on the items only; no tier gating by Farming level yet.
## Next
- Cabbage, strawberry (regrow mechanic).

- Brought up to date on 21 Dec (orchard crops kept; Garden audit corn floor lowered 450 -> 300 because a new crop reshuffles the fields). Tests pass; not seen on a GPU.
