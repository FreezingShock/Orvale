//! A hinged block swinging between two poses: the shape a renderer draws while a block turns about a vertical axis.
//! The world already holds the final state; this is only the picture of getting there, so it carries no rules.

/// How long a swing takes, in seconds.
pub const SECS: f32 = 0.42;

/// One box of a swinging shape, in block units from the cell corner: corners, colour, and which faces to draw
/// (bit `f` for face `f`: +x, -x, +y, -y, +z, -z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwingBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub rgb: [u8; 3],
    pub faces: u8,
}

/// A shape that turns about the vertical line through `pivot` (x, z in block units from the cell corner), by
/// `angle` radians (positive turns +x towards -z, like a right-handed turn about +y).
#[derive(Clone, Debug, PartialEq)]
pub struct Swing {
    /// The cell the shape belongs to (its lowest cell): a second swing of the same cell replaces the first.
    pub cell: [i32; 3],
    pub pivot: [f32; 2],
    pub angle: f32,
    pub boxes: Vec<SwingBox>,
}

/// The turn fraction at `t` in 0..=1: eases in and out, pulling back a little first (the windup) and settling past
/// the end by a hair before it rests (the overshoot).
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    const C1: f32 = 1.1;
    const C2: f32 = C1 * 1.525;
    if t < 0.5 {
        let u = 2.0 * t;
        u * u * ((C2 + 1.0) * u - C2) / 2.0
    } else {
        let u = 2.0 * t - 2.0;
        (u * u * ((C2 + 1.0) * u + C2) + 2.0) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_starts_at_rest_pulls_back_then_ends_at_rest() {
        assert_eq!(ease(0.0), 0.0);
        assert!((ease(1.0) - 1.0).abs() < 1e-5);
        assert!((0..20).any(|i| ease(i as f32 / 100.0) < -0.01), "no windup");
        assert!(
            (60..100).any(|i| ease(i as f32 / 100.0) > 1.01),
            "no overshoot"
        );
    }
}
