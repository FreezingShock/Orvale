// Cloud cache (cloud_cache.rs). The cloud layers depend only on the view direction and the frame's globals, so they
// are kept in a cube map and refreshed a few faces per frame; the sky pass then reads one texel instead of marching
// 20-40 steps per pixel. Stars, moon, sun, aurora, rainbow and bolt stay per pixel and sharp.
//
// Group 0 is the frame's globals. In the sky pass, group 1 is the cube and its sampler.

@group(1) @binding(0) var cloud_cube: texture_cube<f32>;
@group(1) @binding(1) var cloud_smp: sampler;

struct FillOut { @builtin(position) clip: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) @interpolate(flat) face: u32 };

@vertex
// The face comes in as the instance index (draw 0..3, face..face+1), so no extra buffer is needed.
fn vs_cloud_fill(@builtin(vertex_index) i: u32, @builtin(instance_index) face: u32) -> FillOut {
    var out: FillOut;
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - vec2<f32>(1.0, 1.0);
    out.clip = vec4<f32>(p, 0.0, 1.0);
    // Texture space: u right, v down, both -1..1.
    out.uv = vec2<f32>(p.x, -p.y);
    out.face = face;
    return out;
}

// The direction of cube face `f` at (u, v), in the order and orientation wgpu samples a cube.
fn cube_dir(f: u32, u: f32, v: f32) -> vec3<f32> {
    switch f {
        case 0u: { return vec3<f32>(1.0, -v, -u); }
        case 1u: { return vec3<f32>(-1.0, -v, u); }
        case 2u: { return vec3<f32>(u, 1.0, v); }
        case 3u: { return vec3<f32>(u, -1.0, -v); }
        case 4u: { return vec3<f32>(u, -v, 1.0); }
        default: { return vec3<f32>(-u, -v, -1.0); }
    }
}

@fragment
fn fs_cloud_fill(in: FillOut) -> @location(0) vec4<f32> {
    let d = normalize(cube_dir(in.face, in.uv.x, in.uv.y));
    // No per-texel jitter: the sky pass magnifies texels, so jitter noise would show as blotches. Twice the march
    // steps instead keep the slabs from banding; the cost is paid a few faces per frame, not per pixel.
    return sky_clouds(d, 0.5, 2);
}

struct SkyOut { @builtin(position) clip: vec4<f32>, @location(0) ndc: vec2<f32> };

@vertex
fn vs_sky_cached(@builtin(vertex_index) i: u32) -> SkyOut {
    var out: SkyOut;
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - vec2<f32>(1.0, 1.0);
    out.clip = vec4<f32>(p, 1.0, 1.0);
    out.ndc = p;
    return out;
}

fn cached_px_per_rad() -> f32 { return 1.0 / max(g.up.w, 0.01) * g.fwd.w * 0.5; }

// As shader.wgsl fs_sky, with the clouds read from the cache.
@fragment
fn fs_sky_cached(in: SkyOut) -> @location(0) vec4<f32> {
    let d = normalize(g.fwd.xyz + in.ndc.x * g.right.w * g.right.xyz + in.ndc.y * g.up.w * g.up.xyz);
    if (g.cam.w > 0.5) { return vec4<f32>(under_color(d, 0.0), 1.0); }
    let jitter = fract(sin(dot(in.clip.xy, vec2<f32>(12.9898, 78.233))) * 43758.5453);
    let px = cached_px_per_rad();
    if (realm_on()) {
        // A cloud-sea realm: the cached upper clouds as usual, then the cloud sea per pixel over the horizon.
        var rcol = sky_below(d);
        if (d.y >= 0.0) {
            var rcl = vec4<f32>(0.0, 0.0, 0.0, 1.0);
            if (d.y > 0.01) { rcl = textureSampleLevel(cloud_cube, cloud_smp, d, 0.0); }
            rcol = sky_finish(sky_apply(sky_base(d, px, jitter), rcl), d, px, jitter);
        }
        let dk = realm_deck(d, jitter);
        return vec4<f32>(rcol * (1.0 - dk.a) + dk.xyz, 1.0);
    }
    if (d.y < 0.0) { return vec4<f32>(sky_below(d), 1.0); }
    var cl = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    if (d.y > 0.01) { cl = textureSampleLevel(cloud_cube, cloud_smp, d, 0.0); }
    return vec4<f32>(sky_finish(sky_apply(sky_base(d, px, jitter), cl), d, px, jitter), 1.0);
}
