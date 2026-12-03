//! One frame of the app: the capture script's pose, the pause menu, the player, the world's finished
//! chunks, the camera and sun matrices, the draw, and the capture save and title bar.
use super::App;
use crate::capture::Shot;
use crate::cull;
use crate::menu;
use crate::render::shadow::{shadow_matrix, SUN};
use crate::render::Globals;
use crate::worker::{Cmd, Msg};
use glam::{Mat4, Vec3};
use std::time::Instant;
use terrane_ui::glass::Panel;

/// The wave clock during capture: fixed, so the water looks the same on every run.
const CAPTURE_WAVE_TIME: f32 = 12.0;
/// The near clip plane, in blocks. Smaller than the body's half width (0.3), so an eye pressed against a wall does
/// not see into the block in front of it.
const NEAR: f32 = 0.1;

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
    pub(super) fn frame(&mut self) {
        self.capture_pose();
        self.menu_frame();
        self.hud_frame();
        let now = Instant::now();
        // A smoothed step, so each frame moves the camera the same distance (see pacing.rs).
        let dt = self.pacer.step((now - self.last).as_secs_f32());
        self.last = now;
        self.update_player(dt);
        {
            let now = self.started.elapsed().as_secs_f32();
            let feet = Vec3::from_array(self.player.body.feet);
            self.hud.pick_up(&mut self.profile, feet, now);
        }
        self.update_aim();
        let (fwd, right, up) = self.player.view_basis();
        self.build_character_frame();
        let clock = self.wave_clock();
        let Some(gpu) = self.gpu.as_mut() else { return };
        gpu.clock = clock;
        // Take finished chunks from the world thread, a limited number per frame so frames stay even.
        for _ in 0..48 {
            match self.from_world.try_recv() {
                Ok(Msg::Mesh(p, verts, ranges, extra)) => {
                    if p.lod <= 1 {
                        gpu.shadow_dirty = true; // a shadow caster changed: redraw the sun's depth map
                    }
                    gpu.water.upload(&gpu.device, p, &extra);
                    gpu.pool.insert(
                        &gpu.device,
                        &gpu.queue,
                        p,
                        bytemuck::cast_slice(&verts),
                        ranges,
                    );
                }
                Ok(Msg::Drop(p)) => {
                    if p.lod <= 1 {
                        gpu.shadow_dirty = true;
                    }
                    gpu.pool.remove(&gpu.queue, p);
                    gpu.water.remove(p);
                    if p.lod == 0 {
                        self.collision.remove(p);
                    }
                }
                Ok(Msg::Solid(p, bits)) => self.collision.insert(p, bits),
                Ok(Msg::Synced(id)) => {
                    if let Some(c) = self.capture.as_mut() {
                        if id == c.sync_id {
                            c.synced = true;
                        }
                    }
                }
                Ok(Msg::Target(block)) => gpu.set_outline(block),
                Ok(Msg::Broke(block, cell)) => {
                    let now = self.started.elapsed().as_secs_f32();
                    self.hud.broke(block, cell, now);
                }
                Err(_) => break,
            }
        }
        // A capture's sample drops go down once the terrain under them has arrived: the capture waits for `synced`.
        if self.capture.as_ref().is_none_or(|c| c.synced) {
            if let Some((eye, forward)) = self.hud.demo_drops.take() {
                let collision = &self.collision;
                crate::hud::spawn_demo(&mut self.hud, eye, forward, |spot| {
                    floor_of(collision, spot)
                });
            }
        }
        let aspect = gpu.config.width as f32 / gpu.config.height.max(1) as f32;
        let fov = self.settings.fov_rad() * self.player.fov;
        let tan = (fov / 2.0).tan();
        let view_proj = Mat4::perspective_rh(fov, aspect, NEAR, 9000.0)
            * Mat4::look_to_rh(self.player.pos, fwd, Vec3::Y);
        let sun = Vec3::from_array(SUN).normalize();
        let (light_vp, key) = shadow_matrix(self.player.pos, sun);
        let frustum = cull::Frustum::new(view_proj);
        let g = Globals {
            view_proj: view_proj.to_cols_array_2d(),
            cam: [
                self.player.pos.x,
                self.player.pos.y,
                self.player.pos.z,
                // 1.0 when the eye is under the water surface (SEA + 1 less the surface drop).
                if self.player.pos.y < terrane_core::SEA as f32 + 0.88 {
                    1.0
                } else {
                    0.0
                },
            ],
            right: [right.x, right.y, right.z, tan * aspect],
            up: [up.x, up.y, up.z, tan],
            fwd: [fwd.x, fwd.y, fwd.z, 0.0],
            sun: [sun.x, sun.y, sun.z, 0.0],
            light_vp: light_vp.to_cols_array_2d(),
        };
        // Capture mode: once the world has answered for this pose, let the frame be read back.
        let shooting = match self.capture.as_mut() {
            Some(c) if !c.done && c.posed => {
                if c.synced {
                    c.waited += 1;
                }
                c.waited >= 3 && !c.noimage
            }
            _ => false,
        };
        if let Some(c) = self.capture.as_mut() {
            if c.noimage && !c.done && c.synced && c.waited >= 33 {
                c.skip();
            }
        }
        let bgra = matches!(
            gpu.config.format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        let shot =
            shooting.then(|| Shot::new(&gpu.device, gpu.config.width, gpu.config.height, bgra));
        // The glass panels of this frame's menu, if the menu is open.
        let panels: &[Panel] = if self.menu.open {
            &self.menu.panels
        } else {
            &[]
        };
        let Some(triangles) = gpu.draw(&g, key, light_vp, &frustum, shot.as_ref(), panels) else {
            return;
        };
        self.triangles = triangles;
        if let (Some(shot), Some(c)) = (shot.as_ref(), self.capture.as_mut()) {
            let rgba = shot.read(&gpu.device);
            match c.save(&rgba, shot.width, shot.height) {
                Ok(path) => eprintln!("saved {}", path.display()),
                Err(e) => {
                    eprintln!("capture failed: {e}");
                    c.done = true;
                }
            }
        }
        self.frames += 1;
        if let Some(fs) = self.frame_stats.as_mut() {
            fs.tick(now, gpu.pool.chunks.len(), self.triangles);
        }
        if (now - self.fps_at).as_secs_f32() >= 0.5 {
            let fps = self.frames as f32 / (now - self.fps_at).as_secs_f32();
            let sync = if self.vsync { "on" } else { "off" };
            gpu.window.set_title(&format!("Orvale {}  |  seed {}  |  {:.0} fps  |  {} chunks  |  {} draws  |  {:.2} M triangles  |  x {:.0}  y {:.0}  z {:.0}  |  vsync {} at {:.0} Hz", orvale::version::label(), self.seed, fps, gpu.pool.chunks.len(), gpu.calls, self.triangles as f32 / 1e6, self.player.pos.x, self.player.pos.y, self.player.pos.z, sync, self.hz));
            self.frames = 0;
            self.fps_at = now;
        }
    }

    /// Seconds for the water and prop animation. Capture mode uses a fixed time, so a shot is the same
    /// picture on every run; the game uses real time.
    fn wave_clock(&self) -> f32 {
        if self.capture.is_some() {
            CAPTURE_WAVE_TIME
        } else {
            self.started.elapsed().as_secs_f32()
        }
    }

    /// Capture mode: put the camera on the next pose of the script and ask the world to say when it has
    /// caught up. A `seed` line in the script starts a new world before its pose.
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
                c.synced = false;
                c.waited = 0;
                c.sync_id += 1;
                let id = c.sync_id;
                self.player.set_eye(p.pos);
                self.spawn_settle = false; // a capture pose is put exactly where the script says
                self.player.yaw = p.yaw;
                self.player.pitch = p.pitch;
                self.player.look = self.player.forward();
                // Menu presets show a screen over the start view; every other preset has no menu.
                // The HUD is drawn only by the `hud_*` presets, which fill the bag and drop sample items first.
                self.hud.hidden = !p.name.starts_with("hud_");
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
                    self.hud.pack_open = p.name == "hud_pack" || p.name == "hud_craft";
                    self.hud.craft_open = p.name == "hud_craft";
                    // A capture shows the window settled, not partway through its slide.
                    self.hud.craft_t = if self.hud.craft_open { 1.0 } else { 0.0 };
                }
                match menu::preset_page(p.name.as_str()) {
                    Some(preset) => {
                        self.menu.open(preset.page);
                        self.menu.tab = preset.tab;
                        self.menu.glass = preset.glass;
                    }
                    None => self.menu.close(),
                }
                let _ = self.to_world.send(Cmd::Camera([
                    p.pos.x as i32,
                    p.pos.y as i32,
                    p.pos.z as i32,
                ]));
                // The edit poses act on the aimed block once the camera is in place, so the shot shows the result.
                let (eye, dir) = self.aim();
                match p.name.split('+').next().unwrap_or("") {
                    "edit_break" => {
                        let _ = self.to_world.send(Cmd::Break { eye, dir });
                    }
                    "edit_place" => {
                        let _ = self.to_world.send(Cmd::Place { eye, dir });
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
        let aim = if self.menu.open || (!self.input.grabbed && self.capture.is_none()) {
            None
        } else {
            Some(self.aim())
        };
        let _ = self.to_world.send(Cmd::Aim(aim));
    }

    /// The held keys give the body's input, and the body steps against the blocks the world has sent. The
    /// world is told when the eye enters a new 16-block cell so it loads the chunks around it.
    fn update_player(&mut self, dt: f32) {
        let (fwd, right, _) = self.player.basis();
        let mut input = self.input.body(fwd, right, self.player.flying());
        input.speed = self.character.speed;
        self.switcher_step(dt);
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
        let frozen = self.menu.open
            || self.capture.is_some()
            || self.spawn_settle
            || !self.collision.loaded(self.player.body.feet);
        if !frozen {
            self.player.step(&mut self.collision, input, dt);
            self.movement_effects(dt);
        }
        let cell = [
            (self.player.pos.x / 16.0).floor() as i32,
            (self.player.pos.y / 16.0).floor() as i32,
            (self.player.pos.z / 16.0).floor() as i32,
        ];
        if cell != self.last_cell {
            self.last_cell = cell;
            let _ = self.to_world.send(Cmd::Camera([
                self.player.pos.x as i32,
                self.player.pos.y as i32,
                self.player.pos.z as i32,
            ]));
        }
    }

    /// The HUD's egui pass while the menus are closed: the hotbar, or the Pack when it is open.
    fn hud_frame(&mut self) {
        if self.menu.open || self.hud.hidden {
            return;
        }
        let Some(gpu) = self.gpu.as_mut() else { return };
        let (hud, profile) = (&mut self.hud, &mut self.profile);
        gpu.ui
            .run(&gpu.window, |ctx| crate::hud::show(ctx, hud, profile));
    }

    /// The HUD's world parts for this frame: the drops, and while the Pack is open, the dwarf preview to the
    /// right of the panel, standing a little ahead of the camera and turning to the pointer.
    pub(super) fn hud_draw(&mut self, frame: &mut crate::actor::Frame) {
        if self.hud.hidden {
            return;
        }
        let now = self.started.elapsed().as_secs_f32();
        self.hud.draw_drops(frame, now);
        if !self.hud.pack_open {
            return;
        }
        let (fwd, right, _) = self.player.view_basis();
        let fwd_h = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero();
        let right_h = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();
        let feet = Vec3::from_array(self.player.body.feet);
        // Five and a half blocks ahead and 3.3 to the left: clear of the centred Pack panel and of the crafting window,
        // which takes the right side. At a size the eye reads as a figure.
        let anchor = floor_of(&self.collision, feet + fwd_h * 5.5 - right_h * 3.3);
        // The dwarf faces the camera.
        let facing = (-fwd_h.z).atan2(-fwd_h.x);
        let pose = self.hud.preview.step(self.hud.look_at, facing, now);
        frame.figure(self.character.model(self.character.kind), &pose, anchor);
    }
}
