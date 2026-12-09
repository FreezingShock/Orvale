//! Seeded value noise. Same seed and coordinates always give the same number, on every machine.
#[inline]
#[inline(always)]
pub fn hash(seed: u64, x: i32, z: i32) -> u32 {
    let mut h = seed
        ^ (x as u32 as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ (z as u32 as u64).wrapping_mul(0xC2B2AE3D27D4EB4F);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58476D1CE4E5B9);
    h ^= h >> 32;
    h = h.wrapping_mul(0x94D049BB133111EB);
    (h >> 32) as u32
}
/// 0.0 ..= 1.0
#[inline(always)]
pub fn rand(seed: u64, x: i32, z: i32) -> f32 {
    hash(seed, x, z) as f32 / u32::MAX as f32
}
/// `x.floor()` as a float and as an integer, in one step. The library `floor` is a software call on the
/// default x86-64 target (no SSE4.1 round instruction), and noise calls it four times per sample, so the
/// common case uses a truncating cast instead. Both forms give exactly `x.floor()` for |x| < 2^23; larger
/// values, infinities and NaN take the library path, so the answer never differs.
#[inline]
fn floor_split(x: f32) -> (f32, i32) {
    if x.abs() < 8_388_608.0 {
        let t = x as i32;
        let f = if (t as f32) > x { t - 1 } else { t };
        (f as f32, f)
    } else {
        let f = x.floor();
        (f, f as i32)
    }
}

#[inline(always)]
pub fn value(seed: u64, x: f32, z: f32) -> f32 {
    let ((xf, xi), (zf, zi)) = (floor_split(x), floor_split(z));
    let (mut fx, mut fz) = (x - xf, z - zf);
    fx = fx * fx * (3.0 - 2.0 * fx);
    fz = fz * fz * (3.0 - 2.0 * fz);
    let (a, b, c, d) = (
        rand(seed, xi, zi),
        rand(seed, xi + 1, zi),
        rand(seed, xi, zi + 1),
        rand(seed, xi + 1, zi + 1),
    );
    a + (b - a) * fx + (c - a) * fz + (a - b - c + d) * fx * fz
}
/// Layered noise, 0.0 ..= 1.0. More octaves add finer detail.
pub fn fbm(seed: u64, x: f32, z: f32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut freq, mut total) = (0.0, 0.5, 1.0, 0.0);
    for i in 0..octaves {
        sum += amp * value(seed.wrapping_add(i as u64 * 7919), x * freq, z * freq);
        total += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    sum / total
}
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Gradient (Perlin-style) noise, 0.0 ..= 1.0. Each lattice point has a seeded unit direction, so
/// patches come out round and irregular with no visible grid. Use it where patches should read as
/// natural shapes; `fbm` is the cheaper choice for terrain height.
pub fn perlin(seed: u64, x: f32, z: f32) -> f32 {
    let ((_, xi), (_, zi)) = (floor_split(x), floor_split(z));
    let (fx, fz) = (x - xi as f32, z - zi as f32);
    let grad = |ix: i32, iz: i32, dx: f32, dz: f32| {
        let a = rand(seed ^ crate::salt::PERLIN_GRADIENT, ix, iz) * std::f32::consts::TAU;
        a.cos() * dx + a.sin() * dz
    };
    let fade = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v) = (fade(fx), fade(fz));
    let n00 = grad(xi, zi, fx, fz);
    let n10 = grad(xi + 1, zi, fx - 1.0, fz);
    let n01 = grad(xi, zi + 1, fx, fz - 1.0);
    let n11 = grad(xi + 1, zi + 1, fx - 1.0, fz - 1.0);
    let n0 = n00 + (n10 - n00) * u;
    let n1 = n01 + (n11 - n01) * u;
    // The raw value sits roughly within -0.7 ..= 0.7; map it onto 0 ..= 1.
    ((n0 + (n1 - n0) * v) * 0.7 + 0.5).clamp(0.0, 1.0)
}
