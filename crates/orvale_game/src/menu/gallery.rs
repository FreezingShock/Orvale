//! Every control in every state, laid out on one page. Captures use it to check the controls without
//! pointer input (see `preset:gallery`). Nothing here changes a setting.
use super::look::{self, color, display};
use super::widgets::{self, State, Tone};
use egui::{Context, Ui};
use orvale_core::theme;

const STATES: [(&str, State); 4] = [
    ("Rest", State::Rest),
    ("Hover", State::Hover),
    ("Press", State::Press),
    ("Disabled", State::Disabled),
];

/// Which half of the gallery to draw. Each one fits a 720-pixel capture on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Basics,
    Sliders,
}

pub fn show(ctx: &Context, part: Part) {
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::new("gallery page"))
        .fixed_pos(screen.min)
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            ui.set_min_size(screen.size());
            ui.set_max_size(screen.size());
            look::dim(ui.painter(), ui.max_rect(), 0.94);
            ui.add_space(14.0);
            ui.horizontal_top(|ui| {
                ui.add_space(40.0);
                match part {
                    Part::Basics => {
                        ui.vertical(|ui| {
                            ui.set_width(560.0);
                            ui.label(display("Control states", theme::SIZE_HEADING, theme::CREAM));
                            look::rule(ui, theme::RULE);
                            ui.add_space(8.0);
                            buttons(ui);
                            tabs(ui);
                        });
                        ui.add_space(40.0);
                        ui.vertical(|ui| {
                            ui.set_width(560.0);
                            ui.add_space(46.0);
                            switches(ui);
                        });
                    }
                    Part::Sliders => {
                        ui.vertical(|ui| {
                            ui.set_width(560.0);
                            ui.label(display("Sliders", theme::SIZE_HEADING, theme::CREAM));
                            look::rule(ui, theme::RULE);
                            ui.add_space(8.0);
                            sliders(ui);
                        });
                    }
                }
            });
        });
}

fn caption(ui: &mut Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .size(theme::SIZE_CAPTION)
            .color(color(theme::FAINT)),
    );
}

fn buttons(ui: &mut Ui) {
    widgets::heading(ui, "Buttons");
    for (tone, name) in [(Tone::Primary, "Primary"), (Tone::Stone, "Stone")] {
        ui.horizontal(|ui| {
            for (label, state) in STATES {
                ui.vertical(|ui| {
                    caption(ui, &format!("{name}, {label}"));
                    widgets::button(
                        ui,
                        "Resume",
                        tone,
                        128.0,
                        state != State::Disabled,
                        Some(state),
                    );
                });
                ui.add_space(8.0);
            }
        });
        ui.add_space(6.0);
    }
}

fn tabs(ui: &mut Ui) {
    widgets::heading(ui, "Tabs");
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            caption(ui, "Selected");
            ui.set_width(160.0);
            widgets::tab(ui, "Graphics", true, None);
        });
        ui.add_space(12.0);
        ui.vertical(|ui| {
            caption(ui, "Rest");
            ui.set_width(160.0);
            widgets::tab(ui, "Controls", false, None);
        });
        ui.add_space(12.0);
        ui.vertical(|ui| {
            caption(ui, "Hover");
            ui.set_width(160.0);
            widgets::tab(ui, "Controls", false, Some(State::Hover));
        });
    });
}

fn switches(ui: &mut Ui) {
    widgets::heading(ui, "Switches");
    caption(ui, "Off, rest");
    widgets::toggle(ui, "V-sync", &mut false, None);
    caption(ui, "On, rest");
    widgets::toggle(ui, "Fullscreen", &mut true, None);
    caption(ui, "Off, hover");
    widgets::toggle(ui, "Shadows", &mut false, Some(State::Hover));
    caption(ui, "On, hover");
    widgets::toggle(ui, "Water glare", &mut true, Some(State::Hover));
}

fn sliders(ui: &mut Ui) {
    let rows = [
        ("Lowest", 2.0, "2 chunks", None),
        ("Middle", 7.0, "7 chunks", None),
        ("Highest", 12.0, "12 chunks", None),
        ("Hover", 7.0, "7 chunks", Some(State::Hover)),
        ("Dragging", 9.0, "9 chunks", Some(State::Press)),
    ];
    for (name, value, shown, force) in rows {
        caption(ui, name);
        widgets::slider(
            ui,
            "Render distance",
            value,
            (2.0, 12.0),
            Some(1.0),
            shown,
            force,
        );
        ui.add_space(6.0);
    }
}
