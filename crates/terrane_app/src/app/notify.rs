//! Notices in the app: the call the game makes to show a toast, the frame that moves and draws the stack,
//! and the capture presets. The rules are in `terrane_core::toast`, the kinds in `orvale_core::notice`, and the
//! drawing in `crate::toast`.
use super::App;
use orvale_core::notice::Kind;
use terrane_core::chat::Kind as ChatKind;

impl App {
    /// Show a notice: a short toast at the top of the screen. `detail` is the longer breakdown. When there is
    /// one, it also goes to the chat, and the toast says so.
    pub(crate) fn notify(&mut self, kind: Kind, text: &str, detail: Option<&str>) {
        let now = self.wave_clock();
        self.notify_at(kind, text, detail, now);
    }

    /// `notify` at a given time on the app's clock. Presets use it to place toasts in the past.
    pub(super) fn notify_at(&mut self, kind: Kind, text: &str, detail: Option<&str>, now: f32) {
        self.notify_tone(kind, kind.tone(), text, detail, now);
    }

    /// `notify_at` with a chosen tone (a level-up in its title's colour).
    fn notify_tone(
        &mut self,
        kind: Kind,
        tone: terrane_core::toast::Tone,
        text: &str,
        detail: Option<&str>,
        now: f32,
    ) {
        self.toasts
            .push(kind.tag(), text, tone, detail.is_some(), now);
        if let Some(detail) = detail {
            self.chat.log.push(ChatKind::System, detail, now);
        }
    }

    /// Notes a first visit to a biome in the player's first-time finds.
    pub(super) fn note_first_biome(&mut self, biome: terrane_core::terrain::Biome) {
        self.profile.hearth.record(
            orvale_core::gameplay::hearth::Find::Biome,
            orvale_core::hub::hearth::biome_key(biome),
        );
    }

    /// Once a second: recompute the Hearth Level, and for each level just gained hand over its items, play the level-up
    /// effects and show the toast (the title and the rewards go in its detail, which also lands in the chat).
    pub(super) fn hearth_tick(&mut self) {
        let now = self.started.elapsed().as_secs_f32();
        if now < self.hearth_next {
            return;
        }
        self.hearth_next = now + 1.0;
        for level in self.profile.sync_hearth() {
            let rewards = self.profile.grant_hearth(level);
            let title = orvale_core::gameplay::hearth::title_of(level).name;
            let lines: Vec<String> = rewards.iter().map(|r| r.line()).collect();
            self.hud.cues.push(orvale_core::sound::Event::XpLevelUp);
            let rgb = orvale_core::gameplay::hearth::title_of(level).rgb;
            let now = self.wave_clock();
            self.notify_tone(
                Kind::LevelUp,
                terrane_core::toast::Tone::Tinted(rgb),
                &format!("Hearth Level {level}"),
                Some(&format!(
                    "Hearth Level {level} ({title}): {}",
                    lines.join(", ")
                )),
                now,
            );
            self.xp_level_fx();
        }
    }

    /// The toasts' clock: move the stack on every frame. It is drawn in the chat's egui pass (`chat_frame`),
    /// which the menus skip, so the stack keeps running while a menu is open but is not drawn until it closes.
    pub(super) fn toast_frame(&mut self) {
        let now = self.wave_clock();
        self.toasts.update(now);
    }

    /// Capture presets. `toast_stack` shows four notices in a row, so the oldest is leaving fast as the newest
    /// arrives. `toast_burst` drops twelve at once, so the cap of three shows.
    pub(super) fn toast_preset(&mut self, name: &str) {
        let base = name.split('+').next().unwrap_or(name);
        if base == "hud_xp" {
            // The XP level-up, through the same stack as every other notice, caught mid-hold.
            let now = self.wave_clock();
            self.toasts = Default::default();
            self.notify_at(Kind::LevelUp, "XP Level 12", None, now - 0.8);
            return;
        }
        if base != "toast_stack" && base != "toast_burst" && base != "hud_full" {
            return;
        }
        let now = self.wave_clock();
        self.toasts = Default::default();
        if base == "toast_stack" || base == "hud_full" {
            self.notify_at(
                Kind::Announcement,
                "Night is coming to Orvale",
                None,
                now - 2.2,
            );
            self.notify_at(
                Kind::LevelUp,
                "Hearth Level 10",
                Some("Hearth Level 10 (Wayfarer): +1 Health, Title: Wayfarer, Emblem: Spark"),
                now - 1.6,
            );
            self.notify_at(
                Kind::Milestone,
                "First cairn built",
                Some("A cairn on the path to the mill. It stays."),
                now - 1.0,
            );
            self.notify_at(
                Kind::ModeChange,
                "Game mode set to Survival",
                None,
                now - 0.25,
            );
        } else {
            for i in 0..12 {
                let kind = [
                    Kind::Announcement,
                    Kind::LevelUp,
                    Kind::Milestone,
                    Kind::ModeChange,
                ][i % 4];
                self.notify_at(
                    kind,
                    &format!("Notice {}", i + 1),
                    None,
                    now - 0.3 + i as f32 * 0.01,
                );
            }
        }
        self.toasts.update(now);
    }
}

/// A collection tier was claimed: its recipe rewards unlock (a repeat does nothing) and the game shows its unlock
/// card (`show` is false in captures, which set the card by hand). The permanent buffs need no step, since they are
/// read from the claimed tiers. A free function over the fields it needs, so the block-break handler can call it
/// while it holds the GPU.
pub(super) fn tier_up_effects<G: crate::game::Game + ?Sized>(
    collections: &mut orvale_core::gameplay::collection::Collections,
    game: &mut G,
    key: &str,
    tier: u32,
    now: f32,
    show: bool,
) {
    use orvale_core::gameplay::collection::{rewards_at, Reward};
    for reward in rewards_at(key, tier as usize - 1) {
        if let Reward::Recipe(r) = reward {
            collections.unlock_recipe(r);
        }
    }
    if show {
        game.tier_up(key, tier, now);
    }
}
