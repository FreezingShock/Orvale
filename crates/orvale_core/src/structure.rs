//! Named hand-built structures that an admin can fly into, change with the normal block tools, and save as a text
//! file. The game loads that file in place of the structure built in code. The first structure is the character hall
//! (`character_hall.rs`); the file format and the `/admin structure` command are the same for any later one.
//!
//! The file is plain text so it can be read, diffed and handed back for precise changes:
//!
//! ```text
//! orvale-structure 1
//! name character_select
//! origin -24992 0 -24992
//! size 288 320 288
//! p 1 stone_brick
//! row 8 40 1*12 0*3 1
//! ```
//!
//! `origin` is the lowest block of the saved box and `size` its extent. Each `p` line names a block, `0` is always
//! air. Each `row` line holds one run of x for a given height `y` and depth `z` (both counted from the origin), as
//! `index` or `index*count` tokens that together cover the whole size in x. Rows that are all air are left out.

use crate::blocks::REGISTRY;
use crate::{banner_designs, containers, signs_text};
use std::path::{Path, PathBuf};
use terrane_core::block::BlockId;
use terrane_core::chunk::{idx, Chunk};
use terrane_core::zone::Zone;
use terrane_core::{ChunkPos, CS};

/// The structures `/admin structure` knows, by name.
pub const NAMES: &[&str] = &["character_select"];

/// The one file that holds a structure's saved version, under the saves folder: its blocks and the block data
/// beside them. It is what an admin sends back to be made the built-in structure, and what the game loads in its place.
pub fn path(root: &Path, name: &str) -> PathBuf {
    root.join("exports").join(format!("{name}.orv"))
}

/// Where the first version of the export lived (`.orvale-structure.txt`). Such a file is still read.
pub fn legacy_path(root: &Path, name: &str) -> PathBuf {
    root.join("exports")
        .join(format!("{name}.orvale-structure.txt"))
}

/// The saved file to read: the `.orv` one, else an old `.orvale-structure.txt`, else none.
pub fn find(root: &Path, name: &str) -> Option<PathBuf> {
    [path(root, name), legacy_path(root, name)]
        .into_iter()
        .find(|f| f.is_file())
}

/// Turn the blocks of a box of chunks into the file text. `chunk_at` gives the chunk at a chunk position.
pub fn encode(
    name: &str,
    min: [i32; 3],
    dims: [i32; 3],
    anchor: [i32; 3],
    chunk_at: &mut dyn FnMut([i32; 3]) -> Chunk,
) -> String {
    let c = CS as i32;
    let size = dims.map(|d| d * c);
    let origin = min.map(|m| m * c);
    // Fetch every chunk once.
    let mut chunks: Vec<Chunk> = Vec::with_capacity((dims[0] * dims[1] * dims[2]) as usize);
    for cy in 0..dims[1] {
        for cz in 0..dims[2] {
            for cx in 0..dims[0] {
                chunks.push(chunk_at([min[0] + cx, min[1] + cy, min[2] + cz]));
            }
        }
    }
    let at = |cx: i32, cy: i32, cz: i32| (cx + dims[0] * (cz + dims[2] * cy)) as usize;
    let mut palette: Vec<BlockId> = vec![0];
    let mut rows = String::new();
    for y in 0..size[1] {
        for z in 0..size[2] {
            let (cy, ly) = (y / c, (y % c) as usize);
            let (cz, lz) = (z / c, (z % c) as usize);
            let mut runs: Vec<(usize, u32)> = Vec::new();
            for x in 0..size[0] {
                let ch = &chunks[at(x / c, cy, cz)];
                let b = ch.get(idx((x % c) as usize, ly, lz));
                let p = match palette.iter().position(|&q| q == b) {
                    Some(p) => p,
                    None => {
                        palette.push(b);
                        palette.len() - 1
                    }
                };
                match runs.last_mut() {
                    Some((q, n)) if *q == p => *n += 1,
                    _ => runs.push((p, 1)),
                }
            }
            if runs.len() == 1 && runs[0].0 == 0 {
                continue;
            }
            rows.push_str(&format!("row {y} {z}"));
            for (p, n) in runs {
                if n == 1 {
                    rows.push_str(&format!(" {p}"));
                } else {
                    rows.push_str(&format!(" {p}*{n}"));
                }
            }
            rows.push('\n');
        }
    }
    let mut out = String::from("orvale-structure 1\n");
    out.push_str(&format!("name {name}\n"));
    out.push_str(&format!(
        "origin {} {} {}\n",
        origin[0], origin[1], origin[2]
    ));
    // Where the structure's own corner stood when this was written. A file loads by moving this point to where the
    // structure stands now, so it survives the structure being moved (the hall moved twice on 16 Dec).
    out.push_str(&format!(
        "anchor {} {} {}\n",
        anchor[0], anchor[1], anchor[2]
    ));
    out.push_str(&format!("size {} {} {}\n", size[0], size[1], size[2]));
    for (i, b) in palette.iter().enumerate().skip(1) {
        let n = REGISTRY.get(*b).map_or("air", |d| d.name);
        out.push_str(&format!("p {i} {n}\n"));
    }
    out.push_str(&rows);
    out
}

/// What reading a structure file gave.
pub struct Loaded {
    pub zone: Zone,
    pub blocks: usize,
    /// Block names the table no longer has; those cells are left as air.
    pub unknown: Vec<String>,
}

fn nums<const N: usize>(rest: &str) -> Result<[i32; N], String> {
    let v: Vec<i32> = rest
        .split_whitespace()
        .map(|t| t.parse::<i32>().map_err(|_| format!("not a number: {t}")))
        .collect::<Result<_, _>>()?;
    v.try_into()
        .map_err(|_| format!("want {N} numbers in: {rest}"))
}

/// Read the file text into a zone covering `min` and `dims` (chunks). Blocks outside that box are dropped.
pub fn decode(
    text: &str,
    min: [i32; 3],
    dims: [i32; 3],
    anchor: [i32; 3],
) -> Result<Loaded, String> {
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some("orvale-structure 1") {
        return Err("not an orvale-structure 1 file".into());
    }
    let (mut origin, mut size) = (None, None);
    let mut palette: Vec<Option<BlockId>> = vec![Some(0)];
    let mut unknown = Vec::new();
    let mut zone = Zone::new(min, dims);
    // The file's blocks are counted from its own origin and move by how far the structure's anchor has moved since the
    // file was written, so a file exported when the structure stood somewhere else still loads in place. A file
    // without an anchor line (the first ones) was written with the anchor at its origin.
    let mut file_anchor: Option<[i32; 3]> = None;
    let mut blocks = 0;
    let mut n = 0;
    while let Some(line) = lines.next() {
        n += 1;
        let at = n + 1;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, rest) = line.split_once(' ').unwrap_or((line, ""));
        match key {
            "name" => {}
            "origin" => origin = Some(nums::<3>(rest).map_err(|e| format!("line {at}: {e}"))?),
            "size" => size = Some(nums::<3>(rest).map_err(|e| format!("line {at}: {e}"))?),
            "anchor" => file_anchor = Some(nums::<3>(rest).map_err(|e| format!("line {at}: {e}"))?),
            "p" => {
                let (i, name) = rest
                    .split_once(' ')
                    .ok_or_else(|| format!("line {at}: p needs an index and a name"))?;
                let i: usize = i.parse().map_err(|_| format!("line {at}: bad index {i}"))?;
                let id = REGISTRY.id_of(name.trim());
                if id.is_none() {
                    unknown.push(name.trim().to_string());
                }
                if palette.len() <= i {
                    palette.resize(i + 1, None);
                }
                palette[i] = id;
            }
            "row" => {
                let (Some(o), Some(s)) = (origin, size) else {
                    return Err(format!("line {at}: row before origin and size"));
                };
                let mut it = rest.split_whitespace();
                let mut num = |what: &str| -> Result<i32, String> {
                    it.next()
                        .and_then(|t| t.parse().ok())
                        .ok_or_else(|| format!("line {at}: missing {what}"))
                };
                let (y, z) = (num("y")?, num("z")?);
                if y < 0 || y >= s[1] || z < 0 || z >= s[2] {
                    return Err(format!("line {at}: row {y} {z} is outside the size"));
                }
                let mut x = 0;
                for tok in it {
                    let (p, count) = match tok.split_once('*') {
                        Some((p, c)) => (p, c.parse::<i32>().ok()),
                        None => (tok, Some(1)),
                    };
                    let (Ok(p), Some(count)) = (p.parse::<usize>(), count) else {
                        return Err(format!("line {at}: bad run {tok}"));
                    };
                    let id = palette.get(p).copied().flatten();
                    if p != 0 && palette.get(p).is_none() {
                        return Err(format!("line {at}: palette index {p} is not defined"));
                    }
                    if let Some(id) = id.filter(|&b| b != 0) {
                        let fa = file_anchor.unwrap_or(o);
                        let at = [
                            o[0] + anchor[0] - fa[0],
                            o[1] + anchor[1] - fa[1],
                            o[2] + anchor[2] - fa[2],
                        ];
                        for k in 0..count {
                            zone.set(at[0] + x + k, at[1] + y, at[2] + z, id);
                        }
                        blocks += count as usize;
                    }
                    x += count;
                }
                if x != s[0] {
                    return Err(format!(
                        "line {at}: row covers {x} cells, size says {}",
                        s[0]
                    ));
                }
            }
            // A block-data section runs to its `end` line; `read_extras` reads it.
            "section" => {
                for l in lines.by_ref() {
                    if l.trim() == "end" {
                        break;
                    }
                }
            }
            other => return Err(format!("line {at}: unknown line {other}")),
        }
    }
    if origin.is_none() || size.is_none() {
        return Err("no origin or size line".into());
    }
    unknown.sort();
    unknown.dedup();
    Ok(Loaded {
        zone,
        blocks,
        unknown,
    })
}

/// A structure's box in blocks: the corner with the lowest x, y and z, and the size.
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub origin: [i32; 3],
    pub size: [i32; 3],
}

impl Bounds {
    pub fn of_chunks(min: [i32; 3], dims: [i32; 3]) -> Self {
        Self {
            origin: min.map(|m| m * CS as i32),
            size: dims.map(|d| d * CS as i32),
        }
    }

    pub fn contains(&self, p: [i32; 3]) -> bool {
        (0..3).all(|a| p[a] >= self.origin[a] && p[a] < self.origin[a] + self.size[a])
    }
}

/// The block data that lives outside the block ids: sign text, banner paintings and what chests and furnaces hold.
/// The file carries each as a `section <kind>` block of the same text a world's own file holds, with the cells counted
/// in the world, closed by that format's `end` line.
#[derive(Default)]
pub struct Extras {
    pub signs: signs_text::SignTexts,
    pub banners: banner_designs::Designs,
    pub containers: containers::Containers,
}

/// The sections for the file, from the part of the world's block data that lies inside `b`, and a line saying what
/// they hold.
pub fn encode_extras(
    b: Bounds,
    signs: &signs_text::SignTexts,
    banners: &banner_designs::Designs,
    containers: &containers::Containers,
) -> (String, String) {
    let signs: signs_text::SignTexts = signs
        .iter()
        .filter(|(p, _)| b.contains(**p))
        .map(|(p, t)| (*p, t.clone()))
        .collect();
    let banners: banner_designs::Designs = banners
        .iter()
        .filter(|(p, _)| b.contains(**p))
        .map(|(p, d)| (*p, d.clone()))
        .collect();
    let containers: containers::Containers = containers
        .iter()
        .filter(|(p, _)| b.contains(**p))
        .map(|(p, c)| (*p, c.clone()))
        .collect();
    let text = format!(
        "section signs\n{}section banners\n{}section containers\n{}",
        signs_text::encode(&signs),
        banner_designs::encode(&banners),
        containers::store::encode(&containers)
    );
    let what = format!(
        "{} signs, {} banners, {} chests and furnaces",
        signs.len(),
        banners.len(),
        containers.len()
    );
    (text, what)
}

/// Reads the sections of a structure file. A section that cannot be read is named in the error list and left empty.
pub fn read_extras(text: &str, anchor: [i32; 3]) -> (Extras, Vec<String>) {
    let mut out = Extras::default();
    let mut bad = Vec::new();
    // Cells in the sections are world cells as of the export; they move with the blocks (see `decode`).
    let find = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key))
            .and_then(|r| nums::<3>(r).ok())
    };
    let origin = find("origin ");
    let from = find("anchor ").or(origin);
    let shift = from.map_or([0; 3], |f| {
        [anchor[0] - f[0], anchor[1] - f[1], anchor[2] - f[2]]
    });
    let mv = |p: [i32; 3]| [p[0] + shift[0], p[1] + shift[1], p[2] + shift[2]];
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let Some(kind) = line.strip_prefix("section ") else {
            continue;
        };
        let mut body = String::new();
        for l in lines.by_ref() {
            body.push_str(l);
            body.push('\n');
            if l.trim() == "end" {
                break;
            }
        }
        let r = match kind.trim() {
            "signs" => signs_text::decode(&body).map(|v| out.signs = v),
            "banners" => banner_designs::decode(&body).map(|v| out.banners = v),
            "containers" => containers::store::decode(&body).map(|v| out.containers = v),
            other => Err(format!("unknown section {other}")),
        };
        if let Err(e) = r {
            bad.push(format!("{kind}: {e}"));
        }
    }
    out.signs = std::mem::take(&mut out.signs)
        .into_iter()
        .map(|(p, v)| (mv(p), v))
        .collect();
    out.banners = std::mem::take(&mut out.banners)
        .into_iter()
        .map(|(p, v)| (mv(p), v))
        .collect();
    out.containers = std::mem::take(&mut out.containers)
        .into_iter()
        .map(|(p, v)| (mv(p), v))
        .collect();
    (out, bad)
}

/// Puts a structure file's block data into a world's: whatever the world holds inside `b` is dropped first, so the
/// structure is the same in every world. No file changes nothing at all; an unreadable section is said on stderr
/// and its kind is left as the world had it.
pub fn merge_extras(
    root: &Path,
    name: &str,
    b: Bounds,
    anchor: [i32; 3],
    signs: &mut signs_text::SignTexts,
    banners: &mut banner_designs::Designs,
    containers: &mut containers::Containers,
) {
    let Some(file) = find(root, name) else {
        return;
    };
    let Ok(text) = std::fs::read_to_string(file) else {
        return;
    };
    let (found, bad) = read_extras(&text, anchor);
    for e in &bad {
        eprintln!("structure {name}: {e}");
    }
    let ok = |kind: &str| !bad.iter().any(|e| e.starts_with(kind));
    if ok("signs") {
        signs.retain(|p, _| !b.contains(*p));
        signs.extend(found.signs);
    }
    if ok("banners") {
        banners.retain(|p, _| !b.contains(*p));
        banners.extend(found.banners);
    }
    if ok("containers") {
        containers.retain(|p, _| !b.contains(*p));
        containers.extend(found.containers);
    }
}

/// Chunk positions of a box, for a caller that reads them from a world.
pub fn chunk_pos(c: [i32; 3]) -> ChunkPos {
    ChunkPos::new(0, c[0], c[1], c[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zone_survives_a_round_trip_through_the_file() {
        let (min, dims) = ([-10, 0, -10], [2, 1, 2]);
        let stone = REGISTRY.id_of("stone_brick").unwrap();
        let mut z = Zone::new(min, dims);
        for x in -320..-300 {
            z.set(x, 3, -315, stone);
        }
        z.set(-290, 31, -290, stone);
        let text = encode("t", min, dims, [0; 3], &mut |c| {
            z.chunk(chunk_pos(c)).unwrap_or_else(|| Chunk::uniform(0))
        });
        let back = decode(&text, min, dims, [0; 3]).unwrap();
        assert_eq!(back.blocks, 21);
        assert!(back.unknown.is_empty());
        for x in -320..-300 {
            assert_eq!(back.zone.get(x, 3, -315), stone);
        }
        assert_eq!(back.zone.get(-290, 31, -290), stone);
        assert_eq!(back.zone.get(-310, 4, -315), 0);
    }

    #[test]
    fn block_data_inside_the_box_is_saved_and_replaces_a_worlds_own() {
        let dir = std::env::temp_dir().join(format!("structure_extras_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("exports")).unwrap();
        let b = Bounds::of_chunks([-10, 0, -10], [2, 1, 2]);
        let mut signs = signs_text::SignTexts::new();
        let mut text = signs_text::SignText::default();
        text.lines[0] = "Forge".into();
        text.block = "oak_sign".into();
        signs.insert([-315, 5, -315], text.clone());
        signs.insert([100, 5, 100], text.clone());
        let mut banners = banner_designs::Designs::new();
        let mut chests = containers::Containers::new();
        let (extra, msg) = encode_extras(b, &signs, &banners, &chests);
        assert!(msg.starts_with("1 signs"), "{msg}");
        // The sections ride in the structure file after the blocks, which skips them.
        let file = format!(
            "orvale-structure 1\norigin {} {} {}\nsize 32 32 32\n{extra}",
            b.origin[0], b.origin[1], b.origin[2]
        );
        assert!(decode(&file, [0; 3], [1; 3], [0; 3]).is_ok());
        std::fs::write(path(&dir, "t"), file).unwrap();
        // A world with its own sign in the box and one outside: the box takes the structure's.
        let mut world = signs_text::SignTexts::new();
        let mut other = text.clone();
        other.lines[0] = "World".into();
        world.insert([-315, 5, -315], other.clone());
        world.insert([-300, 5, -300], other);
        world.insert([100, 5, 100], text);
        merge_extras(
            &dir,
            "t",
            b,
            b.origin,
            &mut world,
            &mut banners,
            &mut chests,
        );
        assert_eq!(world[&[-315, 5, -315]].lines[0], "Forge");
        assert!(!world.contains_key(&[-300, 5, -300]));
        assert!(world.contains_key(&[100, 5, 100]));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn bad_files_are_refused_not_half_loaded() {
        assert!(decode("hello", [0; 3], [1; 3], [0; 3]).is_err());
        let ok = "orvale-structure 1\norigin 0 0 0\nsize 32 32 32\nrow 0 0 0*31\n";
        assert!(decode(ok, [0; 3], [1; 3], [0; 3]).is_err());
    }
}
