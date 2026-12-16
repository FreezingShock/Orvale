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
use std::path::{Path, PathBuf};
use terrane_core::block::BlockId;
use terrane_core::chunk::{idx, Chunk};
use terrane_core::zone::Zone;
use terrane_core::{ChunkPos, CS};

/// The structures `/admin structure` knows, by name.
pub const NAMES: &[&str] = &["character_select"];

/// The file that holds a structure's saved version, under the saves folder.
pub fn path(root: &Path, name: &str) -> PathBuf {
    root.join("structures").join(format!("{name}.txt"))
}

/// Turn the blocks of a box of chunks into the file text. `chunk_at` gives the chunk at a chunk position.
pub fn encode(
    name: &str,
    min: [i32; 3],
    dims: [i32; 3],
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
pub fn decode(text: &str, min: [i32; 3], dims: [i32; 3]) -> Result<Loaded, String> {
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some("orvale-structure 1") {
        return Err("not an orvale-structure 1 file".into());
    }
    let (mut origin, mut size) = (None, None);
    let mut palette: Vec<Option<BlockId>> = vec![Some(0)];
    let mut unknown = Vec::new();
    let mut zone = Zone::new(min, dims);
    let mut blocks = 0;
    for (n, line) in lines.enumerate() {
        let at = n + 2;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, rest) = line.split_once(' ').unwrap_or((line, ""));
        match key {
            "name" => {}
            "origin" => origin = Some(nums::<3>(rest).map_err(|e| format!("line {at}: {e}"))?),
            "size" => size = Some(nums::<3>(rest).map_err(|e| format!("line {at}: {e}"))?),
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
                        for k in 0..count {
                            zone.set(o[0] + x + k, o[1] + y, o[2] + z, id);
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
        let text = encode("t", min, dims, &mut |c| {
            z.chunk(chunk_pos(c)).unwrap_or_else(|| Chunk::uniform(0))
        });
        let back = decode(&text, min, dims).unwrap();
        assert_eq!(back.blocks, 21);
        assert!(back.unknown.is_empty());
        for x in -320..-300 {
            assert_eq!(back.zone.get(x, 3, -315), stone);
        }
        assert_eq!(back.zone.get(-290, 31, -290), stone);
        assert_eq!(back.zone.get(-310, 4, -315), 0);
    }

    #[test]
    fn bad_files_are_refused_not_half_loaded() {
        assert!(decode("hello", [0; 3], [1; 3]).is_err());
        let ok = "orvale-structure 1\norigin 0 0 0\nsize 32 32 32\nrow 0 0 0*31\n";
        assert!(decode(ok, [0; 3], [1; 3]).is_err());
    }
}
