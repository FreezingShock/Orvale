//! The biome entry card's hooks in the app. The sky's biome sample and the capture presets are handed to the game
//! (`Game::biome_sampled`, `Game::biome_preset`), and the game draws the card (`Game::biome_card_ui`, in `chat_frame`).
//! The rules and the drawing live in the game crate.
use super::App;
use terrane_core::terrain::Biome;

impl App {
    /// One biome sample from the sky's watch. A capture never counts entries: its presets set the card themselves.
    pub(super) fn observe_biome(&mut self, biome: Biome) {
        if self.capture.is_some() {
            return;
        }
        self.note_first_biome(biome);
        let now = self.wave_clock();
        self.game.biome_sampled(biome, now);
    }

    /// Hands a capture preset to the game, which sets the card by hand.
    pub(super) fn biome_preset(&mut self, name: &str) {
        let now = self.wave_clock();
        self.game.biome_preset(name, now);
        self.game.block_info_preset(name, now);
        self.game.info_side_preset(name);
    }

    /// Hands a capture preset for the collection unlock card to the game.
    pub(super) fn tier_card_preset(&mut self, name: &str) {
        let now = self.wave_clock();
        self.game.tier_card_preset(name, now);
    }
}
