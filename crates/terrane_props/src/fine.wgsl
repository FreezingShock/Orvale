// Fine-voxel props: flat palette colours, face shading, fog into the sky colour, the same look as the block
// shader. The globals, the light, the sky and the fog come from the app's atmosphere.wgsl, which is put in front of
// this file (see `PropLayer::new`), so the plants follow the time of day, the seasons and the haze like the blocks.
// Each prop takes the sun's shadow and the lanterns' light as one value, looked up once at the prop's own cell
// (not per face), so a plant under a tree is dark and one by a lantern is warm for the price of one shadow tap.
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_cmp: sampler_comparison;
const SHADOW_GRID = 4.0;
// Lantern light, as in the block shader (shader.wgsl; keep them in step): warm, none past LAMP_REACH, and walls stop
// it (the occupancy cube is light_grid.rs).
const LAMP_COLOR = vec3<f32>(1.00, 0.74, 0.50);
const LAMP_REACH = 7.0;
const LAMP_GAIN = 1.4;
const LAMP_SAMPLES = 8u;
const OCC_SIDE = 32;

// Underwater fog (`under_mix`) comes from the app's atmosphere.wgsl.
const SEA_F = 47.0;
// The water colour a seabed prop takes above the sea (the water pass's deep blue, times 1.4).
const SEA_WATER = vec3<f32>(0.098, 0.462, 0.868);

fn occupied(cell: vec3<f32>) -> f32 {
    let p = vec3<i32>(floor(cell - g.grid.xyz));
    if (any(p < vec3<i32>(0)) || any(p >= vec3<i32>(OCC_SIDE))) { return 0.0; }
    let i = u32(p.x) + u32(p.y) * 32u + u32(p.z) * 1024u;
    let bit = i & 127u;
    return f32((g.occ[i >> 7u][bit >> 5u] >> (bit & 31u)) & 1u);
}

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

// The sun's shadow at a point on a surface facing up: 1 lit, 0 in shadow (the block shader's, for one normal).
fn prop_shadow(world: vec3<f32>) -> f32 {
    let n = vec3<f32>(0.0, 1.0, 0.0);
    let ndl = dot(n, g.sun.xyz);
    if (ndl <= 0.0) { return 0.0; }
    var q = (floor(world * SHADOW_GRID + n * 0.01) + vec3<f32>(0.5)) / SHADOW_GRID;
    q = q - n * dot(q - world, n);
    let l = g.light_vp * vec4<f32>(q + n * 0.08, 1.0);
    let uv = vec2<f32>(l.x * 0.5 + 0.5, 0.5 - l.y * 0.5);
    if (uv.x <= 0.0 || uv.x >= 1.0 || uv.y <= 0.0 || uv.y >= 1.0 || l.z >= 1.0) { return 1.0; }
    let bias = 0.00008 + 0.00012 * clamp(sqrt(1.0 - ndl * ndl) / ndl, 0.0, 6.0);
    let lit = textureSampleCompareLevel(shadow_map, shadow_cmp, uv, l.z - bias);
    return mix(lit, 1.0, smoothstep(0.85, 1.0, max(abs(l.x), abs(l.y))));
}

// Lantern light at the prop's cell centre. Filled slots come first, so the first empty slot ends the list.
// l.w is each lantern's fade (0 to 1, render/mod.rs `LampFade`), so a lantern eases in and out.
fn prop_lamps(world: vec3<f32>) -> vec3<f32> {
    var acc = vec3<f32>(0.0);
    if (g.lamps[0].w <= 0.0) { return acc; }
    for (var i = 0u; i < 16u; i = i + 1u) {
        let l = g.lamps[i];
        if (l.w <= 0.0) { break; }
        let d = distance(l.xyz, world);
        let reach = clamp(1.0 - d / LAMP_REACH, 0.0, 1.0);
        let fall = reach * reach * (3.0 - 2.0 * reach);
        if (fall <= 0.0) { continue; }
        let seen = lamp_visible(floor(world) + vec3<f32>(0.5), l.xyz);
        acc = acc + LAMP_COLOR * (fall * 0.7 * seen * l.w);
    }
    return acc * LAMP_GAIN * g.env.x;
}

// Positions arrive as integers in 1/QUANT of a block (see terrane_core::fine::QUANT).
const QUANT = 60.0;

// Distances, in blocks, over which props thin out. They match the app's detail distances (render/mod.rs).
const THIN_START = 24.0;
const THIN_END = 64.0;

fn hash21(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453);
}

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) @interpolate(flat) face: u32,
    @location(2) @interpolate(flat) albedo: vec3<f32>,
    // 1 when the prop follows the seasons, and the prop's own hash for the seasonal speckle.
    @location(3) @interpolate(flat) seasonal: f32,
    @location(4) @interpolate(flat) cell: f32,
    // The prop's own cell centre, where its shadow and lantern light are looked up.
    @location(5) @interpolate(flat) center: vec3<f32>,
    // Contact occlusion (0 open to 1 pressed into walls), worked out per vertex from the sides of the cell that a
    // solid block touches. Interpolated across the face like a block face's corner levels.
    @location(6) ao: f32,
};

// pos: x, y, z in 1/QUANT of a block from the prop's block cell, and the face direction 0..5 in w.
// color: the palette colour, 0..1 per channel (Unorm8x4).
// origin: the prop's block cell, one per instance.
// xf: the instance's own placement (Origin::xf). xf.w is 0 for an untransformed prop, so plants keep their exact
// output; otherwise xf.xy moves it inside its cell, xf.z turns it about the cell's middle, and xf.w scales it, with a
// negative xf.w mirroring it across x first.
// Ambient-light colour of a crease: the same blue-purple the block faces darken toward (shader.wgsl AO_SHADE).
const PROP_AO_SHADE = vec3<f32>(0.52, 0.49, 0.66);
// How far from a touching block, in blocks, a vertex still feels it, and the share of full darkness a vertex pressed
// against it takes.
const CONTACT_REACH = 0.45;
const CONTACT_MAX = 0.85;

// Contact occlusion of one vertex. `sides` has a bit per side of the cell (+x -x +y -y +z -z) that a solid block
// touches; `local` is the vertex inside the cell, `face` the face it belongs to. A vertex near a touching side is
// darkened by how close it is, most when its face looks into that block, less along it, least when it looks away.
fn contact_ao(sides: u32, local: vec3<f32>, face: u32) -> f32 {
    let c = clamp(local, vec3<f32>(0.0), vec3<f32>(1.0));
    var k = 0.0;
    for (var i = 0u; i < 6u; i = i + 1u) {
        if ((sides & (1u << i)) == 0u) { continue; }
        let axis = i >> 1u;
        let plus = (i & 1u) == 0u;
        let dist = select(c[axis], 1.0 - c[axis], plus);
        let t = clamp(1.0 - dist / CONTACT_REACH, 0.0, 1.0);
        // The face's own axis is face >> 1; its sign is the low bit (0 plus).
        var w = 0.7;
        if ((face >> 1u) == axis) {
            w = select(0.4, 1.0, ((face & 1u) == 0u) == plus);
        }
        k = k + t * t * w;
    }
    return min(k, 1.0) * CONTACT_MAX;
}

@vertex
fn vs_prop(@location(0) pos: vec4<u32>, @location(1) color: vec4<f32>, @location(2) origin4: vec4<f32>, @location(3) xf: vec4<f32>, @location(4) light: f32) -> VOut {
    var out: VOut;
    let origin = origin4.xyz;
    // origin4.w packs the wind sway (0 to 1) and, plus 2, the seasonal flag.
    let seasonal = step(1.5, origin4.w);
    let sway = origin4.w - 2.0 * seasonal;
    var local = vec3<f32>(pos.xyz) / QUANT;
    var xf_off = vec3<f32>(0.0);
    if (xf.w != 0.0) {
        let k = abs(xf.w);
        let lx = (local.x - 0.5) * select(1.0, -1.0, xf.w < 0.0);
        let lz = local.z - 0.5;
        let c = cos(xf.z);
        let sn = sin(xf.z);
        local = vec3<f32>(0.5 + (lx * c - lz * sn) * k, local.y * k, 0.5 + (lx * sn + lz * c) * k);
        xf_off = vec3<f32>(xf.x, 0.0, xf.y);
    }
    let anchor = origin + xf_off;
    // Thinning with distance: each prop has a fixed hash, and the share kept falls from all to a quarter between
    // THIN_START and THIN_END (horizontal blocks). A prop going out does not blink: it shrinks into the ground over
    // an eighth of the range, and grows back the same way. The hash is the prop's own, so nothing shimmers as the
    // camera moves.
    let d = distance(origin.xz, g.cam.xz);
    // Inside THIN_START every prop is kept whole, so the hash (a sin) is only worked out for the far ones.
    var s = 1.0;
    // Seabed props (their cell is under the sea) are not thinned: the meadow is part of the sea floor's look from
    // the shore, and it used to be drawn in full. Plants stand above the sea and thin as before.
    if (d > THIN_START && origin.y > SEA_F) {
        let keep = 1.125 - 0.875 * smoothstep(THIN_START, THIN_END, d);
        s = clamp((keep - hash21(origin.xz)) * 8.0, 0.0, 1.0);
    }
    if (s < 0.02) {
        out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        out.world = origin;
        out.face = 0u;
        out.albedo = vec3<f32>(0.0);
        out.seasonal = 0.0;
        out.cell = 0.0;
        out.center = origin;
        out.ao = 0.0;
        return out;
    }
    if (s < 1.0) {
        local = vec3<f32>(0.5 + (local.x - 0.5) * mix(0.5, 1.0, s), local.y * s, 0.5 + (local.z - 0.5) * mix(0.5, 1.0, s));
    }
    // Wind: the top of the prop leans, more the higher the vertex is, in steps of a voxel so it moves like
    // everything else on the grid. g.sky_time.z is real-time seconds (wrapped).
    // Stiff props, and the foot of every plant (nothing moves there), skip the two sines.
    if (sway > 0.0 && local.y > 0.05) {
        let t = g.sky_time.z;
        let gust = sin(t * 1.7 + origin.x * 0.35 + origin.z * 0.23) + 0.5 * sin(t * 3.1 + origin.x * 0.9 - origin.z * 0.6);
        let lean = sway * local.y * local.y * 0.16 * gust;
        let step_ = floor(lean * 10.0 + 0.5) / 10.0;
        local = local + vec3<f32>(step_ * 0.8, 0.0, step_ * 0.6);
        // Gusts sweeping across the field, and bodies pushing it aside, both in steps of a voxel (wind.rs).
        let hh = local.y * local.y * sway;
        let touched = touch_push(anchor);
        let push = wind_lean(anchor, origin4.w) * hh + touched.xz * hh * 0.95;
        let press = touched.y * sway;
        local = vec3<f32>(local.x + floor(push.x * 10.0 + 0.5) / 10.0, local.y * (1.0 - 0.38 * press), local.z + floor(push.y * 10.0 + 0.5) / 10.0);
    }
    let world = anchor + local;
    out.clip = g.view_proj * vec4<f32>(world, 1.0);
    out.world = world;
    out.face = pos.w;
    // Baked block light (TERRANE_BLOCK_LIGHT): `light` is (level + 1) / 16, or 0 when not baked. The warm gain
    // matches terrane_app `mesh::lit` (BAKE_GAIN 1.2, warm weights 1.0, 0.74, 0.5), and it only brightens.
    // `light` also carries the occluding sides above 2 (terrane_props `tag`): 2 * a mask of six bits.
    let sides_mask = u32(floor(light * 0.5));
    let light_part = light - 2.0 * f32(sides_mask);
    let level = select(0.0, light_part * 16.0 - 1.0, light_part > 0.0) / 15.0;
    out.ao = select(0.0, contact_ao(sides_mask, local, pos.w), sides_mask != 0u);
    out.albedo = color.rgb * (vec3<f32>(1.0) + 1.2 * level * vec3<f32>(1.0, 0.74, 0.5));
    out.seasonal = seasonal;
    out.cell = hash21(origin.xz + 7.0);
    out.center = anchor + vec3<f32>(0.5, 0.2, 0.5);
    return out;
}

@fragment
fn fs_prop(in: VOut) -> @location(0) vec4<f32> {
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    let n = normals[min(in.face, 5u)];
    var albedo = in.albedo;
    if (in.seasonal > 0.5) { albedo = season_albedo(albedo, max(n.y, 0.0), 0.0, in.cell); }
    // Contact occlusion darkens the ambient light toward blue-purple, never black, and half as much the sun term, as a
    // block face does. g.env.z is the smooth-lighting switch: off, the occlusion drops out.
    let occ = mix(vec3<f32>(1.0), PROP_AO_SHADE, in.ao * g.env.z);
    let ambient = mix(ambient_ground(), ambient_sky(), n.y * 0.5 + 0.5) * (1.0 - 0.07 * abs(n.x) - 0.15 * abs(n.z)) * occ;
    let sun = light_color() * max(dot(n, g.sun.xyz), 0.0) * 0.85 * prop_shadow(in.center) * mix(vec3<f32>(1.0), occ, 0.5);
    var lit = albedo * (ambient + sun + prop_lamps(in.center));
    // Backlit grass and plants (the seasonal ones) glow warm looking toward the sun (LOOK_LEAF_GLOW, atmosphere.wgsl).
    if (in.seasonal > 0.5 && g.sky_sun.y > -0.02 && look_on(LOOK_LEAF_GLOW)) {
        let back = max(dot(normalize(in.world - g.cam.xyz), g.sky_sun.xyz), 0.0);
        let t = back * back * back * back * (1.0 - overcast() * 0.8);
        if (t > 0.02) {
            lit += albedo * light_color() * vec3<f32>(1.05, 1.0, 0.78) * (t * 0.6 * prop_shadow(in.center));
        }
    }
    // A prop standing under the sea (the seabed's rocks and seagrass) takes a little of the water's colour, as it
    // did when the seabed had its own pass. Plants stand on land, above the sea, and are not touched.
    if (in.center.y < SEA_F + 0.5) { lit = mix(lit, SEA_WATER, 0.12); }
    if (g.cam.w > 0.5) { return vec4<f32>(under_mix(lit, in.world), 1.0); }
    return vec4<f32>(sky_fog(lit, in.world), 1.0);
}
