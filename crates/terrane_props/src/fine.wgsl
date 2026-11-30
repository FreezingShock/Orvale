// Fine-voxel props: flat palette colours, face shading, fog into the sky colour, the same look as the block
// shader. Props do not take shadows yet; the block shader's shadow map can be bound later if they need it.
// Globals has the same layout as the block shader's, so the caller writes one buffer for both.
// Props below the sea line take a little of the water's colour, and underwater the fog is the water's fog
// (the same function as shader.wgsl and water.wgsl: keep them in step).
struct Globals { view_proj: mat4x4<f32>, cam: vec4<f32>, right: vec4<f32>, up: vec4<f32>, fwd: vec4<f32>, sun: vec4<f32>, light_vp: mat4x4<f32> };
@group(0) @binding(0) var<uniform> g: Globals;

// Farcairn golden hour, as in the block shader.
const ZENITH = vec3<f32>(0.33, 0.40, 0.70);
const HORIZON = vec3<f32>(1.00, 0.80, 0.52);
const SUN_COLOR = vec3<f32>(1.00, 0.70, 0.40);
const AMBIENT_SKY = vec3<f32>(0.50, 0.50, 0.68);
const AMBIENT_GROUND = vec3<f32>(0.36, 0.33, 0.42);
const FOG_DENSITY = 0.00075;

fn sky(d: vec3<f32>) -> vec3<f32> {
    let t = clamp(d.y, 0.0, 1.0);
    let s = max(dot(d, g.sun.xyz), 0.0);
    return mix(HORIZON, ZENITH, pow(t, 0.55)) + SUN_COLOR * pow(s, 5.0) * 0.8;
}

// Group 1: the clock. t.x is seconds; swaying props lean with it.
struct Clock { t: vec4<f32> };
@group(1) @binding(0) var<uniform> clock: Clock;

const SEA_F = 47.0;
const UNDER_DENSITY = 0.01;
const UNDER_FOG = vec3<f32>(0.10, 0.34, 0.42);
const UNDER_DEEP = vec3<f32>(0.06, 0.22, 0.38);
const UNDER_TINT = vec3<f32>(0.55, 0.85, 1.0);
const WATER_BLUE = vec3<f32>(0.07, 0.33, 0.62);

fn under_mix(lit: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    let dist = length(world - g.cam.xyz);
    let below = max(0.0, SEA_F - world.y);
    let fog = 1.0 - exp(-UNDER_DENSITY * (1.0 + 0.03 * below) * dist);
    let col = mix(UNDER_FOG, UNDER_DEEP, clamp(below / 60.0, 0.0, 1.0));
    return mix(lit * UNDER_TINT, col, fog);
}

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) @interpolate(flat) color: vec3<f32>,
    @location(2) @interpolate(flat) face: u32,
};

// pos: block units from the prop's block cell. color.a carries the face direction 0..5 in its low three bits and
// the sway weight 0..31 in the high five (0 for a rigid prop, rising toward the tip of a swaying one).
// origin: the prop's block cell, one per instance.
@vertex
fn vs_prop(@location(0) pos: vec3<f32>, @location(1) color: vec4<f32>, @location(2) origin: vec3<f32>) -> VOut {
    var out: VOut;
    var world = origin + pos;
    let bits = u32(color.a * 255.0 + 0.5);
    let weight = f32(bits >> 3u) / 31.0;
    let t = clock.t.x;
    let lean = weight * (0.16 * sin(t * 1.2 + world.x * 0.8 + world.z * 0.5) + 0.05 * sin(t * 2.7 + world.z * 1.9));
    world = vec3<f32>(world.x + lean, world.y, world.z + lean * 0.6);
    out.clip = g.view_proj * vec4<f32>(world, 1.0);
    out.world = world;
    out.color = color.rgb;
    out.face = bits & 7u;
    return out;
}

@fragment
fn fs_prop(in: VOut) -> @location(0) vec4<f32> {
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    let n = normals[min(in.face, 5u)];
    let albedo = in.color;
    let ambient = mix(AMBIENT_GROUND, AMBIENT_SKY, n.y * 0.5 + 0.5) * (1.0 - 0.07 * abs(n.x) - 0.15 * abs(n.z));
    var lit = albedo * (ambient + SUN_COLOR * max(dot(n, g.sun.xyz), 0.0) * 0.85);
    if (in.world.y < SEA_F) { lit = mix(lit, WATER_BLUE * 1.4, 0.12); }
    if (g.cam.w > 0.5) { return vec4<f32>(under_mix(lit, in.world), 1.0); }
    let v = in.world - g.cam.xyz;
    let dist = length(v);
    var dir = v / dist;
    dir.y = max(dir.y, 0.02) * 0.35;
    let fog = 1.0 - exp(-pow(dist * FOG_DENSITY, 1.35));
    return vec4<f32>(mix(lit, sky(normalize(dir)), fog), 1.0);
}
