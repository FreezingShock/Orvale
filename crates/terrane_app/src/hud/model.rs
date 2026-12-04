//! The small voxel models of dropped items. Each is a few cubes in block units, centred on the item's
//! middle. A material is a cluster of cubes in its colour. Gear is a shape per layer: a tool is an axe,
//! armour a plate, an accessory a gem. Every cube glows in its item's rarity colour (see `hud::Drop`).

use orvale::gameplay::inventory::Stack;
use orvale::gameplay::item::Layer;

/// Edge of one model cube, in blocks: a tenth of a block, the fine-voxel scale.
pub const CUBE: f32 = 0.1;

pub type Voxel = ([f32; 3], [u8; 3]);

const WOOD: [u8; 3] = [0x8A, 0x6A, 0x4F];
const IRON: [u8; 3] = [0x9A, 0xA3, 0xB5];
const PLATE: [u8; 3] = [0x6B, 0x5A, 0x6E];
const GOLD: [u8; 3] = [0xD9, 0xA4, 0x41];
const STONE: [u8; 3] = [0x8C, 0x8F, 0x98];

/// The head colour of a break tool by tier: wood 1 (the handle's colour), stone 2, iron 3.
fn head_colour(tier: u8) -> [u8; 3] {
    match tier {
        0 | 1 => WOOD,
        2 => STONE,
        _ => IRON,
    }
}

/// The colour a stack shows in a bag slot and on the model's base.
pub fn colour(stack: &Stack) -> [u8; 3] {
    match stack {
        Stack::Material { key, .. } => match *key {
            "oak_log" => WOOD,
            "sap" => GOLD,
            "sapling" => [0x7F, 0xA8, 0x65],
            "gem_dust" => [0x9F, 0xD6, 0xE8],
            // A block item is drawn in its block's colour.
            _ => orvale::gameplay::inventory::item_block(key).map_or(IRON, orvale::blocks::color),
        },
        Stack::Gear(gear) => match gear.def() {
            // A break tool shows its tier's metal, so the three tiers read apart in the bag.
            Some(def) => match def.layer {
                Layer::Tool(_) => WOOD,
                Layer::Break(_) => head_colour(def.tier),
                Layer::Armour(_) => PLATE,
                Layer::Accessory => GOLD,
            },
            None => IRON,
        },
    }
}

/// The cubes of a stack's model, offsets from the centre in blocks.
pub fn voxels(stack: &Stack) -> Vec<Voxel> {
    let c = colour(stack);
    match stack {
        Stack::Material { .. } => {
            let h = CUBE * 0.6;
            let mut v = Vec::with_capacity(8);
            for y in [-h, h] {
                for z in [-h, h] {
                    for x in [-h, h] {
                        v.push(([x, y, z], c));
                    }
                }
            }
            v
        }
        Stack::Gear(gear) => match gear.def().map(|d| d.layer) {
            Some(Layer::Tool(_)) | Some(Layer::Break(_)) => {
                // Handle up the middle, a three-cube head across the top. A break tool's head is its tier's metal.
                let head = match gear.def() {
                    Some(def) if matches!(def.layer, Layer::Break(_)) => head_colour(def.tier),
                    _ => IRON,
                };
                let mut v: Vec<Voxel> = [-0.1, -0.03, 0.04, 0.11]
                    .iter()
                    .map(|&y| ([0.0, y, 0.0], WOOD))
                    .collect();
                for x in [-CUBE, 0.0, CUBE] {
                    v.push(([x, 0.14, 0.0], head));
                }
                v
            }
            Some(Layer::Armour(_)) => {
                let mut v = Vec::with_capacity(6);
                for x in [-0.06, 0.06] {
                    for y in [-0.1, 0.0, 0.1] {
                        v.push(([x, y, 0.0], PLATE));
                    }
                }
                v
            }
            Some(Layer::Accessory) => vec![
                ([0.0, 0.12, 0.0], GOLD),
                ([0.0, -0.12, 0.0], GOLD),
                ([-0.1, 0.0, 0.0], GOLD),
                ([0.1, 0.0, 0.0], GOLD),
                ([0.0, 0.0, 0.0], [0xF7, 0xB4, 0x5A]),
            ],
            None => vec![([0.0, 0.0, 0.0], IRON)],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orvale::gameplay::item::Gear;

    #[test]
    fn every_kind_has_a_model() {
        let stacks = [
            Stack::Material {
                key: "oak_log",
                count: 1,
            },
            Stack::Gear(Gear::new("oak_axe")),
            Stack::Gear(Gear::new("hearth_cloak")),
            Stack::Gear(Gear::new("seedling_charm")),
            Stack::Gear(Gear::new("wood_pickaxe")),
            Stack::Gear(Gear::new("iron_shovel")),
        ];
        for s in &stacks {
            assert!(!voxels(s).is_empty());
        }
    }
}
