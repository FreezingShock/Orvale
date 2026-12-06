//! The Versions cards: one card per release from `orvale_core::changelog`, newest first. Each card is its own page of the
//! menu morph, so moving between cards uses the same spring fade and grow as the pause menu, and a quick run of
//! presses carries on rather than restarting. The arrow keys move between cards too.
use super::look::{self, color, display};
use super::pause;
use super::widgets::{self, Tone};
use super::{Menu, Page};
use egui::{Context, Key, RichText};
use orvale_core::theme;
use terrane_ui::reveal::{self, Cascade, RISE};

/// The width of a card's panel.
const CARD_WIDTH: f32 = 560.0;
/// The gap between the two step buttons.
const STEP_GAP: f32 = 12.0;

/// One card: the release at `index` in the changelog (0 is the newest).
pub fn page(ctx: &Context, menu: &mut Menu, index: usize, opacity: f32, active: bool) {
    let all = orvale_core::changelog::releases();
    let Some(release) = all.get(index) else {
        return;
    };
    let older = (index + 1 < all.len()).then_some(index + 1);
    let newer = index.checked_sub(1);
    if active {
        let (left, right) = ctx.input(|i| {
            (
                i.key_pressed(Key::ArrowLeft),
                i.key_pressed(Key::ArrowRight),
            )
        });
        if left {
            if let Some(i) = older {
                menu.go(Page::Release(i));
            }
        }
        if right {
            if let Some(i) = newer {
                menu.go(Page::Release(i));
            }
        }
    }
    // The notes scroll inside what is left of the screen, so a long card still fits and Back stays on screen.
    let list_h = (ctx.screen_rect().height() - 400.0).max(120.0);
    // Items: the heading (0), the version and date (1), each note (2 on), the count, the two steps, then Back.
    let notes = release.notes.len();
    let cas = Cascade::new(menu.page_reveal, notes + 6, RISE);
    pause::panel(ctx, "versions_panel", CARD_WIDTH, opacity, active, |ui| {
        reveal::element(ui, cas.at(0), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(display("Versions", theme::SIZE_HEADING, theme::CREAM));
            });
        });
        look::rule(ui, theme::RULE);
        ui.add_space(theme::SPACE_S);
        reveal::element(ui, cas.at(1), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(format!("v{}", release.version))
                        .size(theme::SIZE_HEADING)
                        .color(color(theme::EMBER)),
                );
                ui.label(
                    RichText::new(&release.date)
                        .size(theme::SIZE_CAPTION)
                        .color(color(theme::FAINT)),
                );
                ui.add_space(theme::SPACE_XS);
                ui.label(
                    RichText::new(&release.headline)
                        .size(theme::SIZE_BODY)
                        .color(color(theme::CREAM)),
                );
            });
        });
        ui.add_space(theme::SPACE_S);
        look::rule(ui, theme::RULE);
        ui.add_space(theme::SPACE_S);
        egui::ScrollArea::vertical()
            .max_height(list_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (j, note) in release.notes.iter().enumerate() {
                    reveal::element(ui, cas.at(j + 2), |ui| {
                        ui.horizontal_top(|ui| {
                            ui.label(
                                RichText::new("•")
                                    .size(theme::SIZE_BODY)
                                    .color(color(theme::EMBER)),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(note)
                                        .size(theme::SIZE_BODY)
                                        .color(color(theme::CREAM)),
                                )
                                .wrap(),
                            );
                        });
                    });
                    ui.add_space(theme::SPACE_XS);
                }
            });
        ui.add_space(theme::SPACE_S);
        reveal::element(ui, cas.at(notes + 2), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(format!("{} of {}", index + 1, all.len()))
                        .size(theme::SIZE_CAPTION)
                        .color(color(theme::MUTED)),
                );
            });
        });
        ui.add_space(theme::SPACE_XS);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - STEP_GAP) / 2.0;
            if reveal::element(ui, cas.at(notes + 3), |ui| {
                widgets::button(ui, "Older", Tone::Stone, w, older.is_some(), None).clicked()
            }) {
                if let Some(i) = older {
                    menu.go(Page::Release(i));
                }
            }
            ui.add_space(STEP_GAP);
            if reveal::element(ui, cas.at(notes + 4), |ui| {
                widgets::button(ui, "Newer", Tone::Stone, w, newer.is_some(), None).clicked()
            }) {
                if let Some(i) = newer {
                    menu.go(Page::Release(i));
                }
            }
        });
        ui.add_space(theme::SPACE_S);
        let w = ui.available_width();
        if reveal::element(ui, cas.at(notes + 5), |ui| {
            widgets::button(ui, "Back", Tone::Stone, w, true, None).clicked()
        }) {
            menu.escape();
        }
    });
}
