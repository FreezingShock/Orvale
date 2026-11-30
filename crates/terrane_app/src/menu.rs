//! The pause menu (Esc) and the seed prompt (F7), drawn with egui over the frozen world.
//! Labels, sliders and fields come from egui; the look comes from `orvale::theme`.
//! The app acts on what `show` returns: it owns the world, the window and the settings file.
use egui::{
    Align2, Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Key, RichText, Vec2,
};
use orvale::settings::Settings;
use orvale::theme;
use std::sync::Arc;

/// Which screen of the menu is showing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Page {
    #[default]
    Main,
    Settings,
    Seed,
}

/// What the player asked for this frame. Setting changes are not here: `show` writes them into
/// the `Settings` it was given, and the app notices the difference.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Resume,
    /// Use the typed text as the seed (blank means random).
    UseSeed(String),
    RandomSeed,
    SaveAndQuit,
}

#[derive(Default)]
pub struct Menu {
    pub open: bool,
    pub page: Page,
    /// The seed field's text while the seed page is open.
    pub seed_text: String,
    focus_seed: bool,
}

impl Menu {
    /// Open the menu on `page`. Opening the seed page clears the field and puts the cursor in it.
    pub fn open(&mut self, page: Page) {
        self.open = true;
        self.page = page;
        if page == Page::Seed {
            self.seed_text.clear();
            self.focus_seed = true;
        }
    }

    pub fn close(&mut self) {
        self.open = false;
        self.page = Page::Main;
    }

    /// Esc inside the menu: step back a page, or close the menu from the main page.
    /// Returns true when the menu closed.
    pub fn escape(&mut self) -> bool {
        match self.page {
            Page::Main => {
                self.close();
                true
            }
            _ => {
                self.page = Page::Main;
                false
            }
        }
    }

    fn go(&mut self, page: Page) {
        self.page = page;
        if page == Page::Seed {
            self.seed_text.clear();
            self.focus_seed = true;
        }
    }
}

fn color(c: theme::Rgb) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Fonts and colours from the Farcairn look. Call once, when the UI is made.
pub fn apply_look(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "marcellus".into(),
        Arc::new(FontData::from_static(theme::FONT_DISPLAY)),
    );
    fonts.font_data.insert(
        "spectral".into(),
        Arc::new(FontData::from_static(theme::FONT_TEXT)),
    );
    fonts.font_data.insert(
        "spectral-bold".into(),
        Arc::new(FontData::from_static(theme::FONT_TEXT_BOLD)),
    );
    fonts
        .families
        .insert(FontFamily::Name("display".into()), vec!["marcellus".into()]);
    let text = fonts.families.entry(FontFamily::Proportional).or_default();
    text.insert(0, "spectral".into());
    text.insert(1, "spectral-bold".into());
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = color(theme::NIGHT);
    // Text fields sit in the night colour, not egui's black.
    visuals.extreme_bg_color = color(theme::NIGHT);
    visuals.window_fill = color(theme::PANEL);
    visuals.override_text_color = Some(color(theme::CREAM));
    visuals.selection.bg_fill = color(theme::EMBER);
    visuals.selection.stroke.color = color(theme::NIGHT);
    visuals.widgets.noninteractive.bg_stroke.color = color(theme::RULE);
    visuals.widgets.inactive.bg_fill = color(theme::DUSK);
    visuals.widgets.inactive.weak_bg_fill = color(theme::DUSK);
    visuals.widgets.hovered.bg_fill = color(theme::HAZE);
    visuals.widgets.hovered.weak_bg_fill = color(theme::HAZE);
    visuals.widgets.active.bg_fill = color(theme::EMBER_SOFT);
    visuals.widgets.active.weak_bg_fill = color(theme::EMBER_SOFT);
    visuals.widgets.inactive.fg_stroke.color = color(theme::MUTED);
    ctx.set_visuals(visuals);
}

/// The cairn mark (see `theme::CAIRN`) inside a square.
fn draw_cairn(painter: &egui::Painter, rect: egui::Rect) {
    let unit = rect.width() / 8.0;
    for (x, y, w, h, c) in theme::CAIRN {
        let min = rect.min + Vec2::new(x as f32 * unit, y as f32 * unit);
        let block = egui::Rect::from_min_size(min, Vec2::new(w as f32 * unit, h as f32 * unit));
        painter.rect_filled(block.shrink(unit * 0.06), 0.0, color(c));
    }
}

fn display(text: &str, size: f32, c: theme::Rgb) -> RichText {
    RichText::new(text)
        .font(FontId::new(size, FontFamily::Name("display".into())))
        .color(color(c))
}

fn button(ui: &mut egui::Ui, label: &str) -> bool {
    ui.add_sized(
        [ui.available_width(), 42.0],
        egui::Button::new(display(label, 19.0, theme::CREAM)).fill(color(theme::DUSK)),
    )
    .clicked()
}

/// Draw the menu for this frame and return what the player asked for.
/// `settings` is changed in place by the sliders and boxes; the app saves and applies it.
pub fn show(ctx: &Context, menu: &mut Menu, settings: &mut Settings, seed: u64) -> Vec<Act> {
    let mut acts = Vec::new();
    // Dim the frozen world behind the panel.
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(Color32::from_rgba_unmultiplied(0x1E, 0x22, 0x33, 205)))
        .show(ctx, |_| {});

    egui::Window::new("pause")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size([380.0, 0.0])
        .frame(
            egui::Frame::window(&ctx.style())
                .fill(color(theme::PANEL))
                .stroke(egui::Stroke::new(1.0_f32, color(theme::RULE)))
                .inner_margin(egui::Margin::same(22)),
        )
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(56.0), egui::Sense::hover());
                draw_cairn(ui.painter(), rect);
                ui.label(display("Orvale", 30.0, theme::EMBER));
                ui.label(
                    RichText::new(theme::TAGLINE)
                        .italics()
                        .color(color(theme::FAINT)),
                );
                ui.add_space(14.0);
            });
            match menu.page {
                Page::Main => {
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(format!("Seed {seed}")).color(color(theme::FAINT)));
                    });
                    ui.add_space(10.0);
                    if button(ui, "Resume") {
                        acts.push(Act::Resume);
                    }
                    ui.add_space(6.0);
                    if button(ui, "Settings") {
                        menu.go(Page::Settings);
                    }
                    ui.add_space(6.0);
                    if button(ui, "Change seed") {
                        menu.go(Page::Seed);
                    }
                    ui.add_space(6.0);
                    if button(ui, "Save and quit") {
                        acts.push(Act::SaveAndQuit);
                    }
                }
                Page::Settings => {
                    settings_page(ui, settings);
                    ui.add_space(10.0);
                    if button(ui, "Done") {
                        menu.go(Page::Main);
                    }
                }
                Page::Seed => {
                    ui.label(
                        RichText::new(
                            "Type a number or some words. Leave it empty for a random world.",
                        )
                        .color(color(theme::MUTED)),
                    );
                    ui.add_space(8.0);
                    let field = ui.add_sized(
                        [ui.available_width(), 34.0],
                        egui::TextEdit::singleline(&mut menu.seed_text)
                            .hint_text("Seed")
                            .font(FontId::new(18.0, FontFamily::Proportional)),
                    );
                    if menu.focus_seed {
                        field.request_focus();
                        menu.focus_seed = false;
                    }
                    let entered = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    ui.add_space(10.0);
                    if button(ui, "Use this seed") || entered {
                        acts.push(Act::UseSeed(menu.seed_text.clone()));
                    }
                    ui.add_space(6.0);
                    if button(ui, "Random seed") {
                        acts.push(Act::RandomSeed);
                    }
                    ui.add_space(6.0);
                    if button(ui, "Back") {
                        menu.go(Page::Main);
                    }
                }
            }
        });
    acts
}

fn settings_page(ui: &mut egui::Ui, s: &mut Settings) {
    ui.label(display("Graphics", 20.0, theme::EMBER));
    ui.add_space(4.0);
    ui.add(
        egui::Slider::new(&mut s.view_distance, 2..=12)
            .step_by(2.0)
            .text("Render distance (chunks)"),
    );
    ui.add(egui::Slider::new(&mut s.detail_levels, 3..=6).text("Detail levels"));
    ui.add(egui::Slider::new(&mut s.fov_deg, 40.0..=90.0).text("Field of view"));
    ui.checkbox(&mut s.vsync, "V-sync");
    ui.checkbox(&mut s.fullscreen, "Fullscreen");
    ui.add_space(10.0);
    ui.label(display("Controls", 20.0, theme::EMBER));
    ui.add_space(4.0);
    ui.add(egui::Slider::new(&mut s.mouse_sensitivity, 0.25..=3.0).text("Mouse sensitivity"));
    // Keep every value inside the range the game can draw.
    *s = s.clone().clamped();
}
