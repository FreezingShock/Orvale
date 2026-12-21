// Water surface, underwater shafts and glass.
// Bindings match shader.wgsl: group 0 holds the globals, group 1 the sun's shadow map. Group 2 is the water pass's
// own (see `Water` below). `shadow()` is a copy of shader.wgsl's, so keep them in step.
// The surface is drawn after the solid world with depth writes off. On the high path it composites itself over a
// copy of the frame (alpha 1); on the low path it is a translucent sheet.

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
// The chunk's coverage mask (pool.rs `cover_mask`, instance bits 21 up), as in shader.wgsl: a coarse copy yields
// only where the finer chunk is on screen, a fine copy fades only where the coarser chunk is.
fn octant_covered(lod: u32, p: vec3<f32>, mask: u32) -> bool {
    let half = ring_size(lod) * 0.5;
    let o = vec3<u32>(vec3<i32>(floor(p / half)) & vec3<i32>(1));
    return ((mask >> (o.x | (o.y << 1u) | (o.z << 2u))) & 1u) != 0u;
}
fn ring_keep(lod: u32, p: vec3<f32>, t: f32, mask: u32) -> bool {
    if (lod > 0u) {
        if (ring_inside(lod - 1u, p) && t < ring_inset(lod - 1u, p) / ring_size(lod) && octant_covered(lod, p, mask)) {
            return false;
        }
    }
    if (lod + 1u < RINGS && (mask & 256u) != 0u) {
        if (ring_inside(lod + 1u, p) && t >= ring_inset(lod, p) / ring_size(lod + 1u)) {
            return false;
        }
    }
    return true;
}
// The point ring_keep tests for a face fragment: moved FACE_INSET against the face normal (0 +x, 1 -x, 2 +y, 3 -y,
// 4 +z, 5 -z), into the cell that owns the face. Mirrors terrane_core::lod::face_point and shader.wgsl: a water top
// lying exactly on a chunk line was dropped by both rings, a streak when flying up.
const FACE_INSET = 0.01;
fn face_point(p: vec3<f32>, f: u32) -> vec3<f32> {
    let s = select(FACE_INSET, -FACE_INSET, (f & 1u) == 0u);
    let a = f / 2u;
    return p + vec3<f32>(select(0.0, s, a == 0u), select(0.0, s, a == 1u), select(0.0, s, a == 2u));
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

// Group 2: the water pass's own values and, on the high path, the frame as the solid world left it (`scene_tex`, a
// copy taken before the water draws) and the depth buffer (bound read-only while the water draws). With both the
// surface sees what lies under it: the real thickness of water at each pixel, the bed to bend (refraction), and the
// bed's own position, for the caustics and its shadow. On the low path (no copy) both are 1x1 stand-ins and the
// surface blends over the world as a tinted sheet.
struct Water {
    // x: the wave clock in seconds. y: 1 on the high path. z: the underwater shafts' strength. w: 1 for the current streaks (0 = the old white flecks, TERRANE_WATER_STREAKS=off).
    t: vec4<f32>,
    // The inverse of view_proj, to turn a depth-buffer pixel back into a world position.
    inv_vp: mat4x4<f32>,
    // Rings where something breaks the surface: xyz the centre (y the surface), w the time it started, below 0 empty.
    ripples: array<vec4<f32>, 8>,
    // x: the surface just under an eye a little above it (else -1), for the waterline split. y: the wet lens, 1 on
    // surfacing, drying to 0 (water.rs `set_lens`).
    lens: vec4<f32>,
};
@group(2) @binding(0) var<uniform> wat: Water;
@group(2) @binding(1) var scene_tex: texture_2d<f32>;
@group(2) @binding(2) var scene_depth: texture_depth_2d;

// Same as shader.wgsl.
const SHADOW_GRID = 4.0;
const SKY_DEPTH: f32 = 0.99999;

// Water colour: what the water itself scatters, shallow (turquoise) to deep (blue), by the depth in blocks.
// Low path only: slow fade, so the teal-to-blue gradient spans the sand's 6 to 10 blocks of depth.
const DEPTH_FADE = 0.2;
// High path: what a block of water takes out of the light from the bed, per channel. Low, so the water is clear:
// a stepped bed shows through 6 to 8 blocks, turning turquoise, then blue.
// Caustic light on the bed, and how far it reaches down (per block).
const CAUSTIC = 0.85;
const CAUSTIC_FADE = 0.10;
// Refraction: how far the bed seen through the surface shifts, in blocks per unit of slope and block of water (to 3).
const REFRACT = 0.9;
// Refraction and reflection normals are taken on this grid (cells a block): the bent bed moves in pixel steps.
const NORMAL_GRID = 8.0;
// How fast a river's surface pattern drifts downstream, in blocks a second.
const FLOW_SPEED = 1.8;
// Seconds before a flow-map copy of the waves starts over (see `fs_surface`).
const FLOW_PERIOD = 4.0;
// The water surface sits this far below the top of its block. Sand tops at the sea line would
// otherwise be exactly level with the water and flicker. Every level of detail shifts by the same
// amount, so the level seams stay closed.
const WATER_DROP = 0.12;
// Where the foam line sits on the land-share (or deeper-share) curve: 0.44 is about 0.12 of a cell out
// from the shore, the same distance the old block-edge line used.
const LINE_S = 0.44;
// Foam lines and rings are drawn on the 16-per-block texel grid, as the block art is.
const FOAM_GRID = 16.0;
// A white line where the surface meets anything that stands in it (a rock, a post, a bank's face): the water over
// the thing is thinner than this, in blocks. Flat beds sit at least 0.88 under the surface, so they never show it.
const CONTACT = 0.30;
// How long a ring lives, in seconds, and how fast it grows, in blocks a second.
const RIPPLE_LIFE = 2.4;
const RIPPLE_SPEED = 1.3;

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

// Three travelling waves, as slopes along x and z. The surface itself stays flat (every level of detail draws it
// at the same height, so their seams close); the waves live in the normal only.
// `dx` and `dy` are how far `p` moves to the next pixel right and down. A wave that turns more than about a third of
// its length from one pixel to the next cannot be drawn and would beat against the pixels as rings on open sea, so it
// fades out there. Near water, where every wave is many pixels long, is unchanged.
fn wave_fade(k: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> f32 {
    return 1.0 - smoothstep(1.0, 2.6, abs(dot(dx, k)) + abs(dot(dy, k)));
}
fn wave_slope(p: vec2<f32>, t: f32, dx: vec2<f32>, dy: vec2<f32>) -> vec2<f32> {
    let k1 = vec2<f32>(0.55, 0.20);
    let k2 = vec2<f32>(-0.31, 0.62);
    let k3 = vec2<f32>(0.93, -0.71);
    let k4 = vec2<f32>(1.7, 0.9);
    let k5 = vec2<f32>(-1.1, 1.9);
    return 0.085 * k1 * cos(dot(p, k1) + t * 1.3) * wave_fade(k1, dx, dy)
        + 0.045 * k2 * cos(dot(p, k2) + t * 1.9) * wave_fade(k2, dx, dy)
        + 0.016 * k3 * cos(dot(p, k3) + t * 2.7) * wave_fade(k3, dx, dy)
        + 0.030 * k4 * cos(dot(p, k4) + t * 2.3) * wave_fade(k4, dx, dy)
        + 0.022 * k5 * cos(dot(p, k5) + t * 2.9) * wave_fade(k5, dx, dy);
}

// The surface normal on the pixel grid, for refraction and reflection: one tilt per cell.
fn pixel_normal(p: vec2<f32>, t: f32, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    let q = (floor(p * NORMAL_GRID) + vec2<f32>(0.5)) / NORMAL_GRID;
    let s = wave_slope(q, t, dx, dy);
    return normalize(vec3<f32>(-s.x, 1.0, -s.y));
}

struct SurfIn { @location(0) pos: vec3<f32>, @location(1) color: vec4<f32> };
struct SurfOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    // The seabed depth at this point, in blocks, from the mesher (smooth across the cell). The high path measures
    // the real depth per pixel instead; the low path and the wave damping use this.
    @location(1) depth: f32,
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
    // The baked block light at this cell, 0 (dark) to 1 (lantern-lit).
    @location(9) @interpolate(flat) lamp: f32,
    // The red byte as it came (flat): on the high path, 0 for still water, else 1 + the river current's angle in 254
    // steps (water.rs `water_vertices`).
    @location(10) @interpolate(flat) flow: f32,
    // The current's strength here, 0 (still) to 1 (the channel), smooth across the face: alpha's top two bits at
    // each corner. The current fades out through it into lakes and the sea.
    @location(11) flow_s: f32,
    // The way the water runs at this point, strength times direction, smooth across the face (the field look: each
    // corner carries its own angle, so the way never jumps at an edge between faces). Zero where it is still.
    @location(12) flow_v: vec2<f32>,
    // 1 for poured water (a bucket's): a body of its own, with no shore lines and no ties to the water around it.
    @location(13) @interpolate(flat) placed: f32,
    // The chunk's coverage mask, from the instance (pool.rs `cover_mask`).
    @location(14) @interpolate(flat) mask: u32,
};

// Vertex colour (terrane_app water.rs `water_vertices`): red the seabed depth in blocks at this corner; green the
// land count (0 to 4) times 12 plus 64 times the block light (0 to 3); blue the deeper-water count times 12 plus 64
// for the outer ring of the shallows; alpha the face (0 to 5) plus 8 times the level of detail (0 to 7).
@vertex
fn vs_surface(@builtin(instance_index) inst: u32, v: SurfIn) -> SurfOut {
    let rise = f32((inst >> 4u) & 255u) / 255.0 * ASSEMBLE_RISE;
    let p = vec3<f32>(v.pos.x, v.pos.y - WATER_DROP + rise, v.pos.z);
    let g8 = round(v.color.g * 255.0);
    let b8_raw = round(v.color.b * 255.0);
    // Blue's top bit marks poured water (water.rs `water_vertices`).
    let placed = select(0.0, 1.0, b8_raw >= 128.0);
    let b8 = b8_raw - placed * 128.0;
    let a_full = round(v.color.a * 255.0);
    let fs2 = floor(a_full / 64.0);
    let a8 = a_full - fs2 * 64.0;
    let lamp = floor(g8 / 64.0);
    let ring = floor(b8 / 64.0);
    let lod = floor(a8 / 8.0);
    var out: SurfOut;
    out.lamp = lamp / 3.0;
    out.ring = ring;
    out.lod = lod;
    out.mask = inst >> 21u;
    out.clip = g.view_proj * vec4<f32>(p, 1.0);
    out.world = p;
    out.depth = v.color.r * 255.0;
    out.flow = round(v.color.r * 255.0);
    out.flow_s = fs2 / 3.0;
    out.placed = placed;
    let fa = (out.flow - 1.0) / 254.0 * 6.2831853;
    out.flow_v = select(vec2<f32>(0.0), vec2<f32>(cos(fa), sin(fa)) * (fs2 / 3.0), out.flow > 0.5);
    out.cell = exp2(lod);
    out.face = a8 - lod * 8.0;
    out.land_n = (g8 - lamp * 64.0) / 12.0;
    out.deep_n = (b8 - ring * 64.0) / 12.0;
    return out;
}

// Hash in [0, 1) for a point, the same as the style lab's. Drives the per-cell glare tilt.
fn hash3(p0: vec3<f32>) -> f32 {
    var p = fract(p0 * 0.3183099 + vec3<f32>(0.1));
    p = p * 17.0;
    return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}

// The world position the depth buffer holds at pixel `q`. Sky pixels give a point far along the view.
fn depth_world(q: vec2<i32>) -> vec4<f32> {
    let dims = vec2<f32>(textureDimensions(scene_depth));
    let d = textureLoad(scene_depth, q, 0);
    let ndc = vec2<f32>((f32(q.x) + 0.5) / dims.x * 2.0 - 1.0, 1.0 - (f32(q.y) + 0.5) / dims.y * 2.0);
    let w = wat.inv_vp * vec4<f32>(ndc, min(d, 0.999999), 1.0);
    return vec4<f32>(w.xyz / w.w, d);
}

// The screen pixel that shows world point p.
fn to_pixel(p: vec3<f32>) -> vec2<i32> {
    let dims = vec2<f32>(textureDimensions(scene_depth));
    let c = g.view_proj * vec4<f32>(p, 1.0);
    let n = c.xy / max(c.w, 1e-4);
    let px = vec2<f32>((n.x * 0.5 + 0.5) * dims.x, (0.5 - n.y * 0.5) * dims.y);
    return clamp(vec2<i32>(px), vec2<i32>(0), vec2<i32>(dims) - vec2<i32>(1));
}

// A share (land_n / 4 or deep_n / 4) as it is at the centre of this pixel's texel on the FOAM_GRID, so the foam lines
// step in texels like the block art. Shares are linear across a triangle, so the screen derivatives give their exact
// gradient over the surface.
fn snap_share(s: f32, xz: vec2<f32>) -> f32 {
    let dx = dpdx(xz);
    let dy = dpdy(xz);
    let ds = vec2<f32>(dpdx(s), dpdy(s));
    let det = dx.x * dy.y - dx.y * dy.x;
    let snapped = (floor(xz * FOAM_GRID) + vec2<f32>(0.5)) / FOAM_GRID;
    if (abs(det) < 1e-10) { return s; }
    let gx = (ds.x * dy.y - dx.y * ds.y) / det;
    let gz = (dx.x * ds.y - dy.x * ds.x) / det;
    return s + dot(vec2<f32>(gx, gz), snapped - xz);
}

// Rings where something breaks the surface: two white circles per ripple that grow and fade, on the texel grid.
fn ripples(world: vec3<f32>, t: f32, fw: f32) -> f32 {
    let q = (floor(world.xz * FOAM_GRID) + vec2<f32>(0.5)) / FOAM_GRID;
    var r = 0.0;
    for (var i = 0u; i < 8u; i++) {
        let rp = wat.ripples[i];
        let age = t - rp.w;
        if (rp.w < 0.0 || age < 0.0 || age > RIPPLE_LIFE || abs(rp.y - world.y) > 0.6) { continue; }
        let d = length(q - rp.xz);
        let fade = 1.0 - age / RIPPLE_LIFE;
        let rad = 0.35 + age * RIPPLE_SPEED;
        let w = 0.07 + fw;
        let a = 1.0 - smoothstep(w * 0.5, w, abs(d - rad));
        let b = 1.0 - smoothstep(w * 0.5, w, abs(d - rad * 0.55));
        r = max(r, max(a, b * 0.7) * fade);
    }
    return r;
}

// Current streaks: thin lanes along the flow, each a short lighter-water dash that slides downstream, with a soft
// tail. Lanes are an eighth of a block wide and snapped to the texel grid along the flow; each has its own speed,
// length, phase and a slow sideways sway, so the river never reads as one scrolling sheet. They thin out with the
// current's strength and with distance, and never exist where the current is 0.
fn lane_streak(base: vec2<f32>, fdir: vec2<f32>, fs: f32, t: f32, surf_d: f32) -> f32 {
    let perp = vec2<f32>(-fdir.y, fdir.x);
    let across = dot(base, perp);
    let lane_f = floor((across + 0.12 * sin(dot(base, fdir) * 0.35 + t * 0.4)) * 8.0);
    let lh = hash3(vec3<f32>(lane_f, floor(dot(base, fdir) / 11.0), 17.0));
    let lh2 = hash3(vec3<f32>(lane_f, 5.0, 29.0));
    let speed = FLOW_SPEED * (0.75 + 0.6 * lh2) * (0.55 + 0.45 * fs);
    let along = floor(dot(base, fdir) * 16.0) / 16.0 - t * speed + lh * 13.0;
    let period = 2.6 + 3.0 * lh2;
    let ph = fract(along / period);
    let len = 0.10 + 0.12 * lh;
    // Head sharp, tail fading: ph is 0 at the head and grows behind it.
    let dash = step(0.0, len - ph) * (1.0 - ph / len);
    let keep = step(1.0 - (0.22 + 0.2 * fs), fract(lh * 7.0 + lh2 * 3.1));
    return dash * keep * (1.0 - smoothstep(30.0, 70.0, surf_d)) * smoothstep(0.02, 0.35, fs);
}

// The streaks of a flow field. With the field look the way is one smooth field, but lanes drawn in a frame that turns
// from pixel to pixel would shear and cross, so the way snaps to the nearest of 32 fixed lane directions (5.6 degrees
// at most off) and every direction's lanes are drawn in plain world coordinates: all lanes of one direction are
// parallel and never cross, and two neighbouring directions fade into each other over under 4 degrees.
fn flow_streaks(base: vec2<f32>, fdir: vec2<f32>, fs: f32, t: f32, surf_d: f32, field: bool) -> f32 {
    if (!field) {
        return lane_streak(base, fdir, fs, t, surf_d);
    }
    let k = atan2(fdir.y, fdir.x) * (32.0 / 6.2831853);
    let k0 = floor(k);
    let w1 = smoothstep(0.35, 0.65, k - k0);
    var s = 0.0;
    if (w1 < 0.99) {
        let a0 = k0 * (6.2831853 / 32.0);
        s += (1.0 - w1) * lane_streak(base, vec2<f32>(cos(a0), sin(a0)), fs, t, surf_d);
    }
    if (w1 > 0.01) {
        let a1 = (k0 + 1.0) * (6.2831853 / 32.0);
        s += w1 * lane_streak(base, vec2<f32>(cos(a1), sin(a1)), fs, t, surf_d);
    }
    return s;
}

// Screen-space reflection (look bit LOOK_REFLECT, `TERRANE_WATER_REFLECT=0` turns it off): march the reflected ray
// from the surface through the frame as the solid world left it (`scene_tex`, `scene_depth`, the high path's copy).
// Steps grow as the ray goes out; once a step lands behind the depth buffer by less than its own length (not behind a
// thin post), four halvings find the crossing and the copy's colour there is the reflection. Returns the colour and
// its weight (0: no hit, the ray left the screen or reached the sky, so the caller keeps the sky colour). Fades near
// the screen edges and toward the last step, so the mirror never ends in a hard line. Water is not in the copy, so
// water does not mirror water; the sky colour stands in there.
const SSR_STEPS: i32 = 20;
const REFLECT_FLOOR: f32 = 0.38;
fn ssr_screen(p: vec3<f32>) -> vec4<f32> {
    let c = g.view_proj * vec4<f32>(p, 1.0);
    let n = c.xyz / max(c.w, 1e-4);
    return vec4<f32>(n.x * 0.5 + 0.5, 0.5 - n.y * 0.5, n.z, c.w);
}
fn ssr(p: vec3<f32>, r: vec3<f32>, surf_d: f32) -> vec4<f32> {
    let dims = vec2<f32>(textureDimensions(scene_depth));
    let maxq = vec2<i32>(dims) - vec2<i32>(1);
    var step = 0.4 + surf_d * 0.015;
    var t = step;
    var prev = 0.0;
    for (var i = 0; i < SSR_STEPS; i = i + 1) {
        let s = ssr_screen(p + r * t);
        if (s.w <= 0.05 || s.x < 0.0 || s.x > 1.0 || s.y < 0.0 || s.y > 1.0) {
            return vec4<f32>(0.0);
        }
        let q = clamp(vec2<i32>(s.xy * dims), vec2<i32>(0), maxq);
        let d = textureLoad(scene_depth, q, 0);
        if (s.z > d) {
            if (d >= SKY_DEPTH) {
                return vec4<f32>(0.0);
            }
            let hit = depth_world(q);
            let behind = length(p + r * t - g.cam.xyz) - length(hit.xyz - g.cam.xyz);
            if (behind < step * 1.5 + 0.4) {
                var a = prev;
                var b = t;
                for (var k = 0; k < 4; k = k + 1) {
                    let m = (a + b) * 0.5;
                    let sm = ssr_screen(p + r * m);
                    let qm = clamp(vec2<i32>(sm.xy * dims), vec2<i32>(0), maxq);
                    if (sm.z > textureLoad(scene_depth, qm, 0)) {
                        b = m;
                    } else {
                        a = m;
                    }
                }
                let sf = ssr_screen(p + r * b);
                let qf = clamp(vec2<i32>(sf.xy * dims), vec2<i32>(0), maxq);
                let edge = min(min(sf.x, 1.0 - sf.x), min(sf.y, 1.0 - sf.y));
                let w = smoothstep(0.0, 0.07, edge) * (1.0 - smoothstep(0.6, 1.0, f32(i) / f32(SSR_STEPS)));
                return vec4<f32>(textureLoad(scene_tex, qf, 0).rgb, w);
            }
        }
        prev = t;
        step = step * 1.3;
        t = t + step;
    }
    return vec4<f32>(0.0);
}

@fragment
fn fs_surface(in: SurfOut) -> @location(0) vec4<f32> {
    // The pixel footprint on the water, taken before any branch (derivatives need uniform control flow).
    let wave_dx = dpdx(in.world.xz);
    let wave_dy = dpdy(in.world.xz);
    if (!ring_keep(u32(in.lod + 0.5), face_point(in.world, u32(in.face + 0.5)), dither_t(in.clip), in.mask)) {
        discard;
    }
    let t = wat.t.x;
    let high = wat.t.y > 0.5;
    let top = select(0.0, 1.0, in.face == 2.0);
    // Foam shares first: their derivatives must be taken before any branch.
    let s_land = snap_share(in.land_n / 4.0, in.world.xz);
    let s_deep = snap_share(in.deep_n / 4.0, in.world.xz);
    let fw_land = fwidth(in.land_n / 4.0);
    let fw_deep = fwidth(in.deep_n / 4.0);
    let fw = fwidth(in.world.x);
    // The face's own slope (ramps where a river steps down, `Mesh::water_ramps`): flat tops read 0.
    let geo = cross(dpdx(in.world), dpdy(in.world));
    let geo_n = geo / max(length(geo), 1e-6);
    let eye = g.cam.xyz;
    let surf_d = length(in.world - eye);
    let vd = (in.world - eye) / max(surf_d, 1e-4);
    // River current (high path only, top faces): the wave pattern and the flecks on it drift downstream. Its strength
    // `fs` fades it out into still water. A drift that slowed across space would shear the pattern without end, so
    // the waves ride two copies whose drift starts over every FLOW_PERIOD seconds, half a period apart, each faded out
    // as it starts over (a flow map). Still water takes the one plain sample.
    var fdir = vec2<f32>(0.0);
    var fs = 0.0;
    let field = wat.lens.w > 0.5;
    let placed = in.placed > 0.5;
    if (high && in.face == 2.0 && in.flow > 0.5) {
        if (field) {
            // One field: the corners' ways blend across the face, so the direction turns smoothly and never jumps
            // at an edge. Where opposite ways meet they cancel and the water is still (a spring's own cell).
            let fv = in.flow_v;
            let fl = length(fv);
            fs = clamp(in.flow_s, 0.0, 1.0) * smoothstep(0.05, 0.3, fl / max(in.flow_s, 1e-3));
            fdir = fv / max(fl, 1e-4);
        } else {
            let a = (in.flow - 1.0) / 254.0 * 6.2831853;
            fdir = vec2<f32>(cos(a), sin(a));
            fs = clamp(in.flow_s, 0.0, 1.0);
        }
    }
    let drift = in.world.xz - fdir * t * FLOW_SPEED;
    let calm_t = t * (1.0 - 0.5 * fs);
    var n = pixel_normal(in.world.xz, calm_t, wave_dx, wave_dy);
    if (fs > 0.01) {
        let ph0 = fract(t / FLOW_PERIOD);
        let ph1 = fract(t / FLOW_PERIOD + 0.5);
        let run = fdir * (fs * FLOW_SPEED * FLOW_PERIOD);
        let n0 = pixel_normal(in.world.xz - run * ph0, calm_t, wave_dx, wave_dy);
        let n1 = pixel_normal(in.world.xz - run * ph1 + vec2<f32>(7.3, 3.1), calm_t, wave_dx, wave_dy);
        let w0 = 1.0 - abs(2.0 * ph0 - 1.0);
        n = normalize(mix(n1, n0, w0));
    }
    let q = vec2<i32>(in.clip.xy);

    if (g.cam.w > 0.5) {
        // Seen from below. Inside Snell's window (about 48.6 degrees from straight up) the world above shows through,
        // bent by the waves; outside it the surface mirrors the water (total internal reflection).
        let out_dir = refract(vd, -n, 1.33);
        let inside = dot(out_dir, out_dir) > 0.0;
        var seen = under_color(reflect(vd, -n), 4.0) * 0.95;
        if (inside) {
            var sky = sky_color(normalize(out_dir)) * vec3<f32>(0.80, 0.96, 1.0);
            if (high) {
                let off = in.world + vec3<f32>(n.x, 0.0, n.z) * REFRACT * 2.0;
                let qr = to_pixel(off);
                let bw = depth_world(qr);
                if (bw.w < SKY_DEPTH && bw.y > in.world.y) {
                    sky = textureLoad(scene_tex, qr, 0).rgb;
                }
            }
            // The rim of the window is bright, then the mirror takes over.
            let edge = smoothstep(0.0, 0.12, length(out_dir.xz) - 0.88);
            seen = mix(sky, seen * 1.3, edge);
        }
        // Light flickers faintly on the underside where the waves gather it, fading with distance.
        let flick = water_caustic(in.world.xz * 1.5, t) * 0.05 * water_daylight() * (1.0 - smoothstep(6.0, 24.0, surf_d));
        seen += vec3<f32>(0.7, 0.95, 1.0) * flick;
        return vec4<f32>(under_mix(seen, in.world), 1.0);
    }

    let sh = mix(1.0, shadow(in.world, vec3<f32>(0.0, 1.0, 0.0)), 0.32);
    let light = water_daylight();
    let sun_light = dot(light_color(), vec3<f32>(0.33)) * smoothstep(0.0, 0.25, g.sun.y);
    var c: vec3<f32>;
    var alpha = 1.0;
    var contact = 0.0;
    if (high) {
        // The bed under this pixel, then the bed under the bent ray. A bent sample that lands on something in front
        // of the water (a bank, a post) is not under it, so the straight one is kept.
        let b0 = depth_world(q);
        let thick0 = max(length(b0.xyz - eye) - surf_d, 0.0);
        let off = in.world + vec3<f32>(n.x, 0.0, n.z) * REFRACT * min(thick0, 3.0);
        var qb = to_pixel(off);
        var bed = depth_world(qb);
        if (length(bed.xyz - eye) < surf_d || bed.y > in.world.y) {
            qb = q;
            bed = b0;
        }
        var bed_col = textureLoad(scene_tex, qb, 0).rgb;
        let thick = max(length(bed.xyz - eye) - surf_d, 0.0);
        let deep = max(in.world.y - bed.y, 0.0);
        // Caustics: the net of light the waves focus onto the bed, where the sun reaches it (its own shadow).
        if (bed.w < SKY_DEPTH && sun_light > 0.0) {
            // In very shallow water (under a block and a half over the bed) the net fades out: over a grass bank it
            // read as a bright green-yellow web in one odd cell beside a fall (Nate, 14 Dec). Toggle
            // TERRANE_WATER_SHALLOW_NET=off keeps it (SHALLOW_NET 0).
            let shallow = mix(1.0, smoothstep(0.4, 1.5, deep), SHALLOW_NET);
            let k = water_caustic(water_entry(bed.xyz, in.world.y), t) * CAUSTIC * exp(-CAUSTIC_FADE * deep) * shallow
                * (1.0 - smoothstep(32.0, 90.0, surf_d)) * sun_light;
            if (k > 0.0) {
                bed_col += (bed_col * 1.1 + light_color() * 0.10) * k * shadow(bed.xyz, vec3<f32>(0.0, 1.0, 0.0));
            }
        }
        // The light from the bed travels down and back up: the water takes red first, then green.
        // Very shallow clear water never shows less than SHALLOW_TINT blocks of water body, so a thin sheet over a
        // pale bank reads as water, not a grey-white pane (Nate's pick, 14 Dec). TERRANE_WATER_SHALLOW_TINT=off: 0.
        // A sloped top (a ramp down to a fall) sits over a steep bank: what shows through is the pale bank wall, which
        // read as a grey pane on the GPU (PC, 14 Dec). Ramps take a thicker floor of body colour, flat water the plain one.
        let ramp_k = smoothstep(0.03, 0.12, 1.0 - abs(geo_n.y));
        var trans = exp(-WATER_ABSORB * max(thick + deep, SHALLOW_TINT * mix(1.0, 1.5, ramp_k)));
        var deep_b = deep;
        if (placed) {
            // Poured water is a body of its own, however thin its sheet: it never shows less than about three blocks and a
            // half of water over the ground, so a puddle from a bucket reads as water and not as a wet stain.
            trans = min(trans, exp(-WATER_ABSORB * 7.0));
            deep_b = max(deep, 1.5);
        }
        let body = mix(WATER_SHALLOW, WATER_DEEP, 1.0 - exp(-0.12 * deep_b)) * light * sh;
        c = bed_col * trans + body * (vec3<f32>(1.0) - trans);
        // A line where something stands in the water: the straight-down depth to it is less than CONTACT.
        let deep0 = in.world.y - b0.y;
        // Only from above: seen from under its level (the upper river behind a fall, from a low view), the depth behind
        // lies above the surface, deep0 goes negative and the contact line filled the whole top with white foam.
        contact = (1.0 - smoothstep(CONTACT * 0.6, CONTACT, deep0)) * select(0.0, 1.0, b0.w < SKY_DEPTH && deep0 > -0.05 && eye.y > in.world.y) * top * (1.0 - in.placed);
        // Sky reflection, strongest at a glancing look (Schlick's Fresnel term, water f0 = 0.02).
        let cosv = max(dot(-vd, n), 0.0);
        let fres = 0.02 + 0.98 * pow(1.0 - cosv, 5.0);
        var r = reflect(vd, n);
        r.y = abs(r.y);
        var mirror = sky_color(r);
        var kr = fres * 0.85;
        // The world in the mirror (LOOK_REFLECT): only where the reflection shows (a glancing look) and the surface is
        // near enough for the march to find anything; a calmer normal, so banks and trees mirror as shapes, not noise.
        // A hit is held to at least REFLECT_FLOOR (eased in from fres 0.04 to 0.15), so a bank across a clear lake
        // reads as a mirror image rather than a faint smudge over the bed.
        if (look_on(LOOK_REFLECT) && fres > 0.04 && surf_d < 160.0 && !placed) {
            var rr = reflect(vd, normalize(mix(n, vec3<f32>(0.0, 1.0, 0.0), 0.55)));
            rr.y = abs(rr.y);
            let hit = ssr(in.world, rr, surf_d);
            mirror = mix(mirror, hit.rgb, hit.a);
            kr = mix(kr, max(kr, REFLECT_FLOOR * smoothstep(0.04, 0.15, fres)), hit.a);
        }
        // A top seen from underneath with the eye out of the water (the upper river behind a translucent fall, from
        // below its level): no sky mirror from below.
        if (top > 0.5 && eye.y < in.world.y) {
            kr = 0.0;
        }
        c = mix(c, mirror, kr);
    } else {
        let k = 1.0 - exp(-clamp(in.depth, 0.0, 15.0) * DEPTH_FADE);
        c = mix(WATER_SHALLOW, WATER_DEEP, k) * light * sh;
        alpha = mix(0.5, 0.93, k);
    }
    // Glare: every quarter-block cell tilts its normal a little, by a hash that drifts over time. Only
    // the cells the sun reflects into the eye catch it, so the surface sparkles rather than streaks.
    // A tilt of at most 0.07 turns the reflection by under 0.15 radians, so where the flat surface's reflection is
    // further than that from the eye (dot under 0.9, where pow(.., 160) is below 1e-7) no cell can catch the sun and
    // the hashing and trig are skipped: the same picture for a fraction of the pixels' work.
    let flat_glint = dot(reflect(-g.sun.xyz, vec3<f32>(0.0, 1.0, 0.0)), -vd);
    if (flat_glint > 0.9) {
        let qcell = floor(in.world.xz * 4.0) / 4.0;
        let h1 = hash3(vec3<f32>(qcell, 1.0));
        let h2 = hash3(vec3<f32>(qcell, 2.0));
        let nq = normalize(vec3<f32>(
            sin(qcell.x * 3.0 + t * 2.0 + h1 * 6.28) * 0.07,
            1.0,
            cos(qcell.y * 2.7 + t * 1.7 + h2 * 6.28) * 0.07
        ));
        let sp = pow(max(dot(reflect(-g.sun.xyz, nq), -vd), 0.0), 160.0);
        c += light_color() * sp * 1.6 * sh;
    }
    // Shoreline foam: iso-lines of the smoothed land fraction. Around a point, land_n / 4 is the share of
    // the four nearby cells that are land. Along a straight shore that is 0.5 on the shore line and falls
    // to 0 one cell out, so a level of LINE_S sits about 0.12 of a cell into the water, and it follows a
    // diagonal shore as a smooth curve, stepped on the texel grid. The offshore line uses the same method on the
    // deeper-water share.
    let wob = 0.03 * sin(t * 1.4 + in.world.x * 0.6 + in.world.z * 0.45);
    let wob2 = 0.04 * sin(t * 0.7 + in.world.x * 0.21 - in.world.z * 0.3);
    // Band half-width in share units, widened by fwidth so the line stays one pixel or so when it is far away.
    let band = 0.06 + 2.0 * fw_land;
    // The offshore band is wider than the shore band, so the line reads from above, where a thin line
    // falls between pixels.
    let band2 = 0.12 + 2.0 * fw_deep;
    let line = 1.0 - smoothstep(band * 0.5, band, abs(s_land + wob - LINE_S));
    // The offshore line sits only on the outer ring of the shallows (depth 1).
    let line2 = (1.0 - smoothstep(band2 * 0.5, band2, abs(s_deep + wob2 - LINE_S))) * in.ring * 0.75;
    // The sea gets the full lines; rivers and lakes above it a softer rim.
    let at_sea = 1.0 - 0.45 * smoothstep(SEA_F + 1.5, SEA_F + 2.0, in.world.y);
    var rings = ripples(in.world, t, fw) * top;
    // Rain on open still water: the same rings the puddles show (`rain_rings`), only where the sky reaches the surface
    // (no rings under a roof or a tree), fading with the current (a river's surface is moving) and with distance.
    // `TERRANE_WATER_RAIN=off` leaves it to the old beads (wat.lens.z).
    if (wat.lens.z > 0.5 && g.weather.x > 0.02 && top > 0.5 && g.cam.w < 0.5) {
        let open = sky_open(in.world + vec3<f32>(0.0, 0.3, 0.0));
        let near = 1.0 - smoothstep(30.0, 60.0, surf_d);
        rings = max(rings, rain_rings(in.world.xz, g.sky_time.z) * g.weather.x * open * near * (1.0 - fs * 0.8) * 0.75);
    }
    // Cascade: on a sloped top, and down every side face (a fall's sheet, a step's face), the water runs downhill in
    // white streaks, on the texel grid like the rest of the foam. A side face is upright, so it takes the full look.
    let tilt = select(1.0 - abs(geo_n.y), 1.0, in.face != 2.0 && in.face != 3.0);
    // A side face lies exactly on a block boundary, so floor(world * 16) along its normal flips between two texels
    // from pixel to pixel and the lanes' hashes turn to hair-lines (worst from inside a fall). Step a hair into the
    // face first so every pixel of it floors the same way.
    let face_in = in.world - geo_n * 0.01;
    // Texels per pixel: where a sixteenth-block lane is thinner than a pixel (far off, or at a grazing angle) the
    // streak patterns alias into dense hair-lines, so they fade out there.
    let tex_fade = 1.0 - smoothstep(0.45, 0.9, length(fwidth(in.world)) * 16.0);
    var cascade = 0.0;
    // Poured water's top is sloped by its own level, and its streaks follow the flow field instead (no cascade there).
    // With falls v2 a sloped top (the lip bent down into a fall) keeps the flowing surface and its current streaks:
    // the cascade's pale tint and dashes made a flat white band cut off from the river (Nate, 14 Dec). The sheet
    // takes over at the fall's face.
    let v2_top = wat.t.w > 1.5 && in.face == 2.0;
    if (tilt > 0.08 && in.face != 3.0 && !(placed && in.face == 2.0) && !v2_top) {
        // Eighth-block lanes on the grid; down each lane the height (on the texel grid) runs the streaks, so they
        // fall with the water on any slope without needing its direction.
        let tex = floor(face_in * 16.0) / 16.0;
        let cellq = floor(tex.xz * 8.0);
        let h = hash3(vec3<f32>(cellq, 3.0));
        let streak = step(0.5 + 0.25 * h, fract(tex.y * 0.8 + t * (0.9 + 0.6 * h) + h * 9.0));
        // On a gently sloped top (a ramp just above a fall's lip) the texel-snapped height bands cut each lane into
        // short angled dashes that read as glitches (Nate, 13 Dec): with falls v2 only steep tops keep the dashes.
        let top_gate = select(1.0, smoothstep(0.35, 0.6, tilt), wat.t.w > 1.5 && in.face == 2.0);
        cascade = streak * tex_fade * smoothstep(0.08, 0.35, tilt) * top_gate * 0.7 + smoothstep(0.15, 0.6, tilt) * 0.3;
    }
    // Falls v2 (TERRANE_FALLS_V2, wat.t.w = 2): an upright face is a falling sheet. Deeper and nearly opaque, with
    // thin pale streaks racing down sixteenth-block lanes, each lane its own speed and gap, faster lower down.
    // A top seen from below its level with the eye in the air is the lip of a fall bent down toward the eye (the
    // ramp slope): it takes the sheet look too, or it reads as a flat turquoise pane of glass (PC check, 13 Dec).
    let under_top = in.face == 2.0 && eye.y < in.world.y && g.cam.w < 0.5;
    let sheet_on = wat.t.w > 1.5 && ((in.face != 2.0 && in.face != 3.0) || under_top);
    var sheet_s = 0.0;
    var side_churn = 0.0;
    if (sheet_on) {
        let tex = floor(face_in * 16.0) / 16.0;
        // Lanes sway sideways as the water drops (snapped to the texel grid), so streaks wriggle instead of ruling
        // straight lines down the block.
        // On a bent-down top the fall runs along the face toward the eye, not down y.
        // On a bent-down top seen from below the lanes run straight away from the eye along the river (the fall's own
        // direction is unknown here), so they read as water sliding over the lip, not as rays from one point.
        let ty = select(tex.y, -(tex.x - tex.z) * 0.7, under_top);
        let across = tex.x + tex.z;
        let sway = floor((sin(ty * 1.9 + t * 2.6 + across * 3.1) * 0.05 + sin(ty * 4.3 - t * 1.7) * 0.025) * 16.0) / 16.0;
        let lane = floor((across + sway) * 16.0);
        let lh = hash3(vec3<f32>(lane, 0.0, 41.0));
        let lh2 = hash3(vec3<f32>(lane, 1.0, 43.0));
        let ph = fract(ty * (0.22 + 0.2 * lh2) + t * (1.4 + 1.3 * lh) + lh * 7.0);
        let len = 0.10 + 0.22 * lh2;
        sheet_s = step(1.0 - len, ph) * mix(0.55, 1.0, (ph - (1.0 - len)) / len) * step(0.25, fract(lh * 5.3));
        sheet_s *= (1.0 - smoothstep(40.0, 80.0, surf_d)) * tex_fade;
        // From below the lip any lines on it recede to one vanishing point like rays; the mottled body carries it.
        sheet_s *= select(1.0, 0.0, under_top);
        cascade = 0.0;
        // A side face with air beside it along the face (red 255, water.rs) is the fall's outer edge: seen side-on it
        // read as a thin glassy strip (Nate, 13 Dec). It churns white instead: half-block foam cells boiling down it.
        if (!under_top && in.flow > 254.5) {
            let cq = floor(vec2<f32>((tex.x + tex.z) * 4.0, (tex.y + t * 2.2) * 3.0));
            let ch = hash3(vec3<f32>(cq, 61.0));
            let boil = 0.5 + 0.5 * sin(ch * 6.283 + t * (3.0 + 3.0 * hash3(vec3<f32>(cq, 63.0))));
            side_churn = mix(0.55, 0.95, step(0.35, boil) * boil) * (1.0 - smoothstep(50.0, 90.0, surf_d));
        }
    }
    // Flecks of foam riding the current, on the texel grid, so a river reads as moving from any distance.
    // They thin out with the current's strength (fewer of them, never slower), so they fade into still water.
    var fleck = 0.0;
    var streak_w = 0.0;
    if (fs > 0.01 && wat.t.w < 0.5) {
        let fq = floor(drift * 8.0);
        let fh = hash3(vec3<f32>(fq, 11.0));
        fleck = step(1.0 - 0.025 * fs, fh) * 0.7 * (1.0 - smoothstep(24.0, 60.0, surf_d));
    }
    if (fs > 0.01 && wat.t.w > 0.5) {
        streak_w = flow_streaks(in.world.xz, fdir, fs, t, surf_d, field);
    }
    // (No wave-crest blobs here: two crossed cosines drew a lattice of soft round pale spots on open water, from above
    // a field of blurry dots. The glare cells and the rain rings are the surface's only still-water detail.)
    // The shore lines belong to flat water; on a ramp the shares' gradient solve degenerates into speckle.
    let flat = 1.0 - smoothstep(0.04, 0.1, tilt);
    let streaks_on = wat.t.w > 0.5;
    // With the streaks on, cascades and current streaks are water, not foam: a lighter, bluer body colour. A little
    // white stays in the cascade where it falls steeply.
    let cas_foam = select(cascade, cascade * 0.3, streaks_on);
    let foam = clamp(max(max(line * 0.92, line2) * top * at_sea * flat, max(max(contact * 0.85, rings * 0.9), max(cas_foam, fleck))), 0.0, 1.0);
    let lit = max(light, 0.35);
    c = mix(c, WATER_FOAM * lit * mix(1.0, sh, 0.5), foam);
    if (streaks_on) {
        let wet = mix(c, WATER_PALE * lit, 0.6);
        let cas_w = cascade * 0.7;
        c = mix(c, wet, max(streak_w * 0.8, cas_w));
        alpha = max(alpha, max(streak_w * 0.7, cas_w * 0.9));
    }
    if (sheet_on) {
        // Shade toward the blue-purple of deep water (never black), then lay the streaks over it.
        // A solid curtain like the refs: mostly the falls' own deep blue, little of the world behind.
        // Bulges of lighter and darker water rolling down the sheet, stepped on the texel grid, break up the box.
        let tq = floor(face_in * 16.0) / 16.0;
        var roll = sin(tq.y * 2.2 + t * 4.6 + (tq.x + tq.z) * 1.3) * sin((tq.x + tq.z) * 2.7 - tq.y * 0.6 + t * 1.1);
        if (under_top) {
            // Cells that churn lighter and darker over time: moving water with no lines to converge.
            // Half-block cells drifting along the surface, so the lip reads as water sliding, not grain.
            let cq = floor(tq.xz * 2.0 + vec2<f32>(t * 0.9, -t * 0.9));
            roll = sin(hash3(vec3<f32>(cq, 57.0)) * 6.283 + t * (2.0 + 2.0 * hash3(vec3<f32>(cq, 59.0))));
        }
        // Stronger bulges on the lip seen from below, so it reads as moving water rather than a flat pane.
        // The river's own teal (between its shallow and deep colours), so the current carries over the lip into the
        // sheet with no change of colour (Nate, 14 Dec); the old sky blue read as a separate glass box.
        let body = mix(WATER_SHALLOW, WATER_DEEP, 0.35) * max(lit, 0.5) * (1.0 + select(0.16, 0.3, under_top) * floor(roll * 3.0) / 3.0);
        // The sheet keeps only a little of the surface colour under it: seen low, an upright face catches the bright
        // sky reflection, which turned the upper sheet into a flat white panel (PC check, 13 Dec).
        c = mix(min(c, body * 1.5), body, 0.75);
        c = mix(c, mix(WATER_PALE, WATER_FOAM, 0.4) * lit, sheet_s * 0.8);
        c = mix(c, WATER_FOAM * lit * mix(1.0, sh, 0.5), side_churn);
        alpha = max(alpha, 0.9);
    }
    // Warm block light (atmosphere.wgsl `block_light`, the same pools as the solid blocks): it lifts the water's own
    // colour and lays a faint warm sheen on the surface. `lamp` is the level in four steps; 0.93 maps them back to
    // about levels 0, 5, 9 and 14.
    let bl = block_light(in.lamp * 0.93, in.world);
    c = c * (vec3<f32>(1.0) + 0.6 * bl) + bl * 0.12;
    alpha = max(alpha, foam);
    return vec4<f32>(fog_mix(c, in.world), alpha);
}

// Underwater light shafts: one fullscreen pass, added over the frame while the eye is under the water. From each
// pixel it walks the view ray through the water (to the first solid thing, at most SHAFT_REACH blocks) and adds the
// light that reaches each step: the caustic sheet the surface focuses straight down along the bent sun, cut by the
// sun's shadow map, so a cliff or a boat leaves a dark lane in the water. The sheets sit in the world (they do not
// follow the screen), move with the waves, and step in quarter blocks, as the rest of the look does.
const SHAFT_STEPS = 10u;
const SHAFT_REACH = 40.0;
const SEA_F = 47.0;
// Fade of the caustic net in very shallow water: 1 on, 0 off (water.rs swaps it for TERRANE_WATER_SHALLOW_NET=off).
const SHALLOW_NET: f32 = 1.0;
// Least water body (blocks of light path) a top shows over its bed; water.rs swaps it to 0 for TERRANE_WATER_SHALLOW_TINT=off.
const SHALLOW_TINT: f32 = 8.0;

@vertex
fn vs_full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let x = f32((i << 1u) & 2u);
    let y = f32(i & 2u);
    return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

// A soft band of light where the surface gathers it: quarter-block steps, two slow crossing waves.
fn shaft_band(p: vec2<f32>, t: f32) -> f32 {
    let q = floor(p * 4.0) / 4.0;
    let a = sin(q.x * 1.25 + t * 0.40 + 1.8 * sin(q.y * 0.55 + t * 0.30));
    let b = sin(q.y * 1.10 - t * 0.35 + 1.8 * sin(q.x * 0.50 - t * 0.2));
    return smoothstep(0.35, 0.85, a * b);
}

@fragment
fn fs_shafts(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let top = g.cam.w;
    if (top < 0.5 || g.sky_sun.y < -0.05) { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
    let q = vec2<i32>(frag.xy);
    let hit = depth_world(q);
    let eye = g.cam.xyz;
    let dir = normalize(hit.xyz - eye);
    var reach = SHAFT_REACH;
    if (hit.w < SKY_DEPTH) { reach = min(reach, length(hit.xyz - eye)); }
    // Above the surface the ray leaves the water.
    if (dir.y > 1e-3) { reach = min(reach, max(top - eye.y, 0.0) / dir.y); }
    let t = wat.t.x;
    let jitter = fract(52.9829189 * fract(dot(frag.xy, vec2<f32>(0.06711056, 0.00583715))));
    var acc = 0.0;
    for (var i = 0u; i < SHAFT_STEPS; i++) {
        let f = (f32(i) + jitter) / f32(SHAFT_STEPS);
        let s = eye + dir * reach * f;
        let deep = top - s.y;
        if (deep < 0.0) { continue; }
        let band = shaft_band(water_entry(s, top), t);
        if (band <= 0.001) { continue; }
        acc += band * shadow(s, g.sun.xyz) * exp(-0.045 * deep);
    }
    acc = acc / f32(SHAFT_STEPS) * reach / SHAFT_REACH;
    let sun_light = dot(light_color(), vec3<f32>(0.33)) * smoothstep(-0.03, 0.2, g.sky_sun.y);
    let col = vec3<f32>(0.70, 0.93, 1.0) * acc * wat.t.z * sun_light;
    return vec4<f32>(col, 1.0);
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
    // Lit like the world around it: the sky's ambient light plus the sun or moon on the face, so glass goes dim at
    // night and under cloud instead of glowing. Baked block light is already in the tint (it only brightens).
    let direct = light_color() * max(dot(n, g.sun.xyz), 0.0) * 0.5;
    let shade_g = clamp(ambient_sky() * 1.15 + direct, vec3<f32>(0.0), vec3<f32>(1.05));
    let lit = i.tint * shade_g;
    let seen = sky_color(reflect(-view, n)) * mix(0.25, 1.0, daylight());
    var col = mix(lit, seen, 0.5 * fres);
    // A deeper tint is more opaque, so stained glass keeps its colour; plain glass stays a pale film.
    let sat = max(i.tint.r, max(i.tint.g, i.tint.b)) - min(i.tint.r, min(i.tint.g, i.tint.b));
    var alpha = mix(0.3, 0.7, fres) + 0.25 * sat * (1.0 - fres);
    // No rim lines or glints: glass is one smooth tinted sheet, so neighbouring blocks and panes read as one piece.
    return vec4<f32>(fog_mix(col, i.world), alpha);
}

// The waterline and the wet lens, over the finished frame (alpha-blended, no depth). With the eye just above the
// surface, the part of the view whose lens point (LENS_AT along the ray) is under the water gets the underwater
// colour, with a bright wobbling meniscus on the line, so bobbing at the top shows the view split in two. After the
// eye comes up, drops run down the lens on the 8-pixel grid and a teal rim fades from the edges as it dries.
const LENS_AT = 0.3;

@fragment
fn fs_lens(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let q = vec2<i32>(frag.xy);
    let hit = depth_world(q);
    let eye = g.cam.xyz;
    let dir = normalize(hit.xyz - eye);
    let t = wat.t.x;
    var col = vec3<f32>(0.0);
    var a = 0.0;
    let line = wat.lens.x;
    if (line > 0.0) {
        // The line wobbles gently and steps on a 4-pixel grid, like the rest of the look.
        let fx = floor(frag.x / 4.0) * 4.0;
        let wob = 0.0035 * sin(fx * 0.011 + t * 1.7) + 0.002 * sin(fx * 0.029 - t * 1.1);
        let p = eye.y + dir.y * LENS_AT - (line + wob);
        if (p < 0.0) {
            // A near-opaque veil, thicker the further down the look goes. The depth buffer holds the bed, which says
            // nothing about the water in front of the lens, and the surface itself is cut by the near plane this
            // close, so what lies under the line is drawn as the water's own colour rather than seen through.
            col = under_color(dir, 0.0);
            a = 0.82 + 0.15 * clamp(-dir.y * 2.0, 0.0, 1.0);
        }
        let rim = 1.0 - smoothstep(0.0012, 0.003, abs(p));
        col = mix(col, WATER_FOAM * max(water_daylight(), 0.35), rim);
        a = max(a, rim * 0.75);
    }
    let wet = wat.lens.y;
    if (wet > 0.0) {
        let dims = vec2<f32>(textureDimensions(scene_depth));
        let uv = frag.xy / dims;
        let lane = floor(frag.x / 8.0);
        let lh = hash3(vec3<f32>(lane, 5.0, 1.0));
        let fall = t * (30.0 + 70.0 * lh);
        let row = floor((frag.y - fall) / 8.0);
        let dh = hash3(vec3<f32>(lane, row, 2.0));
        let drop = step(0.9, dh) * step(0.35, lh);
        // A trail of thinner water above each drop.
        let trail = step(0.9, hash3(vec3<f32>(lane, row + 1.0, 2.0))) * step(0.35, lh) * 0.4;
        let rimv = smoothstep(0.45, 0.75, length((uv - vec2<f32>(0.5)) * vec2<f32>(1.0, 0.8)));
        let k = max(drop, trail) * 0.28 + rimv * 0.22;
        let c2 = mix(vec3<f32>(0.36, 0.62, 0.66), WATER_FOAM, drop);
        let aw = k * wet;
        col = mix(col, c2 * max(water_daylight(), 0.4), aw / max(a + aw, 1e-4));
        a = max(a, aw);
    }
    return vec4<f32>(col, a);
}
