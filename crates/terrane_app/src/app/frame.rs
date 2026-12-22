//! One frame of the app: the capture script's pose, the pause menu, the player, the world's finished
//! chunks, the camera and sun matrices, the draw, and the capture save and title bar.
use super::rest_cam;
use super::App;
use crate::capture::Shot;
use crate::cull;
use crate::render::shadow::shadow_matrix;
use crate::render::Globals;
use crate::worker::{Cmd, Msg};
use glam::Vec3;
use orvale_core::mode::GameMode;
use orvale_core::perks::Perk;
use std::time::Instant;

/// The Garden's dimension id (`thinway`), and the middle of its arrival green where its people stand.
const GARDEN_DIM: u32 = 1;
const GARDEN_GREEN: [f32; 2] = [0.0, 176.0];
use terrane_core::block::BlockId;

/// How fast the title screen's camera turns, in radians per second (about one turn in a minute).
/// Most messages taken from the world thread in one frame, and the time (seconds) after which a frame stops taking
/// more than the first 48. See the receive loop in `App::frame`.
const UPLOAD_MAX_MSGS: u32 = 1024;
const UPLOAD_BUDGET_SECS: f32 = 0.004;

/// Seconds a frame may spend taking chunks. A direct capture (TERRANE_CAPTURE_DIRECT, tools/snap.sh) takes a generous
/// second: nobody watches its frames, and on the software GPU a frame is slow, so the small budget made a view wait
/// for many frames to take its chunks in.
fn upload_budget() -> f32 {
    static B: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *B.get_or_init(|| {
        if std::env::var_os("TERRANE_CAPTURE_DIRECT").is_some() {
            1.0
        } else {
            // `TERRANE_UPLOAD_MS` tries another budget, for timing loads.
            std::env::var("TERRANE_UPLOAD_MS")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .filter(|v| v.is_finite() && *v >= 0.0)
                .map_or(UPLOAD_BUDGET_SECS, |ms| ms / 1000.0)
        }
    })
}
/// Upload time a frame may spend replaying a dimension's held chunks after the walk-in.
const DIM_REPLAY_SECS: f32 = 0.012;
/// Past this many seconds a frame stops taking messages even below its 48: when the streaming threads slow the main one
/// down, 48 chunks have taken over 100 ms (PC, 21 Dec). A frame that is slow anyway may spend a quarter of its time
/// here, so a weak machine still loads; a capture takes its 48.
const UPLOAD_HARD_SECS: f32 = 0.015;

/// `UPLOAD_HARD_SECS`, or `TERRANE_UPLOAD_HARD_MS=<ms>`; 0 turns the stop off (for measuring).
fn upload_hard() -> f32 {
    static SECS: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *SECS.get_or_init(|| {
        match std::env::var("TERRANE_UPLOAD_HARD_MS")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
        {
            Some(ms) if ms <= 0.0 => f32::INFINITY,
            Some(ms) => ms / 1000.0,
            None => UPLOAD_HARD_SECS,
        }
    })
}

const TITLE_TURN_RATE: f32 = 0.105;
/// The title camera: the middle of the plaza, this many blocks above the ground. The cairn's lantern is 10 blocks up,
/// so the eye sits about 5 blocks above the cairn top.
const TITLE_EYE_HEIGHT: f32 = 15.0;
const TITLE_EYE_XZ: f32 = 0.5;
/// Looking a little down (radians), so the horizon and the treeline sit in the upper part of the frame.
const TITLE_PITCH: f32 = -0.14;
/// The view distance (in chunks) the world streams while the title screen is open. The title only shows the plaza
/// and the land round it, so it loads this many chunks instead of the player's view; the rest streams after Play.
// Note: `lod::select` raises any radius below MIN_RADIUS (6), so this 4 streams the same 3,056 chunks as 6.
const TITLE_VIEW_CHUNKS: i32 = 4;
use terrane_ui::glass::Panel;

/// Whether the aim and the target outline are live in this mode: only when a block can be broken or placed.
pub(crate) fn aim_live(mode: GameMode) -> bool {
    mode.can_break() || mode.can_place()
}

#[cfg(test)]
mod aim_tests {
    use super::*;

    #[test]
    fn adventure_has_no_aim() {
        assert!(!aim_live(GameMode::Adventure));
    }

    #[test]
    fn survival_and_creative_aim() {
        assert!(aim_live(GameMode::Survival));
        assert!(aim_live(GameMode::Creative));
    }
}

/// The wave clock during capture: fixed, so the water looks the same on every run.
const CAPTURE_WAVE_TIME: f32 = 12.0;
/// The near clip plane, in blocks. Smaller than the body's half width (0.3), so an eye pressed against a wall does
/// not see into the block in front of it.
const NEAR: f32 = 0.1;
/// A mining tick's level against the world volume. A break's own sound plays at full level.
const HIT_TICK_GAIN: f32 = 0.6;

/// `spot` with its height set to the ground under it: the top of the highest solid block in its cell, so an item
/// or a figure set down there stands on the terrain and not inside a block. Keeps the height it had while the
/// chunk under it has not arrived.
pub(super) fn floor_of(collision: &crate::player::Collision, spot: Vec3) -> Vec3 {
    let cell = [spot.x.floor() + 0.5, spot.y + 6.0, spot.z.floor() + 0.5];
    let y = collision.ground_under(cell).unwrap_or(spot.y);
    Vec3::new(spot.x, y, spot.z)
}

impl App {
    /// One frame of the app. The order is load-bearing (capture poses first, then the menu, then the player,
    /// then the world's chunks, then the draw). See docs/engine/APP_STRUCTURE.md.
    /// True while a capture is taken with TERRANE_CAPTURE_CLEAN: no HUD, overlay or chat is drawn.
    pub(super) fn capture_clean(&self) -> bool {
        self.capture.as_ref().is_some_and(|c| c.clean)
    }

    /// Runs the world's slow state forward by `secs` of time spent away: furnaces (quarter-second ticks), then the
    /// clock and weather in half-minute steps. Creatures and drops are not simulated (they are not worth the CPU).
    /// Bounded to six hours so a laptop asleep overnight is not a long freeze.
    fn catch_up(&mut self, secs: f32) {
        let secs = secs.clamp(0.0, 6.0 * 3600.0);
        let t = Instant::now();
        let mut left = secs;
        // Furnaces: at most 2 minutes of ticks (a furnace finishes its stack in less).
        let mut f = left.min(120.0);
        while f > 0.0 {
            let step = f.min(0.25);
            orvale_core::containers::furnace::tick_all(
                &mut self.hud.containers,
                &mut self.furnace_carry,
                step,
            );
            f -= step;
        }
        self.furnace_xp();
        let running = !self.game.menu_open();
        while left > 0.0 {
            let step = left.min(30.0);
            self.sky.step(step, running);
            let sun_y = self.sky.time.sun_dir(&self.sky.cal)[1];
            self.weather.step(
                step,
                &self.sky.cal,
                self.seed,
                self.sky.time,
                sun_y,
                running,
            );
            left -= step;
        }
        if secs > 5.0 {
            eprintln!(
                "caught up {secs:.0} s of away time in {:.1} ms",
                t.elapsed().as_secs_f32() * 1e3
            );
        }
    }

    pub(super) fn frame(&mut self) {
        let t_frame = Instant::now();
        crate::watchdog::frame_start();
        let mut lap = crate::frame_stats::Lap::start();
        crate::startup::mark("frame_start");
        self.poll_switch();
        self.capture_pose();
        // The menu span splits into the script step and the menu step, so a slow frame names which one took the time.
        let t_script = Instant::now();
        self.script_frame();
        let script_ms = t_script.elapsed().as_secs_f32() * 1e3;
        self.game.set_hub_time(self.sky.time);
        let t_menu = Instant::now();
        self.menu_frame();
        let menu_ms = t_menu.elapsed().as_secs_f32() * 1e3;
        self.music_frame();
        lap.end(crate::frame_stats::MENU);
        crate::startup::mark("menu_frame");
        self.sync_world_view();
        lap.end(crate::frame_stats::WORLD);
        self.toast_frame();
        lap.end(crate::frame_stats::TOAST);
        self.chat_frame();
        lap.end(crate::frame_stats::CHAT);
        let now = Instant::now();
        // The raw time between frames feeds the FPS counter; the pacer's step moves the camera.
        self.fps.tick((now - self.last).as_secs_f32());
        // A smoothed step, so each frame moves the camera the same distance (see pacing.rs).
        let mut raw_gap = (now - self.last).as_secs_f32();
        if super::fixed_clock() {
            raw_gap = 1.0 / 60.0;
            self.sim_clock += raw_gap;
        }
        let dt = self.pacer.step(raw_gap);
        // Time the camera step could not cover (a window kept at 1 frame a second, or minimized) still happened in
        // the world: furnaces, the clock and the weather catch up below, in bounded steps.
        if self.was_away && raw_gap > crate::pacing::MAX_STEP * 1.5 {
            self.catch_up(raw_gap - dt);
        }
        self.was_away = !self.focused;
        // The HUD's hide move eases with the frame time, so a hold or a repaint never skips the middle of it.
        self.ui_shown.step(dt);
        self.last = now;
        // The equipped-item title follows the selected hotbar key and the item in it.
        {
            let sel = self.profile.hotbar.selected();
            let name = self
                .profile
                .hotbar
                .binding(sel)
                .and_then(|s| self.profile.inventory.get(s))
                .map(held_name);
            self.item_title.update(dt, sel, name.as_deref());
        }
        // Furnaces burn on game time, lit or not, whether or not their menu is open.
        orvale_core::containers::furnace::tick_all(
            &mut self.hud.containers,
            &mut self.furnace_carry,
            dt,
        );
        self.furnace_xp();
        self.containers_frame(dt);
        self.update_player(dt);
        {
            let now = crate::app::clock_at(self.started, self.sim_clock);
            let feet = Vec3::from_array(self.player.body.feet);
            self.hud.pickup_extra = orvale_core::stats::totals(&self.profile)
                .get(orvale_core::stats::Stat::PickupRange)
                - orvale_core::stats::Stat::PickupRange.base();
            self.throw_released();
            // Thrown items fly and slide on the blocks before anything else looks at them.
            let collision = &self.collision;
            self.hud
                .step_tosses(now, |x, y, z| collision.solid_at(x, y, z));
            // `TERRANE_DROP_STORM`: stress drops through the real break path (nothing when unset).
            self.hud
                .storm_step(now, feet, |x, y, z| collision.solid_at(x, y, z));
            // Spectator walks over drops without taking them.
            if self.mode.mode().can_interact() {
                self.hud.pick_up(&mut self.profile, feet, now);
            }
            // A capture leaves its orbs where they are, so the frame shows them.
            let take =
                self.mode.mode().can_interact() && !self.vitals.dead && self.capture.is_none();
            if std::mem::take(&mut self.hud.xp.demo) {
                // Sample orbs for the `hud_xp` capture: a ring round the eye, resting just under it (the preset's eye
                // sits low over raised paving), so they show whichever way it faces.
                let floor = self.player.pos.y - 0.45;
                for k in 0..12 {
                    let a = k as f32 * std::f32::consts::TAU / 12.0;
                    let r = 2.6 + (k % 3) as f32 * 0.8;
                    let at = Vec3::new(feet.x + a.cos() * r, floor + 0.9, feet.z + a.sin() * r);
                    self.hud.spawn_orbs(at, floor, &[1 + k as u64 * 11, 3], now);
                }
            }
            let (gained, touched) = self.hud.step_orbs(feet, now, dt, take);
            if touched > 0 {
                self.hud.cues.push(orvale_core::sound::Event::XpOrb);
            }
            if gained > 0 && self.profile.xp.gain(gained) > 0 {
                self.hud.cues.push(orvale_core::sound::Event::XpLevelUp);
                let lv = self.profile.xp.level();
                self.notify(
                    orvale_core::notice::Kind::LevelUp,
                    &format!("XP Level {lv}"),
                    None,
                );
                self.xp_level_fx();
            }
        }
        if self.capture.is_none() {
            self.hearth_tick();
        }
        self.creatures_frame(dt);
        self.villagers_frame(dt);
        self.plates_frame(dt);
        self.sky_step(dt);
        self.wind
            .step(dt, self.capture.is_none() && !self.game.menu_open());
        lap.end(crate::frame_stats::PLAYER);
        let t_aim = Instant::now();
        self.update_aim();
        let aim_ms = t_aim.elapsed().as_secs_f32() * 1e3;
        self.button_frame();
        let t_mine = Instant::now();
        let crack = self.update_mining(dt);
        let mine_ms = t_mine.elapsed().as_secs_f32() * 1e3;
        lap.end(crate::frame_stats::AIM);
        let aim_split = (aim_ms, mine_ms);
        let t_view = Instant::now();
        let (fwd, right, up) = self.frame_view();
        let (fwd, right, up) = self.shaken(fwd, right, up);
        let view_ms = t_view.elapsed().as_secs_f32() * 1e3;
        let t_char = Instant::now();
        self.build_character_frame();
        let char_ms = t_char.elapsed().as_secs_f32() * 1e3;
        let clock = self.wave_clock();
        let t_eye = Instant::now();
        let eye = self.camera_eye();
        let eye_ms = t_eye.elapsed().as_secs_f32() * 1e3;
        // A slow character span names its part in the chunk log (TERRANE_CHUNK_LOG), for the launch audit.
        if view_ms + char_ms + eye_ms > 20.0 {
            crate::pool::log_mark(&format!(
                "slow character span: frame_view {view_ms:.1} ms, build_character_frame {char_ms:.1} ms, camera_eye {eye_ms:.1} ms"
            ));
        }
        lap.end(crate::frame_stats::CHARACTER);
        // Save news from the world thread, which the loop below queues. Notices need the whole app, so they are
        // said here, before the GPU is borrowed. A bed's answer and a broken respawn bed ride along.
        for news in std::mem::take(&mut self.save_news) {
            match news {
                Msg::Rest(rest) => self.on_rest(rest),
                Msg::Ate(food) => self.eat_slice(food),
                Msg::Broke(..) => self.forget_bed(),
                Msg::SaveFailed(e) => {
                    if !self.world_save_failing {
                        self.world_not_saved(
                            &e,
                            "Orvale keeps the changes in memory and tries again every 30 seconds.",
                        );
                    }
                }
                _ => self.world_saved_again(),
            }
        }
        // Farming XP from crop breaks last frame (queued by the break handler, which holds the GPU borrow).
        self.hud.no_seed_drops = !orvale_core::garden_rules::drops_seeds(self.travel_dimension());
        self.hud.auto_replant = self.hud.no_seed_drops;
        let farming = std::mem::take(&mut self.hud.pending_farming_xp);
        let farming = farming + self.profile.collections.take_pending_xp();
        self.farming_xp(farming);
        let mining = std::mem::take(&mut self.hud.pending_mining_xp);
        self.award_skill_xp(orvale_core::buttons::Skill::Mining, mining);
        let foraging = std::mem::take(&mut self.hud.pending_foraging_xp);
        self.award_skill_xp(orvale_core::buttons::Skill::Foraging, foraging);
        self.guide_frame();
        let Some(gpu) = self.gpu.as_mut() else { return };
        gpu.clock = clock;
        {
            // Rings where the body breaks the surface (water.rs `wade`): the surface crosses the body (wading, or
            // swimming at the top), whether or not the eye itself is under.
            let b = &self.player.body;
            let crosses = b.in_water && b.water_top > b.feet[1] && b.water_top < b.feet[1] + 2.0;
            let top = if crosses { b.water_top } else { 0.0 };
            let speed = (b.vel[0] * b.vel[0] + b.vel[2] * b.vel[2]).sqrt();
            gpu.water.wade(b.feet, top, speed, clock);
            let eye = self.player.pos.to_array();
            let falls =
                gpu.water
                    .falls_near(eye, crate::water_fx::FALL_REACH, crate::water_fx::FALL_MAX);
            // The falls' roar follows the same feet the spray comes from.
            self.falls_loud = orvale_core::sound::ambient::falls_level(falls.iter().map(|f| {
                let d =
                    ((f[0] - eye[0]).powi(2) + (f[1] - eye[1]).powi(2) + (f[2] - eye[2]).powi(2))
                        .sqrt();
                (d, f[3])
            }));
            self.water_fx.daylight = self.sky.time.daylight(&self.sky.cal);
            self.water_fx.update(
                dt,
                eye,
                &falls,
                b.feet,
                b.in_water,
                b.water_top,
                -b.vel[1],
                b.submerged,
            );
            self.flame_fx.update(dt, eye);
        }
        gpu.set_cracks(crack);
        // Take finished chunks from the world thread, a limited number per frame so frames stay even.
        self.travel.stage(gpu);
        crate::mesher::set_playing(!self.game.title_showing() && !self.spawn_settle);
        let replaying = !self.travel.held.is_empty();
        crate::startup::mark("chunks_in");
        let t_recv = Instant::now();
        let mut msgs = 0u32;
        // At least 48 messages a frame, as before. While the frame is still cheap (under UPLOAD_BUDGET_SECS spent
        // here) take more, up to UPLOAD_MAX_MSGS, so a backlog after a teleport clears in a few frames, not seconds.
        // A slow machine stops at 48 or the first message past the budget, so frames stay even.
        for n in 0..UPLOAD_MAX_MSGS {
            // Right after a walk-in the gateway wash covers the frame: spend more on held chunks (DIM_REPLAY_SECS).
            let budget = if replaying {
                DIM_REPLAY_SECS
            } else {
                upload_budget()
            };
            let spent = t_recv.elapsed().as_secs_f32();
            let hard =
                self.capture.is_none() && n >= 8 && spent > upload_hard().max(raw_gap * 0.25);
            if hard || (n >= 48 && spent > budget) {
                break;
            }
            let received = self.travel.next(&self.from_world);
            // The world counted each mesh, solid and prop it sent (see `worker::send_batch`); this one is taken.
            if let Ok(Msg::Mesh(..) | Msg::Solid(..) | Msg::Props(..)) = &received {
                self.backlog
                    .fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
                crate::load_log::chunk_taken();
            }
            // Only streaming work counts toward the settle gate. The stats heartbeat, the aim target and the
            // pending count are not chunk work, so a still camera with nothing to load can still settle.
            msgs += (received.is_ok()
                && !matches!(
                    received,
                    Ok(Msg::Stats(_))
                        | Ok(Msg::Target(_))
                        | Ok(Msg::Pending(_))
                        | Ok(Msg::Feet(..))
                        | Ok(Msg::Cactus(_))
                        | Ok(Msg::Surround(_))
                        | Ok(Msg::Drops(_))
                        | Ok(Msg::Ripe(_))
                )) as u32;
            match received {
                Ok(Msg::Pending(blocks)) => gpu.pool.set_pending(blocks),
                Ok(Msg::Mesh(p, verts, ranges, extra, lamps)) => {
                    gpu.shadow_caster_changed(p); // a shadow caster changed: redraw the sun's depth map if it is in the box
                    gpu.water.upload(&gpu.device, p, &extra);
                    gpu.pool.insert(
                        &gpu.device,
                        &gpu.queue,
                        p,
                        bytemuck::cast_slice(&verts),
                        ranges,
                        lamps,
                        &extra.fringe,
                    );
                }
                Ok(Msg::Drop(p)) => {
                    gpu.shadow_caster_changed(p);
                    gpu.pool.remove(&gpu.queue, p);
                    gpu.water.remove(p);
                    if p.lod == 0 {
                        self.collision.remove(p);
                        self.light.chunk_changed(p);
                        self.rain.chunk_changed(p);
                        gpu.props.remove_chunk([p.x, p.y, p.z]);
                        gpu.sea_props.remove_chunk([p.x, p.y, p.z]);
                    }
                }
                Ok(Msg::Props(p, props, prop_light)) => {
                    let cs = terrane_core::CS as f32;
                    // A seabed rock or seagrass can reach past its own cell (about two blocks across, and up to
                    // 2.3 blocks tall), so the chunk's box is padded for culling. Plants never need it, but it costs them nothing.
                    const PAD: f32 = 3.0;
                    let min = [
                        p.x as f32 * cs - PAD,
                        p.y as f32 * cs - PAD,
                        p.z as f32 * cs - PAD,
                    ];
                    let max = [
                        min[0] + cs + 2.0 * PAD,
                        min[1] + cs + 2.0 * PAD,
                        min[2] + cs + 2.0 * PAD,
                    ];
                    // Props at or below sea level are the seabed's; they go to the sea layer, which reaches farther.
                    // Each prop keeps its baked block light (None when block light is off). The seabed's props stay unlit.
                    self.flame_fx.chunk_props([p.x, p.y, p.z], &props);
                    let tagged = props
                        .into_iter()
                        .zip(prop_light.into_iter().chain(std::iter::repeat(0)));
                    let (sea, plants): (Vec<_>, Vec<_>) =
                        tagged.partition(|(q, _)| q.y <= terrane_core::SEA);
                    let plant_light: std::collections::HashMap<[i32; 3], u16> =
                        plants.iter().map(|(q, l)| ([q.x, q.y, q.z], *l)).collect();
                    let plants: Vec<_> = plants.into_iter().map(|(q, _)| q).collect();
                    let sea: Vec<_> = sea.into_iter().map(|(q, _)| q).collect();
                    gpu.props
                        .queue_chunk([p.x, p.y, p.z], min, max, plants, plant_light);
                    gpu.sea_props
                        .queue_chunk([p.x, p.y, p.z], min, max, sea, Default::default());
                }
                Ok(Msg::Solid(p, bits)) => {
                    self.collision.insert(p, bits);
                    self.light.chunk_changed(p);
                    self.rain.chunk_changed(p);
                }
                Ok(Msg::Rings(bounds)) => {
                    gpu.rings = crate::render::pack_rings(&bounds);
                    gpu.pool.set_rings(&gpu.queue, &bounds);
                }
                Ok(m @ (Msg::SaveFailed(_) | Msg::SaveRecovered)) => self.save_news.push(m),
                // Queued with the window's own save notes; `autosave` shows them.
                Ok(Msg::SaveNote(n)) => orvale_core::save::store::note(n),
                Ok(Msg::Structure(r)) => {
                    let now = crate::app::clock_at(self.started, self.sim_clock);
                    match r {
                        Ok((size, path)) => self.chat.log.push_link(
                            terrane_core::chat::Kind::System,
                            // One row, so it never wraps under the input box. The full path is the link, and
                            // `/admin structure character_select folder` shows the file too.
                            format!("Exported the hall ({size}). Click to show the file."),
                            path,
                            now,
                        ),
                        Err(e) => self.chat.log.push(terrane_core::chat::Kind::Error, e, now),
                    }
                }
                Ok(Msg::Synced(id)) => {
                    if let Some((want, done)) = self.settle_sync.as_mut() {
                        if *want == id {
                            *done = true;
                        }
                    }
                    if let Some(c) = self.capture.as_mut() {
                        if id == c.sync_id {
                            c.synced = true;
                        }
                    }
                }
                Ok(Msg::Feet(ground, at_feet)) => self.feet_blocks = (ground, at_feet),
                Ok(Msg::Cactus(touching)) => self.cactus_touch = touching,
                Ok(Msg::Surround(found)) => self.surround = found,
                Ok(Msg::Drops(found)) => self.leaf_drops.extend(found),
                Ok(Msg::Ripe(found)) => self.ripe_spots.extend(found),
                Ok(Msg::Target(target)) => {
                    self.aimed = target;
                    gpu.set_outline(
                        target.map(|a| (a.block, a.id)),
                        target.and_then(|a| a.other),
                        target.map(|a| a.around),
                    );
                }
                Ok(Msg::Stats(stats)) => self.world_stats = stats,
                // A sign put down opens its box, so it can be written on at once (its id carries the way it faces).
                Ok(Msg::SignPlaced(id, cell)) => self.sign_to_open = Some((id, cell)),
                Ok(Msg::BannerPlaced(id, cell)) => {
                    // A banner from a picked stack paints itself with the stack's design.
                    let key = self.profile.held_key();
                    if let (Some((_, mut d)), Some((_, b))) = (
                        orvale_core::banner_designs::split_key(key),
                        orvale_core::banners::banner_of(id),
                    ) {
                        d.state = b.index();
                        self.hud.banner_designs.insert(cell, d);
                    }
                }
                Ok(Msg::Placed(block, cell, slot)) => {
                    self.placed.put(block, cell);
                    // The world has put the block down. Survival takes one unit from the stack it came from, if that
                    // slot still holds the same block (the player may have moved on in the meantime).
                    if let Some(slot) = slot {
                        let same = self
                            .profile
                            .inventory
                            .get(slot)
                            .and_then(orvale_core::gameplay::inventory::placed_block)
                            == Some(block);
                        if same {
                            let _ = self.profile.inventory.take_one(slot);
                        }
                    }
                    if self.capture.is_none() {
                        if let Some(sound) = orvale_core::sound::placed(block) {
                            self.audio.play(sound, self.settings.world_gain());
                        }
                    }
                }
                // Flowing water landing after a drop: a splash where it lands, bigger for a taller fall.
                Ok(Msg::Splash(cell, fell)) => {
                    let at = [
                        cell[0] as f32 + 0.5,
                        cell[1] as f32 + 0.9,
                        cell[2] as f32 + 0.5,
                    ];
                    let force = ((fell as f32 - 1.0) / 9.0).clamp(0.0, 1.0);
                    self.splashes.push((at, force));
                }
                // A bed's answer needs the whole app: it is taken up with the save news, next frame.
                Ok(m @ Msg::Rest(_)) => self.save_news.push(m),
                Ok(m @ Msg::Ate(_)) => self.save_news.push(m),
                Ok(Msg::Plate(pressed, cell)) => {
                    let at = [
                        cell[0] as f32 + 0.5,
                        cell[1] as f32 + 0.1,
                        cell[2] as f32 + 0.5,
                    ];
                    let act = if pressed {
                        orvale_core::sound::Act::PlateDown
                    } else {
                        orvale_core::sound::Act::PlateUp
                    };
                    self.spot_sounds
                        .push((orvale_core::sound::Sound::Act(act), at));
                }
                Ok(Msg::Flap(open, cell)) => {
                    let at = [
                        cell[0] as f32 + 0.5,
                        cell[1] as f32 + 0.5,
                        cell[2] as f32 + 0.5,
                    ];
                    let sound = if open {
                        orvale_core::sound::Event::TrapOpen
                    } else {
                        orvale_core::sound::Event::TrapClose
                    };
                    self.spot_sounds
                        .push((orvale_core::sound::sound_for(sound), at));
                }
                Ok(Msg::Swung(list)) => {
                    // A door has no open flag of its own (a placed door is shut), so each swing of a door cell
                    // flips what we last heard. A double door's two leaves are one sound.
                    if let Some(first) = list.first() {
                        let cell = first.cell;
                        let opening = self.doors_open.insert(cell);
                        if !opening {
                            self.doors_open.remove(&cell);
                        }
                        let at = [
                            cell[0] as f32 + 0.5,
                            cell[1] as f32 + 1.0,
                            cell[2] as f32 + 0.5,
                        ];
                        // A fence gate is lighter than a door: its own creak and latch.
                        let block = terrane_core::player::Blocks::block(
                            &mut self.collision,
                            cell[0],
                            cell[1],
                            cell[2],
                        );
                        use orvale_core::sound::{Act, Event};
                        let sound = match (orvale_core::fence_gates::is_gate(block), opening) {
                            (true, true) => Event::Act(Act::GateOpen),
                            (true, false) => Event::Act(Act::GateClose),
                            (false, true) => Event::DoorOpen,
                            (false, false) => Event::DoorClose,
                        };
                        self.spot_sounds
                            .push((orvale_core::sound::sound_for(sound), at));
                    }
                    let now = crate::app::clock_at(self.started, self.sim_clock);
                    for s in list {
                        self.swings.start(s, now);
                    }
                }
                Ok(Msg::Used(kind, cell, slot)) => {
                    // A bucket trades itself for its partner once the world has done the work: an empty bucket
                    // that scooped water becomes a water bucket, and a water bucket that poured becomes empty.
                    use crate::worker::UseKind;
                    let swap = match kind {
                        UseKind::Scoop => Some((
                            orvale_core::farming::BUCKET,
                            orvale_core::farming::WATER_BUCKET,
                        )),
                        UseKind::Pour => Some((
                            orvale_core::farming::WATER_BUCKET,
                            orvale_core::farming::BUCKET,
                        )),
                        UseKind::Till
                        | UseKind::TillDamp
                        | UseKind::Plant(_)
                        | UseKind::Fertilize
                        | UseKind::BoneMeal
                        | UseKind::Door
                        | UseKind::Rest
                        | UseKind::Ignite
                        | UseKind::Snuff => None,
                    };
                    if let (Some(slot), Some((from, to))) = (slot, swap) {
                        swap_bucket_in(&mut self.profile.inventory, slot, from, to);
                    }
                    // A seed or a fertilizer is used up once the world has taken it (survival only: `slot` is None
                    // in creative). A fertilized crop puts up green motes.
                    if matches!(
                        kind,
                        UseKind::Plant(_) | UseKind::Fertilize | UseKind::BoneMeal
                    ) {
                        if let Some(slot) = slot {
                            let _ = self.profile.inventory.take_one(slot);
                        }
                    }
                    // Soil, water and seeds are heard where they are worked.
                    let worked = match kind {
                        UseKind::Till | UseKind::TillDamp => Some(orvale_core::sound::Act::Till),
                        UseKind::Plant(_) => Some(orvale_core::sound::Act::Sow),
                        UseKind::Scoop => Some(orvale_core::sound::Act::Scoop),
                        UseKind::Pour => Some(orvale_core::sound::Act::Pour),
                        _ => None,
                    };
                    if let Some(act) = worked {
                        let at = [
                            cell[0] as f32 + 0.5,
                            cell[1] as f32 + 0.8,
                            cell[2] as f32 + 0.5,
                        ];
                        self.spot_sounds
                            .push((orvale_core::sound::Sound::Act(act), at));
                    }
                    // A struck flame throws sparks; a pinched one a puff of smoke.
                    if matches!(kind, UseKind::Ignite | UseKind::Snuff) {
                        let (sound, at) = if kind == UseKind::Ignite {
                            self.flame_fx.strike(cell);
                            (
                                orvale_core::sound::Event::Act(orvale_core::sound::Act::Ignite),
                                cell,
                            )
                        } else {
                            self.flame_fx.snuff(cell);
                            (
                                orvale_core::sound::Event::Act(orvale_core::sound::Act::Snuff),
                                cell,
                            )
                        };
                        let at = [at[0] as f32 + 0.5, at[1] as f32 + 0.5, at[2] as f32 + 0.5];
                        self.spot_sounds
                            .push((orvale_core::sound::sound_for(sound), at));
                    }
                    // Rich Spread: fertilizer that took also feeds the crops all round that one.
                    if kind == UseKind::Fertilize
                        && orvale_core::perks::has(
                            &self.profile,
                            orvale_core::perks::Perk::RichSpread,
                        )
                    {
                        for [dx, dz] in orvale_core::perks::SPREAD_STEPS {
                            let at = [cell[0] + dx, cell[1], cell[2] + dz];
                            let _ = self.to_world.send(Cmd::Feed(at));
                        }
                    }
                    if matches!(kind, UseKind::Fertilize | UseKind::BoneMeal) {
                        let at = Vec3::new(
                            cell[0] as f32 + 0.5,
                            cell[1] as f32 + 0.3,
                            cell[2] as f32 + 0.5,
                        );
                        self.character.sprout(at, 10);
                        // The meal scatters, and the plant answers with a small green pop. Field borrows only:
                        // `gpu` holds `self` here.
                        if self.capture.is_none() {
                            for e in [
                                orvale_core::sound::Event::BoneMeal,
                                orvale_core::sound::Event::Sprout,
                            ] {
                                let sound = orvale_core::sound::sound_for(e);
                                let gain = self.settings.gain_for(sound.category());
                                self.audio.play(sound, gain);
                            }
                        }
                    }
                }
                Ok(Msg::Sown(index)) => {
                    let crop = orvale_core::crops::Crop::ALL.get(usize::from(index));
                    if let Some(crop) = crop.filter(|_| self.mode.mode().stocks_blocks()) {
                        let _ = self.profile.inventory.take_material(crop.seeds(), 1);
                    }
                }
                Ok(Msg::Reaped(id, block, cell)) => {
                    // A Grower cut this crop: the crop's normal loot (one set, no player perks) goes in its hands.
                    let nonce = (crate::app::clock_at(self.started, self.sim_clock).to_bits())
                        ^ id.wrapping_mul(0x9E37_79B9);
                    let rolled = orvale_core::gameplay::loot::salted(cell, nonce);
                    if let Some(key) = orvale_core::gameplay::loot::material_for_block(block, cell)
                    {
                        let n = orvale_core::gameplay::loot::main_drop_count(block, rolled, 1);
                        self.villagers.give(id, key, n);
                    }
                    if let Some((key, n)) =
                        orvale_core::gameplay::loot::seeds_for_block(block, rolled, 1)
                    {
                        self.villagers.give(id, key, u32::from(n));
                    }
                }
                Ok(Msg::Broke(block, cell)) => {
                    let now = crate::app::clock_at(self.started, self.sim_clock);
                    // Breaking the respawn bed (either half) forgets it, with the save news next frame.
                    if self.bed_spawn.is_some_and(|b| b.holds(cell)) {
                        self.save_news.push(Msg::Broke(block, cell));
                    }
                    // Every break rolls fresh: the crop-drop and Fortune rolls read a cell salted with this number.
                    let nonce = (crate::app::clock_at(self.started, self.sim_clock).to_bits())
                        ^ self
                            .hud
                            .break_nonce
                            .rotate_left(7)
                            .wrapping_add(0x9E37_79B9);
                    self.hud.break_nonce = nonce;
                    let rolled = orvale_core::gameplay::loot::salted(cell, nonce);
                    let count = super::character::skill_drop_count(
                        &mut self.buttons,
                        &self.profile.buttons,
                        block,
                        cell,
                    );
                    // Fortune (100 = one drop, 200 = two, 150 = a second half the time) adds copies of the main drop:
                    // Mining Fortune for ores and stone, Foraging Fortune for logs, Farming Fortune for wheat.
                    let mods = orvale_core::gameplay::pipeline::mining_mods(&self.profile);
                    let fortune = orvale_core::gameplay::loot::fortune_skill(block).map(|skill| {
                        use orvale_core::stats::Stat;
                        let t = orvale_core::stats::totals(&self.profile);
                        match skill {
                            orvale_core::buttons::Skill::Mining => {
                                t.get(Stat::MiningFortune) + mods.fortune * 100.0
                            }
                            orvale_core::buttons::Skill::Foraging => t.get(Stat::ForagingFortune),
                            _ => {
                                t.get(Stat::FarmingFortune)
                                    + orvale_core::gameplay::pipeline::farming_fortune(
                                        &self.profile,
                                    )
                            }
                        }
                    });
                    let count = count
                        + fortune.map_or(0, |f| {
                            orvale_core::gameplay::loot::fortune_extra(block, rolled, f)
                        });
                    // Stone, ore and logs train their skill, felled ones included (each sends its own break).
                    let trains = orvale_core::gameplay::loot::break_xp_skill(block)
                        .filter(|_| !self.placed.take(cell));
                    match trains {
                        Some(orvale_core::buttons::Skill::Mining) => {
                            self.hud.pending_mining_xp +=
                                orvale_core::gameplay::loot::MINING_BREAK_XP;
                        }
                        Some(orvale_core::buttons::Skill::Foraging) => {
                            self.hud.pending_foraging_xp +=
                                orvale_core::gameplay::loot::FORAGING_BREAK_XP;
                        }
                        _ => {}
                    }
                    // A ripe crop pays Farming XP. Only a ripe crop gets the skill's extra-drop chance and Farming Fortune
                    // (the hoe's own stat is part of Fortune): a young one, pulled early or replanted at once in the
                    // Garden, gives back just what it is worth, so replanting is never a way to multiply drops.
                    let count = match orvale_core::farming::crop_of(block) {
                        Some((crop, stage)) => {
                            self.hud.pending_farming_xp +=
                                u64::from(orvale_core::garden_rules::xp_for(crop, stage));
                            if stage < orvale_core::crops::RIPE {
                                1
                            } else {
                                count
                            }
                        }
                        // A cherry bush pays the same stage ladder; only a ripe one keeps the extra-drop rolls.
                        None => match orvale_core::cherry_bush::stage_of(block) {
                            Some(stage) => {
                                self.hud.pending_farming_xp +=
                                    u64::from(orvale_core::garden_rules::bush_xp(stage));
                                if stage < orvale_core::cherry_bush::RIPE {
                                    1
                                } else {
                                    count
                                }
                            }
                            None => count,
                        },
                    };
                    // Replant: a ripe crop is sown again from the bag. The Garden replants by itself.
                    if let Some((crop, stage)) = orvale_core::farming::crop_of(block) {
                        let seeded = !self.mode.mode().stocks_blocks()
                            || self.profile.inventory.count(crop.seeds()) > 0;
                        if stage >= orvale_core::crops::RIPE
                            && !self.hud.auto_replant
                            && seeded
                            && orvale_core::perks::has(
                                &self.profile,
                                orvale_core::perks::Perk::Replant,
                            )
                        {
                            let _ = self.to_world.send(Cmd::Sow(cell, crop.index()));
                        }
                    }
                    // Collections count what the break gives, the same drops the world spawns.
                    let mut tiers: Vec<(&str, Vec<u32>)> = Vec::new();
                    if let Some(key) =
                        orvale_core::gameplay::loot::material_for_block(block, rolled)
                    {
                        let n = orvale_core::gameplay::loot::main_drop_count(block, rolled, count);
                        let n = orvale_core::garden_rules::after_replant(
                            n,
                            self.hud.auto_replant
                                && orvale_core::garden_rules::replanted_on_break(block),
                        );
                        if n > 0 {
                            tiers.push((key, self.profile.collections.record(key, n)));
                        }
                    }
                    if let Some(key) =
                        orvale_core::gameplay::loot::bonus_drop(block, rolled, mods.ore_luck)
                    {
                        tiers.push((key, self.profile.collections.record(key, 1)));
                    }
                    // Ripe wheat also gives its seeds (1 to 3), counted the same way the world spawns them.
                    if let Some((key, n)) = orvale_core::gameplay::loot::seeds_for_block(
                        block, rolled, count,
                    )
                    .filter(|_| !self.hud.no_seed_drops || orvale_core::cherry_bush::is_bush(block))
                    {
                        tiers.push((key, self.profile.collections.record(key, u32::from(n))));
                    }
                    for (key, claimed) in tiers {
                        for tier in claimed {
                            super::notify::tier_up_effects(
                                &mut self.profile.collections,
                                &mut *self.game,
                                key,
                                tier,
                                now,
                                self.capture.is_none(),
                            );
                        }
                    }
                    // A broken banner takes its painting with it (either cell may be the one broken).
                    let mut painted = None;
                    if orvale_core::banners::is_banner(block) {
                        for c in [cell, [cell[0], cell[1] - 1, cell[2]]] {
                            if let Some(d) = self.hud.banner_designs.remove(&c) {
                                painted = Some(d);
                            }
                            if self.hud.banner_at.is_some_and(|(at, _)| at == c) {
                                self.hud.banner_at = None;
                            }
                        }
                    }
                    if orvale_core::signs::is_sign(block) {
                        self.sign_texts.remove(&cell);
                        if self.sign_edit.as_ref().is_some_and(|e| e.cell == cell) {
                            self.sign_edit = None;
                        }
                    }
                    // A broken chest or furnace spills what it held.
                    if orvale_core::containers::Kind::of_block(block).is_some() {
                        if let Some(mut held) = self.hud.containers.remove(&cell) {
                            let ground = Vec3::new(
                                cell[0] as f32 + 0.5,
                                cell[1] as f32,
                                cell[2] as f32 + 0.5,
                            );
                            for (n, stack) in held.take_all().into_iter().enumerate() {
                                let a = n as f32 * 2.399;
                                let off = Vec3::new(a.cos(), 0.0, a.sin()) * 0.25;
                                self.hud.spawn_from(stack, ground, ground + off, now);
                            }
                        }
                    }
                    let collision = &self.collision;
                    self.hud
                        .broke_n(block, cell, count, mods.ore_luck, now, |x, y, z| {
                            collision.solid_at(x, y, z)
                        });
                    // A painted banner drops as that painted banner (its design rides in the stack's key).
                    if let (Some(d), Some(base)) = (
                        painted,
                        orvale_core::gameplay::loot::material_for_block(block, cell),
                    ) {
                        let keyed = orvale_core::banner_designs::item_key(base, &d);
                        if let Some(drop) = self.hud.drops.iter_mut().rev().find(|x| {
                            matches!(&x.stack, orvale_core::gameplay::inventory::Stack::Material { key, .. } if *key == base)
                        }) {
                            if let orvale_core::gameplay::inventory::Stack::Material { key, .. } =
                                &mut drop.stack
                            {
                                *key = keyed;
                            }
                        }
                    }
                    let centre = Vec3::new(
                        cell[0] as f32 + 0.5,
                        cell[1] as f32 + 0.5,
                        cell[2] as f32 + 0.5,
                    );
                    if self.crop_fx_on && orvale_core::crop_fx::is_crop(block) {
                        // A cut crop: a small burst of its leaf and seed bits, and on a ripe one a short hand freeze.
                        let ripe = orvale_core::crop_fx::is_ripe(block);
                        orvale_core::crop_fx::burst(
                            &mut self.character.particles,
                            centre.to_array(),
                            orvale_core::blocks::color(block),
                            ripe,
                        );
                        if ripe {
                            self.character
                                .hand
                                .hit_stop(orvale_core::crop_fx::RIPE_STOP);
                        }
                    } else {
                        self.character
                            .break_burst(centre, orvale_core::blocks::color(block));
                    }
                    if let Some(amount) = orvale_core::blocks::def(block)
                        .and_then(|d| orvale_core::gameplay::xp::ore_xp(d.name))
                    {
                        let values = orvale_core::gameplay::xp::split(amount, 8);
                        self.hud.spawn_orbs(centre, cell[1] as f32, &values, now);
                    }
                    // Only the fields the sound needs, so the borrow of the GPU above does not conflict.
                    let crop_again = orvale_core::crop_fx::is_crop(block)
                        && self.hud.cut_sound_at.is_some_and(|at| now - at < 0.04);
                    if self.capture.is_none() && !crop_again {
                        if orvale_core::crop_fx::is_crop(block) {
                            self.hud.cut_sound_at = Some(now);
                        }
                        let cut = self
                            .crop_fx_on
                            .then(|| orvale_core::sound::crop_cut(block))
                            .flatten();
                        if let Some(sound) = cut.or_else(|| orvale_core::sound::broke(block)) {
                            self.audio.play(sound, self.settings.world_gain());
                        }
                    }
                }
                Ok(Msg::Barren(block, cell)) => {
                    let centre = Vec3::new(
                        cell[0] as f32 + 0.5,
                        cell[1] as f32 + 0.5,
                        cell[2] as f32 + 0.5,
                    );
                    self.character
                        .break_burst(centre, orvale_core::blocks::color(block));
                    if let Some(sound) =
                        orvale_core::sound::broke(block).filter(|_| self.capture.is_none())
                    {
                        self.audio.play(sound, self.settings.world_gain());
                    }
                }
                Ok(Msg::LeafFell(block, cell)) => {
                    // A leaf let go of by its felled tree: the break burst, a sapling one time in ten, and a rustle on
                    // some of them (a crown is hundreds of leaves).
                    let now = crate::app::clock_at(self.started, self.sim_clock);
                    let collision = &self.collision;
                    self.hud.broke_n(block, cell, 1, 0.0, now, |x, y, z| {
                        collision.solid_at(x, y, z)
                    });
                    let centre = Vec3::new(
                        cell[0] as f32 + 0.5,
                        cell[1] as f32 + 0.5,
                        cell[2] as f32 + 0.5,
                    );
                    self.character
                        .break_burst(centre, orvale_core::blocks::color(block));
                    let h = (cell[0].wrapping_mul(31) ^ cell[2].wrapping_mul(17) ^ cell[1]) as u32;
                    if self.capture.is_none() && h % 6 == 0 {
                        if let Some(sound) = orvale_core::sound::broke(block) {
                            self.audio.play(sound, self.settings.world_gain());
                        }
                    }
                }
                Err(_) => break,
            }
        }
        crate::load_log::add(crate::load_log::Stage::Upload, t_recv.elapsed());
        crate::load_log::took(msgs);
        // A capture's sample drops go down once the terrain under them has arrived: the capture waits for `synced`.
        if self.capture.as_ref().is_none_or(|c| c.synced) {
            if let Some((eye, forward)) = self.hud.demo_drops.take() {
                let collision = &self.collision;
                let plank = std::mem::take(&mut self.hud.demo_plank);
                crate::hud::spawn_demo(&mut self.hud, eye, forward, |spot| {
                    floor_of(collision, spot)
                });
                if plank {
                    crate::hud::spawn_plank_demo(&mut self.hud, eye, forward, |spot| {
                        floor_of(collision, spot)
                    });
                }
            }
        }
        // Prop buffers upload on a time budget, so a burst of chunks cannot stall one frame.
        let recv_ms = t_recv.elapsed().as_secs_f32() * 1e3;
        let t_pump = Instant::now();
        let pending = gpu
            .props
            .pump(&gpu.device, std::time::Duration::from_micros(1500))
            + gpu
                .sea_props
                .pump(&gpu.device, std::time::Duration::from_micros(1500));
        let pump_ms = t_pump.elapsed().as_secs_f32() * 1e3;
        lap.reset(); // recv and pump have their own fields
        let aspect = gpu.config.width as f32 / gpu.config.height.max(1) as f32;
        let fov = self.settings.fov_rad() * self.player.fov;
        let tan = (fov / 2.0).tan();
        let view_proj = glam::camera::rh::proj::directx::perspective(fov, aspect, NEAR, 9000.0)
            * glam::camera::rh::view::look_to_mat4(eye, fwd.normalize(), Vec3::Y);
        // A capture pose may carry its own sun (the sea presets); otherwise the game's sun applies. A pose
        // with its own sun redraws the sun's depth map every frame, since the map is keyed on the box alone.
        // The light comes from the sun by day and the moon by night (see app/sky.rs).
        let mut sky = self.sky.uniforms(
            self.settings
                .effective_cloud_quality(self.settings.saver_on(self.on_battery)),
            self.seed,
        );
        // A scene with its own light (the character hall) ignores the world's clock and weather.
        let scene_light = self.game.scene().and_then(|s| s.light);
        if let Some(l) = scene_light {
            let dir = Vec3::from_array(l.direction).normalize_or(Vec3::Y);
            let step = [i32::MAX, 0, 0];
            sky.light_moved = self.sky.light_step != Some(step);
            self.sky.light_step = Some(step);
            sky.light = dir;
            sky.light_strength = l.strength;
            sky.moon_light = l.moon;
            // The sun is held well below the horizon (deep night) and the moon high, so the sky through the
            // oculus is the same night whatever the world's hour.
            sky.sky_sun = [0.25, -0.55, 0.3, sky.sky_sun[3]];
            sky.sky_time[0] = l.hour;
            sky.moon = [dir.x, dir.y, dir.z, 0.5];
        }
        let sun_override = self.capture.as_ref().and_then(|c| c.sun());
        if gpu.shadow_near_only != scene_light.is_some() {
            gpu.shadow_near_only = scene_light.is_some();
            gpu.shadow_dirty = true;
        }
        if sky.light_moved || sun_override.is_some() {
            gpu.shadow_dirty = true;
        }
        let sun = sun_override.map_or(sky.light, |s| Vec3::from_array(s).normalize());
        // Night follows the world clock unless a capture pose sets it. Lanterns glow faintly in daylight
        // (0.2) and at full strength at night (1.0).
        let night = self
            .capture
            .as_ref()
            .and_then(|c| c.night())
            .or(scene_light.map(|l| l.night))
            .unwrap_or(1.0 - self.sky.time.daylight(&self.sky.cal));
        // z: smooth lighting on (1) or off (0). `TERRANE_AO=off` forces the flat look for an A/B check.
        static AO_OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let ao_off = *AO_OFF.get_or_init(|| std::env::var("TERRANE_AO").as_deref() == Ok("off"));
        let smooth = if ao_off || !self.settings.smooth_lighting {
            0.0
        } else {
            1.0
        };
        // x: the strength of light sources (atmosphere.wgsl `block_light`, the baked pools and the per-pixel lanterns
        // alike). Full at night; by day still 0.4, so a lantern or a fire reads as a warm pool under a roof or in
        // shade (light overhaul, 17 Dec: "work more in the day a bit").
        let lantern = 0.4 + 0.6 * night;
        // w: leaf texel dissolve (shader.wgsl leaf_texels_ramped). Off unless TERRANE_LEAF_RAMP=1.
        static LEAF_RAMP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let leaf_ramp =
            *LEAF_RAMP.get_or_init(|| std::env::var("TERRANE_LEAF_RAMP").as_deref() == Ok("1"));
        // Bit 1 of w: a warmer dusk and night sky light on foliage (shader.wgsl). On by default; TERRANE_LEAF_WARM=0 or off turns it off.
        static LEAF_WARM: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let leaf_warm = *LEAF_WARM.get_or_init(|| {
            !matches!(
                std::env::var("TERRANE_LEAF_WARM").as_deref(),
                Ok("0" | "off")
            )
        });
        let env = [
            lantern,
            night,
            smooth,
            (leaf_ramp as u8 + 2 * leaf_warm as u8) as f32,
        ];
        let (light_vp, key) = shadow_matrix(eye, sun);
        let frustum = cull::Frustum::new(view_proj);
        self.buttons.view_proj = view_proj;
        self.light.update(&self.collision, eye);
        self.rain.update(&self.collision, eye);
        // Under the water: the body's own test when the camera is its eye, else the camera's cell (the third-person
        // view, and capture poses, which place the body without stepping it), so the view follows the camera.
        let body = &self.player.body;
        let b_eye = body.eye();
        let at_eye = (eye - glam::Vec3::from(b_eye)).length() < 0.05 && self.capture.is_none();
        let water_top = if at_eye {
            body.submerged.then_some(body.water_top)
        } else {
            self.collision
                .water_top_at(eye.into())
                .filter(|t| eye.y < t - 0.12)
        };
        // The waterline split: an eye a little above the drawn surface (water.rs `set_lens`).
        let near_surface = if water_top.is_none() {
            self.collision
                .water_top_at((eye - glam::Vec3::Y * crate::water::LENS_BAND).into())
                .map(|t| t - 0.12)
                .filter(|s| eye.y >= *s && eye.y - s < crate::water::LENS_BAND)
        } else {
            None
        };
        let lens_clock = gpu.clock;
        gpu.water
            .set_lens(water_top.is_some(), near_surface, lens_clock);
        // Bodies that bend plants: the player first, then the nearest creatures. A capture shows only what its preset
        // asks for (`sky_preset` `+push=`), so a shot does not depend on where the body was left.
        let wind_bodies: Vec<[f32; 3]> = if self.capture.is_some() {
            let mut v = self.wind_preview.clone();
            if self.wind_aim {
                // A body where the middle of the picture meets the ground: march the view ray down to the terrain.
                let mut p = eye;
                for _ in 0..400 {
                    p += fwd * 0.25;
                    let top = self
                        .terrain
                        .column(p.x.floor() as i32, p.z.floor() as i32, 0)
                        .height;
                    if p.y < top as f32 + 1.0 {
                        v.push([p.x.floor() + 0.5, top as f32 + 1.0, p.z.floor() + 0.5]);
                        break;
                    }
                }
            }
            v
        } else {
            let feet = self.player.body.feet;
            let mut near: Vec<[f32; 3]> =
                self.creatures.shown().into_iter().map(|s| s.feet).collect();
            near.retain(|f| (f[0] - feet[0]).abs() < 4.0 && (f[2] - feet[2]).abs() < 4.0);
            near.truncate(crate::wind::PUSHERS - 1);
            let mut v = vec![feet];
            v.extend(near);
            v
        };
        let packed = self.wind.pack(&wind_bodies);
        let wx = if scene_light.is_some() {
            [[0.0; 4]; 3]
        } else {
            self.weather.uniforms()
        };
        gpu.weather_falling =
            crate::app::weather::weather_on() && wx[0][0] + wx[0][1] > 0.005 && !rain_columns_off();
        let g = Globals {
            view_proj: view_proj.to_cols_array_2d(),
            cam: [
                eye.x,
                eye.y,
                eye.z,
                // 0 while the eye is in air; under the water, the height of the drawn surface over the eye (the core's
                // `water_top`, less the surface drop in water.wgsl), which the shaders read for the underwater view.
                // Flowing water has its own level, and a wading body keeps the air view.
                water_top.map_or(0.0, |t| (t - 0.12).max(1.0)),
            ],
            right: [right.x, right.y, right.z, tan * aspect],
            up: [up.x, up.y, up.z, tan],
            // fwd.w is the viewport height in pixels, so the sky keeps stars and flakes a fixed size.
            fwd: [fwd.x, fwd.y, fwd.z, gpu.config.height as f32],
            // Under cloud the direct light dims and the shadows soften with it.
            sun: [
                sun.x,
                sun.y,
                sun.z,
                sky.light_strength * (1.0 - 0.62 * self.weather.overcast()),
            ],
            light_vp: light_vp.to_cols_array_2d(),
            rings: gpu.rings,
            lamps: crate::render::pack_lamps(&mut self.lamp_fade, &gpu.pool, self.player.pos, dt),
            env,
            sky_sun: sky.sky_sun,
            sky_time: sky.sky_time,
            season: sky.season,
            moon: sky.moon,
            // A scene with its own light also ignores the biome sky tint, which would wash the hall while it eases.
            tint: if scene_light.is_some() {
                [1.0; 4]
            } else {
                sky.tint
            },
            occ: *self.light.bits,
            grid: {
                // w: the night sky's fast path (atmosphere.wgsl, star_layer), on unless TERRANE_STARS_FAST=0.
                static FAST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                let mut o = self.light.origin();
                // Bits 1-4: TERRANE_SKY_DIAG, a mask that drops one night sky part, for GPU cost splits only.
                static DIAG: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
                let fast = u32::from(*FAST.get_or_init(|| {
                    std::env::var("TERRANE_STARS_FAST").map_or(true, |v| v != "0")
                }));
                let diag = *DIAG.get_or_init(|| {
                    std::env::var("TERRANE_SKY_DIAG")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0)
                        & 15
                });
                // Bit 5: TERRANE_WATER_UNITE=off keeps the separate underwater colours (atmosphere.wgsl `water_unite`).
                static UNITE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                let old =
                    u32::from(*UNITE.get_or_init(|| {
                        std::env::var("TERRANE_WATER_UNITE").as_deref() == Ok("off")
                    }));
                o[3] = (fast | (diag << 1) | (old << 5)) as f32;
                o
            },
            wind: packed.wind,
            touch: packed.touch,
            weather: wx[0],
            wx: wx[1],
            wx2: wx[2],
            rain_grid: self.rain.origin(),
            rain_top: self.rain.packed(),
            look: [
                crate::look::flags() as f32,
                sky.moon_light,
                sky.realm,
                sky.cloud_top,
            ],
        };
        lap.end(crate::frame_stats::UNIFORMS);
        // Capture mode: once the world has answered for this pose, let the frame be read back.
        // A scripted `shot` line asks for a picture of this frame too (see `script.rs`).
        let script_shot = self
            .script
            .as_ref()
            .is_some_and(|s| s.shot_request().is_some());
        let shooting = script_shot
            || match self.capture.as_mut() {
                Some(c) if !c.done && c.posed => {
                    if c.synced {
                        c.waited += 1;
                    }
                    c.waited >= 3 && !c.noimage && c.synced && c.hold_done()
                }
                _ => false,
            };
        if let Some(c) = self.capture.as_mut() {
            if c.noimage && !c.done && c.synced && c.waited >= 33 && c.hold_done() {
                c.skip();
            }
        }
        let bgra = matches!(
            gpu.config.format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        // A launch-splash picture, if `TERRANE_SPLASH_AT` asks for one now (see `app/splash.rs`).
        let captured = self.capture.is_some() || self.script.is_some();
        // Only once the first frame has drawn, so a picture shows the window's real contents.
        let splash_name = if captured || !self.first_drawn {
            None
        } else {
            self.splash
                .shot_due(std::time::Instant::now(), self.started)
        };
        let shot = (shooting || splash_name.is_some())
            .then(|| Shot::new(&gpu.device, gpu.config.width, gpu.config.height, bgra));
        lap.end(crate::frame_stats::UNIFORMS);
        // The glass panels of this frame's menu, if the menu is open.
        // A menu that just closed leaves its glass fading over the HUD's, so the blur lifts instead of cutting out.
        let leaving = if self.game.menu_open() {
            Vec::new()
        } else {
            self.game.leaving_panels()
        };
        let mixed: Vec<Panel>;
        let panels: &[Panel] = if self.game.menu_open() {
            self.game.panels()
        } else if leaving.is_empty() {
            &self.hud_panels
        } else {
            mixed = leaving
                .iter()
                .chain(self.hud_panels.iter())
                .copied()
                .take(terrane_ui::glass::MAX_PANELS)
                .collect();
            &mixed
        };
        crate::startup::mark("drawn_before");
        // The seed-switch reveal waits while the spawn's chunk is still loading (see render/ring.rs).
        if gpu.ring.clock.active() && gpu.ring.clock.hold != self.spawn_settle {
            crate::pool::log_mark(&format!("ring hold {}", self.spawn_settle));
        }
        gpu.ring.clock.hold = self.spawn_settle;
        gpu.ring.clock.tick(dt);
        // Reveals run for every chunk, timed from the player. Captures show their chunks at once.
        gpu.pool
            .set_origin([self.player.pos.x, self.player.pos.y, self.player.pos.z]);
        // A staged scene (the character hall) shows its chunks at once: no rim glow or rise on a room that stands alone.
        gpu.pool.instant = self.capture.is_some() || self.game.scene().is_some();
        // The reveal clock waits (up to 8 s) while the spawn loads. A staged scene (the character hall) is not the
        // spawn: held, its chunks kept their arrival glow and the whole hall showed gold until the world behind it had
        // loaded. The clock runs while a scene is up, so the hall's rim glow fades in 0.45 s, under the black cover.
        let hold_clock = self.spawn_settle && self.game.scene().is_none();
        gpu.advance_pool(dt, hold_clock);
        if self.game.scene().is_some() {
            self.scene_seen = true;
        } else if self.scene_seen && !gpu.cpu_draw {
            // Diagnostic only (`TERRANE_CPU_AFTER_SELECT=1`): draw on the CPU path once a scene has ended. It was the
            // stopgap for the 18 Dec wedges, which were a ring-centre fault (`lod::Hold`), not the draw path.
            static CPU: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            gpu.cpu_draw = *CPU
                .get_or_init(|| std::env::var("TERRANE_CPU_AFTER_SELECT").as_deref() == Ok("1"));
        }
        // `TERRANE_POOL_DUMP=1`: every 5 s, the coarse chunks near the eye that still draw ground a finer level should
        // (to the chunk log), for tracing coarse slabs that stay after a world is opened.
        let dump_clock = crate::app::clock_at(self.started, self.sim_clock);
        if pool_dump_on() && dump_clock - self.pool_dump_at >= 5.0 {
            self.pool_dump_at = dump_clock;
            let e = self.player.pos;
            crate::pool::log_mark(&gpu.pool.dump_uncovered([e.x, e.y, e.z], 160.0, 14));
            crate::pool::log_mark(&gpu.pool.dump_near([e.x, e.y, e.z], 120.0, 12));
            crate::pool::log_mark(&gpu.pool.check_pages(10));
            crate::pool::log_mark(
                &gpu.pool
                    .verify_records(&gpu.device, &gpu.queue, &frustum, 10),
            );
        }
        // With TERRANE_GPU_TIME=f3, GPU pass timing runs while F3 shows the compact or full preset (see `gpu_time.rs`).
        if let Some(t) = gpu.timer.as_mut() {
            t.arm(self.fps.expanded());
        }
        let Some(triangles) = gpu.draw(&g, key, light_vp, &frustum, shot.as_ref(), panels) else {
            return;
        };
        self.triangles = triangles;
        // What this frame cost the CPU (its own work, not the waits on the display) feeds the debug plate.
        {
            let [acquire, _, present] = gpu.waits;
            let total = t_frame.elapsed().as_secs_f32() * 1e3;
            self.fps
                .record_work(dt, (total - acquire - present).max(0.0), acquire + present);
        }
        // The draw's own spans come from inside `draw`; the time since the last mark is the draw's share.
        let mut spans = lap.ms;
        for (s, &d) in spans.iter_mut().zip(gpu.spans.iter()) {
            *s += d;
        }
        lap.reset();
        if let (Some(shot), Some(c)) = (shot.as_ref(), self.capture.as_mut()) {
            let rgba = shot.read(&gpu.device);
            match c.save(&rgba, shot.width, shot.height) {
                Ok(path) => {
                    // Time since launch, and since the previous picture: what a view costs (see tools/snap.sh).
                    static LAST_MS: std::sync::Mutex<f32> = std::sync::Mutex::new(0.0);
                    let now = crate::startup::elapsed_ms();
                    let prev = std::mem::replace(&mut *LAST_MS.lock().unwrap(), now);
                    eprintln!(
                        "saved {} (at {:.1} s, +{:.1} s)",
                        path.display(),
                        now / 1e3,
                        (now - prev) / 1e3
                    );
                }
                Err(e) => {
                    eprintln!("capture failed: {e}");
                    c.done = true;
                }
            }
        }
        if let (Some(shot), Some(s)) = (shot.as_ref(), self.script.as_mut()) {
            if s.shot_request().is_some() {
                let rgba = shot.read(&gpu.device);
                match s.save_shot(&rgba, shot.width, shot.height) {
                    Ok(path) => eprintln!("saved {}", path.display()),
                    Err(e) => s.shot_failed(&e.to_string()),
                }
            }
        }
        if let (Some(shot), Some(name)) = (shot.as_ref(), splash_name) {
            let rgba = shot.read(&gpu.device);
            let dir = std::env::var_os("TERRANE_SPLASH_OUT").map_or_else(
                || std::path::PathBuf::from("splash-shots"),
                std::path::PathBuf::from,
            );
            let path = dir.join(format!("{name}.png"));
            let saved = std::fs::create_dir_all(&dir)
                .and_then(|()| crate::capture::write_png(&path, &rgba, shot.width, shot.height));
            match saved {
                Ok(()) => eprintln!("splash: saved {}", path.display()),
                Err(e) => eprintln!("splash: picture failed: {e}"),
            }
        }
        lap.end(crate::frame_stats::READBACK);
        spans[crate::frame_stats::READBACK] += lap.ms[crate::frame_stats::READBACK];
        // The first frame is on screen: show the game window and tell the splash. This runs with or without frame
        // stats. Captures and scripted runs keep their window hidden.
        if !self.first_drawn {
            self.first_drawn = true;
            if !self.window_shown && self.capture.is_none() && self.script.is_none() {
                self.window_shown = true;
                gpu.window.set_visible(true);
            }
        }
        self.frames += 1;
        if let Some(ml) = self.mem_log.as_mut() {
            ml.tick(now, &gpu.pool, &self.world_stats, &gpu.device);
        }
        if let Some(fs) = self.frame_stats.as_mut() {
            let [acquire, submit, present] = gpu.waits;
            let total = t_frame.elapsed().as_secs_f32() * 1e3;
            // A frame over 50 ms goes to the chunk log with each span, so a stall names the span that took it.
            if total > 50.0 {
                let shown: Vec<String> = spans
                    .iter()
                    .enumerate()
                    .filter(|(_, ms)| **ms >= 1.0)
                    .map(|(i, ms)| format!("{}={ms:.0}", crate::frame_stats::SPAN_NAMES[i]))
                    .collect();
                let staged = self.zones_only;
                let tail = self.scene_tail > 0;
                let line = format!(
                    "slow frame {total:.0} ms: recv {recv_ms:.0} pump {pump_ms:.0} acquire {acquire:.0} present {present:.0} script {script_ms:.0} menu {menu_ms:.0} (open {}) aim {:.0} mining {:.0} scene {} [{}]",
                    self.game.menu_open(),
                    aim_split.0,
                    aim_split.1,
                    if staged { "on" } else if tail { "after" } else { "off" },
                    shown.join(" ")
                );
                crate::pool::log_mark(&line);
                // A slow frame in a scene, or just after one, also goes into the frame log with its clock, so the
                // character screen's flights can be read frame by frame.
                if staged || tail {
                    let wall = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0.0, |d| d.as_secs_f64() % 1000.0);
                    fs.note(&format!("[{wall:.2}] {line}\n"));
                }
            }
            self.scene_tail = self.scene_tail.saturating_sub(1);
            let parts = crate::frame_stats::Parts {
                cpu: (total - acquire - present).max(0.0),
                recv: recv_ms,
                pump: pump_ms,
                submit,
                acquire,
                present,
                msgs,
                pending,
                spans,
            };
            fs.tick(now, gpu.pool.chunks.len(), self.triangles, parts);
            // The launch timeline: once after the first frame is on screen, and once when the window first settles.
            if !self.startup_logged {
                self.startup_logged = true;
                crate::startup::mark("first_frame");
                fs.note(&crate::startup::line());
            } else if !self.startup_settled && fs.settled() {
                self.startup_settled = true;
                crate::startup::mark("settled");
                crate::test_fault::fire(&gpu.device);
                fs.note(&crate::startup::line());
            }
            let cam = [self.player.pos.x, self.player.pos.y, self.player.pos.z];
            let r2 = super::splash::NEAR_BLOCKS * super::splash::NEAR_BLOCKS;
            let near = gpu
                .pool
                .chunks
                .keys()
                .filter(|p| p.lod == 0 && crate::pool::chunk_dist2(p, cam) <= r2)
                .count();
            play_marks(
                &mut self.play_chunks,
                self.game.menu_open(),
                gpu.pool.chunks.len(),
                near,
                |line| fs.note(line),
            );
        }
        if (now - self.fps_at).as_secs_f32() >= 0.5 {
            let fps = self.frames as f32 / (now - self.fps_at).as_secs_f32();
            let sync = if self.vsync { "on" } else { "off" };
            gpu.window.set_title(&format!("Orvale {}  |  seed {}  |  {:.0} fps  |  {} chunks  |  {} draws  |  {:.2} M triangles  |  x {:.0}  y {:.0}  z {:.0}  |  vsync {} at {:.0} Hz", orvale_core::version::label(), self.seed, fps, gpu.pool.chunks.len(), gpu.calls, self.triangles as f32 / 1e6, self.player.pos.x, self.player.pos.y, self.player.pos.z, sync, self.hz));
            self.frames = 0;
            self.fps_at = now;
        }
    }

    /// Tells the world thread which view to stream. The title screen streams a small view round the cairn; the
    /// game (and the pause menu) stream the player's view. Only a change is sent.
    fn sync_world_view(&mut self) {
        let (distance, detail) = (self.settings.view_distance, self.settings.detail_levels);
        let want = if self.title_showing() || self.game.scene().is_some() {
            // A scene shows its own stage and nothing of the world round it: no far terrain rings.
            (
                TITLE_VIEW_CHUNKS.min(distance),
                if self.game.scene().is_some() {
                    1
                } else {
                    detail
                },
            )
        } else {
            (distance, detail)
        };
        // Sent before the view and the camera, so the thread never streams the world round a scene (or the scene's
        // empty world round the player) in between.
        // The hall stands under the world, so nothing of the world shows round it: the world keeps streaming (and
        // `sync_stream_centre` keeps the spawn ready) instead of being switched off for the scene.
        let staged = self.game.scene().is_some();
        if staged != self.zones_only {
            self.zones_only = staged;
            if !staged {
                self.scene_tail = 240;
            }
        }
        let want = crate::capture::view_for(want);
        if want != self.world_view {
            self.world_view = want;
            let _ = self.to_world.send(Cmd::View(want));
        }
    }

    /// Whether the title screen is the open page this frame.
    pub(super) fn title_showing(&self) -> bool {
        self.game.title_showing()
    }

    /// The view for this frame. On the title screen the camera stands on top of the spawn cairn and turns slowly
    /// round it, looking a little down, so the village and the treeline pass by behind the menu. In the game and the
    /// pause menu it is the player's own view.
    pub(super) fn frame_view(&self) -> (Vec3, Vec3, Vec3) {
        if let Some(scene) = self.game.scene() {
            // `look` is the point the camera looks at.
            let fwd = (Vec3::from_array(scene.look) - Vec3::from_array(scene.eye))
                .try_normalize()
                .unwrap_or(Vec3::X);
            let right = fwd.cross(Vec3::Y).normalize_or_zero();
            (fwd, right, right.cross(fwd))
        } else if self.title_showing() {
            self.title_view()
        } else if let Some(v) = &self.rest_view {
            // In bed the camera circles the sleeper (`rest_cam`).
            v.basis()
        } else {
            self.player.view_basis()
        }
    }

    /// Where the eye is this frame. On the title screen it is above the cairn at the plaza's centre; in the game it
    /// is the player's eye.
    pub(super) fn camera_eye(&self) -> Vec3 {
        if let Some(scene) = self.game.scene() {
            Vec3::from_array(scene.eye)
        } else if let Some((eye, _)) = self.title_stage_pose() {
            eye
        } else if self.title_showing() {
            let plaza = &self.terrain.plan.landmarks[0];
            let ground = plaza.ground;
            let (x, z) = (plaza.x as f32 + TITLE_EYE_XZ, plaza.z as f32 + TITLE_EYE_XZ);
            Vec3::new(x, ground + TITLE_EYE_HEIGHT, z)
        } else if let Some(v) = &self.rest_view {
            v.eye
        } else {
            self.player.pos
        }
    }

    /// The title's view direction and its right and up vectors. The yaw turns with the wave clock, so a full turn
    /// takes about a minute in the game. A capture can pin the yaw in degrees with TERRANE_TITLE_YAW.
    fn title_view(&self) -> (Vec3, Vec3, Vec3) {
        // A dimension's own cinematic path (`orvale_core::title_stage`) aims at its look point.
        if let Some((eye, look)) = self.title_stage_pose() {
            let fwd = (look - eye).try_normalize().unwrap_or(Vec3::X);
            let right = fwd.cross(Vec3::Y).normalize_or_zero();
            return (fwd, right, right.cross(fwd));
        }
        let (sy, cy) = self.title_yaw().sin_cos();
        let (sp, cp) = TITLE_PITCH.sin_cos();
        let fwd = Vec3::new(cy * cp, sp, sy * cp);
        let right = fwd.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(fwd);
        (fwd, right, up)
    }

    /// The title's camera on a dimension's stage: the eye and the point it looks at. `None` in the main world
    /// (the plaza orbit) or when no stage exists. `TERRANE_TITLE_T` pins the time in seconds for a capture.
    fn title_stage_pose(&self) -> Option<(Vec3, Vec3)> {
        if !self.title_showing() {
            return None;
        }
        let stage = orvale_core::title_stage::stage_for(self.travel_dimension())?;
        let pinned = self
            .capture
            .as_ref()
            .and(std::env::var("TERRANE_TITLE_T").ok())
            .and_then(|v| v.trim().parse::<f32>().ok());
        let (eye, look) =
            orvale_core::title_stage::sample(stage, pinned.unwrap_or(self.wave_clock()));
        Some((Vec3::from_array(eye), Vec3::from_array(look)))
    }

    fn title_yaw(&self) -> f32 {
        // A `title_yaw_<deg>` preset pins its own side, so each side of the title panorama is one shot.
        if let Some(deg) = self.capture.as_ref().filter(|c| !c.done).and_then(|c| {
            c.current()
                .name
                .split('+')
                .next()?
                .strip_prefix("title_yaw_")?
                .parse::<f32>()
                .ok()
        }) {
            return deg.to_radians();
        }
        if self.capture.is_some() {
            let pinned = std::env::var("TERRANE_TITLE_YAW")
                .ok()
                .and_then(|v| v.trim().parse::<f32>().ok());
            if let Some(deg) = pinned {
                return deg.to_radians();
            }
        }
        self.wave_clock() * TITLE_TURN_RATE
    }

    /// Seconds for the water and prop animation. Capture mode uses a fixed time, so a shot is the same
    /// picture on every run; the game uses real time.
    pub(super) fn wave_clock(&self) -> f32 {
        if self.capture.is_some() {
            CAPTURE_WAVE_TIME
        } else {
            crate::app::clock_at(self.started, self.sim_clock)
        }
    }

    /// Capture mode: put the camera on the next pose of the script and ask the world to say when it has
    /// caught up. A `seed` line in the script starts a new world before its pose.
    /// Whether the FPS counter shows this frame. In play, Options decides. In capture only the `fps_*` presets show
    /// it, so every other shot stays as it was.
    pub(super) fn fps_shown(&self) -> bool {
        if self.capture.is_some() {
            self.fps.capture_on
        } else {
            self.settings.show_fps
        }
    }

    fn capture_pose(&mut self) {
        let seed_change = self.capture.as_ref().and_then(|c| {
            if !c.done && !c.posed {
                c.current().seed
            } else {
                None
            }
        });
        if let Some(seed) = seed_change {
            self.set_seed(seed);
        }
        // Capture mode: put the camera on the next pose and ask the world to say when it has caught up.
        if let Some(c) = self.capture.as_mut() {
            if !c.done && !c.posed {
                let p = c.current().clone();
                c.posed = true;
                c.synced = c.ui_only; // a UI-only shot does not wait for the world
                c.waited = 0;
                c.sync_id += 1;
                let id = c.sync_id;
                self.player.set_eye(p.pos);
                // The first-person hand presets look out of the eye; every other pose is the usual behind view.
                let first = p.name.starts_with("hand_")
                    || p.name.starts_with("fish_")
                    || p.name.starts_with("grip_")
                    || p.name.starts_with("spectator_")
                    || p.name.starts_with("item_");
                self.player.view = if first {
                    crate::player::Perspective::First
                } else {
                    crate::player::Perspective::Behind
                };
                self.player.from_view = self.player.view;
                self.spawn_settle = false; // a capture pose is put exactly where the script says
                self.player.yaw = p.yaw;
                self.player.pitch = p.pitch;
                self.player.look = self.player.forward();
                // Menu presets show a screen over the start view; every other preset has no menu.
                // The HUD is drawn only by the `hud_*` presets, which fill the bag and drop sample items first.
                self.hud.hidden = !(p.name.starts_with("hud_") || p.name.starts_with("item_"));
                crate::gpu_time::set_label(&p.name);
                self.fps.capture_on = p.name.starts_with("fps_");
                self.fps.preset = crate::hud::fps::Preset::for_capture(&p.name);
                self.item_title.pin(
                    p.name.starts_with("hud_title")
                        || p.name.starts_with("hud_shift")
                        || p.name == "hud_stack_all"
                        || p.name == "hud_xp",
                );
                // The hand_hold presets put one item on hotbar key 1 and select it, so the hand holds it.
                // `night_*_block` presets are the same hold, at night (see capture.rs `presets`).
                // The grip_ presets hold one item and show one pick of the first-person poses (see hud::model::grip_preset).
                let grip = crate::hud::model::grip_preset(&p.name);
                crate::hud::model::set_pick_override(grip.map(|(_, pick)| pick));
                // A release filmstrip frame ends `_rNN` (hundredths of a second since the shot); the item is before it.
                let pname = match p.name.rsplit_once("_r") {
                    Some((h, n)) if n.parse::<u32>().is_ok() => h,
                    _ => p.name.as_str(),
                };
                let held = crate::hud::model::split_move(crate::hud::model::split_swing(pname).0)
                    .0
                    .strip_prefix("hand_hold_")
                    .or(grip.map(|(item, _)| item))
                    .or(p.name.starts_with("fish_").then_some("fishing_rod"))
                    .or((p.name.starts_with("night_") && p.name.ends_with("_block"))
                        .then_some("block"));
                if let Some(what) = held {
                    self.profile = crate::hud::fresh_profile();
                    crate::hud::demo_hold(&mut self.profile, what);
                }
                if p.name.starts_with("hud_") {
                    self.hud = Default::default();
                    self.profile = crate::hud::fresh_profile();
                    let (forward, _, _) = self.player.view_basis();
                    crate::hud::demo(
                        &mut self.hud,
                        &mut self.profile,
                        self.player.pos,
                        forward,
                        p.name.starts_with("hud_drops"),
                    );
                    self.hud.demo_plank = p.name == "hud_drops_plank";
                    self.hud.demo_rarity = p.name == "hud_drops_rarity";
                    if matches!(p.name.as_str(), "hud_tools" | "hud_tip_tool") {
                        crate::hud::tools_demo(&mut self.hud, &mut self.profile);
                    }
                    if p.name == "hud_tip_armour" {
                        crate::hud::armour_demo(&mut self.hud, &mut self.profile);
                    }
                    if p.name.starts_with("hud_tip_prefix") {
                        crate::hud::prefix_demo(&mut self.profile);
                    }
                    if p.name == "hud_tip_sword" {
                        crate::hud::sword_demo(&mut self.profile);
                    }
                    // A sword with an ability (Rime's Frostfall) in the same slot, for the ability section.
                    if p.name == "hud_tip_ability" {
                        self.profile.inventory.set_slot(
                            4,
                            Some(orvale_core::gameplay::inventory::Stack::Gear(
                                orvale_core::gameplay::item::Gear::new("orvale:rime_sword"),
                            )),
                        );
                    }
                    // XP orbs on the ground ahead and in the air, the bar part full, and the level-up toast.
                    if p.name == "hud_xp" || p.name.starts_with("hud_full") {
                        self.profile.xp.total = orvale_core::gameplay::xp::total_for(12) + 17;
                        self.hud.xp.demo = true;
                        self.profile.inventory.set_slot(
                            8,
                            Some(orvale_core::gameplay::inventory::Stack::Material {
                                key: "orvale:xp_bottle",
                                count: 16,
                            }),
                        );
                        // hud_xp's level-up notice is placed by `toast_preset` (notify.rs).
                    }
                    if p.name == "hud_tip_chest" {
                        crate::hud::chest_demo(&mut self.profile);
                    }
                    if p.name.starts_with("hud_tip_enchant") {
                        crate::hud::enchant_demo(&mut self.profile);
                    }
                    if p.name == "hud_tip_enchant_book" {
                        crate::hud::book_demo(&mut self.profile);
                    }
                    // Capture aid: the talk box open on a Grower, with the sky the preset names (rain, snow, autumn dusk).
                    if let Some(sky) = p.name.strip_prefix("hud_talk_box_") {
                        use orvale_core::villagers::{dialogue, talk::Sky};
                        let sky = Sky {
                            hour: 12.0,
                            season: if sky == "snow" { 3 } else { 2 },
                            rain: sky == "rain",
                            snow: sky == "snow",
                            ..Sky::default()
                        };
                        let f = dialogue::Facts {
                            sky,
                            sells: true,
                            ..Default::default()
                        };
                        let mut t = dialogue::Talk::open(
                            5,
                            "Marra",
                            orvale_core::villagers::jobs::Job::Grower,
                            None,
                            f,
                        )
                        .with_face(1);
                        t.tick(1.0);
                        t.skip();
                        self.hud.talk = Some(t);
                    }
                    if let Some(kind) = p.name.strip_prefix("hud_tip_rich_") {
                        crate::hud::rich_demo(&mut self.profile, kind);
                    }
                    if p.name.starts_with("hud_tip_material")
                        || p.name.starts_with("hud_tip_colourful")
                        || p.name == "hud_tip_nature"
                        || p.name == "hud_tip_knife"
                    {
                        crate::hud::material_demo(&mut self.profile);
                    }
                    if p.name == "hud_tip_verdant" {
                        crate::hud::verdant_demo(&mut self.profile);
                    }
                    if p.name.starts_with("hud_icons_") {
                        crate::hud::icons_demo(&mut self.profile, p.name.as_str());
                    }
                    // The rarity captures fill the bag and hotbar with one item of each rarity, and force the treatment
                    // named in the preset (`hud_rarity_pack_glow`). Every other capture draws the game's own look.
                    crate::hud::set_rarity_preview(crate::hud::rarity_capture_look(
                        p.name.as_str(),
                    ));
                    if p.name.starts_with("hud_rarity_") {
                        crate::hud::rarity_demo(&mut self.profile);
                    }
                    self.hud.demo_pointer = crate::hud::demo_look(p.name.as_str());
                    let base = p.name.split('+').next().unwrap_or("");
                    // `hud_book...` presets show the Pack on its book; `hud_book_swap_40` holds the swap 40% through.
                    let book_shot = base.starts_with("hud_book");
                    // The icon sheets and rarity sheets also show a panel alone: start-up toasts (milestone, game
                    // mode) drew over the Pack title in the 13 Dec look pass.
                    let panel_shot = book_shot
                        || base.starts_with("hud_icons_")
                        || base.starts_with("hud_rarity_")
                        || base.starts_with("hud_iconfx_");
                    if panel_shot && base != "hud_book_toasts" {
                        // A book picture shows the book alone: a level-up or other notice from the run must not land
                        // on the page, so the toast stack is cleared for these presets.
                        self.toasts = Default::default();
                    }
                    let swap = base
                        .strip_prefix("hud_book_swap_")
                        .and_then(|n| n.parse::<f32>().ok())
                        .map(|n| (n / 100.0).clamp(0.0, 1.0));
                    // `+lv=37` fills the profile to that Hearth Level so the Hearth Level pages have something to show.
                    if let Some(n) = p
                        .name
                        .split('+')
                        .find_map(|s| s.strip_prefix("lv=")?.parse::<u32>().ok())
                    {
                        orvale_core::hub::hearth::demo_fill(&mut self.profile, n);
                    }
                    // `+sacks` fills the sacks for the Your Bags pages.
                    if p.name.split('+').any(|s| s == "sacks") {
                        orvale_core::gameplay::sack::demo_fill(&mut self.profile);
                    }
                    crate::hud::iconfx_capture(&mut self.hud, &mut self.profile, p.name.as_str());
                    crate::hud::pickup_capture(&mut self.hud, p.name.as_str());
                    crate::hud::hotbar_capture_pose(
                        &mut self.hud,
                        &mut self.profile,
                        p.name.as_str(),
                    );
                    self.item_title
                        .hold((p.name == "hud_title_rise").then_some(0.45));
                    let pack_on = book_shot
                        || p.name.starts_with("hud_tip_rich_")
                        || p.name.starts_with("hud_rarity_pack")
                        || p.name.starts_with("hud_iconfx_pack")
                        || p.name.starts_with("hud_rarity_creative")
                        || crate::hud::demo_look(p.name.as_str()).is_some()
                        || matches!(
                            p.name.as_str(),
                            "hud_pack"
                                | "hud_creative"
                                | "hud_creative_pack"
                                | "hud_creative_search"
                                | "hud_craft"
                                | "hud_grid"
                                | "hud_storage"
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
                                | "hud_icons_drops"
                        );
                    self.hud.set_pack_open(pack_on);
                    self.hud.pack_motion.pose(if pack_on { 1.0 } else { 0.0 });
                    // The creative grid shows on All, with nothing typed in its search, settled: no rise, no turn.
                    let creative_shot =
                        matches!(p.name.as_str(), "hud_creative" | "hud_creative_search")
                            || p.name.starts_with("hud_rarity_creative");
                    let face = if creative_shot {
                        crate::hud::Face::Creative
                    } else if book_shot {
                        crate::hud::Face::Book
                    } else {
                        crate::hud::Face::Gear
                    };
                    self.hud.set_face(face);
                    self.hud.pose_face();
                    if let Some(swap) = swap {
                        // A swap held part-way: gear to book.
                        self.hud.gear_t.pose(1.0 - swap);
                        self.hud.book_t.pose(swap);
                    }
                    if !pack_on {
                        self.hud.book_open = false;
                        self.hud.creative_open = false;
                    }
                    if book_shot {
                        // The book reads the player's button progress, so the shot carries some.
                        self.profile.buttons = orvale_core::hub::sample_profile().buttons;
                        self.profile.bestiary = orvale_core::hub::sample_profile().bestiary;
                    }
                    // The grid preset holds one log in the first cell, so the output shows the plank recipe.
                    if p.name == "hud_grid" {
                        self.hud.grid = [None; orvale_core::gameplay::slots::CELLS];
                        self.hud.grid[0] = Some(("orvale:oak_log", 1));
                    }
                    self.hud.craft_open = p.name == "hud_craft";
                    self.hud.creative_turn.pose(1.0);
                    if self.hud.creative_open {
                        self.hud.creative_tab = 0;
                        self.hud.creative_search.clear();
                        // The search preset shows typed text in the box, so the fix can be seen in a shot.
                        if p.name == "hud_creative_search" {
                            self.hud.creative_search.push_str(
                                &std::env::var("TERRANE_CAPTURE_SEARCH")
                                    .unwrap_or_else(|_| "stone".into()),
                            );
                        }
                        self.hud.creative_scroll = 0;
                    }
                    // The drag and tooltip presets set a demo state the HUD starts once the Pack is drawn.
                    self.hud.demo = match p.name.as_str() {
                        "hud_drag" => Some(crate::hud::Demo::Carry),
                        "hud_tip" => Some(crate::hud::Demo::Tip),
                        "hud_tip_gear" => Some(crate::hud::Demo::TipGear),
                        "hud_tip_tool" => Some(crate::hud::Demo::TipTool),
                        "hud_tip_prefix" => Some(crate::hud::Demo::TipPrefix),
                        "hud_tip_prefix_helmet" => Some(crate::hud::Demo::TipPrefixHelmet),
                        "hud_tip_prefix_tool" => Some(crate::hud::Demo::TipPrefixTool),
                        "hud_tip_prefix_cloak" => Some(crate::hud::Demo::TipPrefixCloak),
                        "hud_tip_armour" => Some(crate::hud::Demo::TipArmour),
                        "hud_tip_sword" | "hud_tip_ability" => Some(crate::hud::Demo::TipSword),
                        "hud_tip_chest" => Some(crate::hud::Demo::TipChest),
                        "hud_tip_bar" => Some(crate::hud::Demo::TipBar),
                        "hud_tip_stats" => Some(crate::hud::Demo::TipStats),
                        "hud_tip_verdant" => Some(crate::hud::Demo::TipVerdant),
                        "hud_tip_material" => Some(crate::hud::Demo::TipMaterial),
                        "hud_tip_colourful" => Some(crate::hud::Demo::TipColourful),
                        "hud_tip_colourful_carpet" => Some(crate::hud::Demo::TipColourfulCarpet),
                        "hud_tip_material_dust" => Some(crate::hud::Demo::TipMaterialDust),
                        "hud_tip_nature" => Some(crate::hud::Demo::TipNature),
                        "hud_tip_knife" => Some(crate::hud::Demo::TipKnife),
                        "hud_tip_enchant" => Some(crate::hud::Demo::TipSword),
                        "hud_tip_enchant_helmet" => Some(crate::hud::Demo::TipPrefixHelmet),
                        "hud_tip_enchant_book" => Some(crate::hud::Demo::TipSword),
                        n if n.starts_with("hud_tip_rich_") => Some(crate::hud::Demo::TipSword),
                        _ => None,
                    };
                    // A capture shows the window settled, not partway through its slide.
                    self.hud
                        .craft_t
                        .pose(if self.hud.craft_open { 1.0 } else { 0.0 });
                }
                self.game.capture_menu(p.name.as_str());
                self.chat_preset(p.name.as_str());
                self.toast_preset(p.name.as_str());
                self.biome_preset(p.name.as_str());
                self.tier_card_preset(p.name.as_str());
                self.sky_preset(p.name.as_str());
                self.mode_toast_preset(p.name.as_str());
                let _ = self.to_world.send(Cmd::Camera([
                    p.pos.x as i32,
                    p.pos.y as i32,
                    p.pos.z as i32,
                ]));
                self.sent_centre = [i32::MAX; 3];
                // The edit poses act on the aimed block once the camera is in place, so the shot shows the result.
                let base = p.name.split('+').next().unwrap_or("");
                self.crack_preview = base
                    .strip_prefix("crack_")
                    .and_then(|s| s.parse::<u8>().ok())
                    .map(|s| s.min(9));
                // Each pose starts from the default mode, so one preset's mode change cannot leak into the next.
                // The change is quiet (no event), so a reset does not raise a notice in the shot.
                let want = match base {
                    "edit_adventure" => GameMode::Adventure,
                    "spectator_inside" => GameMode::Spectator,
                    "hud_creative" | "hud_creative_pack" | "hud_creative_search" => {
                        GameMode::Creative
                    }
                    rarity if rarity.starts_with("hud_rarity_creative") => GameMode::Creative,
                    _ => GameMode::default(),
                };
                self.mode.reset(want);
                self.apply_mode_body();
                let (eye, dir) = self.aim();
                let mode = self.mode.mode();
                // The item pose starts with no drops from an earlier pose, so its only drop is its own break's.
                if base == "item_feel" {
                    self.hud = Default::default();
                }
                match base {
                    "edit_break" | "item_feel" if mode.can_break() => {
                        let _ = self.to_world.send(Cmd::Break {
                            eye,
                            dir,
                            expect: None,
                            sweep: 1.0,
                            reap: 0.0,
                        });
                    }
                    "edit_place_grass" if mode.can_place() => {
                        // A grass block on the paving, then a grass tuft on its top: the same aim meets each in turn.
                        for key in ["grass", "grass_tuft"] {
                            if let Some(block) = orvale_core::blocks::REGISTRY.id_of(key) {
                                let _ = self.to_world.send(Cmd::Place {
                                    eye,
                                    dir,
                                    block,
                                    slot: None,
                                    sneak: false,
                                });
                            }
                        }
                    }
                    "edit_place" if mode.can_place() => {
                        // A capture puts cobble down without using a stack, so the shot does not depend on the hotbar.
                        let _ = self.to_world.send(Cmd::Place {
                            eye,
                            dir,
                            block: crate::worker::PLACE_BLOCK,
                            slot: None,
                            sneak: false,
                        });
                    }
                    // `edit_place_item_<item>`: put down the block that item places, so each placeable item can be
                    // checked placed next to its held model.
                    other if mode.can_place() && other.starts_with("edit_place_item_") => {
                        let what = &other["edit_place_item_".len()..];
                        let stack = orvale_core::gameplay::creative::stack_for(
                            &format!("orvale:{what}"),
                            1,
                        );
                        if let Some(block) = stack
                            .as_ref()
                            .and_then(orvale_core::gameplay::inventory::placed_block)
                        {
                            let _ = self.to_world.send(Cmd::Place {
                                eye,
                                dir,
                                block,
                                slot: None,
                                sneak: false,
                            });
                        }
                    }
                    _ => {}
                }
                let _ = self.to_world.send(Cmd::Sync(id));
            }
        }
    }

    /// Tell the world thread where the eye aims, every frame, so it can name the block under the crosshair.
    /// Nothing is aimed while the pause menu is open, or while the mouse is free outside capture mode.
    fn update_aim(&mut self) {
        // A capture pose has no mouse grab, so it aims too (unless its menu is open).
        // In bed the camera circles the sleeper: nothing is aimed (no outline, no block card).
        let aim = if self.game.menu_open()
            || self.sleep.is_some()
            || (!self.input.grabbed && self.capture.is_none())
            || !aim_live(self.mode.mode())
        {
            None
        } else {
            Some(self.aim())
        };
        // The reach stat (base plus worn gear) every frame; the worker only re-aims when it changes.
        let reach = orvale_core::stats::totals(&self.profile).get(orvale_core::stats::Stat::Reach);
        let _ = self.to_world.send(Cmd::Reach(reach));
        let _ = self.to_world.send(Cmd::Aim(aim));
        let _ = self.to_world.send(Cmd::Feet(self.player.body.feet));
    }

    /// Holding the left button mines the aimed block (see `orvale_core::mining`): it breaks over its hardness in
    /// seconds, then the held button goes on to the next block after a short rest, and Creative repeats at a
    /// steady pace. Returns the crack stage to show on the aimed block, or None when no break is in progress. A
    /// capture preset can show a stage without breaking anything.
    fn update_mining(&mut self, dt: f32) -> Option<([i32; 3], u8, [f32; 6])> {
        use orvale_core::mining::Step;
        let mode = self.mode.mode();
        let holding = self.input.mouse_left
            && self.input.grabbed
            && self.sleep.is_none()
            && !self.game.menu_open()
            && !self.chat.open;
        // A creature under the crosshair takes the click: the block behind it is not mined.
        let aimed = self
            .aimed
            .filter(|_| self.creatures.aimed.is_none())
            .map(|a| (a.block, a.id));
        // What the selected hotbar stack breaks with: a break tool in the hand, or bare hands.
        let held = orvale_core::breaking::held(
            self.profile.hotbar.selected_stack(&self.profile.inventory),
        );
        if let Some(stage) = self.crack_preview {
            let breaking = aimed.filter(|&(_, id)| {
                !mode.instant_break()
                    && orvale_core::breaking::break_seconds(id, mode, held).is_some()
            });
            return breaking.map(|(cell, id)| (cell, stage, crack_span(id)));
        }
        self.mining.wood_speed = self.profile.buttons.wood_speed();
        let mining = orvale_core::gameplay::pipeline::mining_mods(&self.profile);
        // Mining Speed and Breaking Power from gear, talismans, enchants and food (the totals) add to the skill level's
        // and collections' share (`mining_mods`); both are fractions here, the stats are percent points.
        let gear = orvale_core::stats::totals(&self.profile);
        self.mining.mine_bonus =
            mining.mining_speed + gear.get(orvale_core::stats::Stat::MiningSpeed) / 100.0;
        self.mining.ore_bonus =
            mining.breaking_power + gear.get(orvale_core::stats::Stat::BreakingPower) / 100.0;
        let swing_k = orvale_core::stats::swing_scale(
            orvale_core::stats::totals(&self.profile).get(orvale_core::stats::Stat::AttackSpeed),
        );
        match self.mining.update(dt * swing_k, mode, held, aimed, holding) {
            Step::Break => {
                self.last_hit = None;
                if let Some((cell, id)) = aimed {
                    self.tree_hit(cell, id, 1.0);
                }
                self.break_aimed();
                // Lifting a plant out of a pot leaves the empty pot in the same cell. A held button must not carry on
                // into mining that pot: the press ends here, and the next press breaks the pot.
                if aimed.is_some_and(|(_, id)| orvale_core::flower_pots::is_potted(id)) {
                    self.input.mouse_left = false;
                    self.input.mouse_break = None;
                }
                None
            }
            // The cracks cover the block's own box: a slab's half, a door's slab, a lantern's body.
            Step::Crack(stage) => {
                let shown = aimed.map(|(cell, id)| (cell, stage, crack_span(id)));
                if let (Some((cell, id)), Some(_)) = (aimed, shown) {
                    self.hit_tick(cell, id, stage);
                    self.tree_hit(cell, id, 0.55);
                }
                shown
            }
            Step::Idle => {
                // Holding on a block these hands cannot break (the plaza marble, an ore a tier too hard) is answered
                // once per block with the dull knock, so the press is not met with silence. 255 marks "refused" in
                // `last_hit`, so a held button does not repeat it.
                let refused = holding
                    && !mode.instant_break()
                    && aimed.is_some_and(|(_, id)| {
                        orvale_core::breaking::break_seconds(id, mode, held).is_none()
                    });
                match aimed.filter(|_| refused) {
                    Some((cell, _)) => {
                        if self.last_hit != Some((cell, 255)) {
                            self.last_hit = Some((cell, 255));
                            self.play_sound(Some(orvale_core::sound::Sound::Refused));
                        }
                    }
                    None => self.last_hit = None,
                }
                None
            }
        }
    }

    /// The Sweep of a break now: the stat total plus the held axe's line.
    pub(super) fn sweep_now(&self) -> f32 {
        let held = orvale_core::breaking::held(
            self.profile.hotbar.selected_stack(&self.profile.inventory),
        );
        orvale_core::breaking::sweep(&orvale_core::stats::totals(&self.profile), held)
    }

    /// The Reap of a break now: the stat total (a held hoe's lines are part of it).
    pub(super) fn reap_now(&self) -> f32 {
        orvale_core::stats::totals(&self.profile).get(orvale_core::stats::Stat::Reap)
    }

    /// A hit on a tree rattles its leaves and sheds a few (`wind.rs`). A hit on a leaf rattles round that leaf; a hit
    /// on a trunk rattles the canopy a few blocks above it. Once per crack stage, like the tap, so a held button
    /// shakes the tree in beats rather than every frame.
    fn tree_hit(&mut self, cell: [i32; 3], id: BlockId, power: f32) {
        if !terrane_core::block::is_tree(id) {
            return;
        }
        let leaf = terrane_core::block::is_leaf(id);
        let up = if leaf { 0.5 } else { 3.5 };
        let at = [
            cell[0] as f32 + 0.5,
            cell[1] as f32 + up,
            cell[2] as f32 + 0.5,
        ];
        let rgb = if leaf {
            orvale_core::blocks::color(id)
        } else {
            [84, 142, 58]
        };
        self.wind.rattle(at, rgb, power);
    }

    /// A soft tap of the block's own material each time a crack stage starts, so a hold-to-mine has a beat from
    /// the first touch to the break. It is the block's own mining strike (`sound::hit`, a short knock of its matter),
    /// and plays once per (cell, stage), so a held button does not repeat it between stages.
    fn hit_tick(&mut self, cell: [i32; 3], id: BlockId, stage: u8) {
        if self.last_hit == Some((cell, stage)) {
            return;
        }
        self.last_hit = Some((cell, stage));
        if self.capture.is_some() {
            return;
        }
        if let Some(sound) = orvale_core::sound::hit(id) {
            self.audio
                .play(sound, self.settings.world_gain() * HIT_TICK_GAIN);
        }
    }

    /// The held keys give the body's input, and the body steps against the blocks the world has sent. The
    /// world is told when the eye enters a new 16-block cell so it loads the chunks around it.
    fn update_player(&mut self, dt: f32) {
        let (fwd, right, _) = self.player.basis();
        let mut input = self.input.body(fwd, right, self.player.flying());
        // The Speed attribute (100 is base) scales ground speed, so a held hoe's Speed line speeds the player up.
        let speed_stat =
            orvale_core::stats::totals(&self.profile).get(orvale_core::stats::Stat::Speed);
        input.speed = self.character.speed * self.cheat_speed * (speed_stat / 100.0).max(0.1);
        input.jump_scale = orvale_core::stats::totals(&self.profile)
            .get(orvale_core::stats::Stat::JumpHeight)
            / 100.0;
        input.crisp_stop = self.settings.crisp_stop;
        input.snappy = self.settings.snappy_feel;
        self.player.snappy = self.settings.snappy_feel;
        self.switcher_step(dt);
        self.gateway_frame(dt);
        self.collision.unloaded_air = self.player.flying();
        self.player.head_bob = self.settings.head_bob;
        self.player.feel_on =
            self.capture.is_none() || std::env::var_os("TERRANE_CAM_FEEL").is_some();
        self.player.shake_on = self.settings.screen_shake;
        self.player.fov_effects = self.settings.fov_effects;
        self.player.bob_amount = self.settings.bob_amount;
        self.player.bow_pull = self.bow_pull();
        if self.capture.is_some() {
            // Capture only: hold a shake level or a bow draw for a screenshot (`TERRANE_CAM_TRAUMA`, `TERRANE_CAM_PULL`).
            let var = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok());
            if let Some(t) = var("TERRANE_CAM_TRAUMA") {
                self.player.feel.hold(t);
            }
            if let Some(p) = var("TERRANE_CAM_PULL") {
                self.player.bow_pull = p;
            }
        }
        self.player.flush_look(dt, self.settings.smooth_look);
        if !self.mode.mode().uses_stamina() {
            self.player.body.stamina = 1.0;
            self.player.body.exhausted = false;
        }
        // At the spawn the body starts above the plaza. Once the ground under its footprint has arrived, it is set
        // down on that ground, with no fall.
        if self.spawn_settle && self.capture.is_none() {
            if let Some(feet_y) = self.collision.ground_under(self.player.body.feet) {
                self.player.place_on_ground(feet_y);
                self.spawn_settle = false;
            }
        }
        // The body holds still while the pause menu is open, during a capture run (which puts the camera on its
        // own poses), until it is set down on the spawn ground, and until the chunk under its feet has arrived.
        // Where the body rests before this step: a fall starts from here (see `Fall::rest_at`).
        self.fall
            .rest_at(self.player.body.feet[1], self.player.body.on_ground);
        // A sleep runs on the game clock; movement asks to get up and the body holds still in bed.
        let moving =
            input.wish != [0.0; 3] || input.jump || input.sneak || input.crouch || input.sprint;
        let mut lap = SlowLap::new();
        self.sleep_frame(dt, moving && !self.game.menu_open());
        lap.mark("sleep_frame");
        let frozen = self.game.menu_open()
            || self.sleep.is_some()
            || self.capture.is_some()
            || self.spawn_settle
            || self.vitals.dead
            || !self
                .collision
                .loaded(self.player.body.feet, self.player.fall_reach(dt));
        if !frozen {
            self.player.step(&mut self.collision, input, dt);
            lap.mark("player.step");
            self.player.keep_inside(crate::worker::world_limit());
            self.movement_effects(dt);
            lap.mark("movement_effects");
            self.walk_sounds(dt);
            lap.mark("walk_sounds");
        }
        self.update_health(dt);
        lap.mark("update_health");
        self.ambient_sounds(dt);
        lap.mark("ambient_sounds");
        self.ambient_life(dt);
        self.leaf_fall(dt);
        self.ripe_tell(dt);
        lap.mark("ambient_life");
        // Sounds the Hud asked for this frame, and a hotbar change (the slot is read here, so every way of changing it
        // plays the same sound).
        let slot = self.profile.hotbar.selected();
        if self.hotbar_seen.is_some_and(|seen| seen != slot) {
            self.play_event(orvale_core::sound::Event::HotbarSwitch);
        }
        self.hotbar_seen = Some(slot);
        // The pointer on the interface: any press on a clickable widget clicks, unless the widget already asked for its
        // own sound this frame (a slot's tap), and a move onto a button or row ticks.
        let feel = self
            .gpu
            .as_mut()
            .map(|g| g.ui.take_feel())
            .unwrap_or_default();
        if feel.clicked && self.hud.cues.is_empty() {
            self.hud.cues.push(orvale_core::sound::Event::ButtonClick);
        } else if feel.hovered && self.hud.cues.is_empty() {
            self.hud.cues.push(orvale_core::sound::Event::ButtonHover);
        }
        if let Some(slot) = self.hud.eat_request.take() {
            self.eat_now(slot);
        }
        for event in std::mem::take(&mut self.hud.cues) {
            self.play_event(event);
        }
        for (sound, at) in std::mem::take(&mut self.spot_sounds) {
            self.world_sound_at(sound, at);
        }
        for (at, rgb, step) in std::mem::take(&mut self.hud.pickup_bursts) {
            orvale_core::pickup_fx::pop(&mut self.character.particles, at, rgb, step);
        }
        {
            let now = crate::app::clock_at(self.started, self.sim_clock);
            let eye = self.camera_eye();
            self.hud.glints(&mut self.character.particles, now, eye);
        }
        for (rgb, surged) in std::mem::take(&mut self.hud.enchant_bursts) {
            orvale_core::enchant_fx::play(
                &mut self.character.particles,
                self.player.body.feet,
                rgb,
                surged,
            );
        }
        // Starts the queued sounds that a free voice can now play, and drops the stale ones. Runs every frame.
        lap.mark("hud effects");
        self.audio.tick();
        self.audio
            .warm_up(crate::startup::reached(&["near_done"]) == 1);
        lap.mark("audio.tick");
        self.sync_stream_centre();
    }

    /// Tells the world thread where to stream from: the eye's block (see `stream_centre`). Only a change is sent.
    /// The world is streamed round the title's cairn on the title screen, so going back to the title from far away
    /// loads the spawn plaza, and the player's far chunks leave the view.
    pub(super) fn sync_stream_centre(&mut self) {
        let eye = match self.game.scene().and_then(|s| s.anchor) {
            Some(a) => Vec3::from_array(a),
            None => self.camera_eye(),
        };
        let centre = [eye.x as i32, eye.y as i32, eye.z as i32];
        if centre != self.sent_centre {
            self.sent_centre = centre;
            let _ = self.to_world.send(Cmd::Camera(centre));
        }
        // In a scene the player's own ground stays loaded too, so Play finds the spawn already built.
        // Streamed with the game's own view, so Play finds every ring built already, not only the finest one.
        let preload = self.game.scene().filter(|_| preload_on()).map(|_| {
            let p = self.player.pos;
            (
                [p.x as i32, p.y as i32, p.z as i32],
                (self.settings.view_distance, self.settings.detail_levels),
            )
        });
        if preload != self.sent_preload {
            self.sent_preload = preload;
            let (p, v) = match preload {
                Some((p, v)) => (Some(p), v),
                None => (None, (0, 0)),
            };
            let _ = self.to_world.send(Cmd::Preload(p, v));
        }
    }

    /// The HUD's world parts for this frame: the drops, and while the Pack is open, the dwarf preview. The preview
    /// stands in the Pack's clear cutout, turned to face the camera, and is drawn after the liquid glass so it stays
    /// sharp (see `Frame::preview_figure`).
    pub(super) fn hud_draw(&mut self, frame: &mut crate::actor::Frame) {
        let now = crate::app::clock_at(self.started, self.sim_clock);
        self.pet_draw(frame, now);
        self.tables_draw(frame, now);
        self.chests_draw(frame);
        if self.hud.hidden {
            return;
        }
        let eye = self.camera_eye();
        let (fwd, _, _) = self.player.view_basis();
        self.hud.draw_drops(frame, now, eye, fwd);
        self.hud.draw_orbs(frame, now, eye);
        let (Some(cut), Some(screen)) = (self.hud.preview_rect, self.hud.screen) else {
            return;
        };
        if !self.hud.pack_open {
            return;
        }
        // A window with no size has no screen to place the dwarf on.
        if screen.width() < 1.0 || screen.height() < 1.0 {
            return;
        }
        use crate::hud::preview;
        let (fwd, right, up) = self.player.view_basis();
        let tan_y = (self.settings.fov_rad() * self.player.fov / 2.0).tan();
        let eye = self.player.pos;
        let feet = preview::stage(eye, fwd, right, up, tan_y, cut, screen);
        let head = preview::head_of(feet);
        // The dwarf faces the camera: its facing is the camera's, turned round.
        let fwd_h = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero();
        let facing = (-fwd_h.z).atan2(-fwd_h.x);
        // It looks at the point the pointer picks, at the head's depth, so the head and that point are equally far.
        let aim = match self.hud.pointer {
            Some(at) => {
                let depth = (head - eye).dot(fwd).max(0.1);
                let target = preview::point_at(eye, fwd, right, up, tan_y, screen, at, depth);
                preview::aim(head, target, facing)
            }
            None => preview::Aim::default(),
        };
        let pose = self.hud.preview.step(aim, facing, now);
        let worn = orvale_core::armour_model::Worn::of(&self.profile.equipment);
        frame.preview_figure(
            self.character.model_worn(self.player_kind(), worn),
            &pose,
            feet,
        );
    }
}

impl App {
    /// The companion at your side, floating behind your shoulder. It is world content, so the HUD's hide key leaves it;
    /// the title screen and sleep have no player to follow, and forget its place so it reappears at its anchor.
    pub(super) fn pet_draw(&mut self, frame: &mut crate::actor::Frame, now: f32) {
        let key = if self.title_showing() || self.sleep.is_some() {
            None
        } else {
            self.profile.companions.active_key()
        };
        let eye = Vec3::from_array(self.player.body.eye());
        let fwd = self.player.forward();
        let cam = self.player.pos;
        let show = self.profile.companions.show;
        self.pet.draw(frame, key, show, eye, fwd, cam, now);
    }
}

/// Books over the enchanting tables near the camera: one animation state per table, and the book's model, meshed on
/// first use. The rules and the art are `orvale_core::enchant_table`.
#[derive(Default)]
pub(super) struct TableBooks {
    /// The book's model at full detail and at half (`Rig::coarse`, a quarter of the faces) for tables further off.
    model: Option<(crate::actor::Model, crate::actor::Model)>,
    books: std::collections::HashMap<[i32; 3], orvale_core::enchant_table::Book>,
    last: Option<f32>,
    /// The books' own clock, seconds: it runs at the frame's pace, or at a fixed step per frame (`TERRANE_TABLE_STEP`).
    clock: f32,
}

/// Tables further than this many blocks draw no book (and cost nothing), and past `BOOK_LOD_FAR` the book draws at half
/// detail. A hundred tables in view cost about 8 ms with every book at full detail (stress lab, 12 Dec).
const BOOK_DRAW_FAR: f32 = 24.0;
const BOOK_LOD_FAR: f32 = 10.0;

/// `TERRANE_TABLE_BOOK=off` draws no books, to bench what they cost.
fn books_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_TABLE_BOOK").map_or(true, |v| v != "off"))
}

fn step_override() -> Option<f32> {
    static STEP: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *STEP.get_or_init(|| {
        std::env::var("TERRANE_TABLE_STEP")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|s| *s > 0.0)
    })
}

impl App {
    /// Keeps the chests' and furnaces' blocks in step with what they hold: a furnace that is burning becomes its lit
    /// block (fire in every mouth, light, and a few embers from the flue), and goes back when the fire is out. Looks at
    /// the containers near the eye five times a second; a swap is asked once and not again for a second.
    pub(super) fn containers_frame(&mut self, dt: f32) {
        use orvale_core::containers::Kind;
        const NEAR: f32 = 48.0;
        const EMBER_NEAR: f32 = 24.0;
        const EMBERS_PER_SECOND: f32 = 5.0;
        const RESEND: f32 = 4.0;
        if self.hud.containers.is_empty() {
            return;
        }
        let now = crate::app::clock_at(self.started, self.sim_clock);
        let eye = self.camera_eye();
        let near = |cell: &[i32; 3], range: f32| {
            let d = Vec3::new(
                cell[0] as f32 + 0.5 - eye.x,
                cell[1] as f32 + 0.5 - eye.y,
                cell[2] as f32 + 0.5 - eye.z,
            );
            d.length_squared() <= range * range
        };
        // Chest lids: open while the Pack shows the chest, eased shut after. A change of wish asks for the swap at once.
        let lid_dt = step_override().unwrap_or(dt);
        let showing = self.hud.chest_peek_tick(lid_dt);
        let mut asked = false;
        let mut lid_sounds = Vec::new();
        for (cell, c) in self.hud.containers.iter() {
            if c.kind != Kind::Chest {
                continue;
            }
            let want = showing == Some(*cell);
            if !want && !self.lids.contains_key(cell) {
                continue;
            }
            let lid = self.lids.entry(*cell).or_default();
            let (was, was_up) = (lid.block_open(), lid.openness() > 0.0);
            lid.step(lid_dt, want);
            asked |= was != lid.block_open();
            // The creak as it lifts, the thud and clasp as it lands.
            match (was_up, lid.openness() > 0.0) {
                (false, true) => lid_sounds.push(orvale_core::sound::Event::ChestOpen),
                (true, false) => lid_sounds.push(orvale_core::sound::Event::ChestClose),
                _ => {}
            }
        }
        for e in lid_sounds {
            self.play_event(e);
        }
        self.lids
            .retain(|cell, lid| lid.block_open() && self.hud.containers.contains_key(cell));
        if asked {
            self.container_look = 1.0;
        }
        self.container_look += dt;
        if self.container_look >= 0.2 {
            self.container_look = 0.0;
            let lids = &self.lids;
            let cells: Vec<([i32; 3], Kind, bool)> = self
                .hud
                .containers
                .iter()
                .filter(|(cell, _)| near(cell, NEAR))
                .map(|(cell, c)| {
                    let busy = match c.kind {
                        Kind::Furnace | Kind::Smoker => c.burning(),
                        Kind::Chest => lids.get(cell).is_some_and(|l| l.block_open()),
                        // A barrel has no lid rig: it is open while its menu is.
                        Kind::Barrel => self.hud.container_at == Some(*cell),
                    };
                    (*cell, c.kind, busy)
                })
                .collect();
            self.container_pending
                .retain(|cell, _| cells.iter().any(|c| c.0 == *cell));
            for (cell, _kind, busy) in cells {
                // The app's collision map does not know a cube's id, so the world thread checks the block: it swaps
                // only a block of this kind. Asked when the wish changes, and again every few seconds (a chunk
                // that was not ready, a block placed since).
                let again = self
                    .container_pending
                    .get(&cell)
                    .is_none_or(|&(was, at)| was != busy || now - at > RESEND);
                if again {
                    self.container_pending.insert(cell, (busy, now));
                    let _ = self.to_world.send(Cmd::SetBlock { cell, busy });
                }
            }
        }
        // Embers: a few sparks float up out of each burning furnace's flue.
        let lit: Vec<[i32; 3]> = self
            .hud
            .containers
            .iter()
            .filter(|(cell, c)| c.burning() && near(cell, EMBER_NEAR))
            .map(|(cell, _)| *cell)
            .take(8)
            .collect();
        if lit.is_empty() || self.title_showing() {
            self.ember_owed = 0.0;
            return;
        }
        self.furnace_crackle(dt, &lit, eye, now);
        self.ember_owed += dt.min(0.1) * EMBERS_PER_SECOND;
        while self.ember_owed >= 1.0 {
            self.ember_owed -= 1.0;
            for (i, cell) in lit.iter().enumerate() {
                let spin = (now * 977.0) as u32 ^ (i as u32).wrapping_mul(0x9E37_79B9);
                orvale_core::container_fx::ember(&mut self.character.particles, *cell, spin);
            }
        }
    }

    /// The pop of a burning furnace, every half second or so from one of the lit furnaces near the eye: quieter and
    /// more to one side the further off and the more sideways it is. Nothing past `CRACKLE_RANGE` blocks.
    fn furnace_crackle(&mut self, dt: f32, lit: &[[i32; 3]], eye: Vec3, now: f32) {
        const CRACKLE_RANGE: f32 = 14.0;
        self.crackle_in -= dt;
        if self.crackle_in > 0.0 {
            return;
        }
        let h = (now * 1013.0) as u32 ^ (lit.len() as u32).wrapping_mul(0x9E37_79B9);
        let h = h.wrapping_mul(2_654_435_761);
        self.crackle_in = 0.25 + (h >> 8 & 0xFF) as f32 / 255.0 * 0.7;
        let right = self.player.forward().cross(Vec3::Y).normalize_or_zero();
        let nearest = lit
            .iter()
            .map(|c| {
                let to = Vec3::new(c[0] as f32 + 0.5, c[1] as f32 + 0.5, c[2] as f32 + 0.5) - eye;
                (to.length(), to)
            })
            .filter(|(d, _)| *d < CRACKLE_RANGE)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((d, to)) = nearest {
            let near = 1.0 - d / CRACKLE_RANGE;
            self.play_cue(orvale_core::sound::Cue {
                sound: orvale_core::sound::Sound::Ui(orvale_core::sound::Ui::FurnaceCrackle),
                gain: near * near * (0.6 + 0.4 * (h & 0xFF) as f32 / 255.0),
                pan: (to.normalize_or_zero().dot(right) * 0.8).clamp(-0.8, 0.8),
            });
        }
    }

    /// The lids of the chests that are open or swinging: each hinged at the back edge, drawn a hair larger than the
    /// block's own lid so it covers it in the frames they overlap. World content, so the HUD's hide key leaves them.
    pub(super) fn chests_draw(&mut self, frame: &mut crate::actor::Frame) {
        use orvale_core::chest_model as cm;
        if self.lids.is_empty() || self.title_showing() {
            return;
        }
        let model = self.lid_model.get_or_insert_with(|| {
            let mut rig = cm::rig();
            rig.scale *= cm::COVER;
            crate::actor::Model::new(&rig, &[])
        });
        for (cell, lid) in &self.lids {
            if !lid.drawn() {
                continue;
            }
            let feet = Vec3::new(cell[0] as f32 + 0.5, cell[1] as f32, cell[2] as f32 + 0.5);
            let quarter = self.hud.chest_facing.get(cell).copied().unwrap_or(0);
            frame.figure(model, &lid.pose(quarter), feet);
        }
    }

    /// The books over the enchanting tables near the camera: each bobs, turns to face the eye, opens as it comes
    /// near and closes as it leaves. World content, so the HUD's hide key leaves them.
    pub(super) fn tables_draw(&mut self, frame: &mut crate::actor::Frame, now: f32) {
        use orvale_core::enchant_table as et;
        if self.title_showing() || self.sleep.is_some() || !books_enabled() {
            return;
        }
        let eye = self.camera_eye();
        let cells = et::Registry::near(eye.to_array(), BOOK_DRAW_FAR);
        // `TERRANE_TABLE_STEP=<seconds>` moves the books that much every frame whatever the machine's pace, so a slow
        // headless run can film a smooth open frame by frame.
        let dt = match step_override() {
            Some(s) => s,
            None => self.tables.last.map_or(0.0, |l| (now - l).clamp(0.0, 0.25)),
        };
        self.tables.last = Some(now);
        self.tables.clock += dt;
        if cells.is_empty() {
            self.tables.books.clear();
            return;
        }
        let fwd = self.player.forward();
        let table = orvale_core::blocks::REGISTRY.id_of("enchanting_table");
        let (near_model, far_model) = self.tables.model.get_or_insert_with(|| {
            let rig = et::rig();
            (
                crate::actor::Model::new(&rig, &et::GLOW),
                crate::actor::Model::new(&rig.coarse(), &et::GLOW),
            )
        });
        let mut seen = Vec::with_capacity(cells.len());
        for c in cells {
            // The table may be gone (broken, or its chunk left): nothing to draw.
            if Some(terrane_core::player::Blocks::block(
                &mut self.collision,
                c[0],
                c[1],
                c[2],
            )) != table
            {
                continue;
            }
            let top = Vec3::new(
                c[0] as f32 + 0.5,
                c[1] as f32 + et::TABLE_TOP as f32 / 16.0,
                c[2] as f32 + 0.5,
            );
            let book_at = top + Vec3::Y * et::HOVER;
            let to = eye - top;
            let want = to.z.atan2(to.x);
            let book = self
                .tables
                .books
                .entry(c)
                .or_insert_with(|| et::Book::new(c, want));
            book.step(dt, (eye - book_at).length(), want);
            seen.push(c);
            // Outside the view (with room for the book): stepped, but not drawn.
            let away = book_at - eye;
            let dist = away.length();
            if dist > 2.5 && away.dot(fwd) < 0.15 * dist {
                continue;
            }
            let model = if dist > BOOK_LOD_FAR {
                &*far_model
            } else {
                &*near_model
            };
            frame.figure(model, &book.pose(self.tables.clock), top);
            // A soft shadow on the cloth under it, fainter as the book rises.
            frame.blob(top, 0.3, 0.3);
        }
        self.tables.books.retain(|k, _| seen.contains(k));
    }
}

/// The name the item title shows for a stack in the hotbar: the material's or the gear's name.
fn held_name(stack: &orvale_core::gameplay::inventory::Stack) -> String {
    use orvale_core::gameplay::inventory::Stack;
    match stack {
        // A material's table name, or a block's Title Case name (`recipe::kind_name`, the same name the Pack and
        // tooltips show), so the hotbar never shows a raw key.
        Stack::Material { key, .. } => orvale_core::gameplay::recipe::kind_name(key),
        Stack::Gear(gear) => gear
            .def()
            .map_or_else(|| "Gear".to_string(), |d| d.name.to_string()),
    }
}

#[cfg(test)]
mod held_name_tests {
    use super::held_name;
    use orvale_core::gameplay::inventory::Stack;

    /// The hotbar title shows a block by its display name, not its save key.
    #[test]
    fn a_held_tuft_is_titled_grass() {
        let s = Stack::Material {
            key: "grass_tuft",
            count: 1,
        };
        assert_eq!(held_name(&s), "Grass");
        let c = Stack::Material {
            key: "chiselled_stone",
            count: 1,
        };
        assert_eq!(held_name(&c), "Chiselled Stone");
    }
}

/// The box of its cell a block's cracks cover: a slab or shaved block's span, a model's own box (a door's slab, a lantern),
/// else the whole cell.
fn crack_span(id: BlockId) -> [f32; 6] {
    if let Some(s) = terrane_core::block::slab_info(id) {
        return [
            0.0,
            f32::from(s.lo) / 16.0,
            0.0,
            1.0,
            f32::from(s.hi) / 16.0,
            1.0,
        ];
    }
    terrane_core::model::info(id).map_or([0.0, 0.0, 0.0, 1.0, 1.0, 1.0], |i| i.bounds)
}

impl App {
    /// The use a held bucket or till tool makes of the cell it is aimed at, with the bag slot it is held in. `None` when
    /// the hotbar holds anything else.
    pub(super) fn held_use(&self) -> Option<(usize, crate::worker::UseKind)> {
        use crate::worker::UseKind;
        let slot = self.profile.hotbar.selected();
        let stack = self
            .profile
            .hotbar
            .selected_stack(&self.profile.inventory)?;
        let key = match stack {
            orvale_core::gameplay::inventory::Stack::Material { key, .. } => *key,
            orvale_core::gameplay::inventory::Stack::Gear(gear) => gear.item,
        };
        let kind = if key == orvale_core::farming::BUCKET {
            UseKind::Scoop
        } else if key == orvale_core::farming::WATER_BUCKET {
            UseKind::Pour
        } else if orvale_core::farming::is_till_tool(stack) {
            if orvale_core::perks::has(&self.profile, orvale_core::perks::Perk::DampSoil) {
                UseKind::TillDamp
            } else {
                UseKind::Till
            }
        } else if let Some(crop) = orvale_core::crops::Crop::of_seeds(key) {
            UseKind::Plant(crop.index())
        } else if orvale_core::farming::is_fertilizer(key) {
            UseKind::Fertilize
        } else if orvale_core::farming::is_bone_meal(key) {
            UseKind::BoneMeal
        } else if key == orvale_core::candles::FLINT_AND_STEEL {
            UseKind::Ignite
        } else {
            return None;
        };
        Some((slot, kind))
    }
}

/// Trades the bucket in bag `slot` (key `from`) for `to`. The new one goes into the bag first, so a full bag keeps
/// the old bucket rather than losing it. Nothing happens when the slot no longer holds `from`.
pub(super) fn swap_bucket_in(
    inventory: &mut orvale_core::gameplay::inventory::Inventory,
    slot: usize,
    from: &str,
    to: &'static str,
) {
    use orvale_core::gameplay::inventory::{Giveable, Stack};
    let holds = matches!(
        inventory.get(slot),
        Some(Stack::Material { key, .. }) if *key == from
    );
    if !holds {
        return;
    }
    let name = if to == orvale_core::farming::WATER_BUCKET {
        "Water Bucket"
    } else {
        "Bucket"
    };
    if inventory.give(&Giveable { key: to, name }, 1).is_ok() {
        let _ = inventory.take_one(slot);
    }
}

impl App {
    /// Seconds of breath left, for the scripted checks.
    pub(super) fn breath_left(&self) -> f32 {
        let t = orvale_core::stats::totals(&self.profile);
        self.vitals.air(orvale_core::health::max_breath(&t))
    }

    /// Health for this frame: a landing hurts (survival only), regeneration and the hit timers run, and a body
    /// that has been dead for the death screen's time respawns at the plaza with full health.
    fn update_health(&mut self, dt: f32) {
        use orvale_core::health;
        use orvale_core::stats::{totals, Stat};
        let t = totals(&self.profile);
        let max = health::max_health(&t);
        let body = &self.player.body;
        // The spawn is set down on the plaza with no fall, and a menu or the title holds the body still: while any
        // of those is up, the fall tracker is kept empty so it cannot count them as a drop.
        let settling = self.spawn_settle
            || self.game.menu_open()
            || self.title_showing()
            || self.capture.is_some();
        let landed = if settling {
            self.fall = Default::default();
            None
        } else {
            self.fall.update(
                body.feet[1],
                body.on_ground,
                body.in_water,
                self.player.flying(),
            )
        };
        if let Some(blocks) = landed {
            if !self.mode.mode().is_creative() {
                let loss = health::fall_loss(blocks, &t);
                if loss > 0.0 {
                    self.hurt(loss, t.get(Stat::Defense), max);
                }
            }
        }
        // A cactus pricks a body that stands against it (survival only, through Ward and Defense like any hit).
        let touching =
            self.cactus_touch && !self.vitals.dead && !self.mode.mode().is_creative() && !settling;
        if self.cactus_prick.step(touching, dt) {
            self.hurt(
                health::warded(orvale_core::cactus::DAMAGE, &t),
                t.get(Stat::Defense),
                max,
            );
        }
        // Breath is held still while a menu or the title holds the body.
        if !settling {
            let under = self.player.body.submerged;
            let most = health::max_breath(&t);
            let before = self.vitals.air(most);
            if let Some(hit) = self.vitals.breathe(dt, under, self.mode.mode(), &t) {
                self.hurt(hit, 0.0, max);
            }
            // Bubbles every other second in the last third of the air, and a gasp on coming up short of breath.
            let left = self.vitals.air(most);
            if under && left < most / 3.0 && (left / 2.0).floor() != (before / 2.0).floor() {
                self.play_event(orvale_core::sound::Event::Act(
                    orvale_core::sound::Act::LowAir,
                ));
            }
            if !under && self.was_under && left < most * 0.6 && !self.vitals.dead {
                self.play_event(orvale_core::sound::Event::Act(
                    orvale_core::sound::Act::Gasp,
                ));
            }
            self.was_under = under;
        }
        // `hud_breath` pins the breath bar part-empty, since a capture never ticks it.
        if self
            .capture
            .as_ref()
            .is_some_and(|c| !c.done && c.current().name.split('+').next() == Some("hud_breath"))
        {
            self.vitals.air_used = health::max_breath(&t) * 0.6;
        }
        if self.vitals.dead && self.vitals.dead_for == 0.0 {
            self.notify(
                orvale_core::notice::Kind::Defeat,
                "You were knocked out",
                Some("Back at the plaza, with full health. Nothing was lost."),
            );
        }
        self.vitals.tick(dt, t.get(Stat::Regeneration), max);
        self.vitals
            .tick_mana(dt, t.get(Stat::Intelligence), t.get(Stat::ManaRegen));
        if self.vitals.dead && self.vitals.dead_for >= health::DEATH_SCREEN {
            match self.bed_spawn {
                Some(bed) => self.respawn_at_bed(bed, max),
                None => self.respawn_at_plaza(max),
            }
        }
        self.hud.vitals = self.vitals;
        if self.hud.edge_hold > 0.0 {
            self.hud.edge_hold -= dt;
        } else {
            self.hud.edge_flash = (self.hud.edge_flash - dt / EDGE_FLASH).max(0.0);
        }
        self.hud.cooldowns = orvale_core::sword_ability::ABILITIES
            .iter()
            .zip(self.character.cooldowns)
            .filter(|(_, left)| *left > 0.0)
            .map(|(a, left)| (a.item, left / a.cooldown))
            .collect();
    }

    /// Put the body back on the plaza with full health. Uses the same view as the first spawn.
    fn respawn_at_plaza(&mut self, max: f32) {
        let ground = self
            .collision
            .ground_under(self.player.body.feet)
            .unwrap_or(self.player.body.feet[1]);
        let at = orvale_core::village::plaza_centre(&self.terrain.plan);
        let (eye, yaw, pitch) = orvale_core::village::spawn_view(at, ground);
        self.player = crate::player::Player::new(glam::Vec3::from_array(eye), yaw, pitch);
        self.vitals.respawn(max);
        self.fall = Default::default();
    }
}

impl App {
    /// A hit: the health loss, the hurt sound, and the screen shake that goes with it.
    pub(super) fn hurt(&mut self, amount: f32, defense: f32, max: f32) {
        if self.vitals.hurt(amount, defense, max) > 0.0 {
            self.play_event(orvale_core::sound::Event::Hurt);
            self.player.act_hurt = true;
            self.gateway_hurt();
        }
    }

    /// The view basis turned by the hit's shake, for drawing only. Movement and aim use the player's own basis.
    fn shaken(&self, fwd: Vec3, right: Vec3, up: Vec3) -> (Vec3, Vec3, Vec3) {
        if !self.settings.screen_shake {
            return (fwd, right, up);
        }
        let strength = self.settings.shake_strength;
        let a = self.vitals.shake * strength;
        let (yaw, pitch, roll) = if self.player.feel_on {
            self.player.feel.shake(strength)
        } else {
            (0.0, 0.0, 0.0)
        };
        if a <= 0.0 && yaw == 0.0 && pitch == 0.0 && roll == 0.0 {
            return (fwd, right, up);
        }
        let t = self.wave_clock();
        let turned = (fwd
            + right * (a * (t * 61.0).sin() + yaw.tan())
            + up * (a * (t * 53.0).cos() + pitch.tan()))
        .normalize();
        let r0 = (right - turned * turned.dot(right)).normalize();
        let u0 = (up - turned * turned.dot(up)).normalize();
        // The roll turns the view about its own axis.
        let (s, c) = roll.sin_cos();
        (turned, r0 * c + u0 * s, u0 * c - r0 * s)
    }
}

impl App {
    /// Whether the player is in a bed, lying down or getting up.
    pub(super) fn asleep(&self) -> bool {
        self.sleep.is_some()
    }

    /// A short line about a bed, in the chat log where it fades by itself.
    fn bed_line(&mut self, text: &str) {
        let now = self.wave_clock();
        self.chat
            .log
            .push(terrane_core::chat::Kind::System, text, now);
    }

    /// The world's answer to a click on a bed: a bed in reach with room on it becomes the respawn point (by day too),
    /// and at night the player lies down in it. A refusal says why in one line.
    fn on_rest(&mut self, rest: orvale_core::beds::Rest) {
        use orvale_core::sleep::{self, Refusal, Sleep};
        if self.sleep.is_some() || self.vitals.dead || self.title_showing() {
            return;
        }
        let checked = sleep::check(&rest, self.player.body.feet, &self.sky.time, &self.sky.cal);
        if let Err(r @ (Refusal::TooFar | Refusal::Obstructed)) = checked {
            self.bed_line(r.message());
            return;
        }
        let s = Sleep::new(
            rest,
            self.player.body.feet,
            self.player.pose.facing,
            self.player.yaw,
            self.player.pitch,
        );
        let spawn = orvale_core::save::bed_spawn::BedSpawn {
            foot: rest.foot,
            head: rest.head,
            feet: s.wake_feet,
        };
        if self.bed_spawn != Some(spawn) {
            self.bed_spawn = Some(spawn);
            // A scripted run or a capture never writes the saves.
            if !self.headless() {
                if let Err(e) =
                    orvale_core::save::bed_spawn::write(crate::seed::saves_dir(), self.seed, &spawn)
                {
                    eprintln!("respawn bed not saved: {e}");
                }
            }
            self.bed_line(sleep::SPAWN_SET);
        }
        if let Err(r) = checked {
            self.bed_line(r.message());
            return;
        }
        // Lie-down rustle.
        self.play_event(orvale_core::sound::Event::BedLieDown);
        // Nothing is aimed in bed: drop the outline and the block card now rather than on the world's next answer.
        self.aimed = None;
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.set_outline(None, None, None);
        }
        let from = rest_cam::View {
            eye: self.player.pos,
            fwd: self.player.look,
        };
        self.rest_cam = Some(rest_cam::RestCam::new(
            from,
            Vec3::from_array(s.bed_middle()),
        ));
        self.sleep = Some(s);
        self.sleep_frame(0.0, false);
    }

    /// One frame of a sleep: get up on movement or a knockout, move the clock to the morning once the dark has held,
    /// stand the unseen body beside the bed when the climb out starts, and hand control back when it ends. Places the
    /// camera (the circle round the bed, mixed with the player's own view going in and coming out) and sets the fade.
    fn sleep_frame(&mut self, dt: f32, moving: bool) {
        use orvale_core::sleep::{self, Step};
        let Some(mut s) = self.sleep else {
            self.hud.sleep_fade = 0.0;
            self.hud.sleep_hint = "";
            self.rest_view = None;
            return;
        };
        if s.wants_up(moving) || self.vitals.dead {
            s.leave();
        }
        match s.step(dt) {
            Step::Morning => {
                self.sky.time = sleep::morning(&self.sky.time, &self.sky.cal);
            }
            Step::Rise => {
                // Getting-up rustle. The body (not drawn while in bed) moves to its wake cell now, so the figure and
                // the camera blend onto where it really is and nothing jumps when control comes back.
                self.play_event(orvale_core::sound::Event::BedWake);
                let (yaw, pitch) = s.wake_view();
                self.player.yaw = yaw;
                self.player.pitch = pitch;
                self.player.body.feet = s.wake_feet;
                self.player.place_on_ground(s.wake_feet[1]);
                self.player.pose.facing = yaw;
                self.player.anim.facing = yaw;
                self.fall = Default::default();
            }
            Step::Up => {
                self.sleep = None;
                self.rest_cam = None;
                self.rest_view = None;
                self.hud.sleep_fade = 0.0;
                self.hud.sleep_hint = "";
                return;
            }
            Step::Resting => {}
        }
        // Climbing out, the player's own camera runs again (on the body at the wake cell) and is the end of the blend.
        if !s.in_bed() {
            self.player.place_camera(&mut self.collision, dt, 1.0);
        }
        if let Some(cam) = self.rest_cam.as_mut() {
            let turn = sleep::ORBIT_SPEED * s.age();
            let centre = Vec3::from_array(s.bed_middle());
            let circle = cam.orbit(&mut self.collision, centre, turn, dt);
            let own = if s.in_bed() {
                cam.from
            } else {
                rest_cam::View {
                    eye: self.player.pos,
                    fwd: self.player.look,
                }
            };
            self.rest_view = Some(rest_cam::RestCam::pull(
                own,
                centre,
                circle,
                s.camera_amount(),
            ));
        }
        self.hud.sleep_fade = s.fade();
        self.hud.sleep_shade = sleep::SHADE;
        self.hud.sleep_hint = if s.lying() { sleep::HINT } else { "" };
        self.sleep = Some(s);
    }

    /// Forgets the respawn bed (it was broken): the next respawn is at the plaza.
    fn forget_bed(&mut self) {
        self.bed_spawn = None;
        if !self.headless() {
            let _ = orvale_core::save::bed_spawn::clear(crate::seed::saves_dir(), self.seed);
        }
    }

    /// Put the body beside the respawn bed with full health. The ground there may not have arrived yet, so the body
    /// waits above it and is set down once it has (as the first spawn is).
    fn respawn_at_bed(&mut self, bed: orvale_core::save::bed_spawn::BedSpawn, max: f32) {
        let feet = bed.feet;
        let mut player = crate::player::Player::new(
            Vec3::new(feet[0], feet[1] + 1.6, feet[2]),
            self.player.yaw,
            0.0,
        );
        player.body.feet = [feet[0], feet[1] + 0.02, feet[2]];
        player.pos = Vec3::from_array(player.body.eye());
        self.player = player;
        self.spawn_settle = true;
        self.vitals.respawn(max);
        self.fall = Default::default();
    }
}

// ---- Creatures: the game's animals (`orvale_core::creatures`) in the world, drawn by `crate::crowd` ----

/// Creatures run unless `TERRANE_MOBS=0` turns them off (read once).
fn creatures_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_MOBS").as_deref() != Ok("0"))
}

/// The blocks as the creatures see them: the collision bits, and the terrain for biomes.
struct MobWorld<'a> {
    collision: &'a mut crate::player::Collision,
    terrain: &'a terrane_core::terrain::Terrain,
    /// Doors are open to this walker (a villager swings them); to the rest they are walls.
    opens_doors: bool,
}

impl terrane_core::entity::Ground for MobWorld<'_> {
    fn solid(&mut self, x: i32, y: i32, z: i32) -> bool {
        use terrane_core::player::Blocks;
        let id = self.collision.block(x, y, z);
        let below = self.collision.block(x, y - 1, z);
        orvale_core::creatures::blocks_mobs(id, below, self.opens_doors)
    }
    fn water(&mut self, x: i32, y: i32, z: i32) -> bool {
        use terrane_core::player::Blocks;
        terrane_core::block::is_water(self.collision.block(x, y, z))
    }
}

impl orvale_core::creatures::World for MobWorld<'_> {
    fn door(&mut self, x: i32, y: i32, z: i32) -> Option<terrane_core::door::Door> {
        use terrane_core::player::Blocks;
        orvale_core::doors::door_of(self.collision.block(x, y, z)).map(|(_, d)| d)
    }
    fn gate(&mut self, x: i32, y: i32, z: i32) -> Option<(usize, bool)> {
        use terrane_core::player::Blocks;
        orvale_core::fence_gates::gate_of(self.collision.block(x, y, z))
            .map(|(_, g)| (g.index(), g.z_axis))
    }
    fn top(&mut self, x: i32, z: i32, from: i32) -> Option<i32> {
        let highest = terrane_core::BUILD_TOP_Y - 1;
        let from = from.min(highest) as f32;
        self.collision
            .ground_under([x as f32 + 0.5, from, z as f32 + 0.5])
            .map(|g| g as i32 - 1)
    }
    fn surface(&mut self, x: i32, z: i32) -> Option<i32> {
        // Two blocks over the generated ground: under tree crowns, over a block or two the player stacked.
        let ground = self.terrain.column(x, z, 0).height;
        self.top(x, z, ground + 2)
    }
    fn biome(&mut self, x: i32, z: i32) -> terrane_core::terrain::Biome {
        self.terrain.column(x, z, 0).biome
    }
    fn open_sky(&mut self, x: i32, y: i32, z: i32) -> bool {
        // Chunks of open sky are never sent, so one that has not arrived counts as air here.
        let top = terrane_core::BUILD_TOP_Y;
        (y.max(terrane_core::BUILD_MIN_Y)..top.min(y + 64))
            .all(|ry| !self.collision.solid_at(x, ry, z))
    }
    fn dark(&mut self, x: i32, y: i32, z: i32) -> bool {
        // In the dark: three or more blocks under the generated surface (a cave), with a roof of at least three solid
        // blocks over the head. Tree crowns stand above the surface, so they never count.
        if y > self.terrain.column(x, z, 0).height - 3 {
            return false;
        }
        (y + 2..y + 18)
            .filter(|&ry| self.collision.solid_at(x, ry, z))
            .count()
            >= 3
    }
}

impl App {
    /// The material key of the selected hotbar stack, if it is a material (wheat, shears).
    fn held_material(&self) -> Option<&'static str> {
        use orvale_core::gameplay::inventory::Stack;
        match self.profile.hotbar.selected_stack(&self.profile.inventory) {
            Some(Stack::Material { key, .. }) => Some(key),
            _ => None,
        }
    }

    /// One frame of the creatures: a capture's still scene, their minds and bodies, their effects, and the one
    /// under the aim. Runs after the player has moved.
    pub(super) fn creatures_frame(&mut self, dt: f32) {
        use orvale_core::creatures::{Creatures, Event, Senses};
        if !creatures_enabled() {
            if !self.creatures.is_empty() {
                self.creatures.clear();
            }
            return;
        }
        if self.creatures.seed != self.seed {
            self.creatures = Creatures::new(self.seed);
        }
        // The Garden's barns have their paddocks stocked; any other place has none.
        if self.travel_dimension() == Some(GARDEN_DIM) {
            if !self.creatures.has_pens() {
                self.creatures
                    .set_pens(&orvale_core::garden_layout::livestock::pens());
            }
        } else if self.creatures.has_pens() {
            self.creatures.set_pens(&[]);
        }
        let shot = self
            .capture
            .as_ref()
            .filter(|c| !c.done)
            .map(|c| c.current().name.clone());
        if let Some(name) = shot.as_deref() {
            if name.starts_with("mob_")
                || name.starts_with("hud_full")
                || name.starts_with("hand_hold_oak_bow__bow_s")
            {
                self.stage_creatures(name);
            } else if !name.starts_with("pens") && !self.creatures.is_empty() {
                // A "pens" view lets the paddocks stock and the animals move (tools/snap.sh, the Garden's pens).
                self.creatures.clear();
            }
            if name.starts_with("fish_") {
                self.stage_fishing(name);
            }
        }
        // The world stands still while the menus are open, on the title, and in a capture (a "pens" view runs on).
        let pens_shot = shot.as_deref().is_some_and(|n| n.starts_with("pens"));
        let frozen =
            self.game.menu_open() || (self.capture.is_some() && !pens_shot) || self.title_showing();
        let senses = Senses {
            player: self.player.body.feet,
            lure: self.held_material() == Some("orvale:wheat"),
            spawning: (self.capture.is_none() || pens_shot)
                && !self.title_showing()
                && self.mode.mode().can_interact(),
            player_vel: self.player.body.vel,
            // Hostiles hunt a survival player who is up and about.
            target: !self.mode.mode().is_creative()
                && !self.vitals.dead
                && !frozen
                && !self.player.flying(),
            daylight: self.sky.time.daylight(&self.sky.cal),
        };
        // Unloaded ground is solid for creatures even while the player flies (flight reads it as air).
        let air = self.collision.unloaded_air;
        self.collision.unloaded_air = false;
        let events = {
            let mut w = MobWorld {
                collision: &mut self.collision,
                terrain: &self.terrain,
                opens_doors: false,
            };
            self.creatures
                .update(&mut w, &senses, if frozen { 0.0 } else { dt })
        };
        self.collision.unloaded_air = air;
        self.trade_frame();
        self.talk_frame(dt);
        for e in events {
            match e {
                Event::Gone { kind, at, fleece } => {
                    use orvale_core::creatures::Kind;
                    let rgb = match kind {
                        Kind::Sheep => orvale_core::creatures::look::fleece_rgb(fleece),
                        Kind::Zombie => [0x56, 0x64, 0x8C],
                        Kind::Skeleton => [0xE8, 0xE0, 0xCE],
                        Kind::Hare => [0xA8, 0x84, 0x60],
                        Kind::Deer => [0x9C, 0x70, 0x52],
                        Kind::Fox => [0xD0, 0x74, 0x3A],
                        Kind::Chicken => [0xF0, 0xE8, 0xDA],
                        Kind::Pig => [0xE8, 0xA8, 0xA4],
                    };
                    self.character.break_burst(Vec3::from(at), rgb);
                }
                Event::Regrown { at } => self.character.sprout(Vec3::from(at), 6),
                Event::Laid { key, at } => self.drop_item(at, key, 1),
                Event::PlayerHit {
                    kind,
                    amount,
                    from,
                    knock,
                } => self.hostile_hit(kind, amount, from, knock),
                Event::Burn { at } => {
                    orvale_core::creatures::fx::flames(&mut self.character.particles, at);
                }
                Event::ArrowStuck { at } => {
                    orvale_core::creatures::fx::arrow_thud(&mut self.character.particles, at);
                    self.creature_sound(orvale_core::sound::Creature::ArrowHit, at);
                }
                Event::Call { kind, at } => {
                    use orvale_core::creatures::Kind;
                    use orvale_core::sound::Creature as C;
                    // A hare is nearly silent: only about one call in four is heard.
                    let c = match kind {
                        Kind::Sheep => Some(C::SheepCall),
                        Kind::Deer => Some(C::DeerCall),
                        Kind::Fox => Some(C::FoxCall),
                        Kind::Chicken => Some(C::ChickenCall),
                        Kind::Pig => Some(C::PigCall),
                        Kind::Zombie => Some(C::ZombieGroan),
                        Kind::Skeleton => Some(C::SkeletonRattle),
                        Kind::Hare => {
                            ((at[0] * 7.0 + at[2] * 13.0).to_bits() % 4 == 0).then_some(C::HareCall)
                        }
                    };
                    if let Some(c) = c {
                        self.creature_sound(c, at);
                    }
                }
                Event::Nock { at } => {
                    orvale_core::creatures::fx::nock_glint(&mut self.character.particles, at);
                }
                Event::Trail { at, prev, rgb } => {
                    orvale_core::creatures::fx::arrow_trail(
                        &mut self.character.particles,
                        at,
                        prev,
                        rgb,
                    );
                }
                Event::ArrowStrike {
                    id,
                    damage,
                    knock,
                    crit,
                    from,
                    at,
                } => {
                    self.creature_sound(orvale_core::sound::Creature::ArrowThud, at);
                    self.arrow_strike(id, damage, knock, crit, from);
                }
                Event::Shot { at } => {
                    self.creature_sound(orvale_core::sound::Creature::BowShoot, at);
                }
                Event::Ignite { at } => {
                    self.creature_sound(orvale_core::sound::Creature::MobBurn, at);
                }
            }
        }
        self.creatures.aimed = if self.capture.is_some() {
            None
        } else {
            self.creature_under_aim()
        };
    }

    /// The creature under the crosshair within melee reach, if no block is nearer.
    fn creature_under_aim(&self) -> Option<u32> {
        if !self.input.grabbed || self.game.menu_open() || !self.mode.mode().can_interact() {
            return None;
        }
        let (eye, dir) = self.aim();
        let held = self.profile.hotbar.selected_stack(&self.profile.inventory);
        let (id, t) =
            self.creatures
                .aim(eye, dir, orvale_core::creatures::damage::melee_reach(held))?;
        if let Some(a) = self.aimed {
            let c = a.block.map(|v| v as f32);
            let cell = [c[0], c[1], c[2], c[0] + 1.0, c[1] + 1.0, c[2] + 1.0];
            if terrane_core::entity::ray_box(eye, dir, cell).is_some_and(|b| b < t) {
                return None;
            }
        }
        Some(id)
    }

    /// A capture's still scene of creatures, put down ahead of the camera. Built again every frame of the shot, so
    /// the creatures land on the ground once it has arrived.
    fn stage_creatures(&mut self, name: &str) {
        use orvale_core::creatures::{Fleece, Kind};
        self.creatures.clear();
        let eye = self.player.pos;
        let yaw = self.player.yaw;
        let fwd = Vec3::new(yaw.cos(), 0.0, yaw.sin());
        let right = Vec3::new(-fwd.z, 0.0, fwd.x);
        let facing = |a: f32| (yaw + std::f32::consts::PI + a).rem_euclid(std::f32::consts::TAU);
        let base = name.split('+').next().unwrap_or(name);
        if base == "hud_full" {
            // Everything on screen at once: a hurt sheep and a hurt zombie, each under its nameplate.
            if let Some(id) = self.creatures.summon(
                Kind::Sheep,
                floor_of(&self.collision, eye + fwd * 11.0 + right * 2.6).to_array(),
                Fleece::Cream,
            ) {
                self.creatures
                    .pose_for_capture(id, facing(0.7), false, false, 0.0);
                let _ = self
                    .creatures
                    .hit(id, 7.0, (eye - fwd * 2.0).to_array(), true, 0.0);
            }
            if let Some(id) = self.creatures.summon(
                Kind::Zombie,
                floor_of(&self.collision, eye + fwd * 12.5 + right * -2.4).to_array(),
                Fleece::Cream,
            ) {
                let _ = self
                    .creatures
                    .hit(id, 9.0, (eye - fwd * 2.0).to_array(), false, 0.0);
                self.creatures
                    .pose_hostile_for_capture(id, facing(0.2), true, 0.0, 0.0);
            }
            return;
        }
        if base == "mob_levels_passive" {
            // (kind, ahead, across, level): the passive kinds at Lv. 1, 24, 51 and 88, each nicked so its nameplate shows
            // the level tag. The four kinds sit side by side so the tags can be compared.
            let scene = [
                (Kind::Sheep, 5.0, -3.6, 1),
                (Kind::Hare, 5.0, -1.2, 24),
                (Kind::Deer, 5.0, 1.2, 51),
                (Kind::Fox, 5.0, 3.6, 88),
            ];
            for (kind, ahead, across, lv) in scene {
                let feet = floor_of(&self.collision, eye + fwd * ahead + right * across);
                if let Some(id) = self.creatures.summon(kind, feet.to_array(), Fleece::Cream) {
                    self.creatures.set_level(id, lv);
                    let _ = self
                        .creatures
                        .hit(id, 1.0, (eye - fwd * 2.0).to_array(), false, 0.0);
                }
            }
            return;
        }
        if base == "mob_levels" {
            // (kind, ahead, across, level): one of each level band, each nicked so its nameplate shows.
            let scene = [
                (Kind::Zombie, 5.0, -2.6, 1),
                (Kind::Skeleton, 6.2, -0.9, 24),
                (Kind::Zombie, 6.2, 0.9, 51),
                (Kind::Skeleton, 5.0, 2.6, 88),
            ];
            for (kind, ahead, across, lv) in scene {
                let feet = floor_of(&self.collision, eye + fwd * ahead + right * across);
                if let Some(id) = self.creatures.summon(kind, feet.to_array(), Fleece::Cream) {
                    self.creatures.set_level(id, lv);
                    let _ = self
                        .creatures
                        .hit(id, 6.0, (eye - fwd * 2.0).to_array(), false, 0.0);
                    self.creatures
                        .pose_hostile_for_capture(id, facing(0.0), true, 0.0, 0.0);
                }
            }
            return;
        }
        if base == "mob_hostiles" || base == "mob_fight" {
            // (kind, ahead, across, turn, alert, strike, draw)
            let scene: &[(Kind, f32, f32, f32, bool, f32, f32)] = if base == "mob_fight" {
                &[
                    (Kind::Zombie, 3.6, -0.3, 0.0, true, 0.55, 0.0),
                    (Kind::Skeleton, 8.0, 2.6, 0.15, true, 0.0, 0.8),
                ]
            } else {
                &[
                    (Kind::Zombie, 5.2, -2.0, 0.25, true, 0.0, 0.0),
                    (Kind::Skeleton, 6.8, 1.9, -0.2, true, 0.0, 1.0),
                    (Kind::Zombie, 9.5, 0.4, 1.4, false, 0.0, 0.0),
                    (Kind::Skeleton, 10.5, -3.6, 2.4, false, 0.0, 0.0),
                ]
            };
            for &(kind, ahead, across, turn, alert, strike, draw) in scene {
                let feet = floor_of(&self.collision, eye + fwd * ahead + right * across);
                if let Some(id) = self.creatures.summon(kind, feet.to_array(), Fleece::Cream) {
                    if base == "mob_fight" && kind == Kind::Zombie {
                        let _ =
                            self.creatures
                                .hit(id, 9.0, (eye - fwd * 2.0).to_array(), false, 0.0);
                    }
                    self.creatures
                        .pose_hostile_for_capture(id, facing(turn), alert, strike, draw);
                }
            }
            // An arrow in the air from the drawing skeleton, flying across the view (seen side on, as a dodge sees it).
            let (bow_ahead, bow_across) = if base == "mob_fight" {
                (8.0, 2.6)
            } else {
                (6.8, 1.9)
            };
            let bow = floor_of(&self.collision, eye + fwd * bow_ahead + right * bow_across)
                + Vec3::Y * 1.45;
            let target = eye + fwd * 3.0 - right * 4.0 - Vec3::Y * 1.0;
            self.creatures
                .arrow_for_capture(bow.to_array(), target.to_array(), 0.14);
            return;
        }
        if let Some(since) = base
            .strip_prefix("hand_hold_oak_bow__bow_s")
            .and_then(|r| r.split_once("_r"))
            .and_then(|(_, t)| t.parse::<u32>().ok())
        {
            // A release filmstrip frame: the arrow loosed `since` hundredths of a second ago, from the nocked arrow
            // that the hand drew this frame (so it is where the nocked one was).
            if let (Some((tail, head)), true) = (self.character.bow.nock_world, since > 0) {
                let f = self.player.forward();
                self.creatures.release_arrow_for_capture(
                    tail,
                    head,
                    self.player.body.eye(),
                    [f.x, f.y, f.z],
                    since as f32 / 100.0,
                );
            }
            return;
        }
        if base == "mob_bow_side" {
            // The same three draws loosed across the view, so each arrow is seen side-on: its shaft must lie along its
            // path and tip down with the arc.
            let from = eye + fwd * 4.5 - right * 4.0 - Vec3::Y * 0.4;
            for (stage, lift) in [(0usize, 0.3_f32), (1, 0.22), (2, 0.15)] {
                let dir = (right + Vec3::Y * lift).normalize();
                let start = from + fwd * (1.1 * stage as f32);
                let flown = [0.45_f32, 0.3, 0.2][stage];
                self.creatures.player_arrow_for_capture(
                    stage,
                    start.to_array(),
                    dir.to_array(),
                    flown,
                );
            }
            return;
        }
        if base == "mob_skeleton_draw" {
            // A skeleton's draw through the player's bow stages, left to right, side-on: slack, stage one, stage two
            // (its stage), and the hold just before it looses. The string and arrow come back with the draw.
            let full = orvale_core::bow::OAK_BOW.stages[2].at;
            let at = |i: usize| orvale_core::bow::OAK_BOW.stages[i].at;
            let draws = [0.0, at(0), at(1), at(1) + 0.2];
            for (i, d) in draws.iter().enumerate() {
                let spot = eye + fwd * 4.2 + right * (-3.0 + 2.0 * i as f32);
                let feet = floor_of(&self.collision, spot);
                if let Some(id) =
                    self.creatures
                        .summon(Kind::Skeleton, feet.to_array(), Fleece::Cream)
                {
                    self.creatures.pose_hostile_for_capture(
                        id,
                        facing(std::f32::consts::FRAC_PI_2),
                        true,
                        0.0,
                        d / orvale_core::creatures::hostile_draw_time(),
                    );
                }
            }
            let _ = full;
            return;
        }
        if base == "mob_bow_stuck_close" {
            // Proof that arrows stay in a body: one zombie close up, side-on, with three arrows in it (the same
            // `stick_in` a hit uses), their shafts and fletching standing out of its side.
            let feet = floor_of(&self.collision, eye + fwd * 3.2);
            if let Some(id) = self
                .creatures
                .summon(Kind::Zombie, feet.to_array(), Fleece::Cream)
            {
                self.creatures.pose_hostile_for_capture(
                    id,
                    facing(std::f32::consts::FRAC_PI_2),
                    false,
                    0.0,
                    0.0,
                );
                for (d, lift, side) in [
                    (right + fwd * 0.3, 0.7_f32, 0.15_f32),
                    (right - Vec3::Y * 0.2, 0.5, -0.12),
                    (right + fwd * 0.5 - Vec3::Y * 0.35, 0.85, 0.0),
                ] {
                    self.creatures.arrow_in_creature_for_capture(
                        id,
                        d.normalize().to_array(),
                        lift,
                        side,
                    );
                }
            }
            return;
        }
        if base == "mob_bow_stuck" {
            // Arrows that struck: three in a zombie's body (they ride with it until it dies), one in a skeleton, and two
            // fallen ones standing in the ground to be picked up.
            let feet = floor_of(&self.collision, eye + fwd * 6.0 - right * 1.0);
            if let Some(id) = self
                .creatures
                .summon(Kind::Zombie, feet.to_array(), Fleece::Cream)
            {
                self.creatures
                    .pose_hostile_for_capture(id, facing(0.6), true, 0.0, 0.0);
                for (d, lift, side) in [
                    (right + fwd * 0.25, 0.62_f32, 0.12_f32),
                    (right - Vec3::Y * 0.15, 0.45, -0.15),
                    (right + fwd * 0.4 - Vec3::Y * 0.3, 0.8, 0.05),
                ] {
                    self.creatures.arrow_in_creature_for_capture(
                        id,
                        d.normalize().to_array(),
                        lift,
                        side,
                    );
                }
            }
            let feet = floor_of(&self.collision, eye + fwd * 7.5 + right * 2.4);
            if let Some(id) = self
                .creatures
                .summon(Kind::Skeleton, feet.to_array(), Fleece::Cream)
            {
                self.creatures
                    .pose_hostile_for_capture(id, facing(0.0), true, 0.0, 0.0);
                self.creatures.arrow_in_creature_for_capture(
                    id,
                    (-right + fwd * 0.2).normalize().to_array(),
                    0.62,
                    0.0,
                );
            }
            for (ahead, across) in [(3.6_f32, 0.6_f32), (4.4, -1.5)] {
                let at =
                    floor_of(&self.collision, eye + fwd * ahead + right * across) + Vec3::Y * 0.2;
                self.creatures.stuck_arrow_for_capture(
                    at.to_array(),
                    (fwd - Vec3::Y * 0.9).normalize().to_array(),
                );
            }
            return;
        }
        if base == "mob_bow" {
            // The player's three draw stages in the air side by side (low, medium, full: the full draw flies flattest
            // and furthest), each with its trail, a zombie they are loosed at, and one arrow standing in the ground to
            // be picked up.
            let feet = floor_of(&self.collision, eye + fwd * 9.0 + right * 0.5);
            if let Some(id) = self
                .creatures
                .summon(Kind::Zombie, feet.to_array(), Fleece::Cream)
            {
                self.creatures
                    .pose_hostile_for_capture(id, facing(0.0), true, 0.0, 0.0);
            }
            let from = eye + fwd * 1.8 - right * 1.2 - Vec3::Y * 0.6;
            let ground = floor_of(&self.collision, from);
            for (stage, lift) in [(0usize, 0.2_f32), (1, 0.14), (2, 0.1)] {
                let dir = (fwd + Vec3::Y * lift).normalize();
                let start = from + right * (0.55 * stage as f32);
                let flown = [0.3_f32, 0.22, 0.16][stage];
                let path = self.creatures.player_arrow_for_capture(
                    stage,
                    start.to_array(),
                    dir.to_array(),
                    flown,
                );
                for w in path.windows(2) {
                    orvale_core::creatures::fx::arrow_trail(
                        &mut self.character.particles,
                        [
                            w[1][0] + (w[1][0] - w[0][0]),
                            w[1][1] + (w[1][1] - w[0][1]),
                            w[1][2] + (w[1][2] - w[0][2]),
                        ],
                        w[1],
                        orvale_core::bow::FLINT_ARROW.trail,
                    );
                }
            }
            let stuck = floor_of(&self.collision, eye + fwd * 4.2 + right * 1.0) + Vec3::Y * 0.2;
            self.creatures.stuck_arrow_for_capture(
                stuck.to_array(),
                (fwd - Vec3::Y * 0.8).normalize().to_array(),
            );
            let _ = ground;
            return;
        }
        if name == "mob_damage_numbers" {
            // Floating numbers frozen at seven ages along their life: a normal hit row and a crit row.
            use orvale_core::creatures::{Popup, POPUP_TIME};
            let base = floor_of(&self.collision, eye + fwd * 6.0);
            // One sheep off to the side keeps the creature overlay running (it skips an empty crowd).
            if self.creatures.is_empty() {
                let feet = floor_of(&self.collision, eye + fwd * 5.0 - right * 7.0);
                let _ = self.creatures.summon(
                    orvale_core::creatures::Kind::Sheep,
                    feet.to_array(),
                    orvale_core::creatures::Fleece::Cream,
                );
            }
            self.creatures.popups.clear();
            for (row, crit) in [(0.4_f32, false), (2.0, true)] {
                for (i, age) in [0.03_f32, 0.08, 0.15, 0.3, 0.5, 0.7, 0.88]
                    .iter()
                    .enumerate()
                {
                    let at = base + right * (i as f32 * 1.5 - 4.5) + Vec3::Y * row;
                    self.creatures.popups.push(Popup {
                        at: at.to_array(),
                        amount: if crit { 128.0 } else { 27.0 },
                        crit,
                        age: age * POPUP_TIME,
                    });
                }
            }
            return;
        }
        if name == "mob_poses"
            || name == "mob_wild"
            || name == "mob_fox"
            || name == "mob_fox_maple"
            || name == "mob_farm"
        {
            // The motion poses side by side: a sheep at a run, a zombie and a skeleton flinching, the bow kick, and both
            // hostiles halfway through their fall. (kind, across, hurt, shot, fleeing, dying)
            // `mob_wild`: hares and deer standing, bounding, hurt and fallen, with a sheep for scale.
            let wild: &[(Kind, f32, f32, f32, bool, f32)] = &[
                (Kind::Hare, -5.0, 0.0, 0.0, false, 0.0),
                (Kind::Hare, -3.6, 0.0, 0.0, true, 0.0),
                (Kind::Hare, -2.2, 0.7, 0.0, false, 0.0),
                (Kind::Hare, -0.8, 0.0, 0.0, false, 0.6),
                (Kind::Sheep, 0.6, 0.0, 0.0, false, 0.0),
                (Kind::Deer, 2.6, 0.0, 0.0, false, 0.0),
                (Kind::Deer, 5.0, 0.0, 0.0, true, 0.0),
                (Kind::Deer, 7.4, 0.0, 0.0, false, 0.6),
            ];
            // `mob_fox`: foxes standing, bounding, hurt and fallen, with a hare for scale.
            let foxes: &[(Kind, f32, f32, f32, bool, f32)] = &[
                (Kind::Fox, -3.4, 0.0, 0.0, false, 0.0),
                (Kind::Fox, -2.0, 0.0, 0.0, true, 0.0),
                (Kind::Hare, -0.6, 0.0, 0.0, false, 0.0),
                (Kind::Fox, 0.8, 0.0, 0.0, false, 0.0),
                (Kind::Fox, 2.2, 0.0, 0.0, true, 0.0),
                (Kind::Fox, 3.6, 0.7, 0.0, false, 0.0),
                (Kind::Fox, 5.0, 0.0, 0.0, false, 0.6),
            ];
            // `mob_fox_maple`: the regular red fox on the left (across < -2) beside the maple-wood russet one, standing,
            // bounding, hurt and fallen, so the two coats sit side by side at the same scale.
            let maple: &[(Kind, f32, f32, f32, bool, f32)] = &[
                (Kind::Fox, -4.0, 0.0, 0.0, false, 0.0),
                (Kind::Fox, -2.6, 0.0, 0.0, true, 0.0),
                (Kind::Fox, -1.2, 0.0, 0.0, false, 0.0),
                (Kind::Fox, 0.2, 0.0, 0.0, true, 0.0),
                (Kind::Fox, 1.6, 0.7, 0.0, false, 0.0),
                (Kind::Fox, 3.0, 0.0, 0.0, false, 0.6),
            ];
            // `mob_farm`: chickens (white, brown, grey) and pigs standing, running, hurt and fallen, with a sheep for scale.
            let farm: &[(Kind, f32, f32, f32, bool, f32)] = &[
                (Kind::Chicken, -5.2, 0.0, 0.0, false, 0.0),
                (Kind::Chicken, -4.2, 0.0, 0.0, false, 0.0),
                (Kind::Chicken, -3.2, 0.0, 0.0, false, 0.0),
                (Kind::Chicken, -2.2, 0.0, 0.0, true, 0.0),
                (Kind::Chicken, -1.2, 0.7, 0.0, false, 0.0),
                (Kind::Chicken, -0.2, 0.0, 0.0, false, 0.6),
                (Kind::Sheep, 1.4, 0.0, 0.0, false, 0.0),
                (Kind::Pig, 3.2, 0.0, 0.0, false, 0.0),
                (Kind::Pig, 4.8, 0.0, 0.0, true, 0.0),
                (Kind::Pig, 6.2, 0.7, 0.0, false, 0.0),
                (Kind::Pig, 7.8, 0.0, 0.0, false, 0.6),
            ];
            let scene: &[(Kind, f32, f32, f32, bool, f32)] = if name == "mob_farm" {
                farm
            } else if name == "mob_fox" {
                foxes
            } else if name == "mob_fox_maple" {
                maple
            } else if name == "mob_wild" {
                wild
            } else {
                &[
                    (Kind::Sheep, -5.0, 0.6, 0.0, true, 0.0),
                    (Kind::Zombie, -3.0, 1.0, 0.0, false, 0.0),
                    (Kind::Skeleton, -1.0, 0.0, 1.0, false, 0.0),
                    (Kind::Zombie, 1.2, 0.0, 0.0, false, 0.6),
                    (Kind::Skeleton, 3.6, 0.0, 0.0, false, 0.6),
                    (Kind::Sheep, 5.4, 0.0, 0.0, false, 0.6),
                ]
            };
            for &(kind, across, hurt, shot, fleeing, dying) in scene {
                let feet = floor_of(&self.collision, eye + fwd * 7.0 + right * across);
                // In `mob_fox` the foxes from the middle on are the grey kind; in `mob_fox_maple` the ones from
                // across -2 on are the maple russet kind.
                let fleece = if kind == Kind::Fox && name == "mob_fox_maple" {
                    if across >= -2.0 {
                        Fleece::Maple
                    } else {
                        Fleece::Cream
                    }
                } else if kind == Kind::Fox && across > 0.0 {
                    Fleece::Grey
                } else if kind == Kind::Chicken && name == "mob_farm" {
                    [Fleece::Cream, Fleece::Brown, Fleece::Grey][(across.abs() as usize) % 3]
                } else {
                    Fleece::Cream
                };
                if let Some(id) = self.creatures.summon(kind, feet.to_array(), fleece) {
                    let alert = shot > 0.0;
                    self.creatures
                        .pose_hostile_for_capture(id, facing(0.5), alert, 0.0, 0.0);
                    self.creatures
                        .pose_motion_for_capture(id, hurt, shot, fleeing, dying);
                }
            }
            return;
        }
        // (ahead, across, fleece, turn, grazing, shorn)
        let scene: &[(f32, f32, Fleece, f32, bool, bool)] = match name {
            "mob_sheep_hurt" => &[(4.2, 0.0, Fleece::Cream, 0.7, false, false)],
            _ => &[
                (7.0, -3.6, Fleece::Cream, 0.9, false, false),
                (6.4, -1.2, Fleece::Grey, -0.5, true, false),
                (7.2, 1.2, Fleece::Brown, 1.8, false, false),
                (6.6, 3.6, Fleece::Dusk, -1.2, false, false),
                (9.8, 0.2, Fleece::Cream, 0.3, true, true),
            ],
        };
        for &(ahead, across, fleece, turn, grazing, shorn) in scene {
            let spot = eye + fwd * ahead + right * across;
            let feet = floor_of(&self.collision, spot);
            if let Some(id) = self.creatures.summon(Kind::Sheep, feet.to_array(), fleece) {
                let hurt = if name == "mob_sheep_hurt" { 7.0 } else { 0.0 };
                self.creatures
                    .pose_for_capture(id, facing(turn), grazing, shorn, 0.0);
                if hurt > 0.0 {
                    let from = (eye - fwd * 2.0).to_array();
                    let _ = self.creatures.hit(id, hurt, from, true, 0.0);
                }
            }
        }
    }

    /// `/summon`: `count` creatures of the kind named `kind` on the ground three blocks ahead, in a little ring.
    pub(super) fn summon_creatures(
        &mut self,
        kind: &str,
        count: u32,
        level: Option<u8>,
    ) -> Result<u32, String> {
        use orvale_core::creatures::{Fleece, Kind};
        if !creatures_enabled() {
            return Err("Creatures are turned off (TERRANE_MOBS=0).".into());
        }
        let k = Kind::from_name(kind).ok_or_else(|| format!("No creature called {kind}."))?;
        if self.creatures.seed != self.seed {
            self.creatures = orvale_core::creatures::Creatures::new(self.seed);
        }
        let f = self.player.forward();
        let ahead = Vec3::new(f.x, 0.0, f.z).normalize_or_zero() * 3.0;
        let centre = Vec3::from(self.player.body.feet) + ahead;
        let mut put = 0;
        for i in 0..count {
            let a = i as f32 * 2.39996;
            let r = if count > 1 {
                0.6 + 0.35 * i as f32
            } else {
                0.0
            };
            let spot = centre + Vec3::new(a.cos() * r, 0.0, a.sin() * r);
            let feet = floor_of(&self.collision, spot);
            let fleece = Fleece::ALL[(i as usize) % Fleece::ALL.len()];
            if let Some(id) = self.creatures.summon(k, feet.to_array(), fleece) {
                if let Some(lv) = level {
                    self.creatures.set_level(id, lv);
                }
                put += 1;
            }
        }
        if put == 0 {
            return Err("Too many creatures already.".into());
        }
        Ok(put)
    }

    /// The swing's hit window opened: hit the creature under the crosshair, or with a sword one just in front.
    pub(super) fn creature_strike(&mut self) {
        use orvale_core::combat_feel as feel;
        use orvale_core::creatures::damage;
        if !creatures_enabled() || !self.mode.mode().can_interact() || self.creatures.is_empty() {
            return;
        }
        let feet = self.player.body.feet;
        let target = self.creatures.aimed.or_else(|| {
            if !self.sword_held() {
                return None;
            }
            let look = self.player.forward();
            let chest = [feet[0], feet[1] + 1.0, feet[2]];
            // A spear's jab is narrow and long: it keeps the sweep's reach plus what the spear adds, in a tight cone.
            let held = self.profile.hotbar.selected_stack(&self.profile.inventory);
            let (extra, cone) = if self.held_class() == orvale_core::combat_moves::Class::Spear {
                (
                    damage::melee_reach(held) - damage::MELEE_REACH,
                    damage::SWEEP_CONE * 0.6,
                )
            } else {
                (0.0, damage::SWEEP_CONE)
            };
            self.creatures
                .around(chest, [look.x, look.z], damage::SWEEP_REACH + extra, cone)
                .first()
                .copied()
        });
        let Some(id) = target else {
            return;
        };
        // Cleaving Finisher: the combo's third strike takes everything in front, not only the one aimed at.
        let cleave =
            orvale_core::perks::has(&self.profile, Perk::CleavingFinisher)
                && self.sword_held()
                && self.character.attack.share().is_some_and(|(m, _)| {
                    std::ptr::eq(m, &orvale_core::combat_moves::SWORD_COMBO[2])
                });
        let mut ids = vec![id];
        if cleave {
            let look = self.player.forward();
            let chest = [feet[0], feet[1] + 1.0, feet[2]];
            ids.extend(
                self.creatures
                    .around(
                        chest,
                        [look.x, look.z],
                        damage::SWEEP_REACH,
                        damage::SWEEP_CONE,
                    )
                    .into_iter()
                    .filter(|&o| o != id),
            );
        }
        for id in ids {
            self.strike_one(id, feet);
            if cleave {
                self.creatures.stun(id, orvale_core::perks::CLEAVE_STUN);
            }
        }
    }

    /// The held weapon's blow on creature `id`.
    fn strike_one(&mut self, id: u32, feet: [f32; 3]) {
        use orvale_core::combat_feel as feel;
        use orvale_core::creatures::damage;
        let t = orvale_core::stats::totals(&self.profile);
        let held = self.profile.hotbar.selected_stack(&self.profile.inventory);
        let roll = self.creatures.roll();
        let mut hit = damage::melee(damage::weapon_power(held), &t, roll);
        hit.amount = self.beast_strength(id, hit.amount);
        let flat = damage::KNOCK + if hit.crit { damage::KNOCK_CRIT } else { 0.0 };
        let on = self.settings.combat_feel;
        let knock = self.creatures.get(id).map_or(flat, |c| {
            feel::knock(on, flat, c.kind, hit.amount, c.kind.def().health)
        });
        let spear = self.held_class() == orvale_core::combat_moves::Class::Spear;
        if let Some(s) = self.creatures.hit(id, hit.amount, feet, hit.crit, knock) {
            self.character
                .attack
                .hit_stop(feel::melee_stop(on, s.crit, s.killed));
            if spear {
                self.creature_sound(orvale_core::sound::Creature::SpearHit, s.at);
            }
            self.on_struck(s);
        }
    }

    /// `amount` against creature `id` with its Bestiary tier's Strength added (`gameplay/bestiary.rs`).
    fn beast_strength(&self, id: u32, amount: f32) -> f32 {
        let Some(kind) = self.creatures.get(id).map(|c| c.kind) else {
            return amount;
        };
        let bonus = self.profile.bestiary.strength(kind) as f32;
        if bonus == 0.0 {
            return amount;
        }
        let strength =
            orvale_core::stats::totals(&self.profile).get(orvale_core::stats::Stat::Strength);
        orvale_core::gameplay::bestiary::strengthen(amount, strength, bonus)
    }

    /// The player's arrow reached creature `id`: the hit lands like a blow, with the damage and knockback the shot
    /// carried, and Combat XP comes with a kill.
    fn arrow_strike(&mut self, id: u32, damage: f32, knock: f32, crit: bool, from: [f32; 3]) {
        let damage = self.beast_strength(id, damage);
        if let Some(s) = self.creatures.hit(id, damage, from, crit, knock) {
            self.on_struck(s);
        }
    }

    /// An air slam planted: every creature within `SLAM_REACH` of the landing takes a plain hit (no crit).
    pub(super) fn creature_slam_hits(&mut self) {
        use orvale_core::combat_feel as feel;
        use orvale_core::creatures::damage;
        use orvale_core::perks;
        if !creatures_enabled() || self.creatures.is_empty() {
            return;
        }
        let feet = self.player.body.feet;
        let t = orvale_core::stats::totals(&self.profile);
        let held = self.profile.hotbar.selected_stack(&self.profile.inventory);
        let hit = damage::melee(damage::weapon_power(held), &t, 1.0);
        let shock = perks::has(&self.profile, Perk::Shockwave);
        let ids = self.creatures.around(
            [feet[0], feet[1] + 0.9, feet[2]],
            [1.0, 0.0],
            damage::SLAM_REACH + if shock { perks::SHOCK_REACH } else { 0.0 },
            std::f32::consts::PI,
        );
        let on = self.settings.combat_feel;
        for id in ids {
            let knock = self.creatures.get(id).map_or(damage::KNOCK_ABILITY, |c| {
                feel::knock(
                    on,
                    damage::KNOCK_ABILITY,
                    c.kind,
                    hit.amount,
                    c.kind.def().health,
                )
            });
            let amount = self.beast_strength(id, hit.amount);
            let knock = knock * if shock { perks::SHOCK_KNOCK } else { 1.0 };
            if let Some(s) = self.creatures.hit(id, amount, feet, false, knock) {
                if shock {
                    self.creatures.stun(id, perks::SHOCK_STUN);
                }
                if on {
                    self.character.attack.hit_stop(feel::STOP_SLAM_HIT);
                }
                self.on_struck(s);
            }
        }
    }

    /// A sword ability reached the moment it lands: every creature in its reach takes its damage.
    pub(super) fn creature_ability_hits(
        &mut self,
        ability: &'static orvale_core::sword_ability::Ability,
        yaw: f32,
    ) {
        use orvale_core::creatures::damage;
        if !creatures_enabled() || self.creatures.is_empty() {
            return;
        }
        let feet = self.player.body.feet;
        let all_round = ability.item == orvale_core::sword_ability::FROSTFALL.item;
        let cone = if all_round { std::f32::consts::PI } else { 0.5 };
        let centre = [feet[0], feet[1] + 0.9, feet[2]];
        let ids = self
            .creatures
            .around(centre, [yaw.cos(), yaw.sin()], ability.reach, cone);
        let hit = damage::ability(ability.damage, &orvale_core::stats::totals(&self.profile));
        if !ids.is_empty() {
            self.player.bump(0.25);
        }
        for id in ids {
            let amount = self.beast_strength(id, hit.amount);
            if let Some(s) = self
                .creatures
                .hit(id, amount, feet, false, damage::KNOCK_ABILITY)
            {
                self.on_struck(s);
            }
        }
    }

    /// A brief glow at the screen's edges in `rgb`, at `strength` (0 to 1); a stronger one already showing wins.
    /// Nothing when the Screen flash setting is off.
    pub(super) fn flash_edges(&mut self, rgb: [u8; 3], strength: f32, hold: f32, add: bool) {
        if !self.settings.screen_flash || strength < self.hud.edge_flash {
            return;
        }
        self.hud.edge_flash = strength;
        self.hud.edge_rgb = rgb;
        self.hud.edge_hold = hold;
        self.hud.edge_add = add;
    }

    /// Uses up one XP bottle from the selected hotbar key, if that is what it holds: it breaks where the aim meets the
    /// ground (at most 4 blocks out) in a puff of glass, and 6 to 12 XP of orbs spill out. True when one was used.
    pub(super) fn bottle_use(&mut self) -> bool {
        use orvale_core::gameplay::inventory::Stack;
        const KEY: &str = "orvale:xp_bottle";
        let held = self
            .profile
            .hotbar
            .selected_stack(&self.profile.inventory)
            .is_some_and(|s| matches!(s, Stack::Material { key, .. } if *key == KEY));
        if !held || !self.mode.mode().can_interact() {
            return false;
        }
        if std::mem::replace(&mut self.input.door_held, true) {
            return true;
        }
        if !self.mode.mode().stocks_blocks()
            && self.profile.inventory.take_material(KEY, 1).is_err()
        {
            return false;
        }
        self.character.hand.strike();
        self.player.act_strike = true;
        let (eye, dir) = self.aim();
        let (eye, dir) = (Vec3::from_array(eye), Vec3::from_array(dir));
        let reach = self.aimed.map_or(4.0, |a| {
            let c = Vec3::new(
                a.block[0] as f32 + 0.5,
                a.block[1] as f32 + 1.0,
                a.block[2] as f32 + 0.5,
            );
            (c - eye).length().min(4.0)
        });
        let spot = floor_of(&self.collision, eye + dir * reach);
        let now = crate::app::clock_at(self.started, self.sim_clock);
        let amount = 6 + (now.to_bits() % 7) as u64;
        let values = orvale_core::gameplay::xp::split(amount, 6);
        self.hud
            .spawn_orbs(spot + Vec3::Y * 0.4, spot.y, &values, now);
        self.character
            .break_burst(spot + Vec3::Y * 0.3, [0xC8, 0xFF, 0xD8]);
        self.hud.cues.push(orvale_core::sound::Event::BottleShatter);
        true
    }

    /// The open furnace gives up the XP its finished items hold once its output slot is emptied: the orbs pop out
    /// of the furnace and drift to the player.
    fn furnace_xp(&mut self) {
        use orvale_core::containers::Process;
        let Some(pos) = self.hud.container_at else {
            return;
        };
        let Some(c) = self.hud.containers.get_mut(&pos) else {
            return;
        };
        let Some(Process::Smelt { output, .. }) = c.layout().process else {
            return;
        };
        let held = c.smelting.map_or(0, |s| s.xp);
        if held == 0 || c.slots[output].is_some() {
            return;
        }
        if let Some(s) = c.smelting.as_mut() {
            s.xp = 0;
        }
        let at = Vec3::new(
            pos[0] as f32 + 0.5,
            pos[1] as f32 + 1.1,
            pos[2] as f32 + 0.5,
        );
        let now = crate::app::clock_at(self.started, self.sim_clock);
        self.drop_xp(at, pos[1] as f32 + 1.0, u64::from(held), now);
    }

    /// Drops `amount` player XP as orbs at `at`, to settle at height `floor` (`gameplay::xp::split`).
    pub(super) fn drop_xp(&mut self, at: Vec3, floor: f32, amount: u64, now: f32) {
        let values = orvale_core::gameplay::xp::split(amount, 8);
        self.hud.spawn_orbs(at, floor, &values, now);
    }

    /// A new XP level: a spiral of mint motes round the body and a soft mint glow at the edges (the sound and the toast
    /// come from the HUD).
    pub(super) fn xp_level_fx(&mut self) {
        let t = self.character.time;
        orvale_core::character_fx::level_up(
            &mut self.character.particles,
            self.player.body.feet,
            crate::hud::xp::MINT,
            t,
        );
        self.flash_edges(crate::hud::xp::MINT, 0.7, 0.0, false);
    }

    /// A skill level up: a spiral of motes in the skill's colour around the body and a soft glow at the edges, and a
    /// lump of player XP as orbs round the player.
    /// Shows the level-up card of a pad skill that just gained a level.
    pub(super) fn skill_level_card(&mut self, skill: orvale_core::buttons::Skill) {
        let idx = skill.index();
        let level = orvale_core::buttons::level_for(
            self.profile.buttons.skill_xp[idx].saturating_sub(orvale_core::buttons::BASE[idx].xp),
        );
        let now = self.wave_clock();
        self.game.skill_level_card(idx, level, now);
    }

    pub(super) fn level_up_fx(&mut self, rgb: [u8; 3]) {
        let feet = Vec3::from_array(self.player.body.feet);
        let now = crate::app::clock_at(self.started, self.sim_clock);
        let amount =
            orvale_core::gameplay::xp::amount(orvale_core::gameplay::xp::Source::SkillLevel {
                level: 2,
            });
        self.drop_xp(feet + Vec3::Y * 2.2, feet.y, amount, now);
        let t = self.character.time;
        orvale_core::character_fx::level_up(
            &mut self.character.particles,
            self.player.body.feet,
            rgb,
            t,
        );
        self.flash_edges(rgb, 0.8, 0.0, false);
    }

    /// What a landed hit gives: the soft knock of wool, and on a kill the drops, the Collection, Combat XP and a puff.
    fn on_struck(&mut self, s: orvale_core::creatures::Struck) {
        use orvale_core::creatures::Kind;
        use orvale_core::sound::Creature as C;
        let sound = match (s.kind, s.killed) {
            (Kind::Sheep, false) => C::SheepHurt,
            (Kind::Sheep, true) => C::SheepDeath,
            (Kind::Hare, false) => C::HareHurt,
            (Kind::Hare, true) => C::HareDeath,
            (Kind::Deer, false) => C::DeerHurt,
            (Kind::Deer, true) => C::DeerDeath,
            (Kind::Fox, false) => C::FoxHurt,
            (Kind::Fox, true) => C::FoxDeath,
            (Kind::Chicken, false) => C::ChickenHurt,
            (Kind::Chicken, true) => C::ChickenDeath,
            (Kind::Pig, false) => C::PigHurt,
            (Kind::Pig, true) => C::PigDeath,
            (Kind::Zombie, false) => C::ZombieHurt,
            (Kind::Zombie, true) => C::ZombieDeath,
            (Kind::Skeleton, false) => C::SkeletonHurt,
            (Kind::Skeleton, true) => C::SkeletonDeath,
        };
        self.creature_sound(sound, s.at);
        orvale_core::creatures::fx::hit_chips(
            &mut self.character.particles,
            s.at,
            s.rgb,
            s.crit,
            s.killed,
        );
        if s.crit {
            orvale_core::character_fx::crit_burst(&mut self.character.particles, s.at);
            self.flash_edges(CRIT_GLOW, 0.75, 0.12, true);
            self.player.bump(0.3);
        }
        if s.killed {
            self.player.bump(0.14);
        }
        if !s.killed {
            return;
        }
        self.profile
            .hearth
            .record(orvale_core::gameplay::hearth::Find::Slay, s.kind.def().name);
        if s.wool > 0 {
            self.drop_wool(s.at, s.wool);
        }
        for (key, n) in s.loot.iter() {
            self.drop_item(s.at, key, n);
        }
        // The Bestiary counts the kill (creative too, Nate 13 Dec); a new tier shows its unlock card.
        if let Some(tier) = self.profile.bestiary.record_kill(s.kind) {
            let now = self.wave_clock();
            self.game
                .creature_tier_up(s.kind.name(), u32::from(tier), now);
            self.play_event(orvale_core::sound::Event::LevelUp);
        }
        // Magic Find, only on a creature at Bestiary tier I or higher: each drop may come twice.
        let player_mf =
            orvale_core::stats::totals(&self.profile).get(orvale_core::stats::Stat::MagicFind);
        if let Some(mf) = orvale_core::gameplay::bestiary::kill_magic_find(
            &self.profile.bestiary,
            s.kind,
            player_mf,
        ) {
            let mut all = s.loot;
            all.add("orvale:wool", s.wool);
            let extra =
                orvale_core::creatures::drops::lucky(s.kind, &all, mf, || self.creatures.roll());
            for (key, n) in extra.iter() {
                self.drop_item(s.at, key, n);
                let text = format!(
                    "+{n} {} ({} Magic Find)",
                    orvale_core::hub::viewer::name_of(key),
                    mf.round() as i32
                );
                self.notify(orvale_core::notice::Kind::LuckyFind, &text, None);
            }
            // One chime per kill, however many items came twice.
            if !extra.is_empty() {
                self.play_event(orvale_core::sound::Event::LuckyFind);
            }
        }
        {
            let health = match s.kind {
                Kind::Sheep | Kind::Hare | Kind::Chicken => 8,
                Kind::Pig => 10,
                Kind::Fox => 10,
                Kind::Deer => 12,
                Kind::Zombie | Kind::Skeleton => {
                    (20.0 * orvale_core::creatures::level::Scale::of(s.level).xp).round() as u32
                }
            };
            let amount =
                orvale_core::gameplay::xp::amount(orvale_core::gameplay::xp::Source::Kill {
                    health,
                });
            let at = Vec3::from_array(s.at);
            let now = crate::app::clock_at(self.started, self.sim_clock);
            self.drop_xp(at, at.y - 0.6, amount, now);
            // A hostile now and then drops an XP bottle (about one kill in twelve).
            let roll = (at.x.to_bits() ^ at.z.to_bits().rotate_left(11) ^ now.to_bits())
                .wrapping_mul(2_654_435_761);
            if s.kind != Kind::Sheep && roll.is_multiple_of(12) {
                self.hud.spawn(
                    orvale_core::gameplay::inventory::Stack::Material {
                        key: "orvale:xp_bottle",
                        count: 1,
                    },
                    floor_of(&self.collision, at),
                    now,
                );
            }
        }
        let combat = orvale_core::buttons::Skill::Combat.index();
        let lv = |xp: u64| {
            orvale_core::buttons::level_for(
                xp.saturating_sub(orvale_core::buttons::BASE[combat].xp),
            )
        };
        let before = lv(self.profile.buttons.skill_xp[combat]);
        // A Bestiary tier adds its share of Combat XP from that creature.
        let xp = self.profile.bestiary.boosted_xp(s.kind, s.xp);
        let xp = orvale_core::stats::xp_with_wisdom(
            &self.profile,
            orvale_core::buttons::Skill::Combat,
            xp,
        );
        self.profile.buttons.skill_xp[combat] =
            self.profile.buttons.skill_xp[combat].saturating_add(xp);
        if lv(self.profile.buttons.skill_xp[combat]) > before {
            self.play_event(orvale_core::sound::Event::LevelUp);
            self.level_up_fx(orvale_core::buttons::look::colour(
                orvale_core::buttons::Skill::Combat,
            ));
            self.skill_level_card(orvale_core::buttons::Skill::Combat);
        }
    }

    /// A creature's sound from `at`: panned by where it is across the view, and quieter with distance (silent past
    /// 40 blocks). Nothing in a capture run.
    pub(super) fn creature_sound(&mut self, c: orvale_core::sound::Creature, at: [f32; 3]) {
        self.world_sound_at(orvale_core::sound::Sound::Creature(c), at);
    }

    /// A sound at the player's own bow: not panned, full gain for its category. Nothing in a capture run.
    pub(super) fn own_sound(&mut self, c: orvale_core::sound::Creature) {
        if self.capture.is_some() {
            return;
        }
        let sound = orvale_core::sound::Sound::Creature(c);
        let gain = self.settings.gain_for(sound.category());
        self.audio.play(sound, gain);
    }

    /// Play the splashes the world thread sent this frame (`Msg::Splash`).
    pub(super) fn play_splashes(&mut self) {
        for (at, force) in std::mem::take(&mut self.splashes) {
            self.world_sound_at(orvale_core::sound::Sound::Splash { force }, at);
        }
    }

    /// A world sound from `at` (a creature, a splash): panned by where it is across the view, and quieter with
    /// distance (silent past 40 blocks). Nothing in a capture run.
    fn world_sound_at(&mut self, sound: orvale_core::sound::Sound, at: [f32; 3]) {
        if self.capture.is_some() {
            return;
        }
        let eye = self.camera_eye();
        let (_, right, _) = self.frame_view();
        let to = Vec3::from(at) - eye;
        let dist = to.length();
        if dist > 40.0 {
            return;
        }
        let pan = if dist > 0.5 {
            (to / dist).dot(right).clamp(-1.0, 1.0) * 0.8
        } else {
            0.0
        };
        let falloff = 1.0 / (1.0 + dist / 8.0) * (1.0 - dist / 40.0);
        let gain = self.settings.gain_for(sound.category()) * falloff;
        self.audio.play_panned(sound, gain, pan);
    }

    /// Wide Sow: a till or a sowing also works the cell on each side, as the same aim moved one block over. A seed is
    /// only sent where the stack has one for it.
    pub(super) fn wide_sow(
        &mut self,
        eye: [f32; 3],
        dir: [f32; 3],
        kind: crate::worker::UseKind,
        slot: Option<usize>,
    ) {
        use crate::worker::UseKind;
        use orvale_core::gameplay::inventory::Stack;
        use orvale_core::perks;
        if !matches!(kind, UseKind::Till | UseKind::TillDamp | UseKind::Plant(_))
            || !perks::has(&self.profile, Perk::WideSow)
        {
            return;
        }
        let spare = match slot.and_then(|s| self.profile.inventory.get(s)) {
            Some(Stack::Material { count, .. }) => count.saturating_sub(1) as usize,
            _ => 2,
        };
        for [dx, dz] in perks::sow_steps(dir).into_iter().take(spare) {
            let _ = self.to_world.send(Cmd::Use {
                eye: [eye[0] + dx as f32, eye[1], eye[2] + dz as f32],
                dir,
                kind,
                slot,
            });
        }
    }

    /// A blow or arrow turned aside: the attacker is stunned, and with Return to Sender an arrow goes back to it.
    /// Zombies only swing and skeletons only shoot, so the kind says which this was.
    fn parry(&mut self, kind: orvale_core::creatures::Kind, amount: f32, from: [f32; 3]) {
        use orvale_core::creatures::{arrow::Arrow, Kind};
        use orvale_core::perks;
        let feet = self.player.body.feet;
        let chest = [feet[0], feet[1] + 1.2, feet[2]];
        let reach = if kind == Kind::Skeleton { 48.0 } else { 6.0 };
        // An arrow's `from` is a point on its path, so the archer is looked for round the player.
        let at = if kind == Kind::Skeleton { feet } else { from };
        if let Some(id) = self.creatures.nearest(kind, at, reach) {
            self.creatures.stun(id, perks::PARRY_STUN);
            if kind == Kind::Skeleton && perks::has(&self.profile, Perk::ReturnToSender) {
                let target = self.creatures.get(id).map(|c| c.body.centre());
                if let Some(a) = target.and_then(|t| Arrow::returned(chest, t, amount * 2.0)) {
                    self.creatures.shoot(a);
                }
            }
        }
        orvale_core::creatures::fx::nock_glint(&mut self.character.particles, chest);
        self.creature_sound(orvale_core::sound::Creature::ArrowHit, chest);
    }

    /// A hostile's blow or arrow on the player: Ward, then Defense (in `hurt`), and a push away from where it came
    /// from. A push off a ledge is a fall like any other, so Fall Guard applies when the body lands.
    fn hostile_hit(
        &mut self,
        kind: orvale_core::creatures::Kind,
        amount: f32,
        from: [f32; 3],
        knock: f32,
    ) {
        use orvale_core::health;
        use orvale_core::stats::{totals, Stat};
        if self.mode.mode().is_creative() || self.vitals.dead {
            return;
        }
        let t = totals(&self.profile);
        let max = health::max_health(&t);
        // A raised sword guard takes part of the blow and the push; raised just in time (Parry), all of both.
        use orvale_core::perks::{self, Guarded};
        let guarding = self.character.attack.guarding() && self.sword_held();
        let fresh = self
            .character
            .attack
            .fresh_guard(perks::PARRY_WINDOW, perks::PARRY_REST);
        self.character.attack.blows += 1;
        let (amount, knock) = match perks::guarded(&self.profile, guarding, fresh) {
            Guarded::Parried => {
                self.character.attack.parried += 1;
                self.character.attack.last_share = 0.0;
                return self.parry(kind, amount, from);
            }
            Guarded::Taken { damage, push } => {
                self.character.attack.last_share = damage;
                (amount * damage, knock * push)
            }
        };
        self.hurt(health::warded(amount, &t), t.get(Stat::Defense), max);
        // A knock-out by a creature counts in its Bestiary entry.
        if self.vitals.dead {
            self.profile.bestiary.record_death(kind);
        }
        let body = &mut self.player.body;
        let (dx, dz) = (body.feet[0] - from[0], body.feet[2] - from[2]);
        let len = (dx * dx + dz * dz).sqrt();
        if len > 1e-3 && knock > 0.0 {
            body.vel[0] = dx / len * knock;
            body.vel[2] = dz / len * knock;
            body.vel[1] = body.vel[1].max(4.0);
            body.on_ground = false;
        }
    }

    /// Puts `n` wool on the ground at `at` and counts it for the Wool Collection, as a block's drop is counted.
    fn drop_wool(&mut self, at: [f32; 3], n: u32) {
        self.drop_item(at, "orvale:wool", n);
    }

    /// Puts `n` of the material `key` on the ground at `at` and counts it for its Collection, if it has one.
    pub(super) fn drop_item(&mut self, at: [f32; 3], key: &'static str, n: u32) {
        use orvale_core::gameplay::inventory::Stack;
        let now = crate::app::clock_at(self.started, self.sim_clock);
        self.hud.spawn(
            Stack::Material { key, count: n },
            floor_of(&self.collision, Vec3::from(at)),
            now,
        );
        for tier in self.profile.collections.record(key, n) {
            super::notify::tier_up_effects(
                &mut self.profile.collections,
                &mut *self.game,
                key,
                tier,
                now,
                self.capture.is_none(),
            );
        }
    }

    /// Feeds creature `id` the held material `key`. True when it ate.
    fn feed_creature(&mut self, id: u32, key: &'static str) -> bool {
        use orvale_core::creatures::livestock::Produce;
        let Some(produce) = self.creatures.feed(id, key) else {
            return false;
        };
        let at = self.creatures.get(id).map(|c| c.body.centre());
        if self.mode.mode().stocks_blocks() {
            let slot = self.profile.hotbar.selected();
            let _ = self.profile.inventory.take_one(slot);
        }
        self.character.hand.strike();
        self.player.act_strike = true;
        if let Some(at) = at {
            if produce == Produce::Fleece {
                self.character.sprout(Vec3::from(at), 6);
            }
            use orvale_core::creatures::Kind;
            use orvale_core::sound::Creature as C;
            // The animal answers with its own call.
            let call = match self.creatures.get(id).map(|c| c.kind) {
                Some(Kind::Sheep) => Some(C::SheepCall),
                Some(Kind::Chicken) => Some(C::ChickenCall),
                Some(Kind::Pig) => Some(C::PigCall),
                _ => None,
            };
            if let Some(call) = call {
                self.creature_sound(call, at);
            }
        }
        true
    }

    /// A right-click with a spawn egg in hand, on a block: puts that creature on top of the block. The creature's
    /// level comes from the distance to the spawn, as for any other. Creative only, so the egg is not used up.
    /// Returns true when the click was used.
    pub(super) fn egg_use(&mut self) -> bool {
        use orvale_core::creatures::{egg, Fleece};
        let Some(kind) = self.held_material().and_then(egg::kind_of) else {
            return false;
        };
        if !self.mode.mode().can_interact() {
            return false;
        }
        let Some(cell) = self.aimed.map(|a| a.block) else {
            return false;
        };
        if !creatures_enabled() {
            return true;
        }
        if self.creatures.seed != self.seed {
            self.creatures = orvale_core::creatures::Creatures::new(self.seed);
        }
        let spot = Vec3::new(
            cell[0] as f32 + 0.5,
            cell[1] as f32 + 1.0,
            cell[2] as f32 + 0.5,
        );
        let n =
            (cell[0].wrapping_mul(31) ^ cell[2].wrapping_mul(17) ^ cell[1]).unsigned_abs() as usize;
        let fleece = Fleece::ALL[n % Fleece::ALL.len()];
        if self
            .creatures
            .summon(kind, spot.to_array(), fleece)
            .is_some()
        {
            self.character.hand.strike();
            self.player.act_strike = true;
        }
        true
    }

    /// A right-click on the creature under the crosshair. Shears on a sheep with its fleece shear it. Returns true
    /// when the click was used.
    pub(super) fn creature_use(&mut self) -> bool {
        let Some(id) = self.creatures.aimed else {
            return false;
        };
        if !self.mode.mode().can_interact() {
            return false;
        }
        // Food a farm animal eats feeds it (one item used up outside Creative); a sheep's fleece grows back, a hen lays.
        if let Some(key) = self.held_material() {
            if key != "orvale:shears" {
                return self.feed_creature(id, key);
            }
        }
        if self.held_material() != Some("orvale:shears") {
            return false;
        }
        let Some(n) = self.creatures.shear(id) else {
            return false;
        };
        let at = self.creatures.get(id).map(|c| c.body.centre());
        if let Some(at) = at {
            self.drop_wool(at, n);
        }
        self.character.hand.strike();
        self.player.act_strike = true;
        if let Some(at) = at {
            self.creature_sound(orvale_core::sound::Creature::Shear, at);
        }
        true
    }

    /// Adds the creatures to this frame's figures. Their models are meshed on first use.
    pub(super) fn draw_creatures(&mut self, frame: &mut crate::actor::Frame) {
        use orvale_core::creatures::look::LookKey;
        if self.creatures.is_empty()
            && self.creatures.arrow_count() == 0
            && self.character.fishing.line.is_none()
        {
            return;
        }
        let eye = self.camera_eye();
        let (fwd, _, _) = self.frame_view();
        // Every look, then the arrow last.
        let arrow_model = LookKey::all().len();
        let fishing = self.fishing_figures(arrow_model + 1, arrow_model + 2);
        if self.crowd.is_none() {
            let wait = self.capture.is_some();
            self.crowd = crate::crowd::collect(&mut self.crowd_job, wait, build_creature_crowd);
        }
        let Some(crowd) = self.crowd.as_ref() else {
            return;
        };
        let shown = self.creatures.shown();
        let mut figures: Vec<crate::crowd::Figure> = shown
            .iter()
            .map(|s| crate::crowd::Figure {
                model: s.look.index(),
                pose: s.pose,
                feet: Vec3::from(s.feet),
                flash: s.flash,
                radius: if s.look.kind.hostile() { 0.4 } else { 0.55 },
                shine: None,
            })
            .collect();
        figures.extend(
            self.creatures
                .arrows()
                .map(|(at, dir, size)| crate::crowd::Figure {
                    model: arrow_model,
                    pose: terrane_core::anim::Pose {
                        size,
                        ..orvale_core::creatures::humanoid::arrow_pose(dir)
                    },
                    feet: Vec3::from(at),
                    flash: 0.0,
                    radius: 0.0,
                    shine: None,
                }),
        );
        figures.extend(fishing);
        let collision = &self.collision;
        let drawn = crate::crowd::draw(frame, crowd, &figures, eye, fwd, |p| {
            collision.ground_under([p.x, p.y + 0.5, p.z])
        });
        self.crowd_drawn = drawn;
        // A skeleton's string and arrow, drawn as far as its bow is (the same stages as the player's), on its bow arm.
        let bow_stack = orvale_core::gameplay::inventory::Stack::Gear(
            orvale_core::gameplay::item::Gear::new(orvale_core::bow::OAK_BOW.key),
        );
        for s in &shown {
            let Some((pull, nocked)) = s.bow else {
                continue;
            };
            let feet = Vec3::from(s.feet);
            if feet.distance(eye) > 40.0 {
                continue;
            }
            if let Some(model) = crowd.model(s.look.index()) {
                // The player's own bow, string and nocked arrow, so a skeleton's draw reads exactly like the player's.
                let arm = model.joints(&s.pose, feet)[terrane_core::anim::ARM_L];
                let def = &orvale_core::bow::OAK_BOW;
                let m = crate::hud::model::draw_held_fist(
                    frame,
                    &bow_stack,
                    arm,
                    Vec3::from(orvale_core::creatures::humanoid::SKELETON_FIST),
                    model.unit(),
                    &terrane_core::moves::REST,
                );
                let full = ((pull - 1.0) / 0.2).clamp(0.0, 1.0);
                let pieces = orvale_core::item_forge::bow_string(
                    &def.look,
                    orvale_core::bow::FLINT_ARROW.head,
                    pull,
                    full,
                    nocked,
                );
                crate::hud::model::draw_nock(frame, m, false, &pieces);
            }
        }
    }

    /// The health bars and floating numbers over the creatures, for the HUD's egui pass.
    pub(super) fn creature_overlay(&self) -> (Vec<crate::crowd::Bar>, Vec<crate::crowd::Pop>) {
        use orvale_core::creatures::POPUP_TIME;
        if self.creatures.is_empty() || self.capture_clean() {
            return (Vec::new(), Vec::new());
        }
        let bars = self
            .creatures
            .shown()
            .into_iter()
            .filter_map(|s| {
                let (alpha, fill) = s.bar?;
                Some(crate::crowd::Bar {
                    id: s.id,
                    max: s.max,
                    hostile: matches!(
                        s.look.kind,
                        orvale_core::creatures::Kind::Zombie
                            | orvale_core::creatures::Kind::Skeleton
                    ),
                    icon: Some(orvale_core::stats::Stat::Health.icon()),
                    at: Vec3::from(s.feet) + Vec3::Y * (s.height + 0.3),
                    fill,
                    alpha,
                    name: s.look.kind.name().to_string(),
                    tag: s.level.map(orvale_core::creatures::level::tag),
                    value: format!("{}/{}", s.health.ceil() as i32, s.max as i32),
                })
            })
            .collect();
        let pops = self
            .creatures
            .popups
            .iter()
            .map(|p| crate::crowd::Pop {
                at: Vec3::from(p.at),
                text: if p.crit {
                    format!("{}!", p.amount.round() as i32)
                } else {
                    format!("{}", p.amount.round() as i32)
                },
                crit: p.crit,
                age: (p.age / POPUP_TIME).clamp(0.0, 1.0),
                icon: Some(orvale_core::glyphs::glyph("E007")),
            })
            .collect();
        (bars, pops)
    }
}

/// Seconds the screen-edge glow of a crit or a level up takes to fade.
pub(super) const EDGE_FLASH: f32 = 0.45;

/// The crit's edge glow, added as light: a warm orange-gold that stays warm over grass, sky or stone.
pub(super) const CRIT_GLOW: [u8; 3] = [0xFF, 0xA0, 0x3C];

/// `TERRANE_RAIN_COLUMNS=off` keeps the weather's sky, fog and wet ground but draws no falling rain or snow, so the
/// column pass can be benched on its own.
fn rain_columns_off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("TERRANE_RAIN_COLUMNS").as_deref() == Ok("off"))
}

/// Times the steps of one `update_player` and prints a line to stderr for any step over 30 ms, so a rare freeze
/// in the player span names its step (long-play audit 12 Dec: one 545 ms span). Costs one clock read a step.
struct SlowLap(std::time::Instant);

impl SlowLap {
    fn new() -> SlowLap {
        SlowLap(std::time::Instant::now())
    }

    fn mark(&mut self, step: &str) {
        let now = std::time::Instant::now();
        let ms = (now - self.0).as_secs_f32() * 1000.0;
        if ms > 30.0 {
            eprintln!("slow update_player step: {step} took {ms:.0} ms");
        }
        self.0 = now;
    }
}

// ---- Villagers: the spawn village's people (`orvale_core::villagers`), drawn by `crate::crowd` like the animals ----

/// How far round the plaza job blocks count for the village (blocks).
const SITE_RANGE: f32 = 56.0;

impl App {
    /// Tells the world, about ten times a second, who stands where, for the pressure plates (`Cmd::Steppers`): the
    /// player on the ground, every villager and every creature that is not dying, each with the cell its feet are in.
    pub(super) fn plates_frame(&mut self, dt: f32) {
        use orvale_core::plates::Who;
        thread_local! {
            static WAIT: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
        }
        let left = WAIT.with(|w| w.get()) - dt;
        if left > 0.0 {
            WAIT.with(|w| w.set(left));
            return;
        }
        WAIT.with(|w| w.set(0.1));
        let cell = |f: [f32; 3]| {
            [
                f[0].floor() as i32,
                (f[1] + 0.05).floor() as i32,
                f[2].floor() as i32,
            ]
        };
        let mut who = Vec::new();
        if !self.vitals.dead && self.player.body.on_ground && !self.player.flying() {
            who.push((cell(self.player.body.feet), Who::Player));
        }
        who.extend(
            self.villagers
                .list
                .iter()
                .map(|v| (cell(v.body.feet), Who::Villager)),
        );
        who.extend(self.creatures.iter().map(|c| {
            let kind = if c.kind.hostile() {
                Who::Hostile
            } else {
                Who::Gentle
            };
            (cell(c.body.feet), kind)
        }));
        let _ = self.to_world.send(crate::worker::Cmd::Steppers(who));
    }

    /// One frame of the villagers. Runs after the creatures, so the hostiles they fear are where they are now.
    pub(super) fn villagers_frame(&mut self, dt: f32) {
        if !creatures_enabled() || std::env::var("TERRANE_VILLAGERS").as_deref() == Ok("0") {
            if !self.villagers.is_empty() {
                self.villagers.clear();
            }
            return;
        }
        // The Garden has its own people at fixed posts; the home world fills its village from job blocks.
        let garden = self.travel_dimension() == Some(GARDEN_DIM);
        if self.villagers.seed != self.seed || garden == self.villagers.posts.is_empty() {
            if self.capture.is_none() {
                self.hud.talk = None;
            }
            self.bond_keeper.sync(&self.villagers);
            self.villagers = if garden {
                orvale_core::villagers::sim::Villagers::at_posts(
                    self.seed,
                    &orvale_core::villagers::garden::POSTS,
                )
            } else {
                orvale_core::villagers::sim::Villagers::new(self.seed)
            };
        }
        let plaza = if garden {
            GARDEN_GREEN
        } else {
            orvale_core::village::plaza_centre(&self.terrain.plan)
        };
        let frozen = self.game.menu_open() || self.capture.is_some() || self.title_showing();
        let threats = self
            .creatures
            .shown()
            .into_iter()
            .filter(|s| s.look.kind.hostile() && s.health > 0.0)
            .map(|s| s.feet)
            .collect();
        let senses = orvale_core::villagers::sim::Senses {
            player: self.player.body.feet,
            plaza,
            threats,
            daylight: self.sky.time.daylight(&self.sky.cal),
            social: !frozen && !self.vitals.dead && self.mode.mode().can_interact(),
            stations: orvale_core::villagers::sites::near(
                [plaza[0], self.player.body.feet[1], plaza[1]],
                SITE_RANGE,
            ),
            beds: orvale_core::villagers::sites::beds_near(
                [plaza[0], self.player.body.feet[1], plaza[1]],
                SITE_RANGE,
            ),
            expect_homes: !garden,
            crops: {
                // Capture aid (TERRANE_GROWER_RIPE=1): every crop counts as ripe, so a run shows the harvest at once.
                let all_ripe = std::env::var("TERRANE_GROWER_RIPE").as_deref() == Ok("1");
                orvale_core::villagers::sites::crops_near(
                    [plaza[0], self.player.body.feet[1], plaza[1]],
                    SITE_RANGE + 12.0,
                )
                .into_iter()
                .map(|(c, ripe)| (c, ripe || all_ripe))
                .collect()
            },
            gaps: orvale_core::villagers::sites::gaps_near(
                [plaza[0], self.player.body.feet[1], plaza[1]],
                SITE_RANGE + 12.0,
            ),
            barrels: orvale_core::villagers::sites::barrels_near(
                [plaza[0], self.player.body.feet[1], plaza[1]],
                SITE_RANGE + 12.0,
            ),
        };
        let senses = if garden {
            // No free job blocks or beds to look for: the Garden's folk keep to their posts and their own houses
            // (`garden::HOMES`). Crops, gaps and barrels stay, so a Grower works the rows by its house.
            orvale_core::villagers::sim::Senses {
                stations: Vec::new(),
                beds: Vec::new(),
                ..senses
            }
        } else {
            senses
        };
        // Capture aid (TERRANE_GROWER_RIPE=1): start work at once and keep a line of state for a script's log.
        if std::env::var("TERRANE_GROWER_RIPE").as_deref() == Ok("1") {
            self.villagers.no_homebody();
            *CROWD_REPORT.lock().unwrap() = self.villagers.grower_report(&senses);
        }
        let air = self.collision.unloaded_air;
        self.collision.unloaded_air = false;
        let events = {
            let mut w = MobWorld {
                collision: &mut self.collision,
                terrain: &self.terrain,
                opens_doors: true,
            };
            if !garden {
                let at = orvale_core::villagers::garden::ELDER.at;
                self.villagers
                    .ensure_elder(&mut w, [plaza[0] as i32 + at[0], plaza[1] as i32 + at[1]]);
            }
            self.villagers
                .update(&mut w, &senses, if frozen { 0.0 } else { dt })
        };
        self.collision.unloaded_air = air;
        let dir = orvale_core::save::store::world_dir(crate::seed::saves_dir(), self.seed);
        self.bond_keeper
            .frame(&mut self.villagers, self.seed, &dir, dt);
        // The Quests page reads the crop errands from the profile.
        if self.profile.villager_bonds != *self.bond_keeper.kept() {
            self.profile.villager_bonds = self.bond_keeper.kept().clone();
        }
        for e in events {
            match e {
                // The change of clothes: a puff in the new trade's colour (the debris burst, cloth-tinted).
                orvale_core::villagers::sim::Event::Puff { at, rgb } => {
                    self.character.break_burst(Vec3::from(at), rgb)
                }
                // The words show in the speech bubble (the sim sets it); the voice is a wordless hum in this villager's register.
                orvale_core::villagers::sim::Event::Murmur { id, at, line, .. } => {
                    use orvale_core::villagers::sim::Line;
                    let kind = match line {
                        Line::Greet => 0,
                        Line::Idle => 1,
                        Line::Fright => 2,
                    };
                    self.creature_sound(orvale_core::sound::Creature::villager_voice(kind, id), at);
                }
                orvale_core::villagers::sim::Event::Step { .. } => {}
                orvale_core::villagers::sim::Event::Work { at, job, .. } => {
                    use orvale_core::sound::Matter;
                    use orvale_core::villagers::jobs::Knock;
                    if let Some((_, what, knock)) = job.stroke() {
                        self.character.work_fx(Vec3::from(at), what);
                        let m = match knock {
                            Knock::Metal => Matter::Metal,
                            Knock::Wood => Matter::Wood,
                            Knock::Stone => Matter::Stone,
                            Knock::Cloth => Matter::Cloth,
                            Knock::Plant => Matter::Plant,
                            Knock::Water => Matter::Water,
                            Knock::Glass => Matter::Glass,
                        };
                        self.world_sound_at(orvale_core::sound::Sound::Hit(m), at);
                    }
                }
                orvale_core::villagers::sim::Event::Door { cell } => {
                    let _ = self.to_world.send(crate::worker::Cmd::SwingDoor(cell));
                }
                orvale_core::villagers::sim::Event::Reap { id, cell } => {
                    let _ = self.to_world.send(crate::worker::Cmd::Reap { id, cell });
                }
                orvale_core::villagers::sim::Event::Till { cell, .. } => {
                    let _ = self.to_world.send(crate::worker::Cmd::Till(cell));
                }
                orvale_core::villagers::sim::Event::Fertilize { cell, .. } => {
                    let _ = self.to_world.send(crate::worker::Cmd::Feed(cell));
                }
                // A Grower's harvest goes into the barrel it walked to (a barrel that is full keeps what fits).
                orvale_core::villagers::sim::Event::Deposit { id, cell } => {
                    use orvale_core::containers::{Container, Kind};
                    use terrane_core::player::Blocks;
                    let held = self.villagers.take_hand(id);
                    let here = self.collision.block(cell[0], cell[1], cell[2]);
                    if !held.is_empty() && Kind::of_block(here) == Some(Kind::Barrel) {
                        let barrel = self
                            .hud
                            .containers
                            .entry(cell)
                            .or_insert_with(|| Container::new(Kind::Barrel));
                        for (key, n) in held {
                            barrel.shift_in(key, n);
                        }
                        // It takes a few bone meal from the barrel for the crops still growing.
                        let mut want = orvale_core::villagers::sim::MEAL_CARRY;
                        for slot in barrel.slots.iter_mut() {
                            use orvale_core::gameplay::inventory::Stack;
                            if let Some(Stack::Material { key, count }) = slot {
                                if orvale_core::farming::is_bone_meal(key) && want > 0 {
                                    let take = (*count).min(want);
                                    *count -= take;
                                    want -= take;
                                    if *count == 0 {
                                        *slot = None;
                                    }
                                }
                            }
                        }
                        let got = orvale_core::villagers::sim::MEAL_CARRY - want;
                        self.villagers.give_meal(id, got);
                    }
                }
            }
        }
    }

    /// Adds the villagers to this frame's figures. Their 128 models are meshed on first use.
    pub(super) fn draw_villagers(&mut self, frame: &mut crate::actor::Frame) {
        // A capture's still scene (`villagers_row`, `villagers_acts`, `villagers_faces`): figures posed on the paving
        // ahead of the camera, as the creature presets do.
        let staged = self.staged_villagers();
        if self.villagers.is_empty() && staged.is_none() {
            return;
        }
        let keys = orvale_core::villagers::look::VillagerKey::all();
        let eye = self.camera_eye();
        let (fwd, _, _) = self.frame_view();
        // A villager whose quest is ready to hand in gets the shared outline and glint, in the marker's green.
        let ready: Vec<(u32, [u8; 3])> = self
            .villager_marks_all()
            .into_iter()
            .filter(|m| m.1.pulse)
            .map(|m| (m.0, m.1.rgb))
            .collect();
        if self.villager_crowd.is_none() {
            let wait = self.capture.is_some();
            self.villager_crowd =
                crate::crowd::collect(&mut self.villager_crowd_job, wait, build_villager_crowd);
        }
        let Some(crowd) = self.villager_crowd.as_ref() else {
            return;
        };
        let shown = staged.unwrap_or_else(|| self.villagers.shown());
        let figures: Vec<crate::crowd::Figure> = shown
            .into_iter()
            .filter_map(|s| {
                Some(crate::crowd::Figure {
                    model: keys.iter().position(|k| *k == s.key)?,
                    pose: s.pose,
                    feet: Vec3::from(s.feet),
                    flash: 0.0,
                    radius: 0.42,
                    shine: ready.iter().find(|r| r.0 == s.id).map(|r| r.1),
                })
            })
            .collect();
        let collision = &self.collision;
        crate::crowd::draw(frame, crowd, &figures, eye, fwd, |p| {
            collision.ground_under([p.x, p.y + 0.5, p.z])
        });
    }

    /// A capture's still scene (`villagers_row`, `_acts`, `_faces`, `_talk`): figures posed on the paving ahead.
    fn staged_villagers(&self) -> Option<Vec<orvale_core::villagers::sim::Shown>> {
        self.capture
            .as_ref()
            .filter(|c| !c.done)
            .map(|c| c.current().name.clone())
            .filter(|n| n.starts_with("villagers_"))
            .map(|n| {
                let which = n
                    .trim_start_matches("villagers_")
                    .split('+')
                    .next()
                    .unwrap_or("row")
                    .to_string();
                // Six blocks ahead of the camera on the ground there, facing it (the presets look along +z from
                // z -16, so the row stands at z -10 as before; a snap view puts it wherever the camera is).
                let eye = self.camera_eye();
                let yaw = self.player.yaw;
                let at = [eye.x + 6.0 * yaw.cos(), eye.z + 6.0 * yaw.sin()];
                let ground = self
                    .collision
                    .ground_under([at[0], eye.y + 2.0, at[1]])
                    .unwrap_or(self.player.body.feet[1]);
                orvale_core::villagers::sim::staged(
                    &which,
                    [at[0], ground, at[1]],
                    yaw + std::f32::consts::PI,
                    2.0,
                )
            })
    }

    /// Right-click on a villager in reach: they turn and answer, one topic after another.
    pub(super) fn crowd_talk(&mut self) -> bool {
        if !self.input.grabbed || self.game.menu_open() || !self.mode.mode().can_interact() {
            return false;
        }
        let (eye, dir) = self.aim();
        let Some((id, _)) = self.villagers.aimed(eye, dir, 4.5) else {
            return false;
        };
        self.open_talk(id)
    }

    /// Villager `id` turns to the player and the talk box opens.
    fn open_talk(&mut self, id: u32) -> bool {
        if !self.villagers.listen(id, self.player.body.feet) {
            return false;
        }
        if let Some(v) = self.villagers.list.iter().find(|v| v.id == id) {
            let at = v.body.feet;
            self.creature_sound(orvale_core::sound::Creature::villager_voice(3, id), at);
        }
        // Capture aid: headless walks are too slow to reach a claim, so TERRANE_TRADE_HIRE=1 hires the one spoken to.
        if std::env::var("TERRANE_TRADE_HIRE").as_deref() == Ok("1") {
            self.villagers
                .hire(id, orvale_core::villagers::jobs::Job::Smelter);
        }
        // The talk box opens: their greeting and three choices (1 to 3).
        let Some(v) = self.villagers.list.iter().find(|v| v.id == id) else {
            return false;
        };
        let role = v
            .post
            .and_then(|p| self.villagers.posts.get(p))
            .map(|p| p.role);
        let elder = v.elder;
        let role = if elder {
            Some(orvale_core::villagers::garden::Role::Elder)
        } else {
            role
        };
        if elder {
            self.profile.guide |= orvale_core::hub::first_hour::MET_ELDER;
        }
        let Some(v) = self.villagers.list.iter().find(|v| v.id == id) else {
            return false;
        };
        let (name, job) = (v.name.clone(), v.key.job);
        let facts = self.talk_facts(id);
        let story = v.story;
        let face = v.key.face;
        let mut talk = orvale_core::villagers::dialogue::Talk::open(id, &name, job, role, facts)
            .with_face(face);
        talk.set_story(story, facts);
        self.hud.talk = Some(talk);
        true
    }

    /// Hands over each finished guide step's gift and says what the next one asks, with the player's own keys.
    fn guide_frame(&mut self) {
        use orvale_core::hub::first_hour::{self, STEPS};
        if self.capture.is_some() || self.title_showing() {
            return;
        }
        // The first notice of a session is said even with nothing new done.
        if !first_hour::claim_gifts(&mut self.profile) && self.guide_said {
            return;
        }
        self.guide_said = true;
        let Some(i) = first_hour::current(&self.profile) else {
            return;
        };
        let key = |a: crate::keys::Action| {
            self.input
                .map
                .bind(a)
                .map_or_else(|| "no key".to_string(), |b| b.label())
        };
        let text = STEPS[i]
            .hint
            .replace("{talk}", &key(crate::keys::Action::Place))
            .replace("{pack}", &key(crate::keys::Action::Pack))
            .replace("{book}", &key(crate::keys::Action::Hub))
            .replace("{wheel}", &key(crate::keys::Action::Gateway));
        self.notify(
            orvale_core::notice::Kind::Guide,
            &format!("{}/{}  {text}", i + 1, STEPS.len()),
            None,
        );
    }

    /// The elder's practice zombie: level 1, a few blocks ahead of the player.
    fn practice_zombie(&mut self) {
        let f = self.player.forward();
        let flat = Vec3::new(f.x, 0.0, f.z).normalize_or(Vec3::X);
        let at = self.camera_eye() + flat * 5.0;
        let feet = floor_of(&self.collision, at);
        if self.creatures.summon_practice(feet.to_array()).is_none() {
            self.notify(
                orvale_core::notice::Kind::CantDo,
                "Too many creatures about. Ask again in a moment.",
                None,
            );
        }
    }

    /// What a conversation with villager `id` needs to know: its quest state, the bag's count of its crop, whether
    /// it trades, the time of day.
    fn talk_facts(&self, id: u32) -> orvale_core::villagers::dialogue::Facts {
        use orvale_core::villagers::garden::Role;
        let v = self.villagers.list.iter().find(|v| v.id == id);
        let crop = v
            .and_then(|v| v.post)
            .and_then(|p| self.villagers.posts.get(p))
            .and_then(|p| match p.role {
                Role::Quest(q) => Some(q.crop),
                _ => None,
            });
        orvale_core::villagers::dialogue::Facts {
            taken: v.is_some_and(|v| v.quest_taken),
            done: v.map_or(0, |v| v.quests_done),
            have: crop.map_or(0, |c| self.profile.inventory.count(c)),
            sells: self
                .villagers
                .trade_view(id, &self.profile.inventory)
                .is_some(),
            night: self.sky.time.daylight(&self.sky.cal) < orvale_core::villagers::sim::DUSK,
            sky: orvale_core::villagers::talk::Sky {
                night: self.sky.time.daylight(&self.sky.cal) < orvale_core::villagers::sim::DUSK,
                hour: self.sky.time.hour() as f32,
                season: self.sky.time.season(&self.sky.cal) as u8,
                rain: self.weather.rain() > 0.25,
                snow: self.weather.snow() > 0.25,
            },
            points: v.map_or(0, |v| v.quests_done * 3 + v.trades_done),
            chapter: orvale_core::hub::quests::garden_progress(&self.profile),
            step: orvale_core::hub::first_hour::current(&self.profile),
            skipped: self.profile.guide & orvale_core::hub::first_hour::SKIPPED != 0,
        }
    }

    /// While the talk box is open: type the words, keep the villager facing us, end it when we walk off.
    pub(super) fn talk_frame(&mut self, dt: f32) {
        let Some(id) = self.hud.talk.as_ref().map(|t| t.id) else {
            return;
        };
        // A capture's staged box (`hud_talk_box_*`) has no villager beside it: leave it as posed.
        if self.capture.is_some() {
            return;
        }
        let me = self.player.body.feet;
        let near = self
            .villagers
            .list
            .iter()
            .find(|v| v.id == id)
            .is_some_and(|v| {
                let (dx, dz) = (v.body.feet[0] - me[0], v.body.feet[2] - me[2]);
                (dx * dx + dz * dz).sqrt() <= orvale_core::villagers::dialogue::LEAVE_RANGE
            });
        if !near || self.game.menu_open() || self.hud.pack_open || self.vitals.dead {
            self.hud.talk = None;
            return;
        }
        let facts = self.talk_facts(id);
        let t = self.hud.talk.as_mut().unwrap();
        t.refresh(facts);
        // A murmur in the speaker's own voice as each page begins.
        if t.take_blip() {
            if let Some(v) = self.villagers.list.iter().find(|v| v.id == id) {
                let at = v.body.feet;
                self.creature_sound(orvale_core::sound::Creature::villager_voice(1, id), at);
            }
        }
        let t = self.hud.talk.as_mut().unwrap();
        if !t.tick(dt) {
            self.hud.talk = None;
            return;
        }
        self.villagers.hold_talk(id);
    }

    /// A key while the talk box is open: 1 to 3 pick a choice, Shift skips the words, Esc ends the talk. True when
    /// the key was the talk's (it does nothing else then).
    pub(super) fn talk_key(&mut self, code: winit::keyboard::KeyCode) -> bool {
        use winit::keyboard::KeyCode as K;
        let Some(id) = self.hud.talk.as_ref().map(|t| t.id) else {
            return false;
        };
        match code {
            K::ShiftLeft | K::ShiftRight => {
                if !self.hud.talk.as_mut().unwrap().skip() {
                    self.hud.talk = None;
                }
                true
            }
            K::Escape => {
                self.hud.talk = None;
                true
            }
            K::Digit1 | K::Digit2 | K::Digit3 | K::Numpad1 | K::Numpad2 | K::Numpad3 => {
                let i = match code {
                    K::Digit1 | K::Numpad1 => 0,
                    K::Digit2 | K::Numpad2 => 1,
                    _ => 2,
                };
                let facts = self.talk_facts(id);
                let Some(out) = self.hud.talk.as_mut().unwrap().choose(i, facts) else {
                    return true;
                };
                self.talk_outcome(id, out);
                true
            }
            _ => false,
        }
    }

    /// Carries out a choice: a hand-in takes the crops and pays the Marks, a taken quest is remembered, the shop opens.
    fn talk_outcome(&mut self, id: u32, out: orvale_core::villagers::dialogue::Outcome) {
        if let Some((key, n)) = out.take {
            if self.profile.inventory.take_material(key, n).is_err() {
                return;
            }
            self.hud.cues.push(orvale_core::sound::Event::ItemPickup);
        }
        if let Some((key, n)) = out.pay {
            if self.profile.inventory.add_material(key, n).is_err() {
                self.hud.cues.push(orvale_core::sound::Event::CommandError);
            }
        }
        if let Some(taken) = out.quest {
            let (done, story) = self
                .villagers
                .list
                .iter()
                .find(|v| v.id == id)
                .map_or((0, 0), |v| (v.quests_done, v.story));
            let done = if taken { done } else { done + 1 };
            self.villagers.set_progress(id, taken, done, story);
        }
        if let Some(t) = &self.hud.talk {
            if t.role == Some(orvale_core::villagers::garden::Role::Story) {
                let (taken, done) = self
                    .villagers
                    .list
                    .iter()
                    .find(|v| v.id == id)
                    .map_or((false, 0), |v| (v.quest_taken, v.quests_done));
                self.villagers.set_progress(id, taken, done, t.story_at());
            }
        }
        if let Some(skip) = out.skip_guide {
            use orvale_core::hub::first_hour::SKIPPED;
            if skip {
                self.profile.guide |= SKIPPED;
            } else {
                self.profile.guide &= !SKIPPED;
            }
        }
        if out.zombie {
            self.practice_zombie();
        }
        if out.shop {
            if let Some(view) = self.villagers.trade_view(id, &self.profile.inventory) {
                self.hud.talk = None;
                if let Some(grab) = self.hud.open_trade(view) {
                    self.game.book_reset();
                    self.grab(!grab);
                }
            }
        }
    }

    /// While a trade is open: run the asked trade, refresh the view, keep the villager facing us, close when out of range.
    fn trade_frame(&mut self) {
        let Some(id) = self.hud.trade.as_ref().map(|t| t.id) else {
            return;
        };
        let me = self.player.body.feet;
        let near = self
            .villagers
            .list
            .iter()
            .find(|v| v.id == id)
            .map_or(false, |v| {
                let d = [
                    v.body.feet[0] - me[0],
                    v.body.feet[1] - me[1],
                    v.body.feet[2] - me[2],
                ];
                d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < 36.0
            });
        if !self.hud.pack_open || !self.hud.station_shown || !near {
            self.hud.trade = None;
            return;
        }
        if let Some((i, all)) = self.hud.trade_request.take() {
            let mut done = 0u32;
            let last = loop {
                let r = self.trade_once(id, i);
                if r.is_err() {
                    break r;
                }
                done += 1;
                if !all || done >= 64 {
                    break r;
                }
            };
            // Trading all ends on a refusal; that is only an error when nothing went through.
            let outcome = if done > 0 { Ok(()) } else { last };
            match outcome {
                Ok(()) => {
                    let note = if done > 1 {
                        format!("Traded ×{done}")
                    } else {
                        "Traded".to_string()
                    };
                    self.hud.trade_note = Some((note, true, 0.0));
                    self.hud.trade_flash = 0.0;
                    self.hud.cues.push(orvale_core::sound::Event::ItemPickup);
                }
                Err(r) => {
                    self.hud.trade_note = Some((r.line().to_string(), false, 0.0));
                    self.hud.cues.push(orvale_core::sound::Event::CommandError);
                }
            }
        }
        self.hud.trade = self.villagers.trade_view(id, &self.profile.inventory);
        self.villagers.hold_talk(id);
    }

    /// The crowd's state for a script's log (empty unless the capture aid is on).
    pub(super) fn crowd_report(&self) -> String {
        CROWD_REPORT.lock().unwrap().clone()
    }

    /// How many of `item` the world's barrels hold in all (a script check).
    pub(super) fn barrel_total(&self, item: &str) -> u32 {
        self.hud
            .containers
            .values()
            .filter(|c| c.kind == orvale_core::containers::Kind::Barrel)
            .map(|c| barrel_count(c, item))
            .sum()
    }

    /// One trade of offer `i` with villager `id`. A Grower's crops and seeds move through its barrel: it sells only what
    /// the barrel holds, and what the player sells it goes in.
    fn trade_once(
        &mut self,
        id: u32,
        i: usize,
    ) -> Result<(), orvale_core::villagers::trade::Refused> {
        use orvale_core::containers::{Container, Kind};
        use orvale_core::villagers::trade::{self, Refused};
        let job = self.villagers.job_of(id);
        let stall = self.villagers.is_stall(id);
        let offer = job.and_then(|j| trade::offers_for(j, stall).get(i).copied());
        let (Some(job), Some(o)) = (job, offer) else {
            return self.villagers.trade(id, i, &mut self.profile.inventory);
        };
        let (sells, takes) = (
            trade::barrel_backed(job, o.get.0),
            trade::barrel_backed(job, o.give.0),
        );
        // The Garden's stock is endless: no barrel stands behind its Growers' stalls.
        let (sells, takes) = if self.travel_dimension() == Some(GARDEN_DIM) {
            (false, false)
        } else {
            (sells, takes)
        };
        let barrel = if sells || takes {
            let plaza = orvale_core::village::plaza_centre(&self.terrain.plan);
            let near = orvale_core::villagers::sites::barrels_near(
                [plaza[0], self.player.body.feet[1], plaza[1]],
                SITE_RANGE + 12.0,
            );
            self.villagers.grower_barrel(id, &near)
        } else {
            None
        };
        if sells {
            let held = barrel
                .and_then(|b| self.hud.containers.get(&b))
                .map_or(0, |c| barrel_count(c, o.get.0));
            if held < o.get.1 {
                return Err(Refused::BarrelEmpty);
            }
        }
        self.villagers.trade(id, i, &mut self.profile.inventory)?;
        let (key, n) = o.get;
        if trade::counts_for_collection(key) {
            let now = crate::app::clock_at(self.started, self.sim_clock);
            for tier in self.profile.collections.record(key, n) {
                super::notify::tier_up_effects(
                    &mut self.profile.collections,
                    &mut *self.game,
                    key,
                    tier,
                    now,
                    self.capture.is_none(),
                );
            }
        }
        if let Some(b) = barrel {
            if sells {
                if let Some(c) = self.hud.containers.get_mut(&b) {
                    barrel_take(c, o.get.0, o.get.1);
                }
            }
            if takes {
                if let Some(key) = orvale_core::crops::Crop::ALL
                    .iter()
                    .flat_map(|c| [c.item(), c.seeds()])
                    .find(|k| *k == o.give.0)
                {
                    self.hud
                        .containers
                        .entry(b)
                        .or_insert_with(|| Container::new(Kind::Barrel))
                        .shift_in(key, o.give.1);
                }
            }
        }
        Ok(())
    }

    /// For scripts: how many steps of the guide are done.
    pub(super) fn guide_done(&self) -> usize {
        orvale_core::hub::first_hour::done_count(&self.profile)
    }

    /// For scripts: a hit far over the health bar. True when it killed.
    pub(super) fn script_die(&mut self) -> bool {
        let max = orvale_core::stats::totals(&self.profile).get(orvale_core::stats::Stat::Health);
        self.hurt(1.0e9, 0.0, max as f32);
        self.vitals.dead
    }

    /// For scripts: one of `key`'s recipe from the bag, counted as the pack's crafting counts it.
    pub(super) fn script_craft(&mut self, key: &str) -> bool {
        use orvale_core::gameplay::{hearth::Find, recipe};
        let Some(r) = recipe::by_key(key) else {
            return false;
        };
        if recipe::craft(&r, &mut self.profile.inventory).is_err() {
            return false;
        }
        recipe::sync_unlocks(&mut self.profile, &[]);
        self.profile.hearth.record(Find::Craft, r.key);
        true
    }

    /// For scripts: one purchase with Hearth Marks from the nearest villager who will sell, through the trade itself.
    pub(super) fn script_trade_buy(&mut self) -> bool {
        use orvale_core::villagers::trade;
        let me = self.player.body.feet;
        let mut ids: Vec<(f32, u32)> = self
            .villagers
            .list
            .iter()
            .map(|v| {
                let (dx, dz) = (v.body.feet[0] - me[0], v.body.feet[2] - me[2]);
                (dx * dx + dz * dz, v.id)
            })
            .collect();
        ids.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, id) in ids {
            let Some(job) = self.villagers.job_of(id) else {
                continue;
            };
            let offers = trade::offers_for(job, self.villagers.is_stall(id));
            for (i, o) in offers.iter().enumerate() {
                if o.give.0 == "orvale:hearth_mark" && self.trade_once(id, i).is_ok() {
                    return true;
                }
            }
        }
        false
    }

    /// For scripts: one blow on the nearest creature called `name`.
    pub(super) fn script_strike(&mut self, name: &str) -> Option<f32> {
        let me = self.player.body.feet;
        let near = self
            .creatures
            .iter()
            .filter(|c| c.alive() && c.kind.def().name.eq_ignore_ascii_case(name))
            .min_by(|a, b| {
                let d = |f: [f32; 3]| (f[0] - me[0]).powi(2) + (f[2] - me[2]).powi(2);
                d(a.body.feet).total_cmp(&d(b.body.feet))
            })
            .map(|c| c.id);
        let id = near?;
        self.strike_one(id, me);
        Some(self.creatures.get(id).map_or(0.0, |c| c.health))
    }

    /// For scripts: the villager called `name` takes the player's errand (the quest and its crop highlight turn on).
    pub(super) fn script_quest_take(&mut self, name: &str) -> bool {
        let Some((id, done, story)) = self
            .villagers
            .list
            .iter()
            .find(|v| v.name.eq_ignore_ascii_case(name))
            .map(|v| (v.id, v.quests_done, v.story))
        else {
            return false;
        };
        self.villagers.set_progress(id, true, done, story);
        true
    }

    /// For scripts: stand by the nearest villager of trade or name `role` and speak to them, whatever the aim meets.
    pub(super) fn script_talk(&mut self, role: &str) -> bool {
        if !self.face_crowd(2.6, role) {
            return false;
        }
        let me = self.player.body.feet;
        let far = |f: [f32; 3]| (f[0] - me[0]).powi(2) + (f[2] - me[2]).powi(2);
        let near = self
            .villagers
            .list
            .iter()
            .filter(|v| {
                v.key.job.name().eq_ignore_ascii_case(role) || v.name.eq_ignore_ascii_case(role)
            })
            .min_by(|a, b| far(a.body.feet).total_cmp(&far(b.body.feet)))
            .map(|v| v.id);
        near.is_some_and(|id| self.open_talk(id))
    }

    /// For scripts: stand `dist` blocks from the nearest villager of trade `role` or called `role` by first name ("any" for all), looking at its chest; "job" picks any villager with a trade.
    pub(super) fn face_crowd(&mut self, dist: f32, role: &str) -> bool {
        let me = self.player.body.feet;
        let Some(v) = self
            .villagers
            .shown()
            .into_iter()
            .filter(|v| {
                role == "any"
                    || (role == "job" && v.job != orvale_core::villagers::jobs::Job::Wanderer)
                    || v.job.name().eq_ignore_ascii_case(role)
                    || v.name.eq_ignore_ascii_case(role)
            })
            .min_by(|a, b| {
                let d = |f: [f32; 3]| (f[0] - me[0]).powi(2) + (f[2] - me[2]).powi(2);
                d(a.feet).total_cmp(&d(b.feet))
            })
        else {
            return false;
        };
        // Stand on open ground in front of the villager's face: try the facing direction first, then swing round
        // (nearest the player's side first), and shorten the distance, until two free cells of head room and solid
        // ground are found and the line to the chest is clear (no maple crown, wall or roof in between).
        let face = v.pose.facing;
        let chest = [v.feet[0], v.feet[1] + 1.1, v.feet[2]];
        let mut spots: Vec<f32> = vec![face];
        for k in 1..=12 {
            let o = k as f32 * std::f32::consts::PI / 12.0;
            spots.push(face + o);
            spots.push(face - o);
        }
        let free = |c: &Self, x: f32, y: i32, z: f32| {
            // The whole width of the body, so nobody is stood half inside a trunk beside the spot.
            [(-0.3, -0.3), (-0.3, 0.3), (0.3, -0.3), (0.3, 0.3)]
                .iter()
                .all(|(dx, dz)| {
                    let (x, z) = ((x + dx).floor() as i32, (z + dz).floor() as i32);
                    !c.collision.solid_at(x, y, z)
                })
        };
        let mut found = None;
        'search: for d in [dist, dist * 0.8, dist * 0.6, dist * 1.3] {
            for &a in &spots {
                let (x, z) = (v.feet[0] + a.cos() * d, v.feet[2] + a.sin() * d);
                let base = v.feet[1].floor() as i32;
                for y in (base - 2..=base + 2).rev() {
                    if self
                        .collision
                        .solid_at(x.floor() as i32, y - 1, z.floor() as i32)
                        && free(self, x, y, z)
                        && free(self, x, y + 1, z)
                        && free(self, x, y + 2, z)
                    {
                        let eye = [x, y as f32 + 1.62, z];
                        let clear = (1..8).all(|i| {
                            let t = i as f32 / 8.0;
                            let p = [
                                eye[0] + (chest[0] - eye[0]) * t,
                                eye[1] + (chest[1] - eye[1]) * t,
                                eye[2] + (chest[2] - eye[2]) * t,
                            ];
                            !self.collision.solid_at(
                                p[0].floor() as i32,
                                p[1].floor() as i32,
                                p[2].floor() as i32,
                            )
                        });
                        if clear {
                            found = Some([x, y as f32, z]);
                            break 'search;
                        }
                    }
                    if y == base - 2 {
                        break;
                    }
                }
            }
        }
        let Some(at) = found else {
            return false;
        };
        let (dx, dz) = (at[0] - v.feet[0], at[2] - v.feet[2]);
        let l = (dx * dx + dz * dz).sqrt().max(0.01);
        self.spawn_settle = false;
        self.player.body.feet = at;
        self.player.body.vel = [0.0; 3];
        self.player.yaw = (-dz).atan2(-dx);
        self.player.pitch = (-0.6f32).atan2(l);
        self.player.pos = Vec3::from_array(self.player.body.eye());
        true
    }

    /// Name plates for villagers within about 7 blocks, plus whatever they are saying.
    pub(super) fn villager_plates(&self) -> Vec<crate::crowd::Bubble> {
        const NEAR: f32 = 7.0;
        let staged = self.staged_villagers();
        if self.capture.is_some() && staged.is_none() {
            return Vec::new();
        }
        // No world plates over an open Pack (the trade menu names its own villager).
        if self.hud.pack_open {
            return Vec::new();
        }
        let me = if staged.is_some() {
            self.camera_eye()
        } else {
            Vec3::from(self.player.body.feet)
        };
        let eye = self.camera_eye();
        // A plate shows only when nothing opaque stands between the eye and the head (a quarter-block march).
        let seen = |head: Vec3| {
            let d = head - eye;
            let n = (d.length() / 0.25).ceil().max(1.0) as i32;
            (1..n).all(|i| {
                let q = eye + d * (i as f32 / n as f32);
                !self.collision.occludes_at(
                    q.x.floor() as i32,
                    q.y.floor() as i32,
                    q.z.floor() as i32,
                )
            })
        };
        let near = if staged.is_some() { 12.0 } else { NEAR };
        let marks = self.villager_marks();
        staged
            .unwrap_or_else(|| self.villagers.shown())
            .into_iter()
            .filter(|v| !v.name.is_empty())
            .filter_map(|v| {
                let feet = Vec3::from(v.feet);
                let d = feet.distance(me);
                let far = if v.speech.is_some() { near * 1.6 } else { near };
                let mark = marks.iter().find(|m| m.0 == v.id).map(|m| m.1);
                // A quest marker carries further than a name plate.
                if d > far.max(if mark.is_some() { MARK_FAR } else { 0.0 })
                    || !seen(feet + Vec3::Y * 1.9)
                {
                    return None;
                }
                let plate = (1.0 - (d - far * 0.85).max(0.0) / (far * 0.15)).clamp(0.0, 1.0);
                Some(crate::crowd::Bubble {
                    at: feet + Vec3::Y * 2.4,
                    name: if d > far { String::new() } else { v.name },
                    role: if d > far {
                        String::new()
                    } else if self.villagers.is_stall(v.id) {
                        // The same words as his talk box and trade header.
                        "Market stall".to_string()
                    } else {
                        v.job.name().to_string()
                    },
                    speech: if d > far { None } else { v.speech },
                    alpha: if d > far { 0.0 } else { plate },
                    mark,
                    mark_alpha: (1.0 - (d - MARK_FAR * 0.8).max(0.0) / (MARK_FAR * 0.2))
                        .clamp(0.0, 1.0),
                })
            })
            .collect()
    }

    /// Who has work for the player, by villager id: the Quests glyph in gold when a quest can be taken (or a story is
    /// there to hear), a check on a pulsing ring in green when the bag holds enough to hand in. Also keeps the world's
    /// highlight on the ripe crops of every quest taken, in that quest's colour.
    fn villager_marks(&self) -> Vec<(u32, crate::crowd::Mark)> {
        // No badges over an open talk box or Pack (they name their own villager).
        if self.hud.talk.is_some() || self.hud.pack_open {
            return Vec::new();
        }
        self.villager_marks_all()
    }

    /// Every villager's badge, whatever is open. The ready glow uses it: it stays on while you talk to her.
    fn villager_marks_all(&self) -> Vec<(u32, crate::crowd::Mark)> {
        use orvale_core::villagers::garden::Role;
        let Some(quests) = orvale_core::glyphs::tile_code("quests") else {
            return Vec::new();
        };
        let quest_glyph = &orvale_core::glyphs::glyph(quests)[..];
        let gold = orvale_core::chat_palette::Chat::Gold.rgb();
        let mark = |glyph, rgb, pulse| crate::crowd::Mark { glyph, rgb, pulse };
        // The capture's staged row: work on offer, a hand-in ready, a story to hear.
        if self.staged_villagers().is_some() {
            return vec![
                (1, mark(quest_glyph, gold, false)),
                (2, mark(&READY_GLYPH, [0x86, 0xC8, 0x7E], true)),
                (
                    3,
                    mark(
                        quest_glyph,
                        orvale_core::chat_palette::Chat::LightPurple.rgb(),
                        false,
                    ),
                ),
            ];
        }
        let mut out = Vec::new();
        // The elder wears the quest mark until the player has met them.
        if orvale_core::hub::first_hour::current(&self.profile) == Some(0) {
            if let Some(v) = self.villagers.list.iter().find(|v| v.elder) {
                out.push((v.id, mark(quest_glyph, gold, false)));
            }
        }
        for v in &self.villagers.list {
            let Some(post) = v.post.and_then(|p| self.villagers.posts.get(p)) else {
                continue;
            };
            match post.role {
                Role::Quest(q) if v.quest_taken => {
                    if self.profile.inventory.count(q.crop) >= q.count {
                        out.push((
                            v.id,
                            crate::crowd::Mark {
                                glyph: &READY_GLYPH,
                                rgb: [0x86, 0xC8, 0x7E],
                                pulse: true,
                            },
                        ));
                    }
                }
                Role::Quest(_) => out.push((
                    v.id,
                    crate::crowd::Mark {
                        glyph: quest_glyph,
                        rgb: gold,
                        pulse: false,
                    },
                )),
                Role::Story if v.story < orvale_core::villagers::garden::STORY.len() => out.push((
                    v.id,
                    crate::crowd::Mark {
                        glyph: quest_glyph,
                        rgb: orvale_core::chat_palette::Chat::LightPurple.rgb(),
                        pulse: false,
                    },
                )),
                _ => {}
            }
        }
        out
    }

    /// Keeps the highlight on the crops of taken quests current (once a frame; the renderer is told only on a change, or
    /// when something else (a capture preset, a command) has replaced the list since).
    pub(super) fn sync_quest_highlights(&self) {
        static MINE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);
        let changed = orvale_core::highlight::set_quest(self.villagers.quest_highlights());
        let replaced = crate::highlight::epoch() != MINE.load(std::sync::atomic::Ordering::Relaxed);
        if changed || (replaced && orvale_core::highlight::has_quest()) {
            let list = orvale_core::highlight::props(&orvale_core::highlight::combined());
            eprintln!(
                "quest highlight: {} props lit (model variants, not plants)",
                list.len()
            );
            crate::highlight::set(list);
            MINE.store(
                crate::highlight::epoch(),
                std::sync::atomic::Ordering::Relaxed,
            );
        }
    }
}

/// How far a quest marker shows, in blocks.
const MARK_FAR: f32 = 26.0;

/// The check drawn over a villager whose quest is ready to hand in.
const READY_GLYPH: [&str; 8] = [
    "........X",
    ".......XX",
    "......XXX",
    "X....XXX.",
    "XX..XXX..",
    ".XXXXXX..",
    "..XXXX...",
    "...XX....",
];

/// The Growers' state line, kept while the capture aid is on (`App::crowd_report`).
static CROWD_REPORT: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// How many of `key` a container holds.
pub(super) fn barrel_count(c: &orvale_core::containers::Container, key: &str) -> u32 {
    use orvale_core::gameplay::inventory::Stack;
    c.slots
        .iter()
        .flatten()
        .map(|s| match s {
            Stack::Material { key: k, count } if *k == key => *count,
            _ => 0,
        })
        .sum()
}

/// Takes up to `n` of `key` out of a container; returns how many came out.
pub(super) fn barrel_take(c: &mut orvale_core::containers::Container, key: &str, n: u32) -> u32 {
    use orvale_core::gameplay::inventory::Stack;
    let mut want = n;
    for slot in c.slots.iter_mut() {
        if let Some(Stack::Material { key: k, count }) = slot {
            if *k == key && want > 0 {
                let t = (*count).min(want);
                *count -= t;
                want -= t;
                if *count == 0 {
                    *slot = None;
                }
            }
        }
    }
    n - want
}

/// `TERRANE_PRELOAD=0` turns off the scene's spawn preload, for A/B runs.
fn preload_on() -> bool {
    std::env::var("TERRANE_PRELOAD").as_deref() != Ok("0")
}

/// `TERRANE_POOL_DUMP=1` turns on the periodic coarse-chunk dump (see `dump_uncovered`).
fn pool_dump_on() -> bool {
    crate::pool::pool_dump_on()
}

/// The Play-to-playable marks of the launch timeline, written as `startup` lines once each: `play_frame` (the first
/// frame with the menus closed after Play), `play_near` (the chunks around the player have loaded, the splash's own
/// measure) and `play_quiet` (the chunk count has not moved for 60 frames after that). Read them next to `play`, which
/// is the click. Nothing is marked before Play.
fn play_marks(
    held: &mut (usize, u32),
    menu_open: bool,
    chunks: usize,
    near: usize,
    mut note: impl FnMut(&str),
) {
    use crate::startup::{mark, reached};
    if reached(&["play"]) == 0 || menu_open {
        return;
    }
    if reached(&["play_frame"]) == 0 {
        mark("play_frame");
        note(&crate::startup::line());
    }
    let need = (super::splash::NEAR_TARGET as f32 * 0.9).ceil() as usize;
    if reached(&["play_near"]) == 0 {
        if near >= need {
            mark("play_near");
            note(&crate::startup::line());
        }
        return;
    }
    if reached(&["play_quiet"]) == 0 {
        if chunks == held.0 {
            held.1 += 1;
        } else {
            *held = (chunks, 0);
        }
        if held.1 >= 60 {
            mark("play_quiet");
            note(&crate::startup::line());
        }
    }
}

/// The creatures' crowd: every creature look, then the arrow, the bobber and the fishing line.
pub(super) fn build_creature_crowd() -> crate::crowd::Crowd {
    use orvale_core::creatures::{humanoid, look};
    let mut rigs: Vec<_> = look::LookKey::all().into_iter().map(look::rig).collect();
    rigs.push(humanoid::arrow());
    rigs.push(humanoid::bobber());
    rigs.push(humanoid::line_segment());
    crate::crowd::Crowd::new(&rigs, &look::glow())
}

/// The villagers' crowd: every villager look, in `VillagerKey::all` order.
pub(super) fn build_villager_crowd() -> crate::crowd::Crowd {
    use orvale_core::villagers::look;
    let rigs: Vec<_> = look::VillagerKey::all()
        .iter()
        .map(|&k| look::rig(k))
        .collect();
    crate::crowd::Crowd::new(&rigs, &[])
}
