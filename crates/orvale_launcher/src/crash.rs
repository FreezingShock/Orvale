//! The crash card: when the game stopped with an error, say what happened in plain words, give likely fixes, and offer
//! to copy the full log or open its folder. The words come from `orvale_shell::crash_report`; the game's panic hook
//! writes the files (`orvale_shell::start_error`).
use super::{label, modal_panel};
use crate::process::quiet;
use crate::ui::{self, Style};
use eframe::egui::{self, Id, Order, Rect, Sense, Vec2};
use orvale_shell::crash_report::{self, Explained};
use orvale_shell::{start_error, theme};
use std::path::Path;
use std::process::Command;

/// One crash to show.
pub struct Crash {
    reason: String,
    exit: String,
    explained: Explained,
    /// The full text the "Copy log" button puts on the clipboard.
    log: String,
    /// Set for a moment after Copy, so the button says so.
    copied: bool,
}

impl Crash {
    pub fn new(reason: &str, exit: &str, details: &str) -> Self {
        Crash {
            explained: crash_report::explain(reason, exit),
            log: crash_report::full_log(reason, exit, details),
            reason: reason.trim().to_string(),
            exit: exit.to_string(),
            copied: false,
        }
    }

    /// The reason the game recorded on its last crash, read and deleted, or None when it left nothing.
    pub fn leftover() -> Option<Self> {
        let reason = start_error::take_from(&start_error::path()?)?;
        let details = start_error::log_path().map_or(String::new(), |p| crash_report::read_log(&p));
        Some(Self::new(&reason, "", &details))
    }

    /// The game closed with a non-zero `status`: use the reason it recorded, if any, plus the exit status.
    pub fn from_exit(status: &str) -> Self {
        let (reason, details) = match start_error::path().and_then(|p| start_error::take_from(&p)) {
            Some(reason) => (
                reason,
                start_error::log_path().map_or(String::new(), |p| crash_report::read_log(&p)),
            ),
            None => (String::new(), String::new()),
        };
        Self::new(&reason, status, &details)
    }
}

/// Open `folder` in the system file manager. Errors are ignored: there is nothing useful to tell the player.
pub fn open_folder(folder: &Path) {
    let mut cmd = if cfg!(windows) {
        Command::new("explorer")
    } else if cfg!(target_os = "macos") {
        Command::new("open")
    } else {
        Command::new("xdg-open")
    };
    let _ = quiet(cmd.arg(folder)).spawn();
}

/// Draw the card over the dimmed window while `crash` is set. Closing it (button, backdrop, Escape) clears it.
pub fn show(ctx: &egui::Context, screen: Rect, crash: &mut Option<Crash>) {
    let Some(c) = crash.as_mut() else { return };
    let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    egui::Area::new(Id::unique("crash_dim"))
        .fixed_pos(screen.min)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            ui.interact(screen, Id::unique("crash_dim_hit"), Sense::click());
            ui.painter()
                .rect_filled(screen, 0.0, ui::with_alpha(theme::NIGHT, 0.6));
        });
    let folder = start_error::path().and_then(|p| p.parent().map(Path::to_path_buf));
    let mut copy = false;
    let mut open = false;
    if modal_panel(
        ctx,
        Id::unique("crash_modal"),
        screen,
        1.0,
        "The game stopped",
        |ui, h| {
            ui.label(label(c.explained.headline, 22.0, theme::EMBER));
            ui.add_space(6.0);
            if !c.reason.is_empty() {
                ui.label(label(
                    &crash_report::short_reason(&c.reason, 140),
                    16.0,
                    theme::MUTED,
                ));
            } else if !c.exit.is_empty() {
                ui.label(label(
                    &format!("Exit status: {}", c.exit),
                    16.0,
                    theme::MUTED,
                ));
            }
            ui.add_space(14.0);
            ui.label(label("Things to try", 18.0, theme::CREAM));
            ui.add_space(4.0);
            for fix in &c.explained.fixes {
                ui.horizontal_top(|ui| {
                    ui.label(label("•", 16.0, theme::ROSE));
                    ui.add(egui::Label::new(label(fix, 16.0, theme::CREAM)).wrap());
                });
                ui.add_space(2.0);
            }
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                let text = if c.copied { "Copied" } else { "Copy log" };
                if ui::bevel_button(
                    ui,
                    "crash_copy",
                    text,
                    Vec2::new(150.0, 40.0),
                    Style::Primary,
                    true,
                )
                .clicked()
                {
                    copy = true;
                }
                if ui::bevel_button(
                    ui,
                    "crash_open",
                    "Open log folder",
                    Vec2::new(190.0, 40.0),
                    Style::Secondary,
                    folder.is_some(),
                )
                .clicked()
                {
                    open = true;
                }
                if ui::bevel_button(
                    ui,
                    "crash_close",
                    "Close",
                    Vec2::new(110.0, 40.0),
                    Style::Secondary,
                    true,
                )
                .clicked()
                {
                    close = true;
                }
            });
            ui.add_space(14.0);
            ui.label(label("Full log", 18.0, theme::CREAM));
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .max_height((h - 320.0).max(80.0))
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&c.log)
                                .monospace()
                                .size(12.0)
                                .color(ui::color(theme::MUTED)),
                        )
                        .wrap(),
                    );
                });
        },
    ) {
        close = true;
    }
    if copy {
        ctx.copy_text(c.log.clone());
        c.copied = true;
    }
    if open {
        if let Some(f) = &folder {
            open_folder(f);
        }
    }
    if close {
        *crash = None;
    }
}
