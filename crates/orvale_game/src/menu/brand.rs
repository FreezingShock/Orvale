//! The brand title (the name with the sword) as a texture. Art and rules: `brand/STYLE.md`.
use egui::{
    Color32, ColorImage, Context, Id, Painter, Pos2, Rect, TextureHandle, TextureOptions, Vec2,
};
use orvale_core::brand;

fn texture(ctx: &Context, small: bool) -> TextureHandle {
    let id = Id::unique(("brand_title", small));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return t;
    }
    let bytes = if small {
        brand::TITLE_SMALL_PNG
    } else {
        brand::TITLE_PNG
    };
    let t = ctx.load_texture("brand_title", decode(bytes), TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

/// The art is built into the program as 8 bit RGBA, so a failure here is a broken build (the test catches it).
fn decode(bytes: &[u8]) -> ColorImage {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .expect("brand title is a PNG");
    let mut buf = vec![0; reader.output_buffer_size().expect("brand title size")];
    let info = reader.next_frame(&mut buf).expect("brand title decodes");
    ColorImage::from_rgba_unmultiplied(
        [info.width as usize, info.height as usize],
        &buf[..info.buffer_size()],
    )
}

/// The title `height` points tall, centred on `centre`. `small` picks the art made for header rows.
pub fn title(painter: &Painter, centre: Pos2, height: f32, small: bool, opacity: f32) {
    let t = texture(painter.ctx(), small);
    let size = t.resolution_vec2();
    let rect = Rect::from_center_size(centre, Vec2::new(height * size.x / size.y, height));
    painter.image(
        t.id(),
        rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE.gamma_multiply(opacity.clamp(0.0, 1.0)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_titles_decode_at_their_widths() {
        assert_eq!(decode(brand::TITLE_PNG).width(), 1200);
        assert_eq!(decode(brand::TITLE_SMALL_PNG).width(), 400);
    }
}
