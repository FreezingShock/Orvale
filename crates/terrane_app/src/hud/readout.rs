//! The debug readout in the top right corner. By default it shows the player's coordinates in a plate above the FPS
//! counter. F3 opens a larger panel under the counter with more about the player and the world.
//!
//! The numbers are plain functions (`block_of`, `chunk_of`, `speed`, `coords`, `rows`), so they are tested without a
//! window. The plates use the shared sharp plate style (`menu/plate.rs`). Colours and type sizes come in through
//! `fps::Look`, so this file names no game look. Options > Interface turns the whole readout off (`show_fps`).
use crate::hud::fps::{self, FpsMeter, Look};
use crate::menu::look::body_font;
use crate::menu::plate;
use egui::{Align2, Context, Id, LayerId, Order, Pos2, Rect, Vec2};
use terrane_core::CS;

/// Gap from the top right corner of the screen to the first plate, in points.
const INSET: f32 = 16.0;
/// Gap between stacked plates and between the plates and the panel, in points.
const STACK_GAP: f32 = 6.0;
/// Padding inside the F3 panel, in points.
const PAD: f32 = 16.0;
/// Height of one row in the F3 panel, in points.
const ROW: f32 = 22.0;
/// Width of the F3 panel, in points.
const PANEL_W: f32 = 300.0;
/// Size of the coordinate text and the panel's rows, in points.
const COORD_SIZE: f32 = 15.0;
const ROW_SIZE: f32 = 14.0;
/// Gap between a coordinate's letter and its number, and between coordinates, in points.
const GAP: f32 = 6.0;

/// The block the aim meets: its cell, its id in the block table and its name. The game looks the name up.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Target {
    pub cell: [i32; 3],
    pub id: u8,
    pub name: String,
}

/// What the readout shows. The app fills it in, a few times a second (`chat_keys.rs`), not every frame.
#[derive(Clone, Debug, Default)]
pub struct Info {
    /// The player's feet, in blocks.
    pub feet: [f32; 3],
    /// The player's velocity, in blocks per second.
    pub vel: [f32; 3],
    /// Facing, in radians, as the player keeps it.
    pub yaw: f32,
    /// Looking up (positive) or down, in radians.
    pub pitch: f32,
    /// What the body is doing, from `state`.
    pub state: &'static str,
    /// The game mode's name.
    pub mode: &'static str,
    /// The season's name.
    pub season: &'static str,
    /// The clock, like "3:20 PM".
    pub clock: String,
    /// The world's seed.
    pub seed: u64,
    /// The block the aim meets, or None.
    pub target: Option<Target>,
    /// Draw calls in the last frame.
    pub draws: u32,
    /// Chunks the renderer holds for drawing.
    pub chunks_drawn: usize,
    /// Triangles in the last frame, in millions.
    pub triangles_m: f32,
    /// The view distance, in chunks.
    pub view_chunks: i32,
    /// Generation threads from the settings. 0 means automatic.
    pub worker_threads: u8,
    /// The game version label.
    pub version: String,
    /// The biome under the eye, by its name, or None before the world thread has reported one.
    pub biome: Option<&'static str>,
    /// The world's memory, in bytes.
    pub memory: usize,
    /// Chunks waiting to be meshed.
    pub queued: usize,
}

/// The block cell a point is in: the floor on each axis.
pub fn block_of(p: [f32; 3]) -> [i32; 3] {
    p.map(|v| v.floor() as i32)
}

/// The chunk a block is in. Chunks are `CS` blocks wide, and blocks below zero fall in negative chunks.
pub fn chunk_of(b: [i32; 3]) -> [i32; 3] {
    let cs = CS as i32;
    b.map(|v| v.div_euclid(cs))
}

/// Horizontal speed, in blocks per second. The height is left out: falling fast is not "moving" for this readout.
pub fn speed(vel: [f32; 3]) -> f32 {
    (vel[0] * vel[0] + vel[2] * vel[2]).sqrt()
}

/// What the body is doing. Flying wins over water, and water over ground.
pub fn state(fly: bool, in_water: bool, on_ground: bool) -> &'static str {
    if fly {
        "Flying"
    } else if in_water {
        "In water"
    } else if on_ground {
        "On ground"
    } else {
        "In the air"
    }
}

/// The three coordinates with one decimal place. A value that rounds to zero is shown as "0.0", never "-0.0".
pub fn coords(feet: [f32; 3]) -> [String; 3] {
    feet.map(|v| {
        let r = (v * 10.0).round() / 10.0;
        let r = if r == 0.0 { 0.0 } else { r };
        format!("{r:.1}")
    })
}

/// The F3 panel's rows, top to bottom: a label and its value. The frame time is listed only once a frame is measured.
pub fn rows(info: &Info, meter: &FpsMeter) -> Vec<(&'static str, String)> {
    let b = block_of(info.feet);
    let c = chunk_of(b);
    let mut out = vec![
        ("Block", format!("{} {} {}", b[0], b[1], b[2])),
        ("Chunk", format!("{} {} {}", c[0], c[1], c[2])),
        (
            "Yaw",
            format!("{:.0}°", info.yaw.to_degrees().rem_euclid(360.0)),
        ),
        ("Pitch", format!("{:.0}°", info.pitch.to_degrees())),
        ("Speed", format!("{:.1} blocks/s", speed(info.vel))),
        ("State", info.state.to_string()),
        ("Mode", info.mode.to_string()),
        ("Season", info.season.to_string()),
        ("Time", info.clock.clone()),
        ("Seed", info.seed.to_string()),
        // The game has no network yet, so there is no round trip to time. Say so rather than show a number.
        ("Ping", "none, no network yet".to_string()),
        (
            "Target",
            match &info.target {
                Some(t) => format!("{} (id {})", t.name, t.id),
                None => "none".to_string(),
            },
        ),
        (
            "Target cell",
            match &info.target {
                Some(t) => format!("{} {} {}", t.cell[0], t.cell[1], t.cell[2]),
                None => "-".to_string(),
            },
        ),
        ("Draw calls", info.draws.to_string()),
        ("Chunks drawn", info.chunks_drawn.to_string()),
        ("Triangles", format!("{:.2} M", info.triangles_m)),
        ("View distance", format!("{} chunks", info.view_chunks)),
        (
            "Gen threads",
            if info.worker_threads == 0 {
                "automatic".to_string()
            } else {
                info.worker_threads.to_string()
            },
        ),
        ("Biome", info.biome.unwrap_or("-").to_string()),
        (
            "World memory",
            format!("{:.1} MiB", info.memory as f64 / (1024.0 * 1024.0)),
        ),
        ("Mesh queue", info.queued.to_string()),
        ("Version", info.version.clone()),
    ];
    if meter.ready() {
        out.push(("Frame", format!("{:.1} ms", meter.frame_ms())));
    }
    out
}

/// Draw the readout for this frame in the top right corner: the coordinates, the FPS plate under them, and the F3
/// panel under that when it is open. Nothing is drawn while the readout is off (the caller checks `fps_shown`).
pub fn show(ctx: &Context, meter: &FpsMeter, look: &Look, info: &Info) {
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("readout")));
    let screen = ctx.screen_rect();
    let right = screen.right() - INSET;
    let mut top = screen.top() + INSET;

    // Each plate is right-aligned and sits under the one before it.
    let mut top_row = |width: f32| -> Rect {
        let r = Rect::from_min_size(Pos2::new(right - width, top), Vec2::new(width, fps::H));
        top += fps::H + STACK_GAP;
        r
    };

    // The coordinates plate. Each value has a fixed slot, so the plate's width does not change as the numbers do.
    let font = body_font(COORD_SIZE);
    let [x, y, z] = coords(info.feet);
    let letter_w = plate::measure(&painter, "X", font.clone());
    let slot = plate::measure(&painter, "-000.0", font.clone());
    let pair = letter_w + GAP + slot;
    let width = PAD * 2.0 + pair * 3.0 + GAP * 4.0;
    let r = top_row(width);
    plate::panel(&painter, r, 1.0);
    let mut px = r.left() + PAD;
    for (letter, value) in [("X", x), ("Y", y), ("Z", z)] {
        plate::text(
            &painter,
            Pos2::new(px, r.center().y),
            Align2::LEFT_CENTER,
            letter,
            font.clone(),
            look.muted,
            1.0,
        );
        plate::text(
            &painter,
            Pos2::new(px + letter_w + GAP, r.center().y),
            Align2::LEFT_CENTER,
            &value,
            font.clone(),
            look.numeral,
            1.0,
        );
        px += pair + GAP * 2.0;
    }

    // The FPS plate, under the coordinates.
    let fps_w = fps::plate_width(&painter, look);
    let r = top_row(fps_w);
    fps::paint(&painter, r, meter, look);

    // The F3 panel, under the FPS plate.
    if meter.expanded {
        let list = rows(info, meter);
        let h = PAD * 2.0 + ROW * list.len() as f32;
        let r = Rect::from_min_size(Pos2::new(right - PANEL_W, top), Vec2::new(PANEL_W, h));
        plate::panel(&painter, r, 1.0);
        for (i, (label, value)) in list.iter().enumerate() {
            let cy = r.top() + PAD + ROW * (i as f32 + 0.5);
            plate::text(
                &painter,
                Pos2::new(r.left() + PAD, cy),
                Align2::LEFT_CENTER,
                label,
                body_font(ROW_SIZE),
                look.muted,
                1.0,
            );
            plate::text(
                &painter,
                Pos2::new(r.right() - PAD, cy),
                Align2::RIGHT_CENTER,
                value,
                body_font(ROW_SIZE),
                look.numeral,
                1.0,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(feet: [f32; 3]) -> Info {
        Info {
            feet,
            vel: [0.0, 0.0, 0.0],
            yaw: 0.0,
            pitch: 0.0,
            state: "On ground",
            mode: "Survival",
            season: "Autumn",
            clock: "3:20 PM".into(),
            seed: 2026,
            ..Default::default()
        }
    }

    #[test]
    fn a_point_is_in_the_block_below_and_behind_its_floor() {
        assert_eq!(block_of([-0.5, 47.0, 3.9]), [-1, 47, 3]);
        assert_eq!(block_of([0.0, 0.99, -0.01]), [0, 0, -1]);
    }

    #[test]
    fn chunks_are_cs_wide_and_negative_blocks_fall_below_zero() {
        let cs = CS as i32;
        assert_eq!(chunk_of([0, 0, 0]), [0, 0, 0]);
        assert_eq!(chunk_of([cs - 1, 0, cs]), [0, 0, 1]);
        assert_eq!(chunk_of([-1, 0, -cs]), [-1, 0, -1]);
        assert_eq!(chunk_of([-cs - 1, 0, 0]), [-2, 0, 0]);
    }

    #[test]
    fn speed_ignores_height() {
        assert!((speed([3.0, -10.0, 4.0]) - 5.0).abs() < 1e-6);
        assert_eq!(speed([0.0, 7.0, 0.0]), 0.0);
    }

    #[test]
    fn the_body_state_prefers_flight_then_water_then_ground() {
        assert_eq!(state(true, true, true), "Flying");
        assert_eq!(state(false, true, true), "In water");
        assert_eq!(state(false, false, true), "On ground");
        assert_eq!(state(false, false, false), "In the air");
    }

    #[test]
    fn coordinates_have_one_decimal_and_no_negative_zero() {
        assert_eq!(coords([1.26, -0.04, 3.0]), ["1.3", "0.0", "3.0"]);
        assert_eq!(coords([-12.34, 47.0, -0.2]), ["-12.3", "47.0", "-0.2"]);
    }

    #[test]
    fn the_frame_row_waits_for_a_measured_frame() {
        let mut meter = FpsMeter::default();
        let i = info([0.5, 47.0, -0.5]);
        let before = rows(&i, &meter);
        assert!(before.iter().all(|(l, _)| *l != "Frame"));
        assert_eq!(before[0], ("Block", "0 47 -1".to_string()));
        assert_eq!(before[1], ("Chunk", "0 1 -1".to_string()));
        assert!(before.contains(&("Ping", "none, no network yet".to_string())));
        meter.tick(1.0 / 60.0);
        let after = rows(&i, &meter);
        assert_eq!(after.last().map(|(l, _)| *l), Some("Frame"));
        assert_eq!(after.len(), before.len() + 1);
    }

    #[test]
    fn yaw_is_shown_in_a_full_turn() {
        let mut i = info([0.0, 0.0, 0.0]);
        i.yaw = -std::f32::consts::FRAC_PI_2;
        let list = rows(&i, &FpsMeter::default());
        let yaw = list.iter().find(|(l, _)| *l == "Yaw").unwrap();
        assert_eq!(yaw.1, "270°");
    }
}
