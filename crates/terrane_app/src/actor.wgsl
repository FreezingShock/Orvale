// Figures, particles and screen shapes (actor.rs). Appended to shader.wgsl, so it shares the globals, the sky,
// the shadow lookup, the fog and the underwater tint. Kinds: 0 lit, 1 soft shadow, 2 screen, 3 glowing.

struct AOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) nrm: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) @interpolate(flat) kind: f32,
};

@vertex
fn vs_actor(@location(0) pos: vec4<f32>, @location(1) nrm: vec3<f32>, @location(2) color: vec4<f32>) -> AOut {
    var out: AOut;
    if (pos.w > 1.5 && pos.w < 2.5) {
        out.clip = vec4<f32>(pos.xy, 0.0, 1.0);
    } else {
        out.clip = g.view_proj * vec4<f32>(pos.xyz, 1.0);
    }
    out.world = pos.xyz;
    out.nrm = nrm;
    out.color = color;
    out.kind = pos.w;
    return out;
}

// GPU skinning (skin.rs, TERRANE_GPU_SKIN): one figure's joint matrices and hit-flash tint, picked by instance.
struct SkinFigure {
    mats: array<mat4x4<f32>, 15>,
    tint: vec4<f32>,
};
@group(2) @binding(1) var<storage, read> skin_figures: array<SkinFigure>;

@vertex
fn vs_skin(@location(0) pos: vec4<f32>, @location(1) nrm: vec3<f32>, @location(2) color: vec4<f32>,
           @location(3) joint: u32, @builtin(instance_index) fig: u32) -> AOut {
    let f = skin_figures[fig];
    let m = f.mats[joint];
    let w = (m * vec4<f32>(pos.xyz, 1.0)).xyz;
    var out: AOut;
    out.clip = g.view_proj * vec4<f32>(w, 1.0);
    out.world = w;
    out.nrm = normalize((m * vec4<f32>(nrm, 0.0)).xyz);
    // The hit flash as the CPU path does it: each 0..255 channel pulled toward the tint and rounded.
    let c = color.rgb * 255.0;
    out.color = vec4<f32>(round(c + (f.tint.rgb - c) * f.tint.a) / 255.0, color.a);
    out.kind = pos.w;
    return out;
}

// GPU drops (drop_gpu.rs, TERRANE_GPU_DROPS): one part of one dropped item, picked by instance.
struct DropPart {
    model: mat4x4<f32>,
    color: vec4<f32>,
    eye_grow: vec4<f32>,
    // far, kind (0 = the vertex's own), faces kept (0 all, 1 front, 2 back), unused.
    mode: vec4<f32>,
};
@group(2) @binding(2) var<storage, read> drop_parts: array<DropPart>;

@vertex
fn vs_drop(@location(0) pos: vec4<f32>, @location(1) nrm: vec3<f32>, @location(2) color: vec4<f32>,
           @location(3) grow: vec4<f32>, @location(4) centre: vec3<f32>,
           @builtin(instance_index) part: u32) -> AOut {
    let p = drop_parts[part];
    let eye = p.eye_grow.xyz;
    var w = (p.model * vec4<f32>(pos.xyz + grow.xyz * p.eye_grow.w, 1.0)).xyz;
    // A drop's scale is the same on every axis, so the model matrix turns a normal as it is.
    let n = normalize((p.model * vec4<f32>(nrm, 0.0)).xyz);
    let mid = (p.model * vec4<f32>(centre + nrm * p.eye_grow.w, 1.0)).xyz;
    let facing = dot(n, mid - eye);
    let dropped = (p.mode.z == 1.0 && facing >= 0.0) || (p.mode.z == 2.0 && facing <= 0.0);
    if (p.mode.x > 0.0) { w = w + normalize(w - eye) * p.mode.x; }
    var out: AOut;
    out.clip = g.view_proj * vec4<f32>(w, 1.0);
    // Every corner of a face takes the same answer, so a dropped face is three points in one place, off screen.
    if (dropped) { out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0); }
    out.world = w;
    out.nrm = n;
    out.color = color;
    out.kind = pos.w;
    if (p.mode.y > 0.0) {
        out.color = p.color;
        out.kind = p.mode.y;
    }
    return out;
}

// Instanced boxes (gpu_particles.rs, TERRANE_GPU_PARTICLES): the 12 triangles Frame::cube / Frame::streak write,
// from the vertex index. Face k (0..2) lies along half-axis k, + side then - side; its corners go -u-w, +u-w, +u+w,
// -u+w with u, w the next two half-axes.
@vertex
fn vs_box(@builtin(vertex_index) vi: u32, @location(0) centre: vec4<f32>, @location(1) a0: vec3<f32>,
          @location(2) a1: vec3<f32>, @location(3) a2: vec3<f32>, @location(4) color: vec4<f32>) -> AOut {
    let axes = array<vec3<f32>, 3>(a0, a1, a2);
    let face = vi / 6u;
    let k = face / 2u;
    var sign = 1.0;
    if (face % 2u == 1u) { sign = -1.0; }
    let corner = array<u32, 6>(0u, 1u, 2u, 0u, 2u, 3u)[vi % 6u];
    let su = array<f32, 4>(-1.0, 1.0, 1.0, -1.0)[corner];
    let sw = array<f32, 4>(-1.0, -1.0, 1.0, 1.0)[corner];
    let out_ = axes[k] * sign;
    let w = centre.xyz + out_ + axes[(k + 1u) % 3u] * su + axes[(k + 2u) % 3u] * sw;
    var o: AOut;
    o.clip = g.view_proj * vec4<f32>(w, 1.0);
    o.world = w;
    // An axis-aligned face has the exact unit normal the CPU path writes. `normalize` goes through an approximate inverse
    // square root, which can land a hair under 1 and move a lit colour by one level.
    var n = normalize(out_);
    if (out_.y == 0.0 && out_.z == 0.0) { n = vec3<f32>(select(-1.0, 1.0, out_.x > 0.0), 0.0, 0.0); }
    else if (out_.x == 0.0 && out_.z == 0.0) { n = vec3<f32>(0.0, select(-1.0, 1.0, out_.y > 0.0), 0.0); }
    else if (out_.x == 0.0 && out_.y == 0.0) { n = vec3<f32>(0.0, 0.0, select(-1.0, 1.0, out_.z > 0.0)); }
    o.nrm = n;
    o.color = color;
    o.kind = centre.w;
    return o;
}

// Fog toward the sky, or the underwater mix, as the world does it.
fn actor_fog(lit: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    if (g.cam.w > 0.5) { return under_mix(lit, world); }
    if (length(world - g.cam.xyz) < 0.001) { return lit; }
    return sky_fog(lit, world);
}

@fragment
fn fs_actor(in: AOut) -> @location(0) vec4<f32> {
    let k = in.kind;
    // The face normal from the screen derivatives, taken before any branch (they need uniform control flow).
    var fn_ = normalize(cross(dpdx(in.world), dpdy(in.world)));
    if (dot(fn_, g.cam.xyz - in.world) < 0.0) { fn_ = -fn_; }
    if (k > 3.5) {
        // A block's own picture turning (a door swinging): lit as the prop layer lights that block when it stands
        // still, so the turn and the rest match. The shadow and lanterns are read at one point of the cell (in.nrm is its centre).
        // The face normal rides in the kind (actor.rs `prop_kind`): 1/2048ths over 4, a turn about +y in 1024 steps, or
        // 1024 for up and 1025 for down. The screen-derivative normal went wrong along triangle edges.
        // Above the normal's 1026 codes ride the six sides of the cell that touch a solid block (as terrane_props `tag`).
        let all = u32(round((k - 4.0) * 2097152.0));
        let code = all % 1026u;
        let above = all / 1026u;
        let sides = above & 63u;
        // The cell's baked block light rides above the sides: 0 is not baked, else the level plus one (actor.rs `prop_kind`).
        let baked = above >> 6u;
        var pn = vec3<f32>(0.0, 1.0, 0.0);
        var face = 2u;
        if (code < 1024u) {
            let a = f32(code) * (6.28318530718 / 1024.0);
            pn = vec3<f32>(cos(a), 0.0, sin(a));
            if (abs(pn.x) > abs(pn.z)) { face = select(1u, 0u, pn.x > 0.0); } else { face = select(5u, 4u, pn.z > 0.0); }
        } else if (code > 1024u) {
            pn = vec3<f32>(0.0, -1.0, 0.0);
            face = 3u;
        }
        // Contact occlusion as the prop layer has it at rest (atmosphere.wgsl contact_ao), from the fragment's place in the cell.
        var ao = 0.0;
        if (sides != 0u) { ao = contact_ao(sides, in.world - (in.nrm - vec3<f32>(0.5)), face); }
        let occ = mix(vec3<f32>(1.0), PROP_AO_SHADE, ao * g.env.z);
        let up = vec3<f32>(0.0, 1.0, 0.0);
        let amb = mix(ambient_ground(), ambient_sky(), pn.y * 0.5 + 0.5) * (1.0 - 0.07 * abs(pn.x) - 0.15 * abs(pn.z)) * occ;
        // The very point the standing shape is shaded from (fine.wgsl: the cell's middle, a fifth of the way up), rebuilt
        // with floor: the interpolated centre is a hair off per pixel, and the middle of a cell lies on a shadow-grid line,
        // so a turning leaf speckled and went darker than the standing one.
        let at = floor(in.nrm) + vec3<f32>(0.5, 0.2, 0.5);
        let sun = light_color() * max(dot(pn, g.sun.xyz), 0.0) * 0.85 * shadow(at, up) * mix(vec3<f32>(1.0), occ, 0.5);
        // The baked level the standing shape takes (the prop layer, fine.wgsl), or the nearest lanterns where none is
        // baked: lanterns alone left a turning trapdoor dark beside a candle, a glow stone or a wall that hides it.
        var lamps = vec3<f32>(0.0);
        if (baked > 0u && look_on(LOOK_BAKED)) {
            lamps = block_light(f32(baked - 1u) / 15.0, at);
        } else {
            lamps = lamp_light(at, up);
        }
        let lit = in.color.rgb * (amb + sun + lamps);
        return vec4<f32>(actor_fog(lit, in.world), in.color.a);
    }
    if (k > 1.5 && k < 2.5) {
        return in.color;
    }
    if (k > 0.5 && k < 1.5) {
        // Soft round shadow: strongest in the middle, gone at the rim. Blue-purple, never black.
        let r = length(in.nrm.xy);
        let a = in.color.a * (1.0 - smoothstep(0.35, 1.0, r));
        return vec4<f32>(in.color.rgb, a);
    }
    if (k > 3.1 && k < 3.4) {
        // The enchant glint over a held item: a pale base tint that breathes, a bright diagonal band sweeping across
        // in screen-aligned steps (so it reads as pixels, not a smooth gradient) and a few fine sparkles.
        let p = in.world - g.cam.xyz;
        let q = floor(vec2<f32>(dot(p, g.right.xyz), dot(p, g.up.xyz)) / 0.016);
        let s = (q.x * 0.6 + q.y * 0.8) * 0.016;
        let t = g.sky_time.z;
        let cyc = fract(s / 0.55 - t * 0.5);
        let band = smoothstep(0.0, 0.06, cyc) * (1.0 - smoothstep(0.06, 0.3, cyc));
        let spark = step(0.94, fract(s / 0.17 + t * 0.23 + q.x * 0.013)) * 0.5;
        let strength = clamp(0.10 + 0.04 * sin(t * 1.7 + s * 9.0) + band * 0.55 + spark, 0.0, 1.0);
        let rgb = mix(in.color.rgb, vec3<f32>(1.0), band * 0.35 + spark * 0.3);
        return vec4<f32>(actor_fog(rgb, in.world), in.color.a * strength);
    }
    if (k > 2.5) {
        return vec4<f32>(actor_fog(in.color.rgb * 1.1, in.world), in.color.a);
    }
    let n = normalize(in.nrm);
    let ambient = mix(ambient_ground(), ambient_sky(), n.y * 0.5 + 0.5) * (1.0 - 0.035 * abs(n.x) - 0.06 * abs(n.z));
    // The sun's shadow map: the figure stands in the shade of trees and houses like the world does.
    // Lantern light is the same per-pixel term the terrain takes (shader.wgsl `shade`), so a figure or the hand
    // indoors at night is lit by the lanterns beside it, not left to the sky alone (it read near-black navy before).
    let lamp = lamp_light(in.world, n);
    let lit = lamp_shoulder(in.color.rgb * (ambient + light_color() * max(dot(n, g.sun.xyz), 0.0) * 0.85 * shadow(in.world, n)
        + lamp), lamp.r);
    // A warm rim on the side away from the camera, so the figure reads against dark ground.
    let view = normalize(g.cam.xyz - in.world);
    let rim = pow(1.0 - max(dot(n, view), 0.0), 3.0) * 0.18;
    return vec4<f32>(actor_fog(lit + light_color() * rim * in.color.rgb, in.world), in.color.a);
}
