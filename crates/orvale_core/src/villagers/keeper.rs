//! Keeps what the player and the villagers have between them across quits (20 Dec 2026): the crop quest taken,
//! hand-ins, the story told so far, trades made. Written to `villagers.txt` in the world's save folder whenever
//! it changes, read again when the people appear. The format is in `bond`; the app passes the folder.
use super::bond::Bonds;
use super::sim::Villagers;
use crate::save::store::read_backed;
use std::path::{Path, PathBuf};

/// How often the villagers are compared with what was last written, in seconds.
const EVERY: f32 = 0.5;

#[derive(Default)]
pub struct BondKeeper {
    /// The world whose bonds are held, and what the file holds for it.
    seed: Option<u64>,
    dir: PathBuf,
    kept: Bonds,
    clock: f32,
}

fn file(dir: &Path) -> PathBuf {
    dir.join("villagers.txt")
}

impl BondKeeper {
    /// Gives new villagers their kept bonds, and writes the file when anything changed. Call every frame.
    pub fn frame(&mut self, people: &mut Villagers, seed: u64, dir: &Path, dt: f32) {
        if self.seed != Some(seed) {
            self.sync(people);
            self.seed = Some(seed);
            self.dir = dir.to_path_buf();
            self.kept = read_backed(&file(dir), "Your villager friendships", |t| {
                (!t.trim().is_empty())
                    .then(|| Bonds::from_text(t))
                    .ok_or_else(|| "empty".to_owned())
            })
            .value
            .unwrap_or_default();
            self.clock = 0.0;
        }
        people.apply_bonds(&self.kept);
        self.clock += dt;
        if self.clock >= EVERY {
            self.clock = 0.0;
            self.sync(people);
        }
    }

    /// What the file holds for the world now (at most half a second behind the people).
    pub fn kept(&self) -> &Bonds {
        &self.kept
    }

    /// Writes the villagers' bonds when they differ from the file's. Errors are printed, never fatal.
    pub fn sync(&mut self, people: &Villagers) {
        if self.seed.is_none() {
            return;
        }
        let now = people.bonds(&self.kept);
        if now == self.kept {
            return;
        }
        let path = file(&self.dir);
        match crate::save::store::write_atomic(&path, now.to_text().as_bytes()) {
            Ok(()) => self.kept = now,
            Err(e) => eprintln!("villager bonds not saved: {e}"),
        }
    }
}
