//! Headless capture: draws chosen camera poses and saves each one as a PNG. The window stays hidden
//! and no OS input is sent, so a capture can run behind a focused desktop without touching it.
//!
//! Turn it on with the environment variable TERRANE_CAPTURE:
//!   TERRANE_CAPTURE=preset:spawn,far_view,shadow_close,ring_water   built-in shots, into ./captures
//!   TERRANE_CAPTURE=shots.txt                                       a script file, see below
//!
//! TERRANE_CAPTURE_SIZE=<width>x<height>                        the picture size (default 1280x720), e.g. 1440x900
//! TERRANE_CAPTURE_HOLD=<seconds> holds each pose that long after the world has answered, drawing every frame
//! without a resync, so TERRANE_FRAME_LOG_SETTLED can fire. Combine with TERRANE_CAPTURE_NOIMAGE for a timing run.
//!
//! Script lines ('#' starts a comment). Yaw and pitch are radians, as the app uses them:
//!   out <folder>                                   where the PNGs go (default ./captures)
//!   shot <name> <x> <y> <z> <yaw> <pitch>          one frame, saved as <folder>/<name>.png
//!   path <name> <steps> <x0> <y0> <z0> <yaw0> <pitch0> <x1> <y1> <z1> <yaw1> <pitch1>
//!                                                  <steps> frames, interpolated, named <name>_000 ...
use glam::Vec3;
use std::{
    f32::consts::FRAC_PI_4,
    fs::File,
    io::BufWriter,
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub struct Pose {
    pub name: String,
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    /// A `seed <n>` line before this pose starts a new world with that seed first.
    pub seed: Option<u64>,
    /// The sun direction for this pose, when it is not the game's sun (a `sun x y z` line, or a sun preset).
    pub sun: Option<[f32; 3]>,
    /// Night for this pose, 0 (day) to 1 (night), when the night preset sets it. None keeps the game's own time.
    pub night: Option<f32>,
}

/// The poses still to draw, and where the app is in drawing them.
pub struct Capture {
    poses: Vec<Pose>,
    out: PathBuf,
    /// Index of the pose being drawn.
    pub next: usize,
    /// The pose is on the camera and its chunks have been asked for.
    pub posed: bool,
    /// The id of the sync request sent for this pose. The world answers it once its queue is empty.
    pub sync_id: u64,
    /// The world has answered `sync_id`, so every chunk for this pose has been sent.
    pub synced: bool,
    /// Frames drawn since the world answered. The shot waits a few frames so the uploads land first.
    pub waited: u32,
    /// Every pose has been saved.
    pub done: bool,
    /// TERRANE_CAPTURE_NOIMAGE is set: poses are timed but no picture is taken or written.
    pub noimage: bool,
    /// TERRANE_CAPTURE_HOLD=<seconds>: keep drawing each pose this long after the world has answered, before the
    /// shot or the skip. The pose is not resynced, so the frame log's settle gate (see frame_stats.rs) can fire.
    hold: Option<std::time::Duration>,
    held_since: Option<std::time::Instant>,
    /// TERRANE_CAPTURE_CLEAN is set: the shot is taken with no UI at all (no HUD, sprint bar, crosshair, overlays,
    /// chat or toasts). The launcher's panorama bake sets it, so its pictures are of the world only.
    pub clean: bool,
    /// TERRANE_CAPTURE_UI is set: the shot is of the interface alone. No pose waits for the world, and the world
    /// streams one chunk (see `view_for`), so a tooltip or menu shot costs a few frames, not a world load.
    pub ui_only: bool,
    /// TERRANE_CAPTURE_CROP=x,y,w,h: the saved picture is that rectangle of the frame (clamped to the frame).
    crop: Option<(u32, u32, u32, u32)>,
}

/// TERRANE_CAPTURE_UI is set to anything but `0`.
pub fn ui_only() -> bool {
    std::env::var("TERRANE_CAPTURE_UI").is_ok_and(|v| v != "0")
}

/// The view (chunks, detail levels) the world streams in a capture. Normal runs, and captures with neither knob
/// set, keep `view`. TERRANE_CAPTURE_UI streams one chunk at detail 1. TERRANE_CAPTURE_VIEW=<chunks>[,<levels>] streams that
/// many chunks at detail 1 (or that many levels): an in-game shot that needs only the near ground loads in a fraction of the time.
pub fn view_for(view: (i32, u8)) -> (i32, u8) {
    if std::env::var_os("TERRANE_CAPTURE").is_none() {
        return view;
    }
    if ui_only() {
        return (1, 1);
    }
    // `<chunks>` is one detail level; `<chunks>,<levels>` adds coarser rings beyond it (cheap far terrain), so a
    // shot has a horizon without a full world load.
    let raw = std::env::var("TERRANE_CAPTURE_VIEW").unwrap_or_default();
    let mut parts = raw.split(',').map(|v| v.trim().parse::<i32>().ok());
    match (parts.next().flatten(), parts.next().flatten()) {
        (Some(n), l) if n >= 1 => (
            n.min(view.0),
            l.map_or(1, |l| l.clamp(1, view.1 as i32) as u8),
        ),
        _ => view,
    }
}

fn crop_from_env() -> Option<(u32, u32, u32, u32)> {
    let raw = std::env::var("TERRANE_CAPTURE_CROP").ok()?;
    let v: Vec<u32> = raw
        .split(',')
        .filter_map(|n| n.trim().parse().ok())
        .collect();
    match v[..] {
        [x, y, w, h] if w > 0 && h > 0 => Some((x, y, w, h)),
        _ => {
            eprintln!("TERRANE_CAPTURE_CROP: '{raw}' is not x,y,w,h; saving the whole frame");
            None
        }
    }
}

impl Capture {
    /// None when TERRANE_CAPTURE is not set. `ground` is the height of the spawn plaza.
    pub fn from_env(ground: f32) -> Option<Result<Capture, String>> {
        let spec = std::env::var("TERRANE_CAPTURE").ok()?;
        Some(match spec.strip_prefix("preset:") {
            Some(list) => presets(list, ground).map(|p| Capture::new(p, PathBuf::from("captures"))),
            None => script(&spec).map(|(p, out)| Capture::new(p, out)),
        })
    }

    fn new(poses: Vec<Pose>, out: PathBuf) -> Capture {
        Capture {
            done: poses.is_empty(),
            poses,
            out,
            next: 0,
            posed: false,
            sync_id: 0,
            synced: false,
            waited: 0,
            noimage: std::env::var_os("TERRANE_CAPTURE_NOIMAGE").is_some(),
            hold: std::env::var("TERRANE_CAPTURE_HOLD")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .filter(|s| *s > 0.0)
                .map(std::time::Duration::from_secs_f32),
            held_since: None,
            clean: std::env::var_os("TERRANE_CAPTURE_CLEAN").is_some(),
            ui_only: ui_only(),
            crop: crop_from_env(),
        }
    }

    /// True once the pose has been held for TERRANE_CAPTURE_HOLD seconds since the world answered (always true
    /// when no hold is set). Call it only while `synced`.
    pub fn hold_done(&mut self) -> bool {
        let Some(hold) = self.hold else { return true };
        self.held_since
            .get_or_insert_with(std::time::Instant::now)
            .elapsed()
            >= hold
    }

    /// The pose being drawn. Once every pose is done this is the last one, not an index past the end: callers still
    /// read it after the final shot (the window's last frame), and that used to panic and exit with status 101.
    pub fn current(&self) -> &Pose {
        &self.poses[self.next.min(self.poses.len() - 1)]
    }

    /// The night of the pose being drawn, or None to keep the game's own time of day.
    pub fn night(&self) -> Option<f32> {
        if self.done {
            return None;
        }
        self.poses.get(self.next)?.night
    }

    /// The sun override of the pose being drawn, or None to keep the game's sun.
    pub fn sun(&self) -> Option<[f32; 3]> {
        if self.done {
            return None;
        }
        self.poses.get(self.next)?.sun
    }

    /// Where the first pose puts the eye, for starting the world there.
    pub fn first_pos(&self) -> Option<Vec3> {
        self.poses.first().map(|p| p.pos)
    }

    /// Save the frame just drawn for the current pose and move to the next one.
    pub fn save(&mut self, rgba: &[u8], width: u32, height: u32) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(&self.out)?;
        let path = self.out.join(format!("{}.png", self.current().name));
        match self.crop {
            Some((x, y, w, h)) if x < width && y < height => {
                let (w, h) = (w.min(width - x), h.min(height - y));
                let mut out = Vec::with_capacity((w * h * 4) as usize);
                for row in y..y + h {
                    let a = ((row * width + x) * 4) as usize;
                    out.extend_from_slice(&rgba[a..a + (w * 4) as usize]);
                }
                write_png(&path, &out, w, h)?;
            }
            _ => write_png(&path, rgba, width, height)?,
        }
        self.next += 1;
        self.posed = false;
        self.synced = false;
        self.waited = 0;
        self.held_since = None;
        self.done = self.next >= self.poses.len();
        Ok(path)
    }

    /// Move to the next pose without writing a picture. Used by TERRANE_CAPTURE_NOIMAGE timing runs.
    pub fn skip(&mut self) {
        self.next += 1;
        self.posed = false;
        self.synced = false;
        self.waited = 0;
        self.held_since = None;
        self.done = self.next >= self.poses.len();
    }
}

/// The picture size for a capture, from TERRANE_CAPTURE_SIZE=<width>x<height> (for example 1440x900 or 1280x800).
/// None when the variable is not set, which keeps the default 1280x720 window. A value that does not parse, or is
/// outside 320x240 to 7680x4320, prints a note and also gives None.
pub fn size_from_env() -> Option<(u32, u32)> {
    let raw = std::env::var("TERRANE_CAPTURE_SIZE").ok()?;
    let parsed = raw
        .trim()
        .split_once(['x', 'X'])
        .and_then(|(w, h)| Some((w.trim().parse::<u32>().ok()?, h.trim().parse::<u32>().ok()?)));
    match parsed {
        Some((w, h)) if (320..=7680).contains(&w) && (240..=4320).contains(&h) => Some((w, h)),
        _ => {
            eprintln!("TERRANE_CAPTURE_SIZE: '{raw}' is not WIDTHxHEIGHT between 320x240 and 7680x4320; using 1280x720");
            None
        }
    }
}

/// A staging buffer that reads the frame back from the GPU. Only made in capture mode.
pub struct Shot {
    pub width: u32,
    pub height: u32,
    row: u32,
    buffer: wgpu::Buffer,
    bgra: bool,
}

impl Shot {
    pub fn new(device: &wgpu::Device, width: u32, height: u32, bgra: bool) -> Shot {
        let row = (width * 4).next_multiple_of(256); // GPU copies need rows padded to 256 bytes
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("capture"),
            size: row as u64 * height as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        Shot {
            width,
            height,
            row,
            buffer,
            bgra,
        }
    }

    /// Record a copy of the frame texture into the staging buffer. Call before submitting.
    pub fn record(&self, encoder: &mut wgpu::CommandEncoder, texture: &wgpu::Texture) {
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &self.buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.row),
                    rows_per_image: Some(self.height),
                },
            },
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Wait for the copy and return tightly packed RGBA rows. Call after submitting.
    pub fn read(&self, device: &wgpu::Device) -> Vec<u8> {
        let slice = self.buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        let _ = device.poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        });
        rx.recv()
            .expect("map callback")
            .expect("map capture buffer");
        let data = slice.get_mapped_range().expect("capture buffer is mapped");
        let line = (self.width * 4) as usize;
        let mut out = Vec::with_capacity(line * self.height as usize);
        for y in 0..self.height as usize {
            let src = &data[y * self.row as usize..][..line];
            for px in src.chunks_exact(4) {
                let (r, g, b) = if self.bgra {
                    (px[2], px[1], px[0])
                } else {
                    (px[0], px[1], px[2])
                };
                out.extend_from_slice(&[r, g, b, 255]);
            }
        }
        drop(data);
        self.buffer.unmap();
        out
    }
}

pub(crate) fn write_png(path: &Path, rgba: &[u8], width: u32, height: u32) -> std::io::Result<()> {
    let mut enc = png::Encoder::new(BufWriter::new(File::create(path)?), width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(std::io::Error::other)?;
    writer.write_image_data(rgba).map_err(std::io::Error::other)
}

/// The built-in shots. Positions are for the spawn plaza at the origin, as the app starts.
fn presets(list: &str, ground: f32) -> Result<Vec<Pose>, String> {
    let mut out = Vec::new();
    for name in list.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        // A name is a pose, then optional '+' parts for the menu: far_view+pause+glass.
        let base = name.split('+').next().unwrap_or(name);
        // A short fly-through high over the plaza toward the horizon, to check distant surfaces for depth
        // flicker (the near plane is 0.1 blocks). Four frames, near_far_0 to near_far_3 (seed 7).
        // Eight frames of one dwarf walking or running in place, seen from the side, one full stride cycle
        // (dwarf_walk_0..7, dwarf_run_0..7), to judge the gait frame by frame (seed 7).
        // The block-art gallery, one shot per row of patches (block_gallery_0 ...), and one wide shot
        // (block_gallery_wide). Run with TERRANE_BLOCK_GALLERY=1, which builds the gallery (worker.rs).
        if base == "block_gallery" || base == "block_gallery_wide" {
            use orvale_core::block_art::{gallery_rows, gallery_view};
            // Keep the '+' parts (`+d=36+h=13` picks the clock, see `sky_preset`) on every shot's name.
            let rest = &name[base.len()..];
            let shots: Vec<(String, ([f32; 3], f32, f32))> = if base == "block_gallery" {
                (0..gallery_rows())
                    .map(|r| (format!("block_gallery_{r}{rest}"), gallery_view(r)))
                    .collect()
            } else {
                let (mut eye, yaw, _) = gallery_view(0);
                eye[1] += 30.0;
                eye[2] += 16.0;
                vec![(name.to_string(), (eye, yaw, -0.75))]
            };
            for (name, (eye, yaw, pitch)) in shots {
                out.push(Pose {
                    name,
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The lantern lab, one shot per group of lanterns (lantern_lab_pillar_se, ...). Run with TERRANE_LANTERN_LAB=1,
        // which builds the lab (worker.rs). The '+' parts (`+h=23` for night) go on every shot's name.
        if base == "lantern_lab" || base == "lantern_lab_stress" {
            let rest = &name[base.len()..];
            let views = if base == "lantern_lab" {
                orvale_core::models::lab_views()
            } else {
                orvale_core::models::stress_views()
            };
            for (view, eye, yaw, pitch) in views {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The farm lab: the wet and dry tilled rows from two views. Run with TERRANE_FARM_LAB=1.
        // A single view by its own name (e.g. `farm_lab_big_field+hl=wheat`) runs only that view.
        if base.starts_with("farm_lab") {
            let rest = &name[base.len()..];
            let one = orvale_core::farming::lab_views()
                .into_iter()
                .any(|v| v.0 == base);
            for (view, eye, yaw, pitch) in orvale_core::farming::lab_views()
                .into_iter()
                .filter(|v| !one || v.0 == base)
            {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The terrain lab: the five terrain blocks and their slabs. Run with TERRANE_TERRAIN_LAB=1.
        // Real terrain for connected ground: a grass-type border and a path meeting gravel or clay, found on seed 7.
        if base == "blend_biome" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in blend_spots() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        if base == "blend_audit" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::blocks::blend_audit_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        if base == "blend_lab" || base == "blend_side" || base == "blend_top" {
            let rest = &name[base.len()..];
            let views = match base {
                "blend_side" => orvale_core::blocks::blend_lab_side_views(),
                "blend_top" => orvale_core::blocks::blend_lab_top_views(),
                _ => orvale_core::blocks::blend_lab_views(),
            };
            for (view, eye, yaw, pitch) in views {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The stone lab: one shot per row of stones. Run with TERRANE_STONE_LAB=1.
        if base == "stone_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::block_art::stone_lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        if base == "terrain_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::block_art::terrain_lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The stair lab: every facing, the corners and a roof. Run with TERRANE_STAIR_LAB=1.
        if base == "stair_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::stairs::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The carpentry lab: fences and slabs, one shot per group. Run with TERRANE_CARPENTRY_LAB=1.
        if base == "carpentry_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::carpentry::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The pane lab (TERRANE_PANE_LAB=1): a three-high stack, a row and a pane against a wall, one shot per view.
        if base == "pane_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::panes::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The bed lab (TERRANE_BED_LAB=1): sixteen beds, a wall of every wool and a bed in a room.
        if base == "bed_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::beds::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The candle lab (TERRANE_CANDLE_LAB=1): every wax lit on a table, the stages, a close look, the dyed row and the
        // crowd of lit candles. Add `+h=22` for night.
        if base == "candle_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::candles::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The garden lab (TERRANE_GARDEN_LAB=1): the Garden's blocks in a row, hedges, a bridge and the soils.
        if base == "garden_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::garden_blocks::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The cake lab (TERRANE_CAKE_LAB=1): the carrot cake whole and eaten, close and from the side.
        if base == "cake_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::cake::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The flower lab (TERRANE_FLOWER_LAB=1): every wild flower in clumps of three.
        if base == "flower_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::flower_models::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The pot lab (TERRANE_POT_LAB=1): every flower pot, empty and potted, in rows, close and on a shelf.
        if base == "pot_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::flower_pots::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The pressure plate lab (TERRANE_PLATE_LAB=1): the woods, stones, metals, and a doorway with plates beside it.
        if base == "plate_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::plates::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The snow lab (TERRANE_SNOW_LAB=1): the seven layers and the snow block, and layers resting on other blocks.
        if base == "snow_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::snow_layers::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The sapling lab (TERRANE_SAPLING_LAB=1): sprouts, young saplings and the grown trees of every kind.
        if base == "sapling_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::saplings::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The door lab (TERRANE_DOOR_LAB=1): the eight woods, a double door and an open door.
        if base == "door_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::doors::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The table lab (TERRANE_TABLE_LAB=1): enchanting tables with their books, close, far and from the side.
        if base == "table_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::enchant_table::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The container lab (TERRANE_CONTAINER_LAB=1): furnaces out and lit, and chests, close and from the front.
        if base == "container_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::container_lab::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The log lab (TERRANE_LOG_LAB=1): logs placed upright, along x and along z, from two views.
        if base == "log_lab" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::logs::lab_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // The axis strip of the log lab: one close pose per axis, so the grain can be checked on each.
        if base == "log_axis" {
            let rest = &name[base.len()..];
            for (view, eye, yaw, pitch) in orvale_core::logs::axis_views() {
                out.push(Pose {
                    name: format!("{view}{rest}"),
                    pos: Vec3::from_array(eye),
                    yaw,
                    pitch,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        // Natural logs lying sideways in the seed 7 world, two views (`logs::NATURAL_LOGS`).
        if base == "log_natural" {
            for (i, (log, eye)) in orvale_core::logs::NATURAL_LOGS.iter().enumerate() {
                let t = [
                    log[0] as f32 + 0.5,
                    log[1] as f32 + 0.5,
                    log[2] as f32 + 0.5,
                ];
                let (dx, dy, dz) = (t[0] - eye[0], t[1] - eye[1], t[2] - eye[2]);
                out.push(Pose {
                    name: format!("log_natural_{i}{rest}", rest = &name[base.len()..]),
                    pos: Vec3::from_array(*eye),
                    yaw: dz.atan2(dx),
                    pitch: dy.atan2(dx.hypot(dz)),
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        if base == "dwarf_walk" || base == "dwarf_run" {
            for i in 0..8 {
                out.push(Pose {
                    name: format!("{base}_{i}"),
                    pos: Vec3::new(0.0, ground + 2.4, 12.0),
                    yaw: -std::f32::consts::FRAC_PI_2,
                    pitch: -0.32,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        if base == "near_far" {
            for i in 0..4 {
                let t = i as f32 / 3.0;
                out.push(Pose {
                    name: format!("near_far_{i}"),
                    pos: Vec3::new(-52.0 + 120.0 * t, ground + 90.0, -52.0 + 120.0 * t),
                    yaw: FRAC_PI_4,
                    pitch: -0.12,
                    seed: None,
                    sun: None,
                    night: None,
                });
            }
            continue;
        }
        let (pos, yaw, pitch) = match base {
            // The start view, the same one the app opens on (village::spawn_view).
            "spawn"
            | "mode_switcher"
            | "mode_toast"
            | "pause_menu"
            | "pause"
            | "title"
            | "options"
            | "options_controls"
            | "options_keys"
            | "options_sound"
            | "options_interface"
            | "options_performance"
            | "options_perf"
            | "seed"
            | "worlds"
            | "new_world"
            | "credits"
            | "gallery"
            | "gallery_sliders"
            | "chat_lines"
            | "chat_box"
            | "chat_tp"
            | "chat_give"
            | "chat_give_later"
            | "chat_give_scrolled"
            | "chat_notices"
            | "toast_stack"
            | "toast_burst"
            | "toast_cards"
            | "toast_more"
            | "toast_motion"
            | "top_middle"
            | "biome_card"
            | "biome_card_enter"
            | "block_info"
            | "block_info_ok"
            | "block_info_open"
            | "block_info_change"
            | "block_info_mark"
            | "block_info_close"
            | "block_info_hand"
            | "block_info_biome"
            | "tier_card"
            | "tier_card_wind"
            | "tier_card_open"
            | "tier_card_rows"
            | "tier_card_exit"
            | "tier_card_fold"
            | "tier_card_custom"
            | "tier_card_run"
            | "tier_card_skill"
            | "tier_card_hearth"
            | "tier_card_iron"
            | "tier_card_first"
            | "tier_card_beast"
            | "night_village"
            | "noon_village"
            | "time"
            | "season"
            | "versions"
            | "fps_counter"
            | "fps_debug"
            | "fps_ram"
            | "fps_compact"
            | "fps_full" => {
                // The capture presets are placed round the origin, which is the spawn on mainland seeds (seed 7 is one).
                let (eye, yaw, pitch) = orvale_core::village::spawn_view([0.0, 0.0], ground);
                (Vec3::from_array(eye), yaw, pitch)
            }
            // The sky and season views share the start view; their own arm keeps this list from conflicting.
            "time_panel" | "season_spring" | "season_summer" | "season_autumn"
            | "season_winter" | "sky_dawn" | "sky_noon" | "sky_golden" | "sky_dusk"
            | "sky_night" | "weather_rain" | "weather_storm" | "weather_snow" | "weather_wet"
            | "weather_cloudy" | "weather_fog" => {
                // The capture presets are placed round the origin, which is the spawn on mainland seeds (seed 7 is one).
                let (eye, yaw, pitch) = orvale_core::village::spawn_view([0.0, 0.0], ground);
                (Vec3::from_array(eye), yaw, pitch)
            }
            // The skill button line on its pad east of the plaza: the whole row, then two buttons close up.
            // Seen from the plates' side (south), so the chain reads left to right: General first, Fishing last.
            "button_line" => (
                Vec3::new(26.0, ground + 9.0, 10.5),
                -std::f32::consts::FRAC_PI_2,
                -0.55,
            ),
            // Farming mid-press, with its popup, and the stat panel.
            "button_close" => (
                Vec3::new(20.5, ground + 3.8, 8.6),
                -std::f32::consts::FRAC_PI_2,
                -0.22,
            ),
            // Facing the Foraging shrine from the walkway: its tooltip, then the stats sidebar pinned in.
            "button_tooltip" | "button_sidebar" => (
                Vec3::new(24.5, ground + 2.6, 9.5),
                -std::f32::consts::FRAC_PI_2,
                0.12,
            ),
            "button_plaza" => (Vec3::new(2.0, ground + 8.0, -8.0), 0.35, -0.22),
            // Inland desert, looking east across the straw ground toward the coast (seed 7).
            "desert_far" => (Vec3::new(180.0, 130.0, -90.0), 0.1, -0.3),
            // The densest cactus stand found in the seed 7 desert (woodfind), at a distance and then close (seed 7).
            "cactus_field" => (Vec3::new(-690.0, 106.0, -850.0), 3.14, -0.18),
            "cactus_ground" => (Vec3::new(-704.0, 102.0, -860.0), 0.3, -0.12),
            "cactus_close" => (Vec3::new(-706.0, 101.0, -856.0), 0.0, -0.12),
            // Stepped ground on the desert edge, close and looking down (seed 7).
            "terraces" => (Vec3::new(195.0, 75.0, -95.0), 0.25, -0.6),
            // Above the plaza, looking down at the ground: the aim meets a block within reach, so the F3 panel
            // shows a real Target row (the `fps_aim` preset).
            "fps_aim" => (Vec3::new(-6.0, ground + 3.0, -6.0), FRAC_PI_4, -0.9),
            // High above the plaza, looking out over the rings of detail.
            "far_view" => (Vec3::new(-52.0, ground + 140.0, -52.0), FRAC_PI_4, -0.25),
            // Close to the cairn, low, so the sun's shadows show on the plaza.
            "shadow_close" => (Vec3::new(-18.0, ground + 7.0, -18.0), FRAC_PI_4, -0.35),
            // Old Growth Spruce (seed 7, a stand near x -176, z 360): from above the stand, then at the foot of the giants.
            "old_growth" => (Vec3::new(-176.0, 130.0, 320.0), 1.5708, -0.45),
            "old_growth_ground" => (Vec3::new(-176.0, 92.0, 352.0), 1.5708, -0.08),
            // Inland, looking east over the sea (seed 7): the near and far rings meet over the water.
            "ring_water" => (Vec3::new(150.0, 100.0, 96.0), 0.0, -0.25),
            // Seed 6947, over the lake at x -360, z 120: a lake at one level beside a flush rim, and overlapping water
            // at other levels (water-6947 captures). Run with the seed 6947 argument.
            "lake_6947" => (Vec3::new(-336.0, 62.0, 120.0), -1.57, -0.30),
            "lake_6947_high" => (Vec3::new(-330.0, 84.0, 96.0), -1.2, -0.55),
            // Close to the shore, looking out over the beach band and the foam line (seed 7).
            "shore_band" => (Vec3::new(248.0, 56.0, 96.0), 0.0, -0.40),
            // Along the beach, looking out at the foam line and the waves (seed 7).
            "waterline" => (Vec3::new(262.0, 58.0, 110.0), -0.5, -0.35),
            // Over the open sea, high up, looking out at the water (seed 7). The box that casts the sun's shadows
            // reaches 300 blocks from the camera, so these frames show where the shadow box and the rings end.
            // The three sun presets differ only in the sun: the game's low sun, a high noon sun, and a low sun
            // from behind the camera.
            "sea_high" | "sea_high_noon" | "sea_high_back" => {
                (Vec3::new(330.0, 150.0, 110.0), 0.0, -0.6)
            }
            // The same open sea from lower down, inside the nearest rings (seed 7), at the game's sun.
            "sea_low" => (Vec3::new(300.0, 60.0, 110.0), 0.0, -0.3),
            // Close above a small island in the deep bay, seed 7 at (-168, 776). Looks down onto it from 25 blocks.
            "island_close" => (Vec3::new(-168.0, 58.0, 800.0), 0.0, -0.6),
            // High over the shallow shelf off the beach, where the seabed shows through the water (seed 7).
            "shelf_high" => (Vec3::new(262.0, 100.0, 104.0), 0.0, -0.7),
            // Over the sea where two levels of detail meet, the water seam of the ring edge (seed 7). The
            // crossfade band runs through this view, so it shows whether the copies trade places cleanly.
            "ring_band" => (Vec3::new(340.0, 120.0, 90.0), -0.6, -0.7),
            // Under the sea, looking along the seabed, to judge the depth fog and tint (seed 7).
            // Moved up the slope (14 Dec): the deeper sea since #1126 left the old spot over bare deep bed; the seagrass
            // now grows on the shallower terraces ahead.
            "underwater" | "hud_breath" => (Vec3::new(385.0, 45.0, 100.0), 0.0, -0.2),
            // Under the sea, looking up at the surface (seed 7).
            "underwater_up" => (Vec3::new(366.0, 40.0, 100.0), 0.0, 0.7),
            // Under the sea, looking up and a little ahead, where the light shafts reach down from the surface (seed 7).
            // The water's own shafts (water.rs `draw_shafts`) are the check. The three underwater poses moved into the
            // deepest part of the bay on 12 Dec: the old ones stood in 1 to 2 blocks of water or in the air.
            "underwater_godrays" => (Vec3::new(360.0, 41.0, 100.0), 0.0, 0.25),
            // Water overhaul (12 Dec, seed 7). The bay east of the spawn is 2 to 9 blocks deep, deepest near (370, 100).
            // At the shore, looking down into the shallows: foam lines on the texel grid, the stepped bed through clear
            // water, the caustics on it.
            "water_coast" => (Vec3::new(281.0, 51.0, 110.0), 0.0, -0.45),
            // A wide river two blocks over the sea meeting it on a diagonal (seed 7, x -234, z -64): the step is a
            // ramp with a cascade on it (`Mesh::water_ramps`; `TERRANE_WATER_RAMP=off` for the old wall). From the
            // sea, then from above.
            "water_mouth" => (
                Vec3::new(-221.0, 52.5, -55.0),
                (-7.0f32).atan2(-12.0),
                -0.28,
            ),
            // Eye 0.06 blocks over the bay's surface, looking a little down: the view splits at the waterline.
            "water_line" => (Vec3::new(356.0, 47.94, 100.0), 0.0, -0.22),
            "water_mouth_top" => (Vec3::new(-226.0, 60.0, -58.0), (-3.0f32).atan2(-7.0), -0.95),
            // Current streaks (12 Dec, seed 7): a river that forks, from above (streaks run with the flow); the same
            // river from lower; a big still lake (no streaks); the open sea (none). `TERRANE_WATER_STREAKS=off` for
            // the old white flecks. Take several shots of one pose with TERRANE_CAPTURE_HOLD for a filmstrip.
            "water_river" => (Vec3::new(150.0, 80.0, -1300.0), 0.0, -1.0),
            "water_river_low" => (Vec3::new(40.0, 70.0, -1330.0), 0.0, -0.75),
            "water_lake" => (Vec3::new(-168.0, 90.0, -1470.0), 0.0, -1.0),
            "water_ocean" => (Vec3::new(330.0, 90.0, 110.0), 0.0, -1.0),
            // Poured water (13 Dec, seed 7): with TERRANE_CAPTURE_POUR=9,12 a bucket's source stands on the plaza ground
            // south-east of the spawn and has spread by the time the shot is taken. Beside it, from above, and from a
            // low eye. `TERRANE_WATER_FIELD=off` is the old look.
            "pour_beside" => (Vec3::new(5.0, ground + 2.3, 12.4), 0.0, -0.4),
            "pour_above" => (Vec3::new(9.0, ground + 9.0, 12.0), 0.0, -1.5),
            "pour_low" => (Vec3::new(4.0, ground + 1.0, 12.4), 0.0, -0.12),
            // The same shore at a standing eye height, looking along it: the sky's reflection takes over at a glance.
            // Fishing (13 Dec, seed 7): the same shore, rod in hand and a held line on the water ahead: floating, a
            // nibble (small dips), a bite (the bobber dragged under). Add `+wx=rain` for rain rings around it.
            "fish_float" | "fish_nibble" | "fish_bite" => {
                (Vec3::new(284.0, 49.2, 108.0), 0.35, -0.22)
            }
            "water_coast_low" => (Vec3::new(284.0, 49.2, 108.0), 0.35, -0.22),
            // In the deepest part of the bay, 3 blocks over the bed, looking along it: the fog, the light shafts and
            // the caustics on the bed.
            "water_under" => (Vec3::new(356.0, 41.0, 100.0), 0.0, -0.08),
            // The same spot looking up: Snell's window, the mirror outside it, the shafts coming down.
            "water_under_up" => (Vec3::new(366.0, 40.0, 100.0), 0.0, 0.85),
            // Over the bay toward the horizon: far water across the detail levels.
            "water_far" => (Vec3::new(300.0, 72.0, 110.0), 0.0, -0.12),
            // High over the sea, looking down across several rings: the water's level-of-detail seams.
            "water_lod" => (Vec3::new(330.0, 210.0, 110.0), 0.0, -0.95),
            // The cottage east of the plaza (house at x 8, z -24, door toward the plaza), seen from the plaza side
            // so its front windows show their glass (seed 7). Checks the dark windows and the build palette's glass.
            "village_windows" => (
                Vec3::new(8.0, ground + 3.0, -14.0),
                -std::f32::consts::FRAC_PI_2,
                -0.1,
            ),
            // The village houses outside and inside (15 Dec): door-side views of the plaster cottage, and from
            // the doorway of each house toward its back wall (seed 7). `+roof` looks up at the stair-lined roof.
            "house_cottage_out" => (
                Vec3::new(5.0, ground + 3.0, -28.0),
                std::f32::consts::PI,
                -0.12,
            ),
            "house_cottage_in" => (
                Vec3::new(-5.5, ground + 1.7, -28.0),
                std::f32::consts::PI,
                -0.15,
            ),
            "house_roof_in" => (
                Vec3::new(-6.0, ground + 1.7, -28.0),
                std::f32::consts::PI,
                0.75,
            ),
            "house_tavern_in" => (
                Vec3::new(-31.0, ground + 1.7, -5.0),
                -std::f32::consts::FRAC_PI_2,
                -0.15,
            ),
            "house_smithy_in" => (Vec3::new(5.5, ground + 1.7, -29.0), 0.0, -0.2),
            "house_chapel_in" => (
                Vec3::new(29.0, ground + 1.7, -5.0),
                -std::f32::consts::FRAC_PI_2,
                -0.1,
            ),
            "house_barn_in" => (
                Vec3::new(30.0, ground + 1.7, 5.5),
                std::f32::consts::FRAC_PI_2,
                -0.15,
            ),
            "house_corner" => (Vec3::new(-24.0, ground + 7.0, 5.0), -2.06, -0.4),
            "house_miller_out" => (
                Vec3::new(19.0, ground + 3.0, -10.5),
                -std::f32::consts::FRAC_PI_2,
                -0.12,
            ),
            // Close on the flower bed south of the plaza (x 5 to 7, z 15 to 16), to judge the plant sprites that
            // stand in its cells (seed 7).
            "village_flowers" => (
                Vec3::new(6.5, ground + 2.6, 12.4),
                std::f32::consts::FRAC_PI_2,
                -0.55,
            ),
            // Among broadleaf trees west of the village, a few blocks off the canopy, to judge see-through,
            // bushy leaves (seed 7).
            "leaves" => (Vec3::new(-205.0, 80.0, 85.0), 0.3, -0.15),
            // Right up at one canopy, holes and tufts at full size (seed 7).
            "leaves_close" => (Vec3::new(-214.0, 76.0, 82.0), 0.0, -0.05),
            // The same broadleaf canopy from the middle distance, about 40 blocks back: the volumetric clouds
            // still read as bushes, not a mass (seed 7).
            "leaves_mid" => (Vec3::new(-170.0, 88.0, 50.0), 0.45, -0.12),
            // From far off, past the volumetric distance: the texel holes take over (seed 7).
            "leaves_far" => (Vec3::new(-110.0, 104.0, 10.0), 0.45, -0.18),
            // Close-up checks (5 Dec): 1 to 4 blocks from a canopy. Into the leaves, the edge against the sky, and
            // from under the canopy looking up (seed 7).
            "leaves_into" => (
                Vec3::new(-209.0, 76.0, 82.0),
                std::f32::consts::FRAC_PI_2,
                0.0,
            ),
            "leaves_edge" => (Vec3::new(-210.0, 74.0, 84.0), 0.5, 0.15),
            "leaves_under" => (Vec3::new(-210.0, 72.0, 80.0), 0.0, 0.5),
            // Fins A/B spots (10 Dec): the same canopy as `leaves` (-205, 80, 85), seen along the leaves_mid direction
            // from 30 and from 80 blocks back, at eye level 88 (seed 7).
            "leaves_30" => (Vec3::new(-183.8, 88.0, 63.8), 0.45, -0.12),
            "leaves_80" => (Vec3::new(-148.4, 88.0, 28.4), 0.45, -0.12),
            // On the plaza at eye height, looking steeply down at the paving about 3 blocks ahead, inside reach: the
            // target outline.
            // edit_break breaks the aimed block and edit_place puts one back on the face it looks at, once the camera
            // is in place (run them in order: edit_target,edit_break,edit_place).
            // The first-person hand, standing on the plaza: idle, and mid-swing (the swing is pinned in the app).
            // Holding grass, a cobble block and the axe from hotbar key 1, west of the plaza tree.
            // `hand_hold_<item>` holds any catalogue item on hotbar key 1 (see `demo_hold`).
            // `grip_<class>_<A|B|C>` holds the class's item at the same spot, with that pick (see hud::model::grip_preset).
            // The bow's draw and release strips look out level, so the loosed arrow flies down the plaza instead of
            // into the paving a step ahead.
            bow if bow.starts_with("hand_hold_oak_bow__bow_s") => (
                Vec3::new(-5.0, ground + terrane_core::player::EYE_HEIGHT, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.04,
            ),
            hold if hold.starts_with("hand_hold_") || hold.starts_with("grip_") => (
                Vec3::new(-5.0, ground + terrane_core::player::EYE_HEIGHT, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.3,
            ),
            // Weather (app/weather.rs, rain.wgsl): inside the plaster cottage by day looking out of its north door into the
            // rain (no rain indoors, rain beyond the door), and in front of the cottage (rain stops on the roof and eaves).
            "weather_roof" => (
                Vec3::new(16.5, ground + 1.0 + terrane_core::player::EYE_HEIGHT, 17.5),
                -std::f32::consts::FRAC_PI_2,
                -0.05,
            ),
            "weather_door" => (
                Vec3::new(16.5, ground + 2.5, 3.0),
                std::f32::consts::FRAC_PI_2,
                0.05,
            ),
            // Fog banks from a hill-top over the plaza (the banks fill the low ground), and the same low in the bank.
            // The paving close up, looking down: puddles take the sky.
            "weather_puddles" => {
                let (eye, yaw, _) = orvale_core::village::spawn_view([0.0, 0.0], ground);
                (Vec3::from_array(eye), yaw, -0.3)
            }
            "weather_fog_low" => {
                let (eye, yaw, _) = orvale_core::village::spawn_view([0.0, 0.0], ground);
                (Vec3::from_array(eye), yaw + 0.5, 0.0)
            }
            // A storm at dusk looking east (+x) where the bolt strikes.
            "weather_bolt" => {
                let (eye, _, _) = orvale_core::village::spawn_view([0.0, 0.0], ground);
                (Vec3::from_array(eye), 0.0, 0.22)
            }
            // Over a broadleaf wood in the rain (the `leaves` canopy, seed 7): the rain stops on the leaf tops.
            "weather_tree" => (Vec3::new(-220.0, 76.0, 82.0), 0.0, -0.25),
            // Up over the plaza, facing away from the afternoon sun, where the rainbow stands (spring, 16:30).
            "weather_rainbow" => {
                let cal = orvale_core::seasons::calendar();
                let sun = terrane_core::sky::WorldTime::at(&cal, 0, 12, 16.5).sun_dir(&cal);
                (
                    Vec3::new(0.0, ground + 16.0, 0.0),
                    (-sun[2]).atan2(-sun[0]),
                    0.12,
                )
            }
            // Inside the plaster cottage at night (door north, lit), with a cobble block in the right hand. The
            // room is lit by its own lantern and the window light, and the arm and held block stand in it. Checks that the
            // figure and hand take the same light as the walls (player-lighting thread).
            "night_indoor_block" => (
                Vec3::new(16.5, ground + 1.0 + terrane_core::player::EYE_HEIGHT, 16.5),
                -std::f32::consts::FRAC_PI_2,
                -0.2,
            ),
            // The same cottage from its front, at night: the lit window and the door, with the hand in view.
            "night_door_block" => (
                Vec3::new(16.5, ground + terrane_core::player::EYE_HEIGHT, 6.0),
                std::f32::consts::FRAC_PI_2,
                -0.1,
            ),
            "hand_idle" | "hand_swing" => (
                Vec3::new(0.0, ground + terrane_core::player::EYE_HEIGHT, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.3,
            ),
            // Spectator inside the ground under the plaza: the eye is 2.5 blocks under the paving, in stone, so no block
            // face shows at the eye and the view is the terrain seen from within (seed 7). The app sets Spectator for
            // any `spectator_` pose, in first person, with no hand, no body and no hotbar.
            "spectator_inside" => (
                Vec3::new(0.0, ground - 2.5, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.05,
            ),
            // A grass block put on the paving close ahead, then a grass tuft on its top: the aim is steep so the second
            // placement meets the new block's top face.
            "edit_place_grass" => (
                Vec3::new(-5.0, ground + 4.0, 12.5),
                -std::f32::consts::FRAC_PI_2,
                -1.25,
            ),
            // The grass placed by edit_place_grass (run it first), seen from the side, four blocks back.
            "place_grass_view" => (
                Vec3::new(-5.0, ground + 2.2, 15.5),
                -std::f32::consts::FRAC_PI_2,
                -0.22,
            ),
            // Any placeable item, put down with its own block (`edit_place_item_<item>`), from the same aim as edit_place.
            other if other.starts_with("edit_place_item_") => (
                Vec3::new(0.0, ground + 4.0, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.9,
            ),
            "edit_target" | "edit_break" | "edit_place" | "edit_adventure" | "crack_2"
            | "crack_5" | "crack_8" => (
                Vec3::new(0.0, ground + 4.0, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.9,
            ),
            // Standing on the plaza at body height, facing the village. Put here by hand, so this checks the eye
            // height and the look, not the fall (seed 7).
            // The drop captures stand on the drop lab's plate (`orvale_core::drop_lab`), the same on every seed: no terrain
            // or tree crown can be in the way. `hud_drops_close` looks lower, `hud_drops_rarity` a little up.
            "hud_drops" | "hud_drops_close" | "hud_drops_plank" | "hud_drops_rarity" => (
                Vec3::from_array(orvale_core::drop_lab::eye(terrane_core::player::EYE_HEIGHT)),
                std::f32::consts::FRAC_PI_2,
                match base {
                    "hud_drops_close" | "hud_drops_plank" => -0.3,
                    "hud_drops_rarity" => -0.3,
                    _ => -0.2,
                },
            ),
            "stand_plaza" => (
                Vec3::new(0.0, ground + terrane_core::player::EYE_HEIGHT, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.05,
            ),
            // The HUD presets stand where `stand_plaza` does: the hotbar, the Pack, and the drops on the ground (seed 7).
            // The drops, the hotbar, the title and the chat box share a spot in open paving, 14 blocks north of the cairn:
            // the old spot at z 12 had a dark pavilion wall across the right half of the frame (seed 7).
            "hud_hotbar" | "hud_hotbar_slide" | "hud_title" | "hud_title_rise" | "hud_chat_box"
            | "hud_stamina_full" | "hud_stamina_half" | "hud_stamina_empty" | "hud_health_full"
            | "hud_health_low" | "hud_health_hit" | "hud_stamina_refuse" | "hud_shift_stack"
            | "hud_shift_beside" | "hud_stack_all" | "chat_notices" | "hud_xp"
            | "hud_info_side" | "hud_full" => (
                Vec3::new(0.0, ground + terrane_core::player::EYE_HEIGHT, -14.0),
                std::f32::consts::FRAC_PI_2,
                -0.4,
            ),
            // Creatures on the plaza paving, put down ahead of the camera each frame (`App::stage_creatures`): a
            // row of every fleece with one grazing and one shorn, and one hurt with its bar and a crit number (seed 7).
            // `TERRANE_MOB_LOD=0` draws them on the coarse model, to judge it up close.
            // Zombies and skeletons, posed mid-attack with an arrow in the air; add `+night` for the night.
            // `mob_levels`: four hostiles at Lv. 1, 24, 51 and 88, each hurt so its nameplate shows the level tag.
            "mob_hostiles"
            | "mob_fight"
            | "mob_levels"
            | "mob_levels_passive"
            | "mob_poses"
            | "mob_wild"
            | "mob_fox"
            | "mob_fox_maple"
            | "mob_farm"
            | "mob_damage_numbers"
            | "mob_bow"
            | "mob_bow_side"
            | "mob_bow_stuck"
            | "mob_bow_stuck_close"
            | "mob_skeleton_draw"
            | "villagers_row"
            | "villagers_acts"
            | "villagers_faces"
            | "villagers_gestures"
            | "villagers_talk"
            | "hud_talk_box_rain"
            | "hud_talk_box_snow"
            | "hud_talk_box_autumn" => (
                Vec3::new(0.0, ground + 2.2, -16.0),
                std::f32::consts::FRAC_PI_2,
                -0.06,
            ),
            "mob_sheep" | "mob_sheep_hurt" => (
                Vec3::new(0.0, ground + 3.0, -16.0),
                std::f32::consts::FRAC_PI_2,
                -0.28,
            ),
            name if name.starts_with("hud_tip_rich_") => (
                Vec3::new(0.0, ground + terrane_core::player::EYE_HEIGHT, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.12,
            ),
            "hud_pack"
            | "hud_creative"
            | "hud_creative_pack"
            | "hud_creative_search"
            | "hud_storage"
            | "hud_look_head"
            | "hud_look_left"
            | "hud_look_right"
            | "hud_look_up"
            | "hud_look_down"
            | "hud_craft"
            | "hud_grid"
            | "hud_drag"
            | "hud_tip"
            | "hud_tip_gear"
            | "hud_tools"
            | "hud_tip_tool"
            | "hud_tip_prefix"
            | "hud_tip_prefix_helmet"
            | "hud_tip_prefix_tool"
            | "hud_tip_prefix_cloak"
            | "hud_tip_armour"
            | "hud_tip_sword"
            | "hud_tip_ability"
            | "hud_tip_chest"
            | "hud_tip_bar"
            | "hud_tip_stats"
            | "hud_tip_verdant"
            | "hud_tip_material"
            | "hud_tip_material_dust"
            | "hud_tip_nature"
            | "hud_tip_knife"
            | "hud_tip_colourful"
            | "hud_tip_colourful_carpet"
            | "hud_tip_enchant"
            | "hud_tip_enchant_helmet"
            | "hud_tip_enchant_book"
            | "hud_icons_books"
            | "hud_icons_ore"
            | "hud_icons_armour"
            | "hud_icons_hoe"
            | "hud_icons_foods"
            | "hud_icons_drops" => (
                Vec3::new(0.0, ground + terrane_core::player::EYE_HEIGHT, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.12,
            ),
            // The forge hall behind the character screen (`orvale_core::character_hall`), in its far corner.
            n if n.starts_with("hall_") => {
                use orvale_core::character_hall as hall;
                let (pos, yaw, pitch): ([f32; 3], f32, f32) = match n {
                    "hall_rotunda" => (
                        [40.0, 15.0, 64.0 + 27.0],
                        -std::f32::consts::FRAC_PI_2,
                        -0.14,
                    ),
                    "hall_rotunda_east" => ([40.0 - 25.0, 14.0, 64.0], 0.0, -0.1),
                    "hall_dome" => ([40.0, 12.0, 64.0 + 12.0], -std::f32::consts::FRAC_PI_2, 0.9),
                    "hall_fire" => (
                        [40.0, 12.0, 64.0 + 12.0],
                        -std::f32::consts::FRAC_PI_2,
                        -0.35,
                    ),
                    "hall_corridor" => ([40.0 + 24.0, 12.0, 64.0], 0.0, -0.05),
                    "hall_chamber" => ([106.0 - 13.0, 14.0, 64.0], 0.0, -0.12),
                    "hall_chamber_dome" => ([106.0 - 6.0, 12.0, 64.0], 0.0, 0.8),
                    _ => (
                        [40.0, 15.0, 64.0 - 27.0],
                        std::f32::consts::FRAC_PI_2,
                        -0.14,
                    ),
                };
                let w = hall::world(pos);
                (Vec3::new(w[0], w[1], w[2]), yaw, pitch)
            }
            // Low, 60 blocks north of spawn, looking further north over the rolling ground and terraces (seed 7).
            // The eye is 3 blocks up, so the horizon sits in the upper half and the spawn ring's hills (#261) show.
            "spawn_relief" => (
                Vec3::new(0.0, ground + 3.0, -60.0),
                -std::f32::consts::FRAC_PI_2,
                -0.03,
            ),
            // The same low view 60 blocks west of spawn, looking further west over the open fields (seed 7).
            "spawn_relief_west" => (
                Vec3::new(-60.0, ground + 3.0, 0.0),
                std::f32::consts::PI,
                -0.03,
            ),
            // One block break and its drop, then the hand swing, in one shot. Poses on the paving ahead, as
            // edit_target does. The break is sent by the app; the drop's first bounce shows with TERRANE_CAPTURE_HOLD=0.35.
            "item_feel" => (
                Vec3::new(0.0, ground + 4.0, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.9,
            ),
            // The four dwarves standing on the plaza facing the camera, close and a little further (seed 7).
            // The lineup west of the plaza tree, each dwarf holding an item in the right hand.
            "dwarf_hold" => (
                Vec3::new(-5.0, ground + 1.9, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.14,
            ),
            // The lineup east of the plaza tree, each dwarf holding a forged tool or material. The `combat_*` rows
            // (keyed moves frozen through a stroke, see app::character::showcase) stand in the same spot.
            // `ability_<name>_<pct>`: one dwarf playing a sword ability, frozen that far through it, with its particles
            // (see app::character::ability_preview), from far enough back that a crescent or a dash has room to cross.
            // Open ground south of the village on seed 7, looking north.
            n if n.starts_with("enchant_burst_") || n.starts_with("juicy_") => (
                Vec3::new(-6.0, ground + 2.6, 42.0),
                -std::f32::consts::FRAC_PI_2,
                -0.18,
            ),
            n if n.starts_with("ability_") => (
                Vec3::new(-6.0, ground + 3.6, 42.0),
                -std::f32::consts::FRAC_PI_2,
                -0.3,
            ),
            n if n.starts_with("combat_") => (
                Vec3::new(5.0, ground + 2.4, 17.0),
                -std::f32::consts::FRAC_PI_2,
                -0.28,
            ),
            "dwarf_hold_forge" | "dwarf_hold_forge2" | "dwarf_hold_hoe" => (
                Vec3::new(5.0, ground + 1.9, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.14,
            ),
            "dwarf_lineup" | "dwarf_lineup_far" | "dwarf_action" | "dwarf_flight"
            | "dwarf_work" | "dwarf_back" => (
                Vec3::new(0.0, ground + 1.9, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.14,
            ),
            // `dwarf_armour_<set>_<front|side|back>` and `dwarf_armour_pieces_<view>`: armour sets, four dwarves each.
            // `dwarf_gear_<front|side|back|swing>`: worn equipment, tiers 1 to 3 and tier 3 over armour.
            n if n.starts_with("dwarf_armour_")
                || n.starts_with("dwarf_gear_")
                || n.starts_with("dwarf_race_") =>
            {
                (
                    Vec3::new(6.0, ground + 1.9, 12.0),
                    -std::f32::consts::FRAC_PI_2,
                    -0.14,
                )
            }
            // The play view: a sprinting dwarf from the third-person camera's spot, with the sprint bar (seed 7).
            "dwarf_third_person" => (
                Vec3::new(0.0, ground + crate::player::PIVOT_HEIGHT + 0.3, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.12,
            ),
            // Fast flight seen from the chase camera, high over the village (seed 7).
            "dwarf_fly_chase" => (
                Vec3::new(0.0, ground + 40.0, 60.0),
                -std::f32::consts::FRAC_PI_2,
                -0.3,
            ),
            // Looking up at the sky: the clouds by day, the aurora and the stars by night (seed 7).
            // The spawn village from the air, north-west of it, looking down at the fields and the orchard (seed 7).
            "village_aerial" => (Vec3::new(-40.0, ground + 58.0, -40.0), FRAC_PI_4, -0.75),
            // The tavern's door from the plaza side, and a lamppost on the road north-west of the cairn: the
            // lanterns on the walls, under the eave and on the post's arm (seed 7). `_night` has the village lit.
            "village_tavern" | "village_tavern_night" => (
                Vec3::new(-8.0, ground + 3.5, -8.0),
                std::f32::consts::PI,
                -0.05,
            ),
            // The market's awning and counter from above and behind, where the lanterns sit close together.
            "village_market" | "village_market_night" => (
                Vec3::new(-5.0, ground + 10.0, 6.0),
                std::f32::consts::FRAC_PI_2 - 0.2,
                -0.55,
            ),
            "village_lamppost" | "village_lamppost_night" => {
                (Vec3::new(0.5, ground + 3.8, -6.0), -2.42, -0.06)
            }
            // Raised and pulled back past the hedge, looking down over the south-east wheat rows (seed 7).
            "village_fields" => (Vec3::new(36.0, ground + 14.0, 34.0), -2.37, -0.70),
            // Raised and pulled back past the orchard's east side, looking down into the apple rows (seed 7).
            // The biome village (run with a seed argument to pick the spawn biome): the timber cottage's door and wood
            // from the plaza side, its room (bed, crafting table, furnace, chest), the smithy's front (anvil, furnace),
            // and the chapel's aisle to the enchanting table.
            "village_door" => (
                Vec3::new(-14.0, ground + 3.2, 11.0),
                std::f32::consts::FRAC_PI_2,
                -0.12,
            ),
            "village_inside" => (Vec3::new(-14.4, ground + 2.5, 18.7), 1.75, -0.55),
            "village_smithy" => (
                Vec3::new(8.5, ground + 3.0, -13.0),
                -std::f32::consts::FRAC_PI_2,
                -0.2,
            ),
            "village_loft" => (Vec3::new(-20.3, ground + 2.6, -9.5), 1.85, 0.05),
            "village_chapel" => (Vec3::new(21.5, ground + 2.6, -13.5), 0.0, -0.2),
            "village_orchard" => (Vec3::new(34.0, ground + 14.0, -40.0), 2.44, -0.62),
            "sky_clouds" | "sky_aurora" => (Vec3::new(0.0, ground + 30.0, 0.0), 0.6, 0.55),
            // Straight up at the galaxy and aurora at night: checks the sky noise for seams and stripes.
            "night_sky_up" => (Vec3::new(0.0, ground + 30.0, 0.0), 2.2, 1.1),
            // The night sky high to the north, across the galaxy band where the old meridian seam showed (seed 7).
            // Pair with `+h=<hour>` to move the band; see docs/workflow/screenshots-and-machines.md.
            "night_seam" => (Vec3::new(0.0, ground + 30.0, 0.0), 2.2, 0.9),
            // Toward the low afternoon sun in the south west, to judge the sun shafts at cloud edges (seed 7).
            "sky_rays" => (Vec3::new(0.0, ground + 30.0, 0.0), 2.4, 0.12),
            // Nate's desert in world seed 5197, looking up at the sun. Run it with `+h=12.78` for 12:47 PM. Yaw and
            // pitch are a first guess; check the sun is in frame on the PC and adjust.
            "desert_sun" => (Vec3::new(781.0, 194.8, -40.3), 0.0, 0.45),
            // A wide look over the woods west of the village, to judge the season colours (seed 7).
            "season_woods" => (Vec3::new(-150.0, 110.0, 60.0), 0.3, -0.3),
            // West of the plaza, looking east across the rolling ground past the village's farms (seed 7).
            "spawn_ring" => (Vec3::new(-95.0, ground + 18.0, -40.0), 0.4, -0.17),
            // Straight down over the spawn village from 60 blocks up (seed 7 has grass round it). For the LOD seam
            // stripes use `plaza` on seed 2026, where the plateau shows them at the level rings.
            "spawn_top" => (Vec3::new(-6.0, ground + 60.0, -6.0), FRAC_PI_4, -1.35),
            // Standing inside each village building, a step past its door, to judge the furniture (seed 7).
            // The roofs hide the rooms from outside, so the camera is placed in the room.
            "interior_cottage" => (
                Vec3::new(-13.5, ground + 2.4, 19.4),
                std::f32::consts::FRAC_PI_2,
                -0.2,
            ),
            "interior_tavern" => (
                Vec3::new(-19.6, ground + 2.4, -8.0),
                std::f32::consts::PI,
                -0.25,
            ),
            "interior_tavern_up" => (
                Vec3::new(-19.6, ground + 6.4, -8.0),
                std::f32::consts::PI,
                -0.25,
            ),
            "interior_smithy" => (
                Vec3::new(8.0, ground + 2.4, -21.6),
                -std::f32::consts::FRAC_PI_2,
                -0.2,
            ),
            "interior_chapel" => (Vec3::new(21.6, ground + 2.4, -14.0), 0.0, -0.2),
            "interior_barn" => (Vec3::new(25.6, ground + 2.6, 14.0), 0.0, -0.2),
            // A river meeting the sea on seed 7 at x 472, z -380: before the coastal settle rule its water stood 2 blocks
            // over the sea in a step (`mouthprobe point 7 472 -380`). Wide, then close.
            "river_mouth" => (
                Vec3::new(452.0, 60.0, -350.0),
                (-32.0f32).atan2(22.0),
                (-13.0f32 / 38.8).atan(),
            ),
            "river_mouth_close" => (
                Vec3::new(462.0, 52.0, -366.0),
                (-14.0f32).atan2(10.0),
                (-5.0f32 / 17.2).atan(),
            ),
            // Rivers running into a lake on seed 7 (lake at x -240, z -368): before the join fix, strips of dry ground
            // stood across the water along the river banks, each with its own foam. Wide, then close.
            "lake_join" => (
                Vec3::new(-200.0, 112.0, -325.0),
                (-40.0f32).atan2(-42.0),
                (-37.0f32 / 58.0).atan(),
            ),
            "lake_join_close" => (
                Vec3::new(-222.0, 92.0, -340.0),
                (-25.0f32).atan2(-18.0),
                (-17.0f32 / 31.0).atan(),
            ),
            // Water part 3 (12 Dec): river and lake beds are troughs with pools, riffles and lumps, deeper in the middle.
            // Under the lake of `lake_join` (water top 75, bed down to 66), looking west across it, and from above;
            // then under the river of `water_mouth` (water top 49, bed 44), looking along the channel.
            "lake_bed_under" => (Vec3::new(-222.0, 71.5, -366.0), std::f32::consts::PI, -0.28),
            "lake_bed_top" => (Vec3::new(-206.0, 90.0, -368.0), std::f32::consts::PI, -0.62),
            "river_bed_under" => (Vec3::new(-252.0, 46.5, -64.0), 0.0, -0.18),
            // The origin plaza from above the pavilions (seed 7).
            "plaza" => (
                Vec3::new(0.0, 150.0, -110.0),
                std::f32::consts::FRAC_PI_2,
                -0.55,
            ),
            // Ground plants close up, one per biome, low and looking across the ground (seed 7). The spots come from
            // scanning the generator for each biome's grass (the nearest column found), eye 17 blocks up and 9 back, looking steeply down so tree tops do not hide the ground.
            // The rim of a wood on seed 7: dense forest to the west, thinning to bushes, saplings and lone trees
            // as the ground opens to the east (`terrain.rs`, the forest rim). Eye 12 blocks above the ground.
            "forest_edge" => (Vec3::new(-70.0, 91.6, -226.0), 0.0, -0.15),
            // The same rim from higher and further back, so the thinning reads across the whole edge.
            // The same view also serves as the forest check for the god rays (godrays.rs): the sun comes through the gaps.
            "forest_edge_wide" | "godrays_forest" => (Vec3::new(-40.0, 105.0, -262.0), 0.35, -0.22),
            "plants_meadow" => (Vec3::new(-229.0, 133.0, -229.0), FRAC_PI_4, -0.7),
            "plants_forest" | "plants_winter" => (Vec3::new(91.0, 68.0, -101.0), FRAC_PI_4, -0.75),
            "plants_autumn" | "plants_night" => (Vec3::new(-101.0, 72.0, -101.0), FRAC_PI_4, -0.75),
            // Double-tall grass and ferns up close (seed 7): each spot is a dense cluster of double-tall plants the
            // scan found in that biome (`orvale_core::placement`), seen from eye height 4 blocks away.
            "tall_meadow" => (Vec3::new(388.0, 50.4, 671.0), FRAC_PI_4, -0.12),
            // The same two places from a wider, higher view: the ferns and double-tall plants fill the middle distance,
            // so the half-detail step (`TERRANE_HEAVY_LOD`) and the plants' cost read at their working range (seed 7).
            "tall_meadow_vista" => (Vec3::new(376.0, 62.0, 656.0), FRAC_PI_4, -0.22),
            "tall_pine_vista" => (Vec3::new(-38.0, 87.0, -493.0), FRAC_PI_4, -0.22),
            "tall_pine" => (Vec3::new(-26.0, 74.4, -481.0), FRAC_PI_4, -0.12),
            "plants_pine" => (Vec3::new(-129.0, 105.0, -293.0), FRAC_PI_4, -0.75),
            "plants_highland" => (Vec3::new(-261.0, 158.0, -261.0), FRAC_PI_4, -0.75),
            "plants_steppe" => (Vec3::new(139.0, 71.0, -133.0), FRAC_PI_4, -0.75),
            "plants_desert" => (Vec3::new(175.0, 73.0, -157.0), FRAC_PI_4, -0.75),
            "plants_snow" => (Vec3::new(-485.0, 122.0, 483.0), FRAC_PI_4, -0.75),
            // The grass model variants up close (17 Dec 2026, seed 7): the densest patch of each kind a scan found
            // (`grasscensus find <family> 7 <biome>`), seen from 4.5 blocks back each way and 3.4 above the ground.
            "grass_variants" => (Vec3::new(483.5, 51.4, 547.5), FRAC_PI_4, -0.32),
            "dry_grass_beach" => (Vec3::new(355.5, 50.4, -120.5), FRAC_PI_4, -0.32),
            "dry_grass_desert" => (Vec3::new(231.5, 50.4, -44.5), FRAC_PI_4, -0.32),
            "red_shrub" => (Vec3::new(479.5, 68.4, -440.5), FRAC_PI_4, -0.32),
            // The Pack's book: `hud_book`, `hud_book_skills`, `hud_book_track_mining_2`, and `hud_book_swap_40` for the
            // swap between gear and the book held 40% through. They stand where the other Pack presets do.
            book if book.starts_with("hud_book") => (
                Vec3::new(0.0, ground + terrane_core::player::EYE_HEIGHT, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.12,
            ),
            // The title panorama with the camera turned to a fixed yaw in degrees (`title_yaw_90+title`). One shot
            // per side, so a check sees every direction the title camera can face (see `title_yaw` in frame.rs).
            turn if turn.starts_with("title_yaw_") => {
                // The capture presets are placed round the origin, which is the spawn on mainland seeds (seed 7 is one).
                let (eye, yaw, pitch) = orvale_core::village::spawn_view([0.0, 0.0], ground);
                (Vec3::from_array(eye), yaw, pitch)
            }
            // The rarity mockups: `hud_rarity_hotbar_<look>` stands where the hotbar presets do, and
            // `hud_rarity_pack_<look>` and `hud_rarity_creative_<look>` where the Pack presets do (see `rarity_capture_look`).
            fx if fx.starts_with("hud_iconfx_hotbar") || fx.starts_with("hud_iconfx_burst") => (
                Vec3::new(0.0, ground + terrane_core::player::EYE_HEIGHT, -14.0),
                std::f32::consts::FRAC_PI_2,
                -0.4,
            ),
            // The pickup streak, `ms` after the last gain (`hud::pickup_capture`), on the drop lab's plate.
            fx if fx.starts_with("hud_pickup_t") => (
                Vec3::from_array(orvale_core::drop_lab::eye(terrane_core::player::EYE_HEIGHT)),
                std::f32::consts::FRAC_PI_2,
                -0.2,
            ),
            fx if fx.starts_with("hud_iconfx_pack") => (
                Vec3::new(0.0, ground + terrane_core::player::EYE_HEIGHT, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.12,
            ),
            rarity if rarity.starts_with("hud_rarity_hotbar") => (
                Vec3::new(0.0, ground + terrane_core::player::EYE_HEIGHT, -14.0),
                std::f32::consts::FRAC_PI_2,
                -0.4,
            ),
            rarity if rarity.starts_with("hud_rarity_") => (
                Vec3::new(0.0, ground + terrane_core::player::EYE_HEIGHT, 12.0),
                -std::f32::consts::FRAC_PI_2,
                -0.12,
            ),
            // Ground-level looks along a trail, a few blocks out from spawn, on three seeds. Each preset starts its own
            // world (`seed` below), at a point on the trail's centre line: eye height, looking along the path.
            "trail_s7" => (
                Vec3::new(16.0, 61.4, 94.0),
                std::f32::consts::FRAC_PI_2,
                -0.14,
            ),
            "trail_s2026" => (
                Vec3::new(-611.0, 69.6, -482.0),
                -std::f32::consts::FRAC_PI_2,
                -0.14,
            ),
            "trail_s1" | "ambient_day" | "ambient_night" => {
                (Vec3::new(-46.0, 55.6, 0.0), std::f32::consts::PI, -0.14)
            }
            // The ambient life in a summer forest (seed 2026), by day: birds and butterflies among trees.
            "ambient_forest_day" => (
                Vec3::new(-611.0, 69.6, -482.0),
                -std::f32::consts::FRAC_PI_2,
                -0.14,
            ),
            // Leaves falling off the canopy (15 Dec): just under the crown edge of the broadleaf trees west of the
            // village, looking across it, so the flakes drift past the lit leaves (seed 7).
            "leaf_fall" => (Vec3::new(-207.0, 74.0, 84.0), 0.3, -0.2),
            // Inside a cherry grove (seed 7, cherry patch near (290, -380), ground 78): pink canopy overhead, petals
            // drifting down past the trunks.
            "leaf_fall_grove" => (Vec3::new(288.0, 80.0, -378.0), 0.0, -0.1),
            // Maple Spruce at the exact spot the PC check used (seed 7, eye 73).
            "leaf_fall_maple" => (Vec3::new(-207.0, 73.0, 84.0), 0.3, -0.2),
            other => return Err(format!("unknown preset '{other}'")),
        };
        out.push(Pose {
            name: name.to_string(),
            pos,
            yaw,
            pitch,
            seed: match base {
                "trail_s7" => Some(7),
                "trail_s2026" => Some(2026),
                "trail_s1" | "ambient_day" | "ambient_night" => Some(1),
                "ambient_forest_day" => Some(2026),
                "leaf_fall" | "leaf_fall_grove" | "leaf_fall_maple" => Some(7),
                _ => None,
            },
            sun: sea_sun(base),
            night: night_of(name),
        });
    }
    Ok(out)
}

/// The night for a named preset: the village at full night, lanterns lit. None keeps the game's time of day.
/// Any preset with a `+night` part is at full night too (the clock is set in sky.rs), so a figure can stand there.
fn night_of(name: &str) -> Option<f32> {
    let base = name.split('+').next().unwrap_or(name);
    let night_part = name.split('+').any(|p| p == "night");
    match base {
        _ if night_part => Some(1.0),
        "night_village"
        | "night_indoor_block"
        | "night_door_block"
        | "village_tavern_night"
        | "village_lamppost_night"
        | "village_market_night" => Some(1.0),
        _ => None,
    }
}

/// The sun for a named sea preset, or None for the game's own sun. Directions are not normalized here.
/// noon_village keeps the game's sun, so its `+h=` hour moves the shadows (a fixed sun there hid that).
fn sea_sun(base: &str) -> Option<[f32; 3]> {
    match base {
        "sea_high_noon" => Some([0.3, 0.9, 0.3]),
        "sea_high_back" => Some([-0.74, 0.34, -0.42]),
        _ => None,
    }
}

/// Read a script file into poses and the output folder.
fn script(path: &str) -> Result<(Vec<Pose>, PathBuf), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("read {path}: {e}"))?;
    let mut poses = Vec::new();
    let mut out = PathBuf::from("captures");
    let mut pending_seed: Option<u64> = None;
    // Set by a `sun` line; every shot after it uses that sun until the next `sun` line.
    let mut cur_sun: Option<[f32; 3]> = None;
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let at = |msg: &str| format!("{path}:{}: {msg}", n + 1);
        let mut t = line.split_whitespace();
        match t.next() {
            Some("out") => out = PathBuf::from(t.next().ok_or_else(|| at("out needs a folder"))?),
            Some("sun") => {
                cur_sun = match t.next() {
                    Some("default") => None,
                    Some(tok) => {
                        let mut all = std::iter::once(tok).chain(t.by_ref());
                        let v = nums(&mut all, 3).map_err(|e| at(&e))?;
                        Some([v[0], v[1], v[2]])
                    }
                    None => return Err(at("sun needs x y z, or 'default'")),
                };
            }
            Some("seed") => {
                let tok = t.next().ok_or_else(|| at("seed needs a number"))?;
                pending_seed = Some(
                    tok.parse::<u64>()
                        .map_err(|_| at(&format!("'{tok}' is not a seed")))?,
                );
            }
            Some("shot") => {
                let name = t.next().ok_or_else(|| at("shot needs a name"))?.to_string();
                let v = nums(&mut t, 5).map_err(|e| at(&e))?;
                poses.push(Pose {
                    name,
                    pos: Vec3::new(v[0], v[1], v[2]),
                    yaw: v[3],
                    pitch: v[4],
                    seed: pending_seed.take(),
                    sun: cur_sun,
                    night: None,
                });
            }
            Some("path") => {
                let name = t.next().ok_or_else(|| at("path needs a name"))?.to_string();
                let steps = nums(&mut t, 1).map_err(|e| at(&e))?[0] as usize;
                let (a, b) = (
                    nums(&mut t, 5).map_err(|e| at(&e))?,
                    nums(&mut t, 5).map_err(|e| at(&e))?,
                );
                if steps == 0 {
                    return Err(at("path needs at least one step"));
                }
                for i in 0..steps {
                    let f = if steps == 1 {
                        0.0
                    } else {
                        i as f32 / (steps - 1) as f32
                    };
                    let lerp = |k: usize| a[k] + (b[k] - a[k]) * f;
                    poses.push(Pose {
                        name: format!("{name}_{i:03}"),
                        pos: Vec3::new(lerp(0), lerp(1), lerp(2)),
                        yaw: lerp(3),
                        pitch: lerp(4),
                        seed: if i == 0 { pending_seed.take() } else { None },
                        sun: cur_sun,
                        night: None,
                    });
                }
            }
            Some(other) => return Err(at(&format!("unknown command '{other}'"))),
            None => {}
        }
    }
    Ok((poses, out))
}

fn nums<'a>(t: &mut impl Iterator<Item = &'a str>, count: usize) -> Result<Vec<f32>, String> {
    (0..count)
        .map(|_| {
            let tok = t.next().ok_or("missing number")?;
            tok.parse::<f32>()
                .map_err(|_| format!("'{tok}' is not a number"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(name: &str) -> Pose {
        Pose {
            name: name.to_string(),
            pos: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            seed: None,
            sun: None,
            night: None,
        }
    }

    #[test]
    fn current_stays_on_the_last_pose_after_the_final_shot() {
        let mut c = Capture::new(vec![pose("a"), pose("b")], PathBuf::from("/tmp/unused"));
        assert_eq!(c.current().name, "a");
        c.skip();
        assert_eq!(c.current().name, "b");
        c.skip();
        assert!(c.done);
        // Past the end must not panic, and it names the last pose.
        assert_eq!(c.current().name, "b");
        assert_eq!(c.night(), None);
    }

    /// Every preset name written in `presets()` must still load. An unknown name makes the game stop at start, so a
    /// renamed or removed preset breaks `gpu_check.ps1` and the docs that name it. The names are read from this
    /// file's own source: the `if base == "x"` blocks and the top-level match arms (12 spaces in).
    #[test]
    fn every_preset_name_loads() {
        let src = include_str!("capture.rs");
        let start = src.find("fn presets(").expect("presets()");
        let end = src[start..]
            .find("unknown preset")
            .expect("end of presets()")
            + start;
        let mut names: Vec<String> = Vec::new();
        for line in src[start..end].lines() {
            let quoted = |part: &str| -> Vec<String> {
                part.split('"')
                    .skip(1)
                    .step_by(2)
                    .map(str::to_string)
                    .collect()
            };
            if let Some(rest) = line.strip_prefix("        if base == ") {
                let head = rest.split('{').next().unwrap_or(rest);
                names.extend(quoted(head));
            } else if line.starts_with("            \"") {
                if let Some((head, _)) = line.split_once("=>") {
                    names.extend(quoted(head));
                }
            }
        }
        assert!(
            names.len() > 100,
            "found only {} preset names, the scan is broken",
            names.len()
        );
        let mut failed = Vec::new();
        for name in &names {
            if let Err(e) = presets(name, 70.0) {
                failed.push(format!("{name}: {e}"));
            }
        }
        assert!(failed.is_empty(), "presets that do not load: {failed:?}");
    }
}

/// Views of the real-terrain spots for connected ground, for the `blend_biome` preset. The world is generated for seed 7
/// (the default world) and scanned near the origin. A spot is a pair of neighbouring columns whose visible tops are the
/// two blocks: a grass-type border at one height, a path against gravel or clay at one height (`blend_path_gravel`),
/// and a path one block off that (`blend_path_step`, a stepped edge). Each view stands about 4 blocks out, looking at
/// the edge. A spot that is not found is left out and logged.
fn blend_spots() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    use std::sync::Arc;
    use terrane_core::block::{Block, BlockId};
    use terrane_core::gen::Generator;
    use terrane_core::plan::WorldPlan;
    use terrane_core::terrain::Column;
    use terrane_core::CS;
    let g = Generator::new(Arc::new(WorldPlan::new(7)));
    let column = |x: i32, z: i32| -> Column {
        let s = CS as i32;
        let cols = g.columns(0, x.div_euclid(s), z.div_euclid(s));
        cols[(x.rem_euclid(s) + z.rem_euclid(s) * s) as usize]
    };
    // The block a viewer sees on top of a column.
    let shown = |c: &Column| -> BlockId {
        if c.cover != 0 {
            c.cover
        } else {
            c.top as BlockId
        }
    };
    let grass: Vec<BlockId> = [
        Block::Grass,
        Block::ForestGrass,
        Block::OliveGrass,
        Block::PineGrass,
        Block::WornGrass,
    ]
    .map(|b| b as BlockId)
    .to_vec();
    let path = Block::Path as BlockId;
    let loose = [Block::Gravel as BlockId, Block::Clay as BlockId];
    let (mut border, mut flat, mut step) = (None, None, None);
    let (mut paths, mut gravels, mut clays) = (0u32, 0u32, 0u32);
    'scan: for x in -640..640 {
        for z in -640..640 {
            let (a, b) = (column(x, z), column(x + 1, z));
            let dh = (a.height - b.height).abs();
            if dh > 1 {
                continue;
            }
            let (sa, sb) = (shown(&a), shown(&b));
            paths += u32::from(sa == path);
            gravels += u32::from(sa == Block::Gravel as BlockId);
            clays += u32::from(sa == Block::Clay as BlockId);
            // Clay lies on river and lake beds, so the path pair may be under water; the grass border must be dry.
            let dry = a.water <= a.height && b.water <= b.height;
            if dry
                && dh == 0
                && border.is_none()
                && sa != sb
                && grass.contains(&sa)
                && grass.contains(&sb)
            {
                border = Some((x, z, a.height));
            }
            if (sa == path && loose.contains(&sb)) || (sb == path && loose.contains(&sa)) {
                if dh == 0 && flat.is_none() {
                    flat = Some((x, z, a.height));
                } else if dh == 1 && step.is_none() {
                    step = Some((x, z, a.height.max(b.height)));
                }
            }
            if border.is_some() && flat.is_some() && step.is_some() {
                break 'scan;
            }
        }
    }
    eprintln!("blend_biome: scan saw {paths} path, {gravels} gravel and {clays} clay tops");
    // A view from the south, about 4 blocks out and 4 up, looking at the edge between x and x + 1.
    let look = |name, (x, z, h): (i32, i32, i32)| {
        let eye = [x as f32 + 0.5, h as f32 + 4.0, z as f32 - 3.5];
        let target = [x as f32 + 1.0, h as f32 + 1.0, z as f32 + 0.5];
        let (dx, dy, dz) = (target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]);
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    let mut out = Vec::new();
    match border {
        Some(s) => out.push(look("blend_biome_border", s)),
        None => eprintln!("blend_biome: no grass-type border found near the origin on seed 7"),
    }
    match flat {
        Some(s) => out.push(look("blend_path_gravel", s)),
        None => eprintln!(
            "blend_biome: no flat path against gravel or clay found near the origin on seed 7"
        ),
    }
    match step {
        Some(s) => out.push(look("blend_path_step", s)),
        None => eprintln!(
            "blend_biome: no stepped path against gravel or clay found near the origin on seed 7"
        ),
    }
    out
}
