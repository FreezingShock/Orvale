//! Waypoints: named places in a world, each with an icon, a tint, a position and where it shows (the map, the world, or
//! both). Built-in ones are Spawn (always there) and Home (there once `/sethome` has run). The rest are the player's own.
//!
//! Pure data and text: no graphics and no file access. The window draws them (`terrane_app`), and
//! `save::waypoints` keeps the player's own ones in each world's folder. The text format is one line per waypoint:
//! `id icon tint flags x y z name`, where flags are `m` (on the map), `w` (in the world), both, or `-` for neither.

/// The id of the built-in spawn waypoint.
pub const SPAWN_ID: u32 = 0;
/// The id of the built-in home waypoint. It exists only when a home is set.
pub const HOME_ID: u32 = 1;
/// The first id a player's own waypoint gets.
pub const FIRST_OWN_ID: u32 = 2;
/// The most a world keeps. Built-ins do not count.
pub const MAX_OWN: usize = 64;
/// The longest name, in characters.
pub const MAX_NAME: usize = 24;

/// The icons a waypoint can wear. The window draws each one in code (pixel shapes, no image files).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Pin,
    House,
    Flag,
    Star,
    Tent,
    Mountain,
    Tree,
    Anvil,
    Chest,
    Skull,
    Cairn,
    Bridge,
}

impl Icon {
    /// Every icon, in the order the icon picker shows them.
    pub const ALL: [Icon; 12] = [
        Icon::Pin,
        Icon::House,
        Icon::Flag,
        Icon::Star,
        Icon::Tent,
        Icon::Mountain,
        Icon::Tree,
        Icon::Anvil,
        Icon::Chest,
        Icon::Skull,
        Icon::Cairn,
        Icon::Bridge,
    ];

    /// The map shape for this icon, as an index into the map's shape list (0 diamond, 1 square, 2 triangle, 3 star,
    /// 4 flag, 5 ring). On the map a shape is enough to tell icons apart; the full art is drawn in the world.
    pub fn map_shape(self) -> u8 {
        match self {
            Icon::Pin | Icon::Cairn | Icon::Tree => 0,
            Icon::House | Icon::Anvil | Icon::Chest | Icon::Bridge => 1,
            Icon::Tent | Icon::Mountain => 2,
            Icon::Star => 3,
            Icon::Flag => 4,
            Icon::Skull => 5,
        }
    }

    /// The word the save file uses.
    pub fn key(self) -> &'static str {
        match self {
            Icon::Pin => "pin",
            Icon::House => "house",
            Icon::Flag => "flag",
            Icon::Star => "star",
            Icon::Tent => "tent",
            Icon::Mountain => "mountain",
            Icon::Tree => "tree",
            Icon::Anvil => "anvil",
            Icon::Chest => "chest",
            Icon::Skull => "skull",
            Icon::Cairn => "cairn",
            Icon::Bridge => "bridge",
        }
    }

    /// The name shown in the picker.
    pub fn label(self) -> &'static str {
        match self {
            Icon::Pin => "Pin",
            Icon::House => "House",
            Icon::Flag => "Flag",
            Icon::Star => "Star",
            Icon::Tent => "Tent",
            Icon::Mountain => "Mountain",
            Icon::Tree => "Tree",
            Icon::Anvil => "Anvil",
            Icon::Chest => "Chest",
            Icon::Skull => "Skull",
            Icon::Cairn => "Cairn",
            Icon::Bridge => "Bridge",
        }
    }

    /// The icon with this save-file word, if any.
    pub fn from_key(word: &str) -> Option<Icon> {
        Icon::ALL.into_iter().find(|icon| icon.key() == word)
    }
}

/// The tints a waypoint can take: a name and an sRGB colour, in the sunset palette. The index is what is saved.
pub const TINTS: [(&str, [u8; 3]); 8] = [
    ("Ember", [0xE0, 0x6A, 0x3B]),
    ("Gold", [0xE8, 0xB4, 0x4A]),
    ("Moss", [0x7F, 0xA0, 0x5A]),
    ("Teal", [0x4F, 0xA3, 0x9C]),
    ("Sky", [0x6F, 0x9C, 0xD6]),
    ("Dusk", [0x9A, 0x7C, 0xC9]),
    ("Rose", [0xD9, 0x7A, 0x9A]),
    ("Cream", [0xE9, 0xDF, 0xCC]),
];

/// The tint used when a new waypoint is made.
pub const DEFAULT_TINT: u8 = 1;

/// One waypoint.
#[derive(Clone, Debug, PartialEq)]
pub struct Waypoint {
    pub id: u32,
    pub name: String,
    pub icon: Icon,
    /// An index into `TINTS`.
    pub tint: u8,
    /// Where it is, in blocks: the feet's position (x, y, z).
    pub at: [f32; 3],
    /// Drawn on the minimap and the world map.
    pub on_map: bool,
    /// Drawn in the world as a billboard.
    pub in_world: bool,
}

impl Waypoint {
    pub fn is_builtin(&self) -> bool {
        self.id == SPAWN_ID || self.id == HOME_ID
    }

    /// The tint's sRGB colour. An index past the palette falls back to the default tint.
    pub fn rgb(&self) -> [u8; 3] {
        TINTS
            .get(self.tint as usize)
            .unwrap_or(&TINTS[DEFAULT_TINT as usize])
            .1
    }
}

/// Why a change was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The name is empty once cleaned up.
    NoName,
    /// The world already keeps `MAX_OWN` waypoints.
    Full,
    /// No waypoint has this id.
    Unknown,
    /// Spawn and Home cannot be removed or renamed.
    Builtin,
}

/// Cleans a typed name: control characters and runs of spaces go, the ends are trimmed, and it is cut to `MAX_NAME`
/// characters. None when nothing is left.
pub fn clean_name(raw: &str) -> Option<String> {
    let words: Vec<&str> = raw
        .split(|c: char| c.is_control() || c.is_whitespace())
        .filter(|w| !w.is_empty())
        .collect();
    let joined = words.join(" ");
    if joined.is_empty() {
        return None;
    }
    Some(
        joined
            .chars()
            .take(MAX_NAME)
            .collect::<String>()
            .trim_end()
            .to_string(),
    )
}

/// A world's waypoints: the built-ins it has, and the player's own. Kept in the order they were made.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Waypoints {
    items: Vec<Waypoint>,
    next_id: u32,
}

impl Waypoints {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            next_id: FIRST_OWN_ID,
        }
    }

    /// Every waypoint, built-ins first.
    pub fn all(&self) -> &[Waypoint] {
        &self.items
    }

    pub fn get(&self, id: u32) -> Option<&Waypoint> {
        self.items.iter().find(|w| w.id == id)
    }

    /// The player's own waypoints (not Spawn or Home).
    pub fn own_count(&self) -> usize {
        self.items.iter().filter(|w| !w.is_builtin()).count()
    }

    /// Sets the built-in Spawn and Home. Home is removed when `home` is None. The own waypoints are kept.
    pub fn set_builtins(&mut self, spawn: [f32; 3], home: Option<[f32; 3]>) {
        self.items.retain(|w| !w.is_builtin());
        let mut found = Vec::with_capacity(2);
        if let Some(at) = home {
            found.push(builtin(HOME_ID, "Home", Icon::House, 1, at));
        }
        found.push(builtin(SPAWN_ID, "Spawn", Icon::Cairn, 1, spawn));
        // Built-ins go first. Keep their own visibility when they are already known.
        for w in found.iter_mut() {
            if let Some(old) = self.items.iter().find(|o| o.id == w.id) {
                w.icon = old.icon;
                w.tint = old.tint;
                w.on_map = old.on_map;
                w.in_world = old.in_world;
            }
        }
        let mut merged = found;
        merged.append(&mut self.items);
        self.items = merged;
    }

    /// Adds one of the player's own waypoints and returns its id.
    pub fn add(
        &mut self,
        raw_name: &str,
        icon: Icon,
        tint: u8,
        at: [f32; 3],
    ) -> Result<u32, Refused> {
        let name = clean_name(raw_name).ok_or(Refused::NoName)?;
        if self.own_count() >= MAX_OWN {
            return Err(Refused::Full);
        }
        let id = self.next_id.max(FIRST_OWN_ID);
        self.next_id = id + 1;
        self.items.push(Waypoint {
            id,
            name,
            icon,
            tint: tint.min(TINTS.len() as u8 - 1),
            at,
            on_map: true,
            in_world: true,
        });
        Ok(id)
    }

    fn find_mut(&mut self, id: u32) -> Result<&mut Waypoint, Refused> {
        self.items
            .iter_mut()
            .find(|w| w.id == id)
            .ok_or(Refused::Unknown)
    }

    /// Renames one of the player's own waypoints.
    pub fn rename(&mut self, id: u32, raw_name: &str) -> Result<(), Refused> {
        let name = clean_name(raw_name).ok_or(Refused::NoName)?;
        let w = self.find_mut(id)?;
        if w.is_builtin() {
            return Err(Refused::Builtin);
        }
        w.name = name;
        Ok(())
    }

    pub fn set_icon(&mut self, id: u32, icon: Icon) -> Result<(), Refused> {
        self.find_mut(id)?.icon = icon;
        Ok(())
    }

    pub fn set_tint(&mut self, id: u32, tint: u8) -> Result<(), Refused> {
        self.find_mut(id)?.tint = tint.min(TINTS.len() as u8 - 1);
        Ok(())
    }

    pub fn set_shown(&mut self, id: u32, on_map: bool, in_world: bool) -> Result<(), Refused> {
        let w = self.find_mut(id)?;
        w.on_map = on_map;
        w.in_world = in_world;
        Ok(())
    }

    /// Removes one of the player's own waypoints. Spawn and Home cannot go.
    pub fn remove(&mut self, id: u32) -> Result<Waypoint, Refused> {
        let at = self
            .items
            .iter()
            .position(|w| w.id == id)
            .ok_or(Refused::Unknown)?;
        if self.items[at].is_builtin() {
            return Err(Refused::Builtin);
        }
        Ok(self.items.remove(at))
    }

    /// The file text: a `v1` line, then one line per waypoint. A built-in's position is rewritten from the world on
    /// load (Spawn from the seed, Home from `home.txt`), so only its style and visibility really matter.
    pub fn to_text(&self) -> String {
        let mut out = String::from("v1\n");
        for w in &self.items {
            let flags = match (w.on_map, w.in_world) {
                (true, true) => "mw",
                (true, false) => "m",
                (false, true) => "w",
                (false, false) => "-",
            };
            out.push_str(&format!(
                "{} {} {} {} {} {} {} {}\n",
                w.id,
                w.icon.key(),
                w.tint,
                flags,
                w.at[0],
                w.at[1],
                w.at[2],
                w.name
            ));
        }
        out
    }

    /// Reads the file text. A damaged line is skipped, never an error, so one bad line costs one waypoint.
    /// Built-in lines are read only for their style: their position comes from the world, not the file.
    pub fn from_text(text: &str) -> Waypoints {
        let mut list = Waypoints::new();
        for line in text.lines().skip(1) {
            if let Some(w) = parse_line(line) {
                if list.items.iter().any(|o| o.id == w.id) {
                    continue;
                }
                if !w.is_builtin() {
                    if list.own_count() >= MAX_OWN {
                        continue;
                    }
                    list.next_id = list.next_id.max(w.id + 1);
                }
                list.items.push(w);
            }
        }
        list
    }
}

fn builtin(id: u32, name: &str, icon: Icon, tint: u8, at: [f32; 3]) -> Waypoint {
    Waypoint {
        id,
        name: name.to_string(),
        icon,
        tint,
        at,
        on_map: true,
        in_world: true,
    }
}

fn parse_line(line: &str) -> Option<Waypoint> {
    let mut parts = line.splitn(8, ' ');
    let id: u32 = parts.next()?.parse().ok()?;
    let icon = Icon::from_key(parts.next()?).unwrap_or(Icon::Pin);
    let tint: u8 = parts.next()?.parse().ok()?;
    if tint as usize >= TINTS.len() {
        return None;
    }
    let (on_map, in_world) = match parts.next()? {
        "mw" => (true, true),
        "m" => (true, false),
        "w" => (false, true),
        "-" => (false, false),
        _ => return None,
    };
    let x: f32 = finite(parts.next()?)?;
    let y: f32 = finite(parts.next()?)?;
    let z: f32 = finite(parts.next()?)?;
    let name = clean_name(parts.next()?)?;
    if id < FIRST_OWN_ID && id != SPAWN_ID && id != HOME_ID {
        return None;
    }
    Some(Waypoint {
        id,
        name: if id == SPAWN_ID {
            "Spawn".into()
        } else if id == HOME_ID {
            "Home".into()
        } else {
            name
        },
        icon,
        tint,
        at: [x, y, z],
        on_map,
        in_world,
    })
}

fn finite(word: &str) -> Option<f32> {
    word.parse::<f32>().ok().filter(|v| v.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Waypoints {
        let mut w = Waypoints::new();
        w.set_builtins([0.5, 47.0, 0.5], Some([10.5, 48.0, -3.5]));
        w
    }

    #[test]
    fn names_are_cleaned_and_cut() {
        assert_eq!(clean_name("  Old   Mill\t"), Some("Old Mill".into()));
        assert_eq!(clean_name(" \n "), None);
        let long = "x".repeat(40);
        assert_eq!(clean_name(&long).unwrap().chars().count(), MAX_NAME);
    }

    #[test]
    fn adding_and_editing_own_waypoints() {
        let mut w = sample();
        let id = w.add("Camp", Icon::Tent, 2, [1.0, 2.0, 3.0]).unwrap();
        assert_eq!(id, FIRST_OWN_ID);
        assert_eq!(w.get(id).unwrap().name, "Camp");
        w.rename(id, "Base  camp").unwrap();
        w.set_icon(id, Icon::Anvil).unwrap();
        w.set_tint(id, 5).unwrap();
        w.set_shown(id, true, false).unwrap();
        let got = w.get(id).unwrap();
        assert_eq!(got.name, "Base camp");
        assert_eq!(got.icon, Icon::Anvil);
        assert_eq!(got.rgb(), TINTS[5].1);
        assert!(got.on_map && !got.in_world);
        assert_eq!(w.add("  ", Icon::Pin, 0, [0.0; 3]), Err(Refused::NoName));
    }

    #[test]
    fn built_ins_cannot_be_removed_or_renamed() {
        let mut w = sample();
        assert_eq!(w.rename(HOME_ID, "Bed"), Err(Refused::Builtin));
        assert_eq!(w.remove(SPAWN_ID), Err(Refused::Builtin));
        assert_eq!(w.remove(99), Err(Refused::Unknown));
        let id = w.add("Mine", Icon::Pin, 0, [0.0; 3]).unwrap_or(0);
        assert!(id >= FIRST_OWN_ID);
    }

    #[test]
    fn home_builtin_comes_and_goes() {
        let mut w = sample();
        assert!(w.get(HOME_ID).is_some());
        w.set_builtins([0.5, 47.0, 0.5], None);
        assert!(w.get(HOME_ID).is_none());
        assert!(w.get(SPAWN_ID).is_some());
    }

    #[test]
    fn the_list_caps_at_max_own() {
        let mut w = sample();
        for i in 0..MAX_OWN {
            w.add(&format!("W{i}"), Icon::Pin, 0, [0.0; 3]).unwrap();
        }
        assert_eq!(
            w.add("One more", Icon::Pin, 0, [0.0; 3]),
            Err(Refused::Full)
        );
    }

    #[test]
    fn text_round_trips_own_waypoints_and_keeps_ids_unique() {
        let mut w = sample();
        let a = w
            .add("Old Mill", Icon::Bridge, 3, [-12.25, 47.0, 80.5])
            .unwrap();
        w.set_shown(a, false, true).unwrap();
        let b = w.add("Ridge", Icon::Mountain, 7, [0.5, 90.0, 0.5]).unwrap();
        w.remove(b).unwrap();
        let text = w.to_text();
        let back = Waypoints::from_text(&text);
        let got = back.get(a).unwrap();
        assert_eq!(got.name, "Old Mill");
        assert_eq!(got.icon, Icon::Bridge);
        assert_eq!(got.at, [-12.25, 47.0, 80.5]);
        assert!(!got.on_map && got.in_world);
        assert!(back.get(b).is_none());
        // A new id after a reload never reuses a saved one.
        let mut back = back;
        assert!(back.add("Next", Icon::Pin, 0, [0.0; 3]).unwrap() > a);
    }

    #[test]
    fn damaged_lines_cost_one_waypoint_only() {
        let text = "v1\n\
            2 pin 1 mw 1 2 3 Good\n\
            3 pin 99 mw 1 2 3 Bad tint\n\
            4 pin 1 xx 1 2 3 Bad flags\n\
            5 pin 1 mw 1 nan 3 Bad number\n\
            6 nosuchicon 1 mw 1 2 3 Falls back to a pin\n\
            2 pin 1 mw 9 9 9 Duplicate id\n\
            7 pin 1 mw 1 2 3\n";
        let w = Waypoints::from_text(text);
        let own: Vec<&str> = w
            .all()
            .iter()
            .filter(|x| !x.is_builtin())
            .map(|x| x.name.as_str())
            .collect();
        assert_eq!(own, vec!["Good", "Falls back to a pin"]);
        assert_eq!(w.get(6).unwrap().icon, Icon::Pin);
        assert_eq!(Waypoints::from_text("").own_count(), 0);
    }
}
