# Villager name tags and bubbles (15 Dec 2026)

## Made
- crowd::bubbles_ui draws all name tags first on a soft ink backing, then speech bubbles lifted clear of every tag and bubble.
- Plate distance fade starts at 85% of range (was 70%), so tags in a group no longer wash out.

## Verified (and how)
- Headless capture villagers_talk: bubble clear of Tobin's tag, Ilsa's tag readable.

## Not verified
- GPU look. The dim villager in the PC motion clip: same fog path as terrain (actor.wgsl sky_fog) and it starts as the rain does, so read as rain haze, not a figure bug.

## Next
- PC rerun of villagers_talk.
