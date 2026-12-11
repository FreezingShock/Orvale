// GPU view-frustum culling of chunk draws. Driven by gpu_cull.rs.
// Keep SLOTS equal to 2 * pool::PAGE_SLOTS (and PAGE to pool::PAGE_SLOTS), and the Record and Params layouts equal to pool.rs and gpu_cull.rs.

struct Record {
    mn: vec3<f32>,
    first: u32,
    mx: vec3<f32>,
    count: u32,
    lod: u32,
    far: u32,
    mid: u32,
}

struct Params {
    planes: array<vec4<f32>, 6>,
    eye: vec4<f32>,
}

// Leaf-range trim distances (blocks, from the eye to the chunk box): match CARD_NEAR + 1 and INNER_FAR + 1 in
// shader.wgsl, past which those vertices are collapsed anyway.
const CARD_RANGE: f32 = 49.0;
const INNER_RANGE: f32 = 29.0;

const SLOTS: u32 = 8192u; // both record kinds: opaque at 0.., leaves at PAGE_SLOTS..

@group(0) @binding(0) var<uniform> P: Params;
@group(0) @binding(1) var<storage, read> recs: array<Record>;
@group(0) @binding(2) var<storage, read_write> args: array<u32>;
// Per slot, its position in the draw order of its kind (pool.rs `draw_rank`). Entry `kind * PAGE + rank` is the draw.
@group(0) @binding(3) var<storage, read> draw_rank: array<u32>;

const PAGE: u32 = 4096u; // pool::PAGE_SLOTS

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

@compute @workgroup_size(64)
fn cull(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= SLOTS) {
        return;
    }
    let r = recs[i];
    let show = r.count > 0u && in_frustum(r.mn, r.mx);
    // The fourth value is the draw's first instance: the level of detail, read by the crossfade in the shaders.
    let rank = draw_rank[i];
    // eye.w: bit 0 the leaf-range trim, bit 1 indexed leaf draws (leaf_index.rs).
    let flags = u32(P.eye.w);
    var n = r.count;
    if ((flags & 1u) != 0u) {
        // Nearest point of the box to the eye.
        let d = length(max(max(r.mn - P.eye.xyz, P.eye.xyz - r.mx), vec3<f32>(0.0)));
        if (d > CARD_RANGE) {
            n = r.far;
        } else if (d > INNER_RANGE) {
            n = r.mid;
        }
    }
    let count = select(0u, n, show);
    if ((flags & 2u) != 0u && i >= PAGE) {
        // DrawIndexedIndirect, 5 words: index count, instances, first index, base vertex, first instance. The leaf
        // part's vertices start at `first`; the shared index buffer starts at 0.
        let at = PAGE * 4u + rank * 5u;
        args[at] = count;
        args[at + 1u] = 1u;
        args[at + 2u] = 0u;
        args[at + 3u] = r.first;
        args[at + 4u] = r.lod;
    } else {
        let at = (i / PAGE) * PAGE * 4u + rank * 4u;
        args[at] = count;
        args[at + 1u] = 1u;
        args[at + 2u] = r.first;
        args[at + 3u] = r.lod;
    }
}
