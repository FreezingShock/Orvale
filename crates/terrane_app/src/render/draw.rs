//! Recording one frame: the sun's depth pass, then the main pass (sky, opaque world, leaves), the water
//! pass, the glass menu and the pause menu on top. The GPU culler, when present, runs first.
use super::shadow::chunk_in_light;
use super::{Globals, Gpu};
use crate::capture::Shot;
use crate::cull;
use crate::pool::{LEAVES, OPAQUE};
use crate::{gpu_cull, gpu_time};
use glam::Mat4;
use std::time::Instant;
use terrane_ui::glass::Panel;

impl Gpu {
    /// Writes an in-pass GPU timestamp into the main pass (see `gpu_time::GpuTimer::stamp`). Does nothing when the
    /// timer is off.
    fn stamp_main(&self, pass: &mut wgpu::RenderPass<'_>, split: u32) {
        if let Some(t) = self.timer.as_ref() {
            t.stamp(pass, split);
        }
    }

    /// `key` and `light` come from `shadow_matrix`. The sun's depth map is drawn only when the
    /// snapped box moved or a shadow caster changed; otherwise last frame's map is still valid.
    /// Returns the triangle count, or None when no frame could be acquired. With `shot`, the frame
    /// is also copied to the shot's buffer for capture mode.
    pub(crate) fn draw(
        &mut self,
        g: &Globals,
        key: [i32; 3],
        light: Mat4,
        frustum: &cull::Frustum,
        shot: Option<&Shot>,
        panels: &[Panel],
    ) -> Option<u32> {
        self.queue
            .write_buffer(&self.globals, 0, bytemuck::bytes_of(g));
        // A new highlighted set (crate::highlight): one small buffer write, then nothing until it changes.
        if let Some(list) = crate::highlight::take() {
            self.props.set_highlights(&self.queue, &list);
        }
        // The outline's width depends on the eye, so its quads are rebuilt from this frame's camera.
        self.build_outline([g.cam[0], g.cam[1], g.cam[2]]);
        let mut lap = crate::frame_stats::Lap::start();
        let t_acquire = Instant::now();
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f)
            | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            _ => {
                self.surface.configure(&self.device, &self.config);
                self.shadow_key = None; // this frame's shadow pass never ran: draw it next time
                return None;
            }
        };
        gpu_time::slow("acquire", t_acquire);
        self.waits[0] = t_acquire.elapsed().as_secs_f32() * 1e3;
        lap.reset(); // the display wait is in `waits`, not in a span
        let redraw_shadow = self.shadow_dirty || self.shadow_key != Some(key);
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        if redraw_shadow {
            self.shadow_key = Some(key);
            self.shadow_light = Some(light);
            self.shadow_dirty = false;
            // Pass 1: depth from the sun. Only the two finest levels cast shadows, and only those
            // inside the sun's box are drawn.
            let timing = self
                .timer
                .as_ref()
                .filter(|t| t.armed())
                .map(|t| t.render(gpu_time::SHADOW));
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                color_attachments: &[],
                multiview_mask: None,
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: timing,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.shadow_pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            for (pos, e) in self.pool.chunks.iter() {
                if pos.lod > 1 || e.hidden || !chunk_in_light(&light, pos) {
                    continue;
                }
                if self.shadow_near_only && pos.origin().1 as f32 > g.cam[1] + 128.0 {
                    continue;
                }
                pass.set_vertex_buffer(0, self.pool.pages[e.page].vertices.slice(..));
                self.pool.draw_shadow(&mut pass, e);
            }
        }
        lap.end(crate::frame_stats::SHADOW);
        // The GPU culler sets each chunk's draw from the frustum. On the CPU path the frustum test runs
        // in the draw. Culling off draws every chunk.
        let gpu_path = self.culler.is_some() && !self.cpu_draw;
        let cpu_frustum = (!gpu_path && self.cull_mode != gpu_cull::Mode::Off).then_some(frustum);
        // Nearest chunks first, so the depth test rejects hidden terrain before it is shaded (pool.rs `sort_opaque`).
        let eye = [g.cam[0], g.cam[1], g.cam[2]];
        self.pool.write_order(&self.queue, eye);
        let mut calls = 0;
        if let Some(c) = self.culler.as_mut().filter(|_| gpu_path) {
            c.write_params(&self.queue, frustum, eye);
            let timing = self
                .timer
                .as_ref()
                .filter(|t| t.armed())
                .map(|t| t.compute(gpu_time::CULL_A));
            c.cull(&self.device, &mut encoder, &self.pool, timing);
        }
        // Underwater the sky pass shows the water, not the clouds, so the cache need not refresh.
        if g.cam[3] <= 0.5 {
            if let Some(c) = self.cloud_cache.as_mut() {
                c.fill(&mut encoder, &self.bind);
            }
        }
        {
            let timing = self
                .timer
                .as_ref()
                .filter(|t| t.armed())
                .map(|t| t.render(gpu_time::MAIN));
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("main"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                multiview_mask: None,
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: timing,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.shadow_bind, &[]);
            pass.set_pipeline(&self.world_pipeline);
            calls += match gpu_path {
                true => self.pool.draw_indirect(&mut pass, OPAQUE),
                false => self.pool.draw_visible(&mut pass, cpu_frustum, OPAQUE, eye),
            };
            self.stamp_main(&mut pass, gpu_time::SPLIT_TERRAIN);
            // Leaves after the opaque world, so the holes' early depth tests have something to reject against.
            // Diagnostic: `TERRANE_LEAVES=off` skips this pass, to find which pass owns a seam. Read once.
            static LEAVES_OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            let leaves_off =
                *LEAVES_OFF.get_or_init(|| std::env::var("TERRANE_LEAVES").as_deref() == Ok("off"));
            if !leaves_off {
                pass.set_pipeline(&self.leaf_pipeline);
                calls += match gpu_path {
                    true => {
                        self.pool.draw_indirect(&mut pass, LEAVES)
                            + self.pool.draw_plain_leaves(&mut pass, eye)
                    }
                    false => self.pool.draw_visible(&mut pass, cpu_frustum, LEAVES, eye),
                };
            }
            self.stamp_main(&mut pass, gpu_time::SPLIT_LEAVES);
            // Ground plants after the leaves. Their pipeline sets its own bind group, and this pass ends here.
            self.props.write_globals(&self.queue, bytemuck::bytes_of(g));
            self.props.draw(
                &mut pass,
                [g.cam[0], g.cam[1], g.cam[2]],
                crate::render::PROP_LOD,
                &self.shadow_bind,
            );
            // Highlighted props (crate::highlight): outline, then glint, over the props just drawn. Nothing is drawn, and
            // nothing is walked, while no prop is highlighted.
            if self.props.has_highlights() && crate::highlight::enabled() {
                let (outline, glint) = crate::hud::model::shine_parts();
                let calls = self.props.draw_highlights(
                    &mut pass,
                    [g.cam[0], g.cam[1], g.cam[2]],
                    crate::render::PROP_LOD,
                    &self.shadow_bind,
                    terrane_props::HighlightParts { outline, glint },
                );
                // One stderr line when the count of highlight draws changes (a PC check reads it: 0 while a quest
                // is on means no lit prop is in the visible chunks).
                static LAST: std::sync::atomic::AtomicU32 =
                    std::sync::atomic::AtomicU32::new(u32::MAX);
                if LAST.swap(calls, std::sync::atomic::Ordering::Relaxed) != calls {
                    eprintln!("highlight draw calls: {calls} (outline {outline}, glint {glint})");
                }
                // While nothing draws, say why every ~10 s: chunks held, lit instances anywhere and in view.
                static TICK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                if calls == 0 && TICK.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 600 == 0
                {
                    let (held, seen, all, view, near) = self
                        .props
                        .highlight_census([g.cam[0], g.cam[1], g.cam[2]], crate::render::PROP_LOD);
                    eprintln!(
                        "highlight census: {held} chunks held, {seen} in view, lit instances {all} anywhere / {view} in view, nearest lit chunk {near:.0} blocks"
                    );
                }
            }
            // The seabed's rocks and seagrass, in their own layer with their own reach.
            self.sea_props
                .write_globals(&self.queue, bytemuck::bytes_of(g));
            self.sea_props.draw(
                &mut pass,
                [g.cam[0], g.cam[1], g.cam[2]],
                crate::render::SEA_PROP_LOD,
                &self.shadow_bind,
            );
            // Solid figures before the water, so one wading or swimming is seen through the water like the bed
            // (actor.rs `draw_solid`). Their see-through parts draw after the water.
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.shadow_bind, &[]);
            self.actors.draw_solid(&mut pass);
            self.stamp_main(&mut pass, gpu_time::SPLIT_PROPS);
            // The sky last, behind everything: its depth test keeps it to the pixels the world left empty.
            // With TERRANE_SKY_HALF the sky is drawn after this pass instead (sky_half.rs).
            if self.sky_half.is_none() {
                pass.set_bind_group(0, &self.bind, &[]);
                if let Some(c) = self.cloud_cache.as_ref() {
                    pass.set_bind_group(1, &c.sky_bind, &[]);
                    pass.set_pipeline(&c.sky_pipeline);
                } else {
                    pass.set_bind_group(1, &self.shadow_bind, &[]);
                    pass.set_pipeline(&self.sky_pipeline);
                }
                pass.draw(0..3, 0..1);
            }
        }
        if let Some(sky) = self.sky_half.as_ref() {
            sky.draw_half(&mut encoder, &self.bind);
            sky.draw_composite(&mut encoder, &view, &self.bind);
        }
        lap.end(crate::frame_stats::WORLD_DRAW);
        // Water comes last so it lies over all the opaque world. On the high path the surface composites itself over
        // a copy of the frame taken here, and reads the depth buffer, which its pass holds read-only (water.rs).
        let water_frustum = (self.cull_mode != gpu_cull::Mode::Off).then_some(frustum);
        let under = g.cam[3] > 0.5;
        let water_on = {
            let gate = |p| self.pool.chunk_gate(p);
            self.water.any_visible(water_frustum, &gate)
        };
        self.water
            .write_params(&self.queue, self.clock, g.view_proj);
        self.water.prepare_glass(&self.device, &self.queue, eye);
        if water_on {
            self.water.copy_scene(&mut encoder, &frame.texture);
        }
        if water_on || self.water.any_glass() {
            let timing = self
                .timer
                .as_ref()
                .filter(|t| t.armed())
                .map(|t| t.render(gpu_time::WATER));
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("water"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                multiview_mask: None,
                // Read-only depth: the surface tests against it and reads it as a texture in the same pass.
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: None,
                    stencil_ops: None,
                }),
                timestamp_writes: timing,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.shadow_bind, &[]);
            let gate = |p| self.pool.chunk_gate(p);
            self.water.draw(&mut pass, eye, water_frustum, &gate);
        }
        {
            let timing = self
                .timer
                .as_ref()
                .filter(|t| t.armed())
                .map(|t| t.render(gpu_time::ACTORS));
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("main 2"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                multiview_mask: None,
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: timing,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.shadow_bind, &[]);
            // The aimed model block's thin white outline (set in `set_outline`), over the water, before the figures. Not tied to the highlight switch.
            // It writes the aimed model's depth (squeezed to the near plane), so it comes after everything that reads depth.
            self.props.draw_target(
                &mut pass,
                [g.cam[0], g.cam[1], g.cam[2]],
                crate::render::PROP_LOD,
                &self.shadow_bind,
            );
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.shadow_bind, &[]);
            // Figures and particles after the water, then falling snow, then the HUD's flat shapes on top.
            self.actors.draw(&mut pass);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.shadow_bind, &[]);
            // Rain and snow: one quad per column of the rain grid (rain.wgsl). Skipped when nothing falls.
            if self.weather_falling {
                pass.set_pipeline(&self.snow_pipeline);
                pass.draw(0..6, 0..crate::rain_grid::COLUMNS);
            }
            if self.outline_count > 0 {
                // The dark halo first, then the cream line over it. Both are quads (see `build_outline`).
                pass.set_vertex_buffer(0, self.outline_buf.slice(..));
                pass.set_pipeline(&self.outline_halo);
                pass.draw(0..self.outline_halo_count, 0..1);
                pass.set_pipeline(&self.outline);
                pass.draw(self.outline_halo_count..self.outline_count, 0..1);
            }
            if self.crack_count > 0 {
                pass.set_pipeline(&self.crack);
                pass.set_vertex_buffer(0, self.crack_buf.slice(..));
                pass.draw(0..self.crack_count, 0..1);
            }
        }
        lap.end(crate::frame_stats::WATER);
        // Screen-space god rays over the water (godrays.rs). The pass reads the depth buffer and has none of its own,
        // so it runs after the water and before the hand and the HUD.
        // Under the water the sky rays give way to the water's own light shafts (water.rs `draw_shafts`).
        if !under {
            self.godrays.run(
                &self.queue,
                &mut encoder,
                &view,
                &self.bind,
                g.view_proj,
                [g.sky_sun[0], g.sky_sun[1], g.sky_sun[2]],
                g.sky_time[2],
                self.timer.as_ref().filter(|t| t.armed()),
            );
        }
        self.water
            .draw_shafts(&mut encoder, &view, &self.bind, &self.shadow_bind, under);
        // The waterline split and the wet lens, over everything in the world (water.rs `draw_lens`).
        self.water
            .draw_lens(&mut encoder, &view, &self.bind, &self.shadow_bind);
        // The first-person hand: its own pass, with the depth cleared, so it draws over the finished world and never
        // clips into a wall. It is lit and fogged like the world (same globals and shadow map).
        if self.actors.has_hand() {
            let timing = self
                .timer
                .as_ref()
                .filter(|t| t.armed())
                .map(|t| t.render(gpu_time::HAND));
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("hand"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                multiview_mask: None,
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: timing,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.shadow_bind, &[]);
            self.actors.draw_hand(&mut pass);
        }
        // Bloom and the colour grade over the finished world and hand, before any HUD shape (post.rs).
        if let Some(post) = &self.post {
            post.run(
                &mut encoder,
                &frame.texture,
                &view,
                &self.bind,
                self.timer.as_ref().filter(|t| t.armed()),
            );
        }
        // The flat screen shapes (the sprint bar, the crosshair, the item title's plate): after the hand, so the HUD
        // draws over it. Same attachments, with the depth kept.
        if self.actors.has_screen() {
            let timing = self
                .timer
                .as_ref()
                .filter(|t| t.armed())
                .map(|t| t.render(gpu_time::SCREEN));
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("screen"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                multiview_mask: None,
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: timing,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.shadow_bind, &[]);
            self.actors.draw_screen(&mut pass);
        }
        if let Some(t) = self.timer.as_mut() {
            t.resolve(&mut encoder);
        }
        self.calls = calls;
        let triangles = self.pool.triangles(
            if self.cull_mode == gpu_cull::Mode::Off {
                None
            } else {
                Some(frustum)
            },
            [g.cam[0], g.cam[1], g.cam[2]],
        );
        // The under layer (the hotbar while the Pack is open) is drawn before the glass, so the glass blurs it
        // with the world. Its command buffers go to the queue ahead of the encoder, like the UI's.
        let under_t = Instant::now();
        let under_cmds = self.under.paint(
            &self.device,
            &self.queue,
            &mut encoder,
            &view,
            [self.config.width, self.config.height],
        );
        crate::gpu_ab::record_ui("under paint", under_t.elapsed().as_secs_f32() * 1e3);
        // Seed-switch reveal: keep the world-only frame for the next switch, then draw the ring over the new world.
        let size = [self.config.width, self.config.height];
        self.ring
            .copy_backdrop(&self.device, &mut encoder, &frame.texture, size);
        self.ring
            .draw(&self.device, &self.queue, &mut encoder, &view, size);
        if self.glass_ok && !panels.is_empty() {
            // Liquid glass: blur the finished world, then draw the glass panels over it.
            let size = [self.config.width, self.config.height];
            self.glass.draw(
                &self.device,
                &self.queue,
                &mut encoder,
                &frame.texture,
                &view,
                size,
                panels,
            );
        }
        // The Pack's dwarf: drawn after the glass, so a clear cutout in the blur shows the figure sharp, not blurred.
        if self.actors.has_preview() {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("preview"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                multiview_mask: None,
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.shadow_bind, &[]);
            self.actors.draw_preview(&mut pass);
        }
        // The pause menu, drawn over the world (and over any glass). Nothing happens when it is closed.
        let ui_t = Instant::now();
        let ui_cmds = self.ui.paint(
            &self.device,
            &self.queue,
            &mut encoder,
            &view,
            [self.config.width, self.config.height],
        );
        crate::gpu_ab::record_ui("ui paint", ui_t.elapsed().as_secs_f32() * 1e3);
        if let Some(shot) = shot {
            shot.record(&mut encoder, &frame.texture);
        }
        lap.end(crate::frame_stats::UI);
        self.spans = lap.ms;
        let t_submit = Instant::now();
        self.queue.submit(
            under_cmds
                .into_iter()
                .chain(ui_cmds)
                .chain(Some(encoder.finish())),
        );
        gpu_time::slow("submit", t_submit);
        self.waits[1] = t_submit.elapsed().as_secs_f32() * 1e3;
        let t_timer = Instant::now();
        if let Some(t) = self.timer.as_mut().filter(|t| t.busy()) {
            t.after_submit();
            t.collect(&self.device);
        }
        gpu_time::slow("timer", t_timer);
        let t_present = Instant::now();
        self.queue.present(frame);
        gpu_time::slow("present", t_present);
        self.waits[2] = t_present.elapsed().as_secs_f32() * 1e3;
        Some(triangles)
    }
}
