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

struct Globals { view_proj: mat4x4<f32>, cam: vec4<f32>, right: vec4<f32>, up: vec4<f32>, fwd: vec4<f32>, sun: vec4<f32>, light_vp: mat4x4<f32>, atmo: vec4<f32> };

// The Orvale look's golden hour (flat palette values; docs/game/ORVALE_LOOK.md).
const ZENITH = vec3<f32>(0.33, 0.40, 0.70);
const HORIZON = vec3<f32>(1.00, 0.80, 0.52);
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

    // Air is thicker toward the horizon, so the horizon colour takes over from the zenith blue.
    var base = mix(HORIZON, ZENITH, pow(t, 0.55));
    // Rayleigh phase, 1 + cos^2: a sideways brightening of the blue, strongest near the horizon.
    base += ZENITH * 0.06 * (1.0 + c * c) * (1.0 - t) * day;
    // Dusk: the band low on the sun's side goes red-orange.
    let band = clamp(dusk * pow(side, 3.0) * (1.0 - t), 0.0, 1.0);
    base = mix(base, SUNSET_BAND, band * 0.8);
    // Mie halo: a wide warm glow plus a tight core at the sun.
    let halo = pow(side, 6.0) * 0.4 + pow(side, 40.0) * 0.9;
    base += SUN_COLOR * halo * (0.6 + 0.8 * dusk) * day;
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
