# 2026-12-04: plants use the shared atmosphere

Changed
- fine.wgsl no longer has its own sky, fixed daytime light and fog. `PropLayer::new` now takes a WGSL prelude (the app passes `atmosphere.wgsl`) and the globals size; the shader uses `ambient_sky/ground`, `light_color` and `sky_fog`, so plants follow the time of day, the haze and night like the blocks. The whole app `Globals` is written to the props uniform (was the first 208 bytes). The wind clock is `g.sky_time.z`.
- Seasonal plants: the biome-tinted grasses and ferns run through `season_albedo` like the ground they grow on (spring, autumn, winter frost). Flowers, mushrooms and the rest keep their own colours. A prop's traits (wind sway, seasonal) pack into the instance's 4th float: `PropTraits`, `PropLayer::set_traits`, `orvale::sprites::world_sway/world_seasonal`.
- Presets `plants_night` (autumn view, 23:00) and `plants_winter` (forest view, winter day 13:00). `+h=` and `+d=` suffixes also work on any plants_* preset.
Verified: tests pass, naga validates prelude + fine.wgsl, plants_night and plants_winter render under lavapipe (plants dark at night; ferns frosted in winter).
Not done: plants take no shadows or lantern light, and no underwater tint (they sit above sea level, but the camera can be under water). Not seen on a GPU.
