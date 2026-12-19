# 2026-12-19 Unify outline and glint across held, icon, drop, crop

## Made
- `hud/model.rs`: one painter, `draw_shine` (outline shell with far push, clear copy, glint fill), used by held items (both views) and by dropped items. A drop keeps its rarity outline always; enchanted gear drops also get the glint fill (follows the Options glint toggle) and the outline is pushed behind the model as the held fix does (`DROP_RIM_FAR`).
- Drop mesh cache key now includes rarity and enchanted, so two swords of different rarity no longer share one drop colour.
- Heap copies 2 and 3 of a stack skip the halo and glint (drawn once on copy 1): rime sword x3 14634 -> 11526 verts.
- Sample drops (`hud_drops*`) now include an enchanted sword and pickaxe. Bench: `drop_vertex_bench` (ignored test).

## Verified
- Builds (Linux), `cargo test -p terrane_app --lib hud` passes, vertex counts from the bench.

## Not verified
- No look check: headless captures on seed 7 spawn inside a leaf wall and other seeds showed no drops. Needs a GPU/PC look at `hud_drops`. Crops (prop highlight) still use their own pipeline; it already shares the colours and toggles.
- A log/cobble drop's cost is its model faces (~5.9k verts), not the rim (tens of verts); cutting that needs a model change, not this.

## Next
- Look check on PC; rebase on the drop instancing PR (#1692) if it lands first.

## Update (same day, Nate: optimise, glow = rarity)
- Halo and ground pool now use the rarity colour (were the item's own colour). Outline alpha uniform with held (235).
- Back-facing model faces and glint faces are skipped at draw (`faces_cached_facing`, `glint_faces(.., eye)`): same pixels, fewer vertices. Verts per drop (full, 1 copy): oak log 5910 -> 2244, cobble 9906 -> 3228, rime sword 4866 -> 3996, enchanted sword 7926 -> 5526 (x3 heap 23814 -> 10446).
- `hud_drops_rarity` capture: all 7 rarities via capture-only override (`force_drop_rarity`).
- Not verified on GPU; capture is lavapipe, seed 5.
