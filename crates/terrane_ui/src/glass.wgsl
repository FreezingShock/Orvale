// Liquid glass: a blurred copy of the frame, bent and tinted inside rounded panels.
// Engine code: no game names here. The look (colours, sizes) is chosen by the app.

// ---- Blur: dual filter (Bjorge, SIGGRAPH 2015). Down: 5 taps, up: 9 taps. ----

struct Fullscreen {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_full(@builtin(vertex_index) vi: u32) -> Fullscreen {
    // One oversized triangle that covers the target. uv runs 0..1 across the target, y down.
    let uv = vec2<f32>(f32((vi << 1u) & 2u), f32(vi & 2u));
    var o: Fullscreen;
    o.pos = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    o.uv = uv;
    return o;
}

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var src_sampler: sampler;

@fragment
fn fs_down(in: Fullscreen) -> @location(0) vec4<f32> {
    // Half a texel of the source, so each tap lands between source texels.
    let h = 0.5 / vec2<f32>(textureDimensions(src));
    var c = textureSampleLevel(src, src_sampler, in.uv, 0.0) * 4.0;
    c += textureSampleLevel(src, src_sampler, in.uv + vec2<f32>(-h.x, -h.y), 0.0);
    c += textureSampleLevel(src, src_sampler, in.uv + vec2<f32>(h.x, -h.y), 0.0);
    c += textureSampleLevel(src, src_sampler, in.uv + vec2<f32>(-h.x, h.y), 0.0);
    c += textureSampleLevel(src, src_sampler, in.uv + vec2<f32>(h.x, h.y), 0.0);
    return c / 8.0;
}

@fragment
fn fs_up(in: Fullscreen) -> @location(0) vec4<f32> {
    // A 3x3 tent over the smaller source, weights 1 2 1 / 2 4 2 / 1 2 1 over 16.
    let o = 1.0 / vec2<f32>(textureDimensions(src));
    var s = textureSampleLevel(src, src_sampler, in.uv, 0.0) * 4.0;
    s += textureSampleLevel(src, src_sampler, in.uv + vec2<f32>(-o.x, 0.0), 0.0) * 2.0;
    s += textureSampleLevel(src, src_sampler, in.uv + vec2<f32>(o.x, 0.0), 0.0) * 2.0;
    s += textureSampleLevel(src, src_sampler, in.uv + vec2<f32>(0.0, -o.y), 0.0) * 2.0;
    s += textureSampleLevel(src, src_sampler, in.uv + vec2<f32>(0.0, o.y), 0.0) * 2.0;
    s += textureSampleLevel(src, src_sampler, in.uv + vec2<f32>(-o.x, -o.y), 0.0);
    s += textureSampleLevel(src, src_sampler, in.uv + vec2<f32>(o.x, -o.y), 0.0);
    s += textureSampleLevel(src, src_sampler, in.uv + vec2<f32>(-o.x, o.y), 0.0);
    s += textureSampleLevel(src, src_sampler, in.uv + vec2<f32>(o.x, o.y), 0.0);
    return s / 16.0;
}

// ---- Glass panels: one instance per panel, drawn over the blurred frame. ----

struct Globals {
    screen: vec2<f32>,
    time: f32,
    _pad: f32,
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var blur_tex: texture_2d<f32>;
@group(0) @binding(2) var blur_sampler: sampler;

struct Instance {
    // Panel rectangle in pixels: x, y, width, height.
    @location(0) rect: vec4<f32>,
    // x: corner radius (px). y: refraction depth (px) at the rim. z: rim light strength. w: 0 scrim, 1 panel.
    @location(1) shape: vec4<f32>,
    // Tint at the top of the panel: rgb, alpha.
    @location(2) tint_top: vec4<f32>,
    // Tint at the foot of the panel: rgb, alpha.
    @location(3) tint_bottom: vec4<f32>,
    // x: how much of the panel shows, 0 to 1. It fades the blur and the tint together.
    @location(4) fade: vec4<f32>,
};

struct PanelOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) rect: vec4<f32>,
    @location(1) shape: vec4<f32>,
    @location(2) tint_top: vec4<f32>,
    @location(3) tint_bottom: vec4<f32>,
    @location(4) fade: f32,
};

const CORNERS = array<vec2<f32>, 6>(
    vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
    vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
);

@vertex
fn vs_panel(@builtin(vertex_index) vi: u32, i: Instance) -> PanelOut {
    let px = i.rect.xy + CORNERS[vi] * i.rect.zw;
    var o: PanelOut;
    o.pos = vec4<f32>(px.x / g.screen.x * 2.0 - 1.0, 1.0 - px.y / g.screen.y * 2.0, 0.0, 1.0);
    o.rect = i.rect;
    o.shape = i.shape;
    o.tint_top = i.tint_top;
    o.tint_bottom = i.tint_bottom;
    o.fade = i.fade.x;
    return o;
}

// Signed distance to a rounded box centred on the origin: negative inside.
fn sd_round_box(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - half + vec2<f32>(r, r);
    return length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r;
}

@fragment
fn fs_panel(in: PanelOut) -> @location(0) vec4<f32> {
    let half = in.rect.zw * 0.5;
    let centre = in.rect.xy + half;
    let radius = min(in.shape.x, min(half.x, half.y));
    let p = in.pos.xy - centre;
    let d = sd_round_box(p, half, radius);
    // One pixel of anti-aliasing on the outline.
    let cover = clamp(0.5 - d, 0.0, 1.0);
    if (cover <= 0.0) {
        discard;
    }

    // Outward direction of the nearest edge, from the gradient of the distance.
    let ex = vec2<f32>(1.0, 0.0);
    let ey = vec2<f32>(0.0, 1.0);
    let grad = vec2<f32>(
        sd_round_box(p + ex, half, radius) - sd_round_box(p - ex, half, radius),
        sd_round_box(p + ey, half, radius) - sd_round_box(p - ey, half, radius),
    );
    let n = normalize(grad + vec2<f32>(1e-6, 0.0));

    // Refraction: near the rim the glass bends the view inward, strongest at the edge and zero
    // once it is `depth` px inside. Red, green and blue bend a little differently (dispersion).
    let is_panel = in.shape.w > 0.5;
    let depth = max(in.shape.y, 1.0);
    let s = clamp(-d / depth, 0.0, 1.0);
    let bend = select(0.0, (1.0 - s) * (1.0 - s) * in.shape.y, is_panel);
    let base = in.pos.xy;
    let uv_r = (base - n * bend * 1.04) / g.screen;
    let uv_g = (base - n * bend) / g.screen;
    let uv_b = (base - n * bend * 0.96) / g.screen;
    var col = vec3<f32>(
        textureSampleLevel(blur_tex, blur_sampler, uv_r, 0.0).r,
        textureSampleLevel(blur_tex, blur_sampler, uv_g, 0.0).g,
        textureSampleLevel(blur_tex, blur_sampler, uv_b, 0.0).b,
    );

    // Vibrancy: a little more colour, as the glass sheet lifts what is behind it.
    let lum = dot(col, vec3<f32>(0.2126, 0.7152, 0.0722));
    col = mix(vec3<f32>(lum), col, 1.15);

    // Tint, from the top of the panel to its foot.
    let t = clamp((in.pos.y - in.rect.y) / in.rect.w, 0.0, 1.0);
    let tint = mix(in.tint_top.rgb, in.tint_bottom.rgb, t);
    let tint_a = mix(in.tint_top.a, in.tint_bottom.a, t);
    col = mix(col, tint, tint_a);

    // Rim light: a thin bright line just inside the edge, brightest where the edge faces the
    // light (top left). Only panels have a rim.
    let facing = max(dot(n, normalize(vec2<f32>(-0.6, -0.8))), 0.0);
    let line = exp(-abs(d + 1.2) * 1.6);
    let rim = select(0.0, in.shape.z, is_panel);
    col += vec3<f32>(1.0, 0.97, 0.9) * line * (0.18 + 0.5 * facing) * rim;

    // A soft shine that sweeps across the panel, so the glass moves when it is on screen.
    let u = (in.pos.x - in.rect.x) / in.rect.z;
    let v = (in.pos.y - in.rect.y) / in.rect.w;
    let sweep_at = fract(g.time * 0.09) * 2.6 - 0.8;
    let sheen = exp(-pow((u * 0.8 + v * 0.35 - sweep_at) * 4.0, 2.0));
    col += vec3<f32>(1.0, 0.95, 0.85) * sheen * 0.10 * rim;

    // Premultiplied, so scaling every channel fades the panel toward nothing.
    return vec4<f32>(col * cover, cover) * in.fade;
}
