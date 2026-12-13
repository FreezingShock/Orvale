//! Which volume slider a sound follows. Here so the settings file's gains need no sound code;
//! `orvale_core::sound` re-exports it as `sound::Category`.

/// Which volume slider a sound follows: the interface's, or the world's (blocks, feet and the body).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Ui,
    World,
    /// The place's own sound: wind, water, birds, night and caves.
    Ambient,
}
