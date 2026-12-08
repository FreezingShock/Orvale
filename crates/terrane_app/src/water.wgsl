// Water surface, light shafts and glass.
// Bindings match shader.wgsl: group 0 holds the globals, group 1 the sun's shadow map. Group 2 is the
// water clock. The sky, fog and shadow functions are copies of shader.wgsl's, so keep them in step.
// The surface is drawn after the solid world, translucent, with depth writes off.

// The globals, sky, light colours and fog come from atmosphere.wgsl, which is put in front of this file.

// How far a chunk starts above its place while it assembles, in blocks. Matches ASSEMBLE_RISE in pool.rs. The chunk's
// rise rides in the draw's instance index (pool.rs `instance_code`), so water and glass sink and rise with the ground.
const ASSEMBLE_RISE: f32 = 24.0;

// Detail levels that can crossfade. Must equal RING_SLOTS in render/mod.rs.
const RINGS: u32 = 6u;

// Ring crossfade, mirroring terrane_core::lod::keep. Ring l's box is rings[2l].xyz to rings[2l+1].xyz and its
// chunk size is rings[2l].w. Levels that are not in use are zero boxes, which contain nothing.
fn ring_lo(l: u32) -> vec3<f32> { return g.rings[2u * l].xyz; }
fn ring_hi(l: u32) -> vec3<f32> { return g.rings[2u * l + 1u].xyz; }
fn ring_size(l: u32) -> f32 { return g.rings[2u * l].w; }
fn ring_inside(l: u32, p: vec3<f32>) -> bool {
    return all(p >= ring_lo(l)) && all(p < ring_hi(l));
}
// Horizontal distance from p to the nearest edge of ring l, inside positive.
fn ring_inset(l: u32, p: vec3<f32>) -> f32 {
    let lo = ring_lo(l);
    let hi = ring_hi(l);
    return min(min(p.x - lo.x, hi.x - p.x), min(p.z - lo.z, hi.z - p.z));
}
// Whether ring `lod` draws the fragment at p, for the threshold t from dither_t. Across the band where a
// finer ring meets this one, the fine copy keeps the fragment while t is below its fade, then this copy does.
fn ring_keep(lod: u32, p: vec3<f32>, t: f32) -> bool {
    if (lod > 0u) {
        if (ring_inside(lod - 1u, p) && t < ring_inset(lod - 1u, p) / ring_size(lod)) {
            return false;
        }
    }
    if (lod + 1u < RINGS) {
        if (ring_inside(lod + 1u, p) && t >= ring_inset(lod, p) / ring_size(lod + 1u)) {
            return false;
        }
    }
    return true;
}
// Ordered 4x4 dither threshold in (0, 1) for this pixel, from the fragment position.
fn dither_t(frag: vec4<f32>) -> f32 {
    let x = u32(frag.x) & 3u;
    let y = u32(frag.y) & 3u;
    let m = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
    return (m[y * 4u + x] + 0.5) / 16.0;
}
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_cmp: sampler_comparison;

struct Clock { t: vec4<f32> };
@group(2) @binding(0) var<uniform> clock: Clock;

// Same as shader.wgsl.
const SHADOW_GRID = 4.0;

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
// Strength of the caustic light on the shallow floor.
const CAUSTIC = 0.3;
// The water surface sits this far below the top of its block. Sand tops at the sea line would
// otherwise be exactly level with the water and flicker. Every level of detail shifts by the same
// amount, so the level seams stay closed.
const WATER_DROP = 0.12;
// Where the foam line sits on the land-share (or deeper-share) curve: 0.44 is about 0.12 of a cell out
// from the shore, the same distance the old block-edge line used.
const LINE_S = 0.44;


fn fog_mix(lit: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    if (g.cam.w > 0.5) { return under_mix(lit, world); }
    return sky_fog(lit, world);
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
    // The seabed depth at this point, in blocks. It is smooth across the cell, interpolated from the depth at
    // the four grid corners, so two levels of detail that meet show the same depth on their shared edge.
    @location(1) depth: f32,
    @location(2) normal: vec3<f32>,
    // Cell size in blocks: 1 at the finest level, doubling with each level of detail.
    @location(3) @interpolate(flat) cell: f32,
    // Which face of the water cell this is: 2 is the top surface (+y). Side faces of the cell are
    // walls where water meets air, and they must not carry the foam lines.
    @location(4) @interpolate(flat) face: f32,
    // How many of the four cells around this point are land, and how many are deeper water (0 to 4).
    // Each grid corner carries its count and the GPU interpolates it, so the value is smooth across the cell.
    @location(5) land_n: f32,
    @location(6) deep_n: f32,
    // 1 on the outer ring of the shallows: the cell's own seabed is one block down. Flat, so it marks whole cells.
    @location(7) @interpolate(flat) ring: f32,
    // The level of detail of this cell, for the crossfade. Flat, so the whole cell shares one level.
    @location(8) @interpolate(flat) lod: f32,
    // The baked block light at this cell, 0 (dark) to 1 (lantern-lit), from alpha bits 4 and 5.
    @location(9) @interpolate(flat) lamp: f32,
};

// The colour's red channel carries the seabed depth in blocks (0..255) at this grid corner. Waves are
// damped to nothing at the shore, so the edge stays put.
// Green and blue carry the corner counts (count times 63); alpha carries face + 8 * level of detail + 64 * ring.
@vertex
fn vs_surface(@builtin(instance_index) inst: u32, v: SurfIn) -> SurfOut {
    let depth = v.color.r * 255.0;
    let damp = smoothstep(0.5, 2.0, depth);
    let w = wave(v.pos.xz, clock.t.x);
    let rise = f32((inst >> 4u) & 255u) / 255.0 * ASSEMBLE_RISE;
    let p = vec3<f32>(v.pos.x, v.pos.y - WATER_DROP + w.x * damp + rise, v.pos.z);
    let af_all = round(v.color.a * 255.0);
    let ring_flag = floor(af_all / 64.0);
    let af = af_all - ring_flag * 64.0;
    // Alpha: bits 0 to 2 the face, bit 3 the level of detail (0 or 1), bits 4 and 5 the baked block light in four
    // steps (terrane_app water.rs), bit 6 the ring flag. Without block light the bits 4 and 5 are 0.
    let lamp = floor(af / 16.0);
    let rest = af - lamp * 16.0;
    let lod = floor(rest / 8.0);
    var out: SurfOut;
    out.lamp = lamp / 3.0;
    out.ring = ring_flag;
    out.lod = lod;
    out.clip = g.view_proj * vec4<f32>(p, 1.0);
    out.world = p;
    out.depth = depth;
    out.cell = exp2(lod);
    out.face = rest - lod * 8.0;
    out.land_n = round(v.color.g * 255.0) / 63.0;
    out.deep_n = round(v.color.b * 255.0) / 63.0;
    out.normal = normalize(vec3<f32>(-w.y * damp, 1.0, -w.z * damp));
    return out;
}

// Hash in [0, 1) for a point, the same as the style lab's. Drives the per-cell glare tilt.
fn hash3(p0: vec3<f32>) -> f32 {
    var p = fract(p0 * 0.3183099 + vec3<f32>(0.1));
    p = p * 17.0;
    return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}

@fragment
fn fs_surface(in: SurfOut) -> @location(0) vec4<f32> {
    if (!ring_keep(u32(in.lod + 0.5), in.world, dither_t(in.clip))) {
        discard;
    }
    let t = clock.t.x;
    let fw = fwidth(in.world.x);
    let k = 1.0 - exp(-max(in.depth, 0.0) * DEPTH_FADE);
    var c = mix(SHALLOW, DEEP, k);
    let sh = mix(1.0, shadow(in.world, vec3<f32>(0.0, 1.0, 0.0)), 0.32);
    let light = dot(ambient_sky(), vec3<f32>(0.45)) + dot(light_color(), vec3<f32>(0.33)) * max(g.sun.y, 0.15);
    // Caustics: light on the shallow floor, quantized to quarter blocks so they read as blocks.
    // Only within a few blocks of the coast, so the open water stays clear.
    let qcell = floor(in.world.xz * 4.0) / 4.0;
    let near = 1.0 - smoothstep(1.5, 4.0, in.depth);
    let ca = sin(qcell.x * 2.1 + sin(qcell.y * 1.3 + t)) * sin(qcell.y * 2.3 + sin(qcell.x * 1.7 - t * 0.8));
    c += vec3<f32>(0.5, 0.6, 0.5) * pow(max(ca, 0.0), 3.0) * (1.0 - k) * near * CAUSTIC;
    c *= light * sh;
    // Glare: every quarter-block cell tilts its normal a little, by a hash that drifts over time. Only
    // the cells the sun reflects into the eye catch it, so the surface sparkles rather than streaks.
    let h1 = hash3(vec3<f32>(qcell, 1.0));
    let h2 = hash3(vec3<f32>(qcell, 2.0));
    let nq = normalize(vec3<f32>(
        sin(qcell.x * 3.0 + t * 2.0 + h1 * 6.28) * 0.07,
        1.0,
        cos(qcell.y * 2.7 + t * 1.7 + h2 * 6.28) * 0.07
    ));
    let vd = normalize(g.cam.xyz - in.world);
    let sp = pow(max(dot(reflect(-g.sun.xyz, nq), vd), 0.0), 160.0);
    c += light_color() * sp * 1.6 * sh;
    // Shoreline foam: iso-lines of the smoothed land fraction. Around a point, land_n / 4 is the share of
    // the four nearby cells that are land. Along a straight shore that is 0.5 on the shore line and falls
    // to 0 one cell out, so a level of LINE_S sits about 0.12 of a cell into the water, and it follows a
    // diagonal shore as a smooth curve. The offshore line uses the same method on the deeper-water share.
    let s_land = in.land_n / 4.0;
    let s_deep = in.deep_n / 4.0;
    let wob = 0.03 * sin(t * 1.4 + in.world.x * 0.6 + in.world.z * 0.45);
    let wob2 = 0.04 * sin(t * 0.7 + in.world.x * 0.21 - in.world.z * 0.3);
    // Band half-width in share units, widened by fwidth so the line stays one pixel or so when it is far away.
    let band = 0.06 + 2.0 * fwidth(s_land);
    // The offshore band is wider than the shore band, so the line reads from above, where a thin line
    // falls between pixels.
    let band2 = 0.14 + 2.0 * fwidth(s_deep);
    let line = 1.0 - smoothstep(band * 0.5, band, abs(s_land + wob - LINE_S));
    // The offshore line sits only on the outer ring of the shallows (depth 1), at nearly full strength.
    let ring = in.ring;
    let line2 = (1.0 - smoothstep(band2 * 0.5, band2, abs(s_deep + wob2 - LINE_S))) * ring * 0.9;
    // Only the top surface gets foam. The side walls would otherwise draw a grid of lines.
    let top = select(0.0, 1.0, in.face == 2.0);
    // Foam only at the sea's own level: rivers and lakes above it meet their banks without a white rim.
    let at_sea = 1.0 - smoothstep(SEA_F + 1.5, SEA_F + 2.0, in.world.y);
    let foam = clamp(max(line * 0.92, line2) * top * at_sea, 0.0, 1.0);
    c = mix(c, vec3<f32>(1.0), foam);
    // Warm block light (TERRANE_BLOCK_LIGHT): the same warm gain as the solid blocks (mesh::lit), and it only brightens.
    c = c * (vec3<f32>(1.0) + 1.2 * in.lamp * vec3<f32>(1.0, 0.74, 0.5));
    let alpha = max(mix(0.5, 0.93, k), foam);
    if (g.cam.w > 0.5) {
        // Seen from below: inside Snell's window (about 48.6 degrees from straight up, cos = 1 / 1.33) the sky
        // shows through, dimmed and teal; outside it the surface is a flat bright water colour.
        let dir = normalize(in.world - g.cam.xyz);
        let window = smoothstep(0.64, 0.68, dir.y);
        let outside = UNDER_FOG * 1.5 + vec3<f32>(0.05);
        let seen = mix(outside, sky_color(dir) * UNDER_TINT * 0.85, window);
        return vec4<f32>(mix(seen, UNDER_FOG, 1.0 - exp(-UNDER_DENSITY * length(in.world - g.cam.xyz))), 0.97);
    }
    return vec4<f32>(fog_mix(c, in.world), alpha);
}

// Light shafts (roadmap U2): thin sheets of sunlight, added to what is behind them. Drawn only underwater
// (water.rs). Each shaft starts at its top point and runs down along the sun's light direction, so it tilts
// with the sun. It is brightest in its middle, fades at the sides and at both ends, and fades with distance.
struct ShaftIn { @location(0) pos: vec3<f32>, @location(1) p: vec4<f32> };
struct ShaftOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) p: vec4<f32>,
};

const SHAFT_LEN = 16.0;
const SHAFT_HALF = 2.0;
const SHAFT_LIGHT = vec3<f32>(0.78, 0.98, 0.93);
const SHAFT_STRENGTH = 0.85;

@vertex
fn vs_shaft(v: ShaftIn) -> ShaftOut {
    // The light travels from the sun, so it goes down along -sun. `across` is horizontal-ish and at right
    // angles to it; the two picks below keep the cross product away from zero.
    let down = normalize(-g.sun.xyz);
    let ref_axis = select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), abs(down.z) > 0.9);
    let across = normalize(cross(down, ref_axis));
    let world = v.pos + down * (v.p.y * SHAFT_LEN) + across * (v.p.x * SHAFT_HALF);
    var out: ShaftOut;
    out.clip = g.view_proj * vec4<f32>(world, 1.0);
    out.world = world;
    out.p = v.p;
    return out;
}

// Glass (roadmap S5): translucent panes. The tint comes from the glass block's colour; the face sets the normal.
// At grazing angles the pane turns more reflective and shows the sky, so the glass catches light at an angle.
struct GlassIn { @location(0) pos: vec3<f32>, @location(1) color: vec4<f32> };
struct GlassOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) @interpolate(flat) tint: vec3<f32>,
    @location(2) @interpolate(flat) face: u32,
};

@vertex
fn vs_glass(@builtin(instance_index) inst: u32, v: GlassIn) -> GlassOut {
    var out: GlassOut;
    let at = v.pos + vec3<f32>(0.0, f32((inst >> 4u) & 255u) / 255.0 * ASSEMBLE_RISE, 0.0);
    out.clip = g.view_proj * vec4<f32>(at, 1.0);
    out.world = at;
    out.tint = v.color.rgb;
    out.face = min(u32(v.color.a * 255.0 + 0.5), 5u);
    return out;
}

@fragment
fn fs_glass(i: GlassOut) -> @location(0) vec4<f32> {
    var normals = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    let n = normals[i.face];
    let view = normalize(g.cam.xyz - i.world);
    let fres = pow(1.0 - max(dot(view, n), 0.0), 3.0);
    let lit = i.tint * (0.75 + 0.25 * max(dot(n, g.sun.xyz), 0.0));
    let seen = sky_color(reflect(-view, n));
    var col = mix(lit, seen, 0.5 * fres);
    var alpha = mix(0.3, 0.7, fres);
    // Pixel art on the pane, on the same 16-per-block grid as the blocks: a pale rim round each block and two
    // diagonal glints. Fades out where a pixel is smaller than a screen pixel, so far glass does not shimmer.
    let a = i.face / 2u;
    let uv = select(select(i.world.xy, i.world.xz, a == 1u), i.world.zy, a == 0u) * 16.0;
    let px = floor(uv - floor(uv / 16.0) * 16.0);
    let rim = f32(px.x < 0.5 || px.x > 14.5 || px.y < 0.5 || px.y > 14.5);
    let d = px.x + px.y;
    let glint = f32((d > 8.5 && d < 10.5) || (d > 12.5 && d < 13.5)) * f32(px.x > 2.5 && px.x < 12.5);
    let sharp = 1.0 - smoothstep(0.6, 1.2, max(length(fwidth(uv)), 1e-4));
    let mark = sharp * max(rim * 0.6, glint * 0.45);
    col = mix(col, vec3<f32>(0.96, 0.95, 1.0), mark);
    alpha = mix(alpha, 0.85, mark);
    return vec4<f32>(fog_mix(col, i.world), alpha);
}

@fragment
fn fs_shaft(in: ShaftOut) -> @location(0) vec4<f32> {
    let side = 1.0 - abs(in.p.x);
    let across = side * side;
    let along = smoothstep(0.0, 0.15, in.p.y) * (1.0 - smoothstep(0.8, 1.0, in.p.y));
    let fade = exp(-0.025 * length(in.world - g.cam.xyz));
    return vec4<f32>(SHAFT_LIGHT * (SHAFT_STRENGTH * in.p.z * across * along * fade), 1.0);
}
