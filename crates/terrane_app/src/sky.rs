//! Sky tint by biome. The sky and fog themselves are in `atmosphere.wgsl` (terrane_props), which every
//! shader that draws sky or fog reads. This file picks the small colour shift for the biome under the
//! camera and eases it over time, so walking across a border fades the colour instead of stepping.
use terrane_core::terrain::Biome;

/// Tint for each biome. It multiplies the sky's base colour, so it stays within 10 % of white and the
/// Orvale look's colours still hold (docs/game/ORVALE_LOOK.md).
pub fn biome_tint(b: Biome) -> [f32; 3] {
    match b {
        Biome::Ocean => [0.92, 1.00, 1.08],
        Biome::Beach => [1.02, 1.00, 1.00],
        Biome::Meadow => [1.00, 1.00, 1.00],
        Biome::Forest => [1.00, 0.98, 0.94],
        Biome::PineForest => [0.93, 0.99, 1.06],
        Biome::Autumn => [1.05, 0.96, 0.92],
        Biome::Desert => [1.08, 0.99, 0.90],
        Biome::Snow => [0.95, 0.99, 1.10],
        // Highland: thin, cool air above the tree line.
        Biome::Highland => [0.94, 0.99, 1.07],
        // Marsh: damp, slightly green haze.
        Biome::Marsh => [0.96, 1.01, 1.00],
        // Steppe: dry and dusty, a little warmer than meadow.
        Biome::Steppe => [1.04, 1.00, 0.92],
    }
}

/// Cloud quality: 0 off, 1 low, 2 high. Read from the settings file (`cloud_quality`). Low is the
/// default on macOS, where the cloud march cost the most in the first capture runs.
pub fn cloud_quality_value(q: u8) -> f32 {
    q.min(2) as f32
}

/// How often the camera's biome is looked up, in blocks. Biomes are hundreds of blocks across, so a
/// coarse grid costs almost nothing and avoids a lookup on every step.
pub const LOOKUP_CELL: f32 = 8.0;

/// Eases the sky tint toward the camera's biome.
pub struct SkyTint {
    cur: [f32; 3],
    target: [f32; 3],
    time: f32,
}

impl SkyTint {
    pub fn new() -> Self {
        Self {
            cur: [1.0; 3],
            target: [1.0; 3],
            time: 0.0,
        }
    }

    pub fn set_biome(&mut self, b: Biome) {
        self.target = biome_tint(b);
    }

    /// Seconds since start, which drifts the clouds. Read by the shaders from `Globals.atmo.w`.
    pub fn time(&self) -> f32 {
        self.time
    }

    /// Moves the tint toward the target over `dt` seconds (about a second to settle) and returns it.
    pub fn step(&mut self, dt: f32) -> [f32; 3] {
        self.time += dt.max(0.0);
        let k = 1.0 - (-dt.max(0.0) * 3.0).exp();
        for i in 0..3 {
            self.cur[i] += (self.target[i] - self.cur[i]) * k;
        }
        self.cur
    }
}

/// The source of a shader that draws sky or fog: the shared atmosphere first, then the shader's own code.
pub fn shader_source(body: &str) -> String {
    format!("{}\n{}", terrane_props::ATMOSPHERE_WGSL, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Biome; 11] = [
        Biome::Ocean,
        Biome::Beach,
        Biome::Meadow,
        Biome::Forest,
        Biome::PineForest,
        Biome::Autumn,
        Biome::Desert,
        Biome::Snow,
        Biome::Highland,
        Biome::Marsh,
        Biome::Steppe,
    ];

    #[test]
    fn tints_stay_near_white() {
        for b in ALL {
            for c in biome_tint(b) {
                assert!((0.9..=1.1).contains(&c), "{b:?} tint {c} is too strong");
            }
        }
    }

    #[test]
    fn tint_settles_on_the_biome() {
        let mut t = SkyTint::new();
        t.set_biome(Biome::Desert);
        let mut last = [1.0; 3];
        for _ in 0..240 {
            last = t.step(1.0 / 60.0);
        }
        for (got, want) in last.iter().zip(biome_tint(Biome::Desert)) {
            assert!((got - want).abs() < 0.002, "{got} != {want}");
        }
    }

    #[test]
    fn globals_size_matches_the_props_crate() {
        // The Rust Globals and the WGSL struct in atmosphere.wgsl must agree, or every shader reads
        // the wrong offsets. terrane_props::GLOBALS_BYTES is the size the props crate expects.
        assert_eq!(
            std::mem::size_of::<crate::Globals>(),
            terrane_props::GLOBALS_BYTES
        );
    }

    #[test]
    fn block_shader_parses_and_validates() {
        // shader.wgsl is the block shader; its sky and fog come from the atmosphere in front of it.
        let src = shader_source(include_str!("shader.wgsl"));
        let module = wgpu::naga::front::wgsl::parse_str(&src).expect("shader.wgsl does not parse");
        wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("shader.wgsl does not validate");
    }
}
