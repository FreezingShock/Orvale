// Half-resolution sky (sky_half.rs). The sky shader is expensive per pixel (cloud march, stars, aurora), and the
// full-resolution pass paid for every sky pixel. Here the sky is drawn at half width and height, then a composite
// pass puts it over the frame with the same depth rule: only pixels the world left empty take the sky.
//
// Group 0 is the frame's globals (atmosphere.wgsl). Group 1 is the depth buffer, and for the composite the half-res sky.

@group(1) @binding(0) var depth_tex: texture_depth_2d;
@group(1) @binding(1) var sky_tex: texture_2d<f32>;
@group(1) @binding(2) var sky_smp: sampler;

const SKY_DEPTH: f32 = 0.99999;
const UNDER_FOG_SKY = vec3<f32>(0.10, 0.34, 0.42);

struct SkyOut { @builtin(position) clip: vec4<f32>, @location(0) ndc: vec2<f32> };

@vertex
fn vs_sky_half(@builtin(vertex_index) i: u32) -> SkyOut {
    var out: SkyOut;
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - vec2<f32>(1.0, 1.0);
    out.clip = vec4<f32>(p, 1.0, 1.0);
    out.ndc = p;
    return out;
}

// Pixels per radian of the full-resolution view, so stars keep their size on screen (as shader.wgsl's px_per_rad).
fn half_px_per_rad() -> f32 { return 1.0 / max(g.up.w, 0.01) * g.fwd.w * 0.5; }

fn sky_colour(in: SkyOut) -> vec3<f32> {
    let d = normalize(g.fwd.xyz + in.ndc.x * g.right.w * g.right.xyz + in.ndc.y * g.up.w * g.up.xyz);
    if (g.cam.w > 0.5) { return mix(UNDER_FOG_SKY, UNDER_FOG_SKY * 1.5 + vec3<f32>(0.04), clamp(d.y, 0.0, 1.0)); }
    let jitter = fract(sin(dot(in.clip.xy, vec2<f32>(12.9898, 78.233))) * 43758.5453);
    return sky_full(d, half_px_per_rad(), jitter);
}

// Pass 1: the sky into the half-res target. A texel whose four full-res pixels all hold geometry gets the plain
// gradient, not the full sky, so ground frames stay cheap.
@fragment
fn fs_sky_half(in: SkyOut) -> @location(0) vec4<f32> {
    let dims = vec2<i32>(textureDimensions(depth_tex));
    let q = vec2<i32>(in.clip.xy) * 2;
    let a = textureLoad(depth_tex, clamp(q, vec2<i32>(0), dims - vec2<i32>(1)), 0);
    let b = textureLoad(depth_tex, clamp(q + vec2<i32>(1, 0), vec2<i32>(0), dims - vec2<i32>(1)), 0);
    let c = textureLoad(depth_tex, clamp(q + vec2<i32>(0, 1), vec2<i32>(0), dims - vec2<i32>(1)), 0);
    let e = textureLoad(depth_tex, clamp(q + vec2<i32>(1, 1), vec2<i32>(0), dims - vec2<i32>(1)), 0);
    // All four pixels hold geometry: write only the plain gradient (a few ops, no clouds or stars), so the texel is
    // never black and the composite's bilinear filter cannot blend black into the horizon.
    if (max(max(a, b), max(c, e)) < SKY_DEPTH) {
        let d = normalize(g.fwd.xyz + in.ndc.x * g.right.w * g.right.xyz + in.ndc.y * g.up.w * g.up.xyz);
        return vec4<f32>(sky_color(d), 1.0);
    }
    return vec4<f32>(sky_colour(in), 1.0);
}

// Pass 2: over the full-res frame. Pixels with geometry are left alone, the rest take the bilinear half-res sky.
@fragment
fn fs_sky_composite(in: SkyOut) -> @location(0) vec4<f32> {
    let dims = vec2<i32>(textureDimensions(depth_tex));
    let q = clamp(vec2<i32>(in.clip.xy), vec2<i32>(0), dims - vec2<i32>(1));
    if (textureLoad(depth_tex, q, 0) < SKY_DEPTH) { discard; }
    let uv = in.clip.xy / vec2<f32>(dims);
    return textureSampleLevel(sky_tex, sky_smp, uv, 0.0);
}
