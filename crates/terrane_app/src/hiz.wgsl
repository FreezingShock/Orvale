// Depth pyramid for occlusion culling (see gpu_cull.rs). Standard depth: 0 is near, 1 is far.
// Level 0 is the depth buffer. Each level above holds the farthest (largest) depth of the 2x2 texels below
// it, so a texel reports how far the scene reaches over its area. Texels outside the screen are 0.

@group(0) @binding(0) var depth_in: texture_depth_2d;
@group(0) @binding(1) var level0: texture_storage_2d<r32float, write>;

@compute @workgroup_size(8, 8)
fn copy_depth(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(level0);
    if (id.x >= size.x || id.y >= size.y) {
        return;
    }
    let src = textureDimensions(depth_in);
    var d = 0.0;
    if (id.x < src.x && id.y < src.y) {
        d = textureLoad(depth_in, vec2<i32>(id.xy), 0);
    }
    textureStore(level0, vec2<i32>(id.xy), vec4<f32>(d, 0.0, 0.0, 0.0));
}

@group(0) @binding(2) var prev_level: texture_2d<f32>;
@group(0) @binding(3) var next_level: texture_storage_2d<r32float, write>;

@compute @workgroup_size(8, 8)
fn reduce(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(next_level);
    if (id.x >= size.x || id.y >= size.y) {
        return;
    }
    let src = textureDimensions(prev_level);
    let base = id.xy * 2u;
    var m = 0.0;
    for (var dy = 0u; dy < 2u; dy++) {
        for (var dx = 0u; dx < 2u; dx++) {
            let p = min(base + vec2<u32>(dx, dy), src - vec2<u32>(1u, 1u));
            m = max(m, textureLoad(prev_level, vec2<i32>(p), 0).x);
        }
    }
    textureStore(next_level, vec2<i32>(id.xy), vec4<f32>(m, 0.0, 0.0, 0.0));
}
