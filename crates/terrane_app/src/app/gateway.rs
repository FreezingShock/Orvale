//! The gateway's live state in the app: the hold-to-open wheel, the one standing gateway, its sparks and shape, the
//! cooldown, and the screen wash when it is walked through. The game's content (which slots, their colours, sounds
//! and the toast) is wired in `character.rs`; this file stays generic.
use terrane_core::gateway::{Arms, Gateway};
use terrane_core::particles::Pool;
use terrane_core::radial::Wheel;

/// Seconds the wash takes to rise and to fall when a gateway is walked through.
pub(crate) const WASH_IN: f32 = 0.2;
pub(crate) const WASH_OUT: f32 = 0.4;

/// Whether gateways are drawn and conjured at all (`TERRANE_GATEWAY=0` turns them off for a bench A/B).
pub(crate) fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_GATEWAY").map_or(true, |v| v != "0"))
}

/// `TERRANE_GATEWAY_STEP=<seconds>` moves the wheel and the gateway that much every frame whatever the machine's
/// pace, so a slow headless run can film the conjuring frame by frame.
pub(crate) fn step_override() -> Option<f32> {
    static STEP: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *STEP.get_or_init(|| {
        std::env::var("TERRANE_GATEWAY_STEP")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|s| *s > 0.0)
    })
}

pub(crate) struct GatewayState {
    pub(crate) wheel: Wheel,
    /// The wheel's open share, eased, 0 to 1.
    pub(crate) shown: f32,
    /// The standing gateway and the slot it was opened for.
    pub(crate) live: Option<(Gateway, usize)>,
    /// Sparks (stepped) and the ring and swirl (rebuilt each frame).
    pub(crate) sparks: Pool,
    pub(crate) shape: Pool,
    pub(crate) cooldown: f32,
    /// The HUD Conjure button was clicked: the wheel counts as held until the key is pressed and let go (or it is blocked).
    pub(crate) latched: bool,
    /// Seconds into the walk-through wash, and its colour.
    pub(crate) wash: Option<(f32, [u8; 3])>,
    /// The standing gateway is a fixed one (a dimension's way home), not conjured: no arms, opens and closes by
    /// proximity.
    pub(crate) fixed: bool,
}

impl Default for GatewayState {
    fn default() -> GatewayState {
        GatewayState {
            wheel: Wheel::default(),
            shown: 0.0,
            live: None,
            sparks: Pool::with_cap(1200),
            shape: Pool::with_cap(1600),
            cooldown: 0.0,
            latched: false,
            wash: None,
            fixed: false,
        }
    }
}

impl GatewayState {
    /// The arms' pose while a gateway is being conjured.
    pub(crate) fn arms(&self) -> Option<Arms> {
        if self.fixed {
            return None;
        }
        self.live
            .as_ref()
            .map(|(g, _)| g.arms())
            .filter(|a| a.raise > 0.0)
    }

    /// The wash's strength now, 0 to 1.
    pub(crate) fn wash_alpha(&self) -> f32 {
        self.wash.map_or(0.0, |(t, _)| {
            if t < WASH_IN {
                t / WASH_IN
            } else {
                1.0 - ((t - WASH_IN) / WASH_OUT).min(1.0)
            }
        })
    }

    /// The snap's flash, 0 to 1.
    pub(crate) fn flash(&self) -> f32 {
        self.live.as_ref().map_or(0.0, |(g, _)| g.flash())
    }
}
