// Water surface and seabed props (rocks, seagrass).
// Bindings match shader.wgsl: group 0 holds the globals, group 1 the sun's shadow map. Group 2 is the
// water clock. The sky, fog and shadow functions are copies of shader.wgsl's, so keep them in step.
// The surface is drawn after the solid world, translucent, with depth writes off.

struct Globals { view_proj: mat4x4<f32>, cam: vec4<f32>, right: vec4<f32>, up: vec4<f32>, fwd: vec4<f32>, sun: vec4<f32>, light_vp: mat4x4<f32> };
@group(0) @binding(0) var<uniform> g: Globals;
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_cmp: sampler_comparison;

struct Clock { t: vec4<f32> };
@group(2) @binding(0) var<uniform> clock: Clock;

// Same as shader.wgsl.
const SHADOW_GRID = 4.0;
const ZENITH = vec3<f32>(0.33, 0.40, 0.70);
const HORIZON = vec3<f32>(1.00, 0.80, 0.52);
const SUN_COLOR = vec3<f32>(1.00, 0.70, 0.40);
const AMBIENT_SKY = vec3<f32>(0.50, 0.50, 0.68);
const AMBIENT_GROUND = vec3<f32>(0.36, 0.33, 0.42);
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

// Water. Shallow water is teal and deep water is blue; the blend is set by the depth in blocks.
const SHALLOW = vec3<f32>(0.36, 0.86, 0.84);
const DEEP = vec3<f32>(0.07, 0.33, 0.62);
// Slow fade, so the teal-to-blue gradient spans the sand's 6 to 10 blocks of depth.
const DEPTH_FADE = 0.2;
// The water surface sits this far below the top of its block. Sand tops at the sea line would
// otherwise be exactly level with the water and flicker. Every level of detail shifts by the same
// amount, so the level seams stay closed.
const WATER_DROP = 0.12;

fn sky(d: vec3<f32>) -> vec3<f32> {
    let t = clamp(d.y, 0.0, 1.0);
    let s = max(dot(d, g.sun.xyz), 0.0);
    return mix(HORIZON, ZENITH, pow(t, 0.55)) + SUN_COLOR * pow(s, 5.0) * 0.8;
}

fn fog_mix(lit: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    if (g.cam.w > 0.5) { return under_mix(lit, world); }
    let v = world - g.cam.xyz;
    let dist = length(v);
    var dir = v / dist;
    dir.y = max(dir.y, 0.02) * 0.35;
    let fog = 1.0 - exp(-pow(dist * FOG_DENSITY, 1.35));
    return mix(lit, sky(normalize(dir)), fog);
}

fn shadow(world: vec3<f32>, n: vec3<f32>) -> f32 {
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

// Three travelling waves. Returns the height and its slope along x and z, so the normal is exact.
// Amplitudes are in blocks; the largest total is about 0.15 blocks, under a fifth of a block.
fn wave(p: vec2<f32>, t: f32) -> vec3<f32> {
    var h = 0.0;
    var sx = 0.0;
    var sz = 0.0;
    let k1 = vec2<f32>(0.55, 0.20);
    let a1 = 0.085;
    let ph1 = dot(p, k1) + t * 1.3;
    h += a1 * sin(ph1);
    sx += a1 * k1.x * cos(ph1);
    sz += a1 * k1.y * cos(ph1);
    let k2 = vec2<f32>(-0.31, 0.62);
    let a2 = 0.045;
    let ph2 = dot(p, k2) + t * 1.9;
    h += a2 * sin(ph2);
    sx += a2 * k2.x * cos(ph2);
    sz += a2 * k2.y * cos(ph2);
    let k3 = vec2<f32>(0.93, -0.71);
    let a3 = 0.016;
    let ph3 = dot(p, k3) + t * 2.7;
    h += a3 * sin(ph3);
    sx += a3 * k3.x * cos(ph3);
    sz += a3 * k3.y * cos(ph3);
    return vec3<f32>(h, sx, sz);
}

struct SurfIn { @location(0) pos: vec3<f32>, @location(1) color: vec4<f32> };
struct SurfOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) @interpolate(flat) depth: f32,
    @location(2) normal: vec3<f32>,
    // 1 on water that touches land, 0 on open water. Foam shows only on shore water.
    @location(3) @interpolate(flat) shore: f32,
};

// The colour's red channel carries the seabed depth in blocks (0..255). Each surface cell is one quad,
// so the depth is the same across it. Waves are damped to nothing at the shore, so the edge stays put.
@vertex
fn vs_surface(v: SurfIn) -> SurfOut {
    let depth = round(v.color.r * 255.0);
    let damp = smoothstep(0.5, 2.0, depth);
    let w = wave(v.pos.xz, clock.t.x);
    let p = vec3<f32>(v.pos.x, v.pos.y - WATER_DROP + w.x * damp, v.pos.z);
    var out: SurfOut;
    out.clip = g.view_proj * vec4<f32>(p, 1.0);
    out.world = p;
    out.depth = depth;
    out.shore = step(0.5, v.color.g);
    out.normal = normalize(vec3<f32>(-w.y * damp, 1.0, -w.z * damp));
    return out;
}

@fragment
fn fs_surface(in: SurfOut) -> @location(0) vec4<f32> {
    let t = clock.t.x;
    let k = 1.0 - exp(-max(in.depth, 0.0) * DEPTH_FADE);
    var c = mix(SHALLOW, DEEP, k);
    let sh = mix(1.0, shadow(in.world, vec3<f32>(0.0, 1.0, 0.0)), 0.32);
    let light = dot(AMBIENT_SKY, vec3<f32>(0.45)) + dot(SUN_COLOR, vec3<f32>(0.33)) * max(g.sun.y, 0.15);
    // Near-shore mask: 1 at the coast, fading to 0 by about 4 blocks of water. Open water gets none
    // of the moving detail below, so it stays calm.
    let near = 1.0 - smoothstep(1.5, 4.0, in.depth);
    // Shimmer: a soft, slow brightness drift over the shallows. It is kept low so it reads as light
    // moving, not as stripes.
    let drift = sin(in.world.x * 0.9 + t * 0.7) * sin(in.world.z * 0.8 - t * 0.5);
    c *= 1.0 + 0.015 * drift * (1.0 - k) * near;
    // Caustics: faint light patterns, quantized to quarter blocks so they read as blocks.
    let cell = floor(in.world.xz * 4.0) / 4.0;
    let ca = sin(cell.x * 2.1 + sin(cell.y * 1.3 + t)) * sin(cell.y * 2.3 + sin(cell.x * 1.7 - t * 0.8));
    c += vec3<f32>(0.5, 0.6, 0.5) * pow(max(ca, 0.0), 3.0) * (1.0 - k) * near * 0.05;
    c *= light * sh;
    // Sun glitter from the wave normal. A wide lobe at low strength: a tight one aliases into stripes.
    let n = normalize(in.normal);
    let vd = normalize(g.cam.xyz - in.world);
    let spec = pow(max(dot(reflect(-g.sun.xyz, n), vd), 0.0), 48.0);
    c += SUN_COLOR * spec * 0.35 * near * sh;
    // Foam: a thin, broken line on shore water only, on the first ring of water (depth 1).
    let breakup = 0.55 + 0.45 * sin(in.world.x * 2.3 + t * 1.6) * sin(in.world.z * 1.9 - t * 1.1);
    let foam = clamp((1.0 - smoothstep(1.0, 1.9, in.depth)) * breakup * 0.7 * in.shore, 0.0, 1.0);
    c = mix(c, vec3<f32>(0.92, 0.97, 0.96), foam);
    let alpha = max(mix(0.5, 0.93, k), foam);
    if (g.cam.w > 0.5) {
        // Seen from below: inside Snell's window (about 48.6 degrees from straight up, cos = 1 / 1.33) the sky
        // shows through, dimmed and teal; outside it the surface is a flat bright water colour.
        let dir = normalize(in.world - g.cam.xyz);
        let window = smoothstep(0.64, 0.68, dir.y);
        let outside = UNDER_FOG * 1.5 + vec3<f32>(0.05);
        let seen = mix(outside, sky(dir) * UNDER_TINT * 0.85, window);
        return vec4<f32>(mix(seen, UNDER_FOG, 1.0 - exp(-UNDER_DENSITY * length(in.world - g.cam.xyz))), 0.97);
    }
    return vec4<f32>(fog_mix(c, in.world), alpha);
}

struct PropIn { @location(0) pos: vec3<f32>, @location(1) color: vec4<f32>, @location(2) sway: f32 };
struct PropOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) @interpolate(flat) color: vec4<f32>,
};

// Seagrass leans with the current. `sway` is 0 at a blade's root and 1 at its tip, so the root stays put.
@vertex
fn vs_prop(v: PropIn) -> PropOut {
    let t = clock.t.x;
    let lean = v.sway * (0.16 * sin(t * 1.2 + v.pos.x * 0.8 + v.pos.z * 0.5) + 0.05 * sin(t * 2.7 + v.pos.z * 1.9));
    let p = vec3<f32>(v.pos.x + lean, v.pos.y, v.pos.z + lean * 0.6);
    var out: PropOut;
    out.clip = g.view_proj * vec4<f32>(p, 1.0);
    out.world = p;
    out.color = v.color;
    return out;
}

@fragment
fn fs_prop(in: PropOut) -> @location(0) vec4<f32> {
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    let face = min(u32(in.color.a * 255.0 + 0.5), 5u);
    let n = normals[face];
    let ambient = mix(AMBIENT_GROUND, AMBIENT_SKY, n.y * 0.5 + 0.5) * (1.0 - 0.07 * abs(n.x) - 0.15 * abs(n.z));
    let lit = in.color.rgb * (ambient + SUN_COLOR * max(dot(n, g.sun.xyz), 0.0) * 0.85 * shadow(in.world, n));
    // Props sit under the water, so they take some of its colour.
    let under = mix(lit, DEEP * 1.4, 0.12);
    return vec4<f32>(fog_mix(under, in.world), 1.0);
}

// Light shafts (roadmap U2). Thin camera-facing strips that hang from the surface toward the seabed, angled
// along the sun's refracted direction, added to the frame. They draw only when the eye is underwater: from
// above the vertex stage throws every strip off screen, so a surface view pays for no fragments.
struct ShaftIn { @location(0) top: vec3<f32>, @location(1) p: vec4<f32> };
struct ShaftOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    // x across the strip (-1..1), y along it (0 at the surface, 1 at the bottom).
    @location(1) uv: vec2<f32>,
    @location(2) @interpolate(flat) seed: f32,
};

const SHAFT_COLOR = vec3<f32>(0.55, 0.95, 0.90);

@vertex
fn vs_shaft(v: ShaftIn) -> ShaftOut {
    var out: ShaftOut;
    out.seed = v.p.w;
    out.uv = v.p.xy;
    if (g.cam.w < 0.5) {
        out.clip = vec4<f32>(0.0, 0.0, 2.0, 1.0);
        out.world = v.top;
        return out;
    }
    // Light bends toward the vertical in water, so the shaft leans less than the sun does.
    let d = normalize(vec3<f32>(-g.sun.x * 0.75, -max(g.sun.y, 0.3), -g.sun.z * 0.75));
    let run = v.p.z / -d.y;
    let centre = v.top + d * run * v.p.y;
    var side = cross(d, centre - g.cam.xyz);
    side = side / max(length(side), 1e-4);
    let half = (0.3 + 0.5 * v.p.w) * (1.0 + 0.6 * v.p.y);
    let w = centre + side * v.p.x * half;
    out.world = w;
    out.clip = g.view_proj * vec4<f32>(w, 1.0);
    return out;
}

@fragment
fn fs_shaft(in: ShaftOut) -> @location(0) vec4<f32> {
    let t = clock.t.x;
    let across = 1.0 - in.uv.x * in.uv.x;
    let along = clamp(in.uv.y, 0.0, 1.0);
    let fade = pow(1.0 - along, 1.6);
    let shimmer = 0.65 + 0.35 * sin(t * 0.8 + in.seed * 40.0 + along * 3.0);
    let dist = length(in.world - g.cam.xyz);
    // Fades with distance like the murk does, and away from the eye so a strip never pops in face.
    let reach = exp(-UNDER_DENSITY * dist * 1.5) * smoothstep(1.0, 5.0, dist);
    let sun = smoothstep(0.05, 0.3, g.sun.y);
    let a = across * across * fade * shimmer * reach * sun * 0.28;
    return vec4<f32>(SHAFT_COLOR * a, 1.0);
}
