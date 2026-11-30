// Glass panes, drawn after the solid world and before water. Translucent, depth writes off, no culling.
// Bindings match shader.wgsl: group 0 holds the globals. The sky and fog functions are copies of
// shader.wgsl's, so keep them in step.

struct Globals { view_proj: mat4x4<f32>, cam: vec4<f32>, right: vec4<f32>, up: vec4<f32>, fwd: vec4<f32>, sun: vec4<f32>, light_vp: mat4x4<f32> };
@group(0) @binding(0) var<uniform> g: Globals;

const ZENITH = vec3<f32>(0.33, 0.40, 0.70);
const HORIZON = vec3<f32>(1.00, 0.80, 0.52);
const SUN_COLOR = vec3<f32>(1.00, 0.70, 0.40);
const AMBIENT_SKY = vec3<f32>(0.50, 0.50, 0.68);
const AMBIENT_GROUND = vec3<f32>(0.42, 0.38, 0.50);
const FOG_DENSITY = 0.00075;

const SEA_F = 47.0;
const UNDER_DENSITY = 0.01;
const UNDER_FOG = vec3<f32>(0.10, 0.34, 0.42);
const UNDER_DEEP = vec3<f32>(0.06, 0.22, 0.38);
const UNDER_TINT = vec3<f32>(0.55, 0.85, 1.0);

// Face-on, a pane is mostly clear. At a grazing angle it turns into a mirror of the sky.
const ALPHA_FACE = 0.35;
const ALPHA_EDGE = 0.8;

fn under_mix(lit: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    let dist = length(world - g.cam.xyz);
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

struct VOut { @builtin(position) clip: vec4<f32>, @location(0) world: vec3<f32>, @location(1) color: vec3<f32>, @location(2) @interpolate(flat) face: f32 };

@vertex
fn vs_glass(@location(0) pos: vec3<f32>, @location(1) color: vec4<f32>) -> VOut {
    var out: VOut;
    out.clip = g.view_proj * vec4<f32>(pos, 1.0);
    out.world = pos;
    out.color = color.rgb;
    out.face = color.a;
    return out;
}

@fragment
fn fs_glass(in: VOut) -> @location(0) vec4<f32> {
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    let face = min(u32(in.face * 255.0 + 0.5), 5u);
    let n = normals[face];
    let v = in.world - g.cam.xyz;
    let dist = length(v);
    let view = v / dist;
    let edge = pow(1.0 - abs(dot(n, view)), 3.0);
    let alpha = mix(ALPHA_FACE, ALPHA_EDGE, edge);
    // The pane's own colour under the same ambient light as everything else (no shadow: glass casts none).
    let ambient = mix(AMBIENT_GROUND, AMBIENT_SKY, n.y * 0.5 + 0.5);
    var lit = in.color * (ambient + SUN_COLOR * max(dot(n, g.sun.xyz), 0.0) * 0.5);
    // Grazing reflection of the sky, no texture: the edge term picks up the sky colour.
    let refl = reflect(view, n);
    lit = mix(lit, sky(vec3<f32>(refl.x, max(refl.y, 0.02), refl.z)), edge * 0.75);
    if (g.cam.w > 0.5) { return vec4<f32>(under_mix(lit, in.world), alpha); }
    var dir = view;
    dir.y = max(dir.y, 0.02) * 0.35;
    let fog = 1.0 - exp(-pow(dist * FOG_DENSITY, 1.35));
    // Fog fades the pane into the sky colour, and a foggy pane also fades out so it never outlines a far wall.
    return vec4<f32>(mix(lit, sky(normalize(dir)), fog), alpha * (1.0 - fog * 0.5));
}
