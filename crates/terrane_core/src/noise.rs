//! Seeded value noise. Same seed and coordinates always give the same number, on every machine.
#[inline]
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
#[inline]
pub fn rand(seed: u64, x: i32, z: i32) -> f32 {
    hash(seed, x, z) as f32 / u32::MAX as f32
}
/// `x.floor()` as a float and as an integer, in one step. The library `floor` is a software call on the
/// default x86-64 target (no SSE4.1 round instruction), and noise calls it four times per sample, so the
/// common case uses a truncating cast instead. Both forms give exactly `x.floor()` for |x| < 2^23; larger
/// values, infinities and NaN take the library path, so the answer never differs.
#[inline]
fn floor_split(x: f32) -> (f32, i32) {
    // Past 2^23 every f32 is already a whole number, so `x` is its own floor and `x as i32` its integer
    // (NaN and infinities saturate the same way `floor` would). That is the same answer as the library
    // floor, without a call, so this form selects between two values and lanes can be vectorised.
    let t = x as i32;
    // Wrapping: for huge inputs this value is not used, and a plain subtraction would overflow.
    let f = if (t as f32) > x { t.wrapping_sub(1) } else { t };
    if x.abs() < 8_388_608.0 {
        (f as f32, f)
    } else {
        (x, t)
    }
}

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
/// `value` for eight points at once. Each lane runs the same operations in the same order as `value`, so every
/// lane is bit-identical to the scalar result. Plain arrays only (no SIMD crate), so the compiler decides how the
/// lanes map to vector registers. Rust does not fuse multiply and add, so no lane differs by platform.
#[inline]
pub fn value8(seed: u64, x: [f32; 8], z: [f32; 8]) -> [f32; 8] {
    let (mut xf, mut xi, mut zf, mut zi) = ([0f32; 8], [0i32; 8], [0f32; 8], [0i32; 8]);
    for l in 0..8 {
        (xf[l], xi[l]) = floor_split(x[l]);
        (zf[l], zi[l]) = floor_split(z[l]);
    }
    let mut out = [0f32; 8];
    for l in 0..8 {
        let (mut fx, mut fz) = (x[l] - xf[l], z[l] - zf[l]);
        fx = fx * fx * (3.0 - 2.0 * fx);
        fz = fz * fz * (3.0 - 2.0 * fz);
        let (a, b, c, d) = (
            rand(seed, xi[l], zi[l]),
            rand(seed, xi[l] + 1, zi[l]),
            rand(seed, xi[l], zi[l] + 1),
            rand(seed, xi[l] + 1, zi[l] + 1),
        );
        out[l] = a + (b - a) * fx + (c - a) * fz + (a - b - c + d) * fx * fz;
    }
    out
}
/// `fbm` for eight points at once, each lane bit-identical to `fbm` (same octave order and accumulation).
#[inline]
pub fn fbm8(seed: u64, x: [f32; 8], z: [f32; 8], octaves: u32) -> [f32; 8] {
    let (mut sum, mut amp, mut freq, mut total) = ([0f32; 8], 0.5f32, 1.0f32, 0.0f32);
    for i in 0..octaves {
        let s = seed.wrapping_add(i as u64 * 7919);
        let xs = x.map(|v| v * freq);
        let zs = z.map(|v| v * freq);
        let vals = value8(s, xs, zs);
        for l in 0..8 {
            sum[l] += amp * vals[l];
        }
        total += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    sum.map(|v| v / total)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Lanes of the batched forms match the scalar ones bit for bit, across signs, scales and the
    /// float-to-int edges.
    #[test]
    fn batched_noise_matches_scalar_bit_for_bit() {
        let mut pts = vec![];
        let mut v = 0x1234_5678u32;
        for _ in 0..400 {
            v = v.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let x = (v as i32 as f32) / 65_536.0;
            v = v.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let z = (v as i32 as f32) / 4_096.0;
            pts.push((x, z));
        }
        pts.extend([
            (0.0, 0.0),
            (-0.0, 8_388_608.0),
            (-8_388_609.5, 3.5),
            (1.0e6, -1.0e6),
            (f32::NAN, 1.0),
        ]);
        for chunk in pts.chunks(8) {
            let mut xs = [0f32; 8];
            let mut zs = [0f32; 8];
            for (l, &(x, z)) in chunk.iter().enumerate() {
                xs[l] = x;
                zs[l] = z;
            }
            let v8 = value8(99, xs, zs);
            let f8 = fbm8(99, xs, zs, 4);
            for (l, &(x, z)) in chunk.iter().enumerate() {
                assert_eq!(
                    v8[l].to_bits(),
                    value(99, x, z).to_bits(),
                    "value at {x}, {z}"
                );
                assert_eq!(
                    f8[l].to_bits(),
                    fbm(99, x, z, 4).to_bits(),
                    "fbm at {x}, {z}"
                );
            }
        }
    }
}
