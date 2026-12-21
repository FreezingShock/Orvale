// Fine-voxel props: flat palette colours, face shading, fog into the sky colour, the same look as the block
// shader. The globals, the light, the sky and the fog come from the app's atmosphere.wgsl, which is put in front of
// this file (see `PropLayer::new`), so the plants follow the time of day, the seasons and the haze like the blocks.
// Each prop takes the sun's shadow and the lanterns' light as one value, looked up once at the prop's own cell
// (not per face), so a plant under a tree is dark and one by a lantern is warm for the price of one shadow tap.
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_cmp: sampler_comparison;
const SHADOW_GRID = 4.0;
// Per-pixel lantern light where nothing is baked, as in the block shader (shader.wgsl `lamp_light`; keep them in
// step): each source's own level, one step less per block, and walls stop it (the occupancy cube is light_grid.rs).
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

// Lantern light at the prop's cell centre, where no light was baked (TERRANE_BLOCK_LIGHT=0). As the block shader's
// `lamp_light`: one level less per block from the lantern, the brightest lantern wins, walls stop it. Filled slots
// come first, so the first empty slot ends the list. l.w is twice the source's level plus its fade (render/mod.rs `LampFade`).
fn prop_lamps(world: vec3<f32>) -> vec3<f32> {
    if (g.lamps[0].w <= 0.0) { return vec3<f32>(0.0); }
    var best = 0.0;
    var best_level = 0.0;
    for (var i = 0u; i < 16u; i = i + 1u) {
        let l = g.lamps[i];
        if (l.w <= 0.0) { break; }
        let source = floor((l.w - 0.00001) * 0.5);
        let level = (source - distance(l.xyz, world)) / 15.0;
        if (level <= 0.0) { continue; }
        let k = block_light_k(level) * (l.w - 2.0 * source);
        if (k <= best) { continue; }
        let lit = k * lamp_visible(floor(world) + vec3<f32>(0.5), l.xyz);
        if (lit > best) {
            best = lit;
            best_level = level;
        }
    }
    return block_light_color(best_level) * (best * BL_GAIN * 0.8 * g.env.x);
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
    // The baked block light at the prop's cell, 0 to 1, or -1 when the chunk has none baked (then the per-pixel
    // lanterns light it).
    @location(7) @interpolate(flat) blight: f32,
};

// pos: x, y, z in 1/QUANT of a block from the prop's block cell, and the face direction 0..5 in w.
// color: the palette colour, 0..1 per channel (Unorm8x4).
// origin: the prop's block cell, one per instance.
// xf: the instance's own placement (Origin::xf). xf.w is 0 for an untransformed prop, so plants keep their exact
// output; otherwise xf.xy moves it inside its cell, xf.z turns it about the cell's middle, and xf.w scales it, with a
// negative xf.w mirroring it across x first.
// Contact occlusion (PROP_AO_SHADE, contact_ao) is in atmosphere.wgsl: the prop layer and a turning door share it.

// Where one vertex of a prop instance lands: the placement, the distance thinning and the wind. `vs_prop` and the
// highlight passes (`vs_hl_rim`, `vs_hl_glint`) share it, so a highlight follows the swayed, thinned prop exactly.
struct Placed {
    world: vec3<f32>,
    local: vec3<f32>,
    anchor: vec3<f32>,
    // The thinning scale: under 0.02 the prop is gone and the vertex is collapsed.
    s: f32,
};

fn place_prop(pos: vec4<u32>, origin4: vec4<f32>, xf: vec4<f32>) -> Placed {
    var out: Placed;
    let origin = origin4.xyz;
    // origin4.w packs the wind sway (0 to 1) and, plus 2, the seasonal flag.
    let seasonal = step(1.5, origin4.w);
    var sway = origin4.w - 2.0 * seasonal;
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
        // A shrunk plant (a potted one) bends in step with its size: the lean below grows with the square of the
        // height, so at half size it would round to no movement. Dividing by the scale keeps the tip's sway a fair
        // share of the plant's height. A prop at full size, or a stiff one, is unchanged.
        if (k < 1.0) {
            sway = sway / k;
        }
    }
    let anchor = origin + xf_off;
    out.anchor = anchor;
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
    out.s = s;
    if (s < 0.02) {
        out.local = local;
        out.world = origin;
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
    out.local = local;
    out.world = anchor + local;
    return out;
}

fn prop_vertex(pos: vec4<u32>, color: vec4<f32>, origin4: vec4<f32>, xf: vec4<f32>, light: f32) -> VOut {
    var out: VOut;
    let origin = origin4.xyz;
    let seasonal = step(1.5, origin4.w);
    let placed = place_prop(pos, origin4, xf);
    if (placed.s < 0.02) {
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
    let local = placed.local;
    let anchor = placed.anchor;
    let world = placed.world;
    out.clip = g.view_proj * vec4<f32>(world, 1.0);
    out.world = world;
    out.face = pos.w;
    // Baked block light (TERRANE_BLOCK_LIGHT, on by default): `light` is (level + 1) / 16, or 0 when not baked. The
    // fragment adds it as warm light (atmosphere.wgsl `block_light`), as the blocks do.
    // `light` also carries the occluding sides above 2 (terrane_props `tag`): 2 * a mask of six bits.
    let sides_mask = u32(floor(light * 0.5));
    let light_part = light - 2.0 * f32(sides_mask);
    let level = select(0.0, light_part * 16.0 - 1.0, light_part > 0.0) / 15.0;
    out.ao = select(0.0, contact_ao(sides_mask, local, pos.w), sides_mask != 0u);
    out.albedo = color.rgb;
    out.blight = select(-1.0, level, light_part > 0.0);
    out.seasonal = seasonal;
    out.cell = hash21(origin.xz + 7.0);
    out.center = anchor + vec3<f32>(0.5, 0.2, 0.5);
    return out;
}

@vertex
fn vs_prop(@location(0) pos: vec4<u32>, @location(1) color: vec4<f32>, @location(2) origin4: vec4<f32>, @location(3) xf: vec4<f32>, @location(4) light: f32) -> VOut {
    return prop_vertex(pos, color, origin4, xf, light);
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
    // Light sources: the baked level at the prop's cell (the same warm pools as the blocks, atmosphere.wgsl
    // `block_light`), or the nearest lanterns per pixel where nothing was baked.
    var lamps = vec3<f32>(0.0);
    if (in.blight >= 0.0) { lamps = block_light(in.blight, in.center); } else { lamps = prop_lamps(in.center); }
    var lit = albedo * (ambient + sun + lamps);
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

// ---------------------------------------------------------------- highlight
// A highlighted prop (terrane_props `PropLayer::set_highlights`): the same look as an enchanted held item
// (terrane_app actor.wgsl, kind GLINT): an outline round it in one colour, and a glint shell over it with a pale tint
// that breathes, a bright band sweeping across in screen steps and a few sparkles. Both passes redraw the prop's own
// mesh with the instance data it already has, so they follow the wind and the thinning exactly, and cost nothing on
// the CPU per frame. The colour comes from a 256-byte slot per highlighted prop id (a dynamic offset into one buffer).
struct Highlight {
    // The colour, and the strongest alpha in w.
    rgba: vec4<f32>,
    // The two cells of the aimed block (`vs_hl_target` only): xyz is the cell, w is 1 when it is set. Zero in every
    // other slot, so those passes ignore them.
    cell_a: vec4<f32>,
    cell_b: vec4<f32>,
    // The aimed block's outline only (`vs_hl_target`): xy is how far this copy of the model is shifted on the screen
    // (in clip units); z is 0 for a line that hides behind what stands in front, 1 for one seen through it, and 2 for
    // a copy that only widens the mark.
    shift: vec4<f32>,
};
@group(2) @binding(0) var<uniform> hl: Highlight;

struct HOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
};

// The rim stands this far off each face, in blocks, plus HL_RIM_PER_BLOCK per block of distance, so it keeps about
// the same width on the screen near and far. It is drawn HL_RIM_BACK blocks behind the prop (along the view ray, so its
// place on the screen does not move): the prop covers its inner part and only the edge round the silhouette shows.
const HL_RIM = 0.012;
const HL_RIM_PER_BLOCK = 0.0009;
const HL_RIM_BACK = 0.35;
// The glint shell is grown a hair over the prop so it wins the depth test against it.
const HL_GLINT = 0.006;
const HL_GLINT_PER_BLOCK = 0.0005;

// The prop vertex grown outward by `r`: along the face's normal and, in the face's plane, away from the quad's middle
// (the corner order is terrane_core::fine `pack`'s: (0,0), (1,0), (1,1), (0,1) in the face's u and w axes), so the
// grown faces close round the edges with no notches. `back` pushes it away from the eye along the view ray.
// `front_only` drops the faces that look away from the eye (the glint: a thin plant would take it twice otherwise).
fn hl_vertex(vi: u32, pos: vec4<u32>, origin4: vec4<f32>, xf: vec4<f32>, base: f32, per_block: f32, back: f32, front_only: bool) -> HOut {
    var out: HOut;
    let placed = place_prop(pos, origin4, xf);
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    var n = normals[min(pos.w, 5u)];
    if (xf.w != 0.0) {
        let nx = n.x * select(1.0, -1.0, xf.w < 0.0);
        n = vec3<f32>(nx * cos(xf.z) - n.z * sin(xf.z), n.y, nx * sin(xf.z) + n.z * cos(xf.z));
    }
    if (placed.s < 0.02 || (front_only && dot(n, g.cam.xyz - placed.world) <= 0.0)) {
        out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        out.world = placed.world;
        return out;
    }
    let face = min(pos.w, 5u);
    let a = face / 2u;
    let sign_n = select(1.0, -1.0, (face & 1u) == 1u);
    let corner = vi & 3u;
    let su = select(-1.0, 1.0, corner == 1u || corner == 2u);
    let sw = select(-1.0, 1.0, corner >= 2u);
    var axes = array<vec3<f32>, 3>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0));
    var o = axes[a] * sign_n + axes[(a + 1u) % 3u] * su + axes[(a + 2u) % 3u] * sw;
    // A turned or mirrored prop: turn the offset with it.
    if (xf.w != 0.0) {
        let ox = o.x * select(1.0, -1.0, xf.w < 0.0);
        let c = cos(xf.z);
        let sn = sin(xf.z);
        o = vec3<f32>(ox * c - o.z * sn, o.y, ox * sn + o.z * c);
    }
    let dist = max(distance(placed.world, g.cam.xyz), 1.0);
    let grown = placed.world + o * (base + per_block * dist) * placed.s;
    let at = g.cam.xyz + (grown - g.cam.xyz) * (1.0 + back / dist);
    out.clip = g.view_proj * vec4<f32>(at, 1.0);
    out.world = grown;
    return out;
}

@vertex
fn vs_hl_rim(@builtin(vertex_index) vi: u32, @location(0) pos: vec4<u32>, @location(2) origin4: vec4<f32>, @location(3) xf: vec4<f32>) -> HOut {
    return hl_vertex(vi, pos, origin4, xf, HL_RIM, HL_RIM_PER_BLOCK, HL_RIM_BACK, false);
}

fn in_cell(o: vec3<f32>, c: vec4<f32>) -> bool {
    return c.w > 0.5 && abs(o.x - c.x) < 0.5 && abs(o.z - c.z) < 0.5 && abs(o.y - c.y) < 0.75;
}

// The aimed block's outline is one line round the model's silhouette, however the model is built (solid, or flat
// crossed cards that intersect). First the aimed model is drawn again with its depth squeezed to the near plane
// (`vs_prop_target`), which marks every pixel it covers, and the mark is widened a line's width by eight shifted
// copies with no colour, so slivers between the cards close up. Then white copies, shifted twice as far (both
// `vs_hl_target`), show only where the mark is not.

// The same placement and light as `vs_prop`, for the instances of the two target cells.
@vertex
fn vs_prop_target(@location(0) pos: vec4<u32>, @location(1) color: vec4<f32>, @location(2) origin4: vec4<f32>, @location(3) xf: vec4<f32>, @location(4) light: f32) -> VOut {
    var out = prop_vertex(pos, color, origin4, xf, light);
    if (!in_cell(origin4.xyz, hl.cell_a) && !in_cell(origin4.xyz, hl.cell_b)) {
        out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    } else {
        // Squeezed to the near plane, in order: the model beats whatever stands in front of it, and its own faces
        // still sort among themselves (the pipeline tests and writes depth).
        out.clip.z = out.clip.z * 0.001;
    }
    return out;
}

// How far the copies are pulled toward the eye, so the ground a plant stands on does not eat the line round its foot.
const HL_TARGET_PULL = 0.04;

@vertex
fn vs_hl_target(@location(0) pos: vec4<u32>, @location(1) color: vec4<f32>, @location(2) origin4: vec4<f32>, @location(3) xf: vec4<f32>, @location(4) light: f32) -> HOut {
    var out: HOut;
    let prop = prop_vertex(pos, color, origin4, xf, light);
    out.world = prop.world;
    if (prop.clip.w <= 0.0 || (!in_cell(origin4.xyz, hl.cell_a) && !in_cell(origin4.xyz, hl.cell_b))) {
        out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        return out;
    }
    let dist = max(distance(prop.world, g.cam.xyz), 0.5);
    out.clip = g.view_proj * vec4<f32>(g.cam.xyz + (prop.world - g.cam.xyz) * (1.0 - HL_TARGET_PULL / dist), 1.0);
    out.clip = vec4<f32>(out.clip.xy + hl.shift.xy * out.clip.w, out.clip.z, out.clip.w);
    if (hl.shift.z > 1.5) {
        out.clip.z = 0.001 * out.clip.w;
    } else if (hl.shift.z > 0.5) {
        // Just behind every marked pixel and in front of the whole world.
        out.clip.z = 0.0015 * out.clip.w;
    }
    return out;
}

const HL_GLINT_PULL = 0.05;

@vertex
fn vs_hl_glint(@builtin(vertex_index) vi: u32, @location(0) pos: vec4<u32>, @location(2) origin4: vec4<f32>, @location(3) xf: vec4<f32>) -> HOut {
    // Pulled toward the eye along the view ray by HL_GLINT_PULL blocks (the screen position is unchanged): the shell is
    // only a hair outside the model, and a real GPU's depth rounding (unlike the software rasteriser) can drop it
    // behind the model's own faces, so the fill never showed on the PC (20 Dec).
    return hl_vertex(vi, pos, origin4, xf, HL_GLINT, HL_GLINT_PER_BLOCK, -HL_GLINT_PULL, true);
}

@fragment
fn fs_hl_rim(in: HOut) -> @location(0) vec4<f32> {
    // Flat, a touch brighter than the colour, as the held item's rim; fog takes it with the distance.
    return vec4<f32>(sky_fog(hl.rgba.rgb * 1.1, in.world), hl.rgba.a);
}

@fragment
fn fs_hl_glint(in: HOut) -> @location(0) vec4<f32> {
    // The held item's glint (actor.wgsl kind GLINT), step for step; keep them in step. Its steps are half a fine voxel
    // here (not the held item's 0.016): a placed prop is seen from metres away, and finer steps would shimmer.
    let p = in.world - g.cam.xyz;
    let q = floor(vec2<f32>(dot(p, g.right.xyz), dot(p, g.up.xyz)) / 0.05);
    let s = (q.x * 0.6 + q.y * 0.8) * 0.05;
    let t = g.sky_time.z;
    let cyc = fract(s / 0.55 - t * 0.5);
    let band = smoothstep(0.0, 0.06, cyc) * (1.0 - smoothstep(0.06, 0.3, cyc));
    let spark = step(0.94, fract(s / 0.17 + t * 0.23 + q.x * 0.013)) * 0.5;
    let strength = clamp(0.10 + 0.04 * sin(t * 1.7 + s * 9.0) + band * 0.55 + spark, 0.0, 1.0);
    let rgb = mix(hl.rgba.rgb, vec3<f32>(1.0), band * 0.35 + spark * 0.3);
    return vec4<f32>(sky_fog(rgb, in.world), hl.rgba.a * strength);
}
