//! Perf bench for the creature crowd draw (ignored):
//! `cargo test --release -p orvale_game --test crowd_bench crowd_bench -- --ignored --nocapture`, and again with
//! `TERRANE_GPU_SKIN=1` for the GPU-skinned path (its CPU side and upload).
use glam::Vec3;
use orvale_core::creatures::look::{glow, rig, LookKey};
use terrane_app::actor::Frame;
use terrane_app::crowd::{draw, Crowd, Figure};
use terrane_core::anim::Pose;

#[test]
#[ignore]
fn crowd_bench() {
    let keys = LookKey::all();
    let rigs: Vec<_> = keys.iter().copied().map(rig).collect();
    let crowd = Crowd::new(&rigs, &glow());
    for (label, dist) in [("near", 6.0f32), ("far", 40.0)] {
        // The hard cap: 48 figures, every look in turn, in a ring in front of the eye.
        let figures: Vec<Figure> = (0..48)
            .map(|i| {
                let a = i as f32 * 0.13;
                Figure {
                    model: i % rigs.len(),
                    pose: Pose::default(),
                    feet: Vec3::new(a.sin() * dist, 60.0, a.cos() * dist + dist),
                    flash: if i % 4 == 0 { 0.5 } else { 0.0 },
                    radius: 0.4,
                    shine: None,
                }
            })
            .collect();
        let mut frame = Frame::default();
        let n = 300;
        let t = std::time::Instant::now();
        for _ in 0..n {
            frame.clear();
            draw(
                &mut frame,
                &crowd,
                &figures,
                Vec3::new(0.0, 61.0, 0.0),
                Vec3::Z,
                |p| Some(p.y),
            );
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        let bytes = frame.world.len() * std::mem::size_of::<terrane_app::actor::Vert>()
            + frame.skinned.len() * std::mem::size_of::<terrane_app::skin::FigureGpu>();
        println!(
            "BENCH crowd {label} (gpu skin {}): {ms:.3} ms/frame, {} verts, {} skinned, upload {:.1} KB/frame",
            terrane_app::skin::on(),
            frame.world.len(),
            frame.skinned.len(),
            bytes as f64 / 1024.0
        );
    }
}
