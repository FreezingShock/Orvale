//! Keys, the mouse and the cursor grab. Everything the player's hands do arrives here, and each
//! control has one place to change: `on_key` for buttons, `on_click` for the mouse buttons, `on_look` for
//! mouse motion, `Input::body` for the movement keys. A new control goes in one of these. The movement and
//! action keys are rebindable (see `keys`); the rest are fixed.
use super::App;
use crate::keys::{self, Action, Map};
use crate::seed;
use crate::worker::Cmd;
use glam::Vec3;
use std::collections::HashSet;
use terrane_core::player::Input as BodyInput;
use winit::event::MouseScrollDelta;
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
    pub(super) fn action_held(&self, action: Action) -> bool {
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
        // Something that needs the pointer is open (the Pack, a menu, the chat box, the time panel): looking around
        // cannot take it back, whichever of the many closes asked. Taking it with the Pack still open left the
        // Pack showing with the mouse captured, so nothing in it could be clicked.
        let on = on && !self.mouse_needed();
        // Capture mode never grabs, confines, warps or hides the cursor: it must leave the pointer alone.
        if self.capture.is_some() {
            self.input.grabbed = false;
            return;
        }
        // Scripted input is headless too: the flag stands in for the grab, so a click captures as it does in play.
        if self.script.is_some() {
            self.input.grabbed = on;
            return;
        }
        let Some(gpu) = self.gpu.as_mut() else { return };
        if on {
            let _ = gpu
                .window
                .set_cursor_grab(CursorGrabMode::Confined)
                .or_else(|_| gpu.window.set_cursor_grab(CursorGrabMode::Locked));
        } else {
            let _ = gpu.window.set_cursor_grab(CursorGrabMode::None);
            // The pointer was hidden while grabbed, so egui's last position is stale. Forget it.
            gpu.ui.forget_pointer();
        }
        gpu.window.set_cursor_visible(!on);
        self.input.grabbed = on;
    }

    /// True while the Pack, a menu, the chat box or the time panel is open and so needs a free pointer.
    pub(super) fn mouse_needed(&self) -> bool {
        self.hud.pack_open || self.game.menu_open() || self.chat.open || self.sky.panel
    }

    /// A key went down (`pressed`) or up. `repeat` is the OS auto-repeat of a held key.
    pub(super) fn on_key(&mut self, code: KeyCode, pressed: bool, repeat: bool) {
        if !pressed {
            self.input.keys.remove(&code);
            return;
        }
        // The Controls tab is waiting for a key to bind: this press is that key, and Esc cancels.
        if let Some(index) = self.game.listening() {
            if !repeat {
                self.rebind(index, code);
            }
            return;
        }
        // While the crafting search has the keyboard, keys are typed into it and do not play: only Escape acts.
        if (self.hud.craft_open || self.hud.creative_open) && code != KeyCode::Escape {
            self.input.keys.remove(&code);
            return;
        }
        self.input.keys.insert(code);
        // Escape closes the time panel first, then the mode switcher, without opening the pause menu.
        if code == KeyCode::Escape && !repeat && self.sky.panel && !self.game.menu_open() {
            self.toggle_time_panel();
            return;
        }
        if code == KeyCode::KeyY && !repeat && !self.game.menu_open() && !self.chat.open {
            self.toggle_time_panel();
            return;
        }
        // Escape closes the mode switcher first, without opening the pause menu.
        if code == KeyCode::Escape && !repeat && self.switcher.open {
            self.switcher.cancel();
            return;
        }
        if code == KeyCode::Escape && !repeat && self.hud.craft_open {
            self.hud.craft_open = false;
            return;
        }
        if self.hud.pack_open && code == KeyCode::Escape && !repeat {
            // Inside the book, Esc steps back a page first; on its first page it closes the Pack like anywhere else.
            if self.hud.book_open && self.game.book_back() {
                return;
            }
            self.close_pack();
            return;
        }
        if !repeat && !self.game.menu_open() && !self.switcher.open {
            if let Some(key) = digit_key(code) {
                self.profile.hotbar.select(key);
            }
            // Spectator has nothing to pick, carry or drop, so the Pack and Q do nothing there.
            let interact = self.mode.mode().can_interact();
            if code == KeyCode::KeyE && interact {
                self.toggle_pack();
            }
            if code == KeyCode::KeyQ && interact {
                self.drop_selected();
            }
        }
        if code == KeyCode::Escape && !repeat {
            if self.game.menu_open() {
                if self.game.escape() {
                    self.resume();
                }
            } else {
                self.game.open_pause();
                self.grab(false);
            }
        }
        if code == KeyCode::F7 && !repeat {
            self.game.open_seed();
            self.grab(false);
        }
        // The info key (F3 by default, rebindable in Controls) opens and closes the debug panel in the top right.
        if code == self.input.map.get(Action::Info) && !repeat && !self.game.menu_open() {
            self.fps.toggle_expanded();
        }
        if code == KeyCode::F6 && !repeat {
            self.set_seed(seed::random());
        }
        // The fly key flies, in Creative only (landing is always allowed). Spectator is always flying, so F does nothing.
        let mode = self.mode.mode();
        if code == self.input.map.get(Action::Fly)
            && !repeat
            && !self.game.menu_open()
            && !mode.flight_locked()
            && (mode.can_fly() || self.player.flying())
        {
            self.player.toggle_fly();
        }
        // A double tap of the jump key toggles flight too, in Creative (Minecraft style).
        if code == self.input.map.get(Action::Up) && !repeat && !self.game.menu_open() {
            let now = std::time::Instant::now();
            let double = self
                .last_space
                .is_some_and(|t| now.duration_since(t).as_secs_f32() < 0.3);
            if double && !mode.flight_locked() && (mode.can_fly() || self.player.flying()) {
                self.player.toggle_fly();
                self.last_space = None;
            } else {
                self.last_space = Some(now);
            }
        }
        // M opens the Pack on its book (the Hearthbook); with the Pack open it swaps to the book, and M again closes.
        if code == self.input.map.get(Action::Hub) && !repeat && !self.game.menu_open() {
            if self.mode.mode().can_interact() {
                self.toggle_book();
                return;
            }
        }
        // K pins the button stats sidebar open (or lets it slide away again off the pad).
        if code == KeyCode::KeyK && !repeat && !self.game.menu_open() && !self.chat.open {
            self.buttons.pinned = !self.buttons.pinned;
        }
        if code == KeyCode::KeyG && !repeat && !self.game.menu_open() {
            self.switcher.press(self.mode.mode());
        }
        // Spectator is first person only: there is no body for the other views to orbit.
        if code == self.input.map.get(Action::View)
            && !repeat
            && !self.game.menu_open()
            && !self.mode.mode().flight_locked()
        {
            self.player.cycle_view();
        }
        if code == KeyCode::KeyV && !repeat && !self.game.menu_open() {
            let before = self.settings.clone();
            self.settings.vsync = !self.settings.vsync;
            self.apply_settings(&before);
        }
    }

    /// Bind `code` to the action at `index` in `Settings::keys`. A key another action already uses moves to
    /// the action's old key, so no two actions share a key. Esc, and keys that cannot be bound, leave the
    /// Controls tab waiting for another press.
    fn rebind(&mut self, index: usize, code: KeyCode) {
        if code == KeyCode::Escape {
            self.game.set_listening(None);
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
        self.game.set_listening(None);
        self.apply_settings(&before);
    }

    /// The left mouse button went down. Outside the menu it captures the mouse when free, and breaks the
    /// block under the aim when captured.
    pub(super) fn on_click(&mut self) {
        // The menu takes the click; egui has already handled it. So do the chat box, the Pack and the sky panel.
        if self.game.menu_open() || self.chat.open || self.hud.pack_open || self.sky.panel {
            return;
        }
        if !self.input.grabbed {
            self.grab(true);
            return;
        }
        // The button is held from here. `update_mining` breaks the aimed block, and keeps breaking while it is
        // held: over the hardness in Survival, at a steady repeat in Creative. Adventure never breaks.
        self.input.mouse_left = true;
    }

    /// Send a break for the block under the aim. Adventure never breaks, so nothing is sent there.
    pub(super) fn break_aimed(&mut self) {
        if !self.mode.mode().can_break() {
            return;
        }
        self.character.hand.strike();
        let (eye, dir) = self.aim();
        let expect = self.aimed.map(|a| a.block);
        let _ = self.to_world.send(Cmd::Break { eye, dir, expect });
    }

    /// The right mouse button went down. While the mouse is captured it puts the block held in the selected hotbar
    /// key on the aimed face. Empty hands and items that are not blocks place nothing. The stack is used up by one
    /// when the world confirms the block is down (see `frame`), except in Creative, which builds freely.
    pub(super) fn on_place(&mut self) {
        if self.game.menu_open() || self.chat.open || self.hud.pack_open || !self.input.grabbed {
            return;
        }
        // A button under the aim takes the click: it presses, and nothing is placed.
        if self.button_click() || !self.mode.mode().can_place() {
            return;
        }
        let Some((slot, block)) = self.profile.hotbar.held_block(&self.profile.inventory) else {
            return;
        };
        self.character.hand.strike();
        let (eye, dir) = self.aim();
        let slot = self.mode.mode().stocks_blocks().then_some(slot);
        let _ = self.to_world.send(Cmd::Place {
            eye,
            dir,
            block,
            slot,
        });
        // The place sound plays when the world confirms the block is down (see `frame`), not here: a click with
        // nothing in reach sends the swing only.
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

/// The hotbar key a number key picks: 1 to 9 give 0 to 8.
fn digit_key(code: KeyCode) -> Option<usize> {
    Some(match code {
        KeyCode::Digit1 => 0,
        KeyCode::Digit2 => 1,
        KeyCode::Digit3 => 2,
        KeyCode::Digit4 => 3,
        KeyCode::Digit5 => 4,
        KeyCode::Digit6 => 5,
        KeyCode::Digit7 => 6,
        KeyCode::Digit8 => 7,
        KeyCode::Digit9 => 8,
        _ => return None,
    })
}

impl App {
    /// Opens or closes the Pack (E). Open, the mouse is free and clicks go to the Pack.
    /// With the book showing, E turns back to gear and crafting; otherwise it closes the Pack.
    pub(super) fn toggle_pack(&mut self) {
        // In Creative mode E opens the creative window (every item, by id); the Pack's gear face is one of its tabs.
        if self.mode.mode() == orvale_core::mode::GameMode::Creative {
            if let Some(grab) = self.hud.press_creative() {
                self.grab(!grab);
            }
            return;
        }
        if let Some(grab) = self.hud.press_pack() {
            self.grab(!grab);
        }
    }

    /// M: opens the Pack on its book, swaps to the book from gear, or closes the Pack when the book is showing.
    pub(super) fn toggle_book(&mut self) {
        let (grab, reset) = self.hud.press_book();
        if reset {
            self.game.book_reset();
        }
        if let Some(grab) = grab {
            self.grab(!grab);
        }
    }

    /// A click on a HUD button does what its key does. The buttons are not drawn over an open menu, so only the
    /// chat and the switcher (which take their own keys) stop a click here.
    pub(super) fn hud_clicked(&mut self, act: crate::game::HudAct) {
        if self.chat.open || self.switcher.open || self.game.menu_open() {
            return;
        }
        match act {
            crate::game::HudAct::Hub => {
                if self.mode.mode().can_interact() {
                    self.toggle_book();
                }
            }
            crate::game::HudAct::Pack => {
                if self.mode.mode().can_interact() {
                    self.toggle_pack();
                }
            }
            crate::game::HudAct::Pause => {
                self.game.open_pause();
                self.grab(false);
            }
        }
    }

    /// Closes the Pack and takes the mouse back for looking around.
    pub(super) fn close_pack(&mut self) {
        self.hud.shut_pack();
        self.grab(true);
    }

    /// Q drops one unit of what is selected: the Pack's selected bag slot when it is open, otherwise the bag
    /// slot the selected hotbar key points at.
    fn drop_selected(&mut self) {
        let slot = if self.hud.pack_open {
            Some(self.hud.selected)
        } else {
            self.profile.hotbar.binding(self.profile.hotbar.selected())
        };
        let Some(slot) = slot else { return };
        let feet = Vec3::from_array(self.player.body.feet);
        let forward = self.player.forward();
        let now = self.started.elapsed().as_secs_f32();
        let collision = &self.collision;
        self.hud
            .drop_slot(&mut self.profile, slot, feet, forward, now, |spot| {
                super::frame::floor_of(collision, spot)
            });
    }

    /// The scroll wheel moves the hotbar selection one key a notch, in play only.
    pub(super) fn on_scroll(&mut self, delta: MouseScrollDelta) {
        if self.game.menu_open() || self.hud.pack_open {
            return;
        }
        let y = match delta {
            MouseScrollDelta::LineDelta(_, y) => y,
            MouseScrollDelta::PixelDelta(p) => p.y as f32,
        };
        if y != 0.0 {
            self.profile.hotbar.step(if y > 0.0 { -1 } else { 1 });
        }
    }
}
