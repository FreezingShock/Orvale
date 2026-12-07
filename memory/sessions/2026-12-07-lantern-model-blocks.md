# 2026-12-07 Lantern model blocks

## Made
Generic `terrane_core::model` state system, lantern states (ids 16, 80-84), lamp marks, model-aware ray and outline, placement by face and support, support-loss cascade, save by name, `state_block` worldgen API, village rework, lab fixture, presets (`lantern_lab`, `village_tavern`, `village_lamppost`, night variants), script command `stand`, `lantern_place.input`, docs/engine/MODEL_BLOCKS.md.

## Verified
terrane_core, orvale_core tests green; terrane_app green except `the_pack_clears_the_hotbar_at_common_sizes`, which also fails on main without these changes. Worker unit tests for each state, refusal, drop, cascade and chunk border. Headless Linux (software renderer) captures of the lab, tavern, lamppost and four scripted placements. fmt clean. Clippy: one existing warning in plan.rs.

## Not verified
Any GPU run (PC or Mac). Night light on a GPU. The reference art match was judged by eye on software renders. The world changes at the village and lighthouse, so digests of those chunks differ by design.

## Next
PC GPU check of the presets and script. Fences as lamppost parts. Hanging chain variants and a second model block (use docs/engine/MODEL_BLOCKS.md).
