//! The village as the generator builds it (real chunks, seed 7): a Grower from its house bin can reach every crop of
//! the south-east plot, over the water channels between crop rows where it cannot walk.
use orvale_core::villagers::{path, sim};
use std::collections::HashMap;
use std::sync::Arc;
use terrane_core::{chunk::idx, entity::Ground, gen::Generator, plan::WorldPlan, ChunkPos, CS};

struct W {
    g: Generator,
    c: HashMap<(i32, i32, i32), terrane_core::chunk::Chunk>,
}
impl W {
    fn b(&mut self, x: i32, y: i32, z: i32) -> u16 {
        let s = CS as i32;
        let k = (x.div_euclid(s), y.div_euclid(s), z.div_euclid(s));
        let g = &self.g;
        let ch = self
            .c
            .entry(k)
            .or_insert_with(|| g.generate(ChunkPos::new(0, k.0, k.1, k.2)));
        ch.get(idx(
            x.rem_euclid(s) as usize,
            y.rem_euclid(s) as usize,
            z.rem_euclid(s) as usize,
        )) as u16
    }
}
impl Ground for W {
    fn solid(&mut self, x: i32, y: i32, z: i32) -> bool {
        let id = self.b(x, y, z);
        let below = self.b(x, y - 1, z);
        orvale_core::creatures::blocks_mobs(id as _, below as _, true)
    }
    fn water(&mut self, x: i32, y: i32, z: i32) -> bool {
        terrane_core::block::is_water(self.b(x, y, z) as _)
    }
}

#[test]
fn a_grower_can_stand_to_cut_every_crop_of_the_south_east_plot() {
    let plan = Arc::new(WorldPlan::with_spawn(7, &orvale_core::village::SPAWN));
    // The coordinates below were read with the plaza at (-95, 16) on ground 57; they move with the plaza.
    let lm = &plan.landmarks[0];
    let (ox, oy, oz) = (lm.x + 95, lm.ground as i32 - 57, lm.z - 16);
    let mut w = W {
        g: Generator::new(plan),
        c: HashMap::new(),
    };
    // From the house bin at (-78, 58, 30) to the crops of the plot behind the gate at (-76, 58, 40).
    let from = [-79 + ox, 58 + oy, 30 + oz];
    let (mut total, mut ok) = (0, 0);
    for x in -75..=-65 {
        for z in 36..=43 {
            if !orvale_core::farming::crop_stage(w.b(x + ox, 58 + oy, z + oz) as _).is_some() {
                continue;
            }
            total += 1;
            let t = [x + ox, 57 + oy, z + oz];
            if path::find(&mut w, from, t, 1).is_some() || sim::path_over(&mut w, from, t).is_some()
            {
                ok += 1;
            }
        }
    }
    assert!(total >= 40, "found the plot's crops ({total})");
    assert_eq!(ok, total, "{ok} of {total} crops reachable");
}
