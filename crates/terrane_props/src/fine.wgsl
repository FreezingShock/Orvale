// Fine-voxel props: flat palette colours, face shading, fog into the sky colour, the same look as the block
// shader. Props do not take shadows yet; the block shader's shadow map can be bound later if they need it.
// Globals has the same layout as the block shader's, so the caller writes one buffer for both.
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

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) @interpolate(flat) color: vec4<f32>,
};

// pos: block units from the prop's block cell. color.a carries the face direction 0..5.
// origin: the prop's block cell, one per instance.
@vertex
fn vs_prop(@location(0) pos: vec3<f32>, @location(1) color: vec4<f32>, @location(2) origin: vec3<f32>) -> VOut {
    var out: VOut;
    let world = origin + pos;
    out.clip = g.view_proj * vec4<f32>(world, 1.0);
    out.world = world;
    out.color = color;
    return out;
}

@fragment
fn fs_prop(in: VOut) -> @location(0) vec4<f32> {
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    let face = min(u32(in.color.a * 255.0 + 0.5), 5u);
    let n = normals[face];
    let albedo = in.color.rgb;
    let ambient = mix(AMBIENT_GROUND, AMBIENT_SKY, n.y * 0.5 + 0.5) * (1.0 - 0.07 * abs(n.x) - 0.15 * abs(n.z));
    let lit = albedo * (ambient + SUN_COLOR * max(dot(n, g.sun.xyz), 0.0) * 0.85);
    let v = in.world - g.cam.xyz;
    let dist = length(v);
    var dir = v / dist;
    dir.y = max(dir.y, 0.02) * 0.35;
    let fog = 1.0 - exp(-pow(dist * FOG_DENSITY, 1.35));
    return vec4<f32>(mix(lit, sky(normalize(dir)), fog), 1.0);
}
