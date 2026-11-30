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
pub fn value(seed: u64, x: f32, z: f32) -> f32 {
    let (xi, zi) = (x.floor(), z.floor());
    let (mut fx, mut fz) = (x - xi, z - zi);
    fx = fx * fx * (3.0 - 2.0 * fx);
    fz = fz * fz * (3.0 - 2.0 * fz);
    let (xi, zi) = (xi as i32, zi as i32);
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
