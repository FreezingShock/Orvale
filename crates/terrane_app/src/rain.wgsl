// Falling rain and snow, as one upright quad per column of the rain grid (rain_grid.rs). Each column's quad runs from
// the top of whatever stops rain there (a roof, a tree, the ground, the water) up over the eye, and turns to face the
// camera. So nothing falls indoors, under a tree or under an overhang, and the world in front still hides the rain
// behind it (depth test, no depth write). It follows shader.wgsl in the same module, so it shares its globals.
//
// Rain is a few thin streaks per column, falling fast and leaning with the wind; snow is soft round flakes that
// drift and sway. Both are pale and see-through, lit by the sky, and fade into the fog like everything else.

// How far from the eye columns are drawn, in blocks (the grid reaches about 22 each way).
const RAIN_RADIUS = 21.0;
// How far above the eye the quads reach, and how far below it at most.
const RAIN_ABOVE = 18.0;
const RAIN_BELOW = 28.0;

struct RainOut {
    @builtin(position) clip: vec4<f32>,
    // x across the quad (0 to 1), y the world height.
    @location(0) uv: vec2<f32>,
    @location(1) world: vec3<f32>,
    // x the column's hash, y the distance fade, z the quad's bottom (the rain top).
    @location(2) info: vec3<f32>,
};

fn col_hash(x: f32, z: f32) -> f32 { return ah21(vec2<f32>(x, z) + 0.37); }

@vertex
fn vs_rain(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> RainOut {
    var out: RainOut;
    out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    out.uv = vec2<f32>(0.0);
    out.world = vec3<f32>(0.0);
    out.info = vec3<f32>(0.0);
    let amount = g.weather.x + g.weather.y;
    let side = u32(g.rain_grid.z);
    if (amount < 0.005 || g.rain_grid.w < 0.5 || g.cam.w > 0.5 || side == 0u) { return out; }
    let gx = f32(ii % side);
    let gz = f32(ii / side);
    let cx = g.rain_grid.x + gx;
    let cz = g.rain_grid.y + gz;
    let h = rain_top_raw(cx + 0.5, cz + 0.5);
    if (h == 0xffffffffu) { return out; }
    let to = vec2<f32>(cx + 0.5, cz + 0.5) - g.cam.xz;
    let dist = length(to);
    if (dist > RAIN_RADIUS) { return out; }
    let y0 = max(f32(h & 0x3fffu), g.cam.y - RAIN_BELOW);
    let y1 = g.cam.y + RAIN_ABOVE;
    if (y1 <= y0 + 0.05) { return out; }
    // Face the camera, turning about the vertical.
    var f = vec2<f32>(0.0, 1.0);
    if (dist > 0.01) { f = to / dist; }
    let right = vec2<f32>(-f.y, f.x);
    // Two triangles: (0,0) (1,0) (1,1) and (0,0) (1,1) (0,1).
    var sx = array<f32, 6>(0.0, 1.0, 1.0, 0.0, 1.0, 0.0);
    var ty = array<f32, 6>(0.0, 0.0, 1.0, 0.0, 1.0, 1.0);
    let s = sx[vi % 6u];
    let t = ty[vi % 6u];
    let y = mix(y0, y1, t);
    // The drops come from upwind, so the column leans into the wind above its foot. Snow leans more and sways.
    let lean = min(g.wind.z, 1.5) * 0.67 * (0.22 * g.weather.x + 0.45 * g.weather.y) / max(g.weather.x + g.weather.y, 0.01);
    let off = -g.wind.xy * lean * (y - y0);
    let p = vec3<f32>(cx + 0.5 + right.x * (s - 0.5) + off.x, y, cz + 0.5 + right.y * (s - 0.5) + off.y);
    out.clip = g.view_proj * vec4<f32>(p, 1.0);
    out.uv = vec2<f32>(s, y);
    out.world = p;
    // Thin out at the edge of the grid, and right by the eye where a quad would fill the screen.
    let fade = (1.0 - smoothstep(RAIN_RADIUS - 6.0, RAIN_RADIUS, dist)) * smoothstep(0.4, 1.6, dist);
    out.info = vec3<f32>(col_hash(cx, cz), fade, y0);
    return out;
}

@fragment
fn fs_rain(in: RainOut) -> @location(0) vec4<f32> {
    let px = max(fwidth(in.uv.x), 1e-4);
    let fade = in.info.y;
    if (fade <= 0.001) { discard; }
    let hc = in.info.x;
    let t = g.sky_time.z;
    // Rain: up to four streaks a column, each in its own lane, falling 14 to 20 blocks a second.
    var rain_a = 0.0;
    let rain = g.weather.x;
    if (rain > 0.003) {
        for (var k = 0; k < 4; k++) {
            let fk = f32(k);
            let hk = fract(hc * 17.31 + fk * 0.618);
            if (hk > 0.25 + rain * 0.75) { continue; }
            let lane = 0.12 + 0.76 * fract(hk * 9.7 + 0.13);
            // Most of a quad is empty air between the lanes: skip the streak's maths unless this pixel is near it.
            // (The line below is 0 from `w + px` out, so this changes nothing in the picture.)
            let w = max(0.010, px * 0.55);
            if (abs(in.uv.x - lane) >= w + px) { continue; }
            let speed = 14.0 + 6.0 * fract(hk * 5.3);
            let spacing = 4.5 + 3.0 * fract(hk * 3.1);
            let len = 0.7 + 0.6 * fract(hk * 7.9);
            let phase = fract((in.uv.y + t * speed + hk * 31.0) / spacing);
            let along = phase * spacing;
            if (along > len) { continue; }
            // Brightest at the head (the bottom end), tapering up the tail.
            let streak = 1.0 - along / len;
            let line = 1.0 - smoothstep(w, w + px, abs(in.uv.x - lane));
            rain_a = max(rain_a, line * (0.35 + 0.65 * streak));
        }
        rain_a *= 0.30 * min(1.0, rain * 1.4);
    }
    // Snow: round flakes in two layers, falling about a block a second and swaying side to side.
    var snow_a = 0.0;
    let snow = g.weather.y;
    if (snow > 0.003) {
        for (var k = 0; k < 2; k++) {
            let fk = f32(k);
            let speed = 0.9 + 0.5 * fract(hc * 3.7 + fk * 0.31);
            let cellh = 1.3;
            let yy = (in.uv.y + t * speed + fk * 0.65 + hc * 9.0) / cellh;
            let id = floor(yy);
            let fy = fract(yy);
            let hf = ah21(vec2<f32>(id, hc * 101.0 + fk * 7.0));
            if (hf > snow * 0.5) { continue; }
            let sway = 0.13 * sin(t * (1.1 + hf) + id * 2.1 + hc * 6.0);
            let fu = 0.2 + 0.6 * fract(hf * 13.7) + sway;
            let size = 0.022 + 0.018 * fract(hf * 5.1);
            let d = length(vec2<f32>(in.uv.x - fu, (fy - 0.5) * cellh));
            let flake = 1.0 - smoothstep(size, size + px * 1.2, d);
            if (flake <= 0.0) { continue; }
            // Flakes close to the eye would read as blobs: they fade out over the first few blocks.
            let near = smoothstep(1.5, 4.0, length(in.world.xz - g.cam.xz));
            snow_a = max(snow_a, flake * near);
        }
        snow_a *= 0.85 * min(1.0, snow * 1.5);
    }
    // Drops just above the rain top fade in, so the column's foot never shows a hard edge on a roof.
    let foot = smoothstep(in.info.z, in.info.z + 0.25, in.uv.y);
    let a = max(rain_a, snow_a) * fade * foot;
    if (a <= 0.004) { discard; }
    // Lit by the sky: pale lavender by day, deep blue-purple by night, never black; lightning flashes them white.
    let sky_l = ambient_sky();
    let rain_c = mix(sky_l * 1.25, vec3<f32>(0.80, 0.84, 0.96), 0.45 * daylight());
    let snow_c = mix(vec3<f32>(0.62, 0.64, 0.82), vec3<f32>(0.96, 0.97, 1.0), daylight());
    var c = mix(rain_c, snow_c, snow_a / max(rain_a + snow_a, 1e-4));
    c = c + light_color() * 0.15;
    c = sky_fog(c, in.world);
    return vec4<f32>(c, a);
}
