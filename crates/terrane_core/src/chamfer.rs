//! The silhouette of a bevelled plate: a rectangle with its four corners cut at 45 degrees. Plain math, shared by the
//! engine's menus, the character's software frame and the launcher, so all three cut the same shape.

/// The eight corners of a rectangle from `min` to `max` (x, y, with y down), clockwise from the top edge's left cut.
/// `cut` is the depth of each corner. It is clamped to half the width and half the height, so the cuts never cross
/// in a box smaller than twice the cut, and it is never negative.
pub fn chamfer_corners(min: [f32; 2], max: [f32; 2], cut: f32) -> [[f32; 2]; 8] {
    let w = (max[0] - min[0]).max(0.0);
    let h = (max[1] - min[1]).max(0.0);
    let c = cut.max(0.0).min(w / 2.0).min(h / 2.0);
    [
        [min[0] + c, min[1]],
        [max[0] - c, min[1]],
        [max[0], min[1] + c],
        [max[0], max[1] - c],
        [max[0] - c, max[1]],
        [min[0] + c, max[1]],
        [min[0], max[1] - c],
        [min[0], min[1] + c],
    ]
}

#[cfg(test)]
mod tests {
    use super::chamfer_corners;

    #[test]
    fn a_box_gets_eight_corners_cut_by_the_given_depth() {
        let p = chamfer_corners([0.0, 0.0], [10.0, 20.0], 2.0);
        assert_eq!(p[0], [2.0, 0.0]);
        assert_eq!(p[2], [10.0, 2.0]);
        assert_eq!(p[4], [8.0, 20.0]);
        assert_eq!(p[7], [0.0, 2.0]);
    }

    #[test]
    fn a_cut_deeper_than_half_the_box_is_clamped_so_the_cuts_do_not_cross() {
        let p = chamfer_corners([0.0, 0.0], [10.0, 4.0], 9.0);
        // The height limits the cut to 2, so the top edge's two corners sit at x = 2 and x = 8.
        assert_eq!(p[0], [2.0, 0.0]);
        assert_eq!(p[1], [8.0, 0.0]);
        assert_eq!(p[2], [10.0, 2.0]);
    }

    #[test]
    fn a_negative_cut_or_an_empty_box_gives_no_cut() {
        assert_eq!(chamfer_corners([1.0, 1.0], [5.0, 5.0], -3.0)[0], [1.0, 1.0]);
        let flat = chamfer_corners([3.0, 3.0], [3.0, 3.0], 4.0);
        assert!(flat.iter().all(|p| *p == [3.0, 3.0]));
    }
}
