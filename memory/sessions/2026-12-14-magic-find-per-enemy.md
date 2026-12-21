# Magic Find per enemy (14 Dec 2026)

## Made
- Magic Find is Fortune-style (Nate's pick): every drop gets MF/100 extra sets, whole part guaranteed, fraction a chance of one more; no cap, no 10% base (`bestiary::extra_sets`, `drops::lucky`). Matches SkyBlock 0.27.3.
- Each creature's Bestiary page lists its drops after the ten tiers, edged and tagged by drop rarity (`drops::chance_rarity`: 50% Common, 20% Uncommon, 5% Rare, 1% Epic, less Legendary), tooltip with chance, amount, level gate, creature MF and bonus copies.
- The Magic Find attribute card lists the total MF per creature at Tier I+ (`hub::bestiary::magic_find_rows`).
- docs/game/BESTIARY.md updated.

## Verified (and how)
- cargo test -p orvale_core passes (new extra-set tests).
- Captures under Xvfb + lavapipe: zombie page with drop tooltip (preset), Magic Find card per-creature rows (scripted input, before a spacing tweak).

## Not verified
- Not seen on a real GPU. Magic Find card after the spacing tweak not re-shot (scripted run drifted on a random drop). LUCKY FIND toast with the new rule not seen live. Balance of extra sets at high MF.

## Next
- Re-shoot the Magic Find card on the PC; tune drop rates if MF stacks high.
