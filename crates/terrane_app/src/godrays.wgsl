// Screen-space god rays: one fullscreen pass, added over the finished frame after the water (godrays.rs).
//
// The sun's screen position comes from the same view_proj as the world, since the sun is a direction at infinity
// (w = 0). From each pixel the pass marches toward the sun and counts the samples that see open sky: the depth
// buffer still holds the far plane there, and the cloud cover along that sample's direction is clear. Trees, terrain
// and buildings block the march through the depth test, and clouds block it through the cloud cover, so the shafts
// come through the gaps and break up at cloud edges, as the old sky shafts did.
//
// Underwater there is no sky to test. The pass draws animated caustic shafts instead: thin bands that run along the
// sun's screen direction, shift with a slow wobble, and are brighter near the top of the screen.
//
// Light is only added, never subtracted, so the shade stays blue-purple, never black.
//
// Group 0 is the frame's globals (atmosphere.wgsl). Group 1 is the depth buffer and the pass's parameters.

@group(1) @binding(0) var depth_tex: texture_depth_2d;

struct Params {
    // x: samples per pixel (0 is off, the pass is not run), y: 1 under water, z: the wave clock in seconds, w: strength.
    p: vec4<f32>,
    // The inverse of view_proj, to turn a pixel into a view direction for the cloud test.
    inv_vp: mat4x4<f32>,
    // x: the pixel scale of the target (1 at full resolution, 2 when the rays are drawn at half). Pixels of the
    // target map to full-resolution pixels through it.
    // y: the pixel scale of the cloud-cover target (4 means a quarter of the width and height), z: 1 when the march
    // reads the cover target (group 3) instead of working the cloud noise out per sample.
    q: vec4<f32>,
};
@group(1) @binding(1) var<uniform> params: Params;

// Cloud cover on a coarse grid, drawn once a frame by fs_cover. The cover is a smooth function of the view direction, so
// the march reads it with a bilinear fetch instead of evaluating the cloud noise at every sample (32 a pixel).
@group(3) @binding(0) var cover_tex: texture_2d<f32>;
@group(3) @binding(1) var cover_smp: sampler;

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

// One-dimensional value noise in 0..1, for the caustic bands.
fn hash1(i: f32) -> f32 {
    return fract(sin(i * 127.1) * 43758.5453);
}
fn vnoise(x: f32) -> f32 {
    let i = floor(x);
    let f = fract(x);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(hash1(i), hash1(i + 1.0), u);
}

// Cloud cover along a view direction: the same shapes as the clouds, one sample per slab, no detail. Cheap enough
// to run once per sample of the march. 0 is clear sky, 1 is solid cloud.
fn cloud_cover(d: vec3<f32>, w: vec4<f32>) -> f32 {
    if (d.y <= 0.015) { return 0.0; }
    let wd = wind();
    let lo = slab_density(d * (1.40 / d.y), 1.0, 1.9, 0.16 + 0.30 * w.x + 0.15 * g.season.w, 1.6, wd, false);
    let mi = slab_density(d * (3.17 / d.y), 3.0, 3.35, 0.10 + 0.32 * w.z, 4.0, wd * 1.6 + 7.0, false);
    return clamp(max(lo, mi * 0.8) * 2.5 + w.w * 0.8, 0.0, 1.0);
}

// The view direction through the pixel at `q` (pixels, origin top left).
fn pixel_dir(q: vec2<f32>, size: vec2<f32>) -> vec3<f32> {
    let ndc = vec2<f32>((q.x / size.x) * 2.0 - 1.0, 1.0 - (q.y / size.y) * 2.0);
    let far = params.inv_vp * vec4<f32>(ndc, 1.0, 1.0);
    return normalize(far.xyz / far.w - g.cam.xyz);
}

@fragment
fn fs_godray(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let ff = frag.xy * params.q.x;
    let dims = textureDimensions(depth_tex);
    let size = vec2<f32>(dims);
    let uv = ff / size;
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
    let t = params.p.z;
    let warm = mix(vec3<f32>(1.0, 0.92, 0.78), vec3<f32>(1.0, 0.74, 0.48), 1.0 - smoothstep(0.0, 0.35, sun.y));

    var col = vec3<f32>(0.0);
    if (underwater) {
        // Caustic shafts: bands across the sun's screen direction, wobbling slowly along it.
        let c0 = (sun_uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(aspect, 1.0);
        let L = select(vec2<f32>(0.0, 1.0), normalize(c0), length(c0) > 1e-3);
        let P = vec2<f32>(-L.y, L.x);
        let pa = (uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(aspect, 1.0);
        let across = dot(pa, P);
        let along = dot(pa, L);
        let wob = (vnoise(along * 2.5 - t * 0.35) - 0.5) * 1.6;
        let band = vnoise(across * 26.0 + wob + t * 0.08);
        let band2 = vnoise(across * 61.0 - wob * 2.0 - t * 0.2);
        let caustic = pow(clamp(band * band2 * 1.8, 0.0, 1.0), 2.0);
        let top = mix(0.35, 1.0, 1.0 - uv.y);
        let k = caustic * top * on * params.p.w * 1.4;
        col = warm * k;
    } else {
        // Above water: march toward the sun, counting samples that see open, cloud-free sky.
        let n = max(u32(params.p.x), 1u);
        // March at most about a screen height toward the sun, so a far sun does not spread the samples thin.
        let reach = min(1.0, 0.9 / max(dist, 1e-4));
        let jitter = ign(ff);
        let w = weather();
        let use_cover = params.q.z > 0.5;

        var open = 0.0;
        for (var i = 0u; i < n; i++) {
            let f = (f32(i) + jitter) / f32(n) * reach;
            let s = uv + (sun_uv - uv) * f;
            let q = clamp(vec2<i32>(s * size), vec2<i32>(0), vec2<i32>(dims) - vec2<i32>(1));
            if (textureLoad(depth_tex, q, 0) >= SKY_DEPTH) {
                var cc = 0.0;
                if (use_cover) {
                    let cuv = (vec2<f32>(q) + 0.5) / (vec2<f32>(textureDimensions(cover_tex)) * params.q.y);
                    cc = textureSampleLevel(cover_tex, cover_smp, cuv, 0.0).x;
                } else {
                    cc = cloud_cover(pixel_dir(vec2<f32>(q) + 0.5, size), w);
                }
                open += 1.0 - cc;
            }
        }
        open /= f32(n);

        // A pixel that is itself in the world still gets a little light (air glow), a pixel in open sky gets the full amount.
        let here = textureLoad(depth_tex, vec2<i32>(ff), 0);
        let own = select(0.4, 1.0, here >= SKY_DEPTH);

        // Streaks: the brightness varies with the angle around the sun, slowly drifting, so the shafts look alive.
        let ang = atan2(dv.y, dv.x);
        let wave_a = 0.5 + 0.5 * sin(ang * 29.0 + t * 0.25);
        let wave_b = 0.5 + 0.5 * sin(ang * 11.0 - t * 0.18 + 1.3);
        let streak = mix(0.7, 1.0, wave_a * wave_b);

        // Falls off with distance from the sun.
        let fall = pow(1.0 - smoothstep(0.0, 1.3, dist), 2.0);
        let k = open * own * fall * on * params.p.w * streak;
        col = warm * k;
    }
    col += vec3<f32>((ign(ff * 1.7) - 0.5) / 255.0);
    return vec4<f32>(max(col, vec3<f32>(0.0)), 1.0);
}

// The cloud cover for the whole screen on a coarse grid (a texel covers `params.q.y` pixels each way). Same function
// the march would call per sample, evaluated once per texel at its centre.
@fragment
fn fs_cover(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(depth_tex));
    let c = cloud_cover(pixel_dir(frag.xy * params.q.y, size), weather());
    return vec4<f32>(c, 0.0, 0.0, 1.0);
}

// Half-resolution rays: the ray target is added to the frame here, bilinear, so the rays stay smooth at the frame's
// size. The target is group 2; group 1 (depth and params) is bound too, for the depth size.
@group(2) @binding(0) var ray_tex: texture_2d<f32>;
@group(2) @binding(1) var ray_smp: sampler;

@fragment
fn fs_godray_up(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(depth_tex));
    return textureSampleLevel(ray_tex, ray_smp, frag.xy / size, 0.0);
}
