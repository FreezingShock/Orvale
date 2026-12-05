//! What ground-plant placement costs per chunk: `cargo run --release -p orvale_core --bin placebench -- [seed]`.
//! Times `placement::chunk_props` over a 25 x 25 block of chunk columns around the spawn, with the generator's
//! columns already built (the world thread has them cached from meshing), and counts the plants it places.
use orvale_core::placement::{chunk_props, SpriteIndex};
use std::{sync::Arc, time::Instant};
use terrane_core::{gen::Generator, plan::WorldPlan, CS, SEA};

fn main() {
    let seed: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    let plan = Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN));
    let gen = Generator::new(plan.clone());
    let index = SpriteIndex::new();
    let t = Instant::now();
    let area: Vec<_> = (-12..=12)
        .flat_map(|cz| (-12..=12).map(move |cx| (cx, cz)))
        .map(|(cx, cz)| (cx, cz, gen.columns(0, cx, cz)))
        .collect();
    let gen_ms = t.elapsed().as_secs_f64() * 1e3;
    // Every vertical chunk that holds ground: a plant sits at height + 1, so cover the whole height range.
    let t = Instant::now();
    let (mut chunks, mut plants) = (0usize, 0usize);
    for (cx, cz, cols) in &area {
        for cy in 0..8 {
            let (y0, y1) = (cy * CS as i32, cy * CS as i32 + CS as i32);
            let props = chunk_props(seed, &plan, *cx, *cz, cols, y0, y1, &index);
            chunks += 1;
            plants += props.len();
        }
    }
    let us = t.elapsed().as_secs_f64() * 1e6;
    println!(
        "{} chunk columns of ground built in {gen_ms:.0} ms (not part of the placement cost)",
        area.len()
    );
    println!(
        "placement: {chunks} chunks, {plants} plants, {:.1} us per chunk, {:.2} ms per chunk column (8 chunks), sea level {SEA}",
        us / chunks as f64,
        us / area.len() as f64 / 1e3
    );
}
