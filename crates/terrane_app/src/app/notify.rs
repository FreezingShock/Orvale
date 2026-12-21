//! Notices in the app: the call the game makes to show a toast, the frame that moves and draws the stack,
//! and the capture presets. The rules are in `terrane_core::toast`, the kinds in `orvale_core::notice`, and the
//! drawing in `crate::toast`.
use super::App;
use orvale_core::chat_palette::Chat;
use orvale_core::notice::Kind;
use terrane_core::chat::Kind as ChatKind;
use terrane_core::toast::{Card, Chip};

impl App {
    /// Show a notice: a toast card at the top of the screen. `detail` is the longer breakdown: it shows under
    /// the title, and goes to the chat in full.
    pub(crate) fn notify(&mut self, kind: Kind, text: &str, detail: Option<&str>) {
        let now = self.wave_clock();
        self.notify_at(kind, text, detail, now);
    }

    /// `notify` at a given time on the app's clock. Presets use it to place toasts in the past.
    pub(super) fn notify_at(&mut self, kind: Kind, text: &str, detail: Option<&str>, now: f32) {
        self.notify_styled(kind, kind.glyph(), kind.colour(), text, detail, now);
    }

    /// `notify_at` with a chosen glyph and colour (a game mode's own, a Hold's colour).
    pub(super) fn notify_styled(
        &mut self,
        kind: Kind,
        icon: &str,
        colour: Chat,
        text: &str,
        detail: Option<&str>,
        now: f32,
    ) {
        self.push_toast(kind, icon, colour, text, detail, Vec::new(), now);
        // Every notice is in the chat too, as ONE message: its glyph and title in its colour, the breakdown below.
        let mut msg = format!(
            "{} &{}{text}",
            orvale_core::chat_rich::icon(icon, colour.rgb()),
            colour.code()
        );
        if let Some(detail) = detail {
            msg.push_str(&format!("\n    &7{detail}"));
        }
        self.chat.log.push(ChatKind::System, msg, now);
    }

    /// Put a card on the stack. The chat line is the caller's.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn push_toast(
        &mut self,
        kind: Kind,
        icon: &str,
        colour: Chat,
        text: &str,
        detail: Option<&str>,
        chips: Vec<Chip>,
        now: f32,
    ) {
        let body = detail.map_or_else(Vec::new, |d| {
            orvale_core::notice::wrap(d, crate::toast::BODY_COLS, crate::toast::BODY_LINES)
        });
        self.toasts.push(
            Card {
                tag: kind.tag().to_string(),
                text: text.to_string(),
                height: crate::toast::height(body.len(), !chips.is_empty()),
                body,
                icon: icon.to_string(),
                accent: colour.rgb(),
                chips,
            },
            now,
        );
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
                let chips: Vec<Chip> = done
                    .deltas
                    .iter()
                    .take(4)
                    .map(|&(stat, diff)| Chip {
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
                let kind = Kind::Equipped;
                self.push_toast(
                    kind,
                    kind.glyph(),
                    kind.colour(),
                    &text,
                    detail.as_deref(),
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
                let kind = Kind::EquipRefused;
                self.push_toast(
                    kind,
                    kind.glyph(),
                    kind.colour(),
                    &text,
                    None,
                    Vec::new(),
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

    /// The toasts' clock: move the stack on every frame. It is drawn in the chat's egui pass (`chat_frame`).
    /// While a menu, the Pack or an unlock card covers the screen the stack waits, so no notice is missed.
    pub(super) fn toast_frame(&mut self) {
        let now = self.wave_clock();
        let covered = self.capture.is_none()
            && (self.game.menu_open() || self.hud.pack_open || self.game.tier_card_showing(now));
        if covered {
            self.toasts.wait(now);
        } else {
            self.toasts.update(now);
        }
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
        if base == "toast_cards" || base == "toast_more" || base == "toast_motion" {
            self.toast_gallery(base);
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
            self.mode_toast(orvale_core::mode::GameMode::Survival, now - 0.25);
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

    /// Capture presets for the card styles. `toast_cards`: stat chips, a wrapped warning and a repeat.
    /// `toast_more`: other kinds. `toast_motion`: one leaving, one settled and one still opening.
    fn toast_gallery(&mut self, name: &str) {
        let now = self.wave_clock();
        self.toasts = Default::default();
        if name == "toast_cards" {
            use orvale_core::stats::{amount_text, colour, Stat, ICONS};
            let chips = [
                (Stat::Strength, 5.0),
                (Stat::Speed, 10.0),
                (Stat::Health, 20.0),
            ]
            .map(|(stat, v)| Chip {
                icon: ICONS
                    .iter()
                    .find(|(s, _)| *s == stat)
                    .map(|(_, c)| c.to_string())
                    .unwrap_or_default(),
                icon_rgb: colour(stat),
                text: amount_text(stat, v),
                text_rgb: Chat::Green.rgb(),
            })
            .to_vec();
            let k = Kind::Food;
            self.push_toast(
                k,
                k.glyph(),
                k.colour(),
                "Carrot Cake",
                Some("Buffs for 5 minutes."),
                chips,
                now - 1.6,
            );
            self.notify_at(
                Kind::Warning,
                "Your progress could not be saved",
                Some(
                    "Saving this world failed (disk full). Orvale will keep trying every 30 seconds. Check that \
                     the saves folder is writable and has free space.",
                ),
                now - 1.2,
            );
            for back in [0.9, 0.6] {
                self.notify_at(Kind::LuckyFind, "+1 Bone (40 Magic Find)", None, now - back);
            }
        } else if name == "toast_more" {
            self.notify_at(
                Kind::Defeat,
                "You were knocked out",
                Some("Back at the plaza, with full health. Nothing was lost."),
                now - 1.4,
            );
            self.notify_at(Kind::LevelUp, "XP Level 12", None, now - 1.0);
            self.notify_at(Kind::CantDo, "No arrows to draw", None, now - 0.8);
        } else {
            self.notify_at(
                Kind::Announcement,
                "Night is coming to Orvale",
                None,
                now - 3.17,
            );
            self.notify_at(Kind::Milestone, "First cairn built", None, now - 1.0);
            self.notify_at(Kind::Saved, "World saved again", None, now - 0.14);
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
