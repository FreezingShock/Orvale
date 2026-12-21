//! What is painted on banners: one glyph and its ink per banner, kept in `saves/seed_<n>/banners.dat` next to
//! `signs.dat`. The cloth's own colour is the block (`banners`), so a recolour is a block change, not a design change.
//!
//! Its own file, so the player save format does not change. Text, one banner per line, in position order (the lower
//! cell of the banner):
//!
//! ```text
//! ORVALE-BANNERS 1
//! banner 12 64 -3 5 E05A gold
//! end
//! ```
//!
//! A banner with no glyph is not kept. Reading is strict: a bad line is an error, and the caller keeps the damaged file.
//!
//! The number after the cell is the banner's state (`banners::Banner::index`: standing or on a wall, and its facing),
//! so the app can paint the glyph the way the cloth faces without asking the world.
//!
//! A design also rides on an item: creative pick-block (ctrl + middle click) keys the stack `red_banner@E05A.gold`, so
//! it stacks only with the same design, shows the design in its tooltip, and paints it again when placed
//! (`item_key`, `split_key`).
use crate::save::store::write_atomic;
use std::{collections::BTreeMap, fs, io, path::Path};

/// A block cell (the banner's lower cell).
pub type Pos = [i32; 3];

/// The inks a glyph can be painted in: the sixteen wool colours, then two metals.
pub const INKS: [(&str, &str, [u8; 3]); 18] = [
    ("white", "White", [244, 238, 226]),
    ("light_gray", "Light Gray", [176, 172, 180]),
    ("gray", "Gray", [116, 112, 128]),
    ("black", "Black", [48, 42, 62]),
    ("brown", "Brown", [124, 84, 58]),
    ("red", "Red", [178, 58, 60]),
    ("orange", "Orange", [220, 124, 54]),
    ("yellow", "Yellow", [230, 190, 72]),
    ("lime", "Lime", [146, 188, 74]),
    ("green", "Green", [80, 124, 60]),
    ("cyan", "Cyan", [58, 144, 150]),
    ("light_blue", "Light Blue", [120, 170, 212]),
    ("blue", "Blue", [64, 86, 168]),
    ("purple", "Purple", [118, 72, 160]),
    ("magenta", "Magenta", [180, 74, 158]),
    ("pink", "Pink", [224, 140, 162]),
    ("gold", "Gold", [0xF7, 0xC0, 0x4A]),
    ("silver", "Silver", [0xD2, 0xCE, 0xE0]),
];

/// The ink a new design starts with.
pub const DEFAULT_INK: usize = 16;

/// One banner's design: a glyph code from `glyphs::GLYPHS` and an ink from `INKS`. `state` is the banner's state
/// (`banners::Banner::index`) where it hangs; on an item it is 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Design {
    pub glyph: &'static str,
    pub ink: usize,
    pub state: usize,
}

impl Design {
    pub fn rgb(&self) -> [u8; 3] {
        INKS[self.ink.min(INKS.len() - 1)].2
    }

    /// The glyph's short name, as words ("heart up").
    pub fn glyph_name(&self) -> String {
        crate::glyphs::GLYPHS
            .iter()
            .find(|(c, _, _)| *c == self.glyph)
            .map_or_else(String::new, |(_, n, _)| n.replace('_', " "))
    }

    pub fn ink_name(&self) -> &'static str {
        INKS[self.ink.min(INKS.len() - 1)].1
    }
}

/// The glyph code as the table spells it, or `None` for an unknown code.
pub fn known_glyph(code: &str) -> Option<&'static str> {
    crate::glyphs::GLYPHS
        .iter()
        .find(|(c, _, _)| *c == code)
        .map(|(c, _, _)| *c)
}

fn ink_of(name: &str) -> Option<usize> {
    INKS.iter().position(|(n, _, _)| *n == name)
}

/// Every painted banner of a world, by lower cell.
pub type Designs = BTreeMap<Pos, Design>;

pub const FILE: &str = "banners.dat";
const MAGIC: &str = "ORVALE-BANNERS";
const VERSION: u32 = 1;

pub fn encode(designs: &Designs) -> String {
    let mut out = format!("{MAGIC} {VERSION}\n");
    for (p, d) in designs {
        out.push_str(&format!(
            "banner {} {} {} {} {} {}\n",
            p[0],
            p[1],
            p[2],
            d.state.min(7),
            d.glyph,
            INKS[d.ink.min(INKS.len() - 1)].0
        ));
    }
    out.push_str("end\n");
    out
}

pub fn decode(text: &str) -> Result<Designs, String> {
    let mut lines = text.lines();
    let mut head = lines.next().ok_or("empty file")?.split(' ');
    if head.next() != Some(MAGIC) {
        return Err("not a banners file".into());
    }
    match head.next().and_then(|v| v.parse::<u32>().ok()) {
        Some(VERSION) => {}
        Some(v) if v > VERSION => return Err(format!("written by a newer Orvale (version {v})")),
        _ => return Err("unknown banners version".into()),
    }
    let mut out = Designs::new();
    for line in lines {
        let f: Vec<&str> = line.split(' ').collect();
        match f.as_slice() {
            ["banner", x, y, z, state, glyph, ink] => {
                let n = |s: &str| {
                    s.parse::<i32>()
                        .map_err(|_| format!("bad number in `{line}`"))
                };
                let glyph =
                    known_glyph(glyph).ok_or_else(|| format!("unknown glyph in `{line}`"))?;
                let ink = ink_of(ink).ok_or_else(|| format!("unknown ink in `{line}`"))?;
                let state = state
                    .parse::<usize>()
                    .ok()
                    .filter(|s| *s < 8)
                    .ok_or_else(|| format!("bad state in `{line}`"))?;
                out.insert([n(x)?, n(y)?, n(z)?], Design { glyph, ink, state });
            }
            ["end"] => return Ok(out),
            _ => return Err(format!("bad line `{line}`")),
        }
    }
    Err("no end line".into())
}

/// Reads the file in `world_folder`. A missing file is no designs.
pub fn read(world_folder: &Path) -> Result<Designs, String> {
    match fs::read_to_string(world_folder.join(FILE)) {
        Ok(text) => decode(&text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Designs::new()),
        Err(e) => Err(format!("could not be read ({e})")),
    }
}

/// Writes a world's designs only when they changed since the last write (`writable` false: never).
#[derive(Default)]
pub struct DesignSaver {
    writable: bool,
    last: Option<(std::path::PathBuf, String)>,
}

impl DesignSaver {
    pub fn open(&mut self, writable: bool) {
        self.writable = writable;
        self.last = None;
    }

    pub fn save(&mut self, world_folder: &Path, designs: &Designs) -> io::Result<bool> {
        if !self.writable {
            return Ok(false);
        }
        let body = encode(designs);
        if self
            .last
            .as_ref()
            .is_some_and(|(dir, last)| dir == world_folder && *last == body)
        {
            return Ok(false);
        }
        write_atomic(&world_folder.join(FILE), body.as_bytes())?;
        self.last = Some((world_folder.to_path_buf(), body));
        Ok(true)
    }
}

// ---- designs on items -------------------------------------------------------------------------------------------------

/// The stack key of a banner item carrying `design`: `<banner>@<glyph>.<ink>`, interned so it lives as long as the
/// game (a handful of designs per session).
pub fn item_key(banner: &str, design: &Design) -> &'static str {
    use std::sync::Mutex;
    static KEYS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let key = format!(
        "{banner}@{}.{}",
        design.glyph,
        INKS[design.ink.min(INKS.len() - 1)].0
    );
    let mut keys = KEYS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(k) = keys.iter().find(|k| **k == key) {
        return k;
    }
    let k: &'static str = Box::leak(key.into_boxed_str());
    keys.push(k);
    k
}

/// Splits a stack key into the banner block's name and its design, when the key carries one.
pub fn split_key(key: &str) -> Option<(&str, Design)> {
    let (banner, rest) = key.split_once('@')?;
    let (glyph, ink) = rest.split_once('.')?;
    Some((
        banner,
        Design {
            glyph: known_glyph(glyph)?,
            ink: ink_of(ink)?,
            state: 0,
        },
    ))
}

/// The key's base, with any design taken off (`red_banner@E05A.gold` is `red_banner`).
pub fn base_key(key: &str) -> &str {
    key.split_once('@').map_or(key, |(b, _)| b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_trip_keeps_every_design() {
        let mut d = Designs::new();
        d.insert(
            [1, 64, -3],
            Design {
                glyph: "E05A",
                ink: 16,
                state: 5,
            },
        );
        d.insert(
            [-9, 2, 7],
            Design {
                glyph: "E000",
                ink: 5,
                state: 0,
            },
        );
        assert_eq!(decode(&encode(&d)).unwrap(), d);
    }

    #[test]
    fn a_damaged_file_is_an_error() {
        assert!(decode("ORVALE-BANNERS 1\nbanner 1 2 3 0 E05A gold\n").is_err());
        assert!(decode("ORVALE-BANNERS 1\nbanner 1 2 3 0 ZZZZ gold\nend\n").is_err());
        assert!(decode("ORVALE-BANNERS 1\nbanner 1 2 x 0 E05A gold\nend\n").is_err());
        assert!(decode("ORVALE-BANNERS 1\nbanner 1 2 3 9 E05A gold\nend\n").is_err());
        assert!(decode("ORVALE-BANNERS 9\nend\n").is_err());
    }

    #[test]
    fn an_item_key_carries_its_design_back() {
        let d = Design {
            glyph: "E05A",
            ink: 3,
            state: 0,
        };
        let k = item_key("red_banner", &d);
        assert_eq!(k, "red_banner@E05A.black");
        assert!(std::ptr::eq(k, item_key("red_banner", &d)));
        assert_eq!(split_key(k), Some(("red_banner", d)));
        assert_eq!(base_key(k), "red_banner");
        assert_eq!(split_key("red_banner"), None);
    }
}
