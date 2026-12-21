//! Orvale's block art: the pixel pattern and colours of every block face, and the block palette.
//!
//! The patterns are drawn in the block shader from the world position (`terrane_core::art`), so there are no image
//! files. This file picks a pattern per face and the colours for each block, by name, so it does not depend on the
//! order of `blocks::DEFS`.
//!
//! The palette follows the Orvale look: warm lights, blue-purple shade, never black. Stone leans lavender, soil
//! leans plum, wood leans amber. Grass and leaf greens are not set here: they are the biome colours
//! (`blocks::DEFS` and the biome blend), so a block of grass always matches the leaves of its biome.
use crate::blocks::{self, DEFS};
use terrane_core::art::{Art, Pattern as P};
use terrane_core::block::BlockId;

// Shared tones, so stone, cobble and the ores sit in one family.
const STONE: [u8; 3] = [138, 135, 140];
const STONE_DARK: [u8; 3] = [104, 101, 114];
const STONE_LIGHT: [u8; 3] = [170, 166, 166];
const SOIL: [u8; 3] = [116, 84, 68];
const SOIL_PEBBLE: [u8; 3] = [158, 132, 114];
const MORTAR: [u8; 3] = [92, 89, 100];
const MOSS: [u8; 3] = [98, 132, 72];

/// A darker shade of `c` (about four fifths), for seams and shadowed edges of a storage block.
fn dark(c: [u8; 3]) -> [u8; 3] {
    c.map(|v| (v as u16 * 4 / 5) as u8)
}

/// A lighter tint of `c` (a third of the way to cream), for the highlight of a storage block.
fn light(c: [u8; 3]) -> [u8; 3] {
    c.map(|v| (v as u16 + (255 - v as u16) / 3) as u8)
}

/// A log: bark on the sides, rings on the cut ends, in the wood's colours.
fn log(bark: [u8; 3], bark_dark: [u8; 3], rings: [u8; 3]) -> Art {
    Art::faces(P::Rings, P::Bark, P::Rings, bark, bark_dark, rings)
}

/// Knitted wool in `c`: a darker seam toward the blue-purple shade (never black) and pale fluff.
fn wool(c: [u8; 3]) -> Art {
    let f = |v: u8, k: f32, add: f32| (v as f32 * k + add).clamp(0.0, 255.0) as u8;
    let seam = [f(c[0], 0.72, 4.0), f(c[1], 0.70, 4.0), f(c[2], 0.76, 14.0)];
    let fluff = [f(c[0], 0.8, 52.0), f(c[1], 0.8, 50.0), f(c[2], 0.8, 44.0)];
    Art::same(P::Wool, c, seam, fluff).seed(23)
}

/// The art for a block, by its name in `blocks::DEFS`. `color` is the block's table colour, used where the art keeps
/// it (the biome greens, plants) and for anything this list does not name.
pub fn art_for(name: &str, color: [u8; 3]) -> Art {
    // A slab is cut from its block and a fence is made of its plank: both wear that block's art.
    // A stair wears its material's art, as a slab does: `birch_plank_stair_south_top` is birch planks.
    // Wool is knitted in its own colour: the seams lean into the blue-purple shade, the fluff lifts toward cream.
    if blocks::WOOL_DEFS.iter().any(|d| d.name == name) {
        return wool(color);
    }
    if let Some(at) = name.find("_stair_") {
        return art_for(&name[..at], color);
    }
    if let Some(&(base, _, _)) = blocks::SLABS
        .iter()
        .chain(blocks::TERRAIN_SLABS.iter())
        .chain(blocks::TERRAIN2_SLABS.iter())
        .chain(blocks::POLISH_SLABS.iter())
        .find(|s| s.1 == name || s.2 == name)
    {
        return art_for(base, color);
    }
    if let Some(&(plank, _)) = blocks::FENCES
        .iter()
        .chain(blocks::WALLS.iter())
        .find(|f| f.1 == name)
    {
        return art_for(plank, color);
    }
    // A stair wears its material's art, as its slab and fence do: the name starts with the base's name.
    if let Some(base) = blocks::STAIR_BASES
        .iter()
        .find(|b| name.starts_with(&format!("{b}_stair_")))
    {
        return art_for(base, color);
    }
    // A log lying along an axis wears its upright log's art. The grain (which faces show the rings) is set in `table`.
    if let Some(&(base, _, _)) = blocks::AXIS_LOGS
        .iter()
        .chain(blocks::BALES.iter())
        .find(|l| l.1 == name || l.2 == name)
    {
        return art_for(base, color);
    }
    match name {
        // Turf: the top is the grass colour itself, the sides hang a fringe of it over soil.
        "grass" | "forest_grass" | "forest_light" | "pine_grass" | "pine_light" => {
            Art::faces(P::Turf, P::TurfSide, P::UnderSoil, color, SOIL, SOIL_PEBBLE)
        }
        "worn_grass" => {
            Art::faces(P::Turf, P::TurfSide, P::UnderSoil, color, SOIL, SOIL_PEBBLE).contrast(104)
        }
        "dirt" => Art::same(P::Soil, SOIL, [94, 66, 58], SOIL_PEBBLE),
        // The first terrain set: gravel-heavy steppe ground, rust-flecked needle litter, and three rocks.
        "coarse_dirt" => Art::same(P::Pebbles, [136, 104, 76], [104, 80, 64], [176, 146, 110]),
        "forest_floor" => Art::same(P::Soil, [84, 60, 48], [150, 92, 56], [56, 40, 40]),
        // Granite is reddish, andesite grey, slate bluish; diorite is white with dark grains.
        "granite" => Art::same(P::Granite, [170, 124, 116], [98, 66, 84], [224, 176, 156]).seed(12),
        "andesite" => Art::same(P::Rock, [120, 118, 124], [84, 84, 96], [150, 152, 158]),
        "slate" => Art::same(P::Slate, [98, 106, 124], [62, 64, 86], [138, 148, 170]).seed(45),
        "diorite" => Art::same(P::Grain, [200, 197, 204], [136, 132, 156], [240, 238, 246]),
        // Dressed stone: the polished rocks are smooth, with an outline, a lit bevel and a faint sheen; the bricks are
        // large bevelled blocks in running bond.
        "polished_andesite" => {
            Art::same(P::Polished, [134, 132, 140], [88, 86, 104], [172, 172, 182]).seed(21)
        }
        "polished_granite" => {
            Art::same(P::Polished, [186, 142, 132], [130, 92, 98], [224, 186, 172]).seed(22)
        }
        "polished_diorite" => Art::same(
            P::Polished,
            [210, 207, 212],
            [148, 144, 162],
            [246, 244, 248],
        )
        .seed(23),
        "stone_brick" => Art::same(
            P::BevelBrick,
            [138, 140, 152],
            [84, 86, 104],
            [180, 182, 196],
        )
        .seed(17),
        // Basalt: dark blue-grey columns; smooth basalt is dressed.
        "basalt" => Art::faces(
            P::Columns,
            P::Columns,
            P::Columns,
            [76, 76, 92],
            [46, 46, 64],
            [118, 118, 136],
        )
        .seed(31),
        "smooth_basalt" => Art::same(P::Polished, [88, 88, 106], [50, 50, 70], [134, 134, 156])
            .contrast(160)
            .seed(32),
        // Deepslate: charcoal with a blue-purple cast (never black), in strata; then dressed, tiled and bricked.
        "deepslate" => Art::same(P::Strata, [68, 70, 90], [42, 42, 62], [118, 116, 148]).seed(33),
        "smooth_deepslate" => Art::same(P::Polished, [80, 82, 104], [46, 46, 68], [128, 128, 156])
            .contrast(160)
            .seed(34),
        "deepslate_tiles" => {
            Art::same(P::TileSmall, [72, 74, 94], [42, 42, 62], [112, 114, 138]).seed(35)
        }
        "deepslate_bricks" => {
            Art::same(P::BevelBrick, [74, 76, 98], [42, 42, 62], [116, 118, 142]).seed(36)
        }
        // Tuff: grey-green, mottled, with pale streaks; dressed and bricked like the stones.
        "tuff" => Art::same(P::Tuff, [114, 116, 106], [82, 92, 94], [154, 156, 140]).seed(37),
        "polished_tuff" => Art::same(
            P::PolishedTuff,
            [124, 126, 116],
            [82, 90, 90],
            [170, 172, 154],
        )
        .seed(38),
        "tuff_bricks" => Art::same(
            P::BevelBrick,
            [118, 120, 110],
            [78, 88, 90],
            [164, 166, 150],
        )
        .seed(39),
        // Gravel bricks: small stones packed into brick shapes.
        "gravel_bricks" => Art::same(
            P::PebbleBrick,
            [142, 136, 134],
            [94, 90, 102],
            [170, 154, 138],
        )
        .seed(40),
        // Sandstone: pale patches with tan seams on the sides, smooth tops; then dressed, tiled and bricked.
        "smooth_sandstone" => Art::same(
            P::Polished,
            [224, 198, 146],
            [186, 154, 106],
            [246, 228, 178],
        )
        .seed(41),
        "sandstone_tiles" => {
            Art::same(P::Tile, [220, 192, 138], [182, 148, 100], [244, 224, 172]).seed(42)
        }
        "mossy_stone_brick" => {
            Art::same(P::MossyBrick, [138, 140, 152], [84, 86, 104], [96, 134, 72]).seed(17)
        }
        // Red sand and red sandstone: the same dressing in rust-orange.
        "red_sand" => Art::same(P::Dune, [200, 116, 72], [228, 154, 104], [156, 84, 58]).seed(46),
        "red_sandstone" => Art::faces(
            P::SandTop,
            P::Cobble,
            P::SandTop,
            [200, 114, 74],
            [158, 82, 56],
            [224, 146, 98],
        )
        .contrast(72)
        .seed(47),
        "smooth_red_sandstone" => {
            Art::same(P::Polished, [208, 124, 82], [160, 88, 60], [238, 170, 122]).seed(48)
        }
        "red_sandstone_tiles" => {
            Art::same(P::Tile, [202, 116, 76], [158, 82, 56], [230, 160, 112]).seed(49)
        }
        "red_sandstone_bricks" => Art::same(
            P::BevelBrick,
            [204, 118, 78],
            [156, 80, 56],
            [232, 162, 114],
        )
        .seed(50),
        "sandstone_bricks" => Art::same(
            P::BevelBrick,
            [222, 194, 140],
            [180, 146, 100],
            [246, 226, 174],
        )
        .seed(43),
        // Bone: ridged strands up the sides with pale gaps between, rings on the two ends like a cut shaft.
        "bone_block" => Art::faces(
            P::Rings,
            P::Straw,
            P::Rings,
            [228, 220, 198],
            [170, 158, 130],
            [196, 184, 156],
        ),
        "calcite" => Art::same(P::Veined, [226, 220, 206], [206, 198, 184], [196, 186, 174]),
        // Tilled dirt: the same soil, turned. Dry is lighter and drier; wet is darker, the same grain.
        "tilled_dirt" => Art::same(P::Soil, [122, 92, 66], [94, 70, 50], [146, 112, 82]).seed(5),
        "wet_tilled_dirt" | "damp_tilled_dirt" => {
            Art::same(P::Soil, [74, 50, 60], [58, 38, 50], [96, 68, 80]).seed(5)
        }
        // Rich soil: loam, darker and finer than tilled dirt, a purple cast in the shade.
        "rich_soil" => Art::same(P::Soil, [70, 48, 46], [54, 36, 44], [92, 66, 62]).seed(9),
        "path" => Art::same(P::Plaster, [150, 124, 100], [118, 96, 80], [176, 152, 126]).seed(3),
        "packed_earth" => {
            Art::same(P::Plaster, [128, 98, 76], [100, 76, 64], [150, 124, 100]).seed(7)
        }
        "peat" => Art::same(P::Fibre, [74, 56, 52], [112, 84, 64], [56, 44, 50]),
        "snow" => Art::same(P::Powder, [238, 242, 250], [206, 214, 240], [255, 250, 236]),

        // Rock.
        "stone" => Art::same(P::Rock, STONE, STONE_DARK, STONE_LIGHT),
        "dark_stone" => Art::same(P::Crag, [100, 98, 112], [58, 56, 76], [146, 138, 164]).seed(11),
        "cobble" => Art::same(P::Cobble, [152, 149, 152], MORTAR, STONE_LIGHT).contrast(88),
        "mossy_cobble" => Art::same(P::MossyCobble, [142, 142, 140], MORTAR, MOSS),
        // Moss: a soft mat of greens with darker hollows (the turf pattern on every face).
        "moss_block" => Art::same(P::Turf, [100, 136, 72], [76, 108, 58], [132, 164, 86]).seed(41),
        "chiselled_stone" => Art::faces(
            P::Framed,
            P::Framed,
            P::Rock,
            [172, 170, 170],
            [128, 125, 134],
            [198, 194, 192],
        ),
        "marble" => Art::same(P::Veined, [234, 232, 226], [184, 178, 188], [248, 246, 238]),
        "sandstone" => Art::faces(
            P::SandTop,
            P::Cobble,
            P::SandTop,
            [224, 198, 146],
            [194, 158, 106],
            [238, 214, 162],
        )
        .contrast(72)
        .seed(44),

        // Loose ground.
        "sand" => Art::same(P::Dune, [224, 198, 148], [242, 224, 178], [196, 168, 124]),
        "gravel" => Art::same(
            P::Pebbles,
            [140, 135, 132],
            [158, 146, 132],
            [112, 111, 122],
        ),
        "clay" => {
            Art::same(P::Layers, [154, 154, 164], [142, 141, 154], [172, 172, 178]).contrast(80)
        }

        // Wood. Logs: bark on the sides, rings on the cut ends.
        "trunk" => Art::faces(
            P::Rings,
            P::Bark,
            P::Rings,
            [96, 66, 52],
            [60, 42, 42],
            [184, 140, 92],
        ),
        "birch" => Art::faces(
            P::Rings,
            P::PaperBark,
            P::Rings,
            [238, 234, 222],
            [62, 54, 70],
            [218, 196, 152],
        ),
        "stripped_trunk" => Art::faces(
            P::Rings,
            P::Bark,
            P::Rings,
            [172, 124, 82],
            [140, 98, 66],
            [194, 150, 100],
        )
        .contrast(110),
        "plank" => Art::same(P::Boards, [178, 126, 74], [112, 74, 50], [152, 104, 62]),
        "dark_plank" => Art::same(P::Boards, [98, 64, 46], [62, 42, 40], [84, 54, 42]).seed(5),
        "birch_plank" => {
            Art::same(P::Boards, [222, 204, 166], [168, 146, 116], [204, 184, 146]).seed(9)
        }
        // The species woods: bark and rings for each log, boards in the wood's own colours for each plank.
        "spruce_log" => log([76, 58, 48], [46, 36, 36], [168, 134, 96]),
        "maple_log" => log([118, 70, 54], [76, 44, 42], [206, 128, 80]),
        "acacia_log" => log([128, 116, 106], [84, 74, 74], [208, 132, 84]),
        "willow_log" => log([98, 96, 70], [62, 62, 52], [196, 178, 120]),
        "palm_log" => log([140, 112, 80], [96, 74, 60], [226, 190, 122]),
        // Cherry: dark plum bark (shade leans blue-purple, never black), pale rose heartwood on the cut ends.
        "cherry_log" => log([122, 82, 100], [88, 60, 84], [226, 166, 158]),
        "spruce_plank" => {
            Art::same(P::Boards, [158, 124, 86], [104, 80, 58], [138, 106, 72]).seed(21)
        }
        "maple_plank" => {
            Art::same(P::Boards, [196, 114, 70], [132, 72, 50], [176, 98, 60]).seed(23)
        }
        "acacia_plank" => {
            Art::same(P::Boards, [202, 124, 78], [140, 80, 56], [184, 106, 66]).seed(27)
        }
        "willow_plank" => {
            Art::same(P::Boards, [190, 172, 116], [132, 118, 84], [172, 154, 100]).seed(29)
        }
        "cherry_plank" => {
            Art::same(P::Boards, [238, 172, 156], [178, 110, 106], [224, 152, 140]).seed(33)
        }
        "palm_plank" => {
            Art::same(P::Boards, [222, 184, 114], [160, 124, 84], [204, 166, 98]).seed(31)
        }
        "timber_frame" => Art::same(P::Framed, [226, 214, 194], [82, 58, 46], [240, 232, 214]),

        // Masonry and roofs.
        "brick" => Art::same(P::Brick, [162, 88, 66], [178, 162, 156], [130, 68, 56]),
        "dark_brick" => Art::same(P::Brick, [108, 70, 62], [70, 62, 76], [88, 56, 54]).seed(13),
        "whitewash" => Art::same(
            P::Plaster,
            [236, 230, 216],
            [214, 206, 196],
            [248, 244, 232],
        )
        .contrast(70),
        "tile" => Art::same(P::Tiles, [178, 90, 64], [104, 52, 50], [206, 120, 84]),
        // Bales (14 Dec 2026): packed straw down the sides, the cut ends on the axis faces, bound by two twines each
        // way. Hay is the wheat's gold with a red twine; barley is paler, a cooler straw, bound in dusk blue.
        "hay_bale" => Art::faces(
            P::BaleEnd,
            P::Bale,
            P::BaleEnd,
            [238, 196, 98],
            [168, 58, 48],
            [255, 230, 150],
        ),
        "barley_bale" => Art::faces(
            P::BaleEnd,
            P::Bale,
            P::BaleEnd,
            [226, 210, 150],
            [78, 88, 140],
            [246, 238, 200],
        )
        .seed(9),
        "thatch" => Art::same(P::Straw, [200, 156, 88], [138, 100, 58], [226, 188, 118]),

        // Ores: the rock of the stone family with the ore set in it.
        "coal_ore" => Art::same(P::Ore, STONE, [46, 40, 56], [88, 84, 104]),
        "iron_ore" => Art::same(P::Ore, STONE, [204, 146, 116], [240, 200, 170]).seed(1),
        "gold_ore" => Art::same(P::Ore, STONE, [236, 186, 64], [255, 236, 150])
            .seed(2)
            .glow(40),
        "lapis_ore" => Art::same(P::Ore, STONE, [58, 84, 196], [130, 160, 246]).seed(3),
        "redspark_ore" => Art::same(P::Ore, STONE, [214, 52, 64], [255, 136, 120])
            .seed(4)
            .glow(150),
        "diamond_ore" => Art::same(P::Ore, STONE, [96, 214, 214], [214, 255, 250])
            .seed(5)
            .glow(50),
        "emerald_ore" => Art::same(P::Ore, STONE, [48, 186, 108], [156, 244, 178])
            .seed(6)
            .glow(40),

        // Menu blocks.
        "chest" => Art::same(P::Framed, [176, 124, 72], [74, 62, 76], [204, 154, 96]),
        // The furnace (15 Dec 2026): the front (`furnace_face`) has the arched mouth, the other three sides are plain
        // stone with mortar. Out, the mouth shows dark embers; lit, the same pattern burns and gives light.
        "furnace" | "furnace_w" | "furnace_n" | "furnace_e" | "furnace_lit" | "furnace_lit_w"
        | "furnace_lit_n" | "furnace_lit_e" => {
            let lit = name.starts_with("furnace_lit");
            let quarter = match name.rsplit('_').next() {
                Some("w") => 1,
                Some("n") => 2,
                Some("e") => 3,
                _ => 0,
            };
            let fire = if lit { [255, 156, 58] } else { [92, 52, 54] };
            let art = Art::faces(
                P::FurnaceTop,
                P::Cobble,
                P::Rock,
                [124, 120, 128],
                [64, 58, 80],
                fire,
            )
            .front(crate::furnace_face::front_face(quarter));
            if lit {
                art.glow(190)
            } else {
                art
            }
        }

        // The cooking stations (15 Dec 2026): a cube with its mouth on the front, as the furnace has (`cooking`). The blast
        // furnace is dark iron over stone with a white-hot mouth, the smoker charred wood with a low red ember. The
        // cutting board is a model and takes no block art.
        n if crate::cooking::base_of(n).is_some_and(|b| b != "cutting_board") => {
            let quarter = match n.rsplit('_').next() {
                Some("w") => 1,
                Some("n") => 2,
                Some("e") => 3,
                _ => 0,
            };
            // Unlit: the fire colour is dark and the glow byte is 0. A lit state would swap in a bright fire and a glow.
            let art = if n.starts_with("blast_furnace") {
                Art::faces(
                    P::Framed,
                    P::BlastSide,
                    P::Cobble,
                    [72, 76, 98],
                    [150, 156, 176],
                    [118, 66, 62],
                )
            } else {
                Art::faces(
                    P::SmokerTop,
                    P::SmokerSide,
                    P::Cobble,
                    [150, 148, 162],
                    [126, 88, 58],
                    [126, 66, 54],
                )
            };
            art.front(crate::cooking::front_face(quarter))
        }

        // Ore and ingot storage (15 Dec 2026): the metals are stacked ingot bars (framed bar ends on top, bands down the
        // sides); the gems are faceted crystal; coal is dark ore. Each keeps its colour from `blocks::STORAGE`.
        "iron_bars_block" | "iron_block" | "gold_bars_block" | "gold_block" | "sunbrass_block"
        | "azure_steel_block" | "glow_steel_block" | "verdant_block" => Art::faces(
            P::Framed,
            P::Layers,
            P::Layers,
            color,
            dark(color),
            light(color),
        ),
        "rime_diamond_block" | "lapis_block" | "redspark_block" | "diamond_block"
        | "emerald_block" => Art::same(P::Crystal, color, dark(color), light(color)).glow(40),
        "coal_block" => Art::same(P::Ore, color, [48, 46, 58], [90, 90, 98]).seed(7),

        // Station blocks (12 Dec 2026). The crafting table is a plank top with a framed grid and board sides; the anvil
        // is dark iron with an ember-lit face; the enchanting table is rock under a glowing crystal top.
        "crafting_table" => Art::faces(
            P::Framed,
            P::Workbench,
            P::Boards,
            [176, 128, 78],
            [86, 60, 70],
            [214, 166, 104],
        ),
        "anvil" | "anvil_z" => Art::faces(
            P::Rock,
            P::Framed,
            P::Rock,
            [124, 128, 154],
            [66, 64, 92],
            [236, 164, 100],
        ),
        "enchanting_table" => Art::faces(
            P::Crystal,
            P::Framed,
            P::Rock,
            [104, 74, 142],
            [52, 40, 84],
            [236, 168, 220],
        )
        .glow(60),

        // Light.
        "glow_stone" => {
            Art::same(P::Crystal, [238, 164, 80], [176, 98, 54], [255, 214, 140]).glow(70)
        }
        "lantern" => Art::same(P::Framed, [244, 172, 86], [64, 56, 74], [255, 220, 150]).glow(80),

        // Everything else keeps its table colour, flat: leaves (the leaf pass draws their texels), water, glass,
        // flowers and the plant props.
        _ => Art::flat(color),
    }
}

/// The art for a block id. An id past the table is flat magenta, as in `blocks::color`.
pub fn art(id: BlockId) -> Art {
    blocks::def(id).map_or(Art::flat([255, 0, 255]), |d| art_for(d.name, d.color))
}

/// The packed art of every id, 0 to 255, for the block shader. Ids past the table are flat magenta.
pub fn table() -> Vec<[u32; 4]> {
    let mut t = vec![Art::flat([255, 0, 255]).pack(); terrane_core::block::ID_SPACE];
    for (i, slot) in t.iter_mut().enumerate().take(DEFS.len()) {
        *slot = art(i as BlockId).pack();
        // The grain bits (24 and 25 of the last word): which way a log lies, for the shader's ring faces.
        slot[3] |= u32::from(terrane_core::block::grain_code(i as BlockId)) << 24;
    }
    t
}

/// The block's face colour for icons, drops and anything else drawn flat: the art's base colour.
pub fn base(id: BlockId) -> [u8; 3] {
    art(id).base
}

/// The blocks shown in the block-art gallery capture, in order. Every cube block that has art of its own.
pub const GALLERY: &[&str] = &[
    "grass",
    "dirt",
    "stone",
    "cobble",
    "mossy_cobble",
    "dark_stone",
    "sand",
    "gravel",
    "clay",
    "snow",
    "trunk",
    "birch",
    "stripped_trunk",
    "plank",
    "dark_plank",
    "birch_plank",
    "spruce_log",
    "maple_log",
    "acacia_log",
    "willow_log",
    "palm_log",
    "cherry_log",
    "spruce_plank",
    "maple_plank",
    "acacia_plank",
    "willow_plank",
    "palm_plank",
    "cherry_plank",
    "moss_block",
    "coal_ore",
    "iron_ore",
    "gold_ore",
    "glow_stone",
    "lapis_ore",
    "redspark_ore",
    "diamond_ore",
    "emerald_ore",
    "chest",
    "furnace",
    "furnace_lit",
    "crafting_table",
    "anvil",
    "enchanting_table",
    "brick",
    "dark_brick",
    "tile",
    "thatch",
    "sandstone",
    "chiselled_stone",
    "marble",
    "whitewash",
    "timber_frame",
    "path",
    "packed_earth",
    "peat",
    "lantern",
    "forest_grass",
    "pine_grass",
    "coarse_dirt",
    "forest_floor",
    "granite",
    "andesite",
    "slate",
    "diorite",
    "calcite",
    "polished_andesite",
    "polished_granite",
    "polished_diorite",
    "stone_brick",
    "basalt",
    "smooth_basalt",
    "deepslate",
    "smooth_deepslate",
    "deepslate_tiles",
    "deepslate_bricks",
    "tuff",
    "polished_tuff",
    "tuff_bricks",
    "gravel_bricks",
    "smooth_sandstone",
    "sandstone_tiles",
    "sandstone_bricks",
    "mossy_stone_brick",
    "red_sandstone",
    "smooth_red_sandstone",
    "red_sandstone_tiles",
    "red_sandstone_bricks",
    "red_sand",
    "bone_block",
    "hay_bale",
    "barley_bale",
];

/// Where the gallery stands: its north-west corner, high over open ground so nothing hides it.
pub const GALLERY_AT: [i32; 3] = [300, 180, 300];
/// Patches per gallery row, and the gap between rows (in blocks).
pub const GALLERY_ROW: usize = 4;
const ROW_STEP: i32 = 12;
const COL_STEP: i32 = 5;

/// The blocks of the gallery: each block in `GALLERY` as a 4 by 4 patch two blocks tall, with one corner stepped down
/// so a shot shows the top, two sides and an inner corner. Rows of `GALLERY_ROW` patches run along x.
pub fn gallery_cells() -> Vec<([i32; 3], BlockId)> {
    let mut out = Vec::new();
    for (i, name) in GALLERY.iter().enumerate() {
        let Some(id) = blocks::REGISTRY.id_of(name) else {
            continue;
        };
        let (row, col) = ((i / GALLERY_ROW) as i32, (i % GALLERY_ROW) as i32);
        let [x0, y0, z0] = GALLERY_AT;
        let (x0, z0) = (x0 + col * COL_STEP, z0 + row * ROW_STEP);
        for dx in 0..4 {
            for dz in 0..4 {
                let stepped = dx >= 2 && dz >= 2;
                for dy in 0..if stepped { 1 } else { 2 } {
                    out.push(([x0 + dx, y0 + dy, z0 + dz], id));
                }
            }
        }
    }
    out
}

/// Where the terrain lab stands (`TERRANE_TERRAIN_LAB`): a stone platform far from spawn, in a world that never saves.
pub const TERRAIN_LAB_AT: [i32; 3] = [1100, 180, 1100];

/// The terrain lab: the five terrain blocks in a row (cubes), their bottom slabs one row over and their top slabs
/// a row beyond, all on one platform so the shot shows each form and its colour side by side.
pub fn terrain_lab_cells() -> Vec<([i32; 3], BlockId)> {
    let [x0, y0, z0] = TERRAIN_LAB_AT;
    let at = |x: i32, y: i32, z: i32| [x0 + x, y0 + y, z0 + z];
    let stone = blocks::REGISTRY.id_of("stone").unwrap_or(0);
    let mut out = Vec::new();
    for x in 0..=22 {
        for z in -1..=11 {
            out.push((at(x, -1, z), stone));
        }
    }
    for (i, &(base, bottom, top)) in blocks::TERRAIN_SLABS
        .iter()
        .chain(blocks::TERRAIN2_SLABS.iter())
        .chain(blocks::POLISH_SLABS.iter())
        .enumerate()
    {
        let x = 1 + i as i32 * 3;
        if let Some(id) = blocks::REGISTRY.id_of(base) {
            out.push((at(x, 0, 1), id));
        }
        if let Some(id) = blocks::REGISTRY.id_of(bottom) {
            out.push((at(x, 0, 4), id));
        }
        if let Some(id) = blocks::REGISTRY.id_of(top) {
            out.push((at(x, 0, 7), id));
        }
    }
    // The stairs of the five stair materials (granite to calcite), a south-facing bottom stair each, one row back.
    for (i, base) in ["granite", "andesite", "slate", "diorite", "calcite"]
        .iter()
        .enumerate()
    {
        if let Some(id) = blocks::REGISTRY.id_of(&format!("{base}_stair_south")) {
            out.push((at(1 + i as i32 * 3, 0, 10), id));
        }
    }
    out
}

/// Camera poses for the terrain lab: eye, yaw and pitch, as the carpentry lab's are.
pub fn terrain_lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = TERRAIN_LAB_AT;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    vec![
        look("terrain_lab_front", [11.0, 4.5, -7.0], [11.0, 0.5, 4.0]),
        look("terrain_lab_close", [4.0, 1.9, -2.5], [6.0, 0.5, 3.0]),
    ]
}

/// Where the stone lab stands (`TERRANE_STONE_LAB`): a platform with every stone, sand and sandstone block, its slab, its
/// stair and a four-block wall run, in rows of six, so the dressings, the stairs and the walls can be looked at together.
pub const STONE_LAB_AT: [i32; 3] = [1500, 180, 1500];
const STONE_LAB_ROW: usize = 6;
const STONE_LAB_XSTEP: i32 = 6;
const STONE_LAB_ZSTEP: i32 = 8;
const STONE_LAB: &[&str] = &[
    "stone",
    "stone_brick",
    "mossy_stone_brick",
    "cobble",
    "mossy_cobble",
    "dark_stone",
    "slate",
    "granite",
    "polished_granite",
    "andesite",
    "polished_andesite",
    "diorite",
    "polished_diorite",
    "basalt",
    "smooth_basalt",
    "deepslate",
    "smooth_deepslate",
    "deepslate_tiles",
    "deepslate_bricks",
    "tuff",
    "polished_tuff",
    "tuff_bricks",
    "gravel",
    "gravel_bricks",
    "sand",
    "sandstone",
    "smooth_sandstone",
    "sandstone_tiles",
    "sandstone_bricks",
    "red_sand",
    "red_sandstone",
    "smooth_red_sandstone",
    "red_sandstone_tiles",
    "red_sandstone_bricks",
];

/// The cells of the stone lab: a platform, then per block a cube, a bottom slab, a south-facing stair and (where the
/// block has one) a wall run four long, one row back.
pub fn stone_lab_cells() -> Vec<([i32; 3], BlockId)> {
    let [bx, by, bz] = STONE_LAB_AT;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out = Vec::new();
    let base = blocks::REGISTRY.id_of("stone").unwrap_or(0);
    let rows = STONE_LAB.len().div_ceil(STONE_LAB_ROW) as i32;
    // The platform runs well past the stones on every side, and 12 blocks in front of the first row, where the
    // capture cameras stand: a camera off the edge shows the platform's side and the landscape below it.
    for x in -12..STONE_LAB_ROW as i32 * STONE_LAB_XSTEP + 12 {
        for z in -14..rows * STONE_LAB_ZSTEP + 8 {
            out.push((at(x, -1, z), base));
        }
    }
    for (i, name) in STONE_LAB.iter().enumerate() {
        let x = (i % STONE_LAB_ROW) as i32 * STONE_LAB_XSTEP;
        let z = (i / STONE_LAB_ROW) as i32 * STONE_LAB_ZSTEP;
        let mut put = |n: String, dx: i32, dz: i32| {
            if let Some(id) = blocks::REGISTRY.id_of(&n) {
                out.push((at(x + dx, 0, z + dz), id));
            }
        };
        put(name.to_string(), 0, 0);
        put(format!("{name}_slab"), 1, 0);
        put(format!("{name}_stair_south"), 2, 0);
        for k in 0..4 {
            put(format!("{name}_wall"), k, 3);
        }
    }
    out
}

/// Camera poses for the stone lab: the whole field from the south, and one close pass per row of blocks.
pub fn stone_lab_views() -> Vec<(String, [f32; 3], f32, f32)> {
    let [bx, by, bz] = STONE_LAB_AT;
    let look = |name: String, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    let rows = STONE_LAB.len().div_ceil(STONE_LAB_ROW);
    let mut v = Vec::new();
    for r in 0..rows {
        let z = (r as i32 * STONE_LAB_ZSTEP) as f32;
        v.push(look(
            format!("stone_lab_row{r}"),
            [18.0, 5.0, z - 6.0],
            [18.0, 0.0, z + 3.0],
        ));
    }
    v
}

/// Camera for gallery row `row`: eye, yaw and pitch, looking north (-z) and down at the row.
pub fn gallery_view(row: usize) -> ([f32; 3], f32, f32) {
    let [x0, y0, z0] = GALLERY_AT;
    let width = (GALLERY_ROW as i32 * COL_STEP - 1) as f32;
    (
        [
            x0 as f32 + width / 2.0,
            y0 as f32 + 8.0,
            (z0 + row as i32 * ROW_STEP) as f32 + 11.0,
        ],
        -std::f32::consts::FRAC_PI_2,
        -0.62,
    )
}

/// How many rows the gallery has.
pub fn gallery_rows() -> usize {
    GALLERY.len().div_ceil(GALLERY_ROW)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_gallery_block_exists_and_has_art() {
        for name in GALLERY {
            let id = blocks::REGISTRY
                .id_of(name)
                .unwrap_or_else(|| panic!("{name}"));
            assert_ne!(art(id).top, P::Flat, "{name} has no pattern");
        }
    }

    #[test]
    fn grass_keeps_its_biome_colour() {
        // Leaves and ground grass share one colour per biome: the art must not change the grass colour.
        for name in ["grass", "forest_grass", "pine_grass", "forest_light"] {
            let id = blocks::REGISTRY.id_of(name).unwrap();
            assert_eq!(art(id).base, blocks::DEFS[id as usize].color, "{name}");
        }
    }

    #[test]
    fn the_tinted_art_slot_is_grass() {
        // The shader draws biome-blended ground with the art of id 1 (shader.wgsl TINT_ART).
        assert_eq!(DEFS[1].name, "grass");
    }

    #[test]
    fn shade_tones_lean_blue_purple() {
        // Shade is blue-purple, never black: the dark tones of the stone family have more blue than red or green.
        for c in [STONE, STONE_DARK, MORTAR] {
            assert!(c[2] > c[0] && c[2] > c[1], "{c:?}");
        }
    }

    #[test]
    fn no_block_colour_is_near_black() {
        // Same floor as the item swatches (item_forge.rs): a colour's channels must sum to more than 90. Shade is
        // blue-purple, never black, so a block tone darker than this is an outlier to lift, not a style.
        for (i, d) in DEFS.iter().enumerate() {
            let a = art(i as BlockId);
            // Flat blocks keep their table colour (air, water, glass, plants): that is not block art to tune here.
            if a.top == P::Flat && a.side == P::Flat && a.bottom == P::Flat {
                continue;
            }
            for c in [a.base, a.accent, a.accent2] {
                let sum: u32 = c.iter().map(|&v| v as u32).sum();
                assert!(sum > 90, "{} has a near-black colour {c:?}", d.name);
            }
        }
    }

    #[test]
    fn table_is_magenta_past_the_blocks() {
        let t = table();
        assert_eq!(t[t.len() - 1][0] & 0xff_ffff, 0xff_00ff);
        assert_eq!(t[0][3] & 0xff, 128);
    }
}
