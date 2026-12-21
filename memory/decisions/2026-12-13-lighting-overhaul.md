# Lighting overhaul: moonlit night, golden hour, god rays v2, bloom and grade
Status: accepted (Nate, 13 Dec 2026, answers to six scope questions). Look changes are on by default, each behind a toggle.
Why: night was as bright as dusk, golden hour looked dull, noon washed out, and the old god rays cost 8 to 9 ms on
the PC while barely showing. The shader-pack shots Nate sent are mood references only (nothing copied).
Nate's picks:
1. Night = moonlit like his harbour shot: deep navy, silhouettes readable, full moon brighter than new moon, lanterns
   the main warm light.
2. Tone curve and bloom: yes, behind toggles (`TERRANE_POST`, `TERRANE_BLOOM`, `TERRANE_GRADE`).
3. God rays like his cherry-blossom shot: strong soft shafts at dawn and dusk, faint at noon, none in overcast, and cheaper.
4. Backlit leaves and grass glow warm: yes. `TERRANE_LEAF_WARM` (other PR) stays as is.
5. Distance haze: yes, moderate (warm toward the sun, bluer away).
6. Water reflections: yes, LAST, own PR, toggleable, with on/off photos.
Fixed points kept: grid-snapped shadows, blue-purple shade never black (post grade has a blue-purple floor), fog into
sky colour, no image textures. `TERRANE_LIGHTING=old` brings the old look back for comparisons.
