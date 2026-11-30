// Sky, fog and atmosphere, shared by every Terrane shader.
// WGSL has no include, so the Rust side puts this file in front of each shader's source. It declares no
// bindings: every shader declares `g` (the globals) itself, and these functions read it.
//
// The sky is a two-colour gradient, shaped by the sun:
// - Rayleigh: the sky brightens toward the sun's side, and the blue is strongest overhead.
// - Mie: a soft forward-scatter halo around the sun, wider and warmer when the sun is low.
// - Dusk: below about 20 degrees of sun height, the band near the horizon on the sun's side turns
//   orange-red, and the sun's own light reddens (it crosses more air).
// - Night: a blue-purple floor, never black (CLAUDE.md, Orvale look).
// Fog takes the sky colour in its own direction, so far ground fades into the horizon, not into grey.
//
// Globals.atmo.xyz is a per-biome tint around (1, 1, 1), set from the camera's biome (see sky.rs).
// Globals.atmo.w is the time in seconds, which drifts the clouds. Globals.sun.w is the cloud quality (0 to 2).

struct Globals { view_proj: mat4x4<f32>, cam: vec4<f32>, right: vec4<f32>, up: vec4<f32>, fwd: vec4<f32>, sun: vec4<f32>, light_vp: mat4x4<f32>, atmo: vec4<f32> };

// The Orvale look's golden hour (flat palette values; docs/game/ORVALE_LOOK.md).
const ZENITH = vec3<f32>(0.33, 0.40, 0.70);
const HORIZON = vec3<f32>(1.00, 0.76, 0.62); // peach at the horizon
const GOLD = vec3<f32>(1.00, 0.84, 0.50); // the gold band above it, and the halo's colour
const SUN_COLOR = vec3<f32>(1.00, 0.70, 0.40);
const SUNSET_BAND = vec3<f32>(0.98, 0.44, 0.32);
const NIGHT_SKY = vec3<f32>(0.12, 0.13, 0.27);
const FOG_DENSITY = 0.00075;

// Sky colour seen along unit direction `d`. Pure function of the sun and the direction, so the fog
// (which asks for the same function) always matches the sky behind it.
fn sky_color(d: vec3<f32>) -> vec3<f32> {
    let sun = g.sun.xyz;
    let t = clamp(d.y, 0.0, 1.0);
    let c = dot(d, sun); // 1 looking at the sun, -1 looking away
    let side = max(c, 0.0);
    let el = sun.y; // sun height: 1 overhead, 0 on the horizon, below 0 after sunset
    let day = smoothstep(-0.12, 0.2, el);
    let dusk = 1.0 - smoothstep(0.0, 0.35, abs(el)); // peaks when the sun touches the horizon

    // Peach at the horizon, gold above it, and the blue only near the top. Air is thicker toward the horizon.
    var base = mix(HORIZON, GOLD, smoothstep(0.0, 0.3, t));
    base = mix(base, ZENITH, smoothstep(0.3, 1.0, t));
    // Rayleigh phase, 1 + cos^2: a sideways brightening of the blue, strongest near the horizon.
    base += ZENITH * 0.06 * (1.0 + c * c) * (1.0 - t) * day;
    // Dusk: the band low on the sun's side goes red-orange.
    let band = clamp(dusk * pow(side, 3.0) * (1.0 - t), 0.0, 1.0);
    base = mix(base, SUNSET_BAND, band * 0.8);
    // Mie halo: a wide warm glow plus a tight core at the sun.
    let halo = pow(side, 6.0) * 0.28 + pow(side, 40.0) * 0.7;
    base += GOLD * halo * (0.6 + 0.8 * dusk) * day;
    // Night: keep a blue-purple floor under the sky, so it never reads as black.
    base = base * (0.25 + 0.75 * day) + NIGHT_SKY * (1.0 - day);
    // Biome tint, then clamp: a pale sky must not overflow the 0..1 range.
    return min(base * g.atmo.xyz, vec3<f32>(1.0));
}

// Fog colour seen from the camera toward `world`. The direction is pulled toward the horizon, so
// the distant ground takes the horizon colour and the silhouettes stay flat.
fn fog_dir(world: vec3<f32>) -> vec3<f32> {
    var dir = normalize(world - g.cam.xyz);
    dir.y = max(dir.y, 0.02) * 0.35;
    return normalize(dir);
}

// Blend a lit surface colour into the sky by distance. Used by every opaque and translucent surface.
fn sky_fog(lit: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    let dist = length(world - g.cam.xyz);
    let fog = 1.0 - exp(-pow(dist * FOG_DENSITY, 1.35));
    return mix(lit, sky_color(fog_dir(world)), fog);
}

// Clouds: a scattered cumulus layer between CLOUD_BASE and CLOUD_TOP (world blocks), raymarched through
// the sky pass. The shape is value noise summed over three octaves, cut by a coverage threshold, so the
// clouds are separate puffs. The sun lights each sample by a short march toward the sun. Clouds are flat
// colours: a sunlit cream and a blue-purple shade, never black.
const CLOUD_BASE = 190.0;
const CLOUD_TOP = 230.0;
const CLOUD_COVER = 0.60; // higher means fewer, smaller clouds
const CLOUD_LIT = vec3<f32>(1.00, 0.93, 0.80);
const CLOUD_SHADE = vec3<f32>(0.56, 0.54, 0.74);

fn cloud_hash(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.yzx + vec3<f32>(33.33));
    return fract((q.x + q.y) * q.z);
}

fn cloud_noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(
        mix(cloud_hash(i), cloud_hash(i + vec3<f32>(1.0, 0.0, 0.0)), u.x),
        mix(cloud_hash(i + vec3<f32>(0.0, 1.0, 0.0)), cloud_hash(i + vec3<f32>(1.0, 1.0, 0.0)), u.x),
        u.y);
    let b = mix(
        mix(cloud_hash(i + vec3<f32>(0.0, 0.0, 1.0)), cloud_hash(i + vec3<f32>(1.0, 0.0, 1.0)), u.x),
        mix(cloud_hash(i + vec3<f32>(0.0, 1.0, 1.0)), cloud_hash(i + vec3<f32>(1.0, 1.0, 1.0)), u.x),
        u.y);
    return mix(a, b, u.z);
}

// Cloud quality comes in Globals.sun.w: 0 off, 1 low (macOS default), 2 high.
// Distance LOD: a cloud sample farther than 700 blocks uses two noise octaves, and past 1400 blocks one.
// Light is marched only for samples nearer than 600 blocks; farther clouds take a flat mid light.
// Low quality uses 6 steps, one light step and at most two octaves. High uses 12 steps, three light steps.
fn cloud_fbm(p: vec3<f32>, octaves: i32) -> f32 {
    var sum = 0.0;
    var amp = 0.5;
    var q = p;
    for (var i = 0; i < octaves; i++) {
        sum += amp * cloud_noise(q);
        q = q * 2.03 + vec3<f32>(1.7, 9.2, 3.1);
        amp *= 0.5;
    }
    return sum;
}

// Cloud density at a world point. Zero outside the layer. The layer drifts with the wind (atmo.w is time).
fn cloud_density(p: vec3<f32>, octaves: i32) -> f32 {
    let height = smoothstep(CLOUD_BASE, CLOUD_BASE + 8.0, p.y) * (1.0 - smoothstep(CLOUD_TOP - 14.0, CLOUD_TOP, p.y));
    if (height <= 0.0) { return 0.0; }
    let drift = g.atmo.w * 1.6;
    let w = vec3<f32>(p.x + drift, p.y, p.z + drift * 0.35);
    // Isotropic puffs about 30 blocks across. The old scale squashed them in y, which read as streaks.
    let n = cloud_fbm(w * 0.03, octaves);
    // A slow mask decides where clouds gather, so the puffs group into a few separate clouds with gaps.
    let mask = smoothstep(0.5, 0.66, cloud_noise(vec3<f32>(w.x * 0.007, 0.0, w.z * 0.007)));
    let puff = smoothstep(CLOUD_COVER, CLOUD_COVER + 0.10, n);
    return puff * mask * 4.0 * height;
}

// The clouds seen along unit direction `d` from the camera, as rgba: rgb is the cloud colour, a is its
// opacity. a is 0 where there is no cloud, and fades with distance into the sky. Quality 0 returns nothing.
fn cloud_view(d: vec3<f32>) -> vec4<f32> {
    let quality = g.sun.w;
    if (quality < 0.5) { return vec4<f32>(0.0); }
    let high = quality > 1.5;
    let ro = g.cam.xyz;
    if (d.y < 0.02) { return vec4<f32>(0.0); }
    let t0 = (CLOUD_BASE - ro.y) / d.y;
    let t1 = (CLOUD_TOP - ro.y) / d.y;
    let a0 = max(min(t0, t1), 0.0);
    let a1 = min(max(t0, t1), 2400.0);
    if (a1 <= a0) { return vec4<f32>(0.0); }
    let steps = select(6, 12, high);
    let step = (a1 - a0) / f32(steps);
    let sun = g.sun.xyz;
    var col = vec3<f32>(0.0);
    var trans = 1.0;
    // Each ray starts at a random point inside its first step (fixed per pixel), which turns the
    // banding on near-horizontal rays into fine grain instead of stripes.
    let jitter = cloud_hash(d * 1000.0);
    for (var i = 0; i < steps; i++) {
        let t = a0 + (f32(i) + jitter) * step;
        let p = ro + d * t;
        var octaves = 3;
        if (t > 700.0) { octaves = 2; }
        if (t > 1400.0) { octaves = 1; }
        if (!high) { octaves = min(octaves, 2); }
        let dens = cloud_density(p, octaves);
        if (dens > 0.001) {
            var light = 0.7;
            if (t < 600.0) {
                let lsteps = select(1, 3, high);
                var ls = 0.0;
                for (var j = 1; j <= lsteps; j++) {
                    ls += cloud_density(p + sun * f32(j) * 9.0, 2);
                }
                light = exp(-ls * 0.5 * 3.0 / f32(lsteps));
            }
            let a = 1.0 - exp(-dens * step * 0.9);
            col += trans * a * mix(CLOUD_SHADE, CLOUD_LIT, light);
            trans *= 1.0 - a;
            if (trans < 0.03) { break; }
        }
    }
    let alpha = 1.0 - trans;
    let far = 1.0 - smoothstep(900.0, 2400.0, a1);
    return vec4<f32>(col / max(alpha, 0.001), alpha * far);
}
