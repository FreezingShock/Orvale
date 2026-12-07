//! Colour helpers that need no graphics crate. A colour is `[u8; 3]` red, green, blue.

/// Blends two colours: `t` of the way from `a` to `b`. `t` is clamped to 0 to 1, and each channel is rounded to
/// the nearest level. Callers that used to truncate instead can differ by one level.
pub fn mix_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ends_are_the_endpoints_and_t_is_clamped() {
        let a = [10, 200, 0];
        let b = [250, 0, 128];
        assert_eq!(mix_rgb(a, b, 0.0), a);
        assert_eq!(mix_rgb(a, b, 1.0), b);
        assert_eq!(mix_rgb(a, b, -3.0), a);
        assert_eq!(mix_rgb(a, b, 7.0), b);
    }

    #[test]
    fn midpoint_rounds_to_nearest() {
        // 0 to 255 at half is 127.5: rounds up to 128, where truncation gave 127.
        assert_eq!(mix_rgb([0, 0, 0], [255, 255, 255], 0.5), [128, 128, 128]);
    }
}
