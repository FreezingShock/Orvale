//! Engine UI layer: egui drawn over the wgpu frame.
//!
//! The app builds its windows in egui code and calls `run` once per frame it wants a UI.
//! `run` takes the frame's input and returns what the closure returned. `paint` then draws the
//! result into the frame's encoder, after the world. Nothing here knows about any game.
//!
//! `Under` is a second layer that is painted before the glass pass, so whatever it draws is blurred
//! with the world behind the glass. It has no input of its own.
//!
//! Versions: egui 0.31.1 with egui-wgpu 0.31.1 uses wgpu 24, the version Terrane is pinned to.
pub mod glass;
pub mod motion;
pub mod reveal;

use egui::epaint::ClippedPrimitive;
use egui::{Context, FullOutput, TexturesDelta, ViewportId};
use egui_wgpu::ScreenDescriptor;
use std::time::Instant;
use winit::event::WindowEvent;
use winit::window::Window;

pub struct Ui {
    ctx: Context,
    input: egui_winit::State,
    renderer: egui_wgpu::Renderer,
    /// The last `run`'s output, waiting for `paint` in the same frame.
    pending: Option<Pending>,
    /// Texture changes from every `run` that `paint` has not applied yet. See `carry`.
    owed: TexturesDelta,
    /// What the pointer did to interactive widgets since `take_feel` last ran.
    feel: Feel,
    /// The widget the pointer was over after the last `run`, to tell when it moves onto a new one.
    hovered: Option<egui::Id>,
    /// How long each step of the last `run` took, for the app's UI timer (`RunTimes`).
    times: RunTimes,
}

/// Milliseconds spent in each step of the last `Ui::run`. Read by the app's UI timer to split a slow pass into egui's
/// own work and the caller's closure. Measuring costs a few `Instant::now` calls per frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RunTimes {
    /// Taking the window's input (`take_egui_input`).
    pub input: f32,
    /// The caller's closure.
    pub closure: f32,
    /// egui's own begin and end pass: `run_ui` minus the closure (layout bookkeeping, font atlas work).
    pub pass: f32,
    /// Applying the platform output (cursor, clipboard, IME).
    pub platform: f32,
    /// Reading the hovered and clicked widgets for sound.
    pub sense: f32,
    /// Turning shapes into triangles (`tessellate`).
    pub tessellate: f32,
}

/// What the pointer did to the interface: a feel for the app to answer with sound, with no idea what the widgets are.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Feel {
    /// A clickable widget was clicked.
    pub clicked: bool,
    /// The pointer moved onto a clickable widget that is clearly a button or a row (wider than it is tall), not a
    /// square slot or icon, which would tick on every cell of a grid.
    pub hovered: bool,
}

struct Pending {
    primitives: Vec<ClippedPrimitive>,
    pixels_per_point: f32,
}

/// Keep texture changes until a `paint` applies them. egui sends each texture's full upload once, so a frame
/// that never reaches `paint` (the surface was lost, or the under layer was cleared) must not drop its
/// changes: the next partial update would then target a texture the renderer never made.
fn carry(owed: &mut TexturesDelta, mut new: TexturesDelta) {
    for (id, deltas) in std::mem::take(&mut new.set) {
        owed.set.entry(id).or_default().extend(deltas);
    }
    owed.free.extend(std::mem::take(&mut new.free));
}

impl Ui {
    /// Make the UI for `window`, drawing into a surface of `format`.
    pub fn new(window: &Window, device: &wgpu::Device, format: wgpu::TextureFormat) -> Ui {
        Ui::with_renderer(window, device, Ui::renderer(device, format))
    }

    /// The painter alone. It compiles its pipeline and is `Send`, so it can be built on another thread and handed to
    /// `with_renderer` on the window's thread. The window input state is not `Send` on macOS.
    pub fn renderer(device: &wgpu::Device, format: wgpu::TextureFormat) -> egui_wgpu::Renderer {
        // No depth buffer: the UI is drawn after the world, on top of it.
        egui_wgpu::Renderer::new(
            device,
            format,
            egui_wgpu::RendererOptions {
                msaa_samples: 1,
                depth_stencil_format: None,
                dithering: false,
                ..Default::default()
            },
        )
    }

    /// `new`, with a painter already built by `renderer`.
    pub fn with_renderer(
        window: &Window,
        device: &wgpu::Device,
        renderer: egui_wgpu::Renderer,
    ) -> Ui {
        let ctx = Context::default();
        let input = egui_winit::State::new(
            ctx.clone(),
            ViewportId::ROOT,
            window,
            Some(window.scale_factor() as f32),
            None,
            Some(device.limits().max_texture_dimension_2d as usize),
        );
        Ui {
            ctx,
            input,
            renderer,
            pending: None,
            owed: TexturesDelta::default(),
            feel: Feel::default(),
            hovered: None,
            times: RunTimes::default(),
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

    /// Holds or lets go of Shift for the next frames, so a scripted shift-click reads as one (`ui.input(|i|
    /// i.modifiers.shift)`). The window sets this from its own modifier events; scripted input has none.
    pub fn set_shift(&mut self, held: bool) {
        self.input
            .egui_input_mut()
            .events
            .push(egui::Event::ModifiersChanged(egui::Modifiers {
                shift: held,
                ..Default::default()
            }));
    }

    /// Move the pointer to `px` (window pixels), as if the mouse had moved there. Scripted input uses this, so
    /// hover and clicks reach the menus without an OS pointer. Takes effect at the next `run`.
    pub fn inject_pointer(&mut self, px: [f32; 2]) {
        let pos = self.pixel_pos(px);
        self.input
            .egui_input_mut()
            .events
            .push(egui::Event::PointerMoved(pos));
    }

    /// A pointer button pressed or released at `px` (window pixels). Takes effect at the next `run`.
    pub fn inject_button(&mut self, px: [f32; 2], button: egui::PointerButton, pressed: bool) {
        let pos = self.pixel_pos(px);
        self.input
            .egui_input_mut()
            .events
            .push(egui::Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: egui::Modifiers::default(),
            });
    }

    /// Text typed into whichever egui field has focus (the creative search, say), as the window's text events give it.
    /// Takes effect at the next `run`.
    pub fn inject_text(&mut self, text: &str) {
        self.input
            .egui_input_mut()
            .events
            .push(egui::Event::Text(text.to_string()));
    }

    /// A key pressed and released in whichever egui field has focus (Enter in a search bar, say). Takes effect at the
    /// next `run`. Scripted input uses it, since scripted keys do not pass through egui.
    pub fn inject_key(&mut self, key: egui::Key) {
        for pressed in [true, false] {
            self.input.egui_input_mut().events.push(egui::Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            });
        }
    }

    /// A mouse wheel turned by `lines` notches (positive up) at the pointer. Takes effect at the next `run`.
    pub fn inject_wheel(&mut self, lines: f32) {
        self.input
            .egui_input_mut()
            .events
            .push(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, lines),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::default(),
                source: egui::MouseWheelSource::Wheel,
            });
    }

    fn pixel_pos(&self, px: [f32; 2]) -> egui::Pos2 {
        let ppp = self.ctx.pixels_per_point();
        egui::pos2(px[0] / ppp, px[1] / ppp)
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

    /// Read what the pointer did to the widgets in the pass that just ran, into `feel`.
    fn sense_pointer(&mut self) {
        let (clicked, hovered) = self
            .ctx
            .interaction_snapshot(|s| (s.clicked, s.hovered.iter().next().copied()));
        let widget = |id: egui::Id| {
            self.ctx
                .viewport(|v| v.prev_pass.widgets.get(id).map(|w| (w.sense, w.rect)))
        };
        if let Some((sense, _)) = clicked.and_then(widget) {
            if sense.senses_click() {
                self.feel.clicked = true;
            }
        }
        if hovered != self.hovered {
            if let Some((sense, rect)) = hovered.and_then(widget) {
                if sense.senses_click() && rect.width() > rect.height() * 1.6 {
                    self.feel.hovered = true;
                }
            }
            self.hovered = hovered;
        }
    }

    /// What the pointer did to interactive widgets since the last call. The app turns it into sound.
    pub fn take_feel(&mut self) -> Feel {
        std::mem::take(&mut self.feel)
    }

    /// Run the egui code for this frame. Returns what `f` returned. Call `paint` later in the
    /// same frame to draw it.
    pub fn run<R>(&mut self, window: &Window, f: impl FnOnce(&Context) -> R) -> R {
        let ms = |t: Instant| t.elapsed().as_secs_f32() * 1e3;
        let t = Instant::now();
        let raw = self.input.take_egui_input(window);
        let input = ms(t);
        let mut f = Some(f);
        let mut result = None;
        let mut closure = 0.0;
        let t = Instant::now();
        let out: FullOutput = self.ctx.run_ui(raw, |ui| {
            if let Some(f) = f.take() {
                let c = Instant::now();
                result = Some(f(ui.ctx()));
                closure = ms(c);
            }
        });
        let pass = (ms(t) - closure).max(0.0);
        let t = Instant::now();
        self.input
            .handle_platform_output(window, out.platform_output);
        let platform = ms(t);
        let t = Instant::now();
        self.sense_pointer();
        let sense = ms(t);
        let t = Instant::now();
        let primitives = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        let tessellate = ms(t);
        self.times = RunTimes {
            input,
            closure,
            pass,
            platform,
            sense,
            tessellate,
        };
        carry(&mut self.owed, out.textures_delta);
        self.pending = Some(Pending {
            primitives,
            pixels_per_point: out.pixels_per_point,
        });
        result.expect("egui ran the frame's closure")
    }

    /// How long each step of the last `run` took.
    pub fn times(&self) -> RunTimes {
        self.times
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
        paint_pending(
            &mut self.renderer,
            self.pending.take(),
            &mut self.owed,
            device,
            queue,
            encoder,
            view,
            size,
        )
    }
}

/// The under layer: egui for what sits beneath the glass. It has its own context and renderer, so it
/// can be laid out and painted apart from `Ui`. Its fonts and look are set by the caller, as for `Ui`.
pub struct Under {
    ctx: Context,
    renderer: egui_wgpu::Renderer,
    pending: Option<Pending>,
    owed: TexturesDelta,
}

impl Under {
    /// Make the under layer, drawing into a surface of `format`.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Under {
        Under {
            ctx: Context::default(),
            renderer: egui_wgpu::Renderer::new(
                device,
                format,
                egui_wgpu::RendererOptions {
                    msaa_samples: 1,
                    depth_stencil_format: None,
                    dithering: false,
                    ..Default::default()
                },
            ),
            pending: None,
            owed: TexturesDelta::default(),
        }
    }

    /// The egui context, for setting fonts and the look once at start-up.
    pub fn ctx(&self) -> &Context {
        &self.ctx
    }

    /// Lay out this frame's under layer on a surface of `size` pixels. `pixels_per_point` is the window's
    /// scale. `f` draws with no input, so nothing in it can be clicked. Call `paint` later in the same frame.
    pub fn run(&mut self, size: [u32; 2], pixels_per_point: f32, f: impl FnOnce(&Context)) {
        let mut raw = egui::RawInput::default();
        let points = egui::vec2(size[0] as f32, size[1] as f32) / pixels_per_point;
        raw.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, points));
        raw.viewports
            .entry(ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(pixels_per_point);
        let mut f = Some(f);
        let out: FullOutput = self.ctx.run_ui(raw, |ui| {
            if let Some(f) = f.take() {
                f(ui.ctx());
            }
        });
        let primitives = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        carry(&mut self.owed, out.textures_delta);
        self.pending = Some(Pending {
            primitives,
            pixels_per_point: out.pixels_per_point,
        });
    }

    /// Drop the last `run`, so nothing is painted under the glass this frame.
    pub fn clear(&mut self) {
        self.pending = None;
    }

    /// Draw the last `run` into `view`, on top of what is there. Call it before the glass pass, which
    /// blurs whatever is in `view` by then. Returns command buffers the caller must submit before the encoder.
    pub fn paint(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
    ) -> Vec<wgpu::CommandBuffer> {
        paint_pending(
            &mut self.renderer,
            self.pending.take(),
            &mut self.owed,
            device,
            queue,
            encoder,
            view,
            size,
        )
    }
}

/// Draw one tessellated layer into `view` with `renderer`. Shared by `Ui` and `Under`. Applies the texture
/// changes in `owed` even when there is nothing to draw, so no texture is left behind.
#[allow(clippy::too_many_arguments)]
fn paint_pending(
    renderer: &mut egui_wgpu::Renderer,
    pending: Option<Pending>,
    owed: &mut TexturesDelta,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    encoder: &mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    size: [u32; 2],
) -> Vec<wgpu::CommandBuffer> {
    let textures = std::mem::take(owed);
    for (id, delta) in &textures.set {
        for image in delta {
            renderer.update_texture(device, queue, *id, image);
        }
    }
    let Some(pending) = pending else {
        for id in &textures.free {
            renderer.free_texture(id);
        }
        return Vec::new();
    };
    let screen = ScreenDescriptor {
        size_in_pixels: size,
        pixels_per_point: pending.pixels_per_point,
    };
    let extra = renderer.update_buffers(device, queue, encoder, &pending.primitives, &screen);
    {
        let mut pass = encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ui"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                multiview_mask: None,
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            })
            .forget_lifetime();
        renderer.render(&mut pass, &pending.primitives, &screen);
    }
    for id in &textures.free {
        renderer.free_texture(id);
    }
    extra
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame that is never painted must keep the first full upload of the font atlas, so the next
    /// frame's partial updates have a texture to land on.
    #[test]
    fn unpainted_frames_keep_the_first_texture_upload() {
        let ctx = Context::default();
        let mut owed = TexturesDelta::default();
        for _ in 0..2 {
            let out = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::Window::new("test").show(ui.ctx(), |ui| {
                    ui.label("hello");
                });
            });
            carry(&mut owed, out.textures_delta);
        }
        assert!(
            owed.set.values().flatten().any(|delta| delta.pos.is_none()),
            "the first frame's full font upload was dropped"
        );
        // egui panics in debug builds when a delta is dropped unapplied; the test has no renderer to apply it.
        owed.clear();
    }
}
