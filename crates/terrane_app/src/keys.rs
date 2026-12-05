//! Rebindable keys. The settings file names each key (`key_forward = KeyW`); this module turns those names
//! into winit key codes, and back into names and labels for the Controls tab. Only the keys in `KEYS` can be
//! bound, so every name the file can hold maps to a key the game can see. Esc is never bound: it always opens
//! and closes the menus.
use orvale_core::settings::{Settings, DEFAULT_KEYS};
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
    ("F3", KeyCode::F3),
];

/// The code for a key name, or None for a name that cannot be bound.
pub fn code(name: &str) -> Option<KeyCode> {
    KEYS.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
}

/// The name for a key code, or None for a key that cannot be bound (Esc, function keys and the like).
pub fn name(code: KeyCode) -> Option<&'static str> {
    KEYS.iter().find(|(_, c)| *c == code).map(|(n, _)| *n)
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
    View,
    Fly,
    Hub,
    Info,
}

impl Action {
    pub const ALL: [Action; 11] = [
        Action::Forward,
        Action::Left,
        Action::Back,
        Action::Right,
        Action::Up,
        Action::Down,
        Action::Sprint,
        Action::View,
        Action::Fly,
        Action::Hub,
        Action::Info,
    ];

    /// The row's name on the Controls tab.
    pub fn label(self) -> &'static str {
        match self {
            Action::Forward => "Walk forward",
            Action::Left => "Walk left",
            Action::Back => "Walk back",
            Action::Right => "Walk right",
            Action::Up => "Jump, or fly up",
            Action::Down => "Crouch, or fly down",
            Action::Sprint => "Run",
            Action::View => "Change camera view",
            Action::Fly => "Fly (Creative)",
            Action::Hub => "Open the Hearthbook",
            Action::Info => "Show the debug info (F3)",
        }
    }

    /// Where this action sits in `Settings::keys`.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// The key code each action uses, read from the settings. A name that is not bound-able uses the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Map([KeyCode; 11]);

impl Map {
    pub fn from_settings(s: &Settings) -> Map {
        Map(std::array::from_fn(|i| {
            code(&s.keys[i])
                .unwrap_or_else(|| code(DEFAULT_KEYS[i]).expect("a default key is bindable"))
        }))
    }

    pub fn get(&self, action: Action) -> KeyCode {
        self.0[action.index()]
    }
}

impl Default for Map {
    fn default() -> Map {
        Map::from_settings(&Settings::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orvale_core::settings::KEY_ACTIONS;

    #[test]
    fn every_bindable_key_round_trips_through_its_name() {
        for (n, c) in KEYS {
            assert_eq!(code(n), Some(*c));
            assert_eq!(name(*c), Some(*n));
        }
    }

    #[test]
    fn defaults_are_bindable_and_match_the_old_controls() {
        let m = Map::default();
        assert_eq!(m.get(Action::Forward), KeyCode::KeyW);
        assert_eq!(m.get(Action::Up), KeyCode::Space);
        assert_eq!(m.get(Action::Down), KeyCode::KeyC);
        assert_eq!(m.get(Action::Sprint), KeyCode::ShiftLeft);
        assert_eq!(m.get(Action::View), KeyCode::KeyR);
        assert_eq!(m.get(Action::Fly), KeyCode::KeyF);
    }

    #[test]
    fn labels_read_naturally() {
        assert_eq!(label("KeyW"), "W");
        assert_eq!(label("Digit5"), "5");
        assert_eq!(label("ShiftLeft"), "Shift Left");
        assert_eq!(label("ArrowUp"), "Arrow Up");
        assert_eq!(label("Space"), "Space");
    }

    #[test]
    fn actions_line_up_with_the_settings_file() {
        for (a, name) in Action::ALL.iter().zip(KEY_ACTIONS) {
            assert_eq!(name, KEY_ACTIONS[a.index()]);
        }
    }

    #[test]
    fn unknown_names_fall_back_to_the_default_key() {
        let mut s = Settings::default();
        s.keys[0] = "NotAKey".into();
        assert_eq!(Map::from_settings(&s).get(Action::Forward), KeyCode::KeyW);
    }
}
