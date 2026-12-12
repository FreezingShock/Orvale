# Session 2026-12-12: icon polish

## Made
- `hud/icon_fx.rs`: enchant shimmer (additive violet sweep masked by a cached white alpha copy of the icon), rarity
  sparkles, pickup burst. `model::fx_wants` reads the stack. `paint_icon` calls it, so every icon surface gets it.
- Pickup pop and burst now reach Pack bag slots, not only the hotbar (`Hud::picked_up`, `Hud.bursts`).
- Capture presets `hud_iconfx_{hotbar,pack,burst}_t<ms>` hold the effect clock for filmstrips
  (/mnt/project-files/icon-polish/).

## Verified (and how)
- Builds on Linux, core tests and boundary guard pass, two new unit tests for `fx_wants`.
- Headless (lavapipe) captures show the sweep moving across the enchanted sword and helmet, sparkles on Rare+, burst rings.

## Not verified
- Not benched on a real GPU. Cost per enchanted icon is one 10x10 mesh (about 200 triangles) and a few lines per
  sparkling icon; a full bag of enchanted gear is the worst case. Needs the PC run (toggle off for the A/B).
- Windows and Mac builds rely on CI.

## Next
- PC GPU check with `TERRANE_ICON_FX=0` vs default on the Pack with a full enchanted bag.
- Held and dropped items, and a settings switch, if Nate wants them.
