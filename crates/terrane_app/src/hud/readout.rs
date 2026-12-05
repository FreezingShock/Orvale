//! The debug readout in the top left corner. By default it shows the player's coordinates in a plate above the FPS
//! counter. F3 opens a larger panel under the counter with more about the player and the world. The panel opens with
//! an eased motion: it grows, and its rows and dividers come in one after another (`show`, `row_reveal`).
//!
//! The numbers are plain functions (`block_of`, `chunk_of`, `speed`, `coords`, `rows`), so they are tested without a
//! window. The plates use the shared sharp plate style (`menu/plate.rs`). Colours and type sizes come in through
//! `fps::Look`, so this file names no game look. Options > Interface turns the whole readout off (`show_fps`).
use crate::hud::fps::{self, FpsMeter, Look};
use crate::menu::look::body_font;
use crate::menu::plate;
use crate::ram::RamUse;
use egui::{Align2, Context, Id, LayerId, Order, Painter, Pos2, Rect, Stroke, Vec2};
use terrane_core::CS;

/// Gap from the top left corner of the screen to the first plate, in points.
const INSET: f32 = 16.0;
/// Gap between stacked plates and between the plates and the panel, in points.
const STACK_GAP: f32 = 6.0;
/// Padding inside the F3 panel, in points.
const PAD: f32 = 14.0;
/// Height of one row in the F3 panel, in points.
const ROW: f32 = 20.0;
/// Height of a divider between two groups of rows, in points: the line sits in the middle of it.
const DIVIDER: f32 = 9.0;
/// How far a row slides into place as it appears, in points.
const SLIDE: f32 = 6.0;
/// The most a row starts later than the one before it, as a share of the opening (see `row_reveal`).
const STAGGER: f32 = 0.03;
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
    /// The app's resident memory and the machine's total RAM (see `ram::RamMeter`).
    pub ram: RamUse,
    /// The launcher's Memory setting in MiB, or None when the game runs without one (a run from a terminal).
    pub budget_mb: Option<u32>,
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

/// One line of the F3 panel, or the rule between two groups of lines.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    /// A label and its value.
    Line(&'static str, String),
    /// A thin rule between two groups.
    Divider,
}

/// The F3 panel's rows, top to bottom. Lines are grouped (where the player is, what the aim meets, how the game is
/// set up, how it runs), with a divider between groups. The frame time is listed only once a frame is measured.
pub fn rows(info: &Info, meter: &FpsMeter) -> Vec<Row> {
    let line = |label: &'static str, value: String| Row::Line(label, value);
    let b = block_of(info.feet);
    let c = chunk_of(b);
    let target = match &info.target {
        Some(t) => (
            t.name.clone(),
            format!("{} {} {}", t.cell[0], t.cell[1], t.cell[2]),
        ),
        None => ("none".to_string(), "-".to_string()),
    };
    let mut out = vec![
        // Where the player is.
        line("Block", format!("{} {} {}", b[0], b[1], b[2])),
        line("Chunk", format!("{} {} {}", c[0], c[1], c[2])),
        line("Biome", info.biome.unwrap_or("-").to_string()),
        line(
            "Yaw",
            format!("{:.0}°", info.yaw.to_degrees().rem_euclid(360.0)),
        ),
        line("Pitch", format!("{:.0}°", info.pitch.to_degrees())),
        line("Speed", format!("{:.1} blocks/s", speed(info.vel))),
        line("State", info.state.to_string()),
        Row::Divider,
        // What the aim meets.
        line("Target", target.0),
        line("Target cell", target.1),
        Row::Divider,
        // The world and the game's setup.
        line("Mode", info.mode.to_string()),
        line("Season", info.season.to_string()),
        line("Time", info.clock.clone()),
        line("Seed", info.seed.to_string()),
        // The game has no network yet, so there is no round trip to time. Say so rather than show a number.
        line("Ping", "none, no network yet".to_string()),
        line("Version", info.version.clone()),
        Row::Divider,
        // How the game runs.
    ];
    if meter.ready() {
        out.push(line("Frame", format!("{:.1} ms", meter.frame_ms())));
    }
    out.extend([
        line("Draw calls", info.draws.to_string()),
        line("Chunks drawn", info.chunks_drawn.to_string()),
        line("Triangles", format!("{:.2} M", info.triangles_m)),
        line("View distance", format!("{} chunks", info.view_chunks)),
        line(
            "Gen threads",
            if info.worker_threads == 0 {
                "automatic".to_string()
            } else {
                info.worker_threads.to_string()
            },
        ),
        line(
            "World memory",
            format!("{:.1} MiB", info.memory as f64 / (1024.0 * 1024.0)),
        ),
        line("Mesh queue", info.queued.to_string()),
    ]);
    // The app's RAM: what it holds now, against the launcher's budget and against the whole machine.
    out.push(Row::Divider);
    out.extend([
        line("RAM", ram_text(info.ram.process)),
        line("Of budget", budget_text(info.ram.process, info.budget_mb)),
        line("Of system", system_text(info.ram.process, info.ram.total)),
    ]);
    // A trailing divider with nothing after it is noise, so none is kept at the end.
    while out.last() == Some(&Row::Divider) {
        out.pop();
    }
    out
}

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;

/// A count with a comma every three digits: 1234567 becomes "1,234,567".
pub fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let groups: Vec<&str> = digits
        .as_bytes()
        .rchunks(3)
        .rev()
        .map(|g| std::str::from_utf8(g).unwrap_or(""))
        .collect();
    groups.join(",")
}

/// Bytes as MiB, with the GB equivalent: "1,234 MiB (1.21 GB)". GB here is 1024 MiB, the unit the Memory slider uses.
/// "-" when the OS did not report the number.
pub fn ram_text(bytes: u64) -> String {
    if bytes == 0 {
        return "-".to_string();
    }
    format!(
        "{} MiB ({:.2} GB)",
        thousands((bytes + MIB / 2) / MIB),
        bytes as f64 / GIB as f64
    )
}

/// `part` as a share of `whole`, to one decimal place: "30.1%". "-" when the whole is not known.
pub fn percent_text(part: u64, whole: u64) -> String {
    if whole == 0 {
        return "-".to_string();
    }
    format!("{:.1}%", part as f64 / whole as f64 * 100.0)
}

/// The app's RAM against the launcher's Memory budget: "30.1% of 4,096 MiB (4.00 GB)". "not set" with no budget.
pub fn budget_text(process: u64, budget_mb: Option<u32>) -> String {
    match budget_mb {
        Some(mb) if process > 0 => {
            let budget = mb as u64 * MIB;
            format!(
                "{} of {} MiB ({:.2} GB)",
                percent_text(process, budget),
                thousands(mb as u64),
                mb as f64 / 1024.0
            )
        }
        Some(_) => "-".to_string(),
        None => "not set".to_string(),
    }
}

/// The app's RAM against the whole machine: "7.3% of 16.00 GB".
pub fn system_text(process: u64, total: u64) -> String {
    if process == 0 || total == 0 {
        return "-".to_string();
    }
    format!(
        "{} of {:.2} GB",
        percent_text(process, total),
        total as f64 / GIB as f64
    )
}

/// The panel's height with every row in, in points: the padding, the lines and the dividers.
pub fn panel_height(list: &[Row]) -> f32 {
    PAD * 2.0
        + list
            .iter()
            .map(|r| match r {
                Row::Line(..) => ROW,
                Row::Divider => DIVIDER,
            })
            .sum::<f32>()
}

/// Ease-out cubic: fast at the start, slow into place. `t` is clamped to 0 to 1.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// How far row `index` (of `count` rows, dividers included) has come in, from 0 to 1, when the panel is `open` to
/// `p` (0 to 1). Rows start one after another, `STAGGER` apart at most, and the last row lands exactly as the panel
/// finishes, so every row is in at `p` = 1 and none is in at 0.
pub fn row_reveal(index: usize, count: usize, p: f32) -> f32 {
    if count <= 1 {
        return ease_out(p);
    }
    let step = STAGGER.min(0.5 / (count - 1) as f32);
    let window = 1.0 - step * (count - 1) as f32;
    let local = (p - index as f32 * step) / window;
    ease_out(local)
}

/// The temp-data key under which the readout publishes the bottom edge of its lowest top-left plate, in points. Other
/// top-left HUD pieces (the stats sidebar) read it to sit under the readout, including the F3 panel while it animates.
pub const BOTTOM_ID: &str = "hud.top_left_bottom";

/// Publish `bottom` (in points) as the readout's bottom edge for this frame.
fn publish_bottom(ctx: &Context, bottom: f32) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(BOTTOM_ID), bottom));
}

/// Publish that the readout is off: nothing sits in the top left, so a HUD piece below it may sit at the top.
pub fn clear_bottom(ctx: &Context) {
    publish_bottom(ctx, ctx.screen_rect().top());
}

/// Draw the readout for this frame in the top left corner: the coordinates, the FPS plate under them, and the F3
/// panel under that while it is open or opening. Nothing is drawn while the readout is off (the caller checks
/// `fps_shown`).
pub fn show(ctx: &Context, meter: &FpsMeter, look: &Look, info: &Info) {
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("readout")));
    let screen = ctx.screen_rect();
    let left = screen.left() + INSET;
    let mut top = screen.top() + INSET;

    // Each plate is left-aligned and sits under the one before it.
    let mut top_row = |width: f32| -> Rect {
        let r = Rect::from_min_size(Pos2::new(left, top), Vec2::new(width, fps::H));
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

    // The F3 panel, under the FPS plate, while it opens or is open. The readout's bottom edge is the panel's
    // bottom while it is on screen, and the FPS plate's bottom otherwise.
    let mut bottom = top - STACK_GAP;
    if meter.reveal > 0.0 {
        bottom = panel(&painter, left, top, meter.reveal, &rows(info, meter), look);
    }
    publish_bottom(ctx, bottom);
}

/// The F3 panel at `left`, `top`, open to `p` (0 to 1). The panel grows with an eased curve, each row slides up into
/// place and fades in one after another, and the dividers draw outward from their middle. Anything past the grown
/// edge is clipped, so a row never shows outside the panel.
fn panel(painter: &Painter, left: f32, top: f32, p: f32, list: &[Row], look: &Look) -> f32 {
    let grow = ease_out(p);
    let full = panel_height(list);
    let rect = Rect::from_min_size(Pos2::new(left, top), Vec2::new(PANEL_W, full * grow));
    plate::panel(painter, rect, grow);
    let clipped = painter.with_clip_rect(rect);

    let inner_left = rect.left() + PAD;
    let inner_right = rect.right() - PAD;
    let mut y = top + PAD;
    for (i, row) in list.iter().enumerate() {
        let e = row_reveal(i, list.len(), p);
        match row {
            Row::Line(label, value) => {
                let cy = y + ROW * 0.5 - (1.0 - e) * SLIDE;
                plate::text(
                    &clipped,
                    Pos2::new(inner_left, cy),
                    Align2::LEFT_CENTER,
                    label,
                    body_font(ROW_SIZE),
                    look.muted,
                    e,
                );
                plate::text(
                    &clipped,
                    Pos2::new(inner_right, cy),
                    Align2::RIGHT_CENTER,
                    value,
                    body_font(ROW_SIZE),
                    look.numeral,
                    e,
                );
                y += ROW;
            }
            Row::Divider => {
                let mid = y + DIVIDER * 0.5;
                let half = (inner_right - inner_left) * 0.5 * e;
                let cx = (inner_left + inner_right) * 0.5;
                clipped.line_segment(
                    [Pos2::new(cx - half, mid), Pos2::new(cx + half, mid)],
                    Stroke::new(1.0_f32, plate::col(look.muted, 0.35 * e)),
                );
                y += DIVIDER;
            }
        }
    }
    rect.bottom()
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

    /// The labels and values of a list, without its dividers.
    fn lines(list: &[Row]) -> Vec<(&'static str, String)> {
        list.iter()
            .filter_map(|r| match r {
                Row::Line(l, v) => Some((*l, v.clone())),
                Row::Divider => None,
            })
            .collect()
    }

    #[test]
    fn the_frame_row_waits_for_a_measured_frame() {
        let mut meter = FpsMeter::default();
        let i = info([0.5, 47.0, -0.5]);
        let before = lines(&rows(&i, &meter));
        assert!(before.iter().all(|(l, _)| *l != "Frame"));
        assert_eq!(before[0], ("Block", "0 47 -1".to_string()));
        assert_eq!(before[1], ("Chunk", "0 1 -1".to_string()));
        assert!(before.contains(&("Ping", "none, no network yet".to_string())));
        meter.tick(1.0 / 60.0);
        let after = lines(&rows(&i, &meter));
        assert!(after.iter().any(|(l, _)| *l == "Frame"));
        assert_eq!(after.len(), before.len() + 1);
    }

    #[test]
    fn groups_are_split_by_dividers_and_never_end_on_one() {
        let list = rows(&info([0.0, 0.0, 0.0]), &FpsMeter::default());
        let dividers = list.iter().filter(|r| **r == Row::Divider).count();
        assert_eq!(dividers, 4, "five groups, four dividers");
        assert!(matches!(list.last(), Some(Row::Line(..))));
        assert!(matches!(list.first(), Some(Row::Line(..))));
    }

    #[test]
    fn the_panel_height_counts_lines_and_dividers() {
        let list = [
            Row::Line("A", "1".into()),
            Row::Divider,
            Row::Line("B", "2".into()),
        ];
        assert_eq!(panel_height(&list), PAD * 2.0 + ROW * 2.0 + DIVIDER);
    }

    #[test]
    fn every_row_is_in_when_the_panel_is_open_and_none_when_shut() {
        let count = 24;
        for i in 0..count {
            assert_eq!(row_reveal(i, count, 1.0), 1.0, "row {i} open");
            assert_eq!(row_reveal(i, count, 0.0), 0.0, "row {i} shut");
        }
    }

    #[test]
    fn rows_come_in_one_after_another() {
        let count = 24;
        let p = 0.3;
        let first = row_reveal(0, count, p);
        let last = row_reveal(count - 1, count, p);
        assert!(first > last, "the first row leads: {first} vs {last}");
        for i in 1..count {
            assert!(row_reveal(i - 1, count, p) >= row_reveal(i, count, p));
        }
    }

    #[test]
    fn easing_starts_fast_and_ends_at_one() {
        assert_eq!(ease_out(0.0), 0.0);
        assert_eq!(ease_out(1.0), 1.0);
        assert!(
            ease_out(0.5) > 0.5,
            "ease-out is ahead of linear at the midpoint"
        );
        assert_eq!(ease_out(2.0), 1.0);
    }

    #[test]
    fn yaw_is_shown_in_a_full_turn() {
        let mut i = info([0.0, 0.0, 0.0]);
        i.yaw = -std::f32::consts::FRAC_PI_2;
        let list = lines(&rows(&i, &FpsMeter::default()));
        let yaw = list.iter().find(|(l, _)| *l == "Yaw").unwrap();
        assert_eq!(yaw.1, "270°");
    }
}

#[cfg(test)]
mod ram_tests {
    use super::*;

    #[test]
    fn memory_is_shown_in_mib_with_the_gb_equivalent_and_thousands() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1234), "1,234");
        assert_eq!(thousands(1234567), "1,234,567");
        assert_eq!(ram_text(1234 * MIB), "1,234 MiB (1.21 GB)");
        assert_eq!(ram_text(0), "-", "no reading shows a dash, not zero");
    }

    #[test]
    fn the_budget_and_the_system_each_show_a_share() {
        assert_eq!(
            budget_text(1234 * MIB, Some(4096)),
            "30.1% of 4,096 MiB (4.00 GB)"
        );
        assert_eq!(budget_text(1234 * MIB, None), "not set");
        assert_eq!(budget_text(0, Some(4096)), "-");
        assert_eq!(system_text(1200 * MIB, 16 * GIB), "7.3% of 16.00 GB");
        assert_eq!(system_text(0, 16 * GIB), "-");
    }

    #[test]
    fn the_ram_group_sits_after_the_run_rows_behind_a_divider() {
        let info = Info {
            ram: RamUse {
                process: 1234 * MIB,
                total: 16 * GIB,
            },
            budget_mb: Some(4096),
            ..Info::default()
        };
        let meter = FpsMeter::default();
        let list = rows(&info, &meter);
        let at = list
            .iter()
            .position(|r| matches!(r, Row::Line("RAM", _)))
            .expect("a RAM row");
        assert_eq!(list[at - 1], Row::Divider);
        assert!(matches!(&list[at], Row::Line(_, v) if v == "1,234 MiB (1.21 GB)"));
        assert!(
            matches!(&list[at + 1], Row::Line("Of budget", v) if v == "30.1% of 4,096 MiB (4.00 GB)")
        );
        assert!(matches!(&list[at + 2], Row::Line("Of system", v) if v == "7.5% of 16.00 GB"));
    }
}
