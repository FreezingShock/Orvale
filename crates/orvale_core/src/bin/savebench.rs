//! Times the player save codec on a realistic player: a full bag, a hotbar, equipment, XP on every stat, press
//! counts, the button ledger and drops. Prints the mean time per call for encoding the body, encoding the whole file
//! (with CRC) and decoding it, and the file size. Run it before and after a change to the save format or the data
//! it holds, and write down the core count and the machine with the numbers.
//!
//! Usage: `cargo run --release -p orvale_core --bin savebench`
use orvale_core::gameplay::{action::Action, data, inventory::Stack, item::Gear, profile::Profile};
use orvale_core::mode::GameMode;
use orvale_core::save::{codec, GroundDrop, Pose, Snapshot};
use std::hint::black_box;
use std::time::Instant;

const ROUNDS: u32 = 2000;

/// A player with every part of the save filled in.
fn player() -> Snapshot {
    let mut profile = Profile::new();
    let keys = [
        "orvale:oak_log",
        "orvale:sap",
        "orvale:stone",
        "orvale:coal",
        "orvale:iron_ore",
        "orvale:wheat",
    ];
    for i in 0..36u32 {
        let _ = profile
            .inventory
            .add_material(keys[(i as usize) % keys.len()], 10 + i);
    }
    let axe = Gear {
        item: "orvale:oak_axe",
        prefix: Some("orvale:swift"),
        enchants: Vec::new(),
    };
    let _ = profile.inventory.add_gear(axe.clone());
    profile.equipment.tools[Action::Chop.index()] = Some(axe);
    profile.hotbar.bind(0, 0);
    profile.hotbar.bind(3, 26);
    profile.hotbar.select(3);
    let xp: Vec<f64> = (0..data::STATS.len())
        .map(|i| 100.0 + i as f64 * 1.25)
        .collect();
    profile.restore_progress(&xp, [12, 340, 5, 0, 77, 9], 4);
    profile.buttons.stats = [3, 1500, 22, 0, 9, 40];
    profile.buttons.skill_xp = [800, 1200, 90, 4, 0, 33];
    profile.buttons.presses = [12, 340, 5, 0, 77, 9];
    let drops = (0..codec::MAX_DROPS)
        .map(|i| GroundDrop {
            stack: Stack::Material {
                key: "orvale:stone",
                count: 1 + i as u32,
            },
            at: [i as f32 * 0.5, 64.0, -3.25],
        })
        .collect();
    Snapshot {
        seed: 2026,
        mode: GameMode::default(),
        pose: Some(Pose {
            eye: [12.5, 70.25, -8.0],
            yaw: 1.2,
            pitch: -0.3,
            flying: false,
        }),
        profile,
        grid: [Some(("orvale:oak_log", 2)), None, None, None],
        drops,
    }
}

/// Mean microseconds per call of `f`, over `ROUNDS` calls.
fn mean_us(mut f: impl FnMut()) -> f64 {
    for _ in 0..50 {
        f();
    }
    let t = Instant::now();
    for _ in 0..ROUNDS {
        f();
    }
    t.elapsed().as_secs_f64() * 1e6 / ROUNDS as f64
}

fn main() {
    let snap = player();
    let bytes = codec::encode(&snap, 1_765_000_000);
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    println!(
        "savebench: {ROUNDS} rounds, {cores} logical cores, file {} bytes",
        bytes.len()
    );
    let body = mean_us(|| {
        black_box(codec::encode_body(black_box(&snap)));
    });
    let whole = mean_us(|| {
        black_box(codec::encode(black_box(&snap), 1_765_000_000));
    });
    let decode = mean_us(|| {
        let d = codec::decode(black_box(&bytes)).expect("the bench save decodes");
        black_box(d.snapshot);
    });
    println!("encode_body  {body:9.2} us");
    println!("encode file  {whole:9.2} us");
    println!("decode file  {decode:9.2} us");
}
