//! Keeps what the player and the villagers have between them across quits (20 Dec 2026): the crop quest taken,
//! hand-ins, the story told so far, trades made. Written to `villagers.txt` in the world's save folder whenever
//! it changes, read again when the people appear. The data and text format live in `orvale_core::villagers::bond`.
use orvale_core::villagers::bond::Bonds;
use orvale_core::villagers::sim::Villagers;
use std::path::PathBuf;

/// How often the villagers are compared with what was last written, in seconds.
const EVERY: f32 = 0.5;

#[derive(Default)]
pub(crate) struct BondKeeper {
    /// The world whose bonds are held, and what the file holds for it.
    seed: Option<u64>,
    kept: Bonds,
    clock: f32,
}

fn file(seed: u64) -> PathBuf {
    orvale_core::save::store::world_dir(crate::seed::saves_dir(), seed).join("villagers.txt")
}

impl BondKeeper {
    /// Gives new villagers their kept bonds, and writes the file when anything changed. Call every frame.
    pub(crate) fn frame(&mut self, people: &mut Villagers, seed: u64, dt: f32) {
        if self.seed != Some(seed) {
            self.sync(people);
            self.seed = Some(seed);
            self.kept = std::fs::read_to_string(file(seed))
                .map(|t| Bonds::from_text(&t))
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

    /// Writes the villagers' bonds when they differ from the file's. Errors are printed, never fatal.
    pub(crate) fn sync(&mut self, people: &Villagers) {
        let Some(seed) = self.seed else { return };
        let now = people.bonds(&self.kept);
        if now == self.kept {
            return;
        }
        let path = file(seed);
        match orvale_core::save::store::write_atomic(&path, now.to_text().as_bytes()) {
            Ok(()) => self.kept = now,
            Err(e) => eprintln!("villager bonds not saved: {e}"),
        }
    }
}
