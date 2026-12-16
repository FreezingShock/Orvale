//! The Updates screen: every milestone from `orvale_core::updates`, newest first. Each milestone is a themed block with
//! its own accent colour and a code-drawn motif in its header, then its patch tags, each with the changes it carries.
//! The launcher draws the same groups with the same theme (see `orvale_core::updates`), so the two screens match.
use super::look::{self, color, display};
use super::pause;
use super::widgets::{self, Tone};
use super::Menu;
use egui::{Color32, Context, Painter, Pos2, Rect, RichText, Sense, Shape, Stroke, Vec2};
use orvale_core::patch_notes;
use orvale_core::theme;
use orvale_core::updates::{self, Group};
use terrane_ui::reveal::{self, Cascade, RISE};

/// The width of the Updates panel.
const PANEL_WIDTH: f32 = 560.0;
/// The side of a milestone's motif.
const MOTIF: f32 = 42.0;

/// The Updates screen over the title or pause menu.
pub fn page(ctx: &Context, menu: &mut Menu, opacity: f32, active: bool) {
    let groups = updates::bundled();
    // The list scrolls inside what is left of the screen, so Back stays on screen.
    let list_h = (ctx.content_rect().height() - 330.0).max(160.0);
    let cas = Cascade::new(menu.page_reveal, 3, RISE);
    pause::panel(ctx, "updates_panel", PANEL_WIDTH, opacity, active, |ui| {
        reveal::element(ui, cas.at(0), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(display("Updates", theme::SIZE_HEADING, theme::CREAM));
            });
        });
        look::rule(ui, theme::RULE);
        ui.add_space(theme::SPACE_XS);
        reveal::element(ui, cas.at(1), |ui| {
            ui.label(
                RichText::new(latest_line(groups))
                    .size(theme::SIZE_CAPTION)
                    .color(color(theme::FAINT)),
            );
        });
        ui.add_space(theme::SPACE_XS);
        terrane_app::menu::scroll::area(
            ui,
            egui::Id::unique("versions_list"),
            list_h,
            terrane_app::menu::scroll::NOTCH_PX,
            &super::scroll_look(),
            |ui| {
                for (i, group) in groups.iter().enumerate() {
                    milestone(ui, group, i == 0);
                    ui.add_space(theme::SPACE_S);
                }
            },
        );
        ui.add_space(theme::SPACE_S);
        let w = ui.available_width();
        if reveal::element(ui, cas.at(2), |ui| {
            widgets::button(ui, "Back", Tone::Stone, w, true, None).clicked()
        }) {
            menu.escape();
        }
    });
}

/// One milestone: a header that folds its patches away, then each patch with its changes. The newest milestone opens
/// by default, the rest start folded. Same behaviour as the launcher's Update log.
fn milestone(ui: &mut egui::Ui, group: &Group, open: bool) {
    let accent = color(group.theme.accent);
    let id = ui.make_persistent_id(("milestone", group.milestone.clone()));
    let w = ui.available_width();
    look::panel_frame(ui, w, 12.0, |ui| {
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open)
            .show_header(ui, |ui| header(ui, group))
            .body(|ui| patches(ui, group, accent));
    });
    ui.add_space(theme::SPACE_XS);
    look::rule(ui, theme::RULE);
}

fn header(ui: &mut egui::Ui, group: &Group) {
    let accent = color(group.theme.accent);
    ui.horizontal_top(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(MOTIF), Sense::hover());
        paint_glyph(ui.painter(), rect, group.theme.glyph, accent);
        ui.add_space(theme::SPACE_S);
        ui.vertical(|ui| {
            let name = match &group.milestone {
                Some(v) => format!("v{v}"),
                None => "Unreleased".to_string(),
            };
            ui.label(display(&name, theme::SIZE_HEADING, group.theme.accent));
            ui.label(
                RichText::new(&group.headline)
                    .size(theme::SIZE_BODY)
                    .color(color(theme::CREAM)),
            );
            let changes: usize = group.patches.iter().map(|p| p.changes.len()).sum();
            ui.label(
                RichText::new(format!(
                    "{} · {} · {} {}",
                    group.date,
                    group.theme.name,
                    changes,
                    if changes == 1 { "change" } else { "changes" }
                ))
                .size(theme::SIZE_CAPTION)
                .color(color(theme::FAINT)),
            );
        });
    });
}

fn patches(ui: &mut egui::Ui, group: &Group, accent: Color32) {
    ui.add_space(theme::SPACE_XS);
    for patch in &group.patches {
        // An untagged patch sits under the Unreleased header already, so it gets no label of its own.
        if let Some(v) = &patch.version {
            ui.label(display(
                &format!("v{v}"),
                theme::SIZE_BODY,
                patch_accent(group),
            ));
        }
        let notes = patch_notes::bundled_static();
        for (commit, line) in patch.changes.iter().flat_map(|c| {
            patch_notes::lines(&c.title, &c.hash, notes)
                .into_iter()
                .map(move |l| (c, l))
        }) {
            ui.horizontal_top(|ui| {
                ui.label(RichText::new("•").size(theme::SIZE_BODY).color(accent));
                ui.vertical(|ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(&line)
                                .size(theme::SIZE_BODY)
                                .color(color(theme::CREAM)),
                        )
                        .wrap(),
                    );
                    let pr = commit
                        .pr
                        .map(|n| format!("  ·  PR#{n}"))
                        .unwrap_or_default();
                    ui.label(
                        RichText::new(format!("{}{pr}", commit.hash))
                            .size(theme::SIZE_CAPTION)
                            .color(color(theme::FAINT)),
                    );
                });
            });
            ui.add_space(theme::SPACE_XS);
        }
        ui.add_space(theme::SPACE_XS);
    }
}

/// Paint the release's Orvale glyph into `rect` in one colour with a hard drop shadow, in runs so no seams show.
fn paint_glyph(painter: &Painter, rect: Rect, code: &str, c: Color32) {
    let cell = rect.width() / 14.0;
    let glyph = orvale_core::glyphs::glyph(code);
    for (pass, tint) in [(1.0_f32, color(theme::SHADE)), (0.0, c)] {
        let off = Vec2::splat(pass * cell);
        for (y, row) in glyph.iter().enumerate() {
            let b = row.as_bytes();
            let mut x = 0;
            while x < 14 {
                if b[x] != b'X' {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < 14 && b[x] == b'X' {
                    x += 1;
                }
                painter.rect_filled(
                    Rect::from_min_max(
                        rect.min + off + Vec2::new(start as f32 * cell, y as f32 * cell),
                        rect.min + off + Vec2::new(x as f32 * cell, (y + 1) as f32 * cell),
                    ),
                    0.0,
                    tint,
                );
            }
        }
    }
}

/// The caption under the title: the newest update's time, then the rule of the list.
fn latest_line(groups: &[Group]) -> String {
    match updates::latest(groups) {
        Some(_) => "Newest first. Works offline.".to_string(),
        None => "No update history yet.".to_string(),
    }
}

/// The accent for a milestone's patch labels, as a theme colour.
fn patch_accent(group: &Group) -> theme::Rgb {
    group.theme.accent
}
