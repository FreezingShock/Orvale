// Screen-space god rays: one fullscreen pass, added over the finished frame after the water (godrays.rs).
//
// The sun's screen position comes from the same view_proj as the world, since the sun is a direction at infinity
// (w = 0). From each pixel the pass marches toward the sun and counts the samples that see open sky: the depth
// buffer still holds the far plane there, and the cloud cover along that sample's direction is clear. Trees, terrain
// and buildings block the march through the depth test, and clouds block it through the cloud cover, so the shafts
// come through the gaps and break up at cloud edges, as the old sky shafts did.
//
// The pass does not run under water; the water pass draws its own light shafts there (water.wgsl `fs_shafts`).
//
// Light is only added, never subtracted, so the shade stays blue-purple, never black.
//
// Group 0 is the frame's globals (atmosphere.wgsl). Group 1 is the depth buffer and the pass's parameters.

@group(1) @binding(0) var depth_tex: texture_depth_2d;

struct Params {
    // x: samples per pixel (0 is off, the pass is not run), y: unused, z: the wave clock in seconds, w: strength.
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

    let t = params.p.z;
    let warm = mix(vec3<f32>(1.0, 0.92, 0.78), vec3<f32>(1.0, 0.74, 0.48), 1.0 - smoothstep(0.0, 0.35, sun.y));

    var col = vec3<f32>(0.0);
    {
        // March toward the sun toward the sun, counting samples that see open, cloud-free sky.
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

// ---------------------------------------------------------------- god rays, second version (TERRANE_GODRAYS_V2)
// Three small passes instead of one big march (13 Dec 2026). The shafts are low-frequency light, so they do not need
// the frame's resolution:
//   1. fs_ray_mask, a quarter of the width and height: how much bright, cloud-free sky each texel sees (four depth
//      loads and one cloud-cover look per texel), weighted toward the sun's glow.
//   2. fs_ray_blur, half the width and height: a radial march from each texel toward the sun over that small mask,
//      with samples near the texel weighted more (the classic light-scattering march). A small texture read with
//      bilinear fetches stays in cache, so the march is cheap.
//   3. fs_ray_comp, full size: a soft four-tap upsample of the blur, coloured by the sun and the hour, added to the
//      frame. Strong and golden when the sun is low, faint at noon, gone under overcast.
// Group 2 is the previous step's target (`ray_tex` and `ray_smp`, declared above for the half path).

// The sun's place on screen (uv, origin top left), and whether it is in front of the eye (w > 0).
fn sun_screen() -> vec3<f32> {
    let c = g.view_proj * vec4<f32>(g.sky_sun.xyz, 0.0);
    if (c.w <= 0.0) { return vec3<f32>(0.0, 0.0, -1.0); }
    let ndc = c.xy / c.w;
    return vec3<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5, 1.0);
}

// How golden the hour is for the rays: 1 with the sun low, 0 with it high.
fn ray_golden() -> f32 { return 1.0 - smoothstep(0.06, 0.48, g.sky_sun.y); }

@fragment
fn fs_ray_mask(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let scale = params.q.x;
    let dims = vec2<i32>(textureDimensions(depth_tex));
    let base = frag.xy * scale;
    // Four depth loads spread over the texel's footprint, so thin branches thin the light instead of flickering.
    var sky = 0.0;
    for (var i = 0; i < 4; i++) {
        let o = vec2<f32>(f32(i & 1), f32(i >> 1)) * 0.5 - vec2<f32>(0.25);
        let q = clamp(vec2<i32>(base + o * scale), vec2<i32>(0), dims - vec2<i32>(1));
        sky += select(0.0, 0.25, textureLoad(depth_tex, q, 0) >= SKY_DEPTH);
    }
    if (sky <= 0.0) { return vec4<f32>(0.0); }
    let d = pixel_dir(base, vec2<f32>(dims));
    let open = sky * (1.0 - cloud_cover(d, weather()));
    // The sky near the sun is the source; the open sky farther off adds a little air light.
    let s = max(dot(d, g.sky_sun.xyz), 0.0);
    let glow = 0.22 + 0.78 * pow(s, 6.0);
    return vec4<f32>(open * glow, 0.0, 0.0, 1.0);
}

@fragment
fn fs_ray_blur(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(depth_tex));
    let uv = frag.xy * params.q.y / size;
    let ss = sun_screen();
    if (ss.z < 0.0) { return vec4<f32>(0.0); }
    let sun_uv = ss.xy;
    let aspect = size.x / size.y;
    let dist = length((sun_uv - uv) * vec2<f32>(aspect, 1.0));
    let n = max(u32(params.p.x), 1u);
    // March at most about one and a quarter screen heights toward the sun.
    let reach = min(1.0, 1.25 / max(dist, 1e-4));
    let jitter = ign(frag.xy);
    let decay = 0.972;
    var w = 1.0;
    var sum = 0.0;
    var wsum = 0.0;
    for (var i = 0u; i < n; i++) {
        let f = (f32(i) + jitter) / f32(n) * reach;
        let s = uv + (sun_uv - uv) * f;
        sum += textureSampleLevel(ray_tex, ray_smp, s, 0.0).x * w;
        wsum += w;
        w *= decay;
    }
    return vec4<f32>(sum / wsum, 0.0, 0.0, 1.0);
}

@fragment
fn fs_ray_comp(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let dims = textureDimensions(depth_tex);
    let size = vec2<f32>(dims);
    let uv = frag.xy / size;
    let ss = sun_screen();
    let sun = g.sky_sun.xyz;
    if (ss.z < 0.0 || sun.y < -0.05) { return vec4<f32>(0.0); }
    let ndc_off = max(abs(ss.x * 2.0 - 1.0), abs(ss.y * 2.0 - 1.0));
    let on = (1.0 - smoothstep(1.0, 2.2, ndc_off)) * smoothstep(-0.03, 0.10, sun.y);
    if (on <= 0.0) { return vec4<f32>(0.0); }
    // A soft four-tap tent over the half-size blur: no blocky steps, no grain from the march's jitter.
    let t = 0.75 / vec2<f32>(textureDimensions(ray_tex));
    let r = 0.25 * (textureSampleLevel(ray_tex, ray_smp, uv + vec2<f32>(-t.x, -t.y), 0.0).x
        + textureSampleLevel(ray_tex, ray_smp, uv + vec2<f32>(t.x, -t.y), 0.0).x
        + textureSampleLevel(ray_tex, ray_smp, uv + vec2<f32>(-t.x, t.y), 0.0).x
        + textureSampleLevel(ray_tex, ray_smp, uv + vec2<f32>(t.x, t.y), 0.0).x);
    let aspect = size.x / size.y;
    let dist = length((ss.xy - uv) * vec2<f32>(aspect, 1.0));
    let fall = pow(1.0 - smoothstep(0.0, 1.6, dist), 1.6);
    // A pixel in the world takes a little less than open sky: the shafts lie in the air in front of it.
    let here = textureLoad(depth_tex, vec2<i32>(frag.xy), 0);
    let own = select(0.62, 1.0, here >= SKY_DEPTH);
    let gold = ray_golden();
    let w = weather();
    let clear = (1.0 - overcast() * 0.9) * (1.0 - w.x * 0.8);
    let strength = mix(0.18, 0.95, gold) * params.p.w * clear;
    // A slow drift of brighter and dimmer lanes around the sun, as broken cloud and haze give real shafts.
    let ang = atan2(uv.y - ss.y, (uv.x - ss.x) * aspect);
    let tt = params.p.z;
    let lanes = mix(0.78, 1.0, (0.5 + 0.5 * sin(ang * 23.0 + tt * 0.21)) * (0.5 + 0.5 * sin(ang * 9.0 - tt * 0.15 + 1.3)));
    let warm = mix(vec3<f32>(1.0, 0.92, 0.80), vec3<f32>(1.0, 0.68, 0.40), gold);
    var col = warm * (r * fall * own * on * strength * lanes);
    col += vec3<f32>((ign(frag.xy * 1.7) - 0.5) / 255.0);
    // Over open sky near the sun the frame is already close to white, so added light alone cannot show a shaft. The
    // lanes where a cloud or a ridge blocks the sun are the haze in shadow: they darken the sky a little (alpha is that
    // share; the blend keeps the rest of the frame). Mild, so the sky stays bright and never goes grey.
    let sky_px = select(0.0, 1.0, here >= SKY_DEPTH);
    let dk = clamp((0.55 - r) * 0.6, 0.0, 0.26) * fall * on * clear * gold * sky_px;
    return vec4<f32>(max(col, vec3<f32>(0.0)), dk);
}
