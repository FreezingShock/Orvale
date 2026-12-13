//! The block art table on the GPU: one storage buffer with an entry per block id (65536, four words each), made once at start from the
//! table the game hands over (`terrane_core::art` describes the layout). The block shader reads it: the vertex stage
//! for a block's base colour, the fragment stage for its pattern (`surface` in shader.wgsl).
//!
//! `TERRANE_BLOCK_ART=0` (or `off`) draws every block in its base colour with no pattern, for before-and-after
//! timings and captures. The palette is the same either way.

/// Bit 24 of the air entry's last word: patterns on. Air is never drawn, so its entry is free for the flag.
const ART_ON: u32 = 1 << 24;
/// Bit 25 of the same word: connected ground is on, so the vertex stage reads the fringe table.
const BLEND_ON: u32 = 1 << 25;
/// Bit 26 of the same word: the Voronoi patterns use the pruned search (`cells_fast` in shader.wgsl). Same pixels.
const ART_FAST: u32 = 1 << 26;

/// Whether the pruned Voronoi search is on (off unless `TERRANE_BLOCK_ART_FAST=1`). Only matters with patterns on.
pub fn fast_enabled() -> bool {
    std::env::var("TERRANE_BLOCK_ART_FAST").is_ok_and(|v| v == "1")
}

/// Whether connected ground is on (on by default; `TERRANE_BLEND=0` or `off` turns it off). The shader reads the
/// fringe table only when this is on.
pub fn blend_enabled() -> bool {
    !std::env::var("TERRANE_BLEND").is_ok_and(|v| v == "0" || v == "off")
}

/// Whether the block patterns are on (on unless `TERRANE_BLOCK_ART` is `0` or `off`).
pub fn enabled() -> bool {
    std::env::var("TERRANE_BLOCK_ART").map_or(true, |v| v != "0" && v != "off")
}

/// The table as the shader reads it, with the patterns flag set when `on`.
pub fn words(mut table: Vec<[u32; 4]>, on: bool) -> Vec<u32> {
    if on {
        table[0][3] |= ART_ON;
    } else {
        table[0][3] &= !ART_ON;
    }
    table.iter().flatten().copied().collect()
}

/// Upload the table once: one entry per block id, 1 MiB. A storage buffer, because a uniform buffer is capped at 64 KiB.
pub fn upload(device: &wgpu::Device, table: Vec<[u32; 4]>) -> wgpu::Buffer {
    let on = enabled();
    eprintln!("block art: {}", if on { "patterns" } else { "flat" });
    let mut data = words(table, on);
    if blend_enabled() {
        data[3] |= BLEND_ON;
    }
    if fast_enabled() {
        data[3] |= ART_FAST;
    }
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("block art"),
        size: (data.len() * 4) as u64,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: true,
    });
    buf.slice(..)
        .get_mapped_range_mut()
        .expect("mapped range")
        .copy_from_slice(bytemuck::cast_slice(&data));
    buf.unmap();
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flag_rides_on_air_only() {
        let t = vec![[7u32, 0, 0, 128]; terrane_core::block::ID_SPACE];
        let on = words(t.clone(), true);
        assert_eq!(on.len(), terrane_core::block::ID_SPACE * 4);
        assert_eq!(on[3], 128 | ART_ON);
        assert_eq!(on[7], 128);
        let off = words(t, false);
        assert_eq!(off[3], 128);
    }

    #[test]
    fn the_shader_reads_the_same_layout() {
        // The shader's pattern numbers must match terrane_core::art::Pattern.
        let src = include_str!("shader.wgsl");
        use terrane_core::art::Pattern as P;
        for (name, p) in [
            ("P_TURF_SIDE", P::TurfSide),
            ("P_UNDER_SOIL", P::UnderSoil),
            ("P_RINGS", P::Rings),
            ("P_FIBRE", P::Fibre),
        ] {
            let line = format!("const {name}: u32 = {}u;", p as u8);
            assert!(src.contains(&line), "{line}");
        }
        assert!(src.contains("var<storage, read> art: array<vec4<u32>>;"));
        assert!(src.contains("0x1000000u"));
        assert_eq!(ART_ON, 0x100_0000);
    }

    /// The block shader with the pruned Voronoi search must still parse and validate, since no GPU runs in CI.
    #[test]
    fn block_shader_with_fast_cells_parses_and_validates() {
        let module = wgpu::naga::front::wgsl::parse_str(crate::with_atmosphere!("shader.wgsl"))
            .expect("shader.wgsl does not parse");
        wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("shader.wgsl does not validate");
    }
}
