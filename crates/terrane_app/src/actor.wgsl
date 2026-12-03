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

// Fog toward the sky, or the underwater mix, as the world does it.
fn actor_fog(lit: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    if (g.cam.w > 0.5) { return under_mix(lit, world); }
    let v = world - g.cam.xyz;
    let dist = max(length(v), 0.001);
    var dir = v / dist;
    dir.y = max(dir.y, 0.02) * 0.35;
    let fog = 1.0 - exp(-pow(dist * FOG_DENSITY, 1.35));
    return mix(lit, sky(normalize(dir)), fog);
}

@fragment
fn fs_actor(in: AOut) -> @location(0) vec4<f32> {
    let k = in.kind;
    if (k > 1.5 && k < 2.5) {
        return in.color;
    }
    if (k > 0.5 && k < 1.5) {
        // Soft round shadow: strongest in the middle, gone at the rim. Blue-purple, never black.
        let r = length(in.nrm.xy);
        let a = in.color.a * (1.0 - smoothstep(0.35, 1.0, r));
        return vec4<f32>(in.color.rgb, a);
    }
    if (k > 2.5) {
        return vec4<f32>(actor_fog(in.color.rgb * 1.1, in.world), in.color.a);
    }
    let n = normalize(in.nrm);
    let ambient = mix(AMBIENT_GROUND, AMBIENT_SKY, n.y * 0.5 + 0.5) * (1.0 - 0.035 * abs(n.x) - 0.06 * abs(n.z));
    // The sun's shadow map: the figure stands in the shade of trees and houses like the world does.
    let lit = in.color.rgb * (ambient + SUN_COLOR * max(dot(n, g.sun.xyz), 0.0) * 0.85 * shadow(in.world, n));
    // A warm rim on the side away from the camera, so the figure reads against dark ground.
    let view = normalize(g.cam.xyz - in.world);
    let rim = pow(1.0 - max(dot(n, view), 0.0), 3.0) * 0.18;
    return vec4<f32>(actor_fog(lit + SUN_COLOR * rim * in.color.rgb, in.world), in.color.a);
}
