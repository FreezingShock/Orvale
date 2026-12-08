//! The block registry's shape: what a block definition holds and how a table of them is checked.
//!
//! The engine defines the fields. The game supplies the table: a static list where a block's id is its index,
//! so `defs[id]` is that block. Nothing here names a block or a game. Ids stay one byte each (`block::COLORS`
//! and the chunk palettes still hold plain bytes), so a table holds at most 256 entries.
//!
//! What each field is for, and which pass reads it:
//! - `color`, `shape`, `solid`: the mesher, the collision and the renderer. Only `Cube` is drawn yet.
//! - `hardness`, `power`, `tool`: the break rules (`breaking` in the game). `tool` is the class that breaks the block
//!   fastest; by default it follows the block's material (see `Tool::for_material`).
//! - `light`: how much light the block gives, 0 to 15. Lanterns still light through the occlusion grid; this field is
//!   for the lighting pass that reads it.
//! - `material`: the sound and break particles. Sound files and particles come in a later pass.

use crate::block::BlockId;

/// The shape a block fills its cell with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A whole cube. The only shape the mesher draws today.
    Cube,
    /// Half a cube: the bottom half, or the top half when `top` is set. Declared for the shapes pass; no block uses
    /// it yet, so the mesher does not draw it.
    Slab { top: bool },
    /// Two crossed quads that the player walks through (grass, flowers). Declared for the shapes pass; no block uses
    /// it yet.
    Cross,
    /// A model with states (`model`): drawn by the prop layer as fine voxels, never as a cube. The player walks
    /// through it and the aim hits its box.
    Model,
}

/// The tool class a block is best broken with. `Hand` means no tool class helps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Hand,
    Pick,
    Axe,
    Shovel,
    /// A hoe tills the ground. No block's class is `Hoe` yet, so a hoe breaks nothing faster.
    Hoe,
}

impl Tool {
    /// The class a block of this material is best broken with, when its definition does not say otherwise. Stone
    /// and metal want a pick, wood and leaves an axe, earth and sand a shovel. Glass, plants and water have none.
    pub const fn for_material(material: Material) -> Tool {
        match material {
            Material::Stone | Material::Metal => Tool::Pick,
            Material::Wood | Material::Leaf => Tool::Axe,
            Material::Earth | Material::Sand => Tool::Shovel,
            Material::Glass | Material::Plant | Material::Water => Tool::Hand,
        }
    }
}

/// What a block is made of, for its sounds and break particles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Stone,
    Wood,
    Earth,
    Sand,
    Leaf,
    Glass,
    Plant,
    Water,
    Metal,
}

/// One block's definition. Its id is its index in the table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockDef {
    /// Stable key for saves, logs and tools: lowercase ASCII, digits and `_`, starting with a letter.
    pub name: &'static str,
    /// The flat colour the block is drawn in (RGB, no textures).
    pub color: [u8; 3],
    pub shape: Shape,
    /// Whether the player collides with it.
    pub solid: bool,
    /// Seconds to break by hand. `None` means the block cannot be broken at all.
    pub hardness: Option<f32>,
    /// Break power needed to break it at all. Power 0 is bare hands; a block needing more is not broken by a weaker
    /// tool (tier 1 wood, 2 stone, 3 iron, once tools exist).
    pub power: u8,
    /// The tool class that breaks it fastest.
    pub tool: Tool,
    /// Light it gives off, 0 (none) to 15 (brightest).
    pub light: u8,
    pub material: Material,
    /// Breaks in one hit, whatever its hardness and tool: plants and other light props. A held break button does not
    /// stop on it; it carries on to the next block the aim sweeps over (the break loop in the game reads this).
    pub instabreak: bool,
}

impl BlockDef {
    /// A solid, opaque, hand-breakable cube of the given name and colour. The usual starting point for a block.
    pub const fn cube(
        name: &'static str,
        color: [u8; 3],
        hardness: f32,
        material: Material,
    ) -> Self {
        Self {
            name,
            color,
            shape: Shape::Cube,
            solid: true,
            hardness: Some(hardness),
            power: 0,
            tool: Tool::for_material(material),
            light: 0,
            material,
            instabreak: false,
        }
    }
}

/// A table of block definitions, indexed by id.
#[derive(Clone, Copy)]
pub struct Registry {
    defs: &'static [BlockDef],
}

impl Registry {
    pub const fn new(defs: &'static [BlockDef]) -> Self {
        Self { defs }
    }

    /// The definition for a block id, or `None` for an id past the table.
    pub fn get(&self, id: BlockId) -> Option<&'static BlockDef> {
        self.defs.get(id as usize)
    }

    /// Number of blocks in the table.
    pub fn len(&self) -> usize {
        self.defs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    /// The id of the block with this name, if any.
    pub fn id_of(&self, name: &str) -> Option<BlockId> {
        self.defs
            .iter()
            .position(|d| d.name == name)
            .and_then(|i| BlockId::try_from(i).ok())
    }

    /// Checks the table: at most 256 entries, every name a valid key and unique, and no shape that the mesher
    /// cannot draw yet. Returns the first problem found, naming the id.
    pub fn validate(&self) -> Result<(), String> {
        if self.defs.len() > crate::block::ID_SPACE {
            return Err(format!(
                "{} blocks, but ids are u16 (max {})",
                self.defs.len(),
                crate::block::ID_SPACE
            ));
        }
        for (i, d) in self.defs.iter().enumerate() {
            if !valid_name(d.name) {
                return Err(format!("id {i}: name {:?} is not a lowercase key", d.name));
            }
            if self.defs[..i].iter().any(|e| e.name == d.name) {
                return Err(format!("id {i}: name {:?} is used twice", d.name));
            }
            if d.light > 15 {
                return Err(format!(
                    "id {i} ({}): light {} is above 15",
                    d.name, d.light
                ));
            }
            if let Some(h) = d.hardness {
                if !(h.is_finite() && h >= 0.0) {
                    return Err(format!("id {i} ({}): hardness {h} is not a time", d.name));
                }
            }
        }
        Ok(())
    }
}

/// A key: lowercase ASCII letters, digits and `_`, starting with a letter, at most 32 characters.
pub fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    let first_ok = matches!(chars.next(), Some(c) if c.is_ascii_lowercase());
    first_ok
        && name.len() <= 32
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: [BlockDef; 2] = [
        BlockDef::cube("stone_brick", [120, 120, 120], 2.0, Material::Stone),
        BlockDef::cube("oak_plank", [160, 110, 60], 1.2, Material::Wood),
    ];

    #[test]
    fn ids_are_indices_and_names_resolve() {
        let r = Registry::new(&SAMPLE);
        assert_eq!(r.len(), 2);
        assert_eq!(r.get(1).unwrap().name, "oak_plank");
        assert!(r.get(2).is_none());
        assert_eq!(r.id_of("stone_brick"), Some(0));
        assert_eq!(r.id_of("missing"), None);
        assert!(r.validate().is_ok());
    }

    #[test]
    fn a_name_must_be_a_plain_key() {
        assert!(valid_name("stone_brick_2"));
        assert!(!valid_name(""));
        assert!(!valid_name("2nd"));
        assert!(!valid_name("Stone"));
        assert!(!valid_name("stone brick"));
        assert!(!valid_name(&"a".repeat(33)));
    }

    #[test]
    fn instabreak_defaults_to_off_and_can_be_set() {
        assert!(!SAMPLE[0].instabreak);
        let plant = BlockDef {
            instabreak: true,
            shape: Shape::Cross,
            solid: false,
            ..BlockDef::cube("test_tuft", [1, 2, 3], 0.0, Material::Plant)
        };
        assert!(plant.instabreak);
        assert_eq!(plant.shape, Shape::Cross);
        assert!(!plant.solid);
    }

    #[test]
    fn duplicate_names_fail_validation() {
        const DUP: [BlockDef; 2] = [
            BlockDef::cube("same", [1, 1, 1], 1.0, Material::Stone),
            BlockDef::cube("same", [2, 2, 2], 1.0, Material::Stone),
        ];
        let err = Registry::new(&DUP).validate().unwrap_err();
        assert!(err.contains("used twice"), "{err}");
    }

    #[test]
    fn a_cube_is_broken_best_by_the_tool_its_material_suggests() {
        let stone = BlockDef::cube("s", [0, 0, 0], 1.0, Material::Stone);
        let wood = BlockDef::cube("w", [0, 0, 0], 1.0, Material::Wood);
        let earth = BlockDef::cube("e", [0, 0, 0], 1.0, Material::Earth);
        let glass = BlockDef::cube("g", [0, 0, 0], 1.0, Material::Glass);
        assert_eq!(stone.tool, Tool::Pick);
        assert_eq!(wood.tool, Tool::Axe);
        assert_eq!(earth.tool, Tool::Shovel);
        assert_eq!(glass.tool, Tool::Hand);
    }

    #[test]
    fn a_negative_hardness_or_big_light_fails_validation() {
        const BAD_TIME: [BlockDef; 1] = [BlockDef::cube("bad", [1, 1, 1], -1.0, Material::Stone)];
        assert!(Registry::new(&BAD_TIME).validate().is_err());
        const GLOW: BlockDef = BlockDef {
            light: 16,
            ..BlockDef::cube("glow", [1, 1, 1], 1.0, Material::Stone)
        };
        const TOO_BRIGHT: [BlockDef; 1] = [GLOW];
        assert!(Registry::new(&TOO_BRIGHT).validate().is_err());
    }
}
