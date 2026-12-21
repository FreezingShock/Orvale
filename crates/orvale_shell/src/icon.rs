//! The Orvale app icon as raw RGBA pixels, for the window icon of the launcher and the game. The pixels are
//! `brand/icon/png/orvale-icon-256.png` converted once with Pillow (`crates/orvale_shell/assets/icon/`), so no image
//! decoder is needed at run time. The Windows executable icon is set separately, from `brand/icon/orvale.ico`.

/// The side of the icon in pixels.
pub const SIZE: u32 = 256;
/// Row-major RGBA, 4 bytes a pixel, `SIZE` by `SIZE`.
pub const RGBA: &[u8] = include_bytes!("../assets/icon/orvale-icon-256.rgba");

#[cfg(test)]
mod tests {
    #[test]
    fn icon_bytes_match_its_size() {
        assert_eq!(super::RGBA.len(), (super::SIZE * super::SIZE * 4) as usize);
    }
}
