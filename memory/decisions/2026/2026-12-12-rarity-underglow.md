# Rarity outline: Underglow (12 Dec 2026)

Status: Accepted (Nate, 12 Dec, picked C on the mockup card)

- Slots show rarity as a stepped wash rising from the foot of the well (five grid-snapped bands, fading upward). It replaces the Halo ring (8 Dec pick). Mockup round: Halo, Chamfer, Underglow, Rim, Gem, Aura, Tabs; losers deleted from `RarityLook`.
- One painter, `hud::hotbar::paint_rarity`, used by the hotbar, Pack, creative grid and the Hearthbook's Collections slots.
- Hearthbook: rarity shows only while the slot is unlocked (Nate's 10 Dec rule); the old rarity-coloured edge on those slots is gone.
- Why: reads fastest on busy item art, fits the sunset, grid-snapped look.
- Update (12 Dec, Nate after a PC GPU check): Common's grey Underglow was nearly invisible and read like a progress bar, so Common draws no glow anywhere. The hotbar, bag and creative already skipped Common; the Hearthbook's Collections slots now do too.
