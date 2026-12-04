//! Keys, the mouse and the cursor grab. Everything the player's hands do arrives here, and each
//! control has one place to change: `on_key` for buttons, `on_click` for the mouse buttons, `on_look` for
//! mouse motion, `Input::body` for the movement keys. A new control goes in one of these. The movement and
//! action keys are rebindable (see `keys`); the rest are fixed.
use super::App;
use crate::keys::{self, Action, Map};
use crate::menu;
use crate::seed;
use crate::worker::Cmd;
use glam::Vec3;
use std::collections::HashSet;
use terrane_core::player::Input as BodyInput;
use winit::keyboard::KeyCode;
use winit::window::CursorGrabMode;

/// The keys held down right now, which key each action uses, and whether the mouse is captured for looking
/// around.
#[derive(Default)]
pub(crate) struct Input {
    pub(crate) keys: HashSet<KeyCode>,
    pub(crate) grabbed: bool,
    /// The left mouse button is held down. A held button breaks the aimed block over the block's hardness.
    pub(crate) mouse_left: bool,
    pub(crate) map: Map,
}

impl Input {
    pub(crate) fn held(&self, k: KeyCode) -> bool {
        self.keys.contains(&k)
    }

    /// Whether the key for `action` is held down.
    fn action_held(&self, action: Action) -> bool {
        self.held(self.map.get(action))
    }

    /// The body's input for this frame. Walking moves along the level part of the view and flying along all of
    /// it. The walk keys move; the jump key jumps (again in the air for a double jump, held into a ledge to
    /// mantle) or rises when flying (a double tap toggles flight in Creative); the crouch key slides at a run
    /// and dives in water, and left Ctrl crouches too; the run key sprints on foot. Flying: the crouch key or
    /// left Shift sinks, left Ctrl is the sprint-fly, Tab boosts. Keys may cancel out.
    pub(crate) fn body(&self, fwd: Vec3, right: Vec3, fly: bool) -> BodyInput {
        let along = if fly {
            fwd
        } else {
            Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero()
        };
        let mut wish = Vec3::ZERO;
        if self.action_held(Action::Forward) {
            wish += along;
        }
        if self.action_held(Action::Back) {
            wish -= along;
        }
        if self.action_held(Action::Right) {
            wish += right;
        }
        if self.action_held(Action::Left) {
            wish -= right;
        }
        if fly {
            if self.action_held(Action::Up) {
                wish += Vec3::Y;
            }
            if self.held(KeyCode::ShiftLeft) || self.action_held(Action::Down) {
                wish -= Vec3::Y;
            }
        }
        BodyInput {
            wish: wish.to_array(),
            jump: self.action_held(Action::Up),
            sneak: self.action_held(Action::Down),
            // The run key sprints on foot; while flying it descends and Ctrl is the sprint-fly.
            sprint: if fly {
                self.held(KeyCode::ControlLeft)
            } else {
                self.action_held(Action::Sprint)
            },
            crouch: self.action_held(Action::Down) || self.held(KeyCode::ControlLeft),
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
        // The Controls tab is waiting for a key to bind: this press is that key, and Esc cancels.
        if let Some(index) = self.menu.listening {
            if !repeat {
                self.rebind(index, code);
            }
            return;
        }
        self.input.keys.insert(code);
        // Escape closes the time panel first, then the mode switcher, without opening the pause menu.
        if code == KeyCode::Escape && !repeat && self.sky.panel && !self.menu.open {
            self.toggle_time_panel();
            return;
        }
        if code == KeyCode::KeyY && !repeat && !self.menu.open && !self.chat.open {
            self.toggle_time_panel();
            return;
        }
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
        // The fly key flies, in Creative only (landing is always allowed).
        if code == self.input.map.get(Action::Fly)
            && !repeat
            && !self.menu.open
            && (self.mode.mode().can_fly() || self.player.flying())
        {
            self.player.toggle_fly();
        }
        // A double tap of the jump key toggles flight too, in Creative (Minecraft style).
        if code == self.input.map.get(Action::Up) && !repeat && !self.menu.open {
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
        // M opens the Hearthbook, the central game menu; M again closes it.
        if code == self.input.map.get(Action::Hub) && !repeat {
            if !self.menu.open {
                let key = crate::keys::label(&self.settings.keys[Action::Hub.index()]);
                self.menu.open_hub(key);
                self.grab(false);
                return;
            } else if matches!(
                self.menu.page,
                menu::Page::Hub | menu::Page::HubPage(_) | menu::Page::HubTrack(_)
            ) {
                self.menu.hub_close();
                return;
            }
        }
        if code == KeyCode::KeyG && !repeat && !self.menu.open {
            self.switcher.press(self.mode.mode());
        }
        if code == self.input.map.get(Action::View) && !repeat && !self.menu.open {
            self.player.cycle_view();
        }
        if code == KeyCode::KeyV && !repeat && !self.menu.open {
            let before = self.settings.clone();
            self.settings.vsync = !self.settings.vsync;
            self.apply_settings(&before);
        }
        // The number keys pick the build palette slot (1 cobble, 2 glass). Typing in chat is not a pick.
        if !repeat && !self.menu.open && !self.chat.open {
            let slot = match code {
                KeyCode::Digit1 => Some(0),
                KeyCode::Digit2 => Some(1),
                _ => None,
            };
            if let Some(slot) = slot.filter(|&s| orvale::palette::block(s).is_some()) {
                self.build_slot = slot;
            }
        }
    }

    /// Bind `code` to the action at `index` in `Settings::keys`. A key another action already uses moves to
    /// the action's old key, so no two actions share a key. Esc, and keys that cannot be bound, leave the
    /// Controls tab waiting for another press.
    fn rebind(&mut self, index: usize, code: KeyCode) {
        if code == KeyCode::Escape {
            self.menu.listening = None;
            return;
        }
        let Some(name) = keys::name(code) else { return };
        let before = self.settings.clone();
        let old = std::mem::replace(&mut self.settings.keys[index], name.to_string());
        let other = self
            .settings
            .keys
            .iter()
            .enumerate()
            .position(|(j, k)| j != index && k == name);
        if let Some(j) = other {
            self.settings.keys[j] = old;
        }
        self.menu.listening = None;
        self.apply_settings(&before);
    }

    /// The left mouse button went down. Outside the menu it captures the mouse when free, and breaks the
    /// block under the aim when captured.
    pub(super) fn on_click(&mut self) {
        // The menu takes the click; egui has already handled it. So does the chat box.
        if self.menu.open || self.chat.open || self.sky.panel {
            return;
        }
        if !self.input.grabbed {
            self.grab(true);
            return;
        }
        self.input.mouse_left = true;
        // Creative breaks at once, on the press. The other modes break over time while the button is held (see
        // `update_mining`), and Adventure never breaks.
        if self.mode.mode().instant_break() {
            self.break_aimed();
        }
    }

    /// Send a break for the block under the aim. Adventure never breaks, so nothing is sent there.
    pub(super) fn break_aimed(&mut self) {
        if !self.mode.mode().can_break() {
            return;
        }
        self.character.hand.strike();
        let (eye, dir) = self.aim();
        let _ = self.to_world.send(Cmd::Break { eye, dir });
    }

    /// The right mouse button went down. While the mouse is captured it places a block on the aimed face.
    pub(super) fn on_place(&mut self) {
        if self.menu.open || self.chat.open || !self.input.grabbed || !self.mode.mode().can_place()
        {
            return;
        }
        self.character.hand.strike();
        let (eye, dir) = self.aim();
        let block = self.build_block();
        let _ = self.to_world.send(Cmd::Place { eye, dir, block });
    }

    /// The block the build palette puts down now: the slot the number keys picked (cobble until one is pressed).
    pub(super) fn build_block(&self) -> u8 {
        orvale::palette::block(self.build_slot).unwrap_or(terrane_core::block::Block::Cobble) as u8
    }

    /// Where the body's eye is and which way the player faces, as the world thread wants it. This is the
    /// player's own eye, not the camera: in the third-person views the camera is pulled back from it.
    pub(super) fn aim(&self) -> ([f32; 3], [f32; 3]) {
        let f = self.player.forward();
        let e = self.player.body.eye();
        (e, [f.x, f.y, f.z])
    }

    /// Raw mouse motion (`dx`, `dy` in counts). It turns the view only while the mouse is captured. With
    /// Invert Y on, moving the mouse up looks down.
    pub(super) fn on_look(&mut self, dx: f64, dy: f64) {
        if self.input.grabbed {
            let dy = if self.settings.invert_y { -dy } else { dy };
            self.player.look(dx, dy, self.settings.mouse_sensitivity);
        }
    }
}
