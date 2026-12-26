// Offline sky export (app/sky_export.rs, `--export-sky`). This file holds only entry points: every colour comes from
// the game's own functions in atmosphere.wgsl (sky, clouds, light, fog) and post.wgsl (`grade`), which the Rust side
// puts in front of it. Nothing here is drawn in play.
//
// Group 0 is the frame's globals. Group 1 (after post.wgsl's three bindings) is the job and the cloud layer.

struct Job {
    // The picture's size in pixels.
    size: vec2<f32>,
    // 0 a flat view along g.fwd / g.right / g.up, 1 an equirectangular panorama (-z in the middle, +x to its right).
    kind: f32,
    // Pixels per radian, which sets the size of the stars.
    px: f32,
    // A colour of light for `fs_values` to show as the screen would.
    tone: vec4<f32>,
};
@group(1) @binding(3) var<uniform> job: Job;
@group(1) @binding(4) var cloud_layer: texture_2d<f32>;

// The direction through point `p` of the picture (pixels, from the top left).
fn job_dir(p: vec2<f32>) -> vec3<f32> {
    let uv = p / job.size;
    if (job.kind > 0.5) {
        let lon = (uv.x - 0.5) * TAU;
        let lat = (0.5 - uv.y) * PI;
        return vec3<f32>(sin(lon) * cos(lat), sin(lat), -cos(lon) * cos(lat));
    }
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    return normalize(g.fwd.xyz + ndc.x * g.right.w * g.right.xyz + ndc.y * g.up.w * g.up.xyz);
}

// The colour grade without its vignette: at the middle of the screen the vignette is exactly 1.
fn grade_flat(c: vec3<f32>) -> vec3<f32> { return grade(c, vec2<f32>(0.5)); }

// The cloud layers alone, as the game's cloud cache fills them (no jitter, twice the steps). A pass of its own because
// its globals hold the clouds' clock still while the sun, the moon and the stars move on.
@fragment
fn fs_clouds(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    return sky_clouds(job_dir(frag.xy), 0.5, 2);
}

// The finished sky: four samples a pixel, so stars and thin lines keep a smooth edge.
@fragment
fn fs_sky_export(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let cl = textureLoad(cloud_layer, vec2<i32>(frag.xy), 0);
    var sum = vec3<f32>(0.0);
    for (var i = 0; i < 4; i++) {
        let d = job_dir(floor(frag.xy) + vec2<f32>(0.25 + 0.5 * f32(i & 1), 0.25 + 0.5 * f32(i >> 1u)));
        if (d.y < 0.0) {
            sum += sky_below(d);
        } else {
            // Each sample takes its own quarter of the aurora's slices. Jitter 0.5 in `sky_finish` adds no dither.
            sum += sky_finish(sky_apply(sky_base(d, job.px, (f32(i) + 0.5) * 0.25), cl), d, job.px, 0.5);
        }
    }
    // The only rounding to 8 bits comes after this one step of dither, so slow gradients do not band.
    return vec4<f32>(grade_flat(sum * 0.25) + vec3<f32>((post_ign(frag.xy) - 0.5) / 255.0), 1.0);
}

// The sky under the clouds before any curve. Drawn with and without the sun's disc and glow; the differences are what they add.
@fragment
fn fs_base(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(sky_base(job_dir(frag.xy), job.px, 0.5), 1.0);
}

// The moon as the game draws it: colour on screen and coverage. `job.kind` below 0 keeps its glow as well.
@fragment
fn fs_moon(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    var col = vec3<f32>(0.0);
    var a = 0.0;
    for (var i = 0; i < 16; i++) {
        let d = job_dir(floor(frag.xy) + vec2<f32>(f32(i & 3) + 0.5, f32(i >> 2u) + 0.5) * 0.25);
        let m = moon_disc(d);
        var k = m.a;
        var c = m.col;
        if (job.kind < -0.5 && m.a < 1.0) {
            // The glow is light added to the sky. As a see-through picture: its hue, covering as much as it adds.
            let top = max(m.col.r, max(m.col.g, m.col.b));
            let x = acos(clamp(dot(d, g.moon.xyz), -1.0, 1.0));
            // The glow's last faint wash has no end, so it is eased out before the picture's edge.
            let glow = min(top, 1.0) * (1.0 - smoothstep(0.08, 0.20, x));
            c = mix(m.col / max(top, 1e-4), m.col, m.a);
            k = m.a + (1.0 - m.a) * glow;
        }
        col += grade_flat(sky_curve(c)) * k;
        a += k;
    }
    return vec4<f32>(col / max(a, 1e-4), a / 16.0);
}

// The numbers behind the light and the fog, one a pixel (see `Values` in sky_export.rs).
@fragment
fn fs_values(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let x = floor(frag.x);
    if (frag.y > 2.0) {
        // Row 2: how much fog lies over a level view at `x` steps of 8 blocks. The fog mixes a surface toward its own
        // colour, so black and white surfaces tell the share (the shoulder is off in this pass's globals).
        let p = g.cam.xyz + vec3<f32>(0.0, 0.0, -max(x * 8.0, 0.01));
        return vec4<f32>(1.0 - (sky_fog(vec3<f32>(1.0), p) - sky_fog(vec3<f32>(0.0), p)).g);
    }
    if (frag.y > 1.0) {
        // Row 1: the fog's colour far away, at 64 headings round the horizon.
        let a = (x + 0.5) / 64.0 * TAU;
        return vec4<f32>(grade_flat(sky_fog(vec3<f32>(0.0), g.cam.xyz + vec3<f32>(sin(a), 0.0, -cos(a)) * 1.0e6)), 1.0);
    }
    if (x < 1.0) { return vec4<f32>(light_color(), 1.0); }
    if (x < 2.0) { return vec4<f32>(ambient_sky(), 1.0); }
    if (x < 3.0) { return vec4<f32>(ambient_ground(), 1.0); }
    if (x > 3.0) { return vec4<f32>(grade_flat(sky_curve(job.tone.rgb)), 1.0); }
    // The sun's disc on screen.
    return vec4<f32>(grade_flat(sky_finish(sky_base(g.sky_sun.xyz, job.px, 0.5), g.sky_sun.xyz, job.px, 0.5)), 1.0);
}
