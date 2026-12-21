// Terrane look, first pass: flat palette colors, three-tone faces, fog that takes the sky's color.
// Shadows are looked up at a world position snapped to a sub-block grid, which makes their edges square.
// The globals, the sky, the light colours and the fog come from atmosphere.wgsl, which is put in front of this file.

// Detail levels that can crossfade. Must equal RING_SLOTS in render/mod.rs.
const RINGS: u32 = 6u;

// Ring crossfade, mirroring terrane_core::lod::keep. Ring l's box is rings[2l].xyz to rings[2l+1].xyz and its
// chunk size is rings[2l].w. Levels that are not in use are zero boxes, which contain nothing.
fn ring_lo(l: u32) -> vec3<f32> { return g.rings[2u * l].xyz; }
fn ring_hi(l: u32) -> vec3<f32> { return g.rings[2u * l + 1u].xyz; }
fn ring_size(l: u32) -> f32 { return g.rings[2u * l].w; }
fn ring_inside(l: u32, p: vec3<f32>) -> bool {
    return all(p >= ring_lo(l)) && all(p < ring_hi(l));
}
// Horizontal distance from p to the nearest edge of ring l, inside positive.
fn ring_inset(l: u32, p: vec3<f32>) -> f32 {
    let lo = ring_lo(l);
    let hi = ring_hi(l);
    return min(min(p.x - lo.x, hi.x - p.x), min(p.z - lo.z, hi.z - p.z));
}
// The chunk's coverage mask (pool.rs `cover_mask`, instance bits 21 up): bits 0-7 say the finer level draws that
// octant of the chunk, bit 8 that the coarser chunk over it is drawn. Mirrors terrane_core::lod::octant.
fn octant_covered(lod: u32, p: vec3<f32>, mask: u32) -> bool {
    let half = ring_size(lod) * 0.5;
    let o = vec3<u32>(vec3<i32>(floor(p / half)) & vec3<i32>(1));
    return ((mask >> (o.x | (o.y << 1u) | (o.z << 2u))) & 1u) != 0u;
}
// The share of a coarse chunk's size the finer copy takes to fade out (terrane_core::lod::FINE_FADE). The gap left
// before the coarse copy yields is what keeps both from dropping one pixel.
const FINE_FADE = 0.5;
// Whether ring `lod` draws the fragment at p, for the threshold t from dither_t. Across the band where a
// finer ring meets this one, the fine copy keeps the fragment while t is below its fade, then this copy does.
// Mirrors terrane_core::lod::keep_masked: a coarse chunk yields only where its finer chunk is on screen, and a fine
// chunk fades only where its coarser chunk is, so nothing yields to a level with nothing there.
fn ring_keep(lod: u32, p: vec3<f32>, t: f32, mask: u32) -> bool {
    if (lod > 0u) {
        // The coarse copy yields only once the finer ring is a whole coarse chunk deep. Across the band it stays, a
        // little further back in depth (vs_main `COARSE_PUSH`), so a ray that the fade lets through the fine copy
        // lands on it and not on the sky (terrane_core::lod::keep_v2).
        if (ring_inside(lod - 1u, p) && ring_inset(lod - 1u, p) >= ring_size(lod) && octant_covered(lod, p, mask)) {
            return false;
        }
    }
    if (lod + 1u < RINGS && (mask & 256u) != 0u) {
        if (ring_inside(lod + 1u, p) && t >= ring_inset(lod, p) / (ring_size(lod + 1u) * FINE_FADE)) {
            return false;
        }
    }
    return true;
}
// The point ring_keep tests for a face fragment: moved FACE_INSET against the face normal (0 +x, 1 -x, 2 +y, 3 -y,
// 4 +z, 5 -z), into the block that owns the face. Mirrors terrane_core::lod::face_point. Without it a top lying on a
// ring box's floor (a chunk line) was dropped by both rings: streaks of sky in the ground when flying up.
const FACE_INSET = 0.01;
fn face_point(p: vec3<f32>, f: u32) -> vec3<f32> {
    let s = select(FACE_INSET, -FACE_INSET, (f & 1u) == 0u);
    let a = f / 2u;
    return p + vec3<f32>(select(0.0, s, a == 0u), select(0.0, s, a == 1u), select(0.0, s, a == 2u));
}
// Ordered 4x4 dither threshold in (0, 1) for this pixel, from the fragment position.
fn dither_t(frag: vec4<f32>) -> f32 {
    let x = u32(frag.x) & 3u;
    let y = u32(frag.y) & 3u;
    let m = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
    return (m[y * 4u + x] + 0.5) / 16.0;
}
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_cmp: sampler_comparison;

// Shadow edges are squares this fraction of a block wide: 4.0 means quarter-block squares.
const SHADOW_GRID = 4.0;


// Ambient occlusion darkens the light toward blue-purple, never black. `ao` 0 is the deepest crease, and it reaches
// about half the open light there (was 0.80, too weak to read). The sun takes half of that darkening (see fs_main).
const AO_SHADE = vec3<f32>(0.52, 0.49, 0.66);
// Per-pixel lantern light (`lamp_light`): walls stop it, each lantern tested along LAMP_SAMPLES points on the way to
// the surface (see `lamp_visible`).
const LAMP_SAMPLES = 8u;
// The occupancy cube is this many blocks on each side (light_grid::SIDE).
const OCC_SIDE = 32;

// Underwater fog (`under_mix`) and the caustic light on the bed (`water_caustic`) live in atmosphere.wgsl.
// Strength of the caustic light on a lit face under the water, seen from under the water.
const BED_CAUSTIC = 0.9;

fn hash3(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.3183099 + vec3<f32>(0.1, 0.1, 0.1));
    q = q * 17.0;
    return fract(q.x * q.y * q.z * (q.x + q.y + q.z));
}

fn shadow(world: vec3<f32>, n: vec3<f32>) -> f32 {
    let ndl = dot(n, g.sun.xyz);
    if (ndl <= 0.0) { return 0.0; }
    // Snap to the centre of a grid cell, then slide back onto the surface so the point stays on this face.
    var q = (floor(world * SHADOW_GRID + n * 0.01) + vec3<f32>(0.5)) / SHADOW_GRID;
    q = q - n * dot(q - world, n);
    let l = g.light_vp * vec4<f32>(q + n * 0.08, 1.0);
    let uv = vec2<f32>(l.x * 0.5 + 0.5, 0.5 - l.y * 0.5);
    if (uv.x <= 0.0 || uv.x >= 1.0 || uv.y <= 0.0 || uv.y >= 1.0 || l.z >= 1.0) { return 1.0; }
    let bias = 0.00008 + 0.00012 * clamp(sqrt(1.0 - ndl * ndl) / ndl, 0.0, 6.0);
    let lit = textureSampleCompareLevel(shadow_map, shadow_cmp, uv, l.z - bias);
    // Fade out at the edge of the shadowed area so shadows do not end on a hard line.
    return mix(lit, 1.0, smoothstep(0.85, 1.0, max(abs(l.x), abs(l.y))));
}

@vertex
fn vs_shadow(@location(0) pos: vec3<f32>) -> @builtin(position) vec4<f32> {
    return g.light_vp * vec4<f32>(pos, 1.0);
}

struct VOut { @builtin(position) clip: vec4<f32>, @location(0) world: vec3<f32>, @location(1) color: vec3<f32>, @location(2) @interpolate(flat) face: f32, @location(3) ao: f32, @location(4) @interpolate(flat) seasonal: u32, @location(5) @interpolate(flat) lod: f32, @location(6) @interpolate(flat) glow: f32, @location(7) @interpolate(flat) art_id: u32, @location(8) bake: vec3<f32>, @location(9) @interpolate(flat) fringe: u32, @location(10) @interpolate(flat) tint: u32, @location(11) @interpolate(flat) fringe2: u32, @location(12) @interpolate(flat) tint2: u32, @location(13) @interpolate(flat) mask: u32 };

// 1.0 when the block cell at `cell` (in world block units) stops lantern light, 0.0 when it is open. Cells
// outside the occupancy cube are open: lanterns past its edge light as they did before the cube existed.
fn occupied(cell: vec3<f32>) -> f32 {
    let p = vec3<i32>(floor(cell - g.grid.xyz));
    if (any(p < vec3<i32>(0)) || any(p >= vec3<i32>(OCC_SIDE))) { return 0.0; }
    let i = u32(p.x) + u32(p.y) * 32u + u32(p.z) * 1024u;
    let bit = i & 127u;
    return f32((g.occ[i >> 7u][bit >> 5u] >> (bit & 31u)) & 1u);
}

// The share of the light from lantern `lamp` that reaches `start` unblocked, 0 to 1. It samples the path up to
// one block short of the lantern, which is the lantern's own block.
fn lamp_visible(start: vec3<f32>, lamp: vec3<f32>) -> f32 {
    let seg = lamp - start;
    let len = max(length(seg), 0.001);
    let run = max(len - 1.0, 0.0) / len;
    var blocked = 0.0;
    for (var k = 0u; k < LAMP_SAMPLES; k = k + 1u) {
        let t = (f32(k) + 0.5) / f32(LAMP_SAMPLES) * run;
        blocked = blocked + occupied(start + seg * t);
    }
    return 1.0 - blocked / f32(LAMP_SAMPLES);
}

// Soft shoulder for lantern-lit pixels: above 0.9 the brightest channel eases towards 1.0 and the other channels
// follow in proportion, so the pool stays orange-yellow and never clips to white. `lamp_r` (how much lantern
// light the pixel takes) fades the effect in, so pixels with no lantern light are untouched.
fn lamp_shoulder(c: vec3<f32>, lamp_r: f32) -> vec3<f32> {
    let m = max(c.r, max(c.g, c.b));
    if (m <= 0.9) { return c; }
    let eased = 0.9 + 0.1 * (1.0 - exp(-(m - 0.9) / 0.1));
    return mix(c, c * (eased / m), clamp(lamp_r * 3.0, 0.0, 1.0));
}

// The warm light of the nearest lanterns at this point, facing the surface normal n, per pixel: what figures, the
// hand and moving props take (they have no baked light), and the terrain too when LOOK_BAKED is off. It follows the
// baked pools (atmosphere.wgsl `block_light`): each source falls one step per block from its own level (a candle 6, a
// lantern 14), and sources close together settle at the brightest one instead of adding up, as the flood fill does.
// Walls stop each one. A slot's w is twice the level plus the fade, 0 to 1 (render/mod.rs `LampFade`).
fn lamp_light(world: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var best = 0.0;
    var best_level = 0.0;
    for (var i = 0u; i < 16u; i = i + 1u) {
        let l = g.lamps[i];
        // 0 is an empty or fully faded slot.
        if (l.w <= 0.0) { continue; }
        let source = floor((l.w - 0.00001) * 0.5);
        let fade = l.w - 2.0 * source;
        let v = l.xyz - world;
        let d = length(v);
        let level = (source - d) / 15.0;
        if (level <= 0.0) { continue; }
        let k = block_light_k(level) * fade;
        // A lantern no brighter here than the best so far cannot win: skip its wall test.
        if (k <= best) { continue; }
        // The lantern's own model takes little of its own light (its bracket and frame read white-lilac otherwise).
        let own = smoothstep(0.35, 1.1, d);
        // A soft wrap: faces turned away still take a little of the light.
        let facing = 0.6 * max(dot(n, v / max(d, 0.001)), 0.0) + 0.4;
        // Start from the centre of the air cell in front of the face, so every face of a block shares one answer
        // and the edges of a shadowed area follow the block grid (no curved bands from sampling).
        let seen = lamp_visible(floor(world + n * 0.05) + vec3<f32>(0.5), l.xyz);
        let lit = k * facing * seen * own;
        if (lit > best) {
            best = lit;
            best_level = level;
        }
    }
    if (best <= 0.0) { return vec3<f32>(0.0); }
    return block_light_color(best_level) * (best * BL_GAIN * g.env.x * light_flicker(world));
}


// How far a chunk starts above its place while it assembles, in blocks. Matches ASSEMBLE_RISE in pool.rs.
const ASSEMBLE_RISE: f32 = 24.0;
const COARSE_PUSH: f32 = 0.002;
// The push never exceeds this many blocks along the ray (terrane_core::lod::COARSE_PUSH_MAX). Ground one block or more
// above the fine ground would otherwise sit exactly at the push at some distance, and z-fight there in a band of rows.
const COARSE_PUSH_MAX: f32 = 0.5;

@vertex
fn vs_main(@builtin(instance_index) inst: u32, @builtin(vertex_index) vi: u32, @location(0) pos: vec3<f32>, @location(1) color: vec4<f32>) -> VOut {
    var out: VOut;
    if (blend_on()) {
        let slot = vi / 6u;
        out.fringe = fringe_words[4u * slot];
        out.tint = fringe_words[4u * slot + 1u];
        out.fringe2 = fringe_words[4u * slot + 2u];
        out.tint2 = fringe_words[4u * slot + 3u];
    }
    // The draw's instance: the level of detail in the low four bits, the chunk's rise in bits 4 to 11, and its rim
    // glow in bits 12 to 19 (pool.rs `instance_code`). A chunk that is still rising sits higher, and its lighting
    // follows its position.
    let rise = f32((inst >> 4u) & 255u) / 255.0 * ASSEMBLE_RISE;
    out.glow = f32((inst >> 12u) & 255u) / 255.0;
    let at = pos + vec3<f32>(0.0, rise, 0.0);
    // A coarse chunk is drawn a hair behind where it is (COARSE_PUSH per level, along the view ray, so its place on the
    // screen does not move). Where it overlaps a finer ring's band the fine copy then wins the depth test.
    let away = max(length(at - g.cam.xyz), 1.0);
    let push = 1.0 + min(COARSE_PUSH * f32(inst & 15u), COARSE_PUSH_MAX / away);
    out.clip = g.view_proj * vec4<f32>(g.cam.xyz + (at - g.cam.xyz) * push, 1.0);
    out.world = at;
    // The colour bytes: green's low bit clear means red is the block id and the colours come from the art table;
    // set means the vertex carries its own colour (biome-blended ground, leaf cards). See terrane_app::mesh.
    let g8 = u32(color.g * 255.0 + 0.5);
    // The baked block light level, 0 to 1, in `bake.x` (atmosphere.wgsl `block_light` turns it into warm light). Art
    // mode keeps it in green's bits 1-4; tint mode in red's bits 0-1 and green's bits 1-2 (mesh.rs `tinted_lit`).
    let r8 = u32(color.r * 255.0 + 0.5);
    if ((g8 & 1u) == 0u) {
        // The block id: red's byte, and the high byte in blue's top six bits and green's bits 5-6 (mesh.rs `by_id`).
        let hi = ((g8 >> 5u) & 3u) | (((u32(color.b * 255.0 + 0.5) >> 2u) & 63u) << 2u);
        out.art_id = r8 + hi * 256u;
        out.bake = vec3<f32>(f32((g8 >> 1u) & 15u) / 15.0, 0.0, 0.0);
        out.color = art_rgb(art[out.art_id].x);
    } else {
        out.art_id = 65536u;
        out.color = color.rgb;
        out.bake = vec3<f32>(f32((r8 & 3u) | (((g8 >> 1u) & 3u) << 2u)) / 15.0, 0.0, 0.0);
    }
    out.face = color.a;
    // A leaf card past CARD_NEAR is discarded per pixel in fs_leaf anyway; collapsing it here (all its corners to one
    // point outside the view) skips its rasterising and fragment work. The margin keeps a card that straddles the
    // line from losing a corner (perf pass, 10 Dec). Only own-colour vertices (green bit 0) of kind 6 or 7.
    let card_kind = (u32(color.a * 255.0 + 0.5) >> 3u) & 7u;
    let is_card = (g8 & 1u) == 1u && (card_kind == 6u || card_kind == 7u);
    let cam_d = length(at - g.cam.xyz);
    if (is_card && cam_d > CARD_NEAR + 1.0) {
        out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    } else if (is_card && (g.wind.z > 0.0 || g.touch[4].w > 0.0)) {
        // Wind and the rattle after a hit on a tree move the cards in range (wind.rs, atmosphere.wgsl leaf_motion).
        let moved = at + leaf_motion(at);
        out.world = moved;
        out.clip = g.view_proj * vec4<f32>(g.cam.xyz + (moved - g.cam.xyz) * push, 1.0);
    }
    // Odd ("extra") cards carry occlusion level 2 (mesh.rs push_cards). Past CARD_LOD, plus a per-card spread of
    // CARD_LOD_BAND so they thin out instead of all at once, they collapse too. Cards have no occlusion, so `ao` is 1.
    // Inner leaf faces (kind 2) are only seen through near holes: past INNER_FAR they collapse here, so they cost no
    // raster or fragment work (perf for #974, 11 Dec). fs_leaf fades them out before that line.
    if (card_kind == 2u && (g8 & 1u) == 0u && cam_d > INNER_FAR + 1.0) {
        out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    }
    if (is_card) {
        let extra = ((u32(color.a * 255.0 + 0.5) >> 6u) & 3u) == 2u;
        // The card's thinning key: 9 bits in the low mantissa bits of its position (mesh.rs `card_key_bits`), so the
        // same cards thin in every vertex layout and pool placement.
        let kb = bitcast<vec3<u32>>(pos) & vec3<u32>(7u);
        let r = (f32(kb.x | (kb.y << 3u) | (kb.z << 6u)) + 0.5) / 512.0;
        if (extra && cam_d > CARD_LOD + CARD_LOD_BAND * r) {
            out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        }
    }
    out.lod = f32(inst & 15u);
    out.mask = inst >> 21u;
    // Bits 6-7 of the alpha byte hold the occlusion level of this corner, 0 to 3 (see terrane_app::mesh).
    out.ao = f32((u32(color.a * 255.0 + 0.5) >> 6u) & 3u) / 3.0;
    if (is_card) { out.ao = 1.0; }
    // The low two bits of blue hold the season mode (see terrane_app::mesh): 0 none, 1 full, 2 winter snow only.
    out.seasonal = u32(color.b * 255.0 + 0.5) & 3u;
    return out;
}

// Lighting, shadow and fog for one fragment of a face. `brighten` tints the colour per channel (leaf speckle).
// `seasonal` is 1 for blocks that follow the seasons (green grass, oak and birch leaves), 2 for blocks that only
// take snow in winter (the autumn wood); `leaf` is 1 for foliage.
// `surf` is the face's colour (block art), its glow, and how much of it is grass: only that part takes the seasons.
fn shade(in: VOut, face: u32, brighten: vec3<f32>, seasonal: u32, leaf: f32, surf: Surf) -> vec4<f32> {
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    let n = normals[min(face, 5u)];
    let cell = hash3(floor(in.world - n * 0.5));
    var base = surf.rgb;
    // Can the sky reach this face? Under a roof, a tree or an overhang it takes no snow, no wet and no rain
    // (rain_grid.rs). The cell in front of the face is the one tested.
    // Only looked up when something depends on it (wet ground, settled snow, winter), so a dry day pays nothing.
    var open = 1.0;
    if (g.weather.w + g.wx.y + g.season.w + g.wx2.w > 0.001) { open = sky_open(in.world + n * 0.5); }
    let top_open = max(n.y, 0.0) * open;
    if (seasonal == 1u) { base = mix(base, season_albedo(base, top_open, leaf, cell), surf.turf); }
    if (seasonal == 2u) { base = mix(base, winter_albedo(base, top_open, leaf, cell), surf.turf); }
    // The puddle shape once, for the albedo and the sheen both.
    let pud_raw = puddle(in.world, n, leaf);
    // Bit 9 of the mask word is the chunk's dry flag (pool.rs DRY_BIT): it never snows here, so no settled snow.
    let dry = f32((in.mask >> 9u) & 1u);
    base = weather_albedo(base, n, leaf, cell, open * (1.0 - dry), in.world, pud_raw);
    // A few percent of per-block brightness jitter so big flat areas do not look like plastic.
    let albedo = base * brighten * (0.955 + 0.09 * cell);
    // Side faces were darkened too much (up to 15%), which drew a hard dark line along each terrace step.
    // Halving that falloff keeps the three-tone faces but lets the step edges read as light turning.
    // g.env.z is 1 with smooth lighting on, 0 for the flat look (the occlusion then drops out).
    let occ = mix(vec3<f32>(1.0), mix(AO_SHADE, vec3<f32>(1.0), in.ao), g.env.z);
    let sun_occ = mix(vec3<f32>(1.0), occ, 0.5);
    var ambient = mix(ambient_ground(), ambient_sky(), n.y * 0.5 + 0.5) * (1.0 - 0.035 * abs(n.x) - 0.06 * abs(n.z)) * occ;
    // TERRANE_LEAF_WARM (bit 1 of g.env.w, on unless set to 0 or off): leaves take a warmer sky light at dusk and night, so pink and red canopies
    // keep their hue under the blue-purple ambient. Foliage only.
    let warm_on = f32((u32(g.env.w + 0.5) >> 1u) & 1u);
    let warm_k = warm_on * leaf * max(low_light() * 0.8, night_amount() * 0.6);
    ambient = ambient * mix(vec3<f32>(1.0), vec3<f32>(1.30, 0.92, 0.92), warm_k);
    // Smooth lighting only (g.env.z). Sky bounce: downward-facing sides catch sky light coming back up off the
    // ground, so they pick up the sky's blue-purple. Dusk: creases take a little warm light from the low sun.
    let smooth_on = g.env.z;
    let bounce = ambient_sky() * 0.12 * (0.5 - 0.5 * n.y) * smooth_on;
    let dusk = mix(vec3<f32>(1.0), vec3<f32>(1.0, 0.80, 0.62), smooth_on * low_light() * 0.25 * (1.0 - in.ao));
    // Light sources: the baked pools (LOOK_BAKED, every source, walls stop them) or, with that off, the 16 nearest
    // lanterns per pixel. A zone that bakes its light (the character hall) keeps its pools either way.
    var lamp = block_light(in.bake.x, in.world);
    if (!look_on(LOOK_BAKED)) { lamp = lamp + lamp_light(in.world, n); }
    let sun_k = max(dot(n, g.sun.xyz), 0.0) * 0.85 * shadow(in.world, n);
    // Under the water (eye below the surface, this face below it too): the waves focus the sun into a moving net.
    // Above the water the water pass draws it onto the bed it sees (water.wgsl), so it is never added twice.
    var caustic = 0.0;
    if (g.cam.w > 0.5 && in.world.y < g.cam.w && sun_k > 0.0 && g.sky_sun.y > 0.0) {
        let deep = g.cam.w - in.world.y;
        caustic = water_caustic(water_entry(in.world, g.cam.w), g.sky_time.z) * BED_CAUSTIC * exp(-0.06 * deep)
            * (1.0 - smoothstep(24.0, 56.0, length(in.world - g.cam.xyz)));
    }
    // The caustic adds as if the face looked half at the sun, so a low sun still lights the net on the bed.
    var lit = (albedo * (ambient + light_color() * (sun_k + caustic * max(sun_k, 0.5)) * sun_occ)
        + albedo * lamp * mix(1.0, 0.6, leaf) + albedo * bounce) * dusk
        // Glowing texels (ore, crystal, a lamp's panel) give their own light on top of what reaches them.
        + base * surf.glow * 0.7;
    // Backlit foliage (LOOK_LEAF_GLOW): looking toward the sun, leaves let warm light through, as a canopy does at
    // golden hour. Only leaves the sun reaches glow (the shadow map at this point, toward the light), so the crown's
    // shaded heart stays dark and the lit rim shines.
    if (leaf > 0.5 && g.sky_sun.y > -0.02 && look_on(LOOK_LEAF_GLOW)) {
        let back = max(dot(normalize(in.world - g.cam.xyz), g.sky_sun.xyz), 0.0);
        let t = back * back * back * back * (1.0 - overcast() * 0.8);
        if (t > 0.02) {
            lit += albedo * light_color() * vec3<f32>(1.05, 1.0, 0.78) * (t * 0.75 * shadow(in.world, g.sun.xyz));
        }
    }
    lit = lamp_shoulder(lit, lamp.r);
    lit += wet_sheen(n, open, leaf, in.world, pud_raw);
    if (g.cam.w > 0.5) { return vec4<f32>(under_mix(lit, in.world), 1.0); }
    // Fog fades into the sky color in this direction, which turns far hills into silhouettes.
    return vec4<f32>(sky_fog(lit, in.world), 1.0);
}

// ---------------------------------------------------------------- weather on surfaces
// Settled snow and wet ground, only where the sky reaches (`open`). Snow settles on tops and, thinner, on leaves; wet
// darkens tops fully and the weather side of walls a little.
fn weather_albedo(rgb: vec3<f32>, n: vec3<f32>, leaf: f32, cell: f32, open: f32, world: vec3<f32>, pud_raw: f32) -> vec3<f32> {
    var c = rgb;
    let cover = g.wx.y * open;
    if (cover > 0.001) {
        // Snow settles in patches first, then fills in: each block's cell hash decides when it whitens.
        let top = smoothstep(0.35, 0.8, n.y);
        let patchy = smoothstep(cell * 0.6, cell * 0.6 + 0.4, cover);
        let snow = vec3<f32>(0.93, 0.95, 1.0) * (0.96 + 0.04 * cell);
        c = mix(c, snow, max(top, leaf * 0.5 * max(n.y, 0.3)) * patchy);
    }
    let wet = g.weather.w * open * (1.0 - g.wx.y);
    if (wet > 0.001) {
        let k = wet * (max(n.y, 0.0) * 0.30 + (1.0 - abs(n.y)) * 0.10) * (1.0 - leaf * 0.4);
        c = c * (1.0 - k);
        // A wet surface is a little more saturated.
        let lum = dot(c, vec3<f32>(0.3, 0.55, 0.15));
        c = mix(c, mix(vec3<f32>(lum), c, 1.15), wet * 0.5);
    }
    // Puddles darken most: standing water over the ground reads as a deeper, glassy patch. They outlast the wet look.
    if (pud_raw > 0.0) { c = c * (1.0 - pud_raw * 0.38 * open); }
    return c;
}
// Puddles: low spots on open tops gather water once the ground is soaked, and mirror the sky (with rain rings while
// it rains). Everywhere wet gets a faint sheen toward the sky.
fn wet_sheen(n: vec3<f32>, open: f32, leaf: f32, world: vec3<f32>, pud_raw: f32) -> vec3<f32> {
    let wet = g.weather.w * open * (1.0 - g.wx.y);
    if ((wet <= 0.01 && pud_raw <= 0.0) || n.y < 0.5 || g.cam.w > 0.5) { return vec3<f32>(0.0); }
    let v = normalize(world - g.cam.xyz);
    let r = reflect(v, n);
    let fres = pow(1.0 - max(dot(-v, n), 0.0), 4.0);
    let sky = sky_color(normalize(vec3<f32>(r.x, max(r.y, 0.02), r.z)));
    let pud = pud_raw * open;
    var ring = 0.0;
    if (pud > 0.0 && g.weather.x > 0.02) { ring = rain_rings(world.xz, g.sky_time.z) * g.weather.x; }
    let sheen = wet * (0.015 + 0.16 * fres) * (1.0 - leaf * 0.6);
    // A puddle is a little mirror: it takes the sky and, for a blink, the lightning; a still one holds a soft glint.
    let flash = vec3<f32>(0.55, 0.56, 0.80) * g.wx.z * 0.35 * pud;
    return sky * (sheen + pud * (0.10 + 0.30 * fres)) + vec3<f32>(0.85, 0.88, 1.0) * ring * 0.08 * pud + flash;
}
// How much standing water lies on this face, 0 to 1: flat upward faces only. Puddles gather where a slow noise on the
// block grid runs high, in two scales so the edges are ragged, and spread as the level (g.wx2.w) rises. Their shape is
// snapped to the 1/16 pixel grid like the block art and they have a hard edge, never a soft blur.
fn puddle(world: vec3<f32>, n: vec3<f32>, leaf: f32) -> f32 {
    let lvl = g.wx2.w * (1.0 - g.wx.y);
    if (lvl <= 0.01 || n.y < 0.9) { return 0.0; }
    let px = floor(world.xz * 16.0) / 16.0;
    let shape = avn(px * 0.23 + 3.7) * 0.8 + avn(px * 1.1 + 11.3) * 0.2;
    // The cut-off falls from 0.82 (a few small pools) to 0.56 (wide ones) as the level rises.
    let cut = 0.80 - 0.30 * lvl;
    return step(cut, shape) * (1.0 - leaf);
}
// ---------------------------------------------------------------- connected ground
// A solid top face where a higher-ranked ground block touches it carries a fringe word (`Vertex::fringe`, from
// terrane_core::blend): the side and corner mask in bits 0-7, the spilling block in bits 8-23. Along each named side a
// ragged band 2 to 4 texels deep takes that block's colour, so a patch of grass runs over the sand, dirt or stone next
// to it. Texels are the block's 16-per-edge grid, so the band stays on the pixel grid, and the band is drawn only where
// a texel is about a pixel or more, as the patterns are.
const FR_SIDE_PX: u32 = 1u;
const FR_SIDE_NX: u32 = 2u;
const FR_SIDE_PZ: u32 = 4u;
const FR_SIDE_NZ: u32 = 8u;
const FR_CORNER_PXPZ: u32 = 16u;
const FR_CORNER_NXPZ: u32 = 32u;
const FR_CORNER_PXNZ: u32 = 64u;
const FR_CORNER_NXNZ: u32 = 128u;

// Integer hash of a texel (PCG): exact at any world coordinate. The old sin() hash lost precision far from the origin
// and drew streaks through the band.
fn fringe_hash(p: vec2<i32>) -> f32 {
    var h = u32(p.x) * 747796405u + u32(p.y) * 2891336453u + 2891336453u;
    h = ((h >> ((h >> 28u) + 4u)) ^ h) * 277803737u;
    h = (h >> 22u) ^ h;
    return f32(h & 0xffffffu) / 16777216.0;
}

// The two in-plane axes of a face's band, as blend.rs names them: PX/NX run along U_AXIS, PZ/NZ along V_AXIS.
fn fr_axis(d: u32, v_axis: bool) -> u32 {
    if (v_axis) { return select(select(1u, 2u, d == 1u), 1u, d == 2u); }
    return select(select(2u, 0u, d == 1u), 0u, d == 2u);
}

fn fr_comp(p: vec3<f32>, a: u32) -> f32 {
    return select(select(p.x, p.y, a == 1u), p.z, a == 2u);
}

// Any face. The band is drawn in the face's own plane, on its 16-texel grid, and its colour is the colour the
// spilling block takes on this face: a grass spill takes the plain grass tint (tint word, `VOut::tint`) through the
// same `surface` path as a plain grass face, so the season and biome match; any other spill takes its own art on
// this face (top, side or bottom), so a side texture meets a side texture.
fn fringe_over(in: VOut, face: u32, low: bool, surf: Surf) -> Surf {
    let mask = in.fringe & 255u;
    if (mask == 0u) { return surf; }
    let dist = length(in.world - g.cam.xyz);
    let px = px_per_rad() / (16.0 * max(dist, 0.05));
    if (smoothstep(0.55, 1.4, px) <= 0.0) { return surf; }
    let d = face / 2u;
    let pu = fr_comp(in.world, fr_axis(d, false));
    let pv = fr_comp(in.world, fr_axis(d, true));
    // The texel of this fragment on the face, and its block, as `surface` finds them.
    let tu = i32(floor(pu * 16.0));
    let tv = i32(floor(pv * 16.0));
    let lu = clamp(tu - i32(floor(pu)) * 16, 0, 15);
    let lv = clamp(tv - i32(floor(pv)) * 16, 0, 15);
    let fx = f32(lu);
    let fz = f32(lv);
    // Distance in texels from this texel to the nearest named side or corner.
    let du_pos = 15.0 - fx;
    let du_neg = fx;
    let dv_pos = 15.0 - fz;
    let dv_neg = fz;
    // The nearest named edge also picks the pattern: a V-axis side (+z, -z) takes the V source, everything else the U one.
    var edge = 99.0;
    var pick_v = false;   // the nearest edge reads source B
    var along_u = false;  // the nearest edge is a V-axis side, so its band varies along the U axis
    let sel = in.fringe >> 28u;
    if ((mask & FR_SIDE_PX) != 0u && du_pos < edge) { edge = du_pos; pick_v = (sel & 1u) != 0u; along_u = false; }
    if ((mask & FR_SIDE_NX) != 0u && du_neg < edge) { edge = du_neg; pick_v = (sel & 2u) != 0u; along_u = false; }
    if ((mask & FR_SIDE_PZ) != 0u && dv_pos < edge) { edge = dv_pos; pick_v = (sel & 4u) != 0u; along_u = true; }
    if ((mask & FR_SIDE_NZ) != 0u && dv_neg < edge) { edge = dv_neg; pick_v = (sel & 8u) != 0u; along_u = true; }
    // A corner reads the slot of one side beside it (blend.rs CORNER_SLOT): (+x,+z) -> +z, (-x,+z) -> -x, (+x,-z) -> +x, (-x,-z) -> -z.
    let c0 = length(vec2<f32>(du_pos, dv_pos));
    let c1 = length(vec2<f32>(du_neg, dv_pos));
    let c2 = length(vec2<f32>(du_pos, dv_neg));
    let c3 = length(vec2<f32>(du_neg, dv_neg));
    if ((mask & FR_CORNER_PXPZ) != 0u && c0 < edge) { edge = c0; pick_v = (sel & 4u) != 0u; along_u = false; }
    if ((mask & FR_CORNER_NXPZ) != 0u && c1 < edge) { edge = c1; pick_v = (sel & 2u) != 0u; along_u = false; }
    if ((mask & FR_CORNER_PXNZ) != 0u && c2 < edge) { edge = c2; pick_v = (sel & 1u) != 0u; along_u = false; }
    if ((mask & FR_CORNER_NXNZ) != 0u && c3 < edge) { edge = c3; pick_v = (sel & 8u) != 0u; along_u = false; }
    // Coverage falls with edgeance: the border texels are always the spill's, and deeper ones are kept at random, so the
    // edge is grainy rather than a band. A texel's own speckle decides it, so the same texel gives the same answer.
    // The band is 4 to 6 texels deep, varying along the edge it hangs from, so its outer edge is ragged.
    // The front (how far the spill reaches) wanders along the edge as smooth value noise over ~3 texels, so the band
    // swells and thins in clumps instead of holding one width. A texel's own grain nudges it by up to 1.5 texels, so
    // the outer edge is grainy but contiguous: no loose specks beyond it and no straight strip along it. The border
    // texel is always the spill's, so the seam against the spilling block never shows a gap. (13 Dec: the old rule
    // kept inner rows nearly solid and sprinkled sparse specks outside, which read as a hard band plus stray dots.)
    let along = select(tv, tu, along_u);
    let perp = select(tu, tv, along_u) >> 4u;
    let ac = along / 3 - select(0, 1, along < 0 && along % 3 != 0);
    let af = f32(along - ac * 3) / 3.0;
    let n0 = fringe_hash(vec2<i32>(ac, perp * 4 + 7));
    let n1 = fringe_hash(vec2<i32>(ac + 1, perp * 4 + 7));
    let front = 1.6 + 3.0 * mix(n0, n1, smoothstep(0.0, 1.0, af));
    let grain = fringe_hash(vec2<i32>(tu, tv)) * 1.5;
    let keep = edge < 0.5 || edge + grain < front;
    if (!keep) { return surf; }
    // The source of the nearest edge: its grass flag and block id, from the U word or the V word.
    let spill = select((in.fringe >> 8u) & 65535u, in.fringe2 & 65535u, pick_v);
    let src_grass = select((in.fringe >> 24u) & 1u, (in.fringe2 >> 16u) & 1u, pick_v) == 1u;
    let src_tint = select(in.tint, in.tint2, pick_v);
    // The spill's own surface on this face: a copy of the fragment that names the spilling block (or, for grass,
    // the tint path with the biome colour from the tint word), lit and textured exactly as a plain face would be.
    var s2 = in;
    s2.seasonal = 1u;
    // A grass spill takes the biome tint on every face, as the plain grass tops do, so the colour matches the grass.
    if (src_grass) {
        s2.art_id = 65536u;
        // The biome colour of the grass; its light is the face's baked level (`bake`), added in `shade`.
        s2.color = art_rgb(src_tint);
    } else {
        s2.art_id = spill;
    }
    let sf = surface(s2, face, low);
    var c = sf.rgb;
    // Crisp: the spill is the block's own texel colour, nothing blended, so the band reads as pixel art.
    if (src_grass) {
        // Seasons recolour plain grass in `shade`; the host (dirt, stone) is not seasonal, so apply it here the same way.
        let nn = select(vec3<f32>(0.0), vec3<f32>(0.0, 1.0, 0.0), face == 2u);
        let cell = hash3(floor(in.world - select(vec3<f32>(0.0), vec3<f32>(0.0, 1.0, 0.0), face == 2u) * 0.5));
        c = mix(c, season_albedo(c, nn.y, 0.0, cell), sf.turf);
    }
    return Surf(c, 0.0, 0.0);
}

// The vertex alpha byte: face in bits 0-2, leaf kind in bits 3-5, and the season mode in bits 6-7.
@fragment
fn fs_main(in: VOut) -> @location(0) vec4<f32> {
    // Bits 0-2 are the face; bits 6-7 the occlusion level, read in vs_main. The season mode rides in in.seasonal.
    // Mode 6 in bits 3-5 marks a seam wall (mesh.rs SEAM_WALL_MODE): it is shaded as a top face, so the one-block
    // steps where LOD rings meet read as ground and not as dark slivers. The geometry keeps its real face.
    let raw = u32(in.face * 255.0 + 0.5);
    if (!ring_keep(u32(in.lod + 0.5), face_point(in.world, raw & 7u), dither_t(in.clip), in.mask)) {
        discard;
    }
    let face = select(raw & 7u, 2u, ((raw >> 3u) & 7u) == 6u);
    // Mode 7 marks a side face of a bottom slab (mesh.rs SLAB_SIDE_MODE): its turf fringe hangs from the slab's own top.
    let low = ((raw >> 3u) & 7u) == 7u;
    let base = shade(in, face, vec3<f32>(1.0), in.seasonal, 0.0, fringe_over(in, raw & 7u, low, surface(in, face, low)));
    // The seed-switch front's rim: an ember glow that fades out behind the front (pool.rs `glow_at`).
    let ember = vec3<f32>(0.969, 0.706, 0.353);
    return vec4<f32>(mix(base.rgb, ember, in.glow * 0.55), base.a);
}

// Leaves, the way Minecraft's fancy leaves and bushy-leaf packs do them: no texture, a procedural mask and
// per-texel shades. A texel is 1/16 block near the camera and doubles in size with distance, so a texel stays
// about a pixel or more on screen and the holes never shimmer. The grid is fixed in world space, so a hole is
// the same from every side. The vertex alpha carries face (bits 0-2) and kind (bits 3-5):
// 0 solid, 1 outer face, 2 inner face, 3 near shell, 4 far shell.
// A hole is a fine texel hash mixed with a coarse one, so holes come in small ragged clusters, not static.
const HOLES_OUTER = 0.47;
const HOLES_INNER = 0.30;
const HOLES_SHELL = 0.53;
const HOLES_SHELL2 = 0.57;

fn leaf_texels(dist: f32) -> f32 {
    if (dist < 36.0) { return 16.0; }
    if (dist < 80.0) { return 8.0; }
    if (dist < 180.0) { return 4.0; }
    if (dist < 400.0) { return 2.0; }
    return 1.0;
}

// Leaf cards (kind 7) stand in for each leaf block's own face (kind 5): the faces are dropped and the cards drawn.
// Past CARD_NEAR (blocks) the cards are dropped and the faces come back, so the distant canopy stays a solid mass of
// holed faces. Within CARD_CLOSE of the camera a card is mostly holes, so a close card reads as a few loose pixels
// instead of a hard-edged slab. Both use the texel holes below.
const CARD_CLOSE = 4.0;
const CARD_NEAR = 48.0;
// Inner leaf faces fade out over the last 6 blocks before INNER_FAR and are collapsed past it (vs_main).
const INNER_FAR = 28.0;
// Past CARD_LOD (+ up to CARD_LOD_BAND) half the cards are dropped (vs_main).
const CARD_LOD = 20.0;
const CARD_LOD_BAND = 10.0;

// Leaves take no dither crossfade (decision 2026-12-04), but both rings still draw them across the band where two
// levels meet, so coarse leaf cells (up to 8 blocks wide) stood in the middle of the finer ring's trees. Instead the
// leaves switch whole at the middle of the band: the finer ring's leaves win where the ground is more than half a
// coarse chunk inside its edge, the coarser ring's leaves win everywhere else. Each fragment is drawn exactly once.
// The coverage mask counts here as in ring_keep: coarse leaves yield only over finer chunks that are on screen, fine
// leaves only where the coarser chunk is.
fn leaf_ring_keep(lod: u32, p: vec3<f32>, mask: u32) -> bool {
    if (lod > 0u && ring_inside(lod - 1u, p) && ring_inset(lod - 1u, p) >= 0.5 * ring_size(lod) && octant_covered(lod, p, mask)) {
        return false;
    }
    if (lod + 1u < RINGS && (mask & 256u) != 0u && ring_inside(lod + 1u, p) && ring_inset(lod, p) < 0.5 * ring_size(lod + 1u)) {
        return false;
    }
    return true;
}

// Texel count with a dissolve across each step band (only used when g.env.w is set). Band is +-12% around
// 36, 80, 180 and 400 blocks; the share of pixels on the coarser grid rises from 0 to 1 across it.
fn leaf_texels_ramped(dist: f32, t: f32) -> f32 {
    let steps = array<f32, 4>(36.0, 80.0, 180.0, 400.0);
    for (var i = 0u; i < 4u; i = i + 1u) {
        let lo = steps[i] * 0.88;
        let hi = steps[i] * 1.12;
        if (dist >= lo && dist < hi) {
            let u = (dist - lo) / (hi - lo);
            return select(leaf_texels(lo), leaf_texels(hi), u > t);
        }
    }
    return leaf_texels(dist);
}

@fragment
fn fs_leaf(in: VOut) -> @location(0) vec4<f32> {
    if (!leaf_ring_keep(u32(in.lod + 0.5), in.world, in.mask)) { discard; }
    // Bits 0-5 only: the leaf face and kind. Bits 6-7 are the occlusion level.
    let code = u32(in.face * 255.0 + 0.5) & 63u;
    let face = code & 7u;
    var kind = (code >> 3u) & 7u;
    let seasonal = in.seasonal;
    var tint = vec3<f32>(1.0);
    let dist = length(in.world - g.cam.xyz);
    // Kind 6 in the leaf pass is a soft card (the default style; `TERRANE_CARD_STYLE=classic` uses kind 7): a card with no extra holes close to the eye.
    let is_card = kind == 7u;
    if (kind == 5u) {
        if (dist < CARD_NEAR) { discard; }
        kind = 1u;
    } else if (kind == 7u || kind == 6u) {
        if (dist >= CARD_NEAR) { discard; }
        kind = 1u;
    }
    if (kind != 0u) {
        // Inner faces and shells are only seen close up; past these distances they are dropped, which saves
        // the stacked-layer fill that weak GPUs pay for.
        if (kind == 2u && (dist > INNER_FAR || (dist - (INNER_FAR - 6.0)) / 6.0 > dither_t(in.clip))) { discard; }
        if (kind >= 3u && dist > 110.0) { discard; }
        // With TERRANE_LEAF_RAMP=1 (g.env.w) the texel grid changes by a dissolve across each band instead of
        // switching whole. Pixels in the band pick the finer or coarser grid by a per-pixel threshold.
        var tx = leaf_texels(dist);
        if ((u32(g.env.w + 0.5) & 1u) == 1u) { tx = leaf_texels_ramped(dist, dither_t(in.clip)); }
        // Texel on the face's plane: round along the normal axis (the plane sits on a texel line), floor across.
        let axis = face / 2u;
        let t = in.world * tx;
        var cell = floor(t + vec3<f32>(0.001));
        if (axis == 0u) { cell.x = round(t.x); }
        if (axis == 1u) { cell.y = round(t.y); }
        if (axis == 2u) { cell.z = round(t.z); }
        // Each kind and side gets its own pattern so the layers do not line up into straight tunnels.
        let seed = vec3<f32>(f32(kind) * 7.31 + f32(face) * 1.7, f32(kind) * 3.17, f32(face) * 5.3);
        let coarse = floor(cell / max(tx * 0.25, 1.0));
        let h = hash3(cell + seed) * 0.6 + hash3(coarse + seed + vec3<f32>(3.7)) * 0.4;
        var share = HOLES_OUTER;
        if (kind == 2u) { share = HOLES_INNER; }
        if (kind == 3u) { share = HOLES_SHELL; }
        if (kind == 4u) { share = HOLES_SHELL2; }
        // Far canopies keep their holes but fewer, so a distant forest still reads as a mass.
        share = share - 0.12 * smoothstep(120.0, 400.0, dist);
        // Coarse levels have no inner layer behind the holes, so a hole there is a see-through gap in the canopy:
        // keep few of them, and the tree reads as a mass instead of a hollow shell.
        if (in.lod > 0.5) { share = share * 0.7; }
        // Cards close to the eye are mostly holes (see CARD_CLOSE).
        if (is_card) { share = share + 0.45 * (1.0 - smoothstep(1.0, CARD_CLOSE, dist)); }
        // Oak and birch thin out in winter: bare branches show through.
        if (seasonal == 1u) { share = share + winter_thin(); }
        if (h < share) { discard; }
        // Three or four shades around the biome colour, with rare dark and light speckles. Light shades lean
        // warm and dark ones cool, so the leaf never goes grey or black.
        let hs = hash3(cell * 1.37 + seed + vec3<f32>(11.0));
        var s = 0.80 + 0.12 * floor(hs * 4.0);
        if (hs > 0.955) { s = 1.30; }
        if (hs < 0.045) { s = 0.58; }
        tint = vec3<f32>(1.0 + 0.06 * (s - 0.98), 1.0, 1.0 - 0.10 * (s - 0.98)) * s;
        // Inner faces sit in the canopy's shade; shells catch the light.
        if (kind == 2u) { tint = tint * 0.84; }
        if (kind >= 3u) { tint = tint * 1.05; }
    }
    return shade(in, face, tint, seasonal, 1.0, Surf(in.color, 0.0, 1.0));
}

struct SkyOut { @builtin(position) clip: vec4<f32>, @location(0) ndc: vec2<f32> };

@vertex
fn vs_sky(@builtin(vertex_index) i: u32) -> SkyOut {
    var out: SkyOut;
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - vec2<f32>(1.0, 1.0);
    out.clip = vec4<f32>(p, 1.0, 1.0);
    out.ndc = p;
    return out;
}

// Pixels per radian of view, for keeping stars and flakes a fixed size on screen.
fn px_per_rad() -> f32 { return 1.0 / max(g.up.w, 0.01) * g.fwd.w * 0.5; }

// The sky pass runs after the opaque world with a depth test, so only pixels that show sky pay for it.
@fragment
fn fs_sky(in: SkyOut) -> @location(0) vec4<f32> {
    let d = normalize(g.fwd.xyz + in.ndc.x * g.right.w * g.right.xyz + in.ndc.y * g.up.w * g.up.xyz);
    // Under the water the far view is the water itself (the surface pass shows the sky through Snell's window).
    if (g.cam.w > 0.5) { return vec4<f32>(under_color(d, 0.0), 1.0); }
    let jitter = fract(sin(dot(in.clip.xy, vec2<f32>(12.9898, 78.233))) * 43758.5453);
    return vec4<f32>(sky_full(d, px_per_rad(), jitter), 1.0);
}

// Target outline: one flat colour (the Orvale cream), drawn as lines over the world. No lighting, no fog.
const OUTLINE = vec3<f32>(0.957, 0.922, 0.816);
// The halo under the outline: a dark blue-purple, never black, so the cream line reads on pale ground.
const OUTLINE_HALO = vec3<f32>(0.102, 0.094, 0.169);
// The crack lines: a dark shade of the Orvale palette, never black.
const CRACK = vec3<f32>(0.149, 0.133, 0.231);

@vertex
fn vs_outline(@location(0) pos: vec3<f32>) -> @builtin(position) vec4<f32> {
    return g.view_proj * vec4<f32>(pos, 1.0);
}

@fragment
fn fs_outline() -> @location(0) vec4<f32> {
    return vec4<f32>(OUTLINE, 1.0);
}

@fragment
fn fs_outline_halo() -> @location(0) vec4<f32> {
    return vec4<f32>(OUTLINE_HALO, 1.0);
}

@fragment
fn fs_crack() -> @location(0) vec4<f32> {
    return vec4<f32>(CRACK, 1.0);
}

// ---------------------------------------------------------------- block art
// Every block face is drawn as pixel art on a grid of 16 texels per block edge, made here from the world position:
// no image files. The art table (terrane_core::art, packed by the game) gives each block a pattern per face group
// and three colours; the vertex names the block (art mode) or carries its own biome colour (tint mode, which takes
// the art of TINT_ART). The patterns are fixed in world space, so a patch of blocks tiles with no seams and the
// same block never repeats exactly. Past the distance where a texel is about a pixel the pattern fades to the
// block's base colour, so far ground does not shimmer.
@group(1) @binding(2) var<storage, read> art: array<vec4<u32>>;
// Connected ground: four words per 6 vertices of the page (U-axis mask and spill, its tint, V-axis spill, its tint;
// group 2, pool.rs `Page::fringe`), read in vs_main.
@group(2) @binding(0) var<storage, read> fringe_words: array<u32>;
// Connected ground is on when bit 25 of the air entry's last word is set (TERRANE_BLEND, block_art.rs).
fn blend_on() -> bool { return (art[0].w & 0x2000000u) != 0u; }
// The art used for biome-blended ground: the grass block's id (Block::Grass, checked by the game's block-art tests).
const TINT_ART: u32 = 1u;
const P_FLAT: u32 = 0u;
const P_TURF: u32 = 1u;
const P_TURF_SIDE: u32 = 2u;
const P_SOIL: u32 = 3u;
const P_UNDER_SOIL: u32 = 4u;
const P_ROCK: u32 = 5u;
const P_COBBLE: u32 = 6u;
const P_MOSSY: u32 = 7u;
const P_GRAIN: u32 = 8u;
const P_PEBBLES: u32 = 9u;
const P_LAYERS: u32 = 10u;
const P_BOARDS: u32 = 11u;
const P_BARK: u32 = 12u;
const P_PAPER: u32 = 13u;
const P_RINGS: u32 = 14u;
const P_ORE: u32 = 15u;
const P_BRICK: u32 = 16u;
const P_POWDER: u32 = 17u;
const P_TILES: u32 = 18u;
const P_STRAW: u32 = 19u;
const P_VEINED: u32 = 20u;
const P_FRAMED: u32 = 21u;
const P_CRYSTAL: u32 = 22u;
const P_PLASTER: u32 = 23u;
const P_FIBRE: u32 = 24u;
const P_WOOL: u32 = 25u;
const P_WORKBENCH: u32 = 26u;
const P_FURNACE: u32 = 27u;
const P_FURNACE_TOP: u32 = 28u;
const P_BALE: u32 = 29u;
const P_BALE_END: u32 = 30u;
const P_SMOKER_SIDE: u32 = 31u;
const P_BLAST_SIDE: u32 = 34u;
const P_POLISHED: u32 = 36u;
const P_TILE: u32 = 37u;
const P_COLUMNS: u32 = 38u;
const P_STRATA: u32 = 39u;
const P_PEBBLE_BRICK: u32 = 40u;
const P_DUNE: u32 = 41u;
const P_TUFF: u32 = 42u;
const P_BEVEL_BRICK: u32 = 43u;
const P_MOSSY_BRICK: u32 = 44u;
const P_TILE_SMALL: u32 = 45u;
const P_SLATE: u32 = 46u;
const P_CRAG: u32 = 47u;
const P_POLISHED_TUFF: u32 = 48u;
const P_SAND_TOP: u32 = 49u;
const P_GRANITE: u32 = 50u;

fn art_rgb(w: u32) -> vec3<f32> {
    return vec3<f32>(f32(w & 255u), f32((w >> 8u) & 255u), f32((w >> 16u) & 255u)) / 255.0;
}
// Patterns are on when bit 24 of the air entry's last word is set (TERRANE_BLOCK_ART, render/setup.rs).
fn art_on() -> bool { return (art[0].w & 0x1000000u) != 0u; }
// Bit 26: the Voronoi patterns use `cells_fast` (TERRANE_BLOCK_ART_FAST=1, same pixels, fewer hashes).
fn art_fast() -> bool { return (art[0].w & 0x4000000u) != 0u; }

// A 0..1 hash of a texel (or any two integers) and a salt, on the exact bits: no float seams.
fn th(x: i32, y: i32, s: u32) -> f32 {
    return f32(apcg(apcg(bitcast<u32>(x) ^ (s * 0x9E3779B9u)) ^ bitcast<u32>(y)) >> 8u) / 16777216.0;
}
fn bh(b: vec3<i32>, s: u32) -> f32 {
    return f32(apcg(apcg(apcg(bitcast<u32>(b.x) ^ (s * 0x9E3779B9u)) ^ bitcast<u32>(b.y)) ^ bitcast<u32>(b.z)) >> 8u) / 16777216.0;
}
// A step shade from a hash: one of `n` levels between lo and hi.
fn fdiv(a: i32, b: i32) -> i32 { return i32(floor(f32(a) / f32(b))); }
fn fmod(a: i32, b: i32) -> i32 { return a - fdiv(a, b) * b; }
fn steps(h: f32, n: f32, lo: f32, hi: f32) -> f32 { return lo + (hi - lo) * floor(h * n) / max(n - 1.0, 1.0); }
// Warm lights and cool darks: a shade multiplier that leans orange above 1 and blue-purple below it.
fn lean(s: f32) -> vec3<f32> { return vec3<f32>(1.0 + 0.10 * (s - 1.0), 1.0, 1.0 - 0.16 * (s - 1.0)) * s; }

// Value noise on a coarse grid of `size` texels, blocky (no smoothing): soft blotches stay pixel art.
fn blot(t: vec2<i32>, size: i32, s: u32) -> f32 {
    let c = vec2<i32>(floor(vec2<f32>(t) / f32(size)));
    return th(c.x, c.y, s);
}

// Nearest and second-nearest jittered points of a grid of `size` texels: (d1, d2, cell id hash).
fn cells(t: vec2<i32>, size: f32, jit: f32, s: u32) -> vec3<f32> {
    let p = (vec2<f32>(t) + 0.5) / size;
    let c = floor(p);
    var d1 = 9.0;
    var d2 = 9.0;
    var id = 0.0;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let k = c + vec2<f32>(f32(i), f32(j));
            let ki = vec2<i32>(k);
            let o = vec2<f32>(th(ki.x, ki.y, s), th(ki.x, ki.y, s + 77u)) * jit + (1.0 - jit) * 0.5;
            // Squashed a little across, so stones read wider than tall.
            let dv = (k + o - p) * vec2<f32>(0.85, 1.0);
            let d = length(dv);
            if (d < d1) { d2 = d1; d1 = d; id = th(ki.x, ki.y, s + 31u); } else if (d < d2) { d2 = d; }
        }
    }
    return vec3<f32>(d1 * size, d2 * size, id);
}

// The same answer as `cells`, with the far neighbours skipped. A neighbour's point sits inside its own jitter box,
// so no point of that box can be nearer than the box's gap from the texel. When that gap is past the second
// nearest found so far, the neighbour can change neither d1, d2 nor the id, so its two hashes are not computed.
// Same neighbour order as `cells`. Used only with TERRANE_BLOCK_ART_FAST=1 (art flag bit 26).
fn cells_fast(t: vec2<i32>, size: f32, jit: f32, s: u32) -> vec3<f32> {
    let p = (vec2<f32>(t) + 0.5) / size;
    let c = floor(p);
    let lo = (1.0 - jit) * 0.5;
    let hi = lo + jit;
    var d1 = 9.0;
    var d2 = 9.0;
    var id = 0.0;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let k = c + vec2<f32>(f32(i), f32(j));
            let gap = max(max(k + lo - p, p - (k + hi)), vec2<f32>(0.0));
            if (length(gap * vec2<f32>(0.85, 1.0)) > d2 + 0.0001) { continue; }
            let ki = vec2<i32>(k);
            let o = vec2<f32>(th(ki.x, ki.y, s), th(ki.x, ki.y, s + 77u)) * jit + (1.0 - jit) * 0.5;
            let d = length((k + o - p) * vec2<f32>(0.85, 1.0));
            if (d < d1) { d2 = d1; d1 = d; id = th(ki.x, ki.y, s + 31u); } else if (d < d2) { d2 = d; }
        }
    }
    return vec3<f32>(d1 * size, d2 * size, id);
}

// The Voronoi lookup the patterns use: `cells`, or `cells_fast` when the art table's fast flag is set.
fn cell_map(t: vec2<i32>, size: f32, jit: f32, s: u32) -> vec3<f32> {
    if (art_fast()) { return cells_fast(t, size, jit, s); }
    return cells(t, size, jit, s);
}

struct Surf { rgb: vec3<f32>, glow: f32, turf: f32 };

fn polished_body(t: vec2<i32>, base: vec3<f32>, a1: vec3<f32>, a2: vec3<f32>, s: u32) -> vec3<f32> {
    let n = blot(t, 8, s + 301u) * 0.4 + blot(t, 4, s + 304u) * 0.35 + blot(t, 2, s + 305u) * 0.25;
    let sheen = abs(fmod(t.x, 16) + fmod(t.y, 16) - 15) < 2;
    var c = base * lean(steps(n, 5.0, 0.94, 1.06) * select(1.0, 1.03, sheen));
    let w = f32(t.x) + f32(t.y) * 0.6 + 4.0 * blot(t, 5, s + 306u);
    if (abs(fract(w / 13.0) - 0.5) < 0.03) { c = mix(c, a1, 0.3); }
    let f = th(t.x, t.y, s + 303u);
    if (f > 0.975) { c = mix(c, a2, 0.45); } else if (f < 0.02) { c = mix(c, a1, 0.4); }
    return c;
}

fn frame(c: vec3<f32>, lt: vec2<i32>, t: vec2<i32>, a1: vec3<f32>, a2: vec3<f32>, s: u32) -> vec3<f32> {
    let e = min(min(lt.x, lt.y), min(15 - lt.x, 15 - lt.y));
    if (e == 0) { return a1 * lean(0.96 + 0.06 * th(t.x, t.y, s + 302u)); }
    var o = c;
    if (e == 1) {
        if (lt.y == 14 || lt.x == 1) { o = mix(c, a2, 0.55); } else { o = mix(c, a1, 0.22); }
    }
    return o * (0.99 + 0.02 * th(t.x, t.y, s + 303u));
}

fn dune(t: vec2<i32>, base: vec3<f32>, a1: vec3<f32>, a2: vec3<f32>, s: u32) -> vec3<f32> {
    let w = f32(t.x) + f32(t.y) * 0.5 + 4.0 * blot(t, 6, s + 351u);
    let r = fract(w / 6.0);
    var k = 0.955;
    if (r < 0.3) { k = 1.045; } else if (r < 0.65) { k = 1.0; }
    var c = base * lean(k * steps(th(t.x, t.y, s + 352u), 3.0, 0.975, 1.025));
    let f = th(t.x, t.y, s + 353u);
    if (f > 0.94) { c = mix(c, a1, 0.6); } else if (f < 0.05) { c = mix(c, a2, 0.6); }
    if (th(fdiv(t.x, 2), fdiv(t.y, 2), s + 354u) > 0.985) { c = mix(c, a2, 0.45); }
    return c;
}

fn tuff(t: vec2<i32>, base: vec3<f32>, a1: vec3<f32>, a2: vec3<f32>, s: u32) -> vec3<f32> {
    let bb = blot(t, 6, s + 361u) * 0.5 + blot(t + vec2<i32>(3, 2), 3, s + 362u) * 0.5;
    let lvl = steps(bb, 5.0, 0.86, 1.08);
    var c = base * lean(lvl);
    if (lvl < 0.93) { c = mix(c, a1, 0.35); }
    let v = fmod(t.x * 3 + t.y * 2 + i32(th(fdiv(t.x, 6), fdiv(t.y, 6), s + 363u) * 11.0), 11);
    if (v == 0 && th(fdiv(t.x, 5), fdiv(t.y, 5), s + 364u) > 0.55) { c = mix(c, a2, 0.55); }
    let f = th(t.x, t.y, s + 365u);
    if (f < 0.04) { c = mix(c, a1, 0.8); } else if (f > 0.96) { c = mix(c, a2, 0.4); }
    return c;
}

fn crag(t: vec2<i32>, base: vec3<f32>, a1: vec3<f32>, a2: vec3<f32>, s: u32) -> vec3<f32> {
    let b = blot(t, 8, s + 401u) * 0.28 + blot(t, 4, s + 402u) * 0.30
        + blot(t + vec2<i32>(1, 2), 2, s + 403u) * 0.22 + th(t.x, t.y, s + 404u) * 0.20;
    var c = base * lean(steps(b, 6.0, 0.80, 1.14));
    let f = th(t.x, t.y, s + 405u);
    if (f > 0.95) { c = mix(c, a2, 0.6); } else if (f < 0.035) { c = mix(c, a1, 0.7); }
    let cr = th(fdiv(t.x, 5), fdiv(t.y, 6), s + 406u);
    if ((cr > 0.80 && fmod(t.x * 2 + t.y, 5) == 0) || (cr < 0.12 && fmod(t.x - t.y * 2, 7) == 0)) { c = a1; }
    return c;
}

fn rock(t: vec2<i32>, base: vec3<f32>, dark: vec3<f32>, light: vec3<f32>, s: u32) -> vec3<f32> {
    let b = blot(t, 4, s) * 0.55 + blot(t + vec2<i32>(2, 1), 3, s + 5u) * 0.45;
    var c = base * lean(steps(b, 4.0, 0.90, 1.08));
    let f = th(t.x, t.y, s + 9u);
    if (f > 0.93) { c = mix(c, light, 0.55); }
    if (f < 0.07) { c = mix(c, dark, 0.6); }
    // Hairline cracks: short runs where a coarse hash lines up with the texel row or column.
    let cr = th(t.x / 5, t.y / 7, s + 13u);
    if (cr > 0.86 && ((t.x + t.y * 2) % 7) == 0) { c = dark; }
    return c;
}

fn soil(t: vec2<i32>, base: vec3<f32>, dark: vec3<f32>, pebble: vec3<f32>, s: u32) -> vec3<f32> {
    let h = th(t.x, t.y, s + 21u);
    var c = base * lean(steps(h, 3.0, 0.90, 1.08));
    if (blot(t, 3, s + 22u) > 0.72) { c = mix(c, dark, 0.55); }
    if (h > 0.965) { c = pebble; }
    return c;
}

fn turf(t: vec2<i32>, base: vec3<f32>, s: u32) -> vec3<f32> {
    let h = th(t.x, t.y, s + 41u);
    // Four shades around the grass colour; a coarse clump pattern so the field breathes; rare light blade tips.
    var k = steps(h, 4.0, 0.86, 1.10) * (0.96 + 0.08 * blot(t, 4, s + 42u));
    if (h > 0.975) { k = 1.24; }
    if (h < 0.03) { k = 0.74; }
    return base * lean(k);
}

// The pattern for one texel. `t` is the texel on the face (u right, v up, world-fixed), `lt` the texel inside the
// block (0 to 15), `b` the block cell, `top` 1 up, -1 down, 0 side.
fn pattern(kind: u32, t: vec2<i32>, lt: vec2<i32>, b: vec3<i32>, top: i32, base: vec3<f32>, a1: vec3<f32>, a2: vec3<f32>, s: u32) -> Surf {
    var out = Surf(base, 0.0, 1.0);
    switch kind {
        case 1u: { out.rgb = turf(t, base, s); }
        case 2u: { // turf side: a ragged fringe 3 to 6 texels deep over soil, with the odd longer blade
            let col = th(t.x, b.y, s + 43u);
            var depth = 3 + i32(col * 3.0);
            if (col > 0.92) { depth = depth + 2; }
            if (lt.y >= 16 - depth) {
                out.rgb = turf(t, base, s) * select(1.0, 0.92, lt.y == 16 - depth);
            } else {
                out.rgb = soil(t, a1, a1 * 0.8, a2, s);
                out.turf = 0.0;
            }
        }
        case 3u: { out.rgb = soil(t, base, a1, a2, s); }
        case 4u: {
            out.rgb = soil(t, a1, a1 * 0.8, a2, s);
            out.turf = 0.0;
        }
        case 5u: { out.rgb = rock(t, base, a1, a2, s); }
        case 6u, 7u: { // cobble and mossy cobble
            let c = cell_map(t, 6.0, 0.8, s + 51u);
            let edge = c.y - c.x;
            if (edge < 1.0) {
                out.rgb = a1 * lean(0.95 + 0.1 * th(t.x, t.y, s + 52u));
            } else {
                var k = steps(c.z, 5.0, 0.80, 1.12);
                // A lit rim along the stone's top and a shaded rim below, one texel wide.
                let up = cell_map(t + vec2<i32>(0, 1), 6.0, 0.8, s + 51u);
                let dn = cell_map(t - vec2<i32>(0, 1), 6.0, 0.8, s + 51u);
                if (up.y - up.x < 1.0) { k = k * 1.12; }
                if (dn.y - dn.x < 1.0) { k = k * 0.86; }
                out.rgb = base * lean(k) * (0.96 + 0.08 * th(t.x, t.y, s + 53u));
                if (kind == 7u) {
                    let moss = blot(t, 3, s + 54u) + select(0.0, 0.35, up.y - up.x < 1.0 || top == 1);
                    if (moss > 0.85) {
                        out.rgb = a2 * lean(steps(th(t.x, t.y, s + 55u), 3.0, 0.88, 1.1));
                    }
                }
            }
        }
        case 8u: { // grain (sand): fine speckle, and low ripples on top faces
            let h = th(t.x, t.y, s + 61u);
            var k = steps(h, 3.0, 0.95, 1.04);
            if (top == 1) {
                let r = (t.y + i32(3.0 * blot(t, 6, s + 62u))) % 6;
                if (r == 0) { k = k * 0.94; }
                if (r == 1) { k = k * 1.03; }
            }
            out.rgb = base * lean(k);
            if (h > 0.96) { out.rgb = a1; }
            if (h < 0.035) { out.rgb = a2; }
        }
        case 9u: { // pebbles (gravel)
            let c = cell_map(t, 3.0, 0.9, s + 71u);
            if (c.y - c.x < 0.8) {
                out.rgb = base * vec3<f32>(0.58, 0.56, 0.66);
            } else {
                let pick = c.z;
                var tone = base;
                if (pick > 0.70) { tone = a1; } else if (pick < 0.25) { tone = a2; }
                var k = steps(fract(pick * 7.3), 3.0, 0.86, 1.12);
                let up = cell_map(t + vec2<i32>(0, 1), 3.0, 0.9, s + 71u);
                if (up.y - up.x < 0.8) { k = k * 1.12; }
                out.rgb = tone * lean(k);
            }
        }
        case 10u: { // layers
            if (top == 0) {
                // Bands 2 to 4 texels tall, chosen per band and per block row so blocks stack into strata.
                let band = (t.y + i32(4.0 * blot(vec2<i32>(t.x, 0), 7, s + 81u))) / 3;
                let h = th(band, 0, s + 82u);
                var c = mix(base, a1, step(0.5, h));
                if (h > 0.88) { c = a2; }
                out.rgb = c * lean(0.97 + 0.06 * th(t.x, t.y, s + 83u));
            } else {
                out.rgb = base * lean(steps(th(t.x, t.y, s + 84u), 3.0, 0.95, 1.04));
            }
        }
        case 11u: { // boards
            // Boards run along u, four texels wide. The top board texel is lit, the bottom one is the seam.
            let row = t.y / 4;
            let r = ((t.y % 4) + 4) % 4;
            let shift = i32(th(row, b.x + b.z, s + 91u) * 16.0);
            let along = t.x + shift;
            let board = along / 16;
            var k = 0.95 + 0.10 * th(board, row, s + 92u);
            // Grain: streaks along the board.
            let g = th(along / 3, t.y, s + 93u);
            if (g > 0.78) { k = k * 0.92; }
            if (r == 3) { k = k * 1.07; }
            out.rgb = base * lean(k);
            if (g > 0.97) { out.rgb = a2; }
            if (r == 0) { out.rgb = a1; }
            if (r != 0 && ((along % 16) + 16) % 16 == 0) { out.rgb = mix(out.rgb, a1, 0.7); }
        }
        case 12u: { // bark: vertical ridges, furrows run in broken lines
            let col = t.x;
            let ridge = th(col, 0, s + 101u);
            let run = th(col, (t.y + i32(ridge * 9.0)) / (3 + i32(ridge * 4.0)), s + 102u);
            var k = steps(run, 4.0, 0.84, 1.10);
            out.rgb = base * lean(k);
            if (run < 0.22 || (ridge < 0.2 && run < 0.5)) { out.rgb = a1 * lean(0.95 + 0.1 * run); }
        }
        case 13u: { // paper bark (birch): pale, with short dark dashes across
            let h = th(t.x, t.y, s + 111u);
            out.rgb = base * lean(steps(h, 3.0, 0.94, 1.03));
            let line = th(t.y, b.x * 3 + b.z, s + 112u);
            if (line > 0.70) {
                let start = i32(th(t.y, b.x + b.z * 5, s + 113u) * 12.0);
                let len = 3 + i32(line * 23.0) % 5;
                let x = lt.x;
                if (x >= start && x < start + len) { out.rgb = a1 * lean(0.95 + 0.1 * h); }
            }
            if (h < 0.025) { out.rgb = mix(out.rgb, a1, 0.5); }
        }
        case 14u: { // rings on the cut end of a log
            let p = vec2<f32>(lt) + 0.5 - 8.0;
            let r = max(abs(p.x), abs(p.y)) * 0.55 + length(p) * 0.45;
            if (r > 6.9) {
                out.rgb = base * lean(0.92 + 0.12 * th(t.x, t.y, s + 121u));
            } else {
                let wob = th(lt.x / 3, lt.y / 3, s + bitcast<u32>(b.x * 7 + b.z * 13) + 122u) * 0.8;
                let ring = i32(floor((r + wob) / 1.6));
                var k = select(1.0, 0.86, ring % 2 == 1);
                if (r < 1.2) { k = 0.80; }
                out.rgb = a2 * lean(k * (0.97 + 0.06 * th(t.x, t.y, s + 123u)));
            }
        }
        case 15u: { // ore: rock with clusters set in it
            out.rgb = rock(t, base, base * vec3<f32>(0.74, 0.72, 0.86), base * 1.18, s);
            for (var i = 0u; i < 4u; i++) {
                let cx = 2.5 + 11.0 * bh(b, s + 131u + i * 7u);
                let cy = 2.5 + 11.0 * bh(b, s + 132u + i * 7u);
                let rad = 1.1 + 1.1 * bh(b, s + 133u + i * 7u);
                // Each face shows its own clusters: the face picks a different seed by its direction.
                let q = vec2<f32>(lt) + 0.5 - vec2<f32>(cx, cy) + vec2<f32>(f32(top) * 3.0, 0.0);
                let d = length(q * vec2<f32>(1.0, 1.15));
                if (d < rad) {
                    out.rgb = a1 * lean(steps(th(t.x, t.y, s + 134u), 3.0, 0.88, 1.08));
                    if (q.x < -0.2 && q.y > 0.2 && d < rad * 0.8) { out.rgb = a2; }
                    out.glow = 1.0;
                } else if (d < rad + 0.9 && q.x > 0.0 && q.y < 0.0) {
                    out.rgb = out.rgb * vec3<f32>(0.74, 0.72, 0.86);
                }
            }
        }
        case 16u: { // brick: 8 by 4 in running bond
            let row = t.y / 4;
            let off = select(0, 4, (row & 1) == 1);
            let col = (t.x + off) / 8;
            let ry = ((t.y % 4) + 4) % 4;
            let rx = (((t.x + off) % 8) + 8) % 8;
            if (ry == 0 || rx == 0) {
                out.rgb = a1 * lean(0.95 + 0.1 * th(t.x, t.y, s + 141u));
            } else {
                let h = th(col, row, s + 142u);
                var c = base * lean(steps(h, 4.0, 0.86, 1.08));
                if (h > 0.86) { c = a2; }
                if (ry == 3) { c = c * 1.08; }
                out.rgb = c * (0.96 + 0.08 * th(t.x, t.y, s + 143u));
            }
        }
        case 17u: { // powder (snow)
            let h = th(t.x, t.y, s + 151u);
            out.rgb = base * steps(blot(t, 3, s + 152u), 3.0, 0.96, 1.02);
            if (h > 0.985) { out.rgb = a2; }
            if (h < 0.03) { out.rgb = a1; }
        }
        case 18u: { // roof tiles: shingles four wide, staggered, lit at the top, a dark lip below each row
            let row = t.y / 4;
            let ry = ((t.y % 4) + 4) % 4;
            let off = select(0, 2, (row & 1) == 1);
            let rx = (((t.x + off) % 4) + 4) % 4;
            let h = th((t.x + off) / 4, row, s + 161u);
            let k = 0.80 + 0.09 * f32(ry) + 0.08 * h;
            out.rgb = base * lean(k);
            if (h > 0.9) { out.rgb = a2 * lean(0.86 + 0.06 * f32(ry)); }
            // The side edge of a shingle is a soft step, not a gap, so the roof reads as overlapping tiles.
            if (rx == 3 && ry > 0) { out.rgb = out.rgb * 0.88; }
            if (ry == 0) { out.rgb = a1 * lean(0.95 + 0.1 * h); }
        }
        case 19u: { // straw: vertical strands
            let col = t.x;
            let h = th(col, (t.y + col * 3) / 5, s + 171u);
            out.rgb = base * lean(steps(h, 4.0, 0.84, 1.10));
            if (h > 0.9) { out.rgb = a2; }
            if (th(col, 0, s + 172u) < 0.18 && h < 0.6) { out.rgb = a1; }
        }
        case 20u: { // veined stone
            let w = f32(t.x) + f32(t.y) * 0.6 + 4.0 * blot(t, 5, s + 181u) + 3.0 * blot(t, 2, s + 182u);
            let v = abs(fract(w / 13.0) - 0.5);
            out.rgb = base * steps(th(t.x, t.y, s + 183u), 3.0, 0.97, 1.02);
            if (v < 0.04) { out.rgb = a1; }
            if (v >= 0.04 && v < 0.07) { out.rgb = mix(base, a1, 0.4); }
        }
        case 21u: { // framed panel
            let e = min(min(lt.x, lt.y), min(15 - lt.x, 15 - lt.y));
            if (e < 2) {
                out.rgb = a1 * lean(steps(th(t.x, t.y, s + 191u), 3.0, 0.88, 1.08));
                if (e == 1 && (lt.y == 14 || lt.x == 1)) { out.rgb = out.rgb * 1.12; }
            } else {
                out.rgb = base * lean(steps(th(t.x, t.y, s + 192u), 3.0, 0.96, 1.03));
                if (e == 2 && (lt.y == 13 || lt.x == 2)) { out.rgb = a2; }
                if (e == 2 && (lt.y == 2 || lt.x == 13)) { out.rgb = base * 0.86; }
                out.glow = 1.0;
            }
        }
        case 27u: { // furnace side: stone courses, iron posts and cap, an arched mouth over a glowing fire bed, a grate
            let x = lt.x;
            let y = lt.y;
            let course = y / 4;
            var off = 0;
            if (course % 2 != 0) { off = 4; }
            var c = base * lean(0.96 + 0.08 * th((x + off) / 8, course, s + 241u));
            if (y % 4 == 0 || (x + off) % 8 == 0) { c = c * 0.84; }
            out.rgb = c;
            if (x <= 1 || x >= 14) {
                out.rgb = a1 * lean(steps(th(0, y, s + 242u), 3.0, 0.92, 1.06));
                if (x == 0 || x == 15) { out.rgb = out.rgb * 1.12; }
            }
            if (y >= 14) {
                out.rgb = a1 * lean(1.0);
                if (y == 14) { out.rgb = out.rgb * 1.22; }
            }
            if (y >= 11 && y <= 12 && ((x >= 4 && x <= 5) || (x >= 10 && x <= 11))) { out.rgb = a1 * 0.8; }
            let mouth = (x >= 4 && x <= 11 && y >= 2 && y <= 8) || (x >= 5 && x <= 10 && y == 9) || (x >= 6 && x <= 9 && y == 10);
            let lip = (x >= 3 && x <= 12 && y >= 1 && y <= 9) || (x >= 4 && x <= 11 && y == 10) || (x >= 5 && x <= 10 && y == 11);
            if (lip) { out.rgb = base * 1.2; }
            if (mouth) {
                let up = f32(max(y - 4, 0)) / 6.0;
                out.rgb = mix(a1 * 0.62, mix(a1, a2, 0.55), clamp(1.0 - up, 0.0, 1.0));
                out.glow = 1.0;
                if (y <= 4) { out.rgb = a2 * lean(0.82 + 0.3 * th(x, y, s + 243u)); }
                if (y >= 5 && (x == 6 || x == 9) && y <= 9) {
                    out.rgb = a1 * 0.9;
                    out.glow = 0.0;
                }
            }
        }
        case 31u: { // smoker side: wood frame round stone panels (CPU twin: art_paint.rs)
            let x = lt.x;
            let y = lt.y;
            let f = smoker_frame(x, y, a1, s);
            out.rgb = select(smoker_panel(x, y, base, s), f.xyz, f.w > 0.5);
        }
        case 32u: { // smoker front: a window over a firebox
            let x = lt.x;
            let y = lt.y;
            let f = smoker_frame(x, y, a1, s);
            out.rgb = select(smoker_panel(x, y, base, s), f.xyz, f.w > 0.5);
            if (x >= 3 && x <= 12 && y >= 9 && y <= 13) { out.rgb = base * 1.3; }
            if (x >= 4 && x <= 11 && y >= 10 && y <= 12) {
                out.rgb = base * 0.28;
                if (y == 12 && x >= 5 && x <= 8) { out.rgb = base * 0.6; }
            }
            if (x >= 3 && x <= 12 && y >= 2 && y <= 6) { out.rgb = base * 1.2; }
            if (x >= 4 && x <= 11 && y >= 3 && y <= 6) {
                out.rgb = a1 * 0.3;
                if (y == 3 || (y == 4 && th(x, 0, s + 284u) > 0.45)) {
                    out.rgb = a2 * lean(0.85 + 0.3 * th(x, y, s + 285u));
                    out.glow = 1.0;
                }
            }
        }
        case 33u: { // smoker top: a stone rim round a dark hopper, wood corners
            let x = lt.x;
            let y = lt.y;
            out.rgb = base * lean(steps(th(x / 2, y / 2, s + 286u), 3.0, 0.92, 1.08));
            if (x >= 3 && x <= 12 && y >= 3 && y <= 12) { out.rgb = base * 1.2; }
            if (x >= 4 && x <= 11 && y >= 4 && y <= 11) { out.rgb = base * 0.45; }
            if (x >= 5 && x <= 10 && y >= 5 && y <= 10) { out.rgb = base * 0.18; }
            if ((x <= 2 || x >= 13) && (y <= 2 || y >= 13)) {
                out.rgb = a1 * lean(steps(th(x, y, s + 287u), 3.0, 0.9, 1.08));
            }
        }
        case 34u: { // blast furnace side: dark body, pale foot band, corner brackets
            out.rgb = blast_body(lt.x, lt.y, base, a1, s);
        }
        case 35u: { // blast furnace front: a grille of three bars that glow when lit
            let x = lt.x;
            let y = lt.y;
            out.rgb = blast_body(x, y, base, a1, s);
            if (x >= 2 && x <= 13 && y >= 7 && y <= 12) { out.rgb = a1 * 1.05; }
            if (x >= 3 && x <= 12 && y >= 8 && y <= 11) {
                out.rgb = base * 0.3;
                if (x == 4 || x == 5 || x == 7 || x == 8 || x == 10 || x == 11) {
                    out.rgb = a2 * lean(0.85 + 0.3 * th(x, y, s + 293u));
                    if (y == 11) { out.rgb = out.rgb * 1.15; }
                    out.glow = 1.0;
                }
            }
        }
        case 36u: { // polished stone: blotches, sheen, veins, then the frame (CPU twin: art_paint.rs)
            out.rgb = frame(polished_body(t, base, a1, a2, s), lt, t, a1, a2, s);
        }
        case 48u: { // polished tuff: tuff mottling under the frame
            var c = mix(base, tuff(t, base, a1, a2, s + 40u), 0.6);
            c = mix(c, polished_body(t, base, a1, a2, s), 0.35);
            c = frame(c, lt, t, a1, a2, s);
            let e = min(min(lt.x, lt.y), min(15 - lt.x, 15 - lt.y));
            if (e == 3) { c = mix(c, a1, 0.5); } else if (e == 4 && (lt.y == 11 || lt.x == 4)) { c = mix(c, a2, 0.45); }
            out.rgb = c;
        }
        case 49u: { // a sandy top inside a carved rim
            let band = steps(blot(t, 8, s + 55u), 4.0, 0.95, 1.05);
            var c = frame(mix(base, dune(t, base, a1, a2, s + 50u), 0.6) * band, lt, t, a1, a2, s);
            let e = min(min(lt.x, lt.y), min(15 - lt.x, 15 - lt.y));
            if (e == 3) { c = mix(c, a1, 0.28); } else if (e == 4 && (lt.y == 11 || lt.x == 4)) { c = mix(c, a2, 0.3); }
            out.rgb = c;
        }
        case 42u: { out.rgb = tuff(t, base, a1, a2, s); }
        case 41u: { out.rgb = dune(t, base, a1, a2, s); }
        case 47u: { out.rgb = crag(t, base, a1, a2, s); }
        case 39u: { // deepslate strata
            if (top != 0) {
                out.rgb = crag(t, base, a1, a2, s + 331u);
            } else {
                let wob = i32(th(fdiv(t.x, 4), 0, s + 332u) * 3.0);
                let yb = t.y + wob;
                let band = fdiv(yb, 3);
                let tone = steps(th(band, 0, s + 333u), 5.0, 0.82, 1.10);
                var c = base * lean(tone * (0.94 + 0.12 * blot(t, 5, s + 338u)));
                if (th(band, 1, s + 339u) > 0.88) { c = mix(c, a2, 0.22); }
                if (fmod(yb, 3) == 0 && th(fdiv(t.x, 3), band, s + 334u) > 0.3) {
                    c = a1 * lean(0.94 + 0.1 * th(t.x, t.y, s + 335u));
                }
                let f = th(t.x, t.y, s + 336u);
                if (f > 0.96) { c = mix(c, a2, 0.6); } else if (f < 0.03) { c = mix(c, a1, 0.7); }
                if (th(t.x / 5, t.y / 8, s + 337u) > 0.86 && fmod(t.x * 2 + t.y * 5, 11) == 0) { c = a1; }
                out.rgb = c;
            }
        }
        case 43u, 44u: { // large bevelled bricks, the big brick on top; 44 is overgrown with moss
            let mossy = kind == 44u;
            let row = fdiv(t.y, 8);
            let off = select(0, 8, (row & 1) == 0);
            let ry = fmod(t.y, 8);
            let rx = fmod(t.x + off, 16);
            if (ry == 0 || rx == 0) {
                out.rgb = a1 * lean(0.94 + 0.1 * th(t.x, t.y, s + 371u));
            } else {
                let h = th(fdiv(t.x + off, 16), row, s + 372u);
                var c = base * lean(steps(h, 4.0, 0.92, 1.06));
                if (ry == 7 || rx == 1) { c = mix(c, select(a2, base * 1.18, mossy), 0.5); } else if (ry == 1 || rx == 15) { c = c * 0.88; }
                let m = blot(t, 3, s + 373u);
                out.rgb = c * (steps(m, 3.0, 0.97, 1.03) * (0.98 + 0.04 * th(t.x, t.y, s + 374u)));
            }
            if (mossy) {
                var upper = 0.0;
                if (ry >= 5 || ry == 0) { upper = 0.30; }
                let m = blot(t, 3, s + 375u) * 0.6 + th(t.x, t.y, s + 376u) * 0.4 + upper;
                if (m > 0.82) { out.rgb = a2 * lean(steps(th(t.x, t.y, s + 377u), 3.0, 0.88, 1.10)); }
            }
        }
        case 45u: { // small tiles four across
            let x = lt.x % 4;
            let y = lt.y % 4;
            let h = th(fdiv(t.x, 4), fdiv(t.y, 4), s + 381u);
            if (x == 0 || y == 0) {
                out.rgb = a1 * lean(0.94 + 0.08 * th(t.x, t.y, s + 382u));
            } else {
                var c = base * lean(steps(h, 4.0, 0.90, 1.08));
                if (y == 3) { c = mix(c, a2, 0.45); }
                out.rgb = c * (0.97 + 0.06 * th(t.x, t.y, s + 383u));
            }
        }
        case 46u: { // slate plates
            let plate = fdiv(t.y + fdiv(t.x, 6), 2);
            let r = fmod(t.y + fdiv(t.x, 6), 2);
            let h = th(plate, fdiv(t.x, 9), s + 391u);
            var c = base * lean(steps(h, 5.0, 0.84, 1.10));
            if (r == 0 && th(plate, 5, s + 392u) > 0.25) {
                c = a1 * lean(0.92 + 0.1 * th(t.x, t.y, s + 393u));
            } else if (r == 1) {
                c = mix(c, a2, 0.25);
            }
            let f = th(t.x, t.y, s + 394u);
            if (f > 0.97) { c = mix(c, a2, 0.7); } else if (f < 0.03) { c = mix(c, a1, 0.7); }
            if (th(fdiv(t.x, 4), fdiv(t.y, 6), s + 395u) > 0.88 && fmod(t.x, 4) == 1) { c = a1 * lean(0.9); }
            out.rgb = c;
        }
        case 37u: { // tiles eight across with grout and a lit bevel
            let x = lt.x % 8;
            let y = lt.y % 8;
            let h = th(fdiv(t.x, 8), fdiv(t.y, 8), s + 311u);
            if (x == 0 || y == 0) {
                out.rgb = a1 * lean(0.94 + 0.08 * th(t.x, t.y, s + 312u));
            } else {
                var c = base * lean(steps(h, 3.0, 0.94, 1.05));
                if (y == 7 || x == 1) { c = mix(c, a2, 0.5); } else if (y == 1 || x == 7) { c = c * 0.9; }
                out.rgb = c * (0.97 + 0.06 * th(t.x, t.y, s + 313u));
            }
        }
        case 38u: { // basalt columns
            if (top != 0) {
                let c = cell_map(t, 5.0, 0.7, s + 321u);
                if (c.y - c.x < 0.9) {
                    out.rgb = a1 * lean(0.94 + 0.1 * th(t.x, t.y, s + 322u));
                } else {
                    out.rgb = base * lean(steps(c.z, 4.0, 0.9, 1.08));
                }
            } else {
                let cx = fdiv(t.x, 3);
                out.rgb = base * lean(steps(th(cx, 0, s + 323u), 4.0, 0.88, 1.08));
                if (fmod(t.x, 3) == 0 && th(t.x, t.y / 5, s + 324u) > 0.22) {
                    out.rgb = a1 * lean(0.96 + 0.08 * th(t.x, t.y, s + 325u));
                }
            }
            let f = th(t.x, t.y, s + 326u);
            if (f > 0.955) { out.rgb = mix(out.rgb, a2, 0.6); } else if (f < 0.035) { out.rgb = mix(out.rgb, a1, 0.7); }
        }
        case 40u: { // bricks of packed pebbles in the bevelled layout
            let row = fdiv(t.y, 8);
            let off = select(0, 8, (row & 1) == 0);
            let ry = fmod(t.y, 8);
            let rx = fmod(t.x + off, 16);
            if (ry == 0 || rx == 0) {
                out.rgb = a1 * lean(0.92 + 0.1 * th(t.x, t.y, s + 341u));
            } else {
                let c = cell_map(t, 3.0, 0.9, s + 342u);
                var k = steps(c.z, 5.0, 0.84, 1.14);
                if (c.y - c.x < 0.6) { k = k * 0.80; }
                var col = base * lean(k);
                if (c.z > 0.78) { col = a2 * lean(k); }
                if (ry == 7 || rx == 1) { col = mix(col, a2 * 1.12, 0.3); } else if (ry == 1 || rx == 15) { col = col * 0.86; }
                out.rgb = col;
            }
        }
        case 50u: { // granite: mottling, feldspar clusters, mica flecks
            let bb = blot(t, 6, s + 411u) * 0.5 + blot(t, 3, s + 412u) * 0.5;
            var c = base * lean(steps(bb, 5.0, 0.88, 1.10));
            let cl = blot(t, 5, s + 413u);
            if (th(fdiv(t.x, 2), fdiv(t.y, 2), s + 414u) > 0.80 - 0.18 * cl) {
                c = mix(c, a2, 0.7);
                if (fmod(t.x, 2) == 0 && fmod(t.y, 2) == 1) { c = c * 1.08; }
            }
            if (th(t.x, t.y, s + 415u) < 0.05 + 0.04 * cl) { c = mix(c, a1, 0.75); }
            out.rgb = c;
        }
        case 29u: { // bale side: packed strands bound by two twines up the face (CPU twin: art_paint.rs)
            let x = lt.x;
            let h = th(t.x, (t.y + t.x * 3) / 3, s + 261u);
            out.rgb = base * lean(steps(h, 4.0, 0.88, 1.08));
            if (h > 0.86) { out.rgb = a2; }
            if (th(t.x, (t.y + t.x * 5) / 4, s + 262u) < 0.12) { out.rgb = base * vec3<f32>(0.80, 0.78, 0.88); }
            if (x == 0 || x == 15) { out.rgb = out.rgb * vec3<f32>(0.90, 0.88, 0.95); }
            if (x == 3 || x == 4 || x == 11 || x == 12) {
                let lit = select(0.88, 1.06, x == 3 || x == 11);
                out.rgb = a1 * lean(lit * (0.96 + 0.08 * th(t.x, t.y / 2, s + 263u)));
            }
        }
        case 30u: { // bale end: cut straw ends, a folded rim, twines crossing each way
            let x = lt.x;
            let y = lt.y;
            let h = th(t.x, t.y, s + 271u);
            out.rgb = base * lean(steps(h, 4.0, 0.82, 1.10));
            if (h > 0.86) { out.rgb = a2; }
            if (h < 0.14) { out.rgb = base * vec3<f32>(0.74, 0.70, 0.84); }
            let e = min(min(x, y), min(15 - x, 15 - y));
            if (e == 0) { out.rgb = base * lean(0.84); } else if (e == 1) { out.rgb = base * lean(1.04); }
            let bx = x == 3 || x == 4 || x == 11 || x == 12;
            let by = y == 3 || y == 4 || y == 11 || y == 12;
            if (bx || by) {
                let lit = select(0.88, 1.06, (bx && (x == 3 || x == 11)) || (by && (y == 3 || y == 11)));
                out.rgb = a1 * lean(lit * (0.96 + 0.08 * th(t.x / 2, t.y / 2, s + 273u)));
                if (bx && by) { out.rgb = a1 * lean(1.14); }
            }
        }
        case 28u: { // furnace top: an iron plate with a rim and a flue slot showing the fire
            let x = lt.x;
            let y = lt.y;
            out.rgb = a1 * lean(steps(th(x / 2, y / 2, s + 251u), 3.0, 0.98, 1.08));
            if (x == 0 || y == 0 || x == 15 || y == 15) {
                out.rgb = out.rgb * 0.8;
            } else if (x == 1 || y == 1 || x == 14 || y == 14) {
                out.rgb = out.rgb * 1.2;
            }
            if (x >= 5 && x <= 10 && y >= 6 && y <= 9) {
                var k = 0.5;
                if (y == 7 || y == 8) { k = 0.9; }
                out.rgb = mix(a1 * 0.6, a2, k);
                out.glow = 1.0;
            }
        }
        case 26u: { // workbench side: planks between dark posts under a dark apron, a saw and a hammer hung on them
            let x = lt.x;
            let y = lt.y;
            let metal = vec3<f32>(0.66, 0.70, 0.80);
            if (y >= 13) {
                out.rgb = a1 * lean(steps(th(t.x, t.y, s + 231u), 3.0, 0.9, 1.08));
                if (y == 13) { out.rgb = out.rgb * 0.78; }
            } else if (x <= 2 || x >= 13) {
                out.rgb = a1 * lean(steps(th(t.x, 0, s + 232u), 3.0, 0.92, 1.06));
                if (x == 0 || x == 15) { out.rgb = out.rgb * 1.12; }
                if (x == 2 || x == 13) { out.rgb = out.rgb * 0.8; }
            } else {
                let board = (x - 3) / 4;
                out.rgb = base * lean(0.95 + 0.10 * th(board, 0, s + 233u));
                if ((x - 3) % 4 == 3) { out.rgb = out.rgb * 0.86; }
                if (th(x, y / 3, s + 234u) > 0.8) { out.rgb = out.rgb * 0.93; }
                let grip = a1 * lean(1.0);
                if (x >= 3 && x <= 4 && y >= 10 && y <= 11) { out.rgb = grip; }
                if (x >= 5 && x <= 12 && y >= 10 && y <= 11) {
                    out.rgb = metal;
                    if (y == 10) { out.rgb = metal * 0.8; }
                }
                if (x >= 5 && x <= 12 && y == 9 && x % 2 == 1) { out.rgb = metal * 0.8; }
                if (x >= 8 && x <= 9 && y >= 2 && y <= 4) { out.rgb = grip; }
                if (x >= 6 && x <= 11 && y >= 5 && y <= 6) {
                    out.rgb = metal;
                    if (y == 5) { out.rgb = metal * 0.8; }
                }
            }
        }
        case 22u: { // crystal: facets between base and the light accent (no bright seams: they streak on drops)
            let c = cell_map(t, 4.0, 1.0, s + 201u);
            out.rgb = mix(base, a2, steps(c.z, 4.0, 0.0, 0.9));
            if (c.x < 0.8 && c.z < 0.3) { out.rgb = a1; }
            out.glow = 1.0;
        }
        case 23u: { // plaster or packed ground
            let b0 = blot(t, 4, s + 211u) * 0.6 + blot(t + vec2<i32>(1, 3), 2, s + 212u) * 0.4;
            out.rgb = base * lean(steps(b0, 3.0, 0.94, 1.05));
            let h = th(t.x, t.y, s + 213u);
            if (h < 0.04) { out.rgb = a1; }
            if (h > 0.975) { out.rgb = a2; }
        }
        case 24u: { // fibre (peat)
            out.rgb = soil(t, base, a2, base, s);
            let run = th(t.x / 4, t.y, s + 221u);
            if (run > 0.82 && th(t.x, t.y, s + 222u) > 0.3) { out.rgb = a1 * lean(0.95 + 0.1 * run); }
        }
        case 25u: { // knitted wool: staggered stitch loops, lit at the top, a dark seam between them, light flecks
            let row = t.y / 3;
            let ry = ((t.y % 3) + 3) % 3;
            let off = select(0, 2, (row & 1) == 1);
            let rx = (((t.x + off) % 4) + 4) % 4;
            let mid = rx == 1 || rx == 2;
            var k = select(select(0.90, 0.97, ry == 2), select(select(0.95, 1.03, ry == 1), 1.10, ry == 2), mid);
            k = k * steps(blot(t, 4, s + 232u), 3.0, 0.96, 1.04);
            let h = th(t.x, t.y, s + 231u);
            k = k * (0.96 + 0.08 * h);
            out.rgb = base * lean(k);
            if ((rx == 0 || rx == 3) && ry == 0) { out.rgb = a1 * lean(0.96 + 0.08 * h); }
            if (h > 0.965) { out.rgb = a2; }
        }
        default: {}
    }
    return out;
}

// What a pattern averages to, for far faces and with the patterns off: the soil-heavy turf side, the soil under a
// turf block and the cut wood of a log end read as those colours from afar, not as the base colour.
fn pattern_mean(kind: u32, base: vec3<f32>, a1: vec3<f32>, a2: vec3<f32>) -> Surf {
    if (kind == P_TURF_SIDE) { return Surf(mix(a1 * 0.95, base, 0.55), 0.0, 0.55); }
    if (kind == P_UNDER_SOIL) { return Surf(a1 * 0.95, 0.0, 0.0); }
    if (kind == P_RINGS) { return Surf(a2 * 0.94, 0.0, 1.0); }
    return Surf(base, 0.0, 1.0);
}

// A smoker's wood frame (posts at the sides, rails at the foot, middle and top): x, y in 0..15. w is 0 outside it.
fn smoker_frame(x: i32, y: i32, a1: vec3<f32>, s: u32) -> vec4<f32> {
    let post = x <= 1 || x >= 14;
    if (!(post || y <= 1 || y >= 14 || y == 7 || y == 8)) { return vec4<f32>(0.0); }
    var h = th(x / 5, y, s + 282u);
    if (post) { h = th(x, y / 5, s + 281u); }
    var c = a1 * lean(steps(h, 3.0, 0.88, 1.08));
    if (x == 0 || y == 15) { c = c * 1.15; } else if (x == 15 || y == 0) { c = c * 0.82; }
    return vec4<f32>(c, 1.0);
}
fn smoker_panel(x: i32, y: i32, base: vec3<f32>, s: u32) -> vec3<f32> {
    let c = base * lean(steps(th(x / 2, y / 2, s + 283u), 3.0, 0.90, 1.08));
    if (x == 2 || x == 13 || y == 2 || y == 6 || y == 9 || y == 13) { return c * 0.84; }
    return c;
}
fn blast_body(x: i32, y: i32, base: vec3<f32>, a1: vec3<f32>, s: u32) -> vec3<f32> {
    var c = base * lean(steps(th(x / 2, y / 2, s + 291u), 3.0, 0.90, 1.08));
    if (y <= 5) {
        let course = y / 3;
        var off = 0;
        if (course % 2 != 0) { off = 4; }
        c = a1 * lean(0.96 + 0.08 * th((x + off) / 8, course, s + 292u));
        if (y % 3 == 0 || (x + off) % 8 == 0) { c = c * 0.86; }
        if (y == 5) { c = c * 1.2; }
    } else if (y == 6) {
        c = base * 0.7;
    }
    if (y >= 12 && (x <= 3 || x >= 12) && (x <= 1 || x >= 14 || y >= 14)) {
        c = a1 * lean(1.0);
        if (x == 0 || y == 15) { c = c * 1.2; }
    }
    return c;
}

// The colour, glow and turf share of one fragment of a block face, from the art table. `art_id` is the block id in
// the low 16 bits, with bit 16 set for tint mode (the vertex colour is the base). `turf` is how much of the texel is
// grass, which is the part the seasons recolour (soil under the fringe keeps its colour).
fn surface(in: VOut, face: u32, low: bool) -> Surf {
    let id = in.art_id & 65535u;
    let tint = (in.art_id & 65536u) != 0u;
    let w = art[select(id, TINT_ART, tint)];
    // Art mode: the table colour. Tint mode: the vertex colour. The baked light is added in `shade`, not here.
    let base = select(art_rgb(w.x), in.color, tint);
    let axis = face / 2u;
    var kind = w.x >> 24u;
    var top = 0;
    if (axis == 1u) {
        if (face == 2u) { top = 1; } else { kind = w.z >> 24u; top = -1; }
    } else {
        kind = w.y >> 24u;
    }
    // A log lying along an axis (`terrane_core::block::grain_code` in bits 24-25 of the art word): the faces along
    // its length are its cut ends (the rings, the top pattern), the rest are bark (the side pattern).
    let grain = (w.w >> 24u) & 3u;
    if (grain != 0u) {
        let along = select(0u, 2u, grain == 2u);
        kind = select(w.y >> 24u, w.x >> 24u, axis == along);
        top = 0;
    }
    // A furnace's front face wears the mouth (`Art::front`, bits 26-28 of word 3, the face index plus one).
    let front = (w.w >> 26u) & 7u;
    if (front != 0u && axis != 1u && face == front - 1u) {
        kind = 27u;
        if (w.y >> 24u == P_SMOKER_SIDE) { kind = 32u; }
        if (w.y >> 24u == P_BLAST_SIDE) { kind = 35u; }
        top = 0;
    }
    let a1 = art_rgb(w.y);
    let a2 = art_rgb(w.z);
    let mean = pattern_mean(kind, base, a1, a2);
    if (kind == P_FLAT || !art_on()) { return mean; }
    // Texel size on screen: fade the pattern out where a texel falls under about a pixel.
    let dist = length(in.world - g.cam.xyz);
    let px = px_per_rad() / (16.0 * max(dist, 0.05));
    let fade = smoothstep(0.55, 1.4, px);
    if (fade <= 0.0) { return mean; }
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    let n = normals[min(face, 5u)];
    let bf = floor(in.world - n * 0.5);
    let b = vec3<i32>(bf);
    // Face plane: tops use (x, z), x faces (z, y), z faces (x, y). Texels are floored a hair inside the face.
    let q = (in.world - n * 0.001) * 16.0;
    var uv = vec2<f32>(q.x, q.z);
    var buv = vec2<f32>(bf.x, bf.z);
    if (axis == 0u) { uv = vec2<f32>(q.z, q.y); buv = vec2<f32>(bf.z, bf.y); }
    if (axis == 2u) { uv = vec2<f32>(q.x, q.y); buv = vec2<f32>(bf.x, bf.y); }
    // A lying bale's sides run their strands and twines along its length: swap the face's axes where the face's
    // second axis is not the bale's (logs keep their look).
    if (grain != 0u && kind == P_BALE) {
        let along = select(0u, 2u, grain == 2u);
        if (axis != along && !(axis == 1u && along == 2u)) { uv = uv.yx; buv = buv.yx; }
    }
    let t = vec2<i32>(floor(uv));
    var lt = clamp(t - vec2<i32>(buv) * 16, vec2<i32>(0), vec2<i32>(15));
    // A bottom slab shows the lower half of its block's side; the turf fringe belongs at the slab's top edge, so it
    // reads the block's upper half of the side instead.
    if (low && kind == 2u) { lt.y = lt.y + 8; }
    let seed = (w.w >> 16u) & 255u;
    // Sides get their own salt, so a pattern does not run straight round a corner.
    let s = seed * 1013u + axis * 7u;
    let p = pattern(kind, t, lt, b, top, base, a1, a2, s);
    let k = f32(w.w & 255u) / 128.0;
    var out = mean;
    out.rgb = max(mix(mean.rgb, mean.rgb + (p.rgb - mean.rgb) * k, fade), vec3<f32>(0.0));
    out.glow = p.glow * f32((w.w >> 8u) & 255u) / 255.0 * fade;
    out.turf = mix(mean.turf, p.turf, fade);
    return out;
}
