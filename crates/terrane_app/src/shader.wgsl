// Terrane look, first pass: flat palette colors, three-tone faces, fog that takes the sky's color.
// Shadows are looked up at a world position snapped to a sub-block grid, which makes their edges square.
struct Globals { view_proj: mat4x4<f32>, cam: vec4<f32>, right: vec4<f32>, up: vec4<f32>, fwd: vec4<f32>, sun: vec4<f32>, light_vp: mat4x4<f32> };
@group(0) @binding(0) var<uniform> g: Globals;
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_cmp: sampler_comparison;

// Shadow edges are squares this fraction of a block wide: 4.0 means quarter-block squares.
const SHADOW_GRID = 4.0;

// Farcairn golden hour.
const ZENITH = vec3<f32>(0.33, 0.40, 0.70);
const HORIZON = vec3<f32>(1.00, 0.80, 0.52);
const SUN_COLOR = vec3<f32>(1.00, 0.70, 0.40);
const AMBIENT_SKY = vec3<f32>(0.50, 0.50, 0.68);
const AMBIENT_GROUND = vec3<f32>(0.42, 0.38, 0.50);
const FOG_DENSITY = 0.00075;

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

fn sky(d: vec3<f32>) -> vec3<f32> {
    let t = clamp(d.y, 0.0, 1.0);
    let s = max(dot(d, g.sun.xyz), 0.0);
    return mix(HORIZON, ZENITH, pow(t, 0.55)) + SUN_COLOR * pow(s, 5.0) * 0.8;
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

struct VOut { @builtin(position) clip: vec4<f32>, @location(0) world: vec3<f32>, @location(1) color: vec3<f32>, @location(2) @interpolate(flat) face: f32 };

@vertex
fn vs_main(@location(0) pos: vec3<f32>, @location(1) color: vec4<f32>) -> VOut {
    var out: VOut;
    out.clip = g.view_proj * vec4<f32>(pos, 1.0);
    out.world = pos;
    out.color = color.rgb;
    out.face = color.a;
    return out;
}

// Lighting, shadow and fog for one fragment of a face. `brighten` lifts the colour a little (leaf shells).
fn shade(in: VOut, face: u32, brighten: f32) -> vec4<f32> {
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    let n = normals[min(face, 5u)];
    // A few percent of per-block brightness jitter so big flat areas do not look like plastic.
    let albedo = in.color * brighten * (0.955 + 0.09 * hash3(floor(in.world - n * 0.5)));
    // Side faces were darkened too much (up to 15%), which drew a hard dark line along each terrace step.
    // Halving that falloff keeps the three-tone faces but lets the step edges read as light turning.
    let ambient = mix(AMBIENT_GROUND, AMBIENT_SKY, n.y * 0.5 + 0.5) * (1.0 - 0.035 * abs(n.x) - 0.06 * abs(n.z));
    let lit = albedo * (ambient + SUN_COLOR * max(dot(n, g.sun.xyz), 0.0) * 0.85 * shadow(in.world, n));
    if (g.cam.w > 0.5) { return vec4<f32>(under_mix(lit, in.world), 1.0); }
    // Fog fades into the sky color in this direction, which turns far hills into silhouettes.
    let v = in.world - g.cam.xyz;
    let dist = length(v);
    var dir = v / dist;
    dir.y = max(dir.y, 0.02) * 0.35;
    let fog = 1.0 - exp(-pow(dist * FOG_DENSITY, 1.35));
    return vec4<f32>(mix(lit, sky(normalize(dir)), fog), 1.0);
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4<f32> {
    return shade(in, u32(in.face * 255.0 + 0.5), 1.0);
}

// Leaves, the way Minecraft's fancy leaves and bushy-leaf packs do them: no texture, a procedural mask.
// Each face is a grid of LEAF_TEXELS x LEAF_TEXELS texels per block; a texel is a hole when its hash falls
// under the face kind's hole share. The grid is fixed in world space, so a hole is the same from every side.
// The vertex alpha carries face (bits 0-2) and kind (bits 3-4): 0 solid, 1 outer face, 2 inner face, 3 shell.
const LEAF_TEXELS = 4.0;
const HOLES_OUTER = 0.30;
const HOLES_INNER = 0.35;
const HOLES_SHELL = 0.58;
// Holes close up with distance: they would flicker below a pixel, and far canopies should read as masses.
const HOLE_FADE_NEAR = 40.0;
const HOLE_FADE_FAR = 90.0;

@fragment
fn fs_leaf(in: VOut) -> @location(0) vec4<f32> {
    let code = u32(in.face * 255.0 + 0.5);
    let face = code & 7u;
    let kind = code >> 3u;
    var brighten = 1.0;
    if (kind != 0u) {
        // Texel on the face's plane: round along the normal axis (the plane sits on a texel line), floor across.
        let axis = face / 2u;
        var t = in.world * LEAF_TEXELS;
        var cell = floor(t + vec3<f32>(0.001));
        if (axis == 0u) { cell.x = round(t.x); }
        if (axis == 1u) { cell.y = round(t.y); }
        if (axis == 2u) { cell.z = round(t.z); }
        // Each kind and side gets its own pattern so the layers do not line up into straight tunnels.
        let seed = vec3<f32>(f32(kind) * 7.31 + f32(face) * 1.7, f32(kind) * 3.17, f32(face) * 5.3);
        let h = hash3(cell + seed);
        var share = HOLES_OUTER;
        if (kind == 2u) { share = HOLES_INNER; }
        if (kind == 3u) { share = HOLES_SHELL; brighten = 1.07; }
        let near = 1.0 - smoothstep(HOLE_FADE_NEAR, HOLE_FADE_FAR, length(in.world - g.cam.xyz));
        if (h < share * near) { discard; }
        // Inner faces sit in the canopy's shade; a little darker sells the depth.
        if (kind == 2u) { brighten = 0.82; }
    }
    return shade(in, face, brighten);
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

@fragment
fn fs_sky(in: SkyOut) -> @location(0) vec4<f32> {
    let d = normalize(g.fwd.xyz + in.ndc.x * g.right.w * g.right.xyz + in.ndc.y * g.up.w * g.up.xyz);
    if (g.cam.w > 0.5) { return vec4<f32>(mix(UNDER_FOG, UNDER_FOG * 1.5 + vec3<f32>(0.04), clamp(d.y, 0.0, 1.0)), 1.0); }
    let disc = smoothstep(0.9988, 0.9993, dot(d, g.sun.xyz));
    return vec4<f32>(sky(d) + SUN_COLOR * disc * 2.0, 1.0);
}
