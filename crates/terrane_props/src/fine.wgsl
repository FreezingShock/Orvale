// Fine-voxel props: flat palette colours, face shading, fog into the sky colour, the same look as the block
// shader. The globals, the light, the sky and the fog come from the app's atmosphere.wgsl, which is put in front of
// this file (see `PropLayer::new`), so the plants follow the time of day, the seasons and the haze like the blocks.
// Props do not take shadows or lantern light yet.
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
};

// pos: x, y, z in 1/QUANT of a block from the prop's block cell, and the face direction 0..5 in w.
// color: the palette colour, 0..1 per channel (Unorm8x4).
// origin: the prop's block cell, one per instance.
@vertex
fn vs_prop(@location(0) pos: vec4<u32>, @location(1) color: vec4<f32>, @location(2) origin4: vec4<f32>) -> VOut {
    var out: VOut;
    let origin = origin4.xyz;
    // origin4.w packs the wind sway (0 to 1) and, plus 2, the seasonal flag.
    let seasonal = step(1.5, origin4.w);
    let sway = origin4.w - 2.0 * seasonal;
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
        out.seasonal = 0.0;
        out.cell = 0.0;
        return out;
    }
    local = vec3<f32>(0.5 + (local.x - 0.5) * mix(0.5, 1.0, s), local.y * s, 0.5 + (local.z - 0.5) * mix(0.5, 1.0, s));
    // Wind: the top of the prop leans, more the higher the vertex is, in steps of a voxel so it moves like
    // everything else on the grid. g.sky_time.z is real-time seconds (wrapped).
    let t = g.sky_time.z;
    let gust = sin(t * 1.7 + origin.x * 0.35 + origin.z * 0.23) + 0.5 * sin(t * 3.1 + origin.x * 0.9 - origin.z * 0.6);
    let lean = sway * local.y * local.y * 0.16 * gust;
    let step_ = floor(lean * 10.0 + 0.5) / 10.0;
    local = local + vec3<f32>(step_ * 0.8, 0.0, step_ * 0.6);
    let world = origin + local;
    out.clip = g.view_proj * vec4<f32>(world, 1.0);
    out.world = world;
    out.face = pos.w;
    out.albedo = color.rgb;
    out.seasonal = seasonal;
    out.cell = hash21(origin.xz + 7.0);
    return out;
}

@fragment
fn fs_prop(in: VOut) -> @location(0) vec4<f32> {
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    let n = normals[min(in.face, 5u)];
    var albedo = in.albedo;
    if (in.seasonal > 0.5) { albedo = season_albedo(albedo, max(n.y, 0.0), 0.0, in.cell); }
    let ambient = mix(ambient_ground(), ambient_sky(), n.y * 0.5 + 0.5) * (1.0 - 0.07 * abs(n.x) - 0.15 * abs(n.z));
    let lit = albedo * (ambient + light_color() * max(dot(n, g.sun.xyz), 0.0) * 0.85);
    return vec4<f32>(sky_fog(lit, in.world), 1.0);
}
