//! The biome entry card in the app: the sky's biome sample feeds the entry rules (`orvale_core::biome_entry`),
//! the card's state lives here, and the capture presets set it by hand. The drawing is in `hud/biome_card.rs`,
//! in the chat's egui pass (`chat_frame`).
use super::App;
use orvale_core::biome_entry::{self, Card};
use terrane_core::terrain::Biome;

impl App {
    /// One biome sample from the sky's watch. A capture never counts entries: its presets set the card themselves.
    pub(super) fn observe_biome(&mut self, biome: Biome) {
        if self.capture.is_some() {
            return;
        }
        let now = self.wave_clock();
        if let Some(biome) = self.biome_entry.observe(biome, now) {
            self.biome_card = Some(Card {
                biome,
                shown_at: now,
            });
        }
    }

    /// Clears the card once its life is over. Runs every frame with the toasts' clock.
    pub(super) fn biome_card_frame(&mut self) {
        let now = self.wave_clock();
        if let Some(card) = self.biome_card {
            if biome_entry::timeline(now - card.shown_at).is_none() {
                self.biome_card = None;
            }
        }
    }

    /// Capture presets. `biome_card` shows a settled card (Autumn woods). `biome_card_enter` shows one a
    /// little under half a second in, so the reveal and the lines are partway out.
    pub(super) fn biome_preset(&mut self, name: &str) {
        let base = name.split('+').next().unwrap_or(name);
        let age = match base {
            "biome_card" => 1.6,
            "biome_card_enter" => 0.42,
            _ => return,
        };
        let now = self.wave_clock();
        self.biome_card = Some(Card {
            biome: Biome::Autumn,
            shown_at: now - age,
        });
    }
}
