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
// Whether ring `lod` draws the fragment at p, for the threshold t from dither_t. Across the band where a
// finer ring meets this one, the fine copy keeps the fragment while t is below its fade, then this copy does.
fn ring_keep(lod: u32, p: vec3<f32>, t: f32) -> bool {
    if (lod > 0u) {
        if (ring_inside(lod - 1u, p) && t < ring_inset(lod - 1u, p) / ring_size(lod)) {
            return false;
        }
    }
    if (lod + 1u < RINGS) {
        if (ring_inside(lod + 1u, p) && t >= ring_inset(lod, p) / ring_size(lod + 1u)) {
            return false;
        }
    }
    return true;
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


// Ambient occlusion darkens the ambient light toward blue-purple, never black. `ao` 0 is the deepest crease.
const AO_SHADE = vec3<f32>(0.80, 0.77, 0.88);
// Lantern light: warm, falls off to nothing at LAMP_REACH blocks. Walls stop it: each lantern is tested along
// LAMP_SAMPLES points on the way to the surface (see `lamp_visible`).
const LAMP_COLOR = vec3<f32>(1.00, 0.74, 0.50);
const LAMP_REACH = 7.0;
const LAMP_GAIN = 1.4;
const LAMP_SAMPLES = 8u;
// The occupancy cube is this many blocks on each side (light_grid::SIDE).
const OCC_SIDE = 32;

// Underwater (g.cam.w > 0.5): depth fog and a teal tint. Same function in water.wgsl; keep them in step.
const SEA_F = 47.0;
const UNDER_DENSITY = 0.01;
const UNDER_FOG = vec3<f32>(0.10, 0.34, 0.42);
const UNDER_DEEP = vec3<f32>(0.06, 0.22, 0.38);
const UNDER_TINT = vec3<f32>(0.55, 0.85, 1.0);

fn under_mix(lit: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    let dist = length(world - g.cam.xyz);
    // Thicker the deeper the fragment is; the colour also darkens toward blue with depth (never black).
    let below = max(0.0, SEA_F - world.y);
    let fog = 1.0 - exp(-UNDER_DENSITY * (1.0 + 0.03 * below) * dist);
    let col = mix(UNDER_FOG, UNDER_DEEP, clamp(below / 60.0, 0.0, 1.0));
    return mix(lit * UNDER_TINT, col, fog);
}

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

struct VOut { @builtin(position) clip: vec4<f32>, @location(0) world: vec3<f32>, @location(1) color: vec3<f32>, @location(2) @interpolate(flat) face: f32, @location(3) ao: f32, @location(4) @interpolate(flat) seasonal: u32, @location(5) @interpolate(flat) lod: f32 };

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

// The warm light of the lanterns at this point, facing the surface normal n. Summed over the slots in `lamps`.
// Each lantern's share is cut by the walls between it and the surface.
fn lamp_light(world: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var acc = vec3<f32>(0.0);
    for (var i = 0u; i < 16u; i = i + 1u) {
        let l = g.lamps[i];
        if (l.w < 0.5) { continue; }
        let v = l.xyz - world;
        let d = length(v);
        let reach = clamp(1.0 - d / LAMP_REACH, 0.0, 1.0);
        // Smoothstep falloff: full near the lantern, reaching zero at the edge of the pool with no hard ring.
        let fall = reach * reach * (3.0 - 2.0 * reach);
        if (fall <= 0.0) { continue; }
        // A soft wrap: faces turned away still take a little of the light.
        let facing = 0.6 * max(dot(n, v / max(d, 0.001)), 0.0) + 0.4;
        // Start from the centre of the air cell in front of the face, so every face of a block shares one answer
        // and the edges of a shadowed area follow the block grid (no curved bands from sampling).
        let seen = lamp_visible(floor(world + n * 0.05) + vec3<f32>(0.5), l.xyz);
        acc = acc + LAMP_COLOR * (fall * facing * seen);
    }
    return acc * LAMP_GAIN * g.env.x;
}


@vertex
fn vs_main(@builtin(instance_index) inst: u32, @location(0) pos: vec3<f32>, @location(1) color: vec4<f32>) -> VOut {
    var out: VOut;
    out.clip = g.view_proj * vec4<f32>(pos, 1.0);
    out.world = pos;
    out.color = color.rgb;
    out.face = color.a;
    // The draw's instance is the chunk's level of detail (see Pool::draw_visible).
    out.lod = f32(inst);
    // Bits 6-7 of the alpha byte hold the occlusion level of this corner, 0 to 3 (see terrane_app::mesh).
    out.ao = f32((u32(color.a * 255.0 + 0.5) >> 6u) & 3u) / 3.0;
    // The low two bits of blue hold the season mode (see terrane_app::mesh): 0 none, 1 full, 2 winter snow only.
    out.seasonal = u32(color.b * 255.0 + 0.5) & 3u;
    return out;
}

// Lighting, shadow and fog for one fragment of a face. `brighten` tints the colour per channel (leaf speckle).
// `seasonal` is 1 for blocks that follow the seasons (green grass, oak and birch leaves), 2 for blocks that only
// take snow in winter (the autumn wood); `leaf` is 1 for foliage.
fn shade(in: VOut, face: u32, brighten: vec3<f32>, seasonal: u32, leaf: f32) -> vec4<f32> {
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    let n = normals[min(face, 5u)];
    let cell = hash3(floor(in.world - n * 0.5));
    var base = in.color;
    if (seasonal == 1u) { base = season_albedo(base, max(n.y, 0.0), leaf, cell); }
    if (seasonal == 2u) { base = winter_albedo(base, max(n.y, 0.0), leaf, cell); }
    // A few percent of per-block brightness jitter so big flat areas do not look like plastic.
    let albedo = base * brighten * (0.955 + 0.09 * cell);
    // Side faces were darkened too much (up to 15%), which drew a hard dark line along each terrace step.
    // Halving that falloff keeps the three-tone faces but lets the step edges read as light turning.
    let ambient = mix(ambient_ground(), ambient_sky(), n.y * 0.5 + 0.5) * (1.0 - 0.035 * abs(n.x) - 0.06 * abs(n.z)) * mix(AO_SHADE, vec3<f32>(1.0), in.ao);
    let lit = albedo * (ambient + light_color() * max(dot(n, g.sun.xyz), 0.0) * 0.85 * shadow(in.world, n))
        + albedo * lamp_light(in.world, n);
    if (g.cam.w > 0.5) { return vec4<f32>(under_mix(lit, in.world), 1.0); }
    // Fog fades into the sky color in this direction, which turns far hills into silhouettes.
    return vec4<f32>(sky_fog(lit, in.world), 1.0);
}

// The vertex alpha byte: face in bits 0-2, leaf kind in bits 3-5, and the season mode in bits 6-7.
@fragment
fn fs_main(in: VOut) -> @location(0) vec4<f32> {
    if (!ring_keep(u32(in.lod + 0.5), in.world, dither_t(in.clip))) {
        discard;
    }
    // Bits 0-2 are the face; bits 6-7 the occlusion level, read in vs_main. The season mode rides in in.seasonal.
    return shade(in, u32(in.face * 255.0 + 0.5) & 7u, vec3<f32>(1.0), in.seasonal, 0.0);
}

// Leaves, the way Minecraft's fancy leaves and bushy-leaf packs do them: no texture, a procedural mask and
// per-texel shades. A texel is 1/16 block near the camera and doubles in size with distance, so a texel stays
// about a pixel or more on screen and the holes never shimmer. The grid is fixed in world space, so a hole is
// the same from every side. The vertex alpha carries face (bits 0-2) and kind (bits 3-5):
// 0 solid, 1 outer face, 2 inner face, 3 near shell, 4 far shell.
// A hole is a fine texel hash mixed with a coarse one, so holes come in small ragged clusters, not static.
const HOLES_OUTER = 0.47;
const HOLES_INNER = 0.40;
const HOLES_SHELL = 0.53;
const HOLES_SHELL2 = 0.57;

fn leaf_texels(dist: f32) -> f32 {
    if (dist < 36.0) { return 16.0; }
    if (dist < 80.0) { return 8.0; }
    if (dist < 180.0) { return 4.0; }
    if (dist < 400.0) { return 2.0; }
    return 1.0;
}

struct FragOut { @location(0) color: vec4<f32>, @builtin(frag_depth) depth: f32 };

// Volumetric leaves (kinds 5 and 6, the near rings only). Each leaf block is a small bush: a cloud of VOX^3 voxels,
// a quarter block each, filled by a hash that thins toward the block's corners, so a block reads as a rounded tuft
// and not a cube. The eye ray enters the block at the face this fragment belongs to and walks the voxels with a DDA
// (Amanatides and Woo). A hole in the front block shows the cloud of the block behind it, because the inner faces
// between leaf blocks are drawn too. The voxel grid is fixed in world space and a voxel's value depends only on its
// position, so a block's cloud is the same from every side. The hit point writes the depth, so clouds sort correctly.
const VOX = 4.0;
// Past this distance (blocks) the volumetric leaves fall back to the texel holes below.
const VOL_NEAR = 56.0;

fn leaf_normal(face: u32) -> vec3<f32> {
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    return normals[min(face, 5u)];
}

// Whether the voxel at global index `v` (voxel units, VOX per block) is leaf. The fill is high at the block centre,
// low at its corners, and 2x2x2 clumps of voxels share a density, so the gaps come in ragged patches.
fn leaf_voxel_on(v: vec3<f32>) -> bool {
    let b = floor(v / VOX);
    let l = (v - b * VOX + vec3<f32>(0.5)) / VOX - vec3<f32>(0.5);
    let r = length(l) * 2.0;
    let clump = hash3(floor(v * 0.5) + vec3<f32>(5.1));
    // Fill falls to nothing at the cube's edges, so the cloud's outline is a rounded ball inside the block and
    // not the square face of the cube (the close-up fix, 5 Dec).
    let fill = mix(0.95, 0.0, smoothstep(0.35, 1.0, r)) * (0.6 + 0.6 * clump);
    return hash3(v + vec3<f32>(0.37)) < fill;
}

struct VolHit { hit: bool, at: vec3<f32>, face: u32 };

// Walk the eye ray `dir` through the leaf block that owns the face `face` at `world`. `at` is the hit point in world
// units and `face` the outward face of the hit voxel. The walk stays inside that one block (13 voxel steps at most).
fn leaf_march(world: vec3<f32>, dir: vec3<f32>, face: u32) -> VolHit {
    var r: VolHit;
    r.hit = false;
    r.at = world;
    r.face = face;
    let n = leaf_normal(face);
    let lo = floor(world - n * 0.5) * VOX;
    let hi = lo + vec3<f32>(VOX);
    let p = world * VOX;
    let step_dir = select(vec3<f32>(-1.0), vec3<f32>(1.0), dir > vec3<f32>(0.0));
    let flat = abs(dir) < vec3<f32>(1e-5);
    let d = select(dir, step_dir * 1e-5, flat);
    let tdelta = abs(1.0 / d);
    var v = floor(p + d * 0.002);
    var tmax = (v + max(step_dir, vec3<f32>(0.0)) - p) / d;
    var t = 0.0;
    var fa = face;
    for (var i = 0u; i < 13u; i = i + 1u) {
        if (leaf_voxel_on(v)) {
            r.hit = true;
            r.at = (p + d * t) / VOX;
            r.face = fa;
            return r;
        }
        var a = 0u;
        if (tmax.y < tmax.x) { a = 1u; }
        if (tmax.z < tmax[a]) { a = 2u; }
        t = tmax[a];
        let m = vec3<f32>(f32(a == 0u), f32(a == 1u), f32(a == 2u));
        v = v + step_dir * m;
        tmax = tmax + tdelta * m;
        // Stepping +axis enters through the voxel's minus side (odd face); stepping -axis through its plus side.
        fa = 2u * a + select(0u, 1u, step_dir[a] > 0.0);
        if (any(v < lo) || any(v >= hi)) { break; }
    }
    return r;
}

@fragment
fn fs_leaf(in: VOut) -> FragOut {
    // Bits 0-5 only: the leaf face and kind. Bits 6-7 are the occlusion level.
    let code = u32(in.face * 255.0 + 0.5) & 63u;
    let face = code & 7u;
    var kind = (code >> 3u) & 7u;
    let seasonal = in.seasonal;
    var out: FragOut;
    out.depth = in.clip.z;
    var tint = vec3<f32>(1.0);
    let dist = length(in.world - g.cam.xyz);
    if (kind == 5u || kind == 6u) {
        if (dist < VOL_NEAR) {
            let hit = leaf_march(in.world, normalize(in.world - g.cam.xyz), face);
            if (!hit.hit) { discard; }
            let hn = leaf_normal(hit.face);
            // Each voxel gets its own shade from its position, the same shades as the texel leaves below.
            let vox = floor((hit.at - hn * 0.001) * VOX);
            let hs = hash3(vox * 1.37 + vec3<f32>(11.0));
            var s = 0.80 + 0.12 * floor(hs * 4.0);
            if (hs > 0.955) { s = 1.30; }
            if (hs < 0.045) { s = 0.58; }
            tint = vec3<f32>(1.0 + 0.06 * (s - 0.98), 1.0, 1.0 - 0.10 * (s - 0.98)) * s;
            // Inner faces sit in the canopy's shade.
            if (kind == 6u) { tint = tint * 0.84; }
            let at = hit.at + hn * 0.002;
            out.color = shade(VOut(in.clip, at, in.color, f32(hit.face), in.ao, seasonal, in.lod), hit.face, tint, seasonal, 1.0);
            let clip = g.view_proj * vec4<f32>(at, 1.0);
            out.depth = clip.z / clip.w;
            return out;
        }
        // Past VOL_NEAR: the same faces as the texel holes (outer) or the inner faces (inner).
        if (kind == 5u) { kind = 1u; } else { kind = 2u; }
    }
    if (kind != 0u) {
        // Inner faces and shells are only seen close up; past these distances they are dropped, which saves
        // the stacked-layer fill that weak GPUs pay for.
        if (kind == 2u && dist > 70.0) { discard; }
        if (kind >= 3u && dist > 110.0) { discard; }
        let tx = leaf_texels(dist);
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
    out.color = shade(in, face, tint, seasonal, 1.0);
    return out;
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
    if (g.cam.w > 0.5) { return vec4<f32>(mix(UNDER_FOG, UNDER_FOG * 1.5 + vec3<f32>(0.04), clamp(d.y, 0.0, 1.0)), 1.0); }
    let jitter = fract(sin(dot(in.clip.xy, vec2<f32>(12.9898, 78.233))) * 43758.5453);
    return vec4<f32>(sky_full(d, px_per_rad(), jitter), 1.0);
}

// Weather overlay: falling snow in winter, drawn over the world with alpha blending. g.tint.w carries no snow;
// the amount comes from the season and the day's overcast.
@fragment
fn fs_snow(in: SkyOut) -> @location(0) vec4<f32> {
    if (g.cam.w > 0.5) { discard; }
    let d = normalize(g.fwd.xyz + in.ndc.x * g.right.w * g.right.xyz + in.ndc.y * g.up.w * g.up.xyz);
    let w = weather();
    let amount = smoothstep(0.35, 0.85, g.season.w) * clamp(w.w * 1.6 + w.x * 0.5, 0.0, 1.0);
    let a = snowfall(d, amount, px_per_rad());
    if (a <= 0.003) { discard; }
    let c = mix(vec3<f32>(0.62, 0.64, 0.82), vec3<f32>(0.96, 0.97, 1.0), daylight());
    return vec4<f32>(c, a * 0.85);
}

// Target outline: one flat colour (the Orvale cream), drawn as lines over the world. No lighting, no fog.
const OUTLINE = vec3<f32>(0.957, 0.922, 0.816);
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
fn fs_crack() -> @location(0) vec4<f32> {
    return vec4<f32>(CRACK, 1.0);
}
