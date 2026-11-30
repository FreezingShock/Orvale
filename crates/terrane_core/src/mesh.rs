//! Greedy meshing: only faces that touch air are kept, and neighbouring faces of the same
//! block merge into one rectangle. Output is one packed u64 per rectangle, ready for the GPU.
use crate::CS;
pub const P: usize = CS + 2; // padded edge: the chunk plus one cell of each neighbour
pub struct Mesh {
    pub quads: Vec<u64>,
    /** faces before merging, for comparison */
    pub faces: u32,
}
/// Bits: x 0-5, y 6-11, z 12-17, width-1 18-22, height-1 23-27, face 28-30, block 32-39.
#[inline]
pub fn pack(x: usize, y: usize, z: usize, w: usize, h: usize, face: usize, block: u8) -> u64 {
    x as u64
        | (y as u64) << 6
        | (z as u64) << 12
        | ((w - 1) as u64) << 18
        | ((h - 1) as u64) << 23
        | (face as u64) << 28
        | (block as u64) << 32
}
#[inline]
pub fn pidx(x: usize, y: usize, z: usize) -> usize {
    x + z * P + y * P * P
}
pub fn mesh_padded(p: &[u8]) -> Mesh {
    let mut quads = Vec::new();
    let mut faces = 0u32;
    // masks[0]: faces toward +d (even face index); masks[1]: toward -d (odd face index).
    // Both sides come from one read of each voxel and its two neighbours along the axis.
    let mut masks = [[0u8; CS * CS]; 2];
    for d in 0..3 {
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        for i in 0..CS {
            let mut any = [false; 2];
            for b in 0..CS {
                for a in 0..CS {
                    let mut c = [0usize; 3];
                    c[d] = i + 1;
                    c[u] = a + 1;
                    c[v] = b + 1;
                    let k = a + b * CS;
                    let m = p[pidx(c[0], c[1], c[2])];
                    if m == 0 {
                        masks[0][k] = 0;
                        masks[1][k] = 0;
                        continue;
                    }
                    let (mut up, mut dn) = (c, c);
                    up[d] += 1;
                    dn[d] -= 1;
                    let open_up = p[pidx(up[0], up[1], up[2])] == 0;
                    let open_dn = p[pidx(dn[0], dn[1], dn[2])] == 0;
                    masks[0][k] = if open_up { m } else { 0 };
                    masks[1][k] = if open_dn { m } else { 0 };
                    any[0] |= open_up;
                    any[1] |= open_dn;
                    faces += open_up as u32 + open_dn as u32;
                }
            }
            for side in 0..2 {
                if !any[side] {
                    continue;
                }
                let mask = &mut masks[side];
                for b in 0..CS {
                    let mut a = 0;
                    while a < CS {
                        let m = mask[a + b * CS];
                        if m == 0 {
                            a += 1;
                            continue;
                        }
                        let mut w = 1;
                        while a + w < CS && mask[a + w + b * CS] == m {
                            w += 1;
                        }
                        let mut h = 1;
                        'grow: while b + h < CS {
                            for k in 0..w {
                                if mask[a + k + (b + h) * CS] != m {
                                    break 'grow;
                                }
                            }
                            h += 1;
                        }
                        for l in 0..h {
                            for k in 0..w {
                                mask[a + k + (b + l) * CS] = 0;
                            }
                        }
                        let mut o = [0usize; 3];
                        o[d] = i;
                        o[u] = a;
                        o[v] = b;
                        quads.push(pack(o[0], o[1], o[2], w, h, d * 2 + side, m));
                        a += w;
                    }
                }
            }
        }
    }
    Mesh { quads, faces }
}
