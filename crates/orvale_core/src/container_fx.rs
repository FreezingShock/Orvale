//! Looks for the furnace: the embers that float up out of a burning furnace's flue. One particle at a time on the one
//! particle system (`terrane_core::particles`); the app asks for a few a second per lit furnace near the camera.
//! Look-wise only. A spin number picks the spread, so the same frames always give the same picture.
use terrane_core::particles::{hash, Particle, Pool};

/// The flue is the slot in the middle of the furnace's top.
const FLUE_Y: f32 = 1.0;

/// One ember rising from the furnace at `cell`. `spin` varies one from the next.
pub fn ember(pool: &mut Pool, cell: [i32; 3], spin: u32) {
    let h = |k: u32| hash(spin, k, 7);
    let at = [
        cell[0] as f32 + 0.5 + (h(0) - 0.5) * 0.28,
        cell[1] as f32 + FLUE_Y,
        cell[2] as f32 + 0.5 + (h(1) - 0.5) * 0.18,
    ];
    let vel = [(h(2) - 0.5) * 0.25, 0.55 + 0.5 * h(3), (h(4) - 0.5) * 0.25];
    pool.add(
        Particle::new(
            at,
            vel,
            0.9 + 0.7 * h(5),
            0.035 + 0.025 * h(6),
            [255, 176, 72],
        )
        .glow()
        .fade_to([150, 52, 44])
        .drag(0.6),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ember_starts_over_the_flue_and_rises() {
        let mut pool = Pool::default();
        ember(&mut pool, [10, 60, -4], 3);
        assert_eq!(pool.len(), 1);
        let p = pool.visible().next().unwrap();
        assert!((p.pos[0] - 10.5).abs() < 0.2 && (p.pos[2] - -3.5).abs() < 0.2);
        assert!((p.pos[1] - 61.0).abs() < 1e-3);
        assert!(p.vel[1] > 0.5);
    }
}
