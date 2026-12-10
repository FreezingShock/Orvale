//! The options page: a column of tabs (Graphics, Sound, Controls, Interface) down the left, and the settings
//! of the chosen tab on the right. Opened from the title screen or the pause menu; Back or Esc returns to
//! where it was opened from.
use super::liquid;
use super::look::body_font;
use super::look::{self, color, display};
use super::search::Hit;
use super::widgets::{self, Tone};
use super::{Menu, Tab};
use egui::{Align, Context, Layout, Margin, RichText, Stroke, Ui};
use orvale_core::settings::{Settings, DEFAULT_KEYS};
use orvale_core::theme;
use std::cell::Cell;
use terrane_app::keys::{Action, Map, Section};
use terrane_app::map::draw::Frame;
use terrane_ui::reveal::{self, Beat, Cascade, RISE};

/// The row the search just jumped to, and how long ago, in seconds.
#[derive(Clone, Copy)]
struct Focus<'a> {
    label: Option<&'a str>,
    age: f32,
}

/// How long a jumped-to row glows: full for a moment, then fading.
pub const GLOW_SECS: f32 = 2.4;

impl Focus<'_> {
    /// The glow strength (0 to 1) if this row is the one jumped to.
    fn is(&self, label: &str) -> Option<f32> {
        (self.label == Some(label))
            .then(|| (1.0 - (self.age - 0.5) / (GLOW_SECS - 0.5)).clamp(0.0, 1.0))
    }
}

/// The items of one options tab in reading order (its heading, then each row). `next` hands out the next item's beat,
/// so the rows come in one after another as the tab is chosen.
struct Rows<'a> {
    cas: Cascade,
    n: Cell<usize>,
    focus: &'a Focus<'a>,
}

impl<'a> Rows<'a> {
    fn new(p: f32, count: usize, focus: &'a Focus<'a>) -> Rows<'a> {
        Rows {
            cas: Cascade::new(p, count, RISE),
            n: Cell::new(0),
            focus,
        }
    }

    /// One row, named `label` (the same text the search lists it by). It comes in on its beat, and when the search
    /// has just jumped to it, it scrolls into view and glows for a moment.
    fn row<R>(&self, ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
        let beat = self.next();
        let lit = self.focus.is(label);
        let slot = ui.painter().add(egui::Shape::Noop);
        let out = ui.scope(|ui| reveal::element(ui, beat, add));
        if let Some(glow) = lit {
            let rect = out.response.rect.expand2(egui::vec2(8.0, 2.0));
            if self.focus.age < 0.4 {
                ui.scroll_to_rect(rect, Some(Align::Center));
            }
            ui.painter().set(
                slot,
                egui::Shape::rect_filled(
                    rect,
                    theme::CONTROL_RADIUS,
                    look::alpha(theme::EMBER, 0.20 * glow),
                ),
            );
            ui.painter().rect_stroke(
                rect,
                theme::CONTROL_RADIUS,
                Stroke::new(1.0_f32, look::alpha(theme::EMBER, 0.8 * glow)),
                egui::StrokeKind::Inside,
            );
        }
        out.inner
    }

    fn next(&self) -> Beat {
        let i = self.n.get();
        self.n.set(i + 1);
        self.cas.at(i)
    }
}

/// Width of the tab column.
const RAIL: f32 = 200.0;
/// The page is at most this wide, centred.
const PAGE_WIDTH: f32 = 820.0;
/// The space between the page frame and its content.
const PAGE_PAD: f32 = 28.0;
/// The header row (the mark and its rule) and the gap under it.
const HEADER_HEIGHT: f32 = 56.0 + 1.0 + 16.0 + 4.0;
/// Width of the key buttons on the Controls tab.
/// Width of the search bar in the header.
const SEARCH_WIDTH: f32 = 300.0;
const KEY_WIDTH: f32 = 170.0;
/// Width of the Reset and Unbind buttons beside a bind.
const SMALL_WIDTH: f32 = 84.0;

/// The options page, drawn as one layer of the pause morph (see `pause::show`), so it fades and grows in and out
/// with the other pages. `opacity` fades it and `active` says whether it takes input. The dimmed world behind it is
/// drawn by the morph too.
pub fn page(ctx: &Context, menu: &mut Menu, s: &mut Settings, opacity: f32, active: bool) {
    let screen = ctx.content_rect();
    let width = PAGE_WIDTH.min(screen.width() - 64.0);
    let page =
        egui::Rect::from_center_size(screen.center(), egui::vec2(width, screen.height() - 64.0));
    // The search: every setting the page has, matched against what is typed. A hit jumps to its tab and row.
    let hits = menu.search.results(&catalogue(s));
    let searching = menu.search.active();
    let now = ctx.input(|i| i.time);
    let glow_label = match &mut menu.focus {
        Some((label, since)) => {
            if since.is_nan() {
                *since = now;
            }
            let age = (now - *since) as f32;
            (age <= GLOW_SECS).then(|| (label.clone(), age))
        }
        None => None,
    };
    match &glow_label {
        Some(_) => ctx.request_repaint(),
        None => menu.focus = None,
    }
    let focus = Focus {
        label: glow_label.as_ref().map(|(l, _)| l.as_str()),
        age: glow_label.as_ref().map_or(0.0, |(_, a)| *a),
    };
    let shown = egui::Area::new(egui::Id::unique("options_page"))
        .fixed_pos(page.min)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            // Nothing on this page may draw outside the panel, so the page is clipped to it.
            ui.set_clip_rect(page);
            ui.multiply_opacity(opacity);
            if !active {
                ui.disable();
            }
            if liquid::on(ui.ctx()) {
                // The settings sit on one glass sheet, so the text stays readable over the blur.
                liquid::sheet(ui.ctx(), page);
            } else {
                // A raised stone page: stepped shadow, face and double frame, under the content.
                ui.painter().extend(look::panel_shapes(page));
            }
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(page.shrink(PAGE_PAD)),
                |ui| {
                    // Everything below the header stays inside the panel: the rail and the scrolling settings are capped to it.
                    let body_h = page.shrink(PAGE_PAD).height() - HEADER_HEIGHT;
                    let enter =
                        reveal::element(ui, Cascade::new(menu.page_reveal, 1, RISE).at(0), |ui| {
                            header(ui, menu, hits.len())
                        });
                    if enter {
                        if let Some(hit) = hits.get(menu.search.selected).cloned() {
                            jump(menu, &hit);
                        }
                    }
                    ui.add_space(16.0);
                    ui.horizontal_top(|ui| {
                        // The rail ends at the panel's inner edge: the page padding on each side and the header are taken off.
                        ui.allocate_ui(egui::vec2(RAIL, body_h), |ui| {
                            rail(ui, menu, menu.page_reveal);
                        });
                        ui.add_space(28.0);
                        ui.vertical(|ui| {
                            let tab = menu.tab;
                            // The tab's own reveal runs on top of the page's: its rows come in when the tab is chosen.
                            let tab_p = menu.page_reveal.min(menu.tab_reveal.linear());
                            // Each tab keeps its own scroll: a tab chosen again starts from its own offset.
                            terrane_app::menu::scroll::area(
                                ui,
                                egui::Id::unique(("options_tab", tab as u8)),
                                body_h,
                                terrane_app::menu::scroll::NOTCH_PX,
                                &super::scroll_look(),
                                |ui| {
                                    if searching {
                                        results_pane(ui, menu, &hits);
                                        return;
                                    }
                                    match tab {
                                        Tab::Graphics => graphics(ui, s, tab_p, focus),
                                        Tab::Sound => sound(ui, s, tab_p, focus),
                                        Tab::Controls => controls(ui, s, menu, tab_p, focus),
                                        Tab::Interface => interface(ui, s, tab_p, focus),
                                    }
                                },
                            );
                        });
                    });
                },
            );
        });
    // Scale about the screen's centre, as the pause panels do (see `pause::panel`).
    let (_, scale) = liquid::layer(ctx);
    ctx.set_transform_layer(
        shown.response.layer_id,
        egui::emath::TSTransform::new(screen.center().to_vec2() * (1.0 - scale), scale),
    );
    ctx.move_to_top(shown.response.layer_id);
}

/// The header: the mark, the title and, on the right, the search bar. Returns true when Enter was pressed in the bar.
fn header(ui: &mut Ui, menu: &mut Menu, count: usize) -> bool {
    let enter = ui.horizontal(|ui| {
        // 56 px is the size where the cairn draws its detailed form, the same mark as the title screen.
        let (mark, _) = ui.allocate_exact_size(egui::vec2(56.0, 56.0), egui::Sense::hover());
        look::logo_mark(ui.painter(), mark);
        ui.add_space(8.0);
        ui.label(display("OPTIONS", theme::SIZE_HEADING, theme::CREAM));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            menu.search.bar(ui, SEARCH_WIDTH, count).enter
        })
        .inner
    });
    look::rule(ui, theme::RULE);
    enter.inner
}

/// The tabs, stacked one under another down the left, with Back at the bottom.
fn rail(ui: &mut Ui, menu: &mut Menu, p: f32) {
    // The tabs and Back come in one after another, as the page opens (items 1 to 5; the header is 0).
    let cas = Cascade::new(p, 6, RISE);
    ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
        ui.set_width(RAIL);
        for (k, (label, tab)) in [
            ("Graphics", Tab::Graphics),
            ("Sound", Tab::Sound),
            ("Controls", Tab::Controls),
            ("Interface", Tab::Interface),
        ]
        .into_iter()
        .enumerate()
        {
            let current = menu.tab == tab;
            if reveal::element(ui, cas.at(k + 1), |ui| {
                widgets::tab(ui, label, current, None)
            }) {
                menu.search.clear();
                menu.set_tab(tab);
            }
            ui.add_space(4.0);
        }
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            if reveal::element(ui, cas.at(5), |ui| {
                widgets::button(ui, "Back", Tone::Stone, RAIL, true, None).clicked()
            }) {
                menu.escape();
            }
        });
    });
}

fn graphics(ui: &mut Ui, s: &mut Settings, p: f32, focus: Focus) {
    let rows = Rows::new(p, 12, &focus);
    rows.row(ui, "Graphics", |ui| widgets::heading(ui, "Graphics"));
    if let Some(v) = rows.row(ui, "Render distance", |ui| {
        widgets::slider(
            ui,
            "Render distance",
            s.view_distance as f64,
            (2.0, 12.0),
            Some(2.0),
            &format!("{} chunks", s.view_distance),
            None,
        )
    }) {
        s.view_distance = v.round() as i32;
    }
    ui.add_space(10.0);
    if let Some(v) = rows.row(ui, "Detail levels", |ui| {
        widgets::slider(
            ui,
            "Detail levels",
            s.detail_levels as f64,
            (3.0, 6.0),
            Some(1.0),
            &format!("{}", s.detail_levels),
            None,
        )
    }) {
        s.detail_levels = v.round() as u8;
    }
    ui.add_space(10.0);
    if let Some(v) = rows.row(ui, "Field of view", |ui| {
        widgets::slider(
            ui,
            "Field of view",
            s.fov_deg as f64,
            (40.0, 90.0),
            Some(1.0),
            &format!("{:.0}°", s.fov_deg),
            None,
        )
    }) {
        s.fov_deg = v as f32;
    }
    ui.add_space(10.0);
    if let Some(i) = rows.row(ui, "Leaf quality", |ui| {
        choice(
            ui,
            "Leaf quality",
            &["Solid", "Fast", "Balanced", "Fancy"],
            s.leaf_quality.min(3) as usize,
        )
    }) {
        s.leaf_quality = i as u8;
    }
    if let Some(i) = rows.row(ui, "Seed switch", |ui| {
        choice(
            ui,
            "Seed switch",
            &["Ring", "Assemble"],
            s.seed_switch.min(1) as usize,
        )
    }) {
        s.seed_switch = i as u8;
    }
    rows.row(ui, "Smooth lighting", |ui| {
        widgets::toggle(ui, "Smooth lighting", &mut s.smooth_lighting, None)
    });
    ui.add_space(18.0);
    if let Some(i) = rows.row(ui, "Frame cap", |ui| {
        choice(
            ui,
            "Frame cap",
            &["Off", "30 FPS", "60 FPS"],
            s.frame_cap.min(2) as usize,
        )
    }) {
        s.frame_cap = i as u8;
    }
    rows.row(ui, "Battery saver", |ui| {
        widgets::toggle(ui, "Battery saver", &mut s.battery_saver, None)
    });
    rows.row(ui, "Saver on battery", |ui| {
        widgets::toggle(ui, "Saver on battery", &mut s.auto_battery_saver, None)
    });
    rows.row(ui, "V-sync", |ui| {
        widgets::toggle(ui, "V-sync", &mut s.vsync, None)
    });
    rows.row(ui, "Fullscreen", |ui| {
        widgets::toggle(ui, "Fullscreen", &mut s.fullscreen, None)
    });
}

fn sound(ui: &mut Ui, s: &mut Settings, p: f32, focus: Focus) {
    let rows = Rows::new(p, 5, &focus);
    rows.row(ui, "Sound", |ui| widgets::heading(ui, "Sound"));
    // Master scales everything. World is blocks, footsteps and landings; UI is menus, slots, chat and levels.
    rows.row(ui, "", |ui| {
        ui.label(
            RichText::new(
                "Master scales every sound. World covers blocks and footsteps; UI covers menus and slots. Music is not in the game yet.",
            )
            .size(theme::SIZE_CAPTION)
            .color(color(theme::FAINT)),
        );
    });
    ui.add_space(14.0);
    for (label, value) in [
        ("Master volume", &mut s.master_volume),
        ("Music volume", &mut s.music_volume),
        ("World volume", &mut s.effects_volume),
        ("UI volume", &mut s.ui_volume),
    ] {
        if let Some(v) = rows.row(ui, label, |ui| {
            widgets::slider(
                ui,
                label,
                *value as f64,
                (0.0, 100.0),
                Some(5.0),
                &format!("{}%", *value),
                None,
            )
        }) {
            *value = v.round() as u8;
        }
        ui.add_space(10.0);
    }
}

/// The Controls tab's bind text for an action: its bind on screen, or "Unbound".
fn bind_text(map: &Map, action: Action) -> String {
    map.bind(action)
        .map_or_else(|| "Unbound".to_string(), |b| b.label())
}

/// The label colour of a bind that clashes with another.
const CLASH_INK: [u8; 3] = [0xFF, 0x8E, 0x8E];

fn controls(ui: &mut Ui, s: &mut Settings, menu: &mut Menu, p: f32, focus: Focus) {
    let map = Map::from_settings(s);
    // The search matches an action's name, its bind text or its section, without case.
    let query = menu.bind_query.trim().to_lowercase();
    let shown: Vec<Action> = Action::ALL
        .into_iter()
        .filter(|a| {
            query.is_empty()
                || a.label().to_lowercase().contains(&query)
                || bind_text(&map, *a).to_lowercase().contains(&query)
                || a.section().title().to_lowercase().contains(&query)
        })
        .collect();
    let sections: Vec<Section> = Section::ALL
        .into_iter()
        .filter(|sec| shown.iter().any(|a| a.section() == *sec))
        .collect();
    // Heading, sensitivity, invert, Keys heading, caption, search, one heading per section and one row per bind,
    // then Reset all. The camera toggles (smooth look, head bob, screen shake) come first, so they add three.
    let rows = Rows::new(p, 12 + sections.len() + shown.len(), &focus);
    rows.row(ui, "Controls", |ui| widgets::heading(ui, "Controls"));
    if let Some(v) = rows.row(ui, "Mouse sensitivity", |ui| {
        widgets::slider(
            ui,
            "Mouse sensitivity",
            s.mouse_sensitivity as f64,
            (0.25, 3.0),
            None,
            &format!("{:.2}×", s.mouse_sensitivity),
            None,
        )
    }) {
        s.mouse_sensitivity = v as f32;
    }
    ui.add_space(10.0);
    rows.row(ui, "Invert vertical look", |ui| {
        widgets::toggle(ui, "Invert vertical look", &mut s.invert_y, None)
    });
    rows.row(ui, "Smooth mouse look", |ui| {
        widgets::toggle(ui, "Smooth mouse look", &mut s.smooth_look, None)
    });
    rows.row(ui, "Head bob and landing dip", |ui| {
        widgets::toggle(ui, "Head bob and landing dip", &mut s.head_bob, None)
    });
    rows.row(ui, "Screen shake on a hit", |ui| {
        widgets::toggle(ui, "Screen shake on a hit", &mut s.screen_shake, None)
    });
    ui.add_space(18.0);
    rows.row(ui, "Keys", |ui| widgets::heading(ui, "Keys"));
    rows.row(ui, "", |ui| {
        ui.label(
            RichText::new(
                "Click a bind, then press the key you want. Hold Ctrl, Alt or Shift for a combo, or press a \
                 mouse button. Backspace clears it, Esc cancels. Esc itself is never bound. Red binds clash.",
            )
            .size(theme::SIZE_CAPTION)
            .color(color(theme::FAINT)),
        );
    });
    ui.add_space(10.0);
    rows.row(ui, "", |ui| {
        egui::Frame::new()
            .fill(color(theme::SHADE))
            .stroke(Stroke::new(1.0_f32, color(theme::STROKE)))
            .corner_radius(theme::CONTROL_RADIUS)
            .inner_margin(Margin::symmetric(12, 9))
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut menu.bind_query)
                        .hint_text(
                            RichText::new("Search by name or key").color(color(theme::FAINT)),
                        )
                        .font(body_font(theme::SIZE_BODY))
                        .text_color(color(theme::CREAM))
                        .frame(egui::Frame::NONE)
                        .desired_width(ui.available_width()),
                );
            });
    });
    ui.add_space(6.0);
    for section in sections {
        ui.add_space(10.0);
        rows.row(ui, "", |ui| widgets::heading(ui, section.title()));
        for action in shown.iter().copied().filter(|a| a.section() == section) {
            rows.row(ui, action.label(), |ui| bind_row(ui, s, &map, menu, action));
            ui.add_space(6.0);
        }
    }
    if shown.is_empty() {
        rows.row(ui, "", |ui| {
            ui.label(
                RichText::new("No bind matches that search.")
                    .size(theme::SIZE_BODY)
                    .color(color(theme::MUTED)),
            );
        });
    }
    ui.add_space(12.0);
    if rows.row(ui, "Reset all binds", |ui| {
        widgets::button(ui, "Reset all binds", Tone::Stone, KEY_WIDTH, true, None).clicked()
    }) {
        s.keys = Settings::default().keys;
        menu.listening = None;
    }
}

/// One bind on the Controls tab: its name, then the bind button, then Reset (back to the default) and Unbind.
/// A bind that another action also uses is shown in red, and its tooltip names the other action.
fn bind_row(ui: &mut Ui, s: &mut Settings, map: &Map, menu: &mut Menu, action: Action) {
    let i = action.index();
    let listening = menu.listening == Some(i);
    let clashes = map.conflicts(action);
    let text = if listening {
        "Press a key…".to_string()
    } else {
        bind_text(map, action)
    };
    let is_default = s.keys[i] == DEFAULT_KEYS[i];
    let is_unbound = s.keys[i] == "none";
    {
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), theme::BUTTON_HEIGHT),
            Layout::left_to_right(Align::Center),
            |ui| {
                let ink = if clashes.is_empty() {
                    theme::MUTED
                } else {
                    CLASH_INK
                };
                ui.label(
                    RichText::new(action.label())
                        .size(theme::SIZE_BODY)
                        .color(color(ink)),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button(ui, "Unbind", Tone::Stone, SMALL_WIDTH, !is_unbound, None)
                        .clicked()
                    {
                        s.keys[i] = "none".to_string();
                        if listening {
                            menu.listening = None;
                        }
                    }
                    if widgets::button(ui, "Reset", Tone::Stone, SMALL_WIDTH, !is_default, None)
                        .clicked()
                    {
                        s.keys[i] = DEFAULT_KEYS[i].to_string();
                        if listening {
                            menu.listening = None;
                        }
                    }
                    let tone = if !clashes.is_empty() {
                        Tone::Clash
                    } else if listening {
                        Tone::Primary
                    } else {
                        Tone::Stone
                    };
                    let resp = widgets::button(ui, &text, tone, KEY_WIDTH, true, None);
                    if !clashes.is_empty() {
                        let names: Vec<&str> = clashes.iter().map(|a| a.label()).collect();
                        resp.clone()
                            .on_hover_text(format!("Also bound to: {}", names.join(", ")));
                    }
                    if resp.clicked() {
                        menu.listening = Some(i);
                    }
                });
            },
        );
    }
}

fn interface(ui: &mut Ui, s: &mut Settings, p: f32, focus: Focus) {
    let rows = Rows::new(p, 10, &focus);
    rows.row(ui, "Interface", |ui| widgets::heading(ui, "Interface"));
    if let Some(v) = rows.row(ui, "Menu and HUD size", |ui| {
        widgets::slider(
            ui,
            "Menu and HUD size",
            s.gui_scale as f64,
            (0.75, 1.5),
            Some(0.25),
            &format!("{:.0}%", s.gui_scale * 100.0),
            None,
        )
    }) {
        s.gui_scale = v as f32;
    }
    ui.add_space(10.0);
    rows.row(ui, "FPS counter", |ui| {
        widgets::toggle(ui, "FPS counter", &mut s.show_fps, None)
    });
    if let Some(i) = rows.row(ui, "Shift bar", |ui| {
        choice(
            ui,
            "Shift bar",
            &["Stack", "Beside"],
            usize::from(s.shift_bar),
        )
    }) {
        s.shift_bar = i as u8;
    }
    ui.add_space(18.0);
    rows.row(ui, "Minimap", |ui| widgets::heading(ui, "Minimap"));
    rows.row(ui, "Show the minimap", |ui| {
        widgets::toggle(ui, "Show the minimap", &mut s.minimap, None)
    });
    let shapes: Vec<&str> = Frame::ALL.iter().map(|f| f.label()).collect();
    if let Some(i) = rows.row(ui, "Shape", |ui| {
        choice(ui, "Shape", &shapes, usize::from(s.minimap_shape))
    }) {
        s.minimap_shape = i as u8;
    }
    if let Some(v) = rows.row(ui, "Size", |ui| {
        widgets::slider(
            ui,
            "Size",
            f64::from(s.minimap_size),
            (120.0, 280.0),
            Some(20.0),
            &format!("{}", s.minimap_size),
            None,
        )
    }) {
        s.minimap_size = v.round() as u16;
    }
    if let Some(v) = rows.row(ui, "Blocks across", |ui| {
        widgets::slider(
            ui,
            "Blocks across",
            f64::from(s.minimap_span),
            (48.0, 512.0),
            Some(16.0),
            &format!("{}", s.minimap_span),
            None,
        )
    }) {
        s.minimap_span = v.round() as u16;
    }
    rows.row(ui, "Turn with you (facing up)", |ui| {
        widgets::toggle(ui, "Turn with you (facing up)", &mut s.minimap_rotate, None)
    });
}

/// A row of choices as text, for a setting with a few named values. The label sits on the left and the choices on
/// the right, on one baseline. The chosen one is gold. The one under the pointer turns a lighter gold, and the chosen
/// one a darker gold while another is under the pointer. The others sit in gray. The row never wraps: when the row is
/// too wide the choices get smaller first, and then the label is cut short with an ellipsis. Returns the index clicked
/// this frame.
fn choice(ui: &mut Ui, label: &str, options: &[&str], selected: usize) -> Option<usize> {
    let width = ui.available_width();
    let gap = 14.0;
    let pad = 12.0;
    let height = 36.0;
    let n = options.len() as f32;
    let label_font = look::body_font(theme::SIZE_BODY);
    let label_w = ui
        .painter()
        .layout_no_wrap(label.to_owned(), label_font.clone(), color(theme::CREAM))
        .size()
        .x;
    // The largest choice text, down to 12 pt, that leaves room for the label beside the choices.
    let mut size = theme::SIZE_BODY;
    let (galleys, choices_w) = loop {
        let font = look::body_font(size);
        let galleys: Vec<_> = options
            .iter()
            .map(|o| {
                ui.painter()
                    .layout_no_wrap((*o).to_owned(), font.clone(), color(theme::STONE))
            })
            .collect();
        let choices_w: f32 =
            galleys.iter().map(|g| g.size().x).sum::<f32>() + n * 2.0 * pad + (n - 1.0) * gap;
        if label_w + gap + choices_w <= width || size <= 12.0 {
            break (galleys, choices_w);
        }
        size -= 0.5;
    };
    let font = look::body_font(size);
    let label_room = (width - choices_w - gap).max(0.0);
    let mut cells = Vec::with_capacity(options.len());
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(label_room, height),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(label)
                            .font(label_font.clone())
                            .color(color(theme::CREAM)),
                    )
                    .truncate(),
                );
            },
        );
        for g in &galleys {
            let w = g.size().x + 2.0 * pad;
            cells.push(ui.allocate_exact_size(egui::vec2(w, height), egui::Sense::click()));
        }
    });
    let hovered = cells.iter().position(|(_, r)| r.hovered());
    let mut clicked = None;
    let lift = |a: theme::Rgb, b: theme::Rgb, t: f32| {
        let f = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
        egui::Color32::from_rgb(f(0), f(1), f(2))
    };
    for (i, (rect, resp)) in cells.iter().enumerate() {
        if resp.clicked() {
            clicked = Some(i);
        }
        let is_selected = i == selected;
        let is_hovered = hovered == Some(i);
        let ink = if is_selected && hovered.is_some() && !is_hovered {
            lift(theme::EMBER, theme::EMBER_PRESSED, 1.0) // the chosen one darkens while another is pointed at
        } else if is_selected {
            color(theme::EMBER)
        } else if is_hovered {
            lift(theme::EMBER, theme::CREAM, 0.45) // a lighter gold for the one under the pointer
        } else {
            color(theme::STONE)
        };
        let painter = ui.painter();
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            options[i],
            font.clone(),
            ink,
        );
        if is_selected {
            let rule = egui::Rect::from_min_max(
                egui::pos2(rect.left() + pad, rect.bottom() - 3.0),
                egui::pos2(rect.right() - pad, rect.bottom() - 1.0),
            );
            painter.rect_filled(rule, 0.0, color(theme::EMBER));
        }
    }
    clicked
}

/// Every setting the page lists, for the search: its name, the tab it is on, and other words that find it. The names are
/// the row labels used above (a test checks each one appears in this file). Binds come from the keys, with their
/// current key as a hidden word, so "ctrl" finds what Ctrl does.
fn catalogue(s: &Settings) -> Vec<Hit> {
    let mut out: Vec<Hit> = SETTINGS
        .iter()
        .map(|(tab, label, keys)| hit(*tab, label, keys, tab_name(*tab)))
        .collect();
    let map = Map::from_settings(s);
    for action in Action::ALL {
        let crumb = format!("Controls · {}", action.section().title());
        let keys = format!("key bind {}", bind_text(&map, action));
        out.push(hit(Tab::Controls, action.label(), &keys, &crumb));
    }
    out
}

fn hit(tab: Tab, label: &str, keys: &str, crumb: &str) -> Hit {
    Hit {
        title: label.to_string(),
        crumb: crumb.to_string(),
        keys: format!("{} {keys}", tab_name(tab)),
        target: format!("options/{}", tab_name(tab).to_lowercase()),
        focus: label.to_string(),
    }
}

fn tab_name(tab: Tab) -> &'static str {
    match tab {
        Tab::Graphics => "Graphics",
        Tab::Sound => "Sound",
        Tab::Controls => "Controls",
        Tab::Interface => "Interface",
    }
}

/// Settings that are not binds: (tab, row label, extra search words).
const SETTINGS: &[(Tab, &str, &str)] = &[
    (
        Tab::Graphics,
        "Render distance",
        "view distance chunks draw far",
    ),
    (Tab::Graphics, "Detail levels", "lod levels"),
    (Tab::Graphics, "Field of view", "fov zoom"),
    (Tab::Graphics, "Leaf quality", "leaves trees foliage"),
    (Tab::Graphics, "Seed switch", "world change ring assemble"),
    (Tab::Graphics, "Smooth lighting", "ambient occlusion shade"),
    (Tab::Graphics, "Frame cap", "fps limit 30 60"),
    (Tab::Graphics, "Battery saver", "power laptop"),
    (Tab::Graphics, "Saver on battery", "power laptop auto"),
    (Tab::Graphics, "V-sync", "vsync tearing sync"),
    (Tab::Graphics, "Fullscreen", "window"),
    (Tab::Sound, "Master volume", "audio loudness"),
    (Tab::Sound, "Music volume", "audio"),
    (Tab::Sound, "World volume", "audio effects blocks footsteps"),
    (Tab::Sound, "UI volume", "audio menus"),
    (Tab::Controls, "Mouse sensitivity", "look aim speed"),
    (Tab::Controls, "Invert vertical look", "invert y mouse"),
    (Tab::Controls, "Smooth mouse look", "camera"),
    (Tab::Controls, "Head bob and landing dip", "camera walk"),
    (Tab::Controls, "Screen shake on a hit", "camera damage"),
    (Tab::Controls, "Reset all binds", "keys defaults"),
    (Tab::Interface, "Menu and HUD size", "gui scale ui"),
    (Tab::Interface, "FPS counter", "frame rate"),
    (Tab::Interface, "Shift bar", "hotbar stack beside"),
    (Tab::Interface, "Show the minimap", "map"),
    (Tab::Interface, "Shape", "minimap frame circle"),
    (Tab::Interface, "Size", "minimap"),
    (Tab::Interface, "Blocks across", "minimap zoom span"),
    (
        Tab::Interface,
        "Turn with you (facing up)",
        "minimap rotate north",
    ),
];

/// Go to a hit: its tab, with the search cleared and its row lit. A hit that belongs to another menu (a recipe, a
/// Hearthbook page) is left in `Menu::pending_jump` for whoever owns that menu.
fn jump(menu: &mut Menu, hit: &Hit) {
    let tab = match hit.target.as_str() {
        "options/graphics" => Tab::Graphics,
        "options/sound" => Tab::Sound,
        "options/controls" => Tab::Controls,
        "options/interface" => Tab::Interface,
        _ => {
            menu.pending_jump = Some(hit.clone());
            menu.search.clear();
            return;
        }
    };
    menu.search.clear();
    menu.set_tab(tab);
    menu.focus = Some((hit.focus.clone(), f64::NAN));
}

/// The results, in place of the tab's rows while something is typed.
fn results_pane(ui: &mut Ui, menu: &mut Menu, hits: &[Hit]) {
    ui.add_space(4.0);
    if let Some(i) = menu.search.list(ui, hits) {
        jump(menu, &hits[i]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_searchable_setting_is_a_row_on_the_page() {
        let src = include_str!("options.rs");
        for (_, label, _) in SETTINGS {
            // Once in the search list, and at least once more where the row is drawn.
            let quoted = format!("\"{label}\"");
            assert!(
                src.matches(&quoted).count() >= 2,
                "{label} is in the search list but is not a row on the page"
            );
        }
    }

    #[test]
    fn typing_a_key_name_finds_the_bind_and_a_word_finds_a_graphics_setting() {
        let s = Settings::default();
        let cat = catalogue(&s);
        let terms = |t: &str| crate::menu::search::terms_of(t);
        let r = crate::menu::search::rank(cat.clone(), &terms("fov"));
        assert_eq!(r[0].title, "Field of view");
        let r = crate::menu::search::rank(cat, &terms("controls jump"));
        assert!(r.iter().any(|h| h.title.to_lowercase().contains("jump")));
    }
}
