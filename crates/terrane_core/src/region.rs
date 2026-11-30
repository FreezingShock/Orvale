//! Saves. Only chunks a player has changed are ever written; everything else regrows from the seed.
//! One file holds a 16x16x16 block of chunks. Each chunk is its palette plus run-length-packed indices.
use crate::{chunk::Chunk, ChunkPos};
use std::{
    collections::{HashMap, HashSet},
    fs, io,
    path::PathBuf,
};
type RKey = (i32, i32, i32);
/// The chunks of one region, keyed by their position inside it.
type RegionChunks = HashMap<(u8, u8, u8), Vec<u8>>;
pub struct RegionStore {
    dir: PathBuf,
    regions: HashMap<RKey, RegionChunks>,
    dirty: HashSet<RKey>,
}
fn split(p: ChunkPos) -> (RKey, (u8, u8, u8)) {
    (
        (p.x.div_euclid(16), p.y.div_euclid(16), p.z.div_euclid(16)),
        (
            p.x.rem_euclid(16) as u8,
            p.y.rem_euclid(16) as u8,
            p.z.rem_euclid(16) as u8,
        ),
    )
}
pub fn encode(c: &Chunk) -> Vec<u8> {
    let mut o = vec![c.bits];
    o.extend((c.palette.len() as u16).to_le_bytes());
    o.extend(&c.palette);
    o.extend((c.data.len() as u32).to_le_bytes());
    let mut i = 0;
    while i < c.data.len() {
        let w = c.data[i];
        let mut n = 1usize;
        while i + n < c.data.len() && c.data[i + n] == w && n < 65535 {
            n += 1;
        }
        o.extend((n as u16).to_le_bytes());
        o.extend(w.to_le_bytes());
        i += n;
    }
    o
}
pub fn decode(b: &[u8]) -> Option<Chunk> {
    let bits = *b.first()?;
    let np = u16::from_le_bytes(b.get(1..3)?.try_into().ok()?) as usize;
    let palette = b.get(3..3 + np)?.to_vec();
    let mut at = 3 + np;
    let words = u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize;
    at += 4;
    let mut data = Vec::with_capacity(words);
    while data.len() < words {
        let n = u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?) as usize;
        let w = u64::from_le_bytes(b.get(at + 2..at + 10)?.try_into().ok()?);
        at += 10;
        data.extend(std::iter::repeat_n(w, n));
    }
    Some(Chunk {
        palette,
        bits,
        data,
    })
}
impl RegionStore {
    pub fn open(dir: impl Into<PathBuf>) -> io::Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(Self {
            dir,
            regions: HashMap::new(),
            dirty: HashSet::new(),
        })
    }
    fn path(&self, r: RKey) -> PathBuf {
        self.dir.join(format!("r.{}.{}.{}.trn", r.0, r.1, r.2))
    }
    fn region(&mut self, r: RKey) -> &mut RegionChunks {
        if !self.regions.contains_key(&r) {
            let mut map = HashMap::new();
            if let Ok(bytes) = fs::read(self.path(r)) {
                if bytes.starts_with(b"TRN1") {
                    let mut at = 8;
                    let count = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
                    for _ in 0..count {
                        if at + 7 > bytes.len() {
                            break;
                        }
                        let key = (bytes[at], bytes[at + 1], bytes[at + 2]);
                        let len =
                            u32::from_le_bytes(bytes[at + 3..at + 7].try_into().unwrap()) as usize;
                        at += 7;
                        if at + len > bytes.len() {
                            break;
                        }
                        map.insert(key, bytes[at..at + len].to_vec());
                        at += len;
                    }
                }
            }
            self.regions.insert(r, map);
        }
        self.regions.get_mut(&r).unwrap()
    }
    pub fn save(&mut self, pos: ChunkPos, chunk: &Chunk) {
        let (r, l) = split(pos);
        self.region(r).insert(l, encode(chunk));
        self.dirty.insert(r);
    }
    pub fn load(&mut self, pos: ChunkPos) -> Option<Chunk> {
        let (r, l) = split(pos);
        self.region(r).get(&l).and_then(|b| decode(b))
    }
    /// Write every changed region file. Returns bytes written.
    pub fn flush(&mut self) -> io::Result<usize> {
        let mut total = 0;
        for r in self.dirty.drain().collect::<Vec<_>>() {
            let map = &self.regions[&r];
            let mut o = b"TRN1".to_vec();
            o.extend((map.len() as u32).to_le_bytes());
            for (k, v) in map {
                o.extend([k.0, k.1, k.2]);
                o.extend((v.len() as u32).to_le_bytes());
                o.extend(v);
            }
            total += o.len();
            let tmp = self.path(r).with_extension("tmp");
            fs::write(&tmp, &o)?;
            fs::rename(tmp, self.path(r))?;
        } // write then rename, so a crash never leaves half a file
        Ok(total)
    }
}
