//! The debug readout in the top left corner. By default it shows the player's coordinates in a plate above the FPS
//! counter. F3 opens a larger panel under the counter with more about the player and the world. The panel opens with
//! an eased motion: it grows, and its rows and dividers come in one after another (`show`, `motion::stagger`).
//!
//! The numbers are plain functions (`block_of`, `chunk_of`, `speed`, `coords`, `rows`), so they are tested without a
//! window. The plates use the shared sharp plate style (`menu/plate.rs`). Colours and type sizes come in through
//! `fps::Look`, so this file names no game look. Options > Interface turns the whole readout off (`show_fps`).
//! The debug plate in the top left corner. By default it shows the player's coordinates in a plate above the FPS
//! plate. F3 steps the FPS plate through three presets (`fps::Preset`): the plate alone, a compact card, and the full
//! panel. The card and the panel are the plate itself growing downward, one panel with the FPS row as its header, not
//! a second plate under it. The plate eases wider and taller as the preset changes, and the rows come in one after
//! another (`show`, `motion::stagger`).
//!
//! What the card and the panel list is built as a `Layout`: sections of lines in one or two columns, made from an
//! `Info` four times a second and whenever the preset changes, and not every frame. A frame only paints it. The
//! numbers are plain functions (`block_of`, `chunk_of`, `speed`, `coords`, `Layout::build`), so they are tested without a
//! window. The plates use the shared sharp plate style (`menu/plate.rs`). Colours and type sizes come in through
//! `fps::Look`, so this file names no game look. Options > Interface turns the whole readout off (`show_fps`).
use crate::hud::fps::{self, FpsMeter, Look, Preset};
use crate::hud::frame_graph::{self, BARS, GOOD_MS, SCALES, SCALE_NAMES, SLOW_MS};
use crate::menu::look::{body_font, display_font};
use crate::menu::plate;
use crate::ram::RamUse;
use egui::{Align2, Context, Id, LayerId, Mesh, Order, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use terrane_core::block::BlockId;
use terrane_core::CS;
use terrane_ui::motion;

/// Gap from the top left corner of the screen to the first plate, in points.
const INSET: f32 = 16.0;
/// Gap between stacked plates, in points.
const STACK_GAP: f32 = 6.0;
/// Padding at the sides of the open plate, in points.
const PAD: f32 = 14.0;
/// Space between the header row and the first section, and under the last row, in points.
const PAD_TOP: f32 = 4.0;
const PAD_BOTTOM: f32 = 12.0;
/// Height of one line, in points.
const ROW: f32 = 20.0;
/// Height of a section's title row, in points. The title sits low in it, so a section has air above it.
const SECTION: f32 = 30.0;
/// Height of the frame-time graph row, in points. The graph itself is eight points shorter.
const GRAPH: f32 = 70.0;
/// How far a row slides into place as it appears, in points.
const SLIDE: f32 = 6.0;
/// Width of one column, in points.
const COL_W: f32 = 276.0;
/// Size of the coordinate text, the lines and the section titles, in points.
const COORD_SIZE: f32 = 15.0;
const ROW_SIZE: f32 = 14.0;
const TITLE_SIZE: f32 = 13.0;
/// Gap between a coordinate's letter and its number, and between coordinates, in points.
const GAP: f32 = 6.0;
/// The longest adapter name drawn, in characters. A longer one is cut with an ellipsis.
const ADAPTER_CHARS: usize = 34;
/// How fast the open plate eases to a new size, per second. Higher is quicker.
const SIZE_RATE: f32 = 14.0;

/// The block the aim meets: its cell, its id in the block table and its name. The game looks the name up.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Target {
    pub cell: [i32; 3],
    pub id: BlockId,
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
    /// Milliseconds the GPU spent on the last frame's passes, or None before the first reading or without a timer.
    pub gpu_ms: Option<f32>,
    /// True when the GPU timer exists (`TERRANE_GPU_TIME=f3` or `1`, on an adapter with timestamp queries), so `gpu_ms` will arrive.
    pub gpu_timer: bool,
    /// How light the sky is, 0 (deep night) to 1 (full day).
    pub daylight: f32,
    /// Chunks the world holds in memory.
    pub chunks_loaded: usize,
    /// Logical cores, and the threads the mesher uses.
    pub cores: usize,
    pub mesh_threads: usize,
    /// The graphics adapter's name, such as "NVIDIA GeForce RTX 3060 Ti", and the backend it runs on, such as "Vulkan".
    pub adapter: String,
    pub backend: String,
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

/// One row of the open plate.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    /// A section's title, such as "WORLD".
    Section(&'static str),
    /// A label and its value.
    Line(&'static str, String),
    /// The frame-time graph. It draws from the meter's history every frame, so it holds no data.
    Graph,
}

impl Row {
    fn height(&self) -> f32 {
        match self {
            Row::Section(_) => SECTION,
            Row::Line(..) => ROW,
            Row::Graph => GRAPH,
        }
    }
}

/// The rows' total height, in points.
fn column_height(rows: &[Row]) -> f32 {
    rows.iter().map(Row::height).sum()
}

/// `s` cut to `max` characters, with an ellipsis where it was cut.
pub fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
    out.push('\u{2026}');
    out
}

/// What the open plate lists, and how big it is drawn. Built from an `Info` and the meter by `build`, painted by
/// `show`, and eased to its preset's size by `step`.
pub struct Layout {
    /// The preset the rows were built for. The rows stay while the plate closes, so they can fade out.
    pub built_for: Preset,
    /// The rows of each column. The second column is empty except in the full preset.
    pub cols: [Vec<Row>; 2],
    /// The size the open plate is drawn at now, in points, under the header row. It eases toward `target_size`.
    size: Vec2,
    /// The app clock at the last `step`.
    last_step: Option<f32>,
}

impl Default for Layout {
    fn default() -> Self {
        Layout {
            built_for: Preset::Fps,
            cols: [Vec::new(), Vec::new()],
            size: Vec2::ZERO,
            last_step: None,
        }
    }
}

impl Layout {
    /// Rebuild the rows for `preset` from `info` and the meter's readings. The plate alone has no rows, so this
    /// leaves the old ones for the closing motion to fade.
    pub fn build(&mut self, preset: Preset, info: &Info, meter: &FpsMeter) {
        if preset == Preset::Fps {
            return;
        }
        self.built_for = preset;
        let full = preset == Preset::Full;
        let [left, right] = &mut self.cols;
        left.clear();
        right.clear();
        let line = |label: &'static str, value: String| Row::Line(label, value);
        let b = block_of(info.feet);
        let c = chunk_of(b);
        let gpu = match (info.gpu_ms, info.gpu_timer) {
            (Some(ms), _) => format!("{ms:.1} ms"),
            // The timer starts with the plate; the first reading takes a frame or two.
            (None, true) => "-".to_string(),
            (None, false) => "off, TERRANE_GPU_TIME=f3".to_string(),
        };
        // Under ten frames a second a whole number hides the change, so it gets a decimal.
        let low = match meter.stats.low_fps {
            f if f <= 0.0 => "-".to_string(),
            f if f < 10.0 => format!("{f:.1} fps"),
            f => format!("{f:.0} fps"),
        };

        // Performance: the frame-time graph and what a frame costs.
        left.push(Row::Section("FRAME TIME"));
        left.push(Row::Graph);
        left.push(line("1% low", low));
        if full {
            left.push(line("Worst", format!("{:.1} ms", meter.stats.worst_ms)));
        }
        left.push(line("CPU", format!("{:.1} ms", meter.cpu_ms())));
        left.push(line("GPU", gpu));
        if full {
            left.push(line("Display wait", format!("{:.1} ms", meter.wait_ms())));
        }

        let chunks = format!(
            "{} drawn, {} loaded",
            info.chunks_drawn,
            thousands(info.chunks_loaded as u64)
        );
        if !full {
            // The compact card: where the player is in the world and what the world is doing.
            left.push(Row::Section("WORLD"));
            left.push(line("Biome", info.biome.unwrap_or("-").to_string()));
            left.push(line("Chunk", format!("{} {} {}", c[0], c[1], c[2])));
            left.push(line("Chunks", chunks));
            left.push(line("Mesh queue", info.queued.to_string()));
            return;
        }

        // The full panel. The left column goes on with the world, the right holds the aim, the renderer and the machine.
        left.push(Row::Section("WORLD"));
        left.push(line("Block", format!("{} {} {}", b[0], b[1], b[2])));
        left.push(line("Chunk", format!("{} {} {}", c[0], c[1], c[2])));
        left.push(line("Biome", info.biome.unwrap_or("-").to_string()));
        left.push(line(
            "Yaw / pitch",
            format!(
                "{:.0}\u{b0} / {:.0}\u{b0}",
                info.yaw.to_degrees().rem_euclid(360.0),
                info.pitch.to_degrees()
            ),
        ));
        left.push(line("Speed", format!("{:.1} blocks/s", speed(info.vel))));
        left.push(line("State", info.state.to_string()));
        left.push(line("Daylight", format!("{:.0}%", info.daylight * 100.0)));
        left.push(line("Date", format!("{}, {}", info.season, info.clock)));
        left.push(line("Mode", info.mode.to_string()));
        left.push(line("Seed", info.seed.to_string()));

        let target = match &info.target {
            Some(t) => (
                t.name.clone(),
                format!("{} {} {}", t.cell[0], t.cell[1], t.cell[2]),
            ),
            None => ("none".to_string(), "-".to_string()),
        };
        right.push(Row::Section("TARGET"));
        right.push(line("Block", target.0));
        right.push(line("Cell", target.1));

        right.push(Row::Section("RENDER"));
        right.push(line("Triangles", format!("{:.2} M", info.triangles_m)));
        right.push(line("Draw calls", info.draws.to_string()));
        right.push(line("Chunks", chunks));
        right.push(line("Mesh queue", info.queued.to_string()));
        right.push(line(
            "View distance",
            format!("{} chunks", info.view_chunks),
        ));

        right.push(Row::Section("SYSTEM"));
        right.push(line("RAM", ram_text(info.ram.process)));
        right.push(line(
            "Of budget",
            budget_text(info.ram.process, info.budget_mb),
        ));
        right.push(line(
            "Of system",
            system_text(info.ram.process, info.ram.total),
        ));
        right.push(line(
            "World memory",
            format!("{:.1} MiB", info.memory as f64 / (1024.0 * 1024.0)),
        ));
        right.push(line(
            "Threads",
            format!(
                "{} cores, mesh {}, gen {}",
                info.cores,
                info.mesh_threads,
                if info.worker_threads == 0 {
                    "auto".to_string()
                } else {
                    info.worker_threads.to_string()
                }
            ),
        ));
        right.push(line("GPU", clip(&info.adapter, ADAPTER_CHARS)));
        right.push(line("Backend", info.backend.clone()));
        right.push(line("Version", info.version.clone()));
    }

    /// How many rows there are, for the staggered entrance.
    pub fn count(&self) -> usize {
        self.cols[0].len() + self.cols[1].len()
    }

    /// The size the open plate wants under its header row: wide enough for its columns and tall enough for the
    /// taller one, with the padding.
    pub fn target_size(&self) -> Vec2 {
        let cols = if self.built_for == Preset::Full {
            2.0
        } else {
            1.0
        };
        let h = column_height(&self.cols[0]).max(column_height(&self.cols[1]));
        Vec2::new(
            COL_W * cols + PAD * (cols + 1.0),
            if h > 0.0 {
                h + PAD_TOP + PAD_BOTTOM
            } else {
                0.0
            },
        )
    }

    /// The size the open plate is drawn at now.
    pub fn size(&self) -> Vec2 {
        self.size
    }

    /// Ease the drawn size toward the preset's size, at `now` (seconds on the app clock). While the plate is shut
    /// (`fresh`) or in a capture (`snap`) it takes the size at once, so it opens at the right size and a picture
    /// shows the settled plate. A long gap counts as a tenth of a second at most.
    pub fn step(&mut self, now: f32, fresh: bool, snap: bool) {
        let dt = self.last_step.map_or(0.0, |t| (now - t).clamp(0.0, 0.1));
        self.last_step = Some(now);
        // The plate alone has no rows: keep the size while it closes.
        if self.built_for == Preset::Fps && self.cols[0].is_empty() {
            return;
        }
        let want = self.target_size();
        if fresh || snap {
            self.size = want;
            return;
        }
        let k = 1.0 - (-SIZE_RATE * dt).exp();
        self.size += (want - self.size) * k;
        if (want - self.size).abs().max_elem() < 0.25 {
            self.size = want;
        }
    }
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

/// The temp-data key under which the readout publishes the bottom edge of its lowest top-left plate, in points. Other
/// top-left HUD pieces (the stats sidebar) read it to sit under the readout, including the F3 panel while it animates.
pub const BOTTOM_ID: &str = "hud.top_left_bottom";

/// Publish `bottom` (in points) as the readout's bottom edge for this frame.
fn publish_bottom(ctx: &Context, bottom: f32) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(BOTTOM_ID), bottom));
}

/// Publish that the readout is off: nothing sits in the top left, so a HUD piece below it may sit at the top.
pub fn clear_bottom(ctx: &Context) {
    publish_bottom(ctx, ctx.content_rect().top());
}

/// Draw the readout for this frame in the top left corner: the coordinates, and under them the FPS plate. While a
/// preset opens the plate, it is the same panel growing downward: the FPS row stays at its top and the sections
/// come in below it. Nothing is drawn while the readout is off (the caller checks `fps_shown`).
pub fn show(ctx: &Context, meter: &FpsMeter, layout: &Layout, look: &Look, info: &Info) {
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("readout")));
    let screen = ctx.content_rect();
    let left = screen.left() + INSET;
    let mut top = screen.top() + INSET;

    // The coordinates plate. Each value has a fixed slot, so the plate's width does not change as the numbers do.
    let font = body_font(COORD_SIZE);
    let [x, y, z] = coords(info.feet);
    let letter_w = plate::measure(&painter, "X", font.clone());
    let slot = plate::measure(&painter, "-000.0", font.clone());
    let pair = letter_w + GAP + slot;
    let width = PAD * 2.0 + pair * 3.0 + GAP * 4.0;
    let r = Rect::from_min_size(Pos2::new(left, top), Vec2::new(width, fps::H));
    top += fps::H + STACK_GAP;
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

    // The FPS plate. Its size runs from the bare plate to the open one with the reveal.
    let p = meter.reveal.linear();
    let grow = motion::out_cubic(p);
    let fps_w = fps::plate_width(&painter, look);
    let open = layout.size();
    let w = fps_w + (open.x.max(fps_w) - fps_w) * grow;
    let rect = Rect::from_min_size(Pos2::new(left, top), Vec2::new(w, fps::H + open.y * grow));
    if meter.ready() {
        plate::panel(&painter, rect, 1.0);
        let head = Rect::from_min_size(rect.min, Vec2::new(w, fps::H));
        fps::paint_header(&painter, head, meter, look, p);
        if p > 0.0 {
            // The rule under the header, then the sections, clipped to the plate while it grows.
            let clipped = painter.with_clip_rect(rect);
            let inner = Rect::from_min_max(
                Pos2::new(rect.left() + PAD, head.bottom()),
                Pos2::new(rect.right() - PAD, rect.bottom()),
            );
            clipped.line_segment(
                [inner.left_top(), inner.right_top()],
                Stroke::new(1.0_f32, plate::col(look.muted, 0.35 * grow)),
            );
            sections(&clipped, inner.left_top(), p, layout, meter, look);
        }
    }
    publish_bottom(ctx, rect.bottom());
}

/// The open plate's columns, from `origin` (the left end of the rule under the header), at open fraction `p`.
/// Each row slides up into place and fades in one after another.
fn sections(
    painter: &Painter,
    origin: Pos2,
    p: f32,
    layout: &Layout,
    meter: &FpsMeter,
    look: &Look,
) {
    let count = layout.count();
    let mut index = 0;
    for (ci, rows) in layout.cols.iter().enumerate() {
        let x0 = origin.x + ci as f32 * (COL_W + PAD);
        let x1 = x0 + COL_W;
        let mut y = origin.y + PAD_TOP;
        for row in rows {
            let e = motion::stagger(index, count, p);
            index += 1;
            let h = row.height();
            let slide = (1.0 - e) * SLIDE;
            match row {
                Row::Section(title) => {
                    let cy = y + h - 10.0 - slide;
                    let r = plate::text(
                        painter,
                        Pos2::new(x0, cy),
                        Align2::LEFT_CENTER,
                        title,
                        display_font(TITLE_SIZE),
                        look.accent,
                        e,
                    );
                    // A rule runs from the title to the column's edge, growing outward from the title.
                    let from = r.right() + 8.0;
                    painter.line_segment(
                        [Pos2::new(from, cy), Pos2::new(from + (x1 - from) * e, cy)],
                        Stroke::new(1.0_f32, plate::col(look.muted, 0.3 * e)),
                    );
                }
                Row::Line(label, value) => {
                    let cy = y + h * 0.5 - slide;
                    plate::text(
                        painter,
                        Pos2::new(x0, cy),
                        Align2::LEFT_CENTER,
                        label,
                        body_font(ROW_SIZE),
                        look.muted,
                        e,
                    );
                    plate::text(
                        painter,
                        Pos2::new(x1, cy),
                        Align2::RIGHT_CENTER,
                        value,
                        body_font(ROW_SIZE),
                        look.numeral,
                        e,
                    );
                }
                Row::Graph => {
                    let r = Rect::from_min_max(
                        Pos2::new(x0, y + 4.0 - slide),
                        Pos2::new(x1, y + h - 4.0 - slide),
                    );
                    graph(painter, r, meter, look, e);
                }
            }
            y += h;
        }
    }
    // In the full preset a rule stands between the columns.
    if layout.built_for == Preset::Full && !layout.cols[1].is_empty() {
        let x = origin.x + COL_W + PAD * 0.5;
        let e = motion::stagger(0, count, p);
        painter.line_segment(
            [
                Pos2::new(x, origin.y + PAD_TOP + 4.0),
                Pos2::new(x, origin.y + layout.size().y - PAD_BOTTOM),
            ],
            Stroke::new(1.0_f32, plate::col(look.muted, 0.2 * e)),
        );
    }
}

/// The frame-time graph in `r`: one bar per frame, the newest on the right, each coloured by how the frame ran. Two
/// guide lines mark 60 and 30 fps when the scale reaches them, and the scale is named in the corner. All the bars
/// are one mesh. At `fade` below one the whole graph fades with its row.
fn graph(painter: &Painter, r: Rect, meter: &FpsMeter, look: &Look, fade: f32) {
    let scale = meter.history.scale_index();
    let top_ms = SCALES[scale];
    let bar_w = r.width() / BARS as f32;
    // The bars fill from the right, so a ring that is still filling grows in from the newest side.
    let n = meter.history.len().min(BARS);
    let mut mesh = Mesh::default();
    mesh.reserve_vertices(n * 4);
    mesh.reserve_triangles(n * 2);
    let mut x = r.right() - n as f32 * bar_w;
    for ms in meter.history.bars() {
        let h = (ms / top_ms).clamp(0.0, 1.0) * r.height();
        let colour = match frame_graph::grade(ms) {
            0 => look.good,
            1 => look.slow,
            _ => look.hitch,
        };
        let bar = Rect::from_min_max(
            Pos2::new(x, r.bottom() - h.max(1.0)),
            Pos2::new(x + bar_w, r.bottom()),
        );
        mesh.add_colored_rect(bar, plate::col(colour, 0.9 * fade));
        x += bar_w;
    }
    painter.add(Shape::mesh(mesh));
    for guide in [GOOD_MS, SLOW_MS] {
        if guide < top_ms {
            let y = r.bottom() - guide / top_ms * r.height();
            painter.line_segment(
                [Pos2::new(r.left(), y), Pos2::new(r.right(), y)],
                Stroke::new(1.0_f32, plate::col(look.muted, 0.22 * fade)),
            );
        }
    }
    painter.line_segment(
        [r.left_bottom(), r.right_bottom()],
        Stroke::new(1.0_f32, plate::col(look.muted, 0.4 * fade)),
    );
    plate::text(
        painter,
        Pos2::new(r.right() - 2.0, r.top() + 1.0),
        Align2::RIGHT_TOP,
        SCALE_NAMES[scale],
        body_font(ROW_SIZE),
        look.faint,
        fade,
    );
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
            cores: 24,
            mesh_threads: 16,
            adapter: "Test GPU".into(),
            backend: "Vulkan".into(),
            ..Default::default()
        }
    }

    fn built(preset: Preset, i: &Info) -> Layout {
        let mut l = Layout::default();
        l.build(preset, i, &FpsMeter::default());
        l
    }

    /// The labels and values of a layout, columns in order, without titles or the graph.
    fn lines(l: &Layout) -> Vec<(&'static str, String)> {
        l.cols
            .iter()
            .flatten()
            .filter_map(|r| match r {
                Row::Line(l, v) => Some((*l, v.clone())),
                _ => None,
            })
            .collect()
    }

    fn titles(l: &Layout) -> Vec<&'static str> {
        l.cols
            .iter()
            .flatten()
            .filter_map(|r| match r {
                Row::Section(t) => Some(*t),
                _ => None,
            })
            .collect()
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
    fn the_plate_alone_builds_no_rows_and_keeps_old_ones() {
        let i = info([0.5, 47.0, -0.5]);
        let mut l = built(Preset::Compact, &i);
        let before = l.cols[0].clone();
        assert!(!before.is_empty());
        l.build(Preset::Fps, &i, &FpsMeter::default());
        assert_eq!(l.cols[0], before, "rows stay while the plate closes");
        assert_eq!(l.built_for, Preset::Compact);
        assert!(built(Preset::Fps, &i).cols[0].is_empty());
    }

    #[test]
    fn compact_is_one_column_and_a_subset_of_full() {
        let i = info([0.5, 47.0, -0.5]);
        let compact = built(Preset::Compact, &i);
        let full = built(Preset::Full, &i);
        assert!(compact.cols[1].is_empty(), "compact has one column");
        assert!(!full.cols[1].is_empty(), "full has two");
        assert_eq!(titles(&compact), ["FRAME TIME", "WORLD"]);
        assert_eq!(
            titles(&full),
            ["FRAME TIME", "WORLD", "TARGET", "RENDER", "SYSTEM"]
        );
        assert!(compact.count() < full.count());
        let full_labels: Vec<&str> = lines(&full).iter().map(|(l, _)| *l).collect();
        for (label, _) in lines(&compact) {
            assert!(full_labels.contains(&label), "{label} is in full too");
        }
    }

    #[test]
    fn the_full_panel_groups_perf_world_render_and_system() {
        let i = info([0.5, 47.0, -0.5]);
        let l = built(Preset::Full, &i);
        let all = lines(&l);
        let get = |label: &str| {
            all.iter()
                .find(|(l, _)| *l == label)
                .map(|(_, v)| v.clone())
        };
        assert_eq!(
            get("Block").as_deref(),
            Some("0 47 -1"),
            "the world's block comes first"
        );
        assert_eq!(get("Chunk").as_deref(), Some("0 1 -1"));
        for label in [
            "1% low",
            "Worst",
            "CPU",
            "GPU",
            "Display wait",
            "Biome",
            "Daylight",
            "Triangles",
            "Draw calls",
            "Chunks",
            "Mesh queue",
            "RAM",
            "Threads",
            "Version",
        ] {
            assert!(get(label).is_some(), "full lists {label}");
        }
        assert_eq!(
            get("Threads").as_deref(),
            Some("24 cores, mesh 16, gen auto")
        );
        // The first column is performance then world; the second is aim, render, system.
        assert!(matches!(l.cols[0][0], Row::Section("FRAME TIME")));
        assert!(matches!(l.cols[0][1], Row::Graph));
        assert!(matches!(l.cols[1][0], Row::Section("TARGET")));
    }

    #[test]
    fn the_gpu_row_shows_ms_a_dash_before_the_first_reading_and_how_to_turn_it_on() {
        let mut i = info([0.0, 0.0, 0.0]);
        let none = lines(&built(Preset::Compact, &i));
        assert!(none.contains(&("GPU", "off, TERRANE_GPU_TIME=f3".to_string())));
        i.gpu_timer = true;
        let waiting = lines(&built(Preset::Compact, &i));
        assert!(waiting.contains(&("GPU", "-".to_string())));
        i.gpu_ms = Some(3.25);
        let on = lines(&built(Preset::Compact, &i));
        assert!(
            on.contains(&("GPU", "3.2 ms".to_string()))
                || on.contains(&("GPU", "3.3 ms".to_string()))
        );
    }

    #[test]
    fn the_lows_and_costs_come_from_the_meter() {
        let mut meter = FpsMeter::default();
        for _ in 0..200 {
            meter.tick(0.01);
            meter.record_work(0.01, 4.0, 1.5);
        }
        meter.refresh_stats();
        let mut l = Layout::default();
        l.build(Preset::Full, &info([0.0; 3]), &meter);
        let all = lines(&l);
        assert!(all.contains(&("1% low", "100 fps".to_string())));
        assert!(all.contains(&("Worst", "10.0 ms".to_string())));
        assert!(all.contains(&("CPU", "4.0 ms".to_string())));
        assert!(all.contains(&("Display wait", "1.5 ms".to_string())));
    }

    #[test]
    fn a_long_adapter_name_is_cut_with_an_ellipsis() {
        assert_eq!(clip("short", 10), "short");
        let cut = clip("NVIDIA GeForce RTX 3060 Ti Laptop GPU (Vulkan)", 34);
        assert_eq!(cut.chars().count(), 34);
        assert!(cut.ends_with('\u{2026}'));
    }

    #[test]
    fn the_open_plate_is_wider_in_full_and_as_tall_as_its_taller_column() {
        let i = info([0.0; 3]);
        let compact = built(Preset::Compact, &i);
        let full = built(Preset::Full, &i);
        assert_eq!(compact.target_size().x, COL_W + PAD * 2.0);
        assert_eq!(full.target_size().x, COL_W * 2.0 + PAD * 3.0);
        let tall = column_height(&full.cols[0]).max(column_height(&full.cols[1]));
        assert_eq!(full.target_size().y, tall + PAD_TOP + PAD_BOTTOM);
        assert_eq!(built(Preset::Fps, &i).target_size().y, 0.0);
    }

    #[test]
    fn the_full_panel_fits_a_720_point_screen_under_the_two_plates() {
        // 16 inset + 34 + 6 (coordinates) + 34 (header) + the open plate, with a margin left at the bottom.
        let full = built(Preset::Full, &info([0.0; 3]));
        let bottom = INSET + fps::H + STACK_GAP + fps::H + full.target_size().y;
        assert!(bottom < 720.0 - INSET, "the full panel ends at {bottom} pt");
    }

    #[test]
    fn the_plate_takes_its_size_at_once_when_it_opens_and_eases_after() {
        let i = info([0.0; 3]);
        let mut l = built(Preset::Compact, &i);
        l.step(0.0, true, false);
        let compact = l.target_size();
        assert_eq!(l.size(), compact, "a shut plate opens at the right size");
        l.build(Preset::Full, &i, &FpsMeter::default());
        l.step(0.05, false, false);
        let mid = l.size();
        assert!(
            mid.x > compact.x && mid.x < l.target_size().x,
            "easing: {mid:?}"
        );
        for k in 2..60 {
            l.step(0.05 * k as f32, false, false);
        }
        assert_eq!(l.size(), l.target_size(), "it settles");
    }

    #[test]
    fn a_capture_settles_the_size_at_once() {
        let i = info([0.0; 3]);
        let mut l = built(Preset::Full, &i);
        l.step(0.0, false, true);
        assert_eq!(l.size(), l.target_size());
    }

    #[test]
    fn closing_keeps_the_size_so_the_rows_can_fade() {
        let i = info([0.0; 3]);
        let mut l = built(Preset::Full, &i);
        l.step(0.0, true, false);
        let open = l.size();
        l.build(Preset::Fps, &i, &FpsMeter::default());
        l.step(0.1, false, false);
        assert_eq!(l.size(), open);
    }

    #[test]
    fn every_row_is_in_when_the_panel_is_open_and_none_when_shut() {
        let count = 24;
        for i in 0..count {
            assert_eq!(motion::stagger(i, count, 1.0), 1.0, "row {i} open");
            assert_eq!(motion::stagger(i, count, 0.0), 0.0, "row {i} shut");
        }
    }

    #[test]
    fn rows_come_in_one_after_another() {
        let count = 24;
        let p = 0.3;
        let first = motion::stagger(0, count, p);
        let last = motion::stagger(count - 1, count, p);
        assert!(first > last, "the first row leads: {first} vs {last}");
        for i in 1..count {
            assert!(motion::stagger(i - 1, count, p) >= motion::stagger(i, count, p));
        }
    }

    #[test]
    fn easing_starts_fast_and_ends_at_one() {
        assert_eq!(motion::out_cubic(0.0), 0.0);
        assert_eq!(motion::out_cubic(1.0), 1.0);
        assert!(
            motion::out_cubic(0.5) > 0.5,
            "ease-out is ahead of linear at the midpoint"
        );
        assert_eq!(motion::out_cubic(2.0), 1.0);
    }

    #[test]
    fn yaw_is_shown_in_a_full_turn() {
        let mut i = info([0.0, 0.0, 0.0]);
        i.yaw = -std::f32::consts::FRAC_PI_2;
        i.pitch = -0.2;
        let all = lines(&built(Preset::Full, &i));
        let look = all.iter().find(|(l, _)| *l == "Yaw / pitch").unwrap();
        assert_eq!(look.1, "270\u{b0} / -11\u{b0}");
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
    fn the_ram_rows_sit_together_in_the_system_section() {
        let info = Info {
            ram: RamUse {
                process: 1234 * MIB,
                total: 16 * GIB,
            },
            budget_mb: Some(4096),
            ..Info::default()
        };
        let mut layout = Layout::default();
        layout.build(Preset::Full, &info, &FpsMeter::default());
        let col = &layout.cols[1];
        let at = col
            .iter()
            .position(|r| matches!(r, Row::Line("RAM", _)))
            .expect("a RAM row");
        assert!(matches!(col[at - 1], Row::Section("SYSTEM")));
        assert!(matches!(&col[at], Row::Line(_, v) if v == "1,234 MiB (1.21 GB)"));
        assert!(
            matches!(&col[at + 1], Row::Line("Of budget", v) if v == "30.1% of 4,096 MiB (4.00 GB)")
        );
        assert!(matches!(&col[at + 2], Row::Line("Of system", v) if v == "7.5% of 16.00 GB"));
    }
}
