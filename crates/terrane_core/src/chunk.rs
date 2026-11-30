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
        let per = 64 / bits as usize;
        let mut data = vec![0u64; (CS3 + per - 1) / per];
        for (i, &b) in dense.iter().enumerate() {
            data[i / per] |= (slot[b as usize] as u64) << ((i % per) * bits as usize);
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
        let per = 64 / self.bits as usize;
        let mask = (1u64 << self.bits) - 1;
        self.palette[((self.data[i / per] >> ((i % per) * self.bits as usize)) & mask) as usize]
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
    pub fn to_dense(&self) -> Vec<u8> {
        (0..CS3).map(|i| self.get(i)).collect()
    }
    pub fn bytes(&self) -> usize {
        self.palette.len() + self.data.len() * 8 + 1
    }
    pub fn is_uniform(&self, block: u8) -> bool {
        self.bits == 0 && self.palette[0] == block
    }
}
#[inline]
pub fn idx(x: usize, y: usize, z: usize) -> usize {
    x + z * crate::CS + y * crate::CS * crate::CS
}
