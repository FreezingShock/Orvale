//! Instanced boxes for particles and other small cubes (toggle `TERRANE_GPU_PARTICLES`; on by default since a PC run on
//! 19 Dec found no difference beyond off-against-off noise; `0` turns it off).
//!
//! With it off, `Frame::cube` and `Frame::streak` write 36 vertices (1,152 bytes) per box every frame. With it on
//! they write one 56-byte instance: the centre, the three half-axes and the colour. `vs_box` in actor.wgsl builds
//! the same 12 triangles from the vertex index (face k along half-axis k, + then - side, corners in the same
//! order), with the face normal the CPU used. The fragment shader is `fs_actor`, so the look is unchanged.
//!
//! Solid boxes draw with the solid actors (before the water); see-through ones after the water, after the CPU's
//! see-through triangles, in the order they were added.
use bytemuck::{Pod, Zeroable};

/// Whether boxes are instanced on the GPU (on unless `TERRANE_GPU_PARTICLES=0`).
pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("TERRANE_GPU_PARTICLES")
            .map(|v| v != "0" && v != "off")
            .unwrap_or(true)
    })
}

/// Whether a box with this `alpha` is instanced. By default only opaque boxes are (`TERRANE_GPU_PARTICLES=1`): they are depth
/// tested, so their draw order cannot show. A see-through box blends with what is under it, and instancing moves it
/// after every CPU see-through triangle, which changes the blend order where they overlap (4 pixels in the night
/// ambient capture on the PC). `TERRANE_GPU_PARTICLES=all` instances those too (faster, not pixel-identical).
pub fn inst(alpha: u8) -> bool {
    static ALL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    on() && (alpha == 255
        || *ALL.get_or_init(|| {
            std::env::var("TERRANE_GPU_PARTICLES")
                .map(|v| v == "all")
                .unwrap_or(false)
        }))
}

/// One box: centre and kind (lit or glowing), its three half-axes, colour with alpha.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub struct BoxInst {
    pub centre: [f32; 4],
    pub a0: [f32; 3],
    pub a1: [f32; 3],
    pub a2: [f32; 3],
    pub rgba: [u8; 4],
}

pub const BOX_BYTES: u64 = std::mem::size_of::<BoxInst>() as u64;

impl BoxInst {
    pub fn solid(&self) -> bool {
        self.rgba[3] == 255
    }
}

/// The vertex buffer layout of one instance.
pub fn layout() -> wgpu::VertexBufferLayout<'static> {
    const ATTRS: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
        0 => Float32x4, 1 => Float32x3, 2 => Float32x3, 3 => Float32x3, 4 => Unorm8x4
    ];
    wgpu::VertexBufferLayout {
        array_stride: BOX_BYTES,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &ATTRS,
    }
}
