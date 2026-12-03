//! Keys, the mouse and the cursor grab. Everything the player's hands do arrives here, and each
//! control has one place to change: `on_key` for buttons, `on_click` for the mouse buttons, `on_look` for
//! mouse motion, `Input::body` for the movement keys. A new control goes in one of these.
use super::App;
use crate::menu;
use crate::seed;
use crate::worker::Cmd;
use glam::Vec3;
use std::collections::HashSet;
use terrane_core::player::Input as BodyInput;
use winit::keyboard::KeyCode;
use winit::window::CursorGrabMode;

/// The keys held down right now, and whether the mouse is captured for looking around.
#[derive(Default)]
pub(crate) struct Input {
    pub(crate) keys: HashSet<KeyCode>,
    pub(crate) grabbed: bool,
}

impl Input {
    pub(crate) fn held(&self, k: KeyCode) -> bool {
        self.keys.contains(&k)
    }

    /// The body's input for this frame. Walking moves along the level part of the view and flying along all of
    /// it. W, S, D and A move; Space jumps (again in the air for a double jump, held into a ledge to mantle) or
    /// rises when flying (a double tap toggles flight in Creative); C or left Ctrl slides at a run and dives in
    /// water; Shift sprints on foot. Flying: Shift or C sinks, left Ctrl is the sprint-fly, Tab boosts.
    /// Keys may cancel out.
    pub(crate) fn body(&self, fwd: Vec3, right: Vec3, fly: bool) -> BodyInput {
        let along = if fly {
            fwd
        } else {
            Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero()
        };
        let mut wish = Vec3::ZERO;
        if self.held(KeyCode::KeyW) {
            wish += along;
        }
        if self.held(KeyCode::KeyS) {
            wish -= along;
        }
        if self.held(KeyCode::KeyD) {
            wish += right;
        }
        if self.held(KeyCode::KeyA) {
            wish -= right;
        }
        if fly {
            if self.held(KeyCode::Space) {
                wish += Vec3::Y;
            }
            if self.held(KeyCode::ShiftLeft) || self.held(KeyCode::KeyC) {
                wish -= Vec3::Y;
            }
        }
        BodyInput {
            wish: wish.to_array(),
            jump: self.held(KeyCode::Space),
            sneak: self.held(KeyCode::KeyC),
            // Shift sprints on foot; while flying it descends and Ctrl is the sprint-fly.
            sprint: if fly {
                self.held(KeyCode::ControlLeft)
            } else {
                self.held(KeyCode::ShiftLeft)
            },
            crouch: self.held(KeyCode::KeyC) || self.held(KeyCode::ControlLeft),
            boost: self.held(KeyCode::Tab),
            speed: 1.0,
        }
    }
}

impl App {
    pub(super) fn grab(&mut self, on: bool) {
        let Some(gpu) = &self.gpu else { return };
        if on {
            let _ = gpu
                .window
                .set_cursor_grab(CursorGrabMode::Confined)
                .or_else(|_| gpu.window.set_cursor_grab(CursorGrabMode::Locked));
        } else {
            let _ = gpu.window.set_cursor_grab(CursorGrabMode::None);
        }
        gpu.window.set_cursor_visible(!on);
        self.input.grabbed = on;
    }

    /// A key went down (`pressed`) or up. `repeat` is the OS auto-repeat of a held key.
    pub(super) fn on_key(&mut self, code: KeyCode, pressed: bool, repeat: bool) {
        if !pressed {
            self.input.keys.remove(&code);
            return;
        }
        self.input.keys.insert(code);
        // Escape closes the mode switcher first, without opening the pause menu.
        if code == KeyCode::Escape && !repeat && self.switcher.open {
            self.switcher.cancel();
            return;
        }
        if code == KeyCode::Escape && !repeat {
            if self.menu.open {
                if self.menu.escape() {
                    self.resume();
                }
            } else {
                self.menu.open(menu::Page::Pause);
                self.grab(false);
            }
        }
        if code == KeyCode::F7 && !repeat {
            self.menu.open(menu::Page::Seed);
            self.grab(false);
        }
        if code == KeyCode::F6 && !repeat {
            self.set_seed(seed::random());
        }
        // F flies, in Creative only (landing is always allowed).
        if code == KeyCode::KeyF
            && !repeat
            && !self.menu.open
            && (self.mode.mode().can_fly() || self.player.flying())
        {
            self.player.toggle_fly();
        }
        // A double tap of Space toggles flight too, in Creative (Minecraft style).
        if code == KeyCode::Space && !repeat && !self.menu.open {
            let now = std::time::Instant::now();
            let double = self
                .last_space
                .is_some_and(|t| now.duration_since(t).as_secs_f32() < 0.3);
            if double && (self.mode.mode().can_fly() || self.player.flying()) {
                self.player.toggle_fly();
                self.last_space = None;
            } else {
                self.last_space = Some(now);
            }
        }
        if code == KeyCode::KeyG && !repeat && !self.menu.open {
            self.switcher.press(self.mode.mode());
        }
        if code == KeyCode::KeyR && !repeat && !self.menu.open {
            self.player.cycle_view();
        }
        if code == KeyCode::KeyV && !repeat && !self.menu.open {
            let before = self.settings.clone();
            self.settings.vsync = !self.settings.vsync;
            self.apply_settings(&before);
        }
    }

    /// The left mouse button went down. Outside the menu it captures the mouse when free, and breaks the
    /// block under the aim when captured.
    pub(super) fn on_click(&mut self) {
        // The menu takes the click; egui has already handled it. So does the chat box.
        if self.menu.open || self.chat.open {
            return;
        }
        if !self.input.grabbed {
            self.grab(true);
            return;
        }
        // Adventure mode leaves the world as it is: no break.
        if !self.mode.mode().can_break() {
            return;
        }
        let (eye, dir) = self.aim();
        let _ = self.to_world.send(Cmd::Break { eye, dir });
    }

    /// The right mouse button went down. While the mouse is captured it places a block on the aimed face.
    pub(super) fn on_place(&mut self) {
        if self.menu.open || self.chat.open || !self.input.grabbed || !self.mode.mode().can_place()
        {
            return;
        }
        let (eye, dir) = self.aim();
        let _ = self.to_world.send(Cmd::Place { eye, dir });
    }

    /// Where the body's eye is and which way the player faces, as the world thread wants it. This is the
    /// player's own eye, not the camera: in the third-person views the camera is pulled back from it.
    pub(super) fn aim(&self) -> ([f32; 3], [f32; 3]) {
        let f = self.player.forward();
        let e = self.player.body.eye();
        (e, [f.x, f.y, f.z])
    }

    /// Raw mouse motion (`dx`, `dy` in counts). It turns the view only while the mouse is captured.
    pub(super) fn on_look(&mut self, dx: f64, dy: f64) {
        if self.input.grabbed {
            self.player.look(dx, dy, self.settings.mouse_sensitivity);
        }
    }
}
