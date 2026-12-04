//! Engine UI layer: egui drawn over the wgpu frame.
//!
//! The app builds its windows in egui code and calls `run` once per frame it wants a UI.
//! `run` takes the frame's input and returns what the closure returned. `paint` then draws the
//! result into the frame's encoder, after the world. Nothing here knows about any game.
//!
//! Versions: egui 0.31.1 with egui-wgpu 0.31.1 uses wgpu 24, the version Terrane is pinned to.
pub mod glass;

use egui::epaint::ClippedPrimitive;
use egui::{Context, FullOutput, TexturesDelta, ViewportId};
use egui_wgpu::ScreenDescriptor;
use winit::event::WindowEvent;
use winit::window::Window;

pub use egui;

pub struct Ui {
    ctx: Context,
    input: egui_winit::State,
    renderer: egui_wgpu::Renderer,
    /// The last `run`'s output, waiting for `paint` in the same frame.
    pending: Option<Pending>,
}

struct Pending {
    primitives: Vec<ClippedPrimitive>,
    textures: TexturesDelta,
    pixels_per_point: f32,
}

impl Ui {
    /// Make the UI for `window`, drawing into a surface of `format`.
    pub fn new(window: &Window, device: &wgpu::Device, format: wgpu::TextureFormat) -> Ui {
        let ctx = Context::default();
        let input = egui_winit::State::new(
            ctx.clone(),
            ViewportId::ROOT,
            window,
            Some(window.scale_factor() as f32),
            None,
            Some(device.limits().max_texture_dimension_2d as usize),
        );
        // No depth buffer: the UI is drawn after the world, on top of it.
        let renderer = egui_wgpu::Renderer::new(device, format, None, 1, false);
        Ui {
            ctx,
            input,
            renderer,
            pending: None,
        }
    }

    /// The egui context, for setting fonts and the look once at start-up.
    pub fn ctx(&self) -> &Context {
        &self.ctx
    }

    /// Feed a window event to egui. Returns true when egui used it (a click on a window,
    /// typing into a field), so the game can leave it alone.
    pub fn on_event(&mut self, window: &Window, event: &WindowEvent) -> bool {
        let response = self.input.on_window_event(window, event);
        if response.repaint {
            window.request_redraw();
        }
        response.consumed
    }

    /// Forget where the pointer was, so nothing shows hovered until the pointer moves again. Call it when
    /// the cursor is released from a grab: while it was hidden, egui kept the last position it saw, which
    /// can sit over a button in the middle of a menu.
    pub fn forget_pointer(&mut self) {
        self.input
            .egui_input_mut()
            .events
            .push(egui::Event::PointerGone);
    }

    /// Run the egui code for this frame. Returns what `f` returned. Call `paint` later in the
    /// same frame to draw it.
    pub fn run<R>(&mut self, window: &Window, f: impl FnOnce(&Context) -> R) -> R {
        let raw = self.input.take_egui_input(window);
        let mut f = Some(f);
        let mut result = None;
        let out: FullOutput = self.ctx.run(raw, |ctx| {
            if let Some(f) = f.take() {
                result = Some(f(ctx));
            }
        });
        self.input
            .handle_platform_output(window, out.platform_output);
        let primitives = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        self.pending = Some(Pending {
            primitives,
            textures: out.textures_delta,
            pixels_per_point: out.pixels_per_point,
        });
        result.expect("egui ran the frame's closure")
    }

    /// Draw the last `run` into `view`, on top of what is there. Does nothing when `run` was not
    /// called this frame. Returns command buffers the caller must submit before the encoder.
    pub fn paint(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(pending) = self.pending.take() else {
            return Vec::new();
        };
        for (id, delta) in &pending.textures.set {
            self.renderer.update_texture(device, queue, *id, delta);
        }
        let screen = ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point: pending.pixels_per_point,
        };
        let extra =
            self.renderer
                .update_buffers(device, queue, encoder, &pending.primitives, &screen);
        {
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("ui"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                })
                .forget_lifetime();
            self.renderer
                .render(&mut pass, &pending.primitives, &screen);
        }
        for id in &pending.textures.free {
            self.renderer.free_texture(id);
        }
        extra
    }
}
