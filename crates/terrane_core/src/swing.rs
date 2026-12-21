//! A hinged block swinging between two poses: the shape a renderer draws while a block turns about a vertical axis.
//! The world already holds the final state; this is only the picture of getting there, so it carries no rules.

/// How long a swing takes, in seconds.
pub const SECS: f32 = 0.42;

/// `SECS` times `TERRANE_SWING_SLOW` (a capture aid: slow motion, so a software renderer that draws a frame in half a
/// second still catches the turn). Unset or not above 1, it is `SECS`.
pub fn secs() -> f32 {
    static SLOW: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    SECS * *SLOW.get_or_init(|| {
        std::env::var("TERRANE_SWING_SLOW")
            .ok()
            .and_then(|v| v.trim().parse::<f32>().ok())
            .filter(|k| *k > 1.0 && *k <= 100.0)
            .unwrap_or(1.0)
    })
}

/// One box of a swinging shape, in block units from the cell corner: corners, colour, and which faces to draw
/// (bit `f` for face `f`: +x, -x, +y, -y, +z, -z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwingBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub rgb: [u8; 3],
    pub faces: u8,
}

/// A shape that turns about the line through `pivot` (block units from the cell corner) along the unit `axis`, by
/// `angle` radians (right-handed about `axis`: about +y, positive turns +x towards -z). A door or a gate turns about
/// a vertical line (`Swing::about_y`), a trapdoor about a horizontal one.
#[derive(Clone, Debug, PartialEq)]
pub struct Swing {
    /// The cell the shape belongs to (its lowest cell): a second swing of the same cell replaces the first.
    pub cell: [i32; 3],
    pub pivot: [f32; 3],
    pub axis: [f32; 3],
    pub angle: f32,
    pub boxes: Vec<SwingBox>,
    /// For each cell row of the shape (0 is `cell`, 1 the cell above), which sides of that cell touch a solid block (bit 0
    /// +x, 1 -x, 2 +y, 3 -y, 4 +z, 5 -z), so the turning leaf takes the contact shading the standing one has. Empty: none.
    pub sides: Vec<u8>,
    /// For each cell row, the baked block light level (0 to 15) at that cell, as the standing shape takes it. Empty: not
    /// known, and the renderer falls back to the nearest lanterns per pixel.
    pub light: Vec<u8>,
}

impl Swing {
    /// A turn about the vertical line through (`pivot[0]`, `pivot[1]`) = (x, z).
    pub fn about_y(cell: [i32; 3], pivot: [f32; 2], angle: f32, boxes: Vec<SwingBox>) -> Swing {
        Swing {
            cell,
            pivot: [pivot[0], 0.0, pivot[1]],
            axis: [0.0, 1.0, 0.0],
            angle,
            boxes,
            sides: Vec::new(),
            light: Vec::new(),
        }
    }

    /// The quarter turn (+90 or -90 degrees) about this swing's axis that takes the box `from` onto the box `to`
    /// (`[x0, y0, z0, x1, y1, z1]` in block units), or `None` when neither does. This is how a hinge picks its way round.
    pub fn quarter_turn(&self, from: [f32; 6], to: [f32; 6]) -> Option<f32> {
        let q = std::f32::consts::FRAC_PI_2;
        [q, -q].into_iter().find(|&a| {
            let turned = turn_box(from, self.pivot, self.axis, a);
            turned.iter().zip(to).all(|(x, y)| (x - y).abs() < 1e-3)
        })
    }
}

/// `b` (`[x0, y0, z0, x1, y1, z1]`) turned by `angle` about the line through `pivot` along `axis`, as the box that holds it.
fn turn_box(b: [f32; 6], pivot: [f32; 3], axis: [f32; 3], angle: f32) -> [f32; 6] {
    let (s, c) = angle.sin_cos();
    let k = axis;
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for i in 0..8 {
        let p = [
            if i & 1 == 0 { b[0] } else { b[3] },
            if i & 2 == 0 { b[1] } else { b[4] },
            if i & 4 == 0 { b[2] } else { b[5] },
        ];
        let v = [p[0] - pivot[0], p[1] - pivot[1], p[2] - pivot[2]];
        // Rodrigues: v c + (k x v) s + k (k . v)(1 - c).
        let kv = k[0] * v[0] + k[1] * v[1] + k[2] * v[2];
        let cr = [
            k[1] * v[2] - k[2] * v[1],
            k[2] * v[0] - k[0] * v[2],
            k[0] * v[1] - k[1] * v[0],
        ];
        for a in 0..3 {
            let r = v[a] * c + cr[a] * s + k[a] * kv * (1.0 - c) + pivot[a];
            lo[a] = lo[a].min(r);
            hi[a] = hi[a].max(r);
        }
    }
    [lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]]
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

    #[test]
    fn a_flat_board_turns_onto_the_wall_about_its_edge() {
        // A 3/16 board on the floor, hinged at its north edge, stands against the north wall.
        let t = 3.0 / 16.0;
        let s = Swing {
            cell: [0; 3],
            pivot: [0.0, t / 2.0, t / 2.0],
            axis: [1.0, 0.0, 0.0],
            angle: 0.0,
            boxes: vec![],
            sides: vec![],
            light: vec![],
        };
        let flat = [0.0, 0.0, 0.0, 1.0, t, 1.0];
        let up = [0.0, 0.0, 0.0, 1.0, 1.0, t];
        let a = s.quarter_turn(flat, up).expect("a turn");
        assert!(s
            .quarter_turn(flat, [0.0, 0.0, 0.0, 1.0, 1.0, 0.5])
            .is_none());
        // And it comes back the other way.
        assert_eq!(s.quarter_turn(up, flat), Some(-a));
    }
}
