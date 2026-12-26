// Sky, light and fog, shared by every world shader (blocks, leaves, water, figures).
// WGSL has no include, so the Rust side puts this file in front of each shader's source (see `atmosphere.rs`).
// It declares the globals and their binding; the shaders after it read `g` and call these functions.
//
// Everything here is procedural: no textures. The sky is a gradient shaped by the sun, the night sky is hashed
// stars, a galaxy band and aurora curtains, and the clouds are two raymarched slabs. Shade stays blue-purple:
// no colour this file returns is ever black.
//
// Globals, beyond the camera:
//   sun       the direction the shadows and the direct light come from (the sun by day, the moon by night);
//             w is the strength of that light, 0 to 1
//   sky_sun   the true sun direction (it may be below the horizon); w the cloud quality (0 off, 1 low, 2 high)
//   sky_time  x hour 0-24, y days since the start (wrapped), z seconds of real time (wrapped), w seed offset
//   season    the weight of each of the four seasons (sums to 1)
//   moon      the moon direction; w its phase (0 new, 0.5 full)
//   tint      xyz a per-place tint of the sky and haze around (1, 1, 1); w the haze density scale

struct Globals {
    view_proj: mat4x4<f32>,
    cam: vec4<f32>,
    right: vec4<f32>,
    up: vec4<f32>,
    fwd: vec4<f32>,
    sun: vec4<f32>,
    light_vp: mat4x4<f32>,
    // Each ring's footprint, two vec4 per level: rings[2l] is `lo.xyz, size` and rings[2l+1] is `hi.xyz, 0`.
    rings: array<vec4<f32>, 12>,
    // Lantern lights (xyz, w 1 when filled) and env: x lantern strength, y night (0 day, 1 night).
    lamps: array<vec4<f32>, 16>,
    env: vec4<f32>,
    sky_sun: vec4<f32>,
    sky_time: vec4<f32>,
    season: vec4<f32>,
    moon: vec4<f32>,
    tint: vec4<f32>,
    // Which blocks stop lantern light: one bit per block in a 32-block cube whose corner is grid.xyz (light_grid.rs).
    occ: array<vec4<u32>, 256>,
    grid: vec4<f32>,
    // Wind (xz direction, strength, clock) and touch (four bodies xyz+radius, then the leaf shake xyz+strength): wind.rs.
    wind: vec4<f32>,
    touch: array<vec4<f32>, 5>,
    // The weather (app/weather.rs): x rain, y snow, z overcast, w how wet the open ground is (0 to 1 each).
    weather: vec4<f32>,
    // x rainbow, y snow settled on tops, z lightning flash, w storm.
    wx: vec4<f32>,
    // x lightning bolt azimuth, y bolt shape seed (0 none), z fog bank thickness, w puddle level (app/weather.rs).
    wx2: vec4<f32>,
    // The rain height grid (rain_grid.rs): xy its corner column, z its side, w 1 once packed.
    rain_grid: vec4<f32>,
    // Each column's rain top: the top of its highest solid, leaf or water cell. 16 bits each, two to a u32: bit 14
    // leaves, bit 15 water, 0 open sky.
    rain_top: array<vec4<u32>, 288>,
    // The lighting look (look.rs): x the switch bits, y the moon's light (0 to 1: phase times height).
    look: vec4<f32>,
};
@group(0) @binding(0) var<uniform> g: Globals;

const FOG_DENSITY = 0.00075;
const PI = 3.14159265;
const TAU = 6.2831853;
// The night floor and the shade: blue-purple, never black.
const NIGHT_FLOOR = vec3<f32>(0.10, 0.11, 0.24);
const SHADE = vec3<f32>(0.23, 0.24, 0.42);

// ---------------------------------------------------------------- noise
fn ah11(p: f32) -> f32 { return fract(sin(p * 127.1) * 43758.5453); }
// Integer hashes (PCG) on the exact bits of the input. The old float hashes multiplied the input up and took
// fract, so a GPU that fused `(i + 1) * k` into one rounding gave a corner a different value from each side of
// a cell edge: the noise came out as a patchwork of hard-edged panels. Bits in, bits out: no seams.
fn apcg(v: u32) -> u32 {
    let s = v * 747796405u + 2891336453u;
    let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return (w >> 22u) ^ w;
}
fn aunit(h: u32) -> f32 { return f32(h >> 8u) / 16777216.0; }
// -0.0 and 0.0 are the same corner; give them the same bits.
fn abits2(p: vec2<f32>) -> vec2<u32> { let b = bitcast<vec2<u32>>(p); return select(b, vec2<u32>(0u), b == vec2<u32>(0x80000000u)); }
fn abits3(p: vec3<f32>) -> vec3<u32> { let b = bitcast<vec3<u32>>(p); return select(b, vec3<u32>(0u), b == vec3<u32>(0x80000000u)); }
fn ah21(p0: vec2<f32>) -> f32 {
    let b = abits2(p0);
    return aunit(apcg(b.x ^ apcg(b.y + 0x9e3779b9u)));
}
fn ah31(p0: vec3<f32>) -> f32 {
    let b = abits3(p0);
    return aunit(apcg(b.x ^ apcg(b.y ^ apcg(b.z + 0x9e3779b9u))));
}
fn avn(p: vec2<f32>) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(ah21(i), ah21(i + vec2<f32>(1.0, 0.0)), f.x), mix(ah21(i + vec2<f32>(0.0, 1.0)), ah21(i + 1.0), f.x), f.y);
}
fn afbm(p0: vec2<f32>) -> f32 {
    var s = 0.0;
    var a = 0.5;
    var p = p0;
    for (var i = 0; i < 5; i++) {
        s += a * avn(p);
        p = p * 2.03 + vec2<f32>(1.7, 9.2);
        a *= 0.5;
    }
    return s;
}
fn avn3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(mix(ah31(i), ah31(i + vec3<f32>(1.0, 0.0, 0.0)), f.x), mix(ah31(i + vec3<f32>(0.0, 1.0, 0.0)), ah31(i + vec3<f32>(1.0, 1.0, 0.0)), f.x), f.y),
        mix(mix(ah31(i + vec3<f32>(0.0, 0.0, 1.0)), ah31(i + vec3<f32>(1.0, 0.0, 1.0)), f.x), mix(ah31(i + vec3<f32>(0.0, 1.0, 1.0)), ah31(i + 1.0), f.x), f.y),
        f.z);
}
fn afbm3(p0: vec3<f32>, octaves: i32) -> f32 {
    var s = 0.0;
    var a = 0.5;
    var p = p0;
    for (var i = 0; i < octaves; i++) {
        s += a * avn3(p);
        p = p * 2.02 + vec3<f32>(1.7, 9.2, 3.1);
        a *= 0.5;
    }
    return s;
}

// ---------------------------------------------------------------- weather
// How much cloud covers the sky, from the weather (app/weather.rs). 0 clear to 1 full.
fn overcast() -> f32 { return g.weather.z; }
// The rain top of column (x, z) from the rain grid (rain_grid.rs): the packed 16 bits, or 0xffffffff when the
// column is off the grid (or the grid is not packed yet).
fn rain_top_raw(x: f32, z: f32) -> u32 {
    let side = i32(g.rain_grid.z);
    let gx = i32(floor(x - g.rain_grid.x));
    let gz = i32(floor(z - g.rain_grid.y));
    if (g.rain_grid.w < 0.5 || gx < 0 || gz < 0 || gx >= side || gz >= side) { return 0xffffffffu; }
    let i = u32(gx + gz * side);
    let word = g.rain_top[i / 8u][(i / 2u) % 4u];
    return (word >> ((i & 1u) * 16u)) & 0xffffu;
}
// 1 where the sky reaches point p (nothing stops rain over it), 0 under a roof, a tree or an overhang. Off the
// grid everything counts as open.
fn sky_open(p: vec3<f32>) -> f32 {
    let h = rain_top_raw(p.x, p.z);
    if (h == 0xffffffffu) { return 1.0; }
    return select(0.0, 1.0, p.y >= f32(h & 0x3fffu) - 0.01);
}

// ---------------------------------------------------------------- look switches
// The lighting overhaul's parts, one bit each in g.look.x (look.rs). Off, each part gives back the old look exactly.
const LOOK_NIGHT: u32 = 1u;
const LOOK_GOLDEN: u32 = 2u;
const LOOK_LEAF_GLOW: u32 = 4u;
const LOOK_HAZE: u32 = 8u;
const LOOK_SHOULDER: u32 = 16u;
const LOOK_REFLECT: u32 = 32u;
const LOOK_BAKED: u32 = 64u;
const LOOK_FLICKER: u32 = 128u;
fn look_on(bit: u32) -> bool { return (u32(g.look.x + 0.5) & bit) != 0u; }
fn look_f(bit: u32) -> f32 { return select(0.0, 1.0, look_on(bit)); }
// The moon's light, 0 to 1 (phase times height, app/sky.rs `moon_light`). A full moon high up lights the night; a
// new moon leaves it dark navy.
fn moon_glow() -> f32 { return g.look.y; }

// Soft highlight shoulder (LOOK_SHOULDER): above KNEE the brightest channel eases toward 1 and the others follow in
// proportion, so a strong low sun or a lantern pool keeps its hue instead of clipping to flat yellow-white. Below the
// knee nothing changes. The last step of every lit world surface (`sky_fog`).
const SHOULDER_KNEE = 0.82;
fn shoulder(c: vec3<f32>) -> vec3<f32> {
    let m = max(c.r, max(c.g, c.b));
    if (m <= SHOULDER_KNEE || !look_on(LOOK_SHOULDER)) { return c; }
    let room = 1.0 - SHOULDER_KNEE;
    let eased = SHOULDER_KNEE + room * (1.0 - exp(-(m - SHOULDER_KNEE) / room));
    // Very bright light also loses a little colour, as film and eyes do, so it reads as light and not as paint.
    let k = c * (eased / m);
    let over = clamp((m - 1.0) * 0.5, 0.0, 0.35);
    return mix(k, vec3<f32>(max(k.r, max(k.g, k.b))), over * 0.4);
}

// ---------------------------------------------------------------- light
// How light the sky is: 0 deep night, 1 full day.
fn daylight() -> f32 { return smoothstep(-0.10, 0.22, g.sky_sun.y); }
fn night_amount() -> f32 { return 1.0 - smoothstep(-0.20, 0.02, g.sky_sun.y); }
// How bright the moon is: full moon 1, new moon 0.3 (there is always some light at night).
fn moon_bright() -> f32 { return 0.3 + 0.7 * (1.0 - abs(g.moon.w - 0.5) * 2.0); }

// Time of day from the clock's hour (sky_time.x). Morning runs from dawn to late morning, evening from late
// afternoon to dusk. Both are 0 at midday and at night.
fn morning_light() -> f32 {
    let h = g.sky_time.x;
    return smoothstep(4.5, 6.5, h) * (1.0 - smoothstep(7.5, 11.5, h));
}
fn evening_light() -> f32 {
    let h = g.sky_time.x;
    return smoothstep(15.0, 17.5, h) * (1.0 - smoothstep(18.5, 20.5, h));
}
// 1 in the low-sun hours (morning and evening), 0 at midday.
fn low_light() -> f32 { return max(morning_light(), evening_light()); }
// Sea level, in blocks: the valley mist starts a few blocks above it (see world.rs, SEA).
const MIST_BASE = 47.0;

// Colour of the direct light in `g.sun`: warm low sun, a softer warm high sun, cool moonlight. A high sun
// strikes top faces head on, so it is dimmer and warmer than a white sun would be: that keeps midday inside
// the sunset palette instead of washing pale stone to white. Summer is a little brighter, winter dimmer.
fn light_color() -> vec3<f32> {
    let s = g.sky_sun.y;
    let gold = look_f(LOOK_GOLDEN);
    let season_k = 1.0 + 0.06 * g.season.y - 0.06 * g.season.w;
    // LOOK_GOLDEN: the low sun is stronger and deeper orange (the shoulder keeps it from clipping), the high sun a
    // touch brighter, and in winter the sun runs a little cooler and paler.
    let low_c = mix(vec3<f32>(1.00, 0.62, 0.36), vec3<f32>(1.40, 0.72, 0.34), gold);
    let high_c = mix(vec3<f32>(0.80, 0.66, 0.50), vec3<f32>(0.86, 0.73, 0.57), gold);
    var sun = mix(low_c, high_c, smoothstep(0.04, 0.70, s)) * season_k;
    // Morning and evening: a warmer gold sun, whatever its height. The clock decides, so it still reads as
    // morning at 8:30 when the sun is not yet low.
    let gold_c = mix(vec3<f32>(1.00, 0.74, 0.46), vec3<f32>(1.32, 0.82, 0.44), gold);
    sun = mix(sun, gold_c * season_k, low_light() * mix(0.5, 0.65, gold));
    sun = sun * mix(vec3<f32>(1.0), vec3<f32>(0.93, 0.97, 1.06), g.season.w * gold);
    // LOOK_NIGHT: moonlight is a cooler, clearer blue that casts readable shadows at full moon (its strength in
    // g.sun.w already follows the phase).
    let moon = mix(vec3<f32>(0.42, 0.46, 0.78) * 0.45, vec3<f32>(0.34, 0.42, 0.80) * 0.50, look_f(LOOK_NIGHT)) * moon_bright();
    // Under cloud the sun cools toward a soft lavender (its strength already dims in g.sun.w, frame.rs).
    let lc = mix(moon, sun, smoothstep(-0.04, 0.06, s));
    let lit = mix(lc, vec3<f32>(dot(lc, vec3<f32>(0.33))) * vec3<f32>(0.92, 0.92, 1.08), overcast() * 0.5) * g.sun.w;
    // A cloud-sea realm: the golden-hour sun runs a little warmer and fuller still.
    return lit * mix(vec3<f32>(1.0), vec3<f32>(1.10, 0.95, 0.78), realm_day());
}
// Ambient light from the sky dome and from the ground, by time of day. Night ambient is blue-purple.
fn ambient_sky() -> vec3<f32> {
    let day = daylight();
    let golden = 1.0 - smoothstep(0.05, 0.45, g.sky_sun.y);
    var a = mix(vec3<f32>(0.46, 0.45, 0.64), vec3<f32>(0.56, 0.50, 0.64), golden);
    // In the morning and evening the sky light is a gold mauve, still well clear of black. LOOK_GOLDEN cools it
    // to a lavender, so the warm sun on lit faces stands against cool shade, as in a real low-sun evening.
    let gold = look_f(LOOK_GOLDEN);
    a = mix(a, mix(vec3<f32>(0.62, 0.50, 0.58), vec3<f32>(0.55, 0.48, 0.64), gold), low_light() * mix(0.3, 0.34, gold));
    a = mix(night_sky_ambient(), a, day);
    // Overcast: the sky light goes a little dimmer and cooler, never grey; lightning lights everything for a blink.
    a = mix(a, vec3<f32>(0.44, 0.45, 0.60) * mix(0.55, 1.0, day), overcast() * 0.45);
    // A cloud-sea realm: the sky light is a warm rose-lavender, so shade stays blue-purple but never cold.
    a = mix(a, vec3<f32>(0.62, 0.52, 0.66), realm_day() * 0.55);
    return a * g.tint.xyz + vec3<f32>(0.55, 0.56, 0.80) * g.wx.z * 0.7;
}
fn ambient_ground() -> vec3<f32> {
    let night = mix(SHADE * 0.95, NIGHT_AMBIENT * 0.75 * (0.80 + 0.45 * moon_glow()), look_f(LOOK_NIGHT));
    // The cloud sea bounces warm peach light up from below.
    return mix(mix(night, vec3<f32>(0.42, 0.38, 0.50), daylight()), vec3<f32>(0.56, 0.44, 0.52), realm_day() * 0.6);
}
// Night sky light. LOOK_NIGHT: a deep navy that a full moon lifts, so the night reads as night and the lanterns carry
// the warmth (the old night ambient was nearly dusk-bright). Blue-purple, never black. 17 Dec: 10% darker again
// ("night should be night"), so the warm pools of the light sources carry the night.
const NIGHT_AMBIENT = vec3<f32>(0.19, 0.21, 0.39);
fn night_sky_ambient() -> vec3<f32> {
    return mix(SHADE * 1.15, NIGHT_AMBIENT * (0.80 + 0.45 * moon_glow()), look_f(LOOK_NIGHT));
}

// ---------------------------------------------------------------- block light
// The baked light of the light sources (terrane_core::light flood, one level per vertex, LOOK_BAKED): warm light that
// adds to the sky light, so a lantern lights a dark night instead of only tinting it. `level` is 0 to 1 (level / 15).
// Fire colours by distance: a golden core by the source, flame orange through the pool and a deep ember edge, so a
// pool reads as campfire light. Sources close together never add up: the flood keeps the brightest level per cell.
const BL_EMBER = vec3<f32>(1.00, 0.34, 0.09);
const BL_FLAME = vec3<f32>(1.00, 0.56, 0.22);
const BL_CORE = vec3<f32>(1.00, 0.78, 0.46);
const BL_GAIN = 1.75;
// How much of the light is left `level` steps from full: 0.85 per block, as a fire's pool falls off to the eye (half
// at four blocks, a quarter at eight), with the last level fading to nothing so the pool has no rim.
fn block_light_k(level: f32) -> f32 {
    let steps = (1.0 - level) * 15.0;
    return exp2(-0.2345 * steps) * smoothstep(0.0, 0.14, level);
}
fn block_light_color(level: f32) -> vec3<f32> {
    return mix(mix(BL_EMBER, BL_FLAME, smoothstep(0.12, 0.55, level)), BL_CORE, smoothstep(0.72, 1.0, level));
}
// A slow breathing of fire light (LOOK_FLICKER): two waves crossing the world at different speeds, snapped to the
// texel grid (1/16 block) so it steps like the pixel art. A few percent, never a strobe.
fn light_flicker(world: vec3<f32>) -> f32 {
    if (!look_on(LOOK_FLICKER)) { return 1.0; }
    let p = floor(world * 16.0) / 16.0;
    let t = g.sky_time.z;
    return 1.0 + 0.040 * sin(t * 5.3 + dot(p, vec3<f32>(0.71, 0.37, 0.53)))
        + 0.025 * sin(t * 11.9 + dot(p, vec3<f32>(-0.43, 0.61, 0.29)) * 1.7);
}
// The warm light at a point lit to `level` (0 to 1). g.env.x is the lantern strength by time of day (app/frame.rs):
// strong at night, still a visible warm pool in daylight.
fn block_light(level: f32, world: vec3<f32>) -> vec3<f32> {
    if (level <= 0.003) { return vec3<f32>(0.0); }
    return block_light_color(level) * (block_light_k(level) * BL_GAIN * g.env.x * light_flicker(world));
}

// ---------------------------------------------------------------- seasons
// Recolours the blocks that follow the seasons (green grass, and oak and birch leaves). The baked colour is
// the summer colour. `top` is 1 for an upward face. `leaf` is 1 for foliage, which turns harder in autumn and
// thins in winter. `cell` is a per-block hash, so the change is speckled rather than one flat sheet.
fn season_albedo(rgb: vec3<f32>, top: f32, leaf: f32, cell: f32) -> vec3<f32> {
    let w = g.season;
    let lum = dot(rgb, vec3<f32>(0.3, 0.55, 0.15));
    // Spring: fresher, lighter, a touch yellow.
    let spring = rgb * vec3<f32>(1.08, 1.10, 0.86) + vec3<f32>(0.03, 0.04, 0.0);
    // Autumn: leaves go amber, orange and red by block; grass goes golden olive.
    let pick = fract(cell * 7.13);
    var fall = vec3<f32>(0.93, 0.50, 0.18);
    if (pick < 0.33) { fall = vec3<f32>(0.86, 0.30, 0.16); } else if (pick > 0.72) { fall = vec3<f32>(0.95, 0.72, 0.26); }
    let autumn = mix(mix(rgb, vec3<f32>(0.70, 0.62, 0.30) * (0.7 + lum), 0.6), fall * (0.75 + lum * 0.8), leaf);
    // Winter: tops under snow, sides and leaves frosted and dulled.
    let winter = winter_color(rgb, top, leaf, cell);
    return spring * w.x + rgb * w.y + autumn * w.z + winter * w.w;
}
// Winter only: blocks that keep their own colour all year (the autumn wood) but still take snow in winter.
fn winter_albedo(rgb: vec3<f32>, top: f32, leaf: f32, cell: f32) -> vec3<f32> {
    return mix(rgb, winter_color(rgb, top, leaf, cell), g.season.w);
}
fn winter_color(rgb: vec3<f32>, top: f32, leaf: f32, cell: f32) -> vec3<f32> {
    let lum = dot(rgb, vec3<f32>(0.3, 0.55, 0.15));
    let dull = mix(vec3<f32>(lum), rgb, 0.35) * vec3<f32>(0.92, 0.92, 1.0) + vec3<f32>(0.05, 0.05, 0.09);
    let snow = vec3<f32>(0.93, 0.95, 1.0) * (0.96 + 0.04 * cell);
    return mix(dull, snow, max(top, leaf * 0.55));
}
// Extra holes in leaves in winter (bare branches): the share of leaf texels to drop.
fn winter_thin() -> f32 { return 0.30 * g.season.w; }

// ---------------------------------------------------------------- sky
// The sky's colour along unit direction `d`, without stars, clouds or the sun disc. Cheap: the fog calls it for
// every far fragment, so the fog always matches the sky behind it.
fn sky_color(d: vec3<f32>) -> vec3<f32> {
    if (realm_on()) {
        // The realm's golden day eases into the ordinary twilight and night sky as its sun sinks (stars, moon, aurora
        // are drawn over it by sky_base as everywhere).
        return mix(sky_color_world(d), min(realm_sky(d) * g.tint.xyz, vec3<f32>(1.0)), daylight());
    }
    return sky_color_world(d);
}
fn sky_color_world(d: vec3<f32>) -> vec3<f32> {
    let sun = g.sky_sun.xyz;
    let w = g.season;
    let el = sun.y;
    let t = clamp(d.y, 0.0, 1.0);
    let c = dot(d, sun);
    let side = max(c, 0.0);
    let day = daylight();
    let dusk = 1.0 - smoothstep(0.0, 0.32, abs(el + 0.03));
    let zen = vec3<f32>(0.33, 0.46, 0.78) * w.x + vec3<f32>(0.24, 0.42, 0.82) * w.y + vec3<f32>(0.36, 0.40, 0.70) * w.z + vec3<f32>(0.48, 0.55, 0.76) * w.w;
    let hor = vec3<f32>(0.86, 0.88, 0.86) * w.x + vec3<f32>(0.80, 0.88, 0.94) * w.y + vec3<f32>(1.0, 0.80, 0.62) * w.z + vec3<f32>(0.90, 0.90, 0.94) * w.w;
    let gold = vec3<f32>(1.0, 0.84, 0.54);
    let band = vec3<f32>(0.98, 0.44, 0.32);
    var base = mix(hor, zen, pow(t, 0.5));
    base += zen * 0.08 * (1.0 + c * c) * (1.0 - t) * day;
    // Golden hour: the low sky warms up as the sun gets low, and the top goes lavender.
    let golden = 1.0 - smoothstep(0.05, 0.5, el);
    base = mix(base, mix(vec3<f32>(1.0, 0.76, 0.62), gold, smoothstep(0.0, 0.3, t)), golden * (1.0 - smoothstep(0.2, 0.8, t)) * day);
    base = mix(base, mix(base, vec3<f32>(0.55, 0.48, 0.78), 0.6), golden * smoothstep(0.3, 1.0, t) * day * 0.6);
    // Dusk band on the sun's side, and the pink belt opposite it.
    base = mix(base, band, clamp(dusk * pow(side, 2.5) * (1.0 - t) * 1.1, 0.0, 1.0) * 0.85);
    let anti = max(-c, 0.0);
    base = mix(base, vec3<f32>(0.86, 0.58, 0.70), dusk * anti * smoothstep(0.0, 0.15, t) * (1.0 - smoothstep(0.15, 0.4, t)) * 0.45);
    // Mie halo around the sun.
    // Bit 64: the offline sky export (sky_export.rs) keeps the tight glow for the sun's own picture. Never set in play.
    var halo = pow(side, 60.0);
    if (sky_diag(64u)) { halo = 0.0; }
    base += gold * (pow(side, 8.0) * 0.35 + halo * 0.8) * (0.5 + 0.9 * dusk) * smoothstep(-0.12, 0.05, el);
    // Night: a blue-purple floor, a little brighter near the horizon (airglow).
    var night = mix(vec3<f32>(0.13, 0.15, 0.30), NIGHT_FLOOR * 0.85, pow(t, 0.6));
    night += vec3<f32>(0.06, 0.04, 0.10) * (1.0 - t);
    // LOOK_NIGHT: a darker navy night, lifted a little by the moon, so lanterns and stars stand out.
    night = night * mix(1.0, 0.76 + 0.16 * moon_glow(), look_f(LOOK_NIGHT));
    // Twilight: deep indigo with a last ember line on the sun's side.
    let tw = smoothstep(-0.30, -0.05, el) * (1.0 - day);
    let twc = mix(vec3<f32>(0.30, 0.24, 0.46), vec3<f32>(0.16, 0.16, 0.36), t) + vec3<f32>(0.55, 0.28, 0.30) * pow(side, 3.0) * (1.0 - t) * 1.2;
    var col = mix(night, twc, tw);
    col = mix(col, base, day);
    // Overcast and rain: the sky flattens toward a soft slate lavender, a little darker the harder it rains.
    let ov = overcast();
    let slate = mix(vec3<f32>(0.16, 0.17, 0.30), vec3<f32>(0.67, 0.60, 0.76), day) * (1.0 - 0.18 * g.weather.x - 0.2 * g.wx.w);
    col = mix(col, mix(slate, slate * vec3<f32>(1.16, 1.0, 0.90), 1.0 - t), ov * 0.72);
    col += vec3<f32>(0.50, 0.52, 0.78) * g.wx.z * (0.5 + 0.5 * t);
    return min(col * g.tint.xyz, vec3<f32>(1.0));
}

// Fog: the surface fades into the sky colour in its own direction, flattened toward the horizon so far hills
// read as silhouettes. The haze is thicker in some places (tint.w).
fn sky_fog(lit: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    let v = world - g.cam.xyz;
    let dist = length(v);
    var dir = v / dist;
    dir.y = max(dir.y, 0.02) * 0.35;
    // Rain and snow thicken the air, so far hills fade sooner behind a veil of weather.
    let wx_fog = 1.0 + 2.4 * g.weather.x + 3.0 * g.weather.y + 0.5 * overcast();
    let fog = 1.0 - exp(-pow(dist * FOG_DENSITY * g.tint.w * wx_fog, 1.35));
    // Valley mist: in the morning, only the low ground far off takes a little mist, which burns off by late morning.
    // It is the sky colour, so it reads as haze. Higher ground and near ground stay clear, so the far view keeps its colour.
    let low = 1.0 - smoothstep(MIST_BASE + 4.0, MIST_BASE + 14.0, world.y);
    let mist = morning_light() * 0.14 * low * smoothstep(50.0, 160.0, dist);
    var amount = 1.0 - (1.0 - fog) * (1.0 - mist);
    var fogc = sky_color(normalize(dir));
    // Looking steeply down, the horizontal part of `dir` shrinks to nothing, so the flattening above makes its heading
    // swing through every compass point (and straight up at the exact nadir) inside a few pixels. In a cloud-sea realm,
    // where the fog is thick even on the ground underfoot, that drew a dark blue dot with a rainbow tail wherever the
    // eye looked straight down. Past 80 degrees down the colour eases to the one for a fixed heading; it is a blend of
    // colours, so it has no point where it can break. Anything shallower is untouched.
    let steep = smoothstep(0.03, 0.18, length(dir.xz));
    if (steep < 1.0) {
        fogc = mix(sky_color(normalize(vec3<f32>(0.35, dir.y, 0.0))), fogc, steep);
    }
    if (look_on(LOOK_HAZE)) {
        // Aerial depth (LOOK_HAZE): a little more haze over distance, warm and light-filled toward the sun, cooler and
        // bluer away from it. Still the sky's own colour family, so far hills keep reading as silhouettes.
        // A morning fog bank (g.wx2.z) is haze of its own: the aerial haze steps back so the two never stack into white.
        let bank = 1.0 - 0.8 * clamp(g.wx2.z, 0.0, 1.0);
        let day = daylight() * (1.0 - overcast() * 0.7) * bank;
        let sunward = max(dot(v / dist, g.sky_sun.xyz), 0.0);
        let glow = pow(sunward, 6.0) * (0.07 + 0.18 * low_light()) + pow(sunward, 32.0) * 0.12;
        fogc = fogc + light_color() * glow * day;
        fogc = mix(fogc, fogc * vec3<f32>(0.90, 0.96, 1.08), (1.0 - sunward) * 0.35 * day);
        let extra = 1.0 - exp(-pow(dist * FOG_DENSITY * 0.30 * g.tint.w, 1.6));
        amount = 1.0 - (1.0 - amount) * (1.0 - extra * (0.6 + 0.4 * day) * bank);
    }
    if (realm_on()) {
        // A cloud-sea realm is foggy and golden: more haze, thickest low where the island dips into the cloud, and
        // anything under the cloud tops is swallowed by the cloud's own colour.
        let top = g.look.w;
        let low_mist = 1.0 - smoothstep(top - 30.0, top + 70.0, world.y);
        amount = 1.0 - (1.0 - amount) * (1.0 - 0.30 * smoothstep(40.0, 300.0, dist) - 0.55 * low_mist);
        let sunward = max(dot(v / dist, g.sky_sun.xyz), 0.0);
        fogc = fogc + vec3<f32>(1.0, 0.72, 0.38) * pow(sunward, 5.0) * 0.16 * smoothstep(20.0, 400.0, dist) * daylight();
        let sub = 1.0 - smoothstep(top - 70.0, top + 4.0, world.y);
        fogc = mix(fogc, vec3<f32>(0.92, 0.72, 0.72), sub * 0.55);
        amount = 1.0 - (1.0 - amount) * (1.0 - 0.85 * sub);
    }
    var fogged = mix(lit, sky_shown(fogc), amount);
    // Morning fog banks (weather.rs `fog`): a few steps along the ray through low, patchy cloud-of-mist.
    if (g.wx2.z > 0.001) {
        let b = fog_bank(g.cam.xyz, world, v / dist, dist);
        fogged = mix(fogged, b.rgb, b.a);
    }
    return shoulder(fogged);
}


// ---------------------------------------------------------------- cloud-sea realm
// A realm is a place with a sky of its own (the app sets g.look.z to 1 there; look.w is the height of the cloud tops). Its
// look: a golden-hour sun standing clear of the horizon, a honey-and-rose sky, fog, and a sea of fluffy cumulus
// all around and below, so the ground floats in cloud. Everything is procedural; the sky, the fog and the water's
// reflections all read `realm_sky`, so they agree.
fn realm_on() -> bool { return g.look.z > 0.5; }
fn realm_k() -> f32 { return select(0.0, 1.0, g.look.z > 0.5); }
// 1 in a realm by day, fading out as its sun sets.
fn realm_day() -> f32 { return realm_k() * daylight(); }
// How thick the cloud sea is, in blocks, from its base up to the tops (the tops stand between 0.42 and 1.0 of it).
const DECK_THICK = 96.0;

fn realm_sky(d: vec3<f32>) -> vec3<f32> {
    let sun = g.sky_sun.xyz;
    let t = clamp(d.y, 0.0, 1.0);
    let c = max(dot(d, sun), 0.0);
    // The season tints the golden hour: peach and cherry-rose in spring, honey and clear blue in summer, deep amber in
    // autumn, pearl and lilac in winter.
    let w = g.season;
    let hor = vec3<f32>(1.00, 0.82, 0.66) * w.x + vec3<f32>(1.00, 0.82, 0.48) * w.y + vec3<f32>(1.00, 0.76, 0.46) * w.z + vec3<f32>(0.98, 0.84, 0.78) * w.w;
    let mid = vec3<f32>(0.98, 0.70, 0.74) * w.x + vec3<f32>(0.98, 0.68, 0.56) * w.y + vec3<f32>(0.97, 0.60, 0.56) * w.z + vec3<f32>(0.86, 0.70, 0.82) * w.w;
    let zen = vec3<f32>(0.58, 0.58, 0.86) * w.x + vec3<f32>(0.46, 0.52, 0.86) * w.y + vec3<f32>(0.50, 0.46, 0.76) * w.z + vec3<f32>(0.52, 0.56, 0.84) * w.w;
    var col = mix(hor, mid, smoothstep(0.0, 0.26, t));
    col = mix(col, zen, smoothstep(0.20, 0.95, t) * 0.92);
    // Away from the sun the sky cools toward rose-lavender; toward it, it floods gold.
    col = mix(col, col * vec3<f32>(0.92, 0.88, 1.02), (1.0 - c) * 0.35);
    col += vec3<f32>(1.0, 0.76, 0.42) * (pow(c, 3.0) * 0.16 + pow(c, 20.0) * 0.26 + pow(c, 160.0) * 0.50);
    return col;
}

// Density (0 to 1) of the cloud sea at p. The surface is a field of wide swells (the tops stand between 0.42 and 1.0 of
// DECK_THICK above `base`), worn into puffs by 3D noise, so every cloud has a rounded, lit top and a soft flank.
fn deck_density(p: vec3<f32>, base: f32, detail: bool) -> f32 {
    let t = g.sky_time.z;
    let q = p.xz * 0.0052 + vec2<f32>(t * 0.00002, t * 0.00001);
    let m = avn(q) * 0.55 + avn(q * 2.1 + vec2<f32>(3.3, 1.7)) * 0.30 + avn(q * 4.3 + vec2<f32>(9.1, 5.2)) * 0.15;
    let s = base + DECK_THICK * (0.42 + 0.58 * smoothstep(0.25, 0.70, m));
    var bub = (avn3(p * vec3<f32>(0.06, 0.08, 0.06) + vec3<f32>(t * 0.25, 0.0, t * 0.10)) - 0.5) * 1.5;
    if (detail) { bub += (avn3(p * 0.17 + vec3<f32>(1.7, 4.2, 9.1)) - 0.5) * 0.70; }
    return clamp((s - p.y) / 18.0 + bub, 0.0, 1.0);
}

// The cloud sea along d, seen from the eye: rgb premultiplied, a coverage. Rays at or just above the horizon take the
// same march at a hair below it, so the sea reaches the horizon and rises into the sky as a bank of cloud.
fn realm_deck(d: vec3<f32>, jitter: f32) -> vec4<f32> {
    let fade = 1.0 - smoothstep(0.0, 0.09, d.y);
    if (fade <= 0.0) { return vec4<f32>(0.0); }
    let top = g.look.w;
    let base = top - DECK_THICK;
    var dd = d;
    dd.y = min(dd.y, -0.0025);
    dd = normalize(dd);
    let t0 = max((g.cam.y - top) / -dd.y, 0.0);
    let t1 = (g.cam.y - base) / -dd.y;
    let hazec = sky_shown(sky_color(normalize(vec3<f32>(dd.x, 0.0, dd.z))));
    if (t0 > 3200.0) { return vec4<f32>(hazec * fade, fade); }
    let len = min(t1 - t0, 70.0 + t0 * 0.55);
    if (len <= 0.0) { return vec4<f32>(0.0); }
    let n = 24;
    let dt = len / f32(n);
    // By day the sun lights the sea; once it has set, the moon does (or a high sky light when the moon is down).
    let nd = night_amount();
    var l = g.sky_sun.xyz;
    if (l.y < 0.0) {
        l = g.moon.xyz;
        if (l.y < 0.05) { l = normalize(vec3<f32>(0.3, 0.8, 0.2)); }
    }
    let phase = pow(max(dot(dd, l), 0.0), 5.0);
    let w = g.season;
    let warm = vec3<f32>(1.12, 0.92, 0.68) * w.x + vec3<f32>(1.16, 0.94, 0.62) * w.y + vec3<f32>(1.16, 0.86, 0.54) * w.z + vec3<f32>(1.06, 0.94, 0.82) * w.w;
    let shade = vec3<f32>(0.58, 0.44, 0.72) * w.x + vec3<f32>(0.52, 0.42, 0.70) * w.y + vec3<f32>(0.54, 0.38, 0.62) * w.z + vec3<f32>(0.50, 0.48, 0.76) * w.w;
    // Moonlit sea: deep indigo shade, a pale silver-blue top (the full moon lifts it), never black.
    let moon_k = 0.75 + 0.5 * moon_glow();
    let warm_c = mix(warm, vec3<f32>(0.58, 0.64, 0.98) * moon_k, nd);
    let shade_c = mix(shade, vec3<f32>(0.20, 0.20, 0.42), nd);
    let rim_c = mix(vec3<f32>(1.0, 0.74, 0.42), vec3<f32>(0.62, 0.68, 1.0) * moon_k, nd);
    var acc = vec3<f32>(0.0);
    var trans = 1.0;
    for (var i = 0; i < n; i++) {
        let t = t0 + (f32(i) + jitter) * dt;
        let p = g.cam.xyz + dd * t;
        let den = deck_density(p, base, true);
        if (den > 0.01) {
            // How much sun reaches this puff: two samples toward the sun through the cloud in front of it.
            let s1 = deck_density(p + l * 14.0, base, false);
            let s2 = deck_density(p + l * 36.0, base, false);
            let lit = exp(-(s1 * 1.1 + s2 * 0.9) * 1.5);
            let hgt = clamp((p.y - base) / DECK_THICK, 0.0, 1.0);
            var c = mix(shade_c, warm_c, clamp(lit * (0.35 + 0.65 * hgt) + 0.05 * hgt, 0.0, 1.0));
            // The silver (here golden) lining: thin edges glow when the sun is behind them.
            c += rim_c * phase * lit * (1.0 - den) * 0.9;
            let hz = 1.0 - exp(-pow(t * 0.0009 * g.tint.w, 1.35));
            c = mix(c, hazec, hz);
            let a = 1.0 - exp(-den * dt * 0.16);
            acc += trans * a * c;
            trans *= 1.0 - a;
            if (trans < 0.03) { break; }
        }
    }
    return vec4<f32>(acc * fade, (1.0 - trans) * fade);
}

// The realm's whole sky along d: the gradient and sun above, the cloud sea over everything near the horizon.
fn realm_sky_full(d: vec3<f32>, px: f32, jitter: f32) -> vec3<f32> {
    var col: vec3<f32>;
    if (d.y < 0.0) {
        col = sky_below(d);
    } else {
        col = sky_finish(sky_apply(sky_base(d, px, jitter), sky_clouds(d, jitter, 1)), d, px, jitter);
    }
    let dk = realm_deck(d, jitter);
    return col * (1.0 - dk.a) + dk.xyz;
}

// ---------------------------------------------------------------- night sky
// Star coordinates: the star sphere turns about the pole with the hour and the year.
fn sky_rot(d: vec3<f32>) -> vec3<f32> {
    let a = g.sky_time.x / 24.0 * TAU + g.sky_time.y / 96.0 * TAU;
    let ca = cos(a);
    let sa = sin(a);
    return vec3<f32>(d.x * ca - d.z * sa, d.y, d.x * sa + d.z * ca);
}
// One star per cell, jittered. Brightness follows a power law: many faint stars, a few bright ones.
// Each star lives in one cell, but its glow can reach over the cell wall. Summing the cell it is in and the
// neighbours on the near side keeps a star whole at every wall: before, a star lying near a wall was cut off
// at that wall, so the lattice showed as straight clipped edges across the stars.
// Fast-path bounds. STAR_EPS is a quarter of one 8-bit step; the sky's tone curve has slope at most 1.1, so a skipped
// star changes a pixel by well under one step. STAR_REACH_PX: 2.24 * 1.49 * exp(-0.5 d^2) < STAR_EPS at d = 4.1 px.
const STAR_EPS = 0.00098;
// g.grid.w packs the night sky switches (app/frame.rs): bit 0 the fast path (TERRANE_STARS_FAST), bits 1-4 the
// TERRANE_SKY_DIAG mask that drops one part for GPU cost splits only (1 galaxy, 2 star layers, 4 constellations,
// 8 aurora). Never set in play.
fn sky_fast() -> bool { return (u32(g.grid.w) & 1u) != 0u; }
fn sky_diag(bit: u32) -> bool { return ((u32(g.grid.w) >> 1u) & bit) != 0u; }
const STAR_REACH_PX = 4.1;
fn star_layer(p: vec3<f32>, sc: f32, dens: f32, gain: f32, px: f32) -> vec3<f32> {
    let q = p * sc;
    let base = floor(q);
    // Step toward the nearer side on each axis: the cells whose stars can reach this point.
    let dir = select(vec3<f32>(-1.0), vec3<f32>(1.0), fract(q) > vec3<f32>(0.5));
    var col = vec3<f32>(0.0);
    // Fast path (g.grid.w, TERRANE_STARS_FAST, on by default): skip work that cannot reach this pixel. A star sits
    // 0.1-0.9 into its cell, so a neighbour across an axis is at least (wall distance + 0.1) cells away on that
    // axis. Past STAR_REACH_PX the brightest possible star adds under STAR_EPS to the pixel, so that neighbour is
    // skipped without a hash. The same bound per star (with its own magnitude) skips the twinkle and tint work.
    let fast = sky_fast();
    let f = fract(q);
    let wall = select(f, vec3<f32>(1.0) - f, f > vec3<f32>(0.5));
    let reach = STAR_REACH_PX * sc / px;
    var skip = 0;
    if (fast) {
        if (wall.x + 0.1 >= reach) { skip |= 1; }
        if (wall.y + 0.1 >= reach) { skip |= 2; }
        if (wall.z + 0.1 >= reach) { skip |= 4; }
    }
    for (var k = 0; k < 8; k++) {
        if ((k & skip) != 0) { continue; }
        let off = vec3<f32>(f32(k & 1), f32((k >> 1) & 1), f32((k >> 2) & 1)) * dir;
        let cell = base + off;
        let id = cell + g.sky_time.w;
        let r = ah31(id);
        if (r > dens) { continue; }
        let pos = vec3<f32>(ah31(id + 1.7), ah31(id + 3.1), ah31(id + 5.3)) * 0.8 + 0.1;
        let dd = length(q - (cell + pos)) / sc * px;
        // Past STAR_REACH_PX not even the brightest star reaches the pixel: skip its magnitude too.
        if (fast && dd > STAR_REACH_PX) { continue; }
        let mag = pow(ah31(id + 7.7), 9.0);
        let b = (0.04 + 2.2 * mag) * gain;
        let core = exp(-dd * dd * (1.6 - 1.1 * mag));
        // Largest twinkle is 1 + 0.35 * 1.4; tint is at most 1.
        if (fast && core * b * 1.49 < STAR_EPS) { continue; }
        let tw = 1.0 + 0.35 * sin(g.sky_time.z * (1.5 + ah31(id + 2.0) * 5.0) + r * 60.0) * (0.4 + mag);
        let t = ah31(id + 9.0);
        var tint = vec3<f32>(0.95, 0.94, 1.0);
        if (t < 0.15) { tint = vec3<f32>(0.70, 0.78, 1.0); } else if (t > 0.85) { tint = vec3<f32>(1.0, 0.80, 0.62); }
        col += tint * core * b * tw;
    }
    return col;
}
fn seg_dist(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - ba * h);
}
// Constellations: coarse cells, about one in six holds a figure of 4 to 7 bright stars joined by faint lines.
fn constellations(p: vec3<f32>, px: f32) -> vec3<f32> {
    var col = vec3<f32>(0.0);
    let sc = 4.0;
    let cid = floor(p * sc);
    let fast = sky_fast();
    let reach_cos = cos(min(0.16 + 12.0 / px, 3.0));
    for (var ox = -1; ox <= 1; ox++) {
        for (var oy = -1; oy <= 1; oy++) {
            for (var oz = -1; oz <= 1; oz++) {
                let id = cid + vec3<f32>(f32(ox), f32(oy), f32(oz)) + g.sky_time.w;
                // Fast path: the cheap position tests first, the hash only for cells that pass them. Every star
                // of a figure lies within 0.155 rad of its centre (0.11 * sqrt 2 on the tangent plane), and the
                // widest glow, exp(-0.45 d) * 0.16, is under STAR_EPS past 12 px.
                if (fast) {
                    let c0 = (id - g.sky_time.w + 0.5) / sc;
                    let l0 = length(c0);
                    if (abs(l0 - 1.0) > 0.35 || dot(p, c0) < reach_cos * l0) { continue; }
                }
                if (ah31(id + 40.0) > 0.16) { continue; }
                var center = (id - g.sky_time.w + 0.5) / sc;
                if (abs(length(center) - 1.0) > 0.35) { continue; }
                center = normalize(center);
                let u = normalize(cross(center, vec3<f32>(0.3, 1.0, 0.2)));
                let v = cross(center, u);
                var prev = vec3<f32>(0.0);
                let count = 3.0 + floor(ah31(id + 50.0) * 4.0);
                for (var k = 0; k < 7; k++) {
                    let fk = f32(k);
                    if (fk > count) { break; }
                    let o = vec2<f32>(ah31(id + fk * 3.1 + 1.0), ah31(id + fk * 5.7 + 2.0)) * 2.0 - 1.0;
                    let sp = normalize(center + (u * o.x + v * o.y) * 0.11);
                    let dd = acos(clamp(dot(p, sp), -1.0, 1.0)) * px;
                    let br = 0.7 + 0.6 * ah31(id + fk * 9.0);
                    col += vec3<f32>(1.0, 0.97, 0.90) * exp(-dd * dd * 0.35) * br * 1.1 + vec3<f32>(0.7, 0.75, 1.0) * exp(-dd * 0.45) * br * 0.12;
                    if (k > 0) {
                        let l = seg_dist(p, prev, sp) * px;
                        let near = min(dd, acos(clamp(dot(p, prev), -1.0, 1.0)) * px);
                        col += vec3<f32>(0.75, 0.78, 1.0) * smoothstep(1.2, 0.2, l) * 0.10 * smoothstep(4.0, 7.0, near);
                    }
                    prev = sp;
                }
            }
        }
    }
    return col;
}
// Stars, the galaxy band and constellations. `px` is pixels per radian on screen, so stars stay pin-points.
fn stars(d: vec3<f32>, vis: f32, px: f32) -> vec3<f32> {
    if (vis <= 0.001) { return vec3<f32>(0.0); }
    let p = sky_rot(d);
    let axis = normalize(vec3<f32>(0.35, 0.55, 0.76));
    let b = dot(p, axis);
    let ea = normalize(cross(axis, vec3<f32>(0.0, 1.0, 0.0)));
    let eb = cross(axis, ea);
    // The band's longitude. atan2 jumps by 2 pi across its cut (a meridian of the sky), and the noise
    // sampled at lon jumped with it: that was the hard vertical seam. So the noise is sampled on a circle
    // (cos, sin of lon) in 3D, which is continuous all the way round.
    let lon = atan2(dot(p, ea), dot(p, eb));
    let cl = cos(lon);
    let sl = sin(lon);
    let band = exp(-b * b * 22.0);
    let core_g = exp(-b * b * 60.0) * exp(-(1.0 - cos(lon - 1.2)) * 1.6);
    // Fast path: past |b| 0.6 the band is under 4e-4 (a tenth of an 8-bit step), and past |b| 0.28 the dust
    // lane is too, so their noise is skipped there.
    let fast = sky_fast();
    var col = vec3<f32>(0.0);
    if ((!fast || abs(b) < 0.6) && !sky_diag(1u)) {
        let n = afbm3(vec3<f32>(cl * 3.0, sl * 3.0, b * 9.0) + vec3<f32>(3.0), 5);
        var dust = 0.0;
        if (!fast || abs(b) < 0.28) {
            dust = smoothstep(0.42, 0.72, afbm3(vec3<f32>(cl * 6.0, sl * 6.0, b * 26.0) + vec3<f32>(11.0), 5)) * exp(-b * b * 90.0);
        }
        var gal = mix(vec3<f32>(0.30, 0.26, 0.52), vec3<f32>(0.80, 0.66, 0.78), n) * band * (0.30 + 0.7 * n) + vec3<f32>(1.0, 0.85, 0.75) * core_g * 0.35;
        gal *= 1.0 - dust * 0.8;
        col = gal * 1.1;
    }
    if (!sky_diag(2u)) {
        col += star_layer(p, 60.0, 0.35, 1.0, px);
        col += star_layer(p, 140.0, 0.45 + band * 0.5, 0.6, px);
        col += star_layer(p, 300.0, 0.40 + band * 0.5, 0.45, px);
    }
    if (!sky_diag(4u)) { col += constellations(p, px); }
    return col * vis * smoothstep(-0.01, 0.25, d.y);
}
// Aurora: curtains hanging in a high layer, rippling with time. Every night differs; stronger in winter.
// `jitter` (0..1 per pixel) shifts the slices so they blend instead of showing as stripes.
fn aurora(d: vec3<f32>, vis: f32, steps: i32, jitter: f32) -> vec3<f32> {
    if (vis <= 0.001 || d.y <= 0.0) { return vec3<f32>(0.0); }
    let w = g.season;
    let night_id = floor(g.sky_time.y + g.sky_time.x / 24.0 + 0.5) + g.sky_time.w;
    var strength = 0.35 + 0.65 * ah11(night_id * 1.37);
    strength *= 0.6 + 0.25 * w.w + 0.15 * w.z;
    var col = vec3<f32>(0.0);
    let n = f32(steps);
    let clock = g.sky_time.z;
    for (var i = 0; i < steps; i++) {
        let fi = (f32(i) + jitter) * 24.0 / n;
        let h = 1.0 + fi * 0.06;
        var q = d.xz * (h / max(d.y, 0.03)) * 0.35;
        q += vec2<f32>(clock * 0.01, 0.0);
        let ripple = avn(q * vec2<f32>(0.6, 0.2) + vec2<f32>(0.0, clock * 0.05)) * 2.0;
        var curtain = abs(sin(q.x * 1.1 + ripple + afbm(q * 0.5 + night_id) * 3.0));
        curtain = pow(1.0 - curtain, 7.0);
        // Fast path: this slice adds at most curtain * 9.72 / n (colour <= 1, fold <= 1) before strength and vis,
        // and the tone curve has slope <= 1.1. Below STAR_EPS / n the whole aurora moves by under STAR_EPS, so
        // the fold noise is skipped.
        if (sky_fast() && curtain * strength * vis * 10.7 < STAR_EPS) { continue; }
        let fold = smoothstep(0.25, 0.75, afbm(q * 0.8 + vec2<f32>(night_id, clock * 0.02)));
        let a = curtain * fold * (1.0 - fi / 24.0);
        var c = mix(vec3<f32>(0.25, 1.0, 0.62), vec3<f32>(0.35, 0.80, 1.0), smoothstep(6.0, 14.0, fi));
        c = mix(c, vec3<f32>(0.95, 0.45, 0.85), smoothstep(14.0, 23.0, fi));
        col += c * a * 0.09 * 24.0 / n;
    }
    return col * strength * vis * smoothstep(0.0, 0.2, d.y) * 4.5;
}
// The moon disc, lit by its phase, with blue earthshine on the dark side and a soft halo. `a` is its coverage.
struct Moon { col: vec3<f32>, a: f32 };
fn moon_disc(d: vec3<f32>) -> Moon {
    var out: Moon;
    let m = g.moon.xyz;
    let c = dot(d, m);
    let x = acos(clamp(c, -1.0, 1.0));
    let r = 0.022;
    out.col = vec3<f32>(0.0);
    out.a = 0.0;
    if (x < r) {
        var up = vec3<f32>(0.0, 1.0, 0.0);
        if (abs(m.y) > 0.99) { up = vec3<f32>(1.0, 0.0, 0.0); }
        let u = normalize(cross(up, m));
        let v = cross(m, u);
        let q = vec2<f32>(dot(d, u), dot(d, v)) / sin(r);
        let z = sqrt(max(1.0 - dot(q, q), 0.0));
        let ph = g.moon.w;
        let lit = dot(vec3<f32>(q, z), vec3<f32>(sin(ph * TAU), 0.0, -cos(ph * TAU)));
        let l = smoothstep(-0.05, 0.08, lit);
        let maria = 0.85 + 0.15 * afbm(q * 4.0 + 7.0);
        out.col = mix(vec3<f32>(0.20, 0.20, 0.38), vec3<f32>(0.98, 0.95, 0.86) * maria, l);
        out.a = smoothstep(r, r * 0.92, x);
    }
    // Glow in three layers: a bright rim hugging the disc, a soft corona, and a wide faint wash of moonlit sky.
    let halo = exp(-x * x * 2400.0) * 0.60 + exp(-x * x * 250.0) * 0.40 + exp(-x * x * 14.0) * 0.16;
    out.col += vec3<f32>(0.6, 0.62, 0.85) * halo * moon_bright() * (1.0 - out.a);
    return out;
}

// ---------------------------------------------------------------- clouds
// Weather: a slow random walk over the days picks the cloud mix, so every day looks different.
// x cumulus, y cirrus, z altocumulus, w overcast.
fn weather() -> vec4<f32> {
    let t = g.sky_time.y + g.sky_time.x / 24.0 + g.sky_time.w * 0.37;
    let w = g.season;
    let cum = avn(vec2<f32>(t * 0.45, 1.3));
    let cir = avn(vec2<f32>(t * 0.38, 7.9));
    let alt = avn(vec2<f32>(t * 0.52, 4.1));
    let ovc = smoothstep(0.62, 0.9, avn(vec2<f32>(t * 0.3, 12.7))) * (0.5 + 0.6 * w.w + 0.2 * w.x);
    // The weather model's cloud (app/weather.rs) builds the cumulus up and lays the overcast sheet over it.
    let ov = overcast();
    return vec4<f32>(mix(cum, 0.95, ov * 0.7), cir * (1.0 - ov * 0.6), mix(alt, 0.9, ov * 0.5), max(ovc, ov * 0.95));
}
fn wind() -> vec3<f32> {
    let c = g.sky_time.z;
    return vec3<f32>(c * 0.02, 0.0, c * 0.008);
}
fn cloud_tones(lit: f32, day: f32) -> vec3<f32> {
    let low = 1.0 - smoothstep(0.0, 0.35, g.sky_sun.y);
    let lc = mix(vec3<f32>(1.0, 0.95, 0.86), vec3<f32>(1.0, 0.70, 0.52), low);
    let sc = mix(vec3<f32>(0.64, 0.65, 0.82), vec3<f32>(0.56, 0.47, 0.68), low);
    var cc = mix(sc, lc, lit);
    // Rain clouds: heavier, blue-purple bellies (never grey-black), lit from inside by lightning.
    cc = mix(cc, mix(vec3<f32>(0.36, 0.36, 0.52), vec3<f32>(0.66, 0.66, 0.78), lit), (g.weather.x * 0.6 + g.wx.w * 0.3) * (1.0 - lit * 0.3));
    let night_c = (vec3<f32>(0.20, 0.21, 0.38) + vec3<f32>(0.14, 0.14, 0.20) * lit)
        * mix(1.0, 0.62 + 0.25 * moon_glow(), look_f(LOOK_NIGHT));
    return mix(night_c, cc, day) + vec3<f32>(0.6, 0.6, 0.85) * g.wx.z * 0.8;
}
// Density of one slab at point p (sky units: the low slab starts 1.0 above the eye).
fn slab_density(p: vec3<f32>, base: f32, top: f32, cover: f32, scale: f32, wd: vec3<f32>, detail: bool) -> f32 {
    let h = (p.y - base) / (top - base);
    if (h < 0.0 || h > 1.0) { return 0.0; }
    let prof = smoothstep(0.0, 0.15, h) * smoothstep(1.0, 0.45, h);
    let q = p * scale + wd;
    let shape = avn3(q * 0.35) * 0.65 + avn3(q * 0.7) * 0.35;
    var d = shape * prof - (1.0 - cover);
    if (d <= 0.0) { return 0.0; }
    if (detail) { d -= (afbm3(q * 2.2, 3) - 0.5) * 0.35; }
    return clamp(d * 4.0, 0.0, 1.0);
}
fn clouds_at(p: vec3<f32>, w: vec4<f32>, wd: vec3<f32>, detail: bool) -> f32 {
    let lo = slab_density(p, 1.0, 1.9, 0.16 + 0.30 * w.x + 0.15 * g.season.w, 1.6, wd, detail);
    let mid = slab_density(p, 3.0, 3.35, 0.10 + 0.32 * w.z, 4.0, wd * 1.6 + 7.0, detail);
    return max(lo, mid * 0.8);
}
// Raymarched clouds along d: rgb is premultiplied colour, a the coverage.
fn vol_clouds(d: vec3<f32>, day: f32, w: vec4<f32>, steps: i32, light_steps: i32, jitter: f32) -> vec4<f32> {
    if (d.y <= 0.015) { return vec4<f32>(0.0); }
    let wd = wind();
    let t0 = 1.0 / d.y;
    let t1 = min(3.35 / d.y, 40.0);
    let dt = (t1 - t0) / f32(steps);
    var trans = 1.0;
    var acc = vec3<f32>(0.0);
    var l = g.sky_sun.xyz;
    if (l.y < -0.05) { l = normalize(vec3<f32>(0.3, 0.8, 0.2)); }
    let phase = 1.0 + 2.2 * pow(max(dot(d, l), 0.0), 8.0);
    for (var i = 0; i < steps; i++) {
        let t = t0 + (f32(i) + jitter) * dt;
        let p = d * t;
        let den = clouds_at(p, w, wd, true);
        if (den > 0.01) {
            var sh = 0.0;
            for (var j = 1; j <= light_steps; j++) {
                sh += clouds_at(p + l * 0.12 * f32(j), w, wd, false);
            }
            sh *= 3.0 / f32(max(light_steps, 1));
            let light = exp(-sh * 1.3);
            let hgt = clamp((p.y - 1.0) / 0.9, 0.0, 1.0);
            let c = cloud_tones(clamp(light * phase * (0.55 + 0.45 * hgt), 0.0, 1.0), day);
            let a = 1.0 - exp(-den * dt * 6.0);
            acc += trans * a * c;
            trans *= 1.0 - a;
            if (trans < 0.03) { break; }
        }
    }
    let fade = smoothstep(0.015, 0.2, d.y);
    return vec4<f32>(acc * fade, (1.0 - trans) * fade);
}
// A rainbow after rain: the primary bow at 42 degrees from the point opposite the sun, red outside, and a faint
// secondary at 51 with its colours turned round. Soft and see-through, in the sunset palette's warm-to-violet run.
fn bow_band(x: f32) -> vec3<f32> {
    // x 0 inner (violet) to 1 outer (red).
    let r = smoothstep(0.55, 0.95, x);
    let gg = 1.0 - abs(x - 0.5) * 2.2;
    let b = 1.0 - smoothstep(0.05, 0.45, x);
    return max(vec3<f32>(r * 1.0 + gg * 0.25, gg * 0.85 + r * 0.35, b * 0.95 + gg * 0.1), vec3<f32>(0.0));
}
fn rainbow(d: vec3<f32>) -> vec3<f32> {
    let k = g.wx.x * smoothstep(0.02, 0.12, g.sky_sun.y);
    if (k <= 0.001 || d.y < -0.02) { return vec3<f32>(0.0); }
    let a = acos(clamp(dot(d, -g.sky_sun.xyz), -1.0, 1.0));
    let p1 = (a - 0.700) / 0.040;
    let p2 = (0.935 - a) / 0.050;
    var c = vec3<f32>(0.0);
    if (p1 > 0.0 && p1 < 1.0) { c += bow_band(p1) * smoothstep(0.0, 0.2, p1) * smoothstep(1.0, 0.8, p1) * 0.30; }
    if (p2 > 0.0 && p2 < 1.0) { c += bow_band(p2) * smoothstep(0.0, 0.2, p2) * smoothstep(1.0, 0.8, p2) * 0.10; }
    // Inside the bow the sky is a touch brighter (Alexander's band is darker between the two).
    if (a < 0.70) { c += vec3<f32>(0.03, 0.03, 0.04) * smoothstep(0.45, 0.70, a); }
    return c * k * smoothstep(-0.02, 0.10, d.y);
}

// The full sky along d, for the sky pass: gradient, stars, galaxy, aurora, moon, sun and clouds. Light shafts are
// screen-space now (godrays.wgsl), so the sky does not draw them.
// `px` is pixels per radian; `jitter` breaks up cloud banding (0..1, per pixel).
fn sky_full(d: vec3<f32>, px: f32, jitter: f32) -> vec3<f32> {
    if (realm_on()) { return realm_sky_full(d, px, jitter); }
    if (d.y < 0.0) { return sky_below(d); }
    return sky_finish(sky_apply(sky_base(d, px, jitter), sky_clouds(d, jitter, 1)), d, px, jitter);
}
// Below the horizon the world covers the sky; any gap shows the horizon colour, a little darker.
fn sky_below(d: vec3<f32>) -> vec3<f32> {
    return sky_shown(sky_color(normalize(vec3<f32>(d.x, 0.0, d.z)))) * mix(1.0, 0.9, smoothstep(0.0, -0.3, d.y));
}
// The sky under the clouds: gradient, stars, aurora, moon and sun (sharp, per pixel).
fn sky_base(d: vec3<f32>, px: f32, jitter: f32) -> vec3<f32> {
    let night = night_amount();
    let q = g.sky_sun.w;
    var col = sky_color(d);
    col += stars(d, night, px);
    var aurora_steps = 12;
    if (q > 1.5) { aurora_steps = 24; }
    if (!sky_diag(8u)) { col += aurora(d, night, aurora_steps, jitter) * g.tint.xyz; }
    let mo = moon_disc(d);
    let moon_up = smoothstep(-0.02, 0.03, g.moon.y);
    let lum = dot(mo.col, vec3<f32>(0.333));
    col = mix(col, mo.col, mo.a * moon_up * mix(smoothstep(0.4, 0.8, lum), 1.0, night));
    col += mo.col * (1.0 - mo.a) * moon_up * night;
    let sun = g.sky_sun.xyz;
    var sd = smoothstep(0.9990, 0.9993, dot(d, sun));
    var sun_c = mix(vec3<f32>(1.0, 0.97, 0.86), vec3<f32>(1.0, 0.55, 0.30), 1.0 - smoothstep(0.0, 0.25, sun.y));
    var sun_k = 1.15;
    if (realm_on()) {
        // The whole sun, large and soft-edged, standing well clear of the horizon, with a warm corona.
        sd = smoothstep(0.9978, 0.9987, dot(d, sun));
        sun_c = vec3<f32>(1.0, 0.90, 0.62);
        sun_k = 2.2;
    }
    // Bit 32: the offline sky export (sky_export.rs) saves the disc as its own picture. Never set in play.
    if (!sky_diag(32u)) { col = mix(col, sun_c * sun_k, sd * smoothstep(-0.03, 0.0, d.y)); }
    return col;
}
// Every cloud layer along d as one affine step on the colour behind it: out = behind * a + rgb. The layers only mix
// toward their own tones, so they compose into this form exactly, and the result depends on d and the globals alone.
// That is what lets the cloud cache (cloud_cache.rs) keep it per direction.
fn sky_clouds(d: vec3<f32>, jitter: f32, step_mul: i32) -> vec4<f32> {
    if (d.y <= 0.01) { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
    let day = daylight();
    let w = weather();
    let q = g.sky_sun.w;
    // flat_clouds: two mixes, first the cirrus (m) toward a, then the overcast sheet (o) toward b.
    let fade = smoothstep(0.01, 0.22, d.y);
    let wd = wind().xz;
    let p = d.xz / d.y * 0.5 + wd * 0.25;
    let n = afbm(vec2<f32>(p.x * 0.6, p.y * 4.0) + vec2<f32>(afbm(p * 1.5) * 1.5, 0.0));
    let m = smoothstep(0.55, 0.85, n) * w.y * 0.55 * fade;
    let o = w.w * smoothstep(0.0, 0.15, d.y) * (0.75 + 0.25 * afbm(d.xz / d.y * 0.8 + wd)) * 0.85;
    let ca = cloud_tones(0.9, day) * 1.03;
    let cb = cloud_tones(0.45, day) * 0.92;
    var k = (1.0 - m) * (1.0 - o);
    var c = ca * m * (1.0 - o) + cb * o;
    if (q > 0.5) {
        var steps = 20;
        var lsteps = 2;
        if (q > 1.5) { steps = 40; lsteps = 3; }
        let v = vol_clouds(d, day, w, steps * step_mul, lsteps, jitter);
        k = k * (1.0 - v.a);
        c = c * (1.0 - v.a) + v.xyz;
    }
    return vec4<f32>(c, k);
}
fn sky_apply(col: vec3<f32>, cl: vec4<f32>) -> vec3<f32> { return col * cl.w + cl.xyz; }
// After the clouds: rainbow, bolt, the shoulder and the floor.
fn sky_finish(c0: vec3<f32>, d: vec3<f32>, px: f32, jitter: f32) -> vec3<f32> {
    var col = c0;
    col += rainbow(d);
    if (g.wx2.y > 0.0) { col += lightning_bolt(d, px); }
    col = sky_curve(col);
    // Half a step of 8-bit dither, so the long smooth gradients of the galaxy and aurora do not band.
    col += vec3<f32>((jitter - 0.5) / 255.0);
    return max(col, SKY_FLOOR);
}
// A gentle shoulder so bright cores do not clip, then a floor that keeps the darkest sky off black. Everything that
// stands for the sky takes it (the sky above, below the horizon, and the colour far things fog into): when only the
// upper sky did, a hard line showed at the horizon and far hills were paler than the sky behind them.
const SKY_FLOOR = vec3<f32>(0.05, 0.055, 0.12);
fn sky_curve(c: vec3<f32>) -> vec3<f32> { return c / (1.0 + c * 0.18) * 1.1; }
fn sky_shown(c: vec3<f32>) -> vec3<f32> { return max(sky_curve(c), SKY_FLOOR); }

// ---------------------------------------------------------------- water light
// Shared by the world, the water, the figures and the props (one copy, as for the sky).
// g.cam.w is 0 while the eye is in air. Under the water it is the height of the surface over the eye (terrane_core
// player `water_top`), so the fog and the light on the bed follow lakes at any level, not only the sea.

// ---------------------------------------------------------------- water palette
// One set of water tints for every part of the look: the surface's streaks and cascades, a river's spray, the wet lens
// and the rain rings all take these, so a fall, a pool and the lens drops read as the same water.
const WATER_PALE = vec3<f32>(0.62, 0.90, 0.98);
// The body of the water: what it scatters shallow and deep, and what a block of it takes out per channel. The surface
// (water.wgsl) shows these as they are; underwater fog is the same water seen from inside (a darker share of them and a
// gentler extinction), so crossing the surface changes the light, not the water. `TERRANE_WATER_UNITE=off` (g.grid.w
// bit 5) gives back the separate underwater constants.
const WATER_SHALLOW = vec3<f32>(0.30, 0.80, 0.80);
const WATER_DEEP = vec3<f32>(0.06, 0.30, 0.58);
const WATER_ABSORB = vec3<f32>(0.20, 0.060, 0.048);
const WATER_FOAM = vec3<f32>(0.95, 0.98, 1.0);

// Rings spreading from rain drops on still water (the surface pass uses it too) or a puddle: one drop per cell of a 0.7-block grid, each at its
// own moment, its ring growing and fading over half a second. Pixel-snapped so it reads as art, not a smear.
fn rain_rings(p0: vec2<f32>, t: f32) -> f32 {
    let p = floor(p0 * 16.0) / 16.0;
    var a = 0.0;
    for (var k = 0; k < 2; k++) {
        let q = p / 0.7 + vec2<f32>(f32(k) * 0.37, f32(k) * 0.61);
        let id = floor(q);
        let f = fract(q);
        let h = ah21(id + f32(k) * 13.1);
        let phase = fract(t * 1.6 + h * 7.0);
        let c = vec2<f32>(ah21(id + 2.3), ah21(id + 5.9)) * 0.6 + 0.2;
        let d = length(f - c);
        let r = phase * 0.45;
        a = max(a, (1.0 - smoothstep(0.0, 0.05, abs(d - r))) * (1.0 - phase));
    }
    return a;
}

// Underwater fog colours: sunlit shallows, the deep, and the floor the light never drops under at night. Turquoise to
// blue with depth, blue-purple at night, never black.
const UNDER_FOG_OLD = vec3<f32>(0.11, 0.40, 0.46);
const UNDER_DEEP_OLD = vec3<f32>(0.06, 0.17, 0.36);
const UNDER_NIGHT = vec3<f32>(0.035, 0.045, 0.115);
// What the water takes out per block of path, per channel: red fades first, so far things turn teal, then blue.
const UNDER_EXT_OLD = vec3<f32>(0.080, 0.036, 0.028);
fn water_unite() -> bool { return ((u32(g.grid.w) >> 5u) & 1u) == 0u; }
fn under_fog_c() -> vec3<f32> { return select(UNDER_FOG_OLD, mix(WATER_DEEP, WATER_SHALLOW, 0.45) * 0.60, water_unite()); }
fn under_deep_c() -> vec3<f32> { return select(UNDER_DEEP_OLD, WATER_DEEP * 0.60, water_unite()); }
fn under_ext_c() -> vec3<f32> { return select(UNDER_EXT_OLD, WATER_ABSORB * 0.40, water_unite()); }

// How much daylight reaches the water, from the frame's sun and sky (about 1 at noon, small at night).
fn water_daylight() -> f32 {
    return clamp(dot(ambient_sky(), vec3<f32>(0.45)) + dot(light_color(), vec3<f32>(0.33)) * max(g.sun.y, 0.15), 0.0, 1.6);
}

// The colour of the water itself around the eye, looking along `dir`, for a point `deep` blocks under the surface.
fn under_color(dir: vec3<f32>, deep: f32) -> vec3<f32> {
    let eye_deep = max(g.cam.w - g.cam.y, 0.0);
    let fall = exp(-0.04 * (eye_deep + deep) * 0.5);
    var c = mix(under_deep_c(), under_fog_c(), fall) * water_daylight();
    // Brighter toward the lit surface, darker toward the depths.
    c *= 0.8 + 0.45 * smoothstep(-0.6, 0.9, dir.y);
    return max(c, UNDER_NIGHT);
}

// The underwater view of a lit point: the water between the eye and the point takes its light per channel and adds
// its own colour. A point above the surface (seen up through it) only pays for the water part of the path.
fn under_mix(lit: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    let v = world - g.cam.xyz;
    let dist = length(v);
    let dir = v / max(dist, 1e-4);
    var path = dist;
    if (dir.y > 1e-3) {
        path = min(dist, max(g.cam.w - g.cam.y, 0.0) / dir.y);
    }
    let trans = exp(-under_ext_c() * path);
    return lit * trans + under_color(dir, max(g.cam.w - world.y, 0.0)) * (vec3<f32>(1.0) - trans);
}

fn wh21(p: vec2<f32>) -> vec2<f32> {
    let a = sin(vec2<f32>(dot(p, vec2<f32>(127.1, 311.7)), dot(p, vec2<f32>(269.5, 183.3)))) * 43758.5453;
    return fract(a);
}

// Caustics: the bright net the waves focus onto the bed, 0 to 1 in four flat steps. Cell edges of a drifting Voronoi
// grid, about one cell a block, snapped to the 16-per-block texel grid so the light sits on the block art as pixels.
// `p` is the point on the surface the light came down through (world x and z), `t` the wave clock.
fn water_caustic(p: vec2<f32>, t: f32) -> f32 {
    let q = (floor(p * 16.0) + vec2<f32>(0.5)) / 16.0;
    let u = q * 1.1 + 0.3 * vec2<f32>(sin(q.y * 0.9 + t * 0.6), sin(q.x * 0.8 - t * 0.5));
    let c = floor(u);
    var f1 = 9.0;
    var f2 = 9.0;
    for (var dz = -1; dz <= 1; dz++) {
        for (var dx = -1; dx <= 1; dx++) {
            let id = c + vec2<f32>(f32(dx), f32(dz));
            let h = wh21(id);
            let o = vec2<f32>(0.5) + 0.4 * sin(vec2<f32>(t * 0.8, t * 0.7) + 6.2832 * h);
            let d = length(id + o - u);
            f2 = select(min(f2, d), f1, d < f1);
            f1 = min(f1, d);
        }
    }
    let e = clamp(1.0 - (f2 - f1) * 5.0, 0.0, 1.0);
    return floor(e * e * 3.99) / 3.0;
}

// Where light that reaches `world` came down through the surface at height `top`: along the sun, bent toward
// straight down by the water (refraction, index 1.33).
fn water_entry(world: vec3<f32>, top: f32) -> vec2<f32> {
    let s = normalize(vec3<f32>(g.sun.x / 1.33, max(g.sun.y, 0.2), g.sun.z / 1.33));
    return world.xz + s.xz / s.y * max(top - world.y, 0.0);
}

// ---------------------------------------------------------------- wind and touch (wind.rs)
// Gusts: bands that travel along the wind, two wavelengths so they do not look like one ripple. 0 (calm air) to 1.
// A field is swept by a visible wave. g.wind is (direction x, direction z, strength, the wind's clock).
fn wind_gust(p: vec2<f32>) -> f32 {
    let t = g.wind.w;
    let along = dot(p, g.wind.xy);
    let across = dot(p, vec2<f32>(-g.wind.y, g.wind.x));
    // The front bends a little across the wind, so a gust is an arc and not a ruler line.
    let a = sin(along * 0.11 - t * 1.6 + 0.9 * sin(across * 0.05));
    let b = sin(along * 0.27 - t * 2.4 + 1.7 * sin(across * 0.13 + 1.0));
    return max(smoothstep(0.3, 1.0, a), 0.6 * smoothstep(0.45, 1.0, b));
}

// How far the wind and the bodies near a plant push its tip, in blocks along x and z, for a plant of full height and
// full sway at `anchor` (its cell). The result is not yet scaled by height; vs_prop does that. The body push is
// away from each body's feet, strongest under it and gone at its radius (touch[i] = feet xyz, radius).
fn wind_lean(anchor: vec3<f32>, phase: f32) -> vec2<f32> {
    var o = vec2<f32>(0.0);
    let w = g.wind.z;
    if (w > 0.0) {
        let gust = wind_gust(anchor.xz);
        let flutter = sin(g.wind.w * 6.0 + phase * 6.283) * 0.03;
        o = g.wind.xy * (0.05 + 0.34 * gust) * w + vec2<f32>(-g.wind.y, g.wind.x) * flutter * gust * w;
    }
    return o;
}

// Bodies' push on a plant at `anchor`: xz is the push away from the bodies, y how flat they press it (0 to 1).
fn touch_push(anchor: vec3<f32>) -> vec3<f32> {
    var o = vec3<f32>(0.0);
    for (var i = 0u; i < 4u; i = i + 1u) {
        let b = g.touch[i];
        if (b.w <= 0.0) { break; }
        let d = anchor.xz + vec2<f32>(0.5) - b.xz;
        let dy = anchor.y - b.y;
        if (dy < -1.5 || dy > 1.5) { continue; }
        let r = length(d);
        let k = 1.0 - smoothstep(0.1, b.w, r);
        if (k <= 0.0) { continue; }
        let away = d / max(r, 0.05);
        o = vec3<f32>(o.x + away.x * k, max(o.y, k), o.z + away.y * k);
    }
    return o;
}

// How a leaf card moves: a slow lean with the wind, a small tremble, and after a hit on a tree a fast rattle that
// dies down with distance from the hit and with time. Cards only: leaf blocks' own faces stay put, so no seams open.
fn leaf_motion(p: vec3<f32>) -> vec3<f32> {
    var o = vec3<f32>(0.0);
    let w = g.wind.z;
    if (w > 0.0) {
        let gust = wind_gust(p.xz);
        let s = sin(g.wind.w * 2.3 + p.x * 0.9 + p.z * 0.7 + p.y * 0.5);
        o = vec3<f32>(g.wind.x, 0.0, g.wind.y) * (0.025 + 0.075 * gust) * w
            + vec3<f32>(s * 0.02, s * 0.015, -s * 0.02) * w * (0.4 + gust);
    }
    let sh = g.touch[4];
    if (sh.w > 0.0) {
        let k = sh.w * (1.0 - smoothstep(1.5, 7.0, distance(p, sh.xyz)));
        if (k > 0.0) {
            let ph = g.wind.w * 34.0;
            o = o + vec3<f32>(sin(ph + p.x * 2.1), 0.6 * sin(ph * 1.3 + p.y * 2.5 + 1.0), sin(ph * 0.9 + p.z * 2.3 + 2.0)) * 0.14 * k;
        }
    }
    return o;
}


// ---------------------------------------------------------------- fog banks
// Morning fog lies in sheets over low ground: a layer whose top wanders between about 54 and 84 blocks (so hills stand
// out of it and valleys fill), broken into banks by a slow noise that drifts with the wind. `g.wx2.z` is how thick the
// morning is. Returns (colour, amount) for the ray from `eye` to `world`. Four samples along the ray, only on foggy
// mornings. The colour is the sky's own at the horizon, lifted toward a pale lavender and warmed toward a low sun,
// never grey.
const FOG_TOP_LO = 54.0;
const FOG_TOP_HI = 84.0;
const FOG_DEPTH = 12.0;
const FOG_K = 0.035;
fn fog_density(p: vec3<f32>, drift: vec2<f32>) -> f32 {
    let q = p.xz * 0.0045 + drift;
    let top = FOG_TOP_LO + (FOG_TOP_HI - FOG_TOP_LO) * avn(q * 0.55 + vec2<f32>(5.1, 1.7));
    let cover = smoothstep(0.46, 0.70, avn(q) * 0.7 + avn(q * 2.7 + vec2<f32>(9.3, 4.4)) * 0.3);
    return cover * (1.0 - smoothstep(top - FOG_DEPTH, top + 3.0, p.y));
}
fn fog_bank(eye: vec3<f32>, world: vec3<f32>, dir: vec3<f32>, dist: f32) -> vec4<f32> {
    // Only the part of the ray inside the fog slab counts: clip the ray to the layer's height range first, so a view
    // from high above (or a far hill) does not pay for the empty air, and the four samples sit where the fog is.
    let y_lo = FOG_TOP_LO - FOG_DEPTH;
    let y_hi = FOG_TOP_HI + 3.0;
    var t0 = 0.0;
    var t1 = min(dist, 260.0);
    if (abs(dir.y) > 0.0001) {
        let ta = (y_lo - eye.y) / dir.y;
        let tb = (y_hi - eye.y) / dir.y;
        t0 = max(t0, min(ta, tb));
        t1 = min(t1, max(ta, tb));
    } else if (eye.y < y_lo || eye.y > y_hi) {
        t1 = 0.0;
    }
    let seg = max(t1 - t0, 0.0);
    let drift = vec2<f32>(g.wind.x, g.wind.y) * g.sky_time.z * 0.00006 * (0.6 + g.wind.z);
    var od = 0.0;
    let h = seg / 4.0;
    for (var i = 0; i < 4; i++) {
        let p = eye + dir * (t0 + h * (f32(i) + 0.5));
        od += fog_density(p, drift) * h;
    }
    // Looking down from well above the banks, they read as a thin mist in the valleys, never a veil.
    let above = 1.0 - 0.85 * smoothstep(FOG_TOP_LO, FOG_TOP_LO + 36.0, eye.y);
    od *= above;
    let amount = min(1.0 - exp(-od * FOG_K * g.wx2.z), 0.7) * (1.0 - smoothstep(0.0, 0.5, g.weather.x));
    let day = daylight();
    let hd = normalize(vec3<f32>(dir.x, 0.05, dir.z));
    var col = mix(sky_color(hd), vec3<f32>(0.80, 0.76, 0.90), 0.45) * mix(0.42, 1.0, day);
    // A low sun lights the bank from behind: warm gold toward it.
    col += vec3<f32>(1.0, 0.70, 0.45) * 0.30 * low_light() * pow(max(dot(hd, normalize(vec3<f32>(g.sky_sun.x, 0.0, g.sky_sun.z))), 0.0), 3.0);
    return vec4<f32>(col, amount);
}

// ---------------------------------------------------------------- lightning bolt
// A forked bolt hanging from the cloud base to the horizon at azimuth `g.wx2.x`, shaped by the seed `g.wx2.y` (0: no
// bolt). Drawn in the sky, so hills and trees in front hide its foot. Brightness follows the flash (`g.wx.z`), so the
// bolt flickers with the sky. `px` is pixels per radian, so the line is never thinner than a pixel.
fn bolt_sway(e: f32, seed: f32) -> f32 {
    return (avn(vec2<f32>(e * 7.0 + seed, seed * 1.7)) - 0.5) * 0.16 + (avn(vec2<f32>(e * 23.0 + seed * 3.1, 2.0)) - 0.5) * 0.05;
}
fn lightning_bolt(d: vec3<f32>, px: f32) -> vec3<f32> {
    let seed = g.wx2.y;
    let fl = smoothstep(0.30, 0.75, g.wx.z);
    if (seed <= 0.0 || fl <= 0.0 || d.y <= 0.0) { return vec3<f32>(0.0); }
    let e = asin(clamp(d.y, 0.0, 1.0));
    let top = 0.62 + 0.18 * fract(seed * 0.37);
    if (e > top) { return vec3<f32>(0.0); }
    let a = atan2(d.z, d.x);
    let lean = 0.10 * (fract(seed * 0.61) - 0.5);
    // Main stroke, and a fork that leaves it a third of the way up and leans the other way.
    var da = a - g.wx2.x - bolt_sway(e, seed) - lean * e;
    da = (fract(da / TAU + 0.5) - 0.5) * TAU;
    let fork_from = 0.18 + 0.12 * fract(seed * 0.83);
    var da2 = a - g.wx2.x - bolt_sway(fork_from, seed) - lean * fork_from - (e - fork_from) * 0.55 - bolt_sway(e, seed + 7.0) * 0.6;
    da2 = (fract(da2 / TAU + 0.5) - 0.5) * TAU;
    let wid = max(0.007, 1.2 / px);
    let c = cos(e);
    let main = exp(-pow(abs(da) * c / wid, 2.0));
    let fork = exp(-pow(abs(da2) * c / (wid * 0.7), 2.0)) * step(fork_from, e) * (1.0 - smoothstep(top * 0.55, top * 0.8, e));
    let glow = exp(-abs(da) * c / (wid * 7.0)) * 0.18;
    // Thinner and dimmer toward the cloud: the stroke fades into the base over its top fifth.
    let fade = 1.0 - smoothstep(top * 0.8, top, e);
    return vec3<f32>(0.86, 0.88, 1.0) * (main + fork * 0.7 + glow) * fade * fl * 2.0;
}

// Ambient-light colour of a crease: the same blue-purple the block faces darken toward (shader.wgsl AO_SHADE).
const PROP_AO_SHADE = vec3<f32>(0.52, 0.49, 0.66);
// How far from a touching block, in blocks, a vertex still feels it, and the share of full darkness a vertex pressed
// against it takes.
const CONTACT_REACH = 0.45;
const CONTACT_MAX = 0.85;

// Contact occlusion of one vertex. `sides` has a bit per side of the cell (+x -x +y -y +z -z) that a solid block
// touches; `local` is the vertex inside the cell, `face` the face it belongs to. A vertex near a touching side is
// darkened by how close it is, most when its face looks into that block, less along it, least when it looks away.
fn contact_ao(sides: u32, local: vec3<f32>, face: u32) -> f32 {
    let c = clamp(local, vec3<f32>(0.0), vec3<f32>(1.0));
    var k = 0.0;
    for (var i = 0u; i < 6u; i = i + 1u) {
        if ((sides & (1u << i)) == 0u) { continue; }
        let axis = i >> 1u;
        let plus = (i & 1u) == 0u;
        let dist = select(c[axis], 1.0 - c[axis], plus);
        let t = clamp(1.0 - dist / CONTACT_REACH, 0.0, 1.0);
        // The face's own axis is face >> 1; its sign is the low bit (0 plus).
        var w = 0.7;
        if ((face >> 1u) == axis) {
            w = select(0.4, 1.0, ((face & 1u) == 0u) == plus);
        }
        k = k + t * t * w;
    }
    return min(k, 1.0) * CONTACT_MAX;
}
