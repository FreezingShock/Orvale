//! The list of saved worlds: each has its own id, name, seed, size and favourite star, kept in `saves/worlds.txt`.
//! A world's folder is `saves/world_<id>`. Folders from before this list (`saves/seed_<n>`) are adopted as worlds
//! named "World <n>" the first time the list is read, so no old save is lost.
//!
//! Pure data and file logic, no graphics. `store::world_dir` asks `active_folder` first, so every save file of the
//! world being played lands in its own folder without each call site learning about ids.
use super::store::{note, read_backed, write_atomic, BACKUP_FILE, PLAYER_FILE};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

/// The list file inside the saves folder.
pub const LIST_FILE: &str = "worlds.txt";
/// Longest world name, in characters.
pub const NAME_MAX: usize = 24;

/// How big a new world is, as the side of its square in blocks. Terrain is still endless until a border lands;
/// the size is saved with the world and shown on the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Small,
    Medium,
    Large,
}

impl Size {
    pub const ALL: [Size; 3] = [Size::Small, Size::Medium, Size::Large];
    pub fn blocks(self) -> u32 {
        match self {
            Size::Small => 10_000,
            Size::Medium => 20_000,
            Size::Large => 30_000,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Size::Small => "Small",
            Size::Medium => "Medium",
            Size::Large => "Large",
        }
    }
    fn key(self) -> &'static str {
        match self {
            Size::Small => "small",
            Size::Medium => "medium",
            Size::Large => "large",
        }
    }
    fn from_key(s: &str) -> Option<Size> {
        Size::ALL.into_iter().find(|z| z.key() == s)
    }
}

/// How many glyph colours there are: the 16 chat colours without Black, which vanishes on the dark glyph tile.
pub const HUE_COUNT: usize = 15;

/// The colour of hue `i` (an index below `HUE_COUNT`): the 16-colour chat palette, Dark Blue first.
pub fn hue_rgb(i: u8) -> [u8; 3] {
    hue_chat(i).rgb()
}

/// The palette name of hue `i`, e.g. "Dark Aqua".
pub fn hue_name(i: u8) -> &'static str {
    hue_chat(i).name()
}

fn hue_chat(i: u8) -> orvale_shell::chat_palette::Chat {
    orvale_shell::chat_palette::ALL[1 + (i as usize) % HUE_COUNT]
}

/// The hue a world gets when none was chosen: a fixed hash of its id, so it never changes.
pub fn default_hue(id: u64) -> u8 {
    let mut z = id.wrapping_add(0x7F4A_7C15_9E37_79B9);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) % HUE_COUNT as u64) as u8
}

/// One saved world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    /// Unique within the list; names the folder.
    pub id: u64,
    pub name: String,
    pub seed: u64,
    pub size: Size,
    pub favorite: bool,
    /// Unix seconds.
    pub created: u64,
    /// Unix seconds of the last Play; 0 if never.
    pub played: u64,
    /// Seconds spent playing this world (menus and pauses not counted).
    pub playtime: u64,
    /// The folder name inside the saves folder.
    pub folder: String,
    /// Index into the chat palette (`hue_rgb`): the colour of this world's glyph.
    pub hue: u8,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Keeps printable text, no tabs or newlines, trimmed and cut to `NAME_MAX`. Blank becomes "New World".
pub fn clean_name(raw: &str) -> String {
    let s: String = raw
        .chars()
        .filter(|c| !c.is_control())
        .take(NAME_MAX)
        .collect();
    let s = s.trim();
    if s.is_empty() {
        "New World".to_owned()
    } else {
        s.to_owned()
    }
}

fn encode(w: &World) -> String {
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
        w.id,
        w.seed,
        w.size.key(),
        w.favorite as u8,
        w.created,
        w.played,
        w.playtime,
        w.folder,
        w.name,
        w.hue
    )
}

fn decode(line: &str) -> Option<World> {
    let mut f = line.splitn(10, '\t');
    let mut w = World {
        id: f.next()?.parse().ok()?,
        seed: f.next()?.parse().ok()?,
        size: Size::from_key(f.next()?)?,
        favorite: f.next()? == "1",
        created: f.next()?.parse().ok()?,
        played: f.next()?.parse().ok()?,
        playtime: f.next()?.parse().ok()?,
        folder: f.next()?.to_owned(),
        name: clean_name(f.next()?),
        hue: 0,
    };
    // Older lines have no hue column: they get the one their id always implied.
    w.hue = f
        .next()
        .and_then(|h| h.trim().parse::<u8>().ok())
        .filter(|h| (*h as usize) < HUE_COUNT)
        .unwrap_or_else(|| default_hue(w.id));
    Some(w)
}

/// Every world: the list file, then any `seed_<n>` folder not yet in it (adopted, not copied). Sorted favourites
/// first, then most recently played, then newest.
pub fn load(root: &Path) -> Vec<World> {
    // One bad line fails the whole file, so the backup is used rather than a list with a world missing.
    let mut list: Vec<World> = read_backed(&root.join(LIST_FILE), "Your worlds", |t| {
        let lines = t.lines().filter(|l| !l.trim().is_empty());
        let all: Option<Vec<World>> = lines.map(decode).collect();
        all.filter(|w| !w.is_empty())
            .ok_or_else(|| "a line does not read".to_owned())
    })
    .value
    .unwrap_or_default();
    if let Ok(entries) = fs::read_dir(root) {
        for e in entries.flatten() {
            let folder = e.file_name().to_string_lossy().into_owned();
            if folder.starts_with("world_") && !list.iter().any(|w| w.folder == folder) {
                if let Some(mut w) = adopt(root, &folder) {
                    if list.iter().any(|o| o.id == w.id) {
                        w.id = next_id(root, &list);
                    }
                    note(format!(
                        "The world {} was missing from your world list and is back.",
                        w.name
                    ));
                    list.push(w);
                }
                continue;
            }
            let Some(seed) = folder
                .strip_prefix("seed_")
                .and_then(|n| n.parse::<u64>().ok())
            else {
                continue;
            };
            if list.iter().any(|w| w.folder == folder) {
                continue;
            }
            let t = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let id = list.iter().map(|w| w.id).max().unwrap_or(0) + 1;
            list.push(World {
                id,
                name: clean_name(&format!("World {seed}")),
                seed,
                size: Size::Small,
                favorite: false,
                created: t,
                played: t,
                playtime: 0,
                folder,
                hue: default_hue(id),
            });
        }
    }
    list.sort_by(|a, b| {
        b.favorite
            .cmp(&a.favorite)
            .then(b.played.cmp(&a.played))
            .then(b.created.cmp(&a.created))
            .then(a.id.cmp(&b.id))
    });
    list
}

/// Each world's folder keeps its own line of the list, so a lost list does not lose the world.
const INFO_FILE: &str = "world.txt";

/// A `world_<id>` folder the list does not name: its own line, or failing that the seed from its player save.
fn adopt(root: &Path, folder: &str) -> Option<World> {
    let dir = root.join(folder);
    let id: u64 = folder.strip_prefix("world_")?.parse().ok()?;
    let own = fs::read_to_string(dir.join(INFO_FILE))
        .ok()
        .and_then(|t| decode(t.lines().next()?))
        .filter(|w| w.folder == folder);
    if own.is_some() {
        return own;
    }
    let seed = [PLAYER_FILE, BACKUP_FILE].into_iter().find_map(|f| {
        let bytes = fs::read(dir.join(f)).ok()?;
        Some(super::codec::decode(&bytes).ok()?.snapshot.seed)
    })?;
    Some(World {
        id,
        name: clean_name(&format!("Recovered world {id}")),
        seed,
        size: Size::Small,
        favorite: false,
        created: now(),
        played: now(),
        playtime: 0,
        folder: folder.to_owned(),
        hue: default_hue(id),
    })
}

/// An id that no listed world and no `world_<id>` folder has, so a new world never lands in an old one's folder.
fn next_id(root: &Path, list: &[World]) -> u64 {
    let folders = fs::read_dir(root).into_iter().flatten().flatten();
    let used = folders.filter_map(|e| {
        let name = e.file_name();
        name.to_str()?.strip_prefix("world_")?.parse::<u64>().ok()
    });
    list.iter().map(|w| w.id).chain(used).max().unwrap_or(0) + 1
}

/// Writes the whole list, atomically.
pub fn save(root: &Path, worlds: &[World]) -> io::Result<()> {
    let text: String = worlds.iter().map(encode).collect();
    write_atomic(&root.join(LIST_FILE), text.as_bytes())?;
    for w in worlds {
        let info = root.join(&w.folder).join(INFO_FILE);
        if root.join(&w.folder).is_dir() && !info.exists() {
            write_atomic(&info, encode(w).as_bytes())?;
        }
    }
    Ok(())
}

/// Adds a world and writes the list. Returns it.
pub fn create(root: &Path, name: &str, seed: u64, size: Size) -> io::Result<World> {
    create_hued(root, name, seed, size, None)
}

/// Like `create`, with a chosen glyph hue (an index into the chat palette (`hue_rgb`)); `None` auto-picks from the new id.
pub fn create_hued(
    root: &Path,
    name: &str,
    seed: u64,
    size: Size,
    hue: Option<u8>,
) -> io::Result<World> {
    let mut list = load(root);
    let id = next_id(root, &list);
    let w = World {
        id,
        name: clean_name(name),
        seed,
        size,
        favorite: false,
        created: now(),
        played: 0,
        playtime: 0,
        folder: format!("world_{id}"),
        hue: hue
            .filter(|h| (*h as usize) < HUE_COUNT)
            .unwrap_or_else(|| default_hue(id)),
    };
    list.push(w.clone());
    fs::create_dir_all(root.join(&w.folder))?;
    save(root, &list)?;
    Ok(w)
}

/// Flips the star of world `id`. Returns the new state, or None if there is no such world.
pub fn toggle_favorite(root: &Path, id: u64) -> io::Result<Option<bool>> {
    let mut list = load(root);
    let Some(w) = list.iter_mut().find(|w| w.id == id) else {
        return Ok(None);
    };
    w.favorite = !w.favorite;
    let now_fav = w.favorite;
    save(root, &list)?;
    Ok(Some(now_fav))
}

/// Sets the glyph hue of world `id` (an index into the chat palette (`hue_rgb`)). Returns false if there is no such world or hue.
pub fn set_hue(root: &Path, id: u64, hue: u8) -> io::Result<bool> {
    if hue as usize >= HUE_COUNT {
        return Ok(false);
    }
    let mut list = load(root);
    let Some(w) = list.iter_mut().find(|w| w.id == id) else {
        return Ok(false);
    };
    w.hue = hue;
    save(root, &list)?;
    Ok(true)
}

/// Marks world `id` as played now.
pub fn touch(root: &Path, id: u64) -> io::Result<()> {
    let mut list = load(root);
    if let Some(w) = list.iter_mut().find(|w| w.id == id) {
        w.played = now();
        save(root, &list)?;
    }
    Ok(())
}

/// Adds `secs` of play to world `id`.
pub fn add_playtime(root: &Path, id: u64, secs: u64) -> io::Result<()> {
    let mut list = load(root);
    if let Some(w) = list.iter_mut().find(|w| w.id == id) {
        w.playtime += secs;
        w.played = now();
        save(root, &list)?;
    }
    Ok(())
}

static ACTIVE: Mutex<Option<(u64, String)>> = Mutex::new(None);

/// Makes `world` the one whose files `store::world_dir` finds. `None` goes back to `seed_<n>` folders.
pub fn set_active(world: Option<&World>) {
    *ACTIVE.lock().unwrap() = world.map(|w| (w.seed, w.folder.clone()));
}

/// The folder name for `seed` when a listed world with that seed is active.
pub fn active_folder(seed: u64) -> Option<PathBuf> {
    ACTIVE
        .lock()
        .unwrap()
        .as_ref()
        .filter(|(s, _)| *s == seed)
        .map(|(_, f)| PathBuf::from(f))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("orvale_worlds_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn two_worlds_can_share_a_seed() {
        let d = scratch("same");
        let a = create(&d, "Alpha", 7, Size::Small).unwrap();
        let b = create(&d, "Beta", 7, Size::Large).unwrap();
        assert_ne!(a.folder, b.folder);
        assert_eq!(load(&d).len(), 2);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn favourites_sort_first_and_persist() {
        let d = scratch("fav");
        let a = create(&d, "A", 1, Size::Small).unwrap();
        let b = create(&d, "B", 2, Size::Medium).unwrap();
        assert_eq!(toggle_favorite(&d, a.id).unwrap(), Some(true));
        let l = load(&d);
        assert_eq!(l[0].id, a.id);
        assert_eq!(l[1].id, b.id);
        assert_eq!(toggle_favorite(&d, 99).unwrap(), None);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn old_seed_folders_are_adopted() {
        let d = scratch("old");
        fs::create_dir_all(d.join("seed_7")).unwrap();
        let l = load(&d);
        assert_eq!(l.len(), 1);
        assert_eq!((l[0].seed, l[0].folder.as_str()), (7, "seed_7"));
        assert_eq!(l[0].name, "World 7");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn playtime_adds_up_and_persists() {
        let d = scratch("time");
        let a = create(&d, "A", 1, Size::Small).unwrap();
        add_playtime(&d, a.id, 90).unwrap();
        add_playtime(&d, a.id, 30).unwrap();
        assert_eq!(load(&d)[0].playtime, 120);
        assert!(load(&d)[0].played > 0);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn hue_is_chosen_changed_and_defaults_for_old_lines() {
        let d = scratch("hue");
        let a = create_hued(&d, "A", 1, Size::Small, Some(4)).unwrap();
        let b = create(&d, "B", 2, Size::Small).unwrap();
        assert_eq!(b.hue, default_hue(b.id));
        assert!(set_hue(&d, a.id, 2).unwrap());
        assert!(!set_hue(&d, a.id, 99).unwrap());
        let l = load(&d);
        assert_eq!(l.iter().find(|w| w.id == a.id).unwrap().hue, 2);
        let old = "1\t5\tsmall\t0\t0\t0\t0\tworld_1\tOld";
        assert_eq!(decode(old).unwrap().hue, default_hue(1));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn names_are_cleaned() {
        assert_eq!(clean_name("  \t "), "New World");
        assert_eq!(clean_name("a\tb"), "ab");
        assert_eq!(clean_name(&"x".repeat(60)).chars().count(), NAME_MAX);
    }

    #[test]
    fn size_round_trips() {
        for s in Size::ALL {
            assert_eq!(Size::from_key(s.key()), Some(s));
        }
    }
}
