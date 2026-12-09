// Screen-space god rays: one fullscreen pass, added over the finished frame after the water (godrays.rs).
//
// The sun's screen position comes from the same view_proj as the world, since the sun is a direction at infinity
// (w = 0). From each pixel the pass marches toward the sun and counts the samples that see open sky, where the
// depth buffer still holds the far plane. Trees, terrain and buildings block the march, so the shafts come through
// the gaps between them and fan out from the sun. Clouds are not in the depth buffer, so they do not block the
// shafts yet (a known gap). Underwater there is no sky to test, so the pass draws streaks that radiate from the
// sun's direction instead. Light is only added, never subtracted, so the shade stays blue-purple, never black.
//
// Group 0 is the frame's globals (atmosphere.wgsl). Group 1 is the depth buffer and the pass's parameters.

@group(1) @binding(0) var depth_tex: texture_depth_2d;

struct Params {
    // x: samples per pixel (0 is off, the pass is not run), y: 1 under water, z: the wave clock in seconds, w: strength.
    p: vec4<f32>,
};
@group(1) @binding(1) var<uniform> params: Params;

const SKY_DEPTH: f32 = 0.99999;

@vertex
fn vs_godray(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    // One triangle that covers the screen.
    let x = f32((i << 1u) & 2u);
    let y = f32(i & 2u);
    return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

// Interleaved gradient noise: a fixed per-pixel offset that breaks the sample banding into fine grain.
fn ign(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

@fragment
fn fs_godray(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let dims = textureDimensions(depth_tex);
    let size = vec2<f32>(dims);
    let uv = frag.xy / size;
    let sun = g.sky_sun.xyz;

    // Sun at infinity: w is 0, so only the eye's orientation applies. A non-positive w means it is behind the eye.
    let c = g.view_proj * vec4<f32>(sun, 0.0);
    if (c.w <= 0.0 || sun.y < -0.05) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    let ndc = c.xy / c.w;
    let sun_uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);

    // Distances in screen heights, so the shafts are round on a wide window.
    let aspect = size.x / size.y;
    let dv = (sun_uv - uv) * vec2<f32>(aspect, 1.0);
    let dist = length(dv);

    // Fade out as the sun leaves the screen and as it sets.
    let off = max(abs(ndc.x), abs(ndc.y));
    let on = (1.0 - smoothstep(1.0, 2.2, off)) * smoothstep(-0.03, 0.12, sun.y);
    if (on <= 0.0) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }

    let underwater = params.p.y > 0.5;
    let n = max(u32(params.p.x), 1u);
    // March at most about a screen height toward the sun, so a far sun does not spread the samples thin.
    let reach = min(1.0, 0.9 / max(dist, 1e-4));
    let jitter = ign(frag.xy);

    var open = 0.0;
    for (var i = 0u; i < n; i++) {
        let t = (f32(i) + jitter) / f32(n) * reach;
        let s = uv + (sun_uv - uv) * t;
        let q = clamp(vec2<i32>(s * size), vec2<i32>(0), vec2<i32>(dims) - vec2<i32>(1));
        let d = textureLoad(depth_tex, q, 0);
        open += select(0.0, 1.0, d >= SKY_DEPTH || underwater);
    }
    open /= f32(n);

    // A pixel that is itself in the world still gets a little light (air glow), a pixel in open sky gets the full amount.
    let here = textureLoad(depth_tex, vec2<i32>(frag.xy), 0);
    let own = select(0.4, 1.0, here >= SKY_DEPTH || underwater);

    // Streaks: the brightness varies with the angle around the sun, slowly drifting, so the shafts look alive.
    let ang = atan2(dv.y, dv.x);
    let t = params.p.z;
    let wave_a = 0.5 + 0.5 * sin(ang * 29.0 + t * 0.25);
    let wave_b = 0.5 + 0.5 * sin(ang * 11.0 - t * 0.18 + 1.3);
    let streak = mix(0.7, 1.0, wave_a * wave_b);
    let streak_u = mix(0.35, 1.0, wave_a * wave_b);

    // Falls off with distance from the sun, and the warm colour of the low sun from the sunset palette.
    let fall = pow(1.0 - smoothstep(0.0, select(1.3, 2.4, underwater), dist), 2.0);
    let warm = mix(vec3<f32>(1.0, 0.92, 0.78), vec3<f32>(1.0, 0.74, 0.48), 1.0 - smoothstep(0.0, 0.35, sun.y));

    var k = open * own * fall * on * params.p.w;
    k *= select(streak, streak_u, underwater);
    k *= select(1.0, 0.55, underwater);
    let col = warm * k + vec3<f32>((ign(frag.xy * 1.7) - 0.5) / 255.0);
    return vec4<f32>(max(col, vec3<f32>(0.0)), 1.0);
}
