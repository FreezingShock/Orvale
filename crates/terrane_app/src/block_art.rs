//! The block art table on the GPU: one uniform buffer of 256 entries, four words each, made once at start from the
//! table the game hands over (`terrane_core::art` describes the layout). The block shader reads it: the vertex stage
//! for a block's base colour, the fragment stage for its pattern (`surface` in shader.wgsl).
//!
//! `TERRANE_BLOCK_ART=0` (or `off`) draws every block in its base colour with no pattern, for before-and-after
//! timings and captures. The palette is the same either way.

/// Bit 24 of the air entry's last word: patterns on. Air is never drawn, so its entry is free for the flag.
const ART_ON: u32 = 1 << 24;

/// Whether the block patterns are on (on unless `TERRANE_BLOCK_ART` is `0` or `off`).
pub fn enabled() -> bool {
    std::env::var("TERRANE_BLOCK_ART").map_or(true, |v| v != "0" && v != "off")
}

/// The table as the shader reads it, with the patterns flag set when `on`.
pub fn words(mut table: [[u32; 4]; 256], on: bool) -> Vec<u32> {
    if on {
        table[0][3] |= ART_ON;
    } else {
        table[0][3] &= !ART_ON;
    }
    table.iter().flatten().copied().collect()
}

/// Upload the table once. 4 KiB, well inside the 16 KiB uniform minimum every backend gives.
pub fn upload(device: &wgpu::Device, table: [[u32; 4]; 256]) -> wgpu::Buffer {
    let on = enabled();
    eprintln!("block art: {}", if on { "patterns" } else { "flat" });
    let data = words(table, on);
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("block art"),
        size: (data.len() * 4) as u64,
        usage: wgpu::BufferUsages::UNIFORM,
        mapped_at_creation: true,
    });
    buf.slice(..)
        .get_mapped_range_mut()
        .expect("new buffer is mapped")
        .copy_from_slice(bytemuck::cast_slice(&data));
    buf.unmap();
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flag_rides_on_air_only() {
        let t = [[7u32, 0, 0, 128]; 256];
        let on = words(t, true);
        assert_eq!(on.len(), 1024);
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
        assert!(src.contains("var<uniform> art: array<vec4<u32>, 256>;"));
        assert!(src.contains("0x1000000u"));
        assert_eq!(ART_ON, 0x100_0000);
    }
}
