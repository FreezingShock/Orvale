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
    pub(super) fn notify_tone(
        &mut self,
        kind: Kind,
        tone: terrane_core::toast::Tone,
        text: &str,
        detail: Option<&str>,
        now: f32,
    ) {
        self.toasts
            .push(kind.tag(), text, tone, detail.is_some(), now);
        // Every notice is in the chat too, as ONE message: the text in its tone's colour, the breakdown below it.
        let mut msg = format!("{}{text}", tone_code(tone));
        if let Some(detail) = detail {
            msg.push_str(&format!("\n    &7{detail}"));
        }
        self.chat.log.push(ChatKind::System, msg, now);
    }

    /// Right-click with a talisman or companion in the selected hotbar slot: it goes into its bag, and a toast says
    /// so with what it adds, or why it did not (`orvale_core::gameplay::quick_equip`). True when the click was
    /// used, equipped or refused; false when the hand holds something else.
    pub(super) fn quick_equip(&mut self) -> bool {
        use orvale_core::gameplay::quick_equip::{quick_equip, Refusal};
        let slot = self.profile.hotbar.selected();
        let keep_hand = !self.mode.mode().stocks_blocks();
        let Some(answer) = quick_equip(&mut self.profile, slot, keep_hand) else {
            return false;
        };
        let now = self.wave_clock();
        match answer {
            Ok(done) => {
                self.hud.cues.push(orvale_core::sound::Event::Equip);
                // A swap says where the old piece went in the chat, so the toast stays short.
                let detail = done.replaced.map(|old| {
                    format!("{} replaced {old}, which is back in your hand.", done.name)
                });
                let text = done.name.to_string();
                let chips: Vec<terrane_core::toast::Chip> = done
                    .deltas
                    .iter()
                    .take(4)
                    .map(|&(stat, diff)| terrane_core::toast::Chip {
                        icon: orvale_core::stats::ICONS
                            .iter()
                            .find(|(s, _)| *s == stat)
                            .map(|(_, code)| code.to_string())
                            .unwrap_or_default(),
                        icon_rgb: orvale_core::stats::colour(stat),
                        text: orvale_core::stats::amount_text(stat, diff),
                        text_rgb: if diff >= 0.0 {
                            orvale_core::chat_palette::Chat::Green.rgb()
                        } else {
                            orvale_core::chat_palette::Chat::Red.rgb()
                        },
                    })
                    .collect();
                self.toasts.push_chips(
                    Kind::Equipped.tag(),
                    &text,
                    Kind::Equipped.tone(),
                    detail.is_some(),
                    chips.clone(),
                    now,
                );
                let mut line = format!("&a&lEQUIPPED &f{}", done.name);
                for c in &chips {
                    use orvale_core::chat_rich::{icon, num};
                    line.push_str(&format!(
                        "\n    {} &f{}",
                        icon(&c.icon, c.icon_rgb),
                        num(&c.text)
                    ));
                }
                if let Some(detail) = &detail {
                    line.push_str(&format!("\n    &7{detail}"));
                }
                self.chat.log.push(ChatKind::System, line, now);
            }
            Err(no) => {
                let text = match no {
                    Refusal::Full {
                        is_companion: false,
                    } => "The Talismans bag is full".to_string(),
                    Refusal::Full { is_companion: true } => {
                        "The Companions pen is full".to_string()
                    }
                    Refusal::Duplicate { name } => format!("{name} is already equipped"),
                    Refusal::Outranked { name, by } => format!("{by} outranks {name}"),
                };
                self.toasts.push(
                    Kind::EquipRefused.tag(),
                    &text,
                    Kind::EquipRefused.tone(),
                    false,
                    now,
                );
            }
        }
        true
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
        let now = crate::app::clock_at(self.started, self.sim_clock);
        if now < self.hearth_next {
            return;
        }
        self.hearth_next = now + 1.0;
        for level in self.profile.sync_hearth() {
            let rewards = self.profile.grant_hearth(level);
            let _ = rewards;
            self.hud.cues.push(orvale_core::sound::Event::XpLevelUp);
            let now = self.wave_clock();
            // The level-up card writes its own rich chat lines (`Unlock::chat_lines`).
            self.game.profile_level_card(level, now);
            self.xp_level_fx();
        }
    }

    /// The toasts' clock: move the stack on every frame. It is drawn in the chat's egui pass (`chat_frame`),
    /// which the menus skip, so the stack keeps running while a menu is open but is not drawn until it closes.
    pub(super) fn toast_frame(&mut self) {
        let now = self.wave_clock();
        self.toasts.update(now);
        for line in self.game.take_chat_lines() {
            self.chat.log.push(ChatKind::System, line, now);
        }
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
        if base == "hud_book_toasts" {
            // The Pack is open with level-up toasts queued: they must stay out of sight until it closes.
            let now = self.wave_clock();
            self.toasts = Default::default();
            self.notify_at(Kind::LevelUp, "Hearth Level 17", None, now - 0.8);
            self.notify_at(Kind::LevelUp, "Hearth Level 18", None, now - 0.6);
            self.toasts.update(now);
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
        match reward {
            Reward::Recipe(r) => {
                collections.unlock_recipe(r);
            }
            Reward::FarmingXp(n) => collections.add_pending_xp(n),
            Reward::Stat { .. } => {}
        }
    }
    if show {
        game.tier_up(key, tier, now);
    }
}

/// The chat colour tag for a toast's tone.
fn tone_code(tone: terrane_core::toast::Tone) -> &'static str {
    use terrane_core::toast::Tone;
    match tone {
        Tone::Plain => "",
        Tone::Gain | Tone::Tinted(_) => "&a",
        Tone::Warn => "&c",
        Tone::Rare => "&d",
    }
}
