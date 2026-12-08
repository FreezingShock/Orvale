# The spawn village takes the autumn biome for every seed

Status: Decided

**Status: Decided** (5 Dec 2026, from `docs/plans/world-immersion.md` item W1). Nathan approved it for every seed. Not
built yet; it changes the world for existing seeds.

**Why:** The spawn village has no biome of its own. It takes whatever the noise gives the origin, so seed 7 spawns on
marsh, seed 2026 on snow at height 191, and seed 1 in desert (measured on `origin/main` at `812bb7f`). The seasons rule
says a new world starts in autumn, and the village should read as the cozy autumn village.

**What is planned**
- Inside the spawn plaza's flat pad, the biome is Autumn, with a feather of about 16 blocks past the pad. The grass colour
  blend uses the overridden biome.
- No new salt. Gencache's source list includes `terrain.rs`, so the disk chunk cache is invalidated for every seed.
