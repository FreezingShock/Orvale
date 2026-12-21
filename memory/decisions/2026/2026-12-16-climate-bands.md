# Climate bands, meadow clearings and one biome chain

Status: Decided (16 Dec 2026, Nate asked for a realistic biome-placement pass; picked by Claude, shares agreed with the coordinator: meadow cut slightly, not halved). Seen on maps only (no GPU).

## Decision
- `landform::climate_raw`: temperature is now a slow latitude-style band (seed-rotated direction, 8000-block warm-cold-warm cycle, +/-0.17) over 0.55 of the old noise; moisture gets a small 3-lobe belt (+/-0.07, wet at the warm centre, dry in the subtropics).
- One function chooses the land biome, `terrain::land_biome`, used by `column_full` and `climate_biome` (the spawn search), so they cannot drift.
- Meadow is no longer the fallthrough alone: wet flat lowland is meadow only in clearings (`MEADOW_GLADE` noise over `GLADE_AT` 0.44), otherwise it is wooded; cool dry ground (temp under 0.37, moisture over 0.40) is boreal pine forest.
- Altitude cooling is `ALTITUDE_COOLING` 500 blocks per 1.0 (was 400), so the snow line is higher.
- Result on seeds 482, 7, 2026, 1 (24 km square, share of land): meadow 31-34% to 23-26%, snow 18-21% to 13-16%, forest 9-10% to 14%, pine 5% to 7-8%, maple-spruce 9% to 12-13%, steppe 7% to 7-8%. Desert never borders snow (it did not before either).

## Not decided
- Rain shadow and distance-from-sea moisture (climate cannot read height: it feeds the height).
- Spawn village theme for a biome that is not the local one (spawn thread).
