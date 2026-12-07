//! A chunk stores 32^3 blocks as a small palette plus bit-packed indices into it.
//! One block type in the chunk costs a few bytes. Up to 16 types cost 4 bits per block.
use crate::CS3;
#[derive(Clone, PartialEq, Debug)]
pub struct Chunk {
    pub palette: Vec<u8>,
    pub bits: u8,
    pub data: Vec<u64>,
}
fn bits_for(n: usize) -> u8 {
    match n {
        0 | 1 => 0,
        2 => 1,
        3..=4 => 2,
        5..=16 => 4,
        _ => 8,
    }
}
impl Chunk {
    pub fn uniform(block: u8) -> Self {
        Self {
            palette: vec![block],
            bits: 0,
            data: vec![],
        }
    }
    pub fn from_dense(dense: &[u8]) -> Self {
        debug_assert_eq!(dense.len(), CS3);
        let mut slot = [255u8; 256];
        let mut palette = vec![];
        for &b in dense {
            if slot[b as usize] == 255 {
                slot[b as usize] = palette.len() as u8;
                palette.push(b);
            }
        }
        let bits = bits_for(palette.len());
        if bits == 0 {
            return Self {
                palette,
                bits,
                data: vec![],
            };
        }
        // `per` is only known at run time, so `i / per` would be a real division for every block. Fill
        // one packed word at a time instead: the same bits land in the same places.
        let per = 64 / bits as usize;
        let mut data = vec![0u64; CS3.div_ceil(per)];
        for (word, run) in data.iter_mut().zip(dense.chunks(per)) {
            let mut w = 0u64;
            for (j, &b) in run.iter().enumerate() {
                w |= (slot[b as usize] as u64) << (j * bits as usize);
            }
            *word = w;
        }
        Self {
            palette,
            bits,
            data,
        }
    }
    #[inline]
    pub fn get(&self, i: usize) -> u8 {
        if self.bits == 0 {
            return self.palette[0];
        }
        // `bits` is 1, 2, 4 or 8, so `64 / bits` is a power of two and the division becomes a shift.
        let lb = self.bits.trailing_zeros();
        let per_shift = 6 - lb;
        let shift = ((i & ((1 << per_shift) - 1)) as u32) << lb;
        let mask = (1u64 << self.bits) - 1;
        self.palette[((self.data[i >> per_shift] >> shift) & mask) as usize]
    }
    pub fn set(&mut self, i: usize, block: u8) {
        if self.get(i) == block {
            return;
        }
        match self.palette.iter().position(|&p| p == block) {
            Some(slot) if self.bits > 0 => {
                let per = 64 / self.bits as usize;
                let sh = (i % per) * self.bits as usize;
                let mask = ((1u64 << self.bits) - 1) << sh;
                let w = &mut self.data[i / per];
                *w = (*w & !mask) | ((slot as u64) << sh);
            }
            _ => {
                let mut dense = self.to_dense();
                dense[i] = block;
                *self = Self::from_dense(&dense);
            } // palette grew: repack once
        }
    }
    /// Every block in index order. Same result as `get` on each index, but it walks each packed word once
    /// instead of dividing for every block.
    /// Whether block `b` may be in the chunk. Reads only the palette, so it can say yes for a block the chunk has
    /// since lost, but never no for one it holds: a cheap first test before a full `to_dense`.
    pub fn may_contain(&self, b: u8) -> bool {
        self.palette.contains(&b)
    }

    /// Whether any block of the palette satisfies `f`: the `may_contain` test for a class of blocks (every lamp).
    pub fn may_contain_any(&self, f: impl Fn(u8) -> bool) -> bool {
        self.palette.iter().any(|&b| f(b))
    }

    pub fn to_dense(&self) -> Vec<u8> {
        if self.bits == 0 {
            return vec![self.palette[0]; CS3];
        }
        let bits = self.bits as usize;
        let per = 64 / bits;
        let mask = (1u64 << bits) - 1;
        let mut out = Vec::with_capacity(CS3);
        'words: for &word in &self.data {
            let mut w = word;
            for _ in 0..per {
                if out.len() == CS3 {
                    break 'words;
                }
                out.push(self.palette[(w & mask) as usize]);
                w >>= bits;
            }
        }
        out
    }
    pub fn bytes(&self) -> usize {
        self.palette.len() + self.data.len() * 8 + 1
    }
}
#[inline]
pub fn idx(x: usize, y: usize, z: usize) -> usize {
    x + z * crate::CS + y * crate::CS * crate::CS
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every bit width the palette can take (0, 1, 2, 4 and 8 bits), checked against `get`.
    #[test]
    fn to_dense_matches_get_at_every_width() {
        let palettes: [usize; 5] = [1, 2, 3, 9, 40];
        for n in palettes {
            let mut dense = vec![0u8; CS3];
            for (i, b) in dense.iter_mut().enumerate() {
                *b = (i % n) as u8 + 1;
            }
            let chunk = Chunk::from_dense(&dense);
            let back = chunk.to_dense();
            assert_eq!(back, dense, "palette size {n}");
            for i in (0..CS3).step_by(97) {
                assert_eq!(chunk.get(i), dense[i], "palette size {n}, index {i}");
            }
        }
    }
}
