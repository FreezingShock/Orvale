//! The Updates screen: every milestone from `orvale_core::updates`, newest first. Each milestone is a themed block with
//! its own accent colour and a code-drawn motif in its header, then its patch tags, each with the changes it carries.
//! The launcher draws the same groups with the same theme (see `orvale_core::updates`), so the two screens match.
use super::icons::{self, Icon};
use super::look::{self, alpha, color, display};
use super::pause;
use super::widgets::Tone;
use super::Menu;
use egui::{Align2, Color32, Context, Painter, Pos2, Rect, RichText, Sense, Shape, Stroke, Vec2};
use orvale_core::patch_notes;
use orvale_core::theme;
use orvale_core::updates::{self, Group};
use terrane_app::targets;
use terrane_ui::reveal::{self, Cascade, RISE};

/// The width of the Updates panel.
const PANEL_WIDTH: f32 = 560.0;
/// The height of a milestone's header row.
const HEADER_H: f32 = 62.0;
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
                ui.label(display("Updates", theme::SIZE_HEADING + 4.0, theme::CREAM));
            });
        });
        reveal::element(ui, cas.at(1), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(latest_line(groups))
                        .size(theme::SIZE_CAPTION)
                        .color(color(theme::MUTED)),
                );
            });
        });
        ui.add_space(theme::SPACE_S);
        look::divider_row(ui);
        ui.add_space(theme::SPACE_S);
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
            icons::lead_button(ui, "Back", Tone::Stone, w, Icon::Back, None).clicked()
        }) {
            menu.escape();
        }
    });
}

/// One milestone: a header that folds its patches away, then each patch with its changes. The newest milestone opens
/// by default, the rest start folded. Same behaviour as the launcher's Update log.
///
/// It is a flat block with its accent down the left, not a glass sheet: a sheet is not clipped by the scroll area, so a
/// long milestone ran out under the panel and Back.
fn milestone(ui: &mut egui::Ui, group: &Group, open: bool) {
    let accent = color(group.theme.accent);
    let id = ui.make_persistent_id(("milestone", group.milestone.clone()));
    let mut state =
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open);
    let slot = ui.painter().add(Shape::Noop);
    let block = ui
        .scope(|ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            if header(ui, group, open, state.openness(ui.ctx())) {
                // Stored here: the body only stores a state that is part way.
                state.toggle(ui);
                state.store(ui.ctx());
            }
            state.show_body_unindented(ui, |ui| {
                egui::Frame::NONE
                    .inner_margin(egui::Margin {
                        left: 18,
                        right: 14,
                        top: 2,
                        bottom: 8,
                    })
                    .show(ui, |ui| patches(ui, group, accent));
            });
        })
        .response
        .rect;
    let edge = Rect::from_min_size(block.min, Vec2::new(3.0, block.height()));
    ui.painter().set(
        slot,
        Shape::Vec(vec![
            Shape::rect_filled(block, theme::CONTROL_RADIUS, alpha(theme::SHADE, 0.38)),
            Shape::rect_filled(edge, 0.0, accent),
        ]),
    );
}

/// The milestone's header row. The whole row folds and unfolds it. Returns the click.
fn header(ui: &mut egui::Ui, group: &Group, newest: bool, openness: f32) -> bool {
    let (row, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), HEADER_H), Sense::click());
    if newest {
        targets::note(ui.ctx(), row, || "newest-milestone".to_string());
    }
    let hot = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hot"), resp.hovered(), 0.12);
    let p = ui.painter();
    p.rect_filled(row, theme::CONTROL_RADIUS, alpha(theme::HAZE, 0.45 * hot));
    let motif = Rect::from_center_size(
        row.left_center() + Vec2::new(18.0 + MOTIF * 0.5, 0.0),
        Vec2::splat(MOTIF),
    );
    paint_glyph(p, motif, group.theme.glyph, color(group.theme.accent));
    let name = match &group.milestone {
        Some(v) => format!("v{v}"),
        None => "Unreleased".to_string(),
    };
    let x = motif.right() + 14.0;
    p.text(
        Pos2::new(x, row.center().y - 11.0),
        Align2::LEFT_CENTER,
        name,
        look::display_font(theme::SIZE_HEADING),
        color(group.theme.accent),
    );
    let changes: usize = group.patches.iter().map(|p| p.changes.len()).sum();
    p.text(
        Pos2::new(x, row.center().y + 14.0),
        Align2::LEFT_CENTER,
        format!(
            "{} · {} {}",
            updates::pretty_date(&group.date),
            changes,
            if changes == 1 { "change" } else { "changes" }
        ),
        look::body_font(theme::SIZE_CAPTION),
        color(theme::MUTED),
    );
    // A chevron that turns from right to down as the block opens.
    let at = row.right_center() - Vec2::new(24.0, 0.0);
    let turn = egui::emath::Rot2::from_angle(openness * std::f32::consts::FRAC_PI_2);
    let points = [(-3.0, -6.0), (3.0, 0.0), (-3.0, 6.0)]
        .map(|(x, y)| at + turn * Vec2::new(x, y))
        .to_vec();
    p.add(Shape::line(
        points,
        Stroke::new(2.0_f32, look::mix(theme::MUTED, theme::EMBER, hot)),
    ));
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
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
