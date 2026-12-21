//! Rebindable controls. The settings file names each bind (`key_forward = KeyW`, `key_sprint = Ctrl+ShiftLeft`,
//! `key_break = MouseLeft`, `key_hotbar_prev = none`); this module turns those names into bindings and back, and
//! answers the questions the game asks: which action a press or a held key means, and which binds clash.
//! Only the keys in `KEYS` and the mouse buttons in `MouseKey` can be bound. Esc is never bound: it always
//! opens and closes the menus.
//!
//! Matching rules (the same for keys and mouse buttons):
//! - A bind with no modifier fires with Ctrl and Alt released. Shift is ignored unless the bind asks for it,
//!   because Shift is the run key and must not stop E or a digit working.
//! - When two binds match one press, the one with more modifiers wins (Ctrl+1 beats 1).
//! - Held actions (walking, jumping, sprint, breaking) only need their own modifiers held, so holding Ctrl to
//!   crouch still walks.
//! - A conflict is two actions with the very same bind, modifiers included. Ctrl+S and S do not clash.
use orvale_core::settings::{Settings, DEFAULT_KEYS, KEY_ACTIONS};
use std::collections::HashSet;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

/// Every key that can be bound, as its name in the settings file and its code.
pub const KEYS: &[(&str, KeyCode)] = &[
    ("KeyA", KeyCode::KeyA),
    ("KeyB", KeyCode::KeyB),
    ("KeyC", KeyCode::KeyC),
    ("KeyD", KeyCode::KeyD),
    ("KeyE", KeyCode::KeyE),
    ("KeyF", KeyCode::KeyF),
    ("KeyG", KeyCode::KeyG),
    ("KeyH", KeyCode::KeyH),
    ("KeyI", KeyCode::KeyI),
    ("KeyJ", KeyCode::KeyJ),
    ("KeyK", KeyCode::KeyK),
    ("KeyL", KeyCode::KeyL),
    ("KeyM", KeyCode::KeyM),
    ("KeyN", KeyCode::KeyN),
    ("KeyO", KeyCode::KeyO),
    ("KeyP", KeyCode::KeyP),
    ("KeyQ", KeyCode::KeyQ),
    ("KeyR", KeyCode::KeyR),
    ("KeyS", KeyCode::KeyS),
    ("KeyT", KeyCode::KeyT),
    ("KeyU", KeyCode::KeyU),
    ("KeyV", KeyCode::KeyV),
    ("KeyW", KeyCode::KeyW),
    ("KeyX", KeyCode::KeyX),
    ("KeyY", KeyCode::KeyY),
    ("KeyZ", KeyCode::KeyZ),
    ("Digit0", KeyCode::Digit0),
    ("Digit1", KeyCode::Digit1),
    ("Digit2", KeyCode::Digit2),
    ("Digit3", KeyCode::Digit3),
    ("Digit4", KeyCode::Digit4),
    ("Digit5", KeyCode::Digit5),
    ("Digit6", KeyCode::Digit6),
    ("Digit7", KeyCode::Digit7),
    ("Digit8", KeyCode::Digit8),
    ("Digit9", KeyCode::Digit9),
    ("Space", KeyCode::Space),
    ("Tab", KeyCode::Tab),
    ("Enter", KeyCode::Enter),
    ("ShiftLeft", KeyCode::ShiftLeft),
    ("ShiftRight", KeyCode::ShiftRight),
    ("ControlLeft", KeyCode::ControlLeft),
    ("ControlRight", KeyCode::ControlRight),
    ("AltLeft", KeyCode::AltLeft),
    ("AltRight", KeyCode::AltRight),
    ("CapsLock", KeyCode::CapsLock),
    ("ArrowUp", KeyCode::ArrowUp),
    ("ArrowDown", KeyCode::ArrowDown),
    ("ArrowLeft", KeyCode::ArrowLeft),
    ("ArrowRight", KeyCode::ArrowRight),
    ("Home", KeyCode::Home),
    ("End", KeyCode::End),
    ("PageUp", KeyCode::PageUp),
    ("PageDown", KeyCode::PageDown),
    ("Insert", KeyCode::Insert),
    ("Backquote", KeyCode::Backquote),
    ("Minus", KeyCode::Minus),
    ("Equal", KeyCode::Equal),
    ("BracketLeft", KeyCode::BracketLeft),
    ("BracketRight", KeyCode::BracketRight),
    ("Backslash", KeyCode::Backslash),
    ("Semicolon", KeyCode::Semicolon),
    ("Quote", KeyCode::Quote),
    ("Comma", KeyCode::Comma),
    ("Period", KeyCode::Period),
    ("Slash", KeyCode::Slash),
    ("F1", KeyCode::F1),
    ("F2", KeyCode::F2),
    ("F3", KeyCode::F3),
    ("F4", KeyCode::F4),
    ("F5", KeyCode::F5),
    ("F6", KeyCode::F6),
    ("F7", KeyCode::F7),
    ("F8", KeyCode::F8),
    ("F9", KeyCode::F9),
    ("F10", KeyCode::F10),
    ("F11", KeyCode::F11),
    ("F12", KeyCode::F12),
];

/// The mouse buttons that can be bound. Their names in the settings file are `MouseLeft` and so on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseKey {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

impl MouseKey {
    pub const ALL: [MouseKey; 5] = [
        MouseKey::Left,
        MouseKey::Right,
        MouseKey::Middle,
        MouseKey::Back,
        MouseKey::Forward,
    ];

    pub fn name(self) -> &'static str {
        match self {
            MouseKey::Left => "MouseLeft",
            MouseKey::Right => "MouseRight",
            MouseKey::Middle => "MouseMiddle",
            MouseKey::Back => "MouseBack",
            MouseKey::Forward => "MouseForward",
        }
    }

    /// The name on screen: "Left click", "Mouse 4" and so on.
    pub fn label(self) -> &'static str {
        match self {
            MouseKey::Left => "Left click",
            MouseKey::Right => "Right click",
            MouseKey::Middle => "Middle click",
            MouseKey::Back => "Mouse 4",
            MouseKey::Forward => "Mouse 5",
        }
    }

    fn from_name(name: &str) -> Option<MouseKey> {
        MouseKey::ALL.into_iter().find(|m| m.name() == name)
    }
}

/// The bindable mouse button for a window mouse button (the wheel and extra buttons past 5 are not bindable).
pub fn mouse_key(button: MouseButton) -> Option<MouseKey> {
    Some(match button {
        MouseButton::Left => MouseKey::Left,
        MouseButton::Right => MouseKey::Right,
        MouseButton::Middle => MouseKey::Middle,
        MouseButton::Back => MouseKey::Back,
        MouseButton::Forward => MouseKey::Forward,
        MouseButton::Other(_) => return None,
    })
}

/// The modifier keys held with a bind or a press.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

impl Mods {
    pub fn count(self) -> usize {
        self.ctrl as usize + self.shift as usize + self.alt as usize
    }

    /// The modifiers held in a set of pressed keys (left or right, either counts).
    pub fn from_keys(keys: &HashSet<KeyCode>) -> Mods {
        Mods {
            ctrl: keys.contains(&KeyCode::ControlLeft) || keys.contains(&KeyCode::ControlRight),
            shift: keys.contains(&KeyCode::ShiftLeft) || keys.contains(&KeyCode::ShiftRight),
            alt: keys.contains(&KeyCode::AltLeft) || keys.contains(&KeyCode::AltRight),
        }
    }
}

/// The key or mouse button that starts a bind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Key(KeyCode),
    Mouse(MouseKey),
}

/// One bind: a key or mouse button with optional modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bind {
    pub mods: Mods,
    pub input: Input,
}

impl Bind {
    pub fn key(code: KeyCode) -> Bind {
        Bind {
            mods: Mods::default(),
            input: Input::Key(code),
        }
    }

    /// The settings-file text: `Ctrl+Alt+Shift+KeyS`, `MouseLeft`. Modifiers come in Ctrl, Alt, Shift order.
    pub fn to_text(self) -> String {
        let mut out = String::new();
        if self.mods.ctrl {
            out.push_str("Ctrl+");
        }
        if self.mods.alt {
            out.push_str("Alt+");
        }
        if self.mods.shift {
            out.push_str("Shift+");
        }
        match self.input {
            Input::Key(code) => out.push_str(name(code).unwrap_or("none")),
            Input::Mouse(m) => out.push_str(m.name()),
        }
        out
    }

    /// Reads the settings-file text. `none` is an unbound action (`Ok(None)`); anything else that does not
    /// name a bindable key or button is an error.
    pub fn from_text(text: &str) -> Result<Option<Bind>, ()> {
        let text = text.trim();
        if text == "none" {
            return Ok(None);
        }
        let mut mods = Mods::default();
        let mut rest = text;
        loop {
            if let Some(r) = rest.strip_prefix("Ctrl+") {
                mods.ctrl = true;
                rest = r;
            } else if let Some(r) = rest.strip_prefix("Alt+") {
                mods.alt = true;
                rest = r;
            } else if let Some(r) = rest.strip_prefix("Shift+") {
                mods.shift = true;
                rest = r;
            } else {
                break;
            }
        }
        if let Some(m) = MouseKey::from_name(rest) {
            // A mouse bind keeps its modifiers; Ctrl+Left click is a real bind.
            return Ok(Some(Bind {
                mods,
                input: Input::Mouse(m),
            }));
        }
        let code = code(rest).ok_or(())?;
        Ok(Some(Bind {
            mods,
            input: Input::Key(code),
        }))
    }

    /// The label on screen: "Ctrl + S", "Shift + Digit 1" becomes "Shift + 1", "Left click".
    pub fn label(self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.mods.ctrl {
            parts.push("Ctrl".into());
        }
        if self.mods.alt {
            parts.push("Alt".into());
        }
        if self.mods.shift {
            parts.push("Shift".into());
        }
        match self.input {
            Input::Key(code) => parts.push(label(name(code).unwrap_or("none"))),
            Input::Mouse(m) => parts.push(m.label().to_string()),
        }
        parts.join(" + ")
    }
}

/// The code for a key name, or None for a name that cannot be bound.
pub fn code(name: &str) -> Option<KeyCode> {
    KEYS.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
}

/// The name for a key code, or None for a key that cannot be bound (Esc and the like).
pub fn name(code: KeyCode) -> Option<&'static str> {
    KEYS.iter().find(|(_, c)| *c == code).map(|(n, _)| *n)
}

/// The position in `Settings::keys` of the action with this settings-file name (`forward`, `pack`), for checks.
pub fn setting_index(name: &str) -> Option<usize> {
    KEY_ACTIONS.iter().position(|a| *a == name)
}

/// True for Shift, Ctrl and Alt, the keys that only ever add to a bind.
pub fn is_modifier(code: KeyCode) -> bool {
    matches!(
        code,
        KeyCode::ShiftLeft
            | KeyCode::ShiftRight
            | KeyCode::ControlLeft
            | KeyCode::ControlRight
            | KeyCode::AltLeft
            | KeyCode::AltRight
    )
}

/// What a key is called on screen: "W", "5", "Space", "Shift Left", "Arrow Up".
pub fn label(name: &str) -> String {
    if let Some(letter) = name.strip_prefix("Key") {
        return letter.to_string();
    }
    if let Some(digit) = name.strip_prefix("Digit") {
        return digit.to_string();
    }
    // Split a camel-case name at each capital: "ControlLeft" becomes "Control Left".
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if i > 0 && c.is_ascii_uppercase() {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// The sections the Controls tab groups the binds into, in the order they are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Movement,
    Gameplay,
    Inventory,
    Hotbar,
    Interface,
    Chat,
    Camera,
    Debug,
}

impl Section {
    pub const ALL: [Section; 8] = [
        Section::Movement,
        Section::Gameplay,
        Section::Inventory,
        Section::Hotbar,
        Section::Interface,
        Section::Chat,
        Section::Camera,
        Section::Debug,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Section::Movement => "Movement",
            Section::Gameplay => "Gameplay",
            Section::Inventory => "Inventory",
            Section::Hotbar => "Hotbar slots 1 to 9",
            Section::Interface => "Interface and Hearthbook",
            Section::Chat => "Chat",
            Section::Camera => "Camera",
            Section::Debug => "Debug",
        }
    }
}

/// The actions that can be rebound, in the order of `orvale_core::settings::KEY_ACTIONS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Forward,
    Left,
    Back,
    Right,
    Up,
    Down,
    Sprint,
    Fly,
    Break,
    Place,
    Mode,
    Pack,
    Drop,
    HotbarPrev,
    HotbarNext,
    Hotbar1,
    Hotbar2,
    Hotbar3,
    Hotbar4,
    Hotbar5,
    Hotbar6,
    Hotbar7,
    Hotbar8,
    Hotbar9,
    Hub,
    Buttons,
    Time,
    Chat,
    ChatCommand,
    View,
    Info,
    Vsync,
    NewSeed,
    SeedPrompt,
    Map,
    PickBlock,
    HideUi,
    /// The held sword's ability (if it has one).
    SwordAbility,
    /// Held: the gateway wheel; let go on a slot to conjure its gateway.
    Gateway,
}

impl Action {
    pub const ALL: [Action; 39] = [
        Action::Forward,
        Action::Left,
        Action::Back,
        Action::Right,
        Action::Up,
        Action::Down,
        Action::Sprint,
        Action::Fly,
        Action::Break,
        Action::Place,
        Action::Mode,
        Action::Pack,
        Action::Drop,
        Action::HotbarPrev,
        Action::HotbarNext,
        Action::Hotbar1,
        Action::Hotbar2,
        Action::Hotbar3,
        Action::Hotbar4,
        Action::Hotbar5,
        Action::Hotbar6,
        Action::Hotbar7,
        Action::Hotbar8,
        Action::Hotbar9,
        Action::Hub,
        Action::Buttons,
        Action::Time,
        Action::Chat,
        Action::ChatCommand,
        Action::View,
        Action::Info,
        Action::Vsync,
        Action::NewSeed,
        Action::SeedPrompt,
        Action::Map,
        Action::PickBlock,
        Action::HideUi,
        Action::SwordAbility,
        Action::Gateway,
    ];

    /// The section this action is listed under.
    pub fn section(self) -> Section {
        use Action::*;
        match self {
            Forward | Left | Back | Right | Up | Down | Sprint => Section::Movement,
            Fly | Break | Place | Mode | PickBlock | SwordAbility | Gateway => Section::Gameplay,
            Pack | Drop | HotbarPrev | HotbarNext => Section::Inventory,
            Hotbar1 | Hotbar2 | Hotbar3 | Hotbar4 | Hotbar5 | Hotbar6 | Hotbar7 | Hotbar8
            | Hotbar9 => Section::Hotbar,
            Hub | Buttons | Time | Map | HideUi => Section::Interface,
            Chat | ChatCommand => Section::Chat,
            View => Section::Camera,
            Info | Vsync | NewSeed | SeedPrompt => Section::Debug,
        }
    }

    /// The row's name on the Controls tab.
    pub fn label(self) -> &'static str {
        use Action::*;
        match self {
            Forward => "Walk forward",
            Left => "Walk left",
            Back => "Walk back",
            Right => "Walk right",
            Up => "Jump, or fly up",
            Down => "Crouch, or fly down",
            Sprint => "Run",
            Fly => "Fly (Creative)",
            Break => "Break block",
            Place => "Place block",
            Mode => "Mode switcher",
            Pack => "Open the Pack",
            Drop => "Drop the selected item",
            HotbarPrev => "Previous hotbar slot",
            HotbarNext => "Next hotbar slot",
            Hotbar1 => "Hotbar slot 1",
            Hotbar2 => "Hotbar slot 2",
            Hotbar3 => "Hotbar slot 3",
            Hotbar4 => "Hotbar slot 4",
            Hotbar5 => "Hotbar slot 5",
            Hotbar6 => "Hotbar slot 6",
            Hotbar7 => "Hotbar slot 7",
            Hotbar8 => "Hotbar slot 8",
            Hotbar9 => "Hotbar slot 9",
            Hub => "Open the Hearthbook",
            Buttons => "Pin the button sidebar",
            Time => "Time panel",
            Chat => "Open chat",
            ChatCommand => "Open chat with a command",
            View => "Change camera view",
            Info => "Show the debug info (F3)",
            Vsync => "Toggle vsync",
            NewSeed => "New random seed",
            SeedPrompt => "Enter a seed",
            Map => "Open the world map",
            PickBlock => "Pick block (Creative): middle click",
            HideUi => "Hide the HUD (animated)",
            SwordAbility => "Use the sword's ability",
            Gateway => "Gateway wheel (hold)",
        }
    }

    /// Where this action sits in `Settings::keys`.
    pub fn index(self) -> usize {
        self as usize
    }

    /// The hotbar slot (0 to 8) an action selects, if it is one of the nine slot binds.
    pub fn hotbar_slot(self) -> Option<usize> {
        let i = self.index();
        let first = Action::Hotbar1.index();
        (i >= first && i < first + 9).then(|| i - first)
    }
}

/// Every bind, by action. `None` is an unbound action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Map([Option<Bind>; KEY_ACTIONS.len()]);

/// The binds in use now, for painters that show a key (tooltips) without a handle on the input state.
static LIVE: std::sync::RwLock<Option<Map>> = std::sync::RwLock::new(None);

/// The on-screen label of the key bound to `action` right now ("X"), or None when unbound or before start.
pub fn live_label(action: Action) -> Option<String> {
    LIVE.read().ok()?.as_ref()?.bind(action).map(Bind::label)
}

impl Map {
    /// Makes this the map `live_label` reads.
    pub fn publish(&self) {
        if let Ok(mut live) = LIVE.write() {
            *live = Some(self.clone());
        }
    }

    /// The binds in the settings. A name that is not bindable falls back to the action's default.
    pub fn from_settings(s: &Settings) -> Map {
        Map(std::array::from_fn(|i| {
            let text = s.keys.get(i).map(String::as_str).unwrap_or(DEFAULT_KEYS[i]);
            match Bind::from_text(text) {
                Ok(bind) => bind,
                Err(()) => Bind::from_text(DEFAULT_KEYS[i]).ok().flatten(),
            }
        }))
    }

    pub fn bind(&self, action: Action) -> Option<Bind> {
        self.0[action.index()]
    }

    /// The other actions that use exactly this action's bind. Empty when the action is unbound or has no clash.
    pub fn conflicts(&self, action: Action) -> Vec<Action> {
        let Some(bind) = self.bind(action) else {
            return Vec::new();
        };
        Action::ALL
            .into_iter()
            .filter(|other| *other != action && self.bind(*other) == Some(bind))
            .collect()
    }

    /// True when this action's bind is shared with another action.
    pub fn clashes(&self, action: Action) -> bool {
        !self.conflicts(action).is_empty()
    }

    /// The action a key press means, given the modifiers held. The most specific bind wins.
    pub fn key_action(&self, code: KeyCode, held: Mods) -> Option<Action> {
        self.best(held, |b| b.input == Input::Key(code))
    }

    /// Whether a key press throws the item in hand: `Some(false)` for one unit (the Drop bind), `Some(true)` for the
    /// whole stack (the Drop bind with Ctrl added). A bind of its own on that Ctrl combo wins over the whole throw.
    pub fn drop_press(&self, code: KeyCode, held: Mods) -> Option<bool> {
        match self.key_action(code, held) {
            Some(Action::Drop) => Some(false),
            None if held.ctrl => {
                let bare = Mods {
                    ctrl: false,
                    ..held
                };
                (self.key_action(code, bare) == Some(Action::Drop)).then_some(true)
            }
            _ => None,
        }
    }

    /// The action a mouse button press means, given the modifiers held.
    pub fn mouse_action(&self, button: MouseKey, held: Mods) -> Option<Action> {
        self.best(held, |b| b.input == Input::Mouse(button))
    }

    /// The action whose bind is a key currently held down. Modifiers in the bind must be held; extra ones do not
    /// matter, so walking still works with Ctrl or Shift down.
    pub fn held(&self, action: Action, keys: &HashSet<KeyCode>) -> bool {
        let Some(bind) = self.bind(action) else {
            return false;
        };
        let Input::Key(code) = bind.input else {
            return false;
        };
        let held = Mods::from_keys(keys);
        keys.contains(&code)
            && (!bind.mods.ctrl || held.ctrl)
            && (!bind.mods.alt || held.alt)
            && (!bind.mods.shift || held.shift)
    }

    /// The action whose bind passes `hit`, with the modifiers held. The most specific bind wins; ties go to the
    /// earlier action.
    fn best(&self, held: Mods, hit: impl Fn(&Bind) -> bool) -> Option<Action> {
        let mut best: Option<(usize, Action)> = None;
        for action in Action::ALL {
            let Some(bind) = self.bind(action) else {
                continue;
            };
            if !hit(&bind) || !mods_match(bind.mods, held) {
                continue;
            }
            let score = bind.mods.count();
            if best.is_none_or(|(s, _)| score > s) {
                best = Some((score, action));
            }
        }
        best.map(|(_, a)| a)
    }
}

/// Ctrl and Alt must match exactly. Shift must match only when the bind asks for it.
fn mods_match(bind: Mods, held: Mods) -> bool {
    bind.ctrl == held.ctrl && bind.alt == held.alt && (!bind.shift || held.shift)
}

impl Default for Map {
    fn default() -> Map {
        Map::from_settings(&Settings::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(lines: &[(usize, &str)]) -> Map {
        let mut s = Settings::default();
        for (i, text) in lines {
            s.keys[*i] = text.to_string();
        }
        Map::from_settings(&s)
    }

    fn none() -> Mods {
        Mods::default()
    }

    fn ctrl() -> Mods {
        Mods {
            ctrl: true,
            ..Mods::default()
        }
    }

    #[test]
    fn every_bindable_key_round_trips_through_its_name() {
        for (n, c) in KEYS {
            assert_eq!(code(n), Some(*c));
            assert_eq!(name(*c), Some(*n));
        }
    }

    #[test]
    fn defaults_are_the_old_controls_plus_the_new_ones() {
        let m = Map::default();
        assert_eq!(m.bind(Action::Forward), Some(Bind::key(KeyCode::KeyW)));
        assert_eq!(m.bind(Action::Up), Some(Bind::key(KeyCode::Space)));
        assert_eq!(m.bind(Action::Down), Some(Bind::key(KeyCode::KeyC)));
        assert_eq!(m.bind(Action::Sprint), Some(Bind::key(KeyCode::ShiftLeft)));
        assert_eq!(m.bind(Action::View), Some(Bind::key(KeyCode::KeyR)));
        assert_eq!(m.bind(Action::Fly), Some(Bind::key(KeyCode::KeyF)));
        assert_eq!(m.bind(Action::Hotbar1), Some(Bind::key(KeyCode::Digit1)));
        assert_eq!(
            m.bind(Action::Break).unwrap().input,
            Input::Mouse(MouseKey::Left)
        );
        assert_eq!(m.bind(Action::HotbarPrev), None);
        assert!(Map::default().conflicts(Action::Break).is_empty());
    }

    #[test]
    fn a_modifier_chord_round_trips_through_its_text() {
        for text in [
            "Ctrl+KeyS",
            "Ctrl+Alt+Shift+Digit4",
            "Shift+ArrowUp",
            "MouseForward",
            "Ctrl+MouseLeft",
        ] {
            let bind = Bind::from_text(text).unwrap().unwrap();
            assert_eq!(bind.to_text(), text);
        }
        assert_eq!(Bind::from_text("none"), Ok(None));
        assert!(Bind::from_text("Ctrl+Key-!").is_err());
    }

    #[test]
    fn old_settings_files_still_read_the_same_binds() {
        // The file names from before this change: `debug` was the F3 info key, `hub` the Hearthbook.
        let s = Settings::from_text("key_forward = ArrowUp\nkey_debug = F4\nkey_hub = KeyN");
        let m = Map::from_settings(&s);
        assert_eq!(m.bind(Action::Forward), Some(Bind::key(KeyCode::ArrowUp)));
        assert_eq!(m.bind(Action::Info), Some(Bind::key(KeyCode::F4)));
        assert_eq!(m.bind(Action::Hub), Some(Bind::key(KeyCode::KeyN)));
        assert_eq!(
            m.bind(Action::Back),
            Some(Bind::key(KeyCode::KeyS)),
            "untouched actions keep defaults"
        );
    }

    #[test]
    fn a_modifier_bind_does_not_fire_without_its_modifier() {
        let m = map(&[(Action::Hotbar1.index(), "Ctrl+Digit1")]);
        assert_eq!(m.key_action(KeyCode::Digit1, none()), None);
        assert_eq!(m.key_action(KeyCode::Digit1, ctrl()), Some(Action::Hotbar1));
    }

    #[test]
    fn ctrl_with_the_drop_key_throws_the_whole_stack() {
        let m = Map::default();
        assert_eq!(m.drop_press(KeyCode::KeyQ, none()), Some(false));
        assert_eq!(m.drop_press(KeyCode::KeyQ, ctrl()), Some(true));
        assert_eq!(m.drop_press(KeyCode::KeyE, ctrl()), None);
        // Nothing else starts on Ctrl and the Drop key.
        assert_eq!(m.key_action(KeyCode::KeyQ, ctrl()), None);
        // It follows a rebound key.
        let m = map(&[(Action::Drop.index(), "KeyJ")]);
        assert_eq!(m.drop_press(KeyCode::KeyJ, none()), Some(false));
        assert_eq!(m.drop_press(KeyCode::KeyJ, ctrl()), Some(true));
        assert_eq!(m.drop_press(KeyCode::KeyQ, ctrl()), None);
        // A player's own bind on the combo wins, and a Drop bind that has Ctrl in it throws one.
        let m = map(&[(Action::Chat.index(), "Ctrl+KeyQ")]);
        assert_eq!(m.drop_press(KeyCode::KeyQ, ctrl()), None);
        let m = map(&[(Action::Drop.index(), "Ctrl+KeyQ")]);
        assert_eq!(m.drop_press(KeyCode::KeyQ, ctrl()), Some(false));
        assert_eq!(m.drop_press(KeyCode::KeyQ, none()), None);
    }

    #[test]
    fn a_bare_key_still_works_with_shift_held_for_running() {
        let m = Map::default();
        let shift = Mods {
            shift: true,
            ..Mods::default()
        };
        assert_eq!(m.key_action(KeyCode::KeyE, shift), Some(Action::Pack));
    }

    #[test]
    fn the_more_specific_bind_wins() {
        let m = map(&[
            (Action::Pack.index(), "Shift+KeyE"),
            (Action::Hub.index(), "KeyE"),
        ]);
        let shift = Mods {
            shift: true,
            ..Mods::default()
        };
        assert_eq!(m.key_action(KeyCode::KeyE, shift), Some(Action::Pack));
        assert_eq!(m.key_action(KeyCode::KeyE, none()), Some(Action::Hub));
    }

    #[test]
    fn a_conflict_is_the_same_whole_combo() {
        let m = map(&[
            (Action::Chat.index(), "KeyZ"),
            (Action::Pack.index(), "Ctrl+KeyZ"),
        ]);
        assert!(
            m.conflicts(Action::Chat).is_empty(),
            "Z and Ctrl+Z are different combos"
        );
        let m = map(&[
            (Action::Chat.index(), "Ctrl+KeyS"),
            (Action::Pack.index(), "Ctrl+KeyS"),
        ]);
        assert_eq!(m.conflicts(Action::Chat), vec![Action::Pack]);
        assert_eq!(m.conflicts(Action::Pack), vec![Action::Chat]);
    }

    #[test]
    fn unbound_actions_never_clash() {
        let m = map(&[
            (Action::HotbarPrev.index(), "none"),
            (Action::HotbarNext.index(), "none"),
        ]);
        assert!(m.conflicts(Action::HotbarPrev).is_empty());
        assert_eq!(m.key_action(KeyCode::KeyZ, none()), None);
    }

    #[test]
    fn held_movement_ignores_extra_modifiers_but_needs_its_own() {
        let m = Map::default();
        let mut keys = HashSet::new();
        keys.insert(KeyCode::KeyW);
        keys.insert(KeyCode::ControlLeft);
        assert!(m.held(Action::Forward, &keys), "Ctrl does not stop walking");
        let m = map(&[(Action::Forward.index(), "Shift+KeyW")]);
        assert!(!m.held(Action::Forward, &keys), "a Shift bind needs Shift");
    }

    #[test]
    fn rebound_and_unbound_forward_walk_on_their_own_key() {
        // Walk forward is the first action: a bind set to it must replace W, not sit beside it.
        let mut keys = HashSet::new();
        keys.insert(KeyCode::KeyW);
        let w = map(&[]);
        assert!(w.held(Action::Forward, &keys), "W walks by default");

        let ctrl_p = map(&[(Action::Forward.index(), "Ctrl+KeyP")]);
        assert!(
            !ctrl_p.held(Action::Forward, &keys),
            "W stops walking once Forward is Ctrl+P"
        );
        assert_eq!(
            ctrl_p.key_action(KeyCode::KeyW, none()),
            None,
            "W no longer means Forward"
        );
        keys.clear();
        keys.insert(KeyCode::KeyP);
        keys.insert(KeyCode::ControlLeft);
        assert!(ctrl_p.held(Action::Forward, &keys), "Ctrl+P walks");
        assert_eq!(
            ctrl_p.key_action(
                KeyCode::KeyP,
                Mods {
                    ctrl: true,
                    ..none()
                }
            ),
            Some(Action::Forward)
        );

        let unbound = map(&[(Action::Forward.index(), "none")]);
        keys.clear();
        keys.insert(KeyCode::KeyW);
        assert!(
            !unbound.held(Action::Forward, &keys),
            "an unbound Forward does not walk on W"
        );
        assert_eq!(unbound.bind(Action::Forward), None);
        assert_eq!(unbound.key_action(KeyCode::KeyW, none()), None);
    }

    #[test]
    fn mouse_binds_match_with_modifiers() {
        // Pick block defaults to a plain middle click, so it is unbound here to leave the middle button free for Place.
        let m = map(&[
            (Action::Place.index(), "Ctrl+MouseMiddle"),
            (Action::PickBlock.index(), "none"),
        ]);
        assert_eq!(m.mouse_action(MouseKey::Middle, none()), None);
        assert_eq!(
            m.mouse_action(MouseKey::Middle, ctrl()),
            Some(Action::Place)
        );
        assert_eq!(
            m.mouse_action(MouseKey::Right, none()),
            None,
            "right click was moved"
        );
    }

    #[test]
    fn labels_read_naturally() {
        assert_eq!(label("KeyW"), "W");
        assert_eq!(label("Digit5"), "5");
        assert_eq!(label("ShiftLeft"), "Shift Left");
        assert_eq!(label("ArrowUp"), "Arrow Up");
        assert_eq!(label("Space"), "Space");
        assert_eq!(
            Bind::from_text("Ctrl+KeyS").unwrap().unwrap().label(),
            "Ctrl + S"
        );
        assert_eq!(
            Bind::from_text("MouseLeft").unwrap().unwrap().label(),
            "Left click"
        );
    }

    #[test]
    fn actions_line_up_with_the_settings_file() {
        assert_eq!(Action::ALL.len(), KEY_ACTIONS.len());
        for a in Action::ALL {
            assert_eq!(Action::ALL[a.index()], a);
        }
        assert_eq!(KEY_ACTIONS[Action::Info.index()], "debug");
    }

    #[test]
    fn unknown_names_fall_back_to_the_default_key() {
        let mut s = Settings::default();
        s.keys[0] = "NotAKey".into();
        assert_eq!(
            Map::from_settings(&s).bind(Action::Forward),
            Some(Bind::key(KeyCode::KeyW))
        );
    }
}
