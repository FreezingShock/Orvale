// GPU culling of chunk draws. Driven by gpu_cull.rs; the two passes and the depth pyramid are described there.
// Keep SLOTS equal to 2 * pool::PAGE_SLOTS and the Record/Params layouts equal to pool.rs and cull.rs.

struct Record {
    mn: vec3<f32>,
    first: u32,
    mx: vec3<f32>,
    count: u32,
}

struct Params {
    planes: array<vec4<f32>, 6>,
    cur_vp: mat4x4<f32>,
    prev_vp: mat4x4<f32>,
    screen: vec4<f32>,
    // x: 0 = pass A (last frame's pyramid), 1 = pass B (this frame's pyramid). y: 1 when the pyramid is valid.
    mode: vec4<u32>,
}

const SLOTS: u32 = 8192u; // both record kinds: opaque at 0.., leaves at PAGE_SLOTS..
// Slack on the depth test, so a chunk touching a surface is never culled by float error.
const EPS: f32 = 0.00001;

@group(0) @binding(0) var<uniform> P: Params;
@group(0) @binding(1) var<storage, read> recs: array<Record>;
@group(0) @binding(2) var<storage, read_write> args: array<vec4<u32>>;
@group(0) @binding(3) var<storage, read_write> cand: array<u32>;
@group(0) @binding(4) var hiz: texture_2d<f32>;

// True when the box may be inside the frustum. The corner furthest along each plane normal decides.
fn in_frustum(mn: vec3<f32>, mx: vec3<f32>) -> bool {
    for (var i = 0u; i < 6u; i++) {
        let pl = P.planes[i];
        let p = vec3<f32>(
            select(mn.x, mx.x, pl.x >= 0.0),
            select(mn.y, mx.y, pl.y >= 0.0),
            select(mn.z, mx.z, pl.z >= 0.0));
        if (dot(pl.xyz, p) + pl.w < 0.0) {
            return false;
        }
    }
    return true;
}

// True when the box is hidden: its nearest point is behind the deepest depth of the pyramid over the
// box's screen rectangle. A box that touches the eye's plane, or is off screen, is never hidden.
fn hidden(vp: mat4x4<f32>, mn: vec3<f32>, mx: vec3<f32>) -> bool {
    let w = P.screen.x;
    let h = P.screen.y;
    var lo = vec2<f32>(1e30, 1e30);
    var hi = vec2<f32>(-1e30, -1e30);
    var z_min = 1e30;
    for (var c = 0u; c < 8u; c++) {
        let p = vec3<f32>(
            select(mn.x, mx.x, (c & 1u) != 0u),
            select(mn.y, mx.y, (c & 2u) != 0u),
            select(mn.z, mx.z, (c & 4u) != 0u));
        let clip = vp * vec4<f32>(p, 1.0);
        if (clip.w <= 0.0) {
            return false;
        }
        let ndc = clip.xyz / clip.w;
        let s = vec2<f32>((ndc.x * 0.5 + 0.5) * w, (0.5 - ndc.y * 0.5) * h);
        lo = min(lo, s);
        hi = max(hi, s);
        z_min = min(z_min, ndc.z);
    }
    if (hi.x < 0.0 || hi.y < 0.0 || lo.x > w || lo.y > h) {
        return false;
    }
    let x0 = u32(clamp(floor(lo.x), 0.0, w - 1.0));
    let y0 = u32(clamp(floor(lo.y), 0.0, h - 1.0));
    let x1 = u32(clamp(floor(hi.x), 0.0, w - 1.0));
    let y1 = u32(clamp(floor(hi.y), 0.0, h - 1.0));
    // The smallest level whose texels cover the rectangle with at most 2 by 2 of them.
    let span = max(x1 - x0, y1 - y0) + 1u;
    var lvl = 0u;
    for (var l = 0u; l < 16u; l++) {
        if ((1u << l) >= span) {
            lvl = l;
            break;
        }
    }
    lvl = min(lvl, textureNumLevels(hiz) - 1u);
    let xa = x0 >> lvl;
    let xb = x1 >> lvl;
    let ya = y0 >> lvl;
    let yb = y1 >> lvl;
    let occ = max(
        max(textureLoad(hiz, vec2<i32>(i32(xa), i32(ya)), i32(lvl)).x,
            textureLoad(hiz, vec2<i32>(i32(xb), i32(ya)), i32(lvl)).x),
        max(textureLoad(hiz, vec2<i32>(i32(xa), i32(yb)), i32(lvl)).x,
            textureLoad(hiz, vec2<i32>(i32(xb), i32(yb)), i32(lvl)).x));
    return z_min > occ + EPS;
}

@compute @workgroup_size(64)
fn cull(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= SLOTS) {
        return;
    }
    let r = recs[i];
    let inside = r.count > 0u && in_frustum(r.mn, r.mx);
    var show = false;
    if (P.mode.x == 0u) {
        let hid = inside && P.mode.y == 1u && hidden(P.prev_vp, r.mn, r.mx);
        cand[i] = select(0u, 1u, hid);
        show = inside && !hid;
    } else {
        show = inside && cand[i] == 1u && !hidden(P.cur_vp, r.mn, r.mx);
    }
    args[i] = vec4<u32>(select(0u, r.count, show), 1u, r.first, 0u);
}
