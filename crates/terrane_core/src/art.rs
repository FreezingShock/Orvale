//! Block surface art as data: which pixel pattern each face of a block draws, and the colours it uses.
//!
//! The patterns themselves are drawn by the renderer from the world position (no image files), on a grid of
//! `TEXELS` texels per block edge. This module only names them and packs a block's choice into four words, so a
//! game can describe its blocks without knowing the renderer. Nothing here draws, and nothing reads the GPU.
//!
//! The packed layout (read again by the block shader, `art` in `terrane_app/src/shader.wgsl`):
//! - word 0: base colour in bits 0-23 (r, g, b), top pattern in bits 24-31
//! - word 1: accent colour, side pattern
//! - word 2: second accent colour, bottom pattern
//! - word 3: bits 0-7 contrast (128 is the pattern's own contrast), bits 8-15 glow (0 none, 255 strongest),
//!   bits 16-23 a seed that shifts the pattern so two blocks with the same pattern do not line up

/// Texels along one block edge. A texel is 1/16 of a block.
pub const TEXELS: u32 = 16;

/// The surface patterns the renderer knows. The number is what the shader switches on: never reorder.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    /// One flat colour (water, glass, plants, unknown blocks).
    Flat = 0,
    /// Short blades in four shades with warm and cool flecks. The base colour is the grass colour.
    Turf = 1,
    /// Soil (accent) with a ragged fringe of turf (base) hanging from the top edge.
    TurfSide = 2,
    /// Crumbly soil in three shades with clumps and the odd pebble (second accent).
    Soil = 3,
    /// Soil drawn in the accent colour: the underside of a turf block.
    UnderSoil = 4,
    /// Rock: broad soft blotches, fine speckle and a few hairline cracks (accent).
    Rock = 5,
    /// Rounded stones of mixed shade set in mortar (accent).
    Cobble = 6,
    /// Cobble with moss (second accent) creeping over the tops of the stones.
    MossyCobble = 7,
    /// Fine grains with low ripples on top faces. Light grains are the accent, dark ones the second accent.
    Grain = 8,
    /// Small pebbles in several tones (base, warm accent, cool second accent) with dark gaps.
    Pebbles = 9,
    /// Horizontal bands of 2 to 4 texels in base and accent, as in clay and sandstone.
    Layers = 10,
    /// Boards four texels wide with seams (accent), staggered joints and grain (second accent).
    Boards = 11,
    /// Bark: vertical ridges and dark furrows (accent).
    Bark = 12,
    /// Pale papery bark (base) with dark horizontal marks (accent).
    PaperBark = 13,
    /// The cut end of a log: rings in the second accent around a pith, with a bark rim (base).
    Rings = 14,
    /// Rock (base) with clusters of ore (accent) lit by a highlight texel (second accent). Glow lights the ore.
    Ore = 15,
    /// Bricks eight by four texels in running bond, mortar in the accent, burnt bricks in the second accent.
    Brick = 16,
    /// Soft powder with rare sparkles (snow).
    Powder = 17,
    /// Overlapping roof tiles, lit along their tops, with dark gaps (accent).
    Tiles = 18,
    /// Straw strands, vertical, with dark gaps (accent).
    Straw = 19,
    /// Smooth stone with thin wandering veins (accent).
    Veined = 20,
    /// A panel (base) in a frame (accent), with a lit inner bevel. Glow lights the panel.
    Framed = 21,
    /// Faceted crystal, each facet a shade between base and second accent, with bright edges. Glow lights it.
    Crystal = 22,
    /// Plaster or packed ground: soft blotches and the odd pit.
    Plaster = 23,
    /// Dark fibrous ground with short streaks (accent).
    Fibre = 24,
    /// Knitted wool: staggered stitches four texels wide and three tall, lit at the top of each loop, with soft
    /// fluff (a dark seam between stitches is the accent, light fibre flecks the second accent).
    Wool = 25,
    /// A workbench side (base: planks, accent: the dark corner posts and apron, second accent unused): a saw and a
    /// hammer hang on the planks between two posts, under a dark top apron.
    Workbench = 26,
    /// A furnace side (base: the stone courses, accent: the iron posts, cap and bars, second accent: the fire): an arched
    /// mouth with a grate over a fire bed. The fire bed and the mouth's glow light up (with the art's glow byte) when the
    /// second accent is bright, so one pattern draws the furnace out and lit.
    Furnace = 27,
    /// A furnace top (base: unused, accent: the iron plate, second accent: the fire): a plate with a flue slot showing
    /// the glow.
    FurnaceTop = 28,
    /// A bale's side: packed straw strands (base, light flecks in the second accent) bound by two twines two texels
    /// wide (accent), running up the face at a quarter and three quarters across.
    Bale = 29,
    /// A bale's cut end: short straw ends packed tight (base and second accent, darker gaps toward the blue shade), a
    /// rim of folded straw, and the two twines (accent) crossing it each way.
    BaleEnd = 30,
    /// A smoker's side (base: the stone panels, accent: the wood frame): corner posts and rails round two stone
    /// panels. Its front (`SmokerFront`) is picked by `Art::front`.
    SmokerSide = 31,
    /// A smoker's front (base: stone, accent: the wood frame, second accent: the fire): a lit window above a firebox.
    SmokerFront = 32,
    /// A smoker's top (base: stone, accent: the wood corners): a stone rim round a dark hopper.
    SmokerTop = 33,
    /// A blast furnace's side (base: the dark body, accent: the light stone base band and brackets): iron brackets at
    /// the top corners and a pale band along the foot. Its front (`BlastFront`) is picked by `Art::front`.
    BlastSide = 34,
    /// A blast furnace's front (second accent: the glow): a plate with a grille of three bars that glow when lit.
    BlastFront = 35,
    /// Dressed smooth stone (base): a one-texel outline in the accent, a lit inner bevel in the second accent on the
    /// upper and left edges, a calm face with a faint diagonal sheen. Polished and smooth stones.
    Polished = 36,
    /// Square tiles eight texels across (base), grout in the accent, a lit top and left bevel in the second accent;
    /// each tile a slightly different shade. Deepslate and sandstone tiles.
    Tile = 37,
    /// Basalt: on the sides, vertical columns three texels wide with dark grooves (accent) and pale flecks (second
    /// accent); on the top, cells like the cut ends of columns.
    Columns = 38,
    /// Deepslate sides: wavy horizontal strata in four shades, dark seams (accent), light chips (second accent). The
    /// top and bottom use the rock pattern in the same colours.
    Strata = 39,
    /// Bricks of packed pebbles: the brick layout of `Brick`, each brick made of small stones (base and second
    /// accent) set in mortar (accent). Gravel bricks.
    PebbleBrick = 40,
    /// Sand: low diagonal ripples in three shades, fine grain, light grains (accent), dark grains (second accent)
    /// and the odd shell-bit.
    Dune = 41,
    /// Tuff: soft blotches in five shades with a greener dark patch (accent), pale wandering streaks (second accent)
    /// and small pits.
    Tuff = 42,
    /// Large bevelled bricks, sixteen texels by eight in running bond: mortar in the accent, each brick lit along its
    /// top and left (second accent) and shaded along its bottom and right. Stone, tuff and deepslate bricks.
    BevelBrick = 43,
    /// `BevelBrick` overgrown: moss (second accent) creeps over the tops of the bricks and into the mortar.
    MossyBrick = 44,
    /// Small tiles four texels across: grout in the accent, a lit top edge (second accent). Deepslate tiles.
    TileSmall = 45,
    /// Slate: thin plates a couple of texels thick, tilted a little, each its own shade, with a lit edge (second
    /// accent) over a dark seam (accent), short cracks and flakes.
    Slate = 46,
    /// Dark rough rock: blotches at four scales, mineral flecks (second accent), cracks and pits (accent).
    Crag = 47,
    /// Polished stone over tuff's mottling: the `Polished` frame round a softly mottled face.
    PolishedTuff = 48,
    /// A sandy top: dune ripples and grain inside a carved rim (accent) with a lit inner bevel (second accent).
    SandTop = 49,
    /// Granite: reddish mottling with clusters of pale feldspar (second accent) and small dark mica flecks (accent).
    Granite = 50,
}

/// How a block looks: its colours, a pattern per face group, and three tuning bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Art {
    pub base: [u8; 3],
    pub accent: [u8; 3],
    pub accent2: [u8; 3],
    pub top: Pattern,
    pub side: Pattern,
    pub bottom: Pattern,
    /// 128 draws the pattern as designed; lower is calmer, higher is bolder.
    pub contrast: u8,
    /// 0 for no light of its own. Lights the parts of the pattern that glow (ore flecks, crystal, a lamp panel).
    pub glow: u8,
    /// Shifts the pattern's hash, so two blocks that share a pattern do not repeat each other.
    pub seed: u8,
    /// A side face that wears the furnace mouth instead of `side`: 0 for none, else the face index (0 +x ... 5 -z,
    /// the shader's order) plus one. Only the furnace uses it (`furnace_face`). Packed in bits 26-28 of word 3.
    pub front: u8,
}

impl Art {
    /// One pattern on every face.
    pub const fn same(p: Pattern, base: [u8; 3], accent: [u8; 3], accent2: [u8; 3]) -> Self {
        Self::faces(p, p, p, base, accent, accent2)
    }

    /// A pattern for the top, the sides and the bottom.
    pub const fn faces(
        top: Pattern,
        side: Pattern,
        bottom: Pattern,
        base: [u8; 3],
        accent: [u8; 3],
        accent2: [u8; 3],
    ) -> Self {
        Self {
            base,
            accent,
            accent2,
            top,
            side,
            bottom,
            contrast: 128,
            glow: 0,
            seed: 0,
            front: 0,
        }
    }

    /// A flat colour on every face.
    pub const fn flat(base: [u8; 3]) -> Self {
        Self::same(Pattern::Flat, base, base, base)
    }

    pub const fn contrast(mut self, c: u8) -> Self {
        self.contrast = c;
        self
    }

    pub const fn glow(mut self, g: u8) -> Self {
        self.glow = g;
        self
    }

    pub const fn seed(mut self, s: u8) -> Self {
        self.seed = s;
        self
    }
    /// The side face `face` (0 +x ... 5 -z) wears the furnace mouth (`pattern` `Furnace`), the others `side`.
    pub const fn front(mut self, face: u8) -> Self {
        self.front = face + 1;
        self
    }

    /// The four words the shader reads (see the module comment for the layout).
    pub const fn pack(&self) -> [u32; 4] {
        const fn rgb(c: [u8; 3]) -> u32 {
            c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16
        }
        [
            rgb(self.base) | (self.top as u32) << 24,
            rgb(self.accent) | (self.side as u32) << 24,
            rgb(self.accent2) | (self.bottom as u32) << 24,
            self.contrast as u32
                | (self.glow as u32) << 8
                | (self.seed as u32) << 16
                | ((self.front & 7) as u32) << 26,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_puts_each_field_in_its_bits() {
        let a = Art::faces(
            Pattern::Turf,
            Pattern::TurfSide,
            Pattern::UnderSoil,
            [1, 2, 3],
            [4, 5, 6],
            [7, 8, 9],
        )
        .contrast(100)
        .glow(200)
        .seed(9);
        let w = a.pack();
        assert_eq!(w[0], 0x0103_0201);
        assert_eq!(w[1], 0x0206_0504);
        assert_eq!(w[2], 0x0409_0807);
        assert_eq!(w[3], 100 | 200 << 8 | 9 << 16);
    }

    #[test]
    fn flat_is_the_same_colour_everywhere() {
        let w = Art::flat([10, 20, 30]).pack();
        assert_eq!(w[0] & 0xff_ffff, w[1] & 0xff_ffff);
        assert_eq!(w[0] >> 24, 0);
        assert_eq!(w[3] & 0xff, 128);
    }
}
