// The frame's last world step (post.rs): bloom and the colour grade, after the world, the water, the god rays and the
// first-person hand, before the HUD. The frame holds final screen values (the surface is not sRGB), so the grade works
// on those directly.
//
// Bloom: a soft glow around the brightest light (the sun, lantern flames, glowing ore, a lit window). The bright part of
// the frame is taken down a chain of half-size targets and back up with tent filters, so the glow is wide and smooth.
// Grade: a gentle film curve, a little more colour, warm highlights against blue-purple shade, a night shift toward blue
// for dim light (the eye's own night colour), a soft vignette. The darkest shade is lifted toward blue-purple, so the
// picture never reaches black.
//
// Group 0 is the frame's globals (atmosphere.wgsl), for the hour and the weather. Group 1 is the pass's source and
// parameters.

@group(1) @binding(0) var src_tex: texture_2d<f32>;
@group(1) @binding(1) var src_smp: sampler;

struct PostParams {
    // x bloom strength (0 off), y grade on (0 or 1), z bloom threshold, w the source's texel width (1 / width).
    p: vec4<f32>,
    // xy the source's texel size, z the glow from this step's coarser level, w unused.
    q: vec4<f32>,
};
@group(1) @binding(2) var<uniform> post: PostParams;
// The finished glow (half size), read by the final step.
@group(2) @binding(0) var glow_tex: texture_2d<f32>;

@vertex
fn vs_post(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let x = f32((i << 1u) & 2u);
    let y = f32(i & 2u);
    return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

fn luma(c: vec3<f32>) -> f32 { return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722)); }

// Thirteen-tap downsample (the one most bloom chains use): five overlapping boxes, so a thin bright line or a small
// lantern flame does not flicker as it moves across the half-size grid.
fn down13(uv: vec2<f32>, t: vec2<f32>) -> vec3<f32> {
    let a = textureSampleLevel(src_tex, src_smp, uv + t * vec2<f32>(-2.0, -2.0), 0.0).rgb;
    let b = textureSampleLevel(src_tex, src_smp, uv + t * vec2<f32>(0.0, -2.0), 0.0).rgb;
    let c = textureSampleLevel(src_tex, src_smp, uv + t * vec2<f32>(2.0, -2.0), 0.0).rgb;
    let d = textureSampleLevel(src_tex, src_smp, uv + t * vec2<f32>(-2.0, 0.0), 0.0).rgb;
    let e = textureSampleLevel(src_tex, src_smp, uv, 0.0).rgb;
    let f = textureSampleLevel(src_tex, src_smp, uv + t * vec2<f32>(2.0, 0.0), 0.0).rgb;
    let gg = textureSampleLevel(src_tex, src_smp, uv + t * vec2<f32>(-2.0, 2.0), 0.0).rgb;
    let h = textureSampleLevel(src_tex, src_smp, uv + t * vec2<f32>(0.0, 2.0), 0.0).rgb;
    let i = textureSampleLevel(src_tex, src_smp, uv + t * vec2<f32>(2.0, 2.0), 0.0).rgb;
    let j = textureSampleLevel(src_tex, src_smp, uv + t * vec2<f32>(-1.0, -1.0), 0.0).rgb;
    let k = textureSampleLevel(src_tex, src_smp, uv + t * vec2<f32>(1.0, -1.0), 0.0).rgb;
    let l = textureSampleLevel(src_tex, src_smp, uv + t * vec2<f32>(-1.0, 1.0), 0.0).rgb;
    let m = textureSampleLevel(src_tex, src_smp, uv + t * vec2<f32>(1.0, 1.0), 0.0).rgb;
    return e * 0.125 + (a + c + gg + i) * 0.03125 + (b + d + f + h) * 0.0625 + (j + k + l + m) * 0.125;
}

// The bright part of the frame, half size: only light above the threshold, eased in over a soft knee, and weighted
// toward warm saturated light (flames, the low sun) over pale ground, so a noon snowfield or white plaza does not glow.
@fragment
fn fs_bright(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let t = post.q.xy;
    let uv = frag.xy * 2.0 * t;
    let c = down13(uv, t);
    let m = max(c.r, max(c.g, c.b));
    let th = post.p.z;
    let knee = 0.12;
    let soft = clamp(m - th + knee, 0.0, 2.0 * knee);
    let w = max(soft * soft / (4.0 * knee + 1e-4), m - th) / max(m, 1e-4);
    let sat = (m - min(c.r, min(c.g, c.b))) / max(m, 1e-4);
    // Night: lanterns are the brightest thing, so let them glow more readily.
    let pick = mix(0.45, 1.0, max(sat, night_amount() * 0.8));
    return vec4<f32>(c * max(w, 0.0) * pick, 1.0);
}

// One step down the chain: the same thirteen taps on the previous level.
@fragment
fn fs_down(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let t = post.q.xy;
    return vec4<f32>(down13(frag.xy * 2.0 * t, t), 1.0);
}

// One step up: a nine-tap tent over the coarser level, added (blend one, one) onto this level's own glow.
@fragment
fn fs_up(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let t = post.q.xy;
    let uv = frag.xy * 0.5 * t;
    var c = textureSampleLevel(src_tex, src_smp, uv, 0.0).rgb * 4.0;
    c += (textureSampleLevel(src_tex, src_smp, uv + vec2<f32>(t.x, 0.0), 0.0).rgb
        + textureSampleLevel(src_tex, src_smp, uv - vec2<f32>(t.x, 0.0), 0.0).rgb
        + textureSampleLevel(src_tex, src_smp, uv + vec2<f32>(0.0, t.y), 0.0).rgb
        + textureSampleLevel(src_tex, src_smp, uv - vec2<f32>(0.0, t.y), 0.0).rgb) * 2.0;
    c += textureSampleLevel(src_tex, src_smp, uv + t, 0.0).rgb
        + textureSampleLevel(src_tex, src_smp, uv - t, 0.0).rgb
        + textureSampleLevel(src_tex, src_smp, uv + vec2<f32>(t.x, -t.y), 0.0).rgb
        + textureSampleLevel(src_tex, src_smp, uv + vec2<f32>(-t.x, t.y), 0.0).rgb;
    return vec4<f32>(c / 16.0 * post.q.z, 1.0);
}

// Blue-purple floor of the shade (the look rule: never black).
const LIFT = vec3<f32>(0.030, 0.027, 0.062);

fn grade(c0: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {
    var c = clamp(c0, vec3<f32>(0.0), vec3<f32>(1.0));
    let night = night_amount();
    let gold = low_light() * daylight();
    // Film curve: a gentle S, with a soft toe and shoulder.
    c = mix(c, c * c * (3.0 - 2.0 * c), 0.16 * (1.0 - 0.7 * night));
    // A little more colour by day (saturation around the pixel's own luma), less at night (the eye sees less colour).
    var y = luma(c);
    c = max(mix(vec3<f32>(y), c, 1.10 - 0.25 * night), vec3<f32>(0.0));
    // Split tone: shade leans blue-purple, light leans warm; warmer at golden hour.
    y = luma(c);
    let hi = smoothstep(0.35, 0.95, y);
    let lo = 1.0 - smoothstep(0.05, 0.45, y);
    c = c * mix(vec3<f32>(1.0), vec3<f32>(1.035, 1.0, 0.95) + vec3<f32>(0.05, 0.005, -0.06) * gold, hi);
    c = c * mix(vec3<f32>(1.0), vec3<f32>(0.95, 0.96, 1.07), lo * (0.6 + 0.4 * night));
    // Night shift: dim light at night goes toward a cool blue luma (the eye's rods), lantern-lit pixels keep their warmth.
    y = luma(c);
    let warm = clamp((c.r - c.b) * 5.0, 0.0, 1.0);
    let rod = night * (1.0 - smoothstep(0.06, 0.32, y)) * 0.42 * (1.0 - warm);
    c = mix(c, vec3<f32>(y) * vec3<f32>(0.72, 0.84, 1.28), rod);
    // Vignette: corners a little darker and cooler, so the eye settles on the middle.
    let v = uv * 2.0 - vec2<f32>(1.0);
    let vig = smoothstep(0.55, 1.55, length(v * vec2<f32>(0.85, 1.0)));
    c = c * mix(vec3<f32>(1.0), vec3<f32>(0.86, 0.85, 0.95), vig * (0.5 + 0.1 * night));
    // Lift the floor toward blue-purple.
    c = c + LIFT * (1.0 - c) * (1.0 - c) * (1.0 - c);
    return c;
}

// Interleaved gradient noise, for half a step of 8-bit dither.
fn post_ign(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

@fragment
fn fs_final(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let dims = vec2<f32>(textureDimensions(src_tex));
    let uv = frag.xy / dims;
    var c = textureLoad(src_tex, vec2<i32>(frag.xy), 0).rgb;
    if (post.p.x > 0.0) {
        let glow = textureSampleLevel(glow_tex, src_smp, uv, 0.0).rgb;
        // Screen-style add: the glow lifts dark pixels more than bright ones, so a lantern's halo never clips.
        let b = glow * post.p.x;
        c = c + b * (vec3<f32>(1.0) - c * 0.6);
    }
    if (post.p.y > 0.5) { c = grade(c, uv); }
    c += vec3<f32>((post_ign(frag.xy) - 0.5) / 255.0);
    return vec4<f32>(c, 1.0);
}
