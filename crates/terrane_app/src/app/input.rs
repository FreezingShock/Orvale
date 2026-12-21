//! Keys, the mouse and the cursor grab. Everything the player's hands do arrives here, and each
//! control has one place to change: `on_key` for buttons, `on_click` for the mouse buttons, `on_look` for
//! mouse motion, `Input::body` for the movement keys. A new control goes in one of these. The movement and
//! action keys are rebindable (see `keys`); the rest are fixed.
use super::App;
use crate::keys::{self, Action, Bind, Input as KeyInput, Map, Mods, MouseKey};
use crate::seed;
use crate::worker::Cmd;
use glam::Vec3;
use std::collections::HashSet;
use terrane_core::player::Input as BodyInput;
use winit::event::{ElementState, KeyEvent, MouseScrollDelta};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::CursorGrabMode;

/// The keys held down right now, which key each action uses, and whether the mouse is captured for looking
/// around.
#[derive(Default)]
pub(crate) struct Input {
    pub(crate) keys: HashSet<KeyCode>,
    pub(crate) grabbed: bool,
    /// The left mouse button is held down. A held button breaks the aimed block over the block's hardness.
    pub(crate) mouse_left: bool,
    /// The mouse button that is breaking, so releasing that button (and no other) stops it.
    pub(crate) mouse_break: Option<MouseKey>,
    /// A door was swung by the press that is still down, so holding the button swings it once.
    pub(crate) door_held: bool,
    /// A modifier pressed alone on the Controls tab, waiting to see whether a key follows it.
    pub(crate) pending_mod: Option<KeyCode>,
    /// The Pack or Hearthbook key whose press was kept from egui, and when: its auto-repeat and any text an input
    /// method commits for it are kept from egui too, so the letter that opens a window never lands in its search box.
    pub(crate) hidden_press: Option<(KeyCode, std::time::Instant)>,
    pub(crate) map: Map,
}

impl Input {
    pub(crate) fn held(&self, k: KeyCode) -> bool {
        self.keys.contains(&k)
    }

    /// Whether the bind for `action` is held down (see `Map::held` for the modifier rule).
    pub(super) fn action_held(&self, action: Action) -> bool {
        self.map.held(action, &self.keys)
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
            jump_scale: 1.0,
            crisp_stop: true,
            snappy: true,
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
        self.hud.pack_open
            || self.game.menu_open()
            || self.text_box_open()
            || self.sky.panel
            || self.map.full.open
    }

    /// Opens the fullscreen map on the player and frees the mouse for dragging it.
    pub(super) fn open_map(&mut self) {
        self.map.full.open = true;
        self.map.full.follow = true;
        // Held keys would keep walking under the map.
        self.input.keys.clear();
        self.input.mouse_left = false;
        self.input.mouse_break = None;
        self.grab(false);
    }

    /// Closes the fullscreen map and takes the mouse back.
    pub(super) fn close_map(&mut self) {
        self.map.full.open = false;
        self.map.hide(1);
        self.grab(true);
    }

    /// Whether egui must not see this key event: the press that opens or turns the Pack (see `pack_key_press`), the
    /// repeats while that key is held, and nothing else. A release clears the hold.
    pub(super) fn hide_key_from_egui(&mut self, event: &KeyEvent) -> bool {
        let PhysicalKey::Code(code) = event.physical_key else {
            return false;
        };
        if event.state == ElementState::Released {
            if self.input.hidden_press.map(|h| h.0) == Some(code) {
                self.input.hidden_press = None;
            }
            return false;
        }
        if self.pack_key_press(event) {
            self.input.hidden_press = Some((code, std::time::Instant::now()));
            return true;
        }
        event.repeat
            && matches!(self.input.hidden_press, Some((c, at)) if c == code && at.elapsed().as_secs_f32() < 10.0)
    }

    /// Text an input method commits just after a hidden Pack key press belongs to that press: kept from egui too.
    pub(super) fn hide_ime_from_egui(&self) -> bool {
        matches!(self.input.hidden_press, Some((_, at)) if at.elapsed().as_secs_f32() < 0.6)
    }

    /// A key went down (`pressed`) or up. `repeat` is the OS auto-repeat of a held key.
    /// True when this press is the Pack or Hearthbook key and it opens or turns the Pack rather than typing: the
    /// window then hides the press from egui, so the key's letter never lands in the creative search box (Nate,
    /// 10 Dec). Egui still gets every other key, and the press is typed normally while a search has the letters
    /// (the creative search with text, the recipe search, the book's search).
    pub(super) fn pack_key_press(&self, event: &KeyEvent) -> bool {
        let PhysicalKey::Code(code) = event.physical_key else {
            return false;
        };
        if event.state != ElementState::Pressed
            || event.repeat
            || self.text_box_open()
            || self.map.full.open
            || self.game.listening().is_some()
        {
            return false;
        }
        // A text field with the keyboard (the character name, a world name, any menu box) takes every letter, the
        // Pack and Hearthbook keys included: E must type an E there.
        let field = self
            .gpu
            .as_ref()
            .is_some_and(|g| self.game.menu_open() && g.ui.ctx().egui_wants_keyboard_input());
        let typing = self.hud.craft_open
            || (self.hud.creative_open && !self.hud.creative_search.is_empty())
            || (self.hud.book_open && self.hud.menu_typing)
            || field;
        if typing {
            return false;
        }
        let mut keys = self.input.keys.clone();
        keys.insert(code);
        matches!(
            self.input.map.key_action(code, Mods::from_keys(&keys)),
            Some(Action::Pack | Action::Hub)
        )
    }

    pub(super) fn on_key(&mut self, code: KeyCode, pressed: bool, repeat: bool) {
        if !pressed {
            // A modifier pressed alone on the Controls tab binds itself when let go, if no other key came with it.
            if self.input.pending_mod.take() == Some(code) && self.game.listening().is_some() {
                if let Some(index) = self.game.listening() {
                    self.rebind(index, Some(Bind::key(code)));
                }
            }
            self.input.keys.remove(&code);
            return;
        }
        // The Controls tab is waiting for a bind: this press is it. Esc cancels; Backspace or Delete unbinds.
        if let Some(index) = self.game.listening() {
            if repeat {
                return;
            }
            match code {
                KeyCode::Escape => {
                    self.input.pending_mod = None;
                    self.game.set_listening(None);
                }
                KeyCode::Backspace | KeyCode::Delete => {
                    self.input.pending_mod = None;
                    self.rebind(index, None);
                }
                _ if keys::is_modifier(code) => {
                    // Ctrl, Shift or Alt: the next key makes a combo. Let go alone, it binds by itself.
                    self.input.keys.insert(code);
                    self.input.pending_mod = Some(code);
                }
                _ => {
                    let mods = Mods::from_keys(&self.input.keys);
                    self.input.pending_mod = None;
                    if keys::name(code).is_some() {
                        self.rebind(
                            index,
                            Some(Bind {
                                mods,
                                input: KeyInput::Key(code),
                            }),
                        );
                    }
                }
            }
            return;
        }
        // While the crafting search has the keyboard, keys are typed into it and do not play: only Escape acts.
        // Modifiers still count while a menu has the keyboard, so Shift-click works in the creative window. The Pack
        // key still closes the creative window while its search is empty (Nate, 8 Dec): nothing is being typed.
        // The Hearthbook key turns the Pack to the book the same way.
        let pack_closes_creative = self.hud.creative_open
            && self.hud.creative_search.is_empty()
            && matches!(
                self.input
                    .map
                    .key_action(code, Mods::from_keys(&self.input.keys)),
                Some(Action::Pack | Action::Hub)
            );
        // The same while a search box in the book (the recipe viewer's) has the keyboard.
        if (self.hud.craft_open
            || self.hud.creative_open
            || (self.hud.book_open && self.hud.menu_typing))
            && code != KeyCode::Escape
            && !keys::is_modifier(code)
            && !pack_closes_creative
        {
            self.input.keys.remove(&code);
            return;
        }
        self.input.keys.insert(code);
        // What this press means, with the modifiers held. Binds are read from the settings (see `keys`).
        let mods = Mods::from_keys(&self.input.keys);
        let action = self.input.map.key_action(code, mods);
        let is = |a: Action| action == Some(a);
        // The fullscreen map takes every key while it is open: Esc and the map key close it, and its own pan and
        // zoom keys reach it through egui. Nothing else plays.
        if self.map.full.open {
            self.input.keys.remove(&code);
            if !repeat && (code == KeyCode::Escape || is(Action::Map)) {
                self.close_map();
            }
            return;
        }
        // An open talk box takes 1 to 3, Shift and Esc first.
        if !repeat && !self.chat.open && !self.game.menu_open() && self.talk_key(code) {
            return;
        }
        if is(Action::Map)
            && !repeat
            && !self.game.menu_open()
            && !self.chat.open
            && !self.hud.pack_open
            && !self.switcher.open
        {
            self.open_map();
            return;
        }
        // Escape closes the time panel first, then the mode switcher, without opening the pause menu.
        if code == KeyCode::Escape && !repeat && self.sky.panel && !self.game.menu_open() {
            self.toggle_time_panel();
            return;
        }
        if is(Action::Time) && !repeat && !self.game.menu_open() && !self.chat.open {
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
        // With the switcher open the keys steer it: 1 to 4 pick a card, the arrows step, Enter or Space apply at once.
        if self.switcher.open && !repeat {
            let n = self.switcher.count();
            let pick = match code {
                KeyCode::Digit1 | KeyCode::Numpad1 => Some(0),
                KeyCode::Digit2 | KeyCode::Numpad2 => Some(1),
                KeyCode::Digit3 | KeyCode::Numpad3 => Some(2),
                KeyCode::Digit4 | KeyCode::Numpad4 => Some(3),
                _ => None,
            };
            if let Some(k) = pick.filter(|&k| k < n) {
                self.switcher.select(k);
                return;
            }
            match code {
                KeyCode::ArrowRight | KeyCode::ArrowDown => {
                    self.switcher.step_sel(1);
                    return;
                }
                KeyCode::ArrowLeft | KeyCode::ArrowUp => {
                    self.switcher.step_sel(-1);
                    return;
                }
                KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
                    self.switcher.confirm();
                    return;
                }
                _ => {}
            }
        }
        if !repeat && !self.game.menu_open() && !self.switcher.open {
            if let Some(slot) = action.and_then(Action::hotbar_slot) {
                self.profile.hotbar.select(slot);
            }
            if is(Action::HotbarPrev) {
                self.profile.hotbar.step(-1);
            }
            if is(Action::HotbarNext) {
                self.profile.hotbar.step(1);
            }
            // Spectator has nothing to pick, carry or drop, so the Pack and the drop bind do nothing there.
            let interact = self.mode.mode().can_interact();
            if is(Action::Pack) && interact {
                self.toggle_pack();
            }
            if is(Action::Drop) && interact {
                let whole = Mods::from_keys(&self.input.keys).ctrl;
                self.drop_selected(whole);
            }
            if is(Action::SwordAbility) && !self.hud.pack_open && !self.chat.open {
                self.sword_ability();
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
        if is(Action::SeedPrompt) && !repeat {
            self.game.open_seed();
            self.grab(false);
        }
        // The info bind (F3 by default) steps the debug plate in the top left: FPS only, compact, full.
        if is(Action::Info) && !repeat && !self.game.menu_open() {
            self.fps.cycle();
        }
        if is(Action::NewSeed) && !repeat {
            self.set_seed(seed::random());
        }
        // The fly bind flies, in Creative only (landing is always allowed). Spectator is always flying, so it does nothing.
        let mode = self.mode.mode();
        if is(Action::Fly)
            && !repeat
            && !self.game.menu_open()
            && !mode.flight_locked()
            && (mode.can_fly() || self.player.flying())
        {
            self.player.toggle_fly();
        }
        // A double tap of the jump bind toggles flight too, in Creative (Minecraft style).
        if is(Action::Up) && !repeat && !self.game.menu_open() {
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
        // The hide bind (F1 by default) plays the HUD away or back in one move. Only the move is kept: nothing else reacts.
        if is(Action::HideUi) && !repeat {
            self.ui_hidden = !self.ui_hidden;
            self.ui_shown.go(!self.ui_hidden);
        }
        // The Hearthbook bind opens the Pack on its book; with the Pack open it swaps to the book, and again closes.
        if is(Action::Hub) && !repeat && !self.game.menu_open() && self.mode.mode().can_interact() {
            // While a collection unlock card is up, the key answers it: the card goes and the book opens on the
            // Collections (an open book is only turned to them, not closed).
            let now = self.wave_clock();
            if self.game.tier_card_dismiss(now) {
                if !self.hud.book_open {
                    self.toggle_book();
                }
                self.game.book_show_collections();
                return;
            }
            self.toggle_book();
            return;
        }
        // The buttons bind pins the button stats sidebar open (or lets it slide away again off the pad).
        if is(Action::Buttons) && !repeat && !self.game.menu_open() && !self.chat.open {
            self.buttons.pinned = !self.buttons.pinned;
        }
        if is(Action::Mode) && !repeat && !self.game.menu_open() {
            // Shift with the key goes back a card.
            if mods.shift {
                self.switcher.press_back(self.mode.mode());
            } else {
                self.switcher.press(self.mode.mode());
            }
        }
        // Spectator is first person only: there is no body for the other views to orbit.
        if is(Action::View)
            && !repeat
            && !self.game.menu_open()
            && !self.mode.mode().flight_locked()
        {
            self.player.cycle_view();
        }
        if is(Action::Vsync) && !repeat && !self.game.menu_open() {
            let before = self.settings.clone();
            self.settings.vsync = !self.settings.vsync;
            self.apply_settings(&before);
        }
    }

    /// Set the bind of the action at `index` in `Settings::keys`, or clear it (`None`) for an unbound action, and
    /// leave the Controls tab. Nothing is moved: a bind another action also uses is a conflict, which the Controls
    /// tab shows in red, and both actions keep it until one is changed.
    fn rebind(&mut self, index: usize, bind: Option<Bind>) {
        let before = self.settings.clone();
        self.settings.keys[index] = bind.map_or_else(|| "none".to_string(), |b| b.to_text());
        self.game.set_listening(None);
        self.apply_settings(&before);
    }

    /// A mouse button went down. On the Controls tab it becomes that action's bind (the menu keeps the left and
    /// right buttons, which it uses). Outside the menu the left button captures the mouse when free, and the
    /// buttons bound to break and place act while it is captured.
    pub(super) fn on_mouse(&mut self, button: MouseKey) {
        if let Some(index) = self.game.listening() {
            if !matches!(button, MouseKey::Left | MouseKey::Right) {
                let mods = Mods::from_keys(&self.input.keys);
                self.rebind(
                    index,
                    Some(Bind {
                        mods,
                        input: KeyInput::Mouse(button),
                    }),
                );
            }
            return;
        }
        // The menu takes the click; egui has already handled it. So do the chat box, the Pack and the sky panel.
        if self.game.menu_open()
            || self.text_box_open()
            || self.hud.pack_open
            || self.sky.panel
            || self.map.full.open
        {
            return;
        }
        if !self.input.grabbed {
            if button == MouseKey::Left {
                self.grab(true);
            }
            return;
        }
        let mods = Mods::from_keys(&self.input.keys);
        match self.input.map.mouse_action(button, mods) {
            // The button is held from here. `update_mining` breaks the aimed block, and keeps breaking while it is
            // held: over the hardness in Survival, at a steady repeat in Creative. Adventure never breaks.
            Some(Action::Break) => {
                self.input.mouse_left = true;
                self.input.mouse_break = Some(button);
                // The arm swings on the press, at a block or at nothing: a sword's combo, a tool's stroke, a jab.
                self.attack_press();
            }
            Some(Action::Place) => self.on_place(),
            Some(Action::PickBlock) => self.on_pick_block(),
            Some(Action::SwordAbility) => self.sword_ability(),
            _ => {}
        }
    }

    /// A mouse button went up. Releasing the button that breaks stops the breaking.
    pub(super) fn on_mouse_release(&mut self, button: MouseKey) {
        self.input.door_held = false;
        if self.input.mouse_break == Some(button) {
            self.input.mouse_break = None;
            self.input.mouse_left = false;
        }
        if button == MouseKey::Right {
            self.buttons.right_held = false;
            self.character.attack.release_guard();
            self.bow_release();
            self.eat_cancel();
        }
    }

    /// Send a break for the block under the aim. Adventure never breaks, so nothing is sent there.
    pub(super) fn break_aimed(&mut self) {
        if !self.mode.mode().can_break() {
            return;
        }
        // A sword mines with the plain swing; every other hold already swings its own keyed strokes.
        if self.sword_held() {
            self.character.hand.strike();
            self.player.act_strike = true;
        }
        let (eye, dir) = self.aim();
        let expect = self.aimed.map(|a| a.block);
        let sweep = self.sweep_now();
        let _ = self.to_world.send(Cmd::Break {
            eye,
            dir,
            expect,
            sweep,
        });
    }

    /// Creative pick-block (middle click by default): the aimed block goes into the hand, as Minecraft does it. Only
    /// in Creative, and only while the mouse is captured and no menu is open, the same guards as placing.
    pub(super) fn on_pick_block(&mut self) {
        if self.game.menu_open()
            || self.text_box_open()
            || self.hud.pack_open
            || !self.input.grabbed
        {
            return;
        }
        if self.mode.mode().stocks_blocks() {
            return;
        }
        let Some(aimed) = self.aimed else {
            return;
        };
        // Ctrl + pick on a painted banner picks that exact banner.
        if Mods::from_keys(&self.input.keys).ctrl && self.pick_painted(aimed) {
            return;
        }
        self.profile.pick_block(aimed.id);
    }

    /// Whether the crouch key is held with a block in the selected hotbar key: a right-click then builds on the block
    /// aimed at instead of using it.
    pub(super) fn crouching_with_block(&self) -> bool {
        self.input.action_held(Action::Down)
            && self
                .profile
                .hotbar
                .held_block(&self.profile.inventory)
                .is_some()
    }

    /// The right mouse button went down. While the mouse is captured it puts the block held in the selected hotbar
    /// key on the aimed face. Empty hands and items that are not blocks place nothing. The stack is used up by one
    /// when the world confirms the block is down (see `frame`), except in Creative, which builds freely.
    pub(super) fn on_place(&mut self) {
        if self.game.menu_open()
            || self.text_box_open()
            || self.hud.pack_open
            || !self.input.grabbed
        {
            return;
        }
        // A button under the aim takes the click: it presses, and nothing is placed.
        if self.button_click() {
            return;
        }
        // Shears on a sheep under the crosshair shear it.
        if self.creature_use() {
            return;
        }
        // A figure of the crowd under the crosshair answers when spoken to.
        if self.crowd_talk() {
            return;
        }
        // A sign opens its box to be written on.
        if self.use_sign() {
            return;
        }
        // A block with a menu (a crafting table, an anvil, a chest, a furnace) opens it, as a door swings. Crouching with a block in hand
        // places against it instead, so a block can still be built on one.
        if self.mode.mode().can_interact() && !self.crouching_with_block() {
            if let Some((id, cell)) = self.aimed.map(|a| (a.id, a.block)) {
                // A banner opens its own menu (the game's rule, in the sign glue).
                let banner = self.banner_menu(id, cell);
                if let Some(grab) = banner.or_else(|| self.hud.use_block(id, cell)) {
                    self.character.hand.strike();
                    self.player.act_strike = true;
                    if let Some(grab) = grab {
                        self.game.book_reset();
                        self.grab(!grab);
                    }
                    return;
                }
            }
        }
        // A held bag piece (see quick_equip) goes into its bag (not over a door or a bed, which keep their click).
        if !self.aimed.is_some_and(|a| a.swings || a.rests) && self.quick_equip() {
            self.character.hand.strike();
            self.player.act_strike = true;
            return;
        }
        if !self.mode.mode().can_place() {
            return;
        }
        // A door under the aim swings, whatever is held. Every click swings it once, with no timer, so it can be
        // clicked as fast as the player likes.
        if self.aimed.is_some_and(|a| a.swings) {
            // One swing per press: a held button, or a press the system repeats, never swings it again.
            if std::mem::replace(&mut self.input.door_held, true) {
                return;
            }
            // A placed food turned down: three other foods are running, so no slice is cut.
            if self.cake_refused() {
                return;
            }
            self.character.hand.strike();
            self.player.act_strike = true;
            let (eye, dir) = self.aim();
            let _ = self.to_world.send(Cmd::Use {
                eye,
                dir,
                kind: crate::worker::UseKind::Door,
                slot: None,
            });
            return;
        }
        // A flame under the aim (a lit candle), with nothing in the hand, is pinched out (a held candle adds to it).
        if self.aimed.is_some_and(|a| a.snuffs)
            && self
                .profile
                .hotbar
                .selected_stack(&self.profile.inventory)
                .is_none()
        {
            if std::mem::replace(&mut self.input.door_held, true) {
                return;
            }
            self.character.hand.strike();
            self.player.act_strike = true;
            let (eye, dir) = self.aim();
            let _ = self.to_world.send(Cmd::Use {
                eye,
                dir,
                kind: crate::worker::UseKind::Snuff,
                slot: None,
            });
            return;
        }
        // A bed under the aim is rested in, whatever is held: the world answers with what the bed allows, and the
        // game decides whether that is a sleep (see `on_rest` in frame.rs). Asleep, the button does nothing.
        if self.aimed.is_some_and(|a| a.rests) || self.asleep() {
            if std::mem::replace(&mut self.input.door_held, true) || self.asleep() {
                return;
            }
            let (eye, dir) = self.aim();
            let _ = self.to_world.send(Cmd::Use {
                eye,
                dir,
                kind: crate::worker::UseKind::Rest,
                slot: None,
            });
            return;
        }
        // An XP bottle shatters a few blocks ahead and lets its orbs out.
        if self.bottle_use() {
            return;
        }
        // Food is eaten while the button is held.
        if self.eat_press() {
            return;
        }
        // A bow is drawn while the button is held, and looses on release.
        if self.bow_press() {
            return;
        }
        // A fishing rod casts, and reels the cast line in.
        if self.fishing_press() {
            return;
        }
        // A sword raises its guard while the button is held, and places nothing.
        if self.guard_press() {
            return;
        }
        // A held bucket or till tool works on the cell the aim meets, instead of putting a block down.
        if let Some((slot, kind)) = self.held_use() {
            // A scoop needs room in the bag for the water bucket, or the water would be lost.
            if kind == crate::worker::UseKind::Scoop && self.profile.inventory.free_slots() == 0 {
                return;
            }
            self.character.hand.strike();
            self.player.act_strike = true;
            let (eye, dir) = self.aim();
            // Only a bucket is used up (survival); a tool keeps its durability in the bag.
            let slot = (kind != crate::worker::UseKind::Till && self.mode.mode().stocks_blocks())
                .then_some(slot);
            let _ = self.to_world.send(Cmd::Use {
                eye,
                dir,
                kind,
                slot,
            });
            self.wide_sow(eye, dir, kind, slot);
            return;
        }
        let Some((slot, block)) = self.profile.hotbar.held_block(&self.profile.inventory) else {
            return;
        };
        self.character.hand.strike();
        self.player.act_strike = true;
        let (eye, dir) = self.aim();
        let slot = self.mode.mode().stocks_blocks().then_some(slot);
        let sneak = Mods::from_keys(&self.input.keys).shift || self.input.action_held(Action::Down);
        let _ = self.to_world.send(Cmd::Place {
            eye,
            dir,
            block,
            slot,
            sneak,
        });
        // The place sound plays when the world confirms the block is down (see `frame`), not here: a click with
        // nothing in reach sends the swing only.
    }

    /// Wide Sow: a till or a sowing also works the cell on each side, as the same aim moved one block over. A seed is
    /// only sent where the stack has one for it.
    fn wide_sow(
        &mut self,
        eye: [f32; 3],
        dir: [f32; 3],
        kind: crate::worker::UseKind,
        slot: Option<usize>,
    ) {
        use crate::worker::UseKind;
        use orvale_core::gameplay::inventory::Stack;
        use orvale_core::perks::{self, Perk};
        if !matches!(kind, UseKind::Till | UseKind::Plant(_))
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
        // The gateway wheel takes the mouse while it is open: the view holds still and the drag picks a slot.
        if self.gateway.wheel.open {
            let k = (0.6 * self.settings.mouse_sensitivity).clamp(0.2, 3.0);
            self.gateway.wheel.drag(
                dx as f32 * k,
                dy as f32 * k,
                1.15 * super::character::WHEEL_RADIUS,
            );
            return;
        }
        if self.input.grabbed {
            let dy = if self.settings.invert_y { -dy } else { dy };
            if self.settings.smooth_look {
                self.player
                    .queue_look(dx, dy, self.settings.mouse_sensitivity);
            } else {
                self.player.look(dx, dy, self.settings.mouse_sensitivity);
            }
        }
    }
}

impl App {
    /// Opens or closes the Pack (E). Open, the mouse is free and clicks go to the Pack.
    /// With the book showing, E turns back to gear and crafting; otherwise it closes the Pack.
    pub(super) fn toggle_pack(&mut self) {
        // In Creative mode E opens the creative window; the Pack's gear face is one of its tabs.
        if self.mode.mode().is_creative() {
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
        if self.text_box_open() || self.switcher.open || self.game.menu_open() {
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
            // The Sack of Sacks: the book, turned to it (opened first when it is not showing).
            crate::game::HudAct::Sacks => {
                if self.mode.mode().can_interact() {
                    if !(self.hud.pack_open && self.hud.face == crate::hud::Face::Book) {
                        self.toggle_book();
                    }
                    self.game.book_open_sacks();
                }
            }
            crate::game::HudAct::Pause => {
                self.game.open_pause();
                self.grab(false);
            }
            crate::game::HudAct::Map => self.open_map(),
            // The wheel opens as if the key were held; the key (or Esc) then lets go and picks.
            crate::game::HudAct::Conjure => {
                if self.mode.mode().can_interact() {
                    self.gateway.latched = true;
                    self.grab(true);
                }
            }
            crate::game::HudAct::Mode => self.switcher.press(self.mode.mode()),
        }
    }

    /// Closes the Pack and takes the mouse back for looking around.
    pub(super) fn close_pack(&mut self) {
        self.hud.shut_pack();
        self.grab(true);
    }

    /// Q throws one unit (Ctrl+Q the whole stack) of what is selected out of the hand, along the look direction: the Pack's selected bag slot
    /// when it is open, otherwise the bag slot the selected hotbar key points at.
    fn drop_selected(&mut self, whole: bool) {
        let slot = if self.hud.pack_open {
            Some(self.hud.selected)
        } else {
            self.profile.hotbar.binding(self.profile.hotbar.selected())
        };
        let Some(slot) = slot else { return };
        let eye = self.player.pos;
        let look = self.player.forward();
        let now = crate::app::clock_at(self.started, self.sim_clock);
        let collision = &self.collision;
        let solid = |x, y, z| collision.solid_at(x, y, z);
        let floor = |spot| super::frame::floor_of(collision, spot);
        if whole {
            self.hud
                .throw_slot_all(&mut self.profile, slot, eye, look, now, solid, floor);
        } else {
            self.hud
                .throw_slot(&mut self.profile, slot, eye, look, now, solid, floor);
        }
    }

    /// Throws every stack the Pack let go of this frame, whole, as Ctrl+Q does.
    pub(super) fn throw_released(&mut self) {
        let eye = self.player.pos;
        let look = self.player.forward();
        let now = crate::app::clock_at(self.started, self.sim_clock);
        let collision = &self.collision;
        for stack in std::mem::take(&mut self.hud.throw_out) {
            self.hud.throw_stack(
                stack,
                0,
                eye,
                look,
                now,
                |x, y, z| collision.solid_at(x, y, z),
                |spot| super::frame::floor_of(collision, spot),
            );
        }
    }

    /// The scroll wheel moves the hotbar selection one key a notch, in play only.
    pub(super) fn on_scroll(&mut self, delta: MouseScrollDelta) {
        let y = match delta {
            MouseScrollDelta::LineDelta(_, y) => y,
            MouseScrollDelta::PixelDelta(p) => p.y as f32,
        };
        // The open switcher steps a card a notch: up or left goes back, down or right goes forward.
        if self.switcher.open && y != 0.0 {
            self.switcher.step_sel(if y < 0.0 { 1 } else { -1 });
            return;
        }
        // The open world map zooms with the wheel: a pixel delta (trackpads) counts about 40 pixels a notch.
        if self.map.full.open {
            self.map.full.wheel += match delta {
                MouseScrollDelta::LineDelta(..) => y,
                MouseScrollDelta::PixelDelta(_) => y / 40.0,
            };
            return;
        }
        // With the chat's suggestion list showing, the wheel moves the list: one row a notch up or down. A pixel
        // delta (a trackpad) counts about 40 pixels a notch, as the map's zoom does.
        if self.chat.open && y != 0.0 {
            let rows = self.chat.suggestions().len();
            if rows > 0 {
                let notches = match delta {
                    MouseScrollDelta::LineDelta(..) => y,
                    MouseScrollDelta::PixelDelta(_) => y / 40.0,
                };
                self.chat
                    .typing
                    .scroll_selection(-(notches.round() as i32), rows);
                return;
            }
        }
        if self.game.menu_open() || self.hud.pack_open {
            return;
        }
        if y != 0.0 {
            self.profile.hotbar.step(if y > 0.0 { -1 } else { 1 });
        }
    }
}
