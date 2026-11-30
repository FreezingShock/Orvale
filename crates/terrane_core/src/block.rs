//! Block types. One byte each, one flat color each. Add a block by adding a line in both lists.
#[repr(u8)] #[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Block { Air = 0, Grass, Dirt, Sand, Stone, DarkStone, Snow, Path, Cobble, Plank, Trunk, Leaf, LightLeaf, PineLeaf, AutumnLeaf, GoldLeaf, Lantern, Water, Marble }
pub const COLORS: [[u8; 3]; 19] = [[0, 0, 0], [75, 179, 58], [107, 84, 64], [214, 201, 140], [128, 131, 140], [92, 95, 107], [238, 243, 251], [140, 123, 102], [150, 150, 158],
    [168, 120, 63], [74, 47, 34], [63, 154, 52], [111, 191, 74], [31, 90, 51], [217, 112, 42], [201, 161, 58], [247, 180, 90], [60, 140, 190], [226, 224, 214]];
pub const AIR: u8 = 0;
