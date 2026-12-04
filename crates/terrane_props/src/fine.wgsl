// Fine-voxel props: flat palette colours, face shading, fog into the sky colour, the same look as the block
// shader. Props do not take shadows yet; the block shader's shadow map can be bound later if they need it.
// Globals has the same layout as the block shader's, so the caller writes one buffer for both.
// lamps and env: the lantern lights and their strength; occ and grid: which blocks stop lantern light (light_grid.rs).
struct Globals { view_proj: mat4x4<f32>, cam: vec4<f32>, right: vec4<f32>, up: vec4<f32>, fwd: vec4<f32>, sun: vec4<f32>, light_vp: mat4x4<f32>, lamps: array<vec4<f32>, 16>, env: vec4<f32>, sky_sun: vec4<f32>, sky_time: vec4<f32>, season: vec4<f32>, moon: vec4<f32>, tint: vec4<f32>, occ: array<vec4<u32>, 256>, grid: vec4<f32> };
@group(0) @binding(0) var<uniform> g: Globals;

// Farcairn golden hour, as in the block shader.
const ZENITH = vec3<f32>(0.33, 0.40, 0.70);
const HORIZON = vec3<f32>(1.00, 0.80, 0.52);
const SUN_COLOR = vec3<f32>(1.00, 0.70, 0.40);
const AMBIENT_SKY = vec3<f32>(0.50, 0.50, 0.68);
const AMBIENT_GROUND = vec3<f32>(0.36, 0.33, 0.42);
const FOG_DENSITY = 0.00075;
// Positions arrive as integers in 1/QUANT of a block (see terrane_core::fine::QUANT).
const QUANT = 60.0;

fn sky(d: vec3<f32>) -> vec3<f32> {
    let t = clamp(d.y, 0.0, 1.0);
    let s = max(dot(d, g.sun.xyz), 0.0);
    return mix(HORIZON, ZENITH, pow(t, 0.55)) + SUN_COLOR * pow(s, 5.0) * 0.8;
}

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
};

// pos: x, y, z in 1/QUANT of a block from the prop's block cell, and the face direction 0..5 in w.
// color: the palette colour, 0..1 per channel (Unorm8x4).
// origin: the prop's block cell, one per instance.
@vertex
fn vs_prop(@location(0) pos: vec4<u32>, @location(1) color: vec4<f32>, @location(2) origin4: vec4<f32>) -> VOut {
    var out: VOut;
    let origin = origin4.xyz;
    var local = vec3<f32>(pos.xyz) / QUANT;
    // Thinning with distance: each prop has a fixed hash, and the share kept falls from all to a quarter between
    // THIN_START and THIN_END (horizontal blocks). A prop going out does not blink: it shrinks into the ground over
    // an eighth of the range, and grows back the same way. The hash is the prop's own, so nothing shimmers as the
    // camera moves.
    let d = distance(origin.xz, g.cam.xz);
    let keep = 1.125 - 0.875 * smoothstep(THIN_START, THIN_END, d);
    let s = clamp((keep - hash21(origin.xz)) * 8.0, 0.0, 1.0);
    if (s < 0.02) {
        out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        out.world = origin;
        out.face = 0u;
        out.albedo = vec3<f32>(0.0);
        return out;
    }
    local = vec3<f32>(0.5 + (local.x - 0.5) * mix(0.5, 1.0, s), local.y * s, 0.5 + (local.z - 0.5) * mix(0.5, 1.0, s));
    // Wind: the top of the prop leans, more the higher the vertex is, in steps of a voxel so it moves like
    // everything else on the grid. g.sky_time.z is real-time seconds (wrapped).
    let t = g.sky_time.z;
    let gust = sin(t * 1.7 + origin.x * 0.35 + origin.z * 0.23) + 0.5 * sin(t * 3.1 + origin.x * 0.9 - origin.z * 0.6);
    let lean = origin4.w * local.y * local.y * 0.16 * gust;
    let step_ = floor(lean * 10.0 + 0.5) / 10.0;
    local = local + vec3<f32>(step_ * 0.8, 0.0, step_ * 0.6);
    let world = origin + local;
    out.clip = g.view_proj * vec4<f32>(world, 1.0);
    out.world = world;
    out.face = pos.w;
    out.albedo = color.rgb;
    return out;
}

// Lantern light, as in the block shader (shader.wgsl): warm, falls off at LAMP_REACH blocks, and walls stop it.
// Keep these in step with shader.wgsl; the occupancy cube layout is light_grid.rs.
const LAMP_COLOR = vec3<f32>(1.00, 0.74, 0.50);
const LAMP_REACH = 7.0;
const LAMP_GAIN = 1.4;
const LAMP_SAMPLES = 8u;
const OCC_SIDE = 32;

// 1.0 when the block cell at `cell` stops lantern light, 0.0 when it is open or outside the cube.
fn occupied(cell: vec3<f32>) -> f32 {
    let p = vec3<i32>(floor(cell - g.grid.xyz));
    if (any(p < vec3<i32>(0)) || any(p >= vec3<i32>(OCC_SIDE))) { return 0.0; }
    let i = u32(p.x) + u32(p.y) * 32u + u32(p.z) * 1024u;
    let bit = i & 127u;
    return f32((g.occ[i >> 7u][bit >> 5u] >> (bit & 31u)) & 1u);
}

// The share of the light from lantern `lamp` that reaches `start` unblocked, 0 to 1.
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

fn lamp_light(world: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var acc = vec3<f32>(0.0);
    for (var i = 0u; i < 16u; i = i + 1u) {
        let l = g.lamps[i];
        if (l.w < 0.5) { continue; }
        let v = l.xyz - world;
        let d = length(v);
        let reach = clamp(1.0 - d / LAMP_REACH, 0.0, 1.0);
        let fall = reach * reach * (3.0 - 2.0 * reach);
        if (fall <= 0.0) { continue; }
        let facing = 0.6 * max(dot(n, v / max(d, 0.001)), 0.0) + 0.4;
        let seen = lamp_visible(floor(world + n * 0.05) + vec3<f32>(0.5), l.xyz);
        acc = acc + LAMP_COLOR * (fall * facing * seen);
    }
    return acc * LAMP_GAIN * g.env.x;
}

@fragment
fn fs_prop(in: VOut) -> @location(0) vec4<f32> {
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    let n = normals[min(in.face, 5u)];
    let albedo = in.albedo;
    let ambient = mix(AMBIENT_GROUND, AMBIENT_SKY, n.y * 0.5 + 0.5) * (1.0 - 0.07 * abs(n.x) - 0.15 * abs(n.z));
    let lit = albedo * (ambient + SUN_COLOR * max(dot(n, g.sun.xyz), 0.0) * 0.85) + albedo * lamp_light(in.world, n);
    let v = in.world - g.cam.xyz;
    let dist = length(v);
    var dir = v / dist;
    dir.y = max(dir.y, 0.02) * 0.35;
    let fog = 1.0 - exp(-pow(dist * FOG_DENSITY, 1.35));
    return vec4<f32>(mix(lit, sky(normalize(dir)), fog), 1.0);
}
