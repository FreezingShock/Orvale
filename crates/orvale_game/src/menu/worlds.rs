//! The world list and the New World screen, opened from the title's Play. Two pause-family pages: they fade and
//! slide with the rest. A row has a play button, a star to favourite it, and plays on a double click anywhere on it.
//! Picking or creating a world asks the window to open it (`Act::OpenWorld`); the screens after that are not here.
use super::icons::{self, Icon};
use super::look::{self, alpha, color, display, mix};
use super::pause;
use super::widgets::{self, Tone};
use super::{Menu, Page};
use egui::{Context, Id, Rect, RichText, Sense, Ui, Vec2};
use orvale_core::save::worlds::{self, Size, World};
use orvale_core::theme;
use terrane_app::game::Act;
use terrane_ui::reveal::{self, Cascade, RISE};

const LIST_WIDTH: f32 = 600.0;
const NEW_WIDTH: f32 = 540.0;
/// The height of one world row, and of the list before it scrolls.
const ROW_H: f32 = 68.0;
const LIST_H: f32 = 340.0;
const SIDE: f32 = 40.0;

/// What the two pages remember between frames.
pub struct State {
    /// The worlds on disk, read when the list opens.
    pub list: Vec<World>,
    pub name: String,
    pub seed: String,
    pub size: Size,
    /// The glyph hue chosen on the New World screen (an index into the chat palette, see `worlds::hue_rgb`).
    pub hue: u8,
    focus_name: bool,
    /// Whether `list` has been read since the list page was opened.
    loaded: bool,
    /// Why the last Create failed, shown under the fields.
    error: Option<String>,
    /// The seed a blank Seed field stands for, picked when the form opens so its world can be prepared while the
    /// player types a name (Create used to pick it, which left nothing to prepare).
    pending: u64,
    /// The seed whose plan was last asked for, so a plan is requested once, not every frame.
    warm_for: Option<u64>,
    /// The Seed field's text as of the last frame, and when it last changed: a plan is only prepared once typing has
    /// paused, so "2026" does not build the plans of 2, 20 and 202 on the way.
    seed_seen: String,
    seed_changed: std::time::Instant,
}

/// How long the Seed field must sit unchanged before the world it names is prepared.
const WARM_AFTER: std::time::Duration = std::time::Duration::from_millis(350);

impl Default for State {
    fn default() -> Self {
        State {
            list: Vec::new(),
            name: String::new(),
            seed: String::new(),
            size: Size::Medium,
            hue: 0,
            focus_name: false,
            loaded: false,
            error: None,
            pending: 0,
            warm_for: None,
            seed_seen: String::new(),
            seed_changed: std::time::Instant::now(),
        }
    }
}

impl State {
    /// Reads the saved worlds again.
    pub fn reload(&mut self) {
        let root = terrane_app::seed::saves_dir();
        // ORVALE_DEMO_WORLDS=1 fills an empty saves folder with a few worlds, so a capture can show the list.
        if std::env::var_os("ORVALE_DEMO_WORLDS").is_some()
            && !root.join(worlds::LIST_FILE).exists()
        {
            for (name, seed, size) in [
                ("Hearthfall", 7, Size::Medium),
                ("Cairn Valley", 2026, Size::Large),
                ("Quiet Isle", 41, Size::Small),
                ("Embermoor", 1, Size::Medium),
            ] {
                let _ = worlds::create(root, name, seed, size);
            }
            for w in worlds::load(root) {
                let _ = worlds::add_playtime(root, w.id, w.id * 4_900 + 540);
            }
            if let Some(w) = worlds::load(root).first() {
                let _ = worlds::toggle_favorite(root, w.id);
                let _ = worlds::touch(root, w.id);
            }
        }
        self.list = worlds::load(root);
        self.loaded = true;
    }
    /// Clears the New World form for a fresh visit.
    pub fn reset_form(&mut self) {
        self.name.clear();
        self.seed.clear();
        self.size = Size::Medium;
        // Auto-pick a colour for the new world; the swatches below change it.
        self.hue = (terrane_app::seed::random() % worlds::HUE_COUNT as u64) as u8;
        self.focus_name = true;
        self.error = None;
        self.pending = terrane_app::seed::random();
        self.warm_for = None;
        self.seed_seen.clear();
        self.seed_changed = std::time::Instant::now();
    }

    /// The seed Create will use: the Seed field's number or words, or the one picked at open when it is blank.
    fn effective_seed(&self) -> u64 {
        if self.seed.trim().is_empty() {
            self.pending
        } else {
            terrane_app::seed::from_text(&self.seed)
        }
    }

    /// Asks for the plan of the seed Create would use once the field has rested, so Create finds it built.
    /// `TERRANE_WARM_NEW=off` turns it off.
    fn warm_new(&mut self) {
        if self.seed != self.seed_seen {
            self.seed_seen = self.seed.clone();
            self.seed_changed = std::time::Instant::now();
        }
        if self.seed_changed.elapsed() < WARM_AFTER {
            return;
        }
        let seed = self.effective_seed();
        if self.warm_for != Some(seed) {
            self.warm_for = Some(seed);
            if std::env::var("TERRANE_WARM_NEW").as_deref() != Ok("off") {
                terrane_app::seed::prefetch_plans(vec![seed]);
            }
        }
    }
}

fn ago(unix: u64) -> String {
    if unix == 0 {
        return "never played".to_owned();
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    match now.saturating_sub(unix) {
        0..=59 => "played just now".to_owned(),
        s @ 60..=3599 => format!("played {} min ago", s / 60),
        s @ 3600..=86_399 => format!("played {} h ago", s / 3600),
        s => match s / 86_400 {
            1 => "played 1 day ago".to_owned(),
            d => format!("played {d} days ago"),
        },
    }
}

fn color_of(c: theme::Rgb) -> egui::Color32 {
    egui::Color32::from_rgb(c[0], c[1], c[2])
}

fn rgb(c: egui::Color32) -> theme::Rgb {
    [c.r(), c.g(), c.b()]
}

fn playtime(secs: u64) -> String {
    match secs / 60 {
        0 => "under 1 min".to_owned(),
        m @ 1..=59 => format!("{m} min"),
        m => match m % 60 {
            0 => format!("{} h", m / 60),
            r => format!("{} h {r} min", m / 60),
        },
    }
}

/// The glyph a world wears: one of the attribute and skill glyphs, picked from its id, so it never changes.
fn world_glyph(id: u64) -> &'static orvale_core::glyphs::Glyph {
    let pool: Vec<_> = orvale_core::glyphs::GLYPHS
        .iter()
        .filter(|(code, _, _)| *code >= "E000" && *code <= "E054")
        .collect();
    let mut z = id.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    &pool[((z ^ (z >> 31)) % pool.len() as u64) as usize].2
}

fn thousands(n: u32) -> String {
    let s = n.to_string();
    if s.len() > 3 {
        format!("{},{}", &s[..s.len() - 3], &s[s.len() - 3..])
    } else {
        s
    }
}

/// An eased 0..1 that follows `on`.
fn ease(ctx: &Context, id: Id, on: bool, secs: f32) -> f32 {
    ctx.animate_bool_with_time_and_easing(id, on, secs, egui::emath::easing::cubic_out)
}

/// A small square stone button drawn here: a face that lifts on hover and sinks on press, with its glyph.
/// `tone_hot` is the glyph colour when lit. Returns the click.
fn glyph_button(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    hot_ink: theme::Rgb,
    draw: impl FnOnce(&egui::Painter, egui::Pos2, f32, egui::Color32),
) -> bool {
    let resp = ui.interact(rect, id, Sense::click());
    let hot = ease(ui.ctx(), id.with("hot"), resp.hovered(), 0.12);
    let down = ease(
        ui.ctx(),
        id.with("down"),
        resp.is_pointer_button_down_on(),
        0.06,
    );
    let face = rect.translate(Vec2::new(
        0.0,
        -theme::LIFT * hot + theme::BUTTON_PRESS_DROP * down,
    ));
    let p = ui.painter();
    look::chamfer_fill(
        p,
        rect.translate(Vec2::new(0.0, theme::LIFT.max(2.0))),
        theme::BUTTON_CHAMFER,
        alpha(theme::SHADE, 0.9),
    );
    look::chamfer_fill(
        p,
        face,
        theme::BUTTON_CHAMFER,
        mix(theme::PANEL, theme::PANEL_HI, hot),
    );
    look::bevel(
        p,
        face,
        theme::BUTTON_CHAMFER,
        color(theme::STROKE),
        0.22 + 0.3 * hot,
    );
    let ink = mix(theme::MUTED, hot_ink, hot);
    draw(p, face.center(), 1.0 + 0.08 * hot - 0.06 * down, ink);
    resp.clicked()
}

/// One world: a bevelled card with its glyph, name, details, star and play button.
fn row(
    ui: &mut Ui,
    w: &World,
    opened: &mut Option<u64>,
    starred: &mut Option<u64>,
    hovered: &mut Option<u64>,
    recoloured: &mut Option<(u64, u8)>,
) {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, ROW_H), Sense::click());
    let id = Id::new(("world_row", w.id));
    if resp.hovered() {
        *hovered = Some(w.id);
    }
    let hot = ease(ui.ctx(), id.with("hot"), resp.hovered(), 0.14);
    let face = rect
        .shrink2(Vec2::new(0.0, 3.0))
        .translate(Vec2::new(0.0, -1.5 * hot));
    let p = ui.painter();
    look::chamfer_fill(
        p,
        face.translate(Vec2::new(0.0, 3.0)),
        theme::BUTTON_CHAMFER,
        alpha(theme::SHADE, 0.9),
    );
    look::chamfer_fill(
        p,
        face,
        theme::BUTTON_CHAMFER,
        mix(theme::PANEL, theme::PANEL_HI, hot),
    );
    look::bevel(
        p,
        face,
        theme::BUTTON_CHAMFER,
        color(theme::STROKE),
        0.2 + 0.3 * hot,
    );
    // An ember edge grows down the left side on hover, the card's own mark of "this one".
    let edge = Rect::from_min_size(
        face.left_top() + Vec2::new(0.0, 4.0),
        Vec2::new(3.0, (face.height() - 8.0) * hot),
    );
    p.rect_filled(edge, 0.0, alpha(theme::EMBER, hot));
    // The glyph tile.
    let tile = Rect::from_center_size(
        face.left_center() + Vec2::new(14.0 + SIDE * 0.5, 0.0),
        Vec2::splat(SIDE),
    );
    look::chamfer_fill(p, tile, theme::BUTTON_CHAMFER, alpha(theme::SHADE, 0.85));
    // The world's own hue (click the tile to cycle it), two points a cell so the 14 cell glyph fills the tile.
    let hue = worlds::hue_rgb(w.hue);
    terrane_app::menu::sprite::draw_mono_centred(
        p,
        world_glyph(w.id),
        rgb(mix(hue, theme::GLOW, hot * 0.35)),
        tile.center(),
        2.0,
    );
    let tile_resp = ui
        .interact(tile, id.with("hue"), Sense::click())
        .on_hover_text("Change this world's colour");
    if tile_resp.clicked() {
        *recoloured = Some((w.id, (w.hue + 1) % worlds::HUE_COUNT as u8));
    }
    // Name and details.
    let text_x = tile.right() + 14.0;
    p.text(
        egui::pos2(text_x, face.center().y - 11.0),
        egui::Align2::LEFT_CENTER,
        &w.name,
        look::display_font(theme::SIZE_BODY + 2.0),
        color(theme::CREAM),
    );
    let sub = format!(
        "Seed {}  ·  {}  ·  Playtime {}  ·  {}",
        w.seed,
        w.size.label(),
        playtime(w.playtime),
        ago(w.played)
    );
    p.text(
        egui::pos2(text_x, face.center().y + 12.0),
        egui::Align2::LEFT_CENTER,
        sub,
        look::body_font(theme::SIZE_LABEL),
        color(theme::MUTED),
    );
    // Play and star, on the right. They sit above the card, so a click on them is theirs and not the card's.
    let play = Rect::from_center_size(
        egui::pos2(face.right() - 14.0 - SIDE * 0.5, face.center().y),
        Vec2::splat(SIDE),
    );
    let star = play.translate(Vec2::new(-(SIDE + 8.0), 0.0));
    if glyph_button(ui, play, id.with("play"), theme::EMBER, |p, at, k, ink| {
        icons::draw_icon(p, at, Icon::Play, [ink.r(), ink.g(), ink.b()], k)
    }) {
        *opened = Some(w.id);
    }
    let fav = ease(ui.ctx(), id.with("fav"), w.favorite, 0.3);
    if glyph_button(ui, star, id.with("star"), theme::GLOW, |p, at, k, ink| {
        // A little pop while the star fills or empties.
        let pop = 1.0 + 0.45 * (std::f32::consts::PI * fav).sin();
        let lit = mix(theme::MUTED, theme::EMBER, fav);
        let c = if fav > 0.0 { lit } else { ink };
        icons::star(p, at, 10.0 * k * pop, fav, [c.r(), c.g(), c.b()]);
    }) {
        *starred = Some(w.id);
    }
    if resp.double_clicked() {
        *opened = Some(w.id);
    }
}

/// The world list: every world, Back and New at the bottom.
pub fn list_page(ctx: &Context, menu: &mut Menu, opacity: f32, active: bool, acts: &mut Vec<Act>) {
    if !menu.worlds.loaded {
        menu.worlds.reload();
    }
    let n = menu.worlds.list.len();
    // Header (0), the list (1), the buttons (2).
    let cas = Cascade::new(menu.page_reveal, 3, RISE);
    let mut opened = None;
    let mut starred = None;
    let mut hovered = None;
    let mut recoloured = None;
    let (mut back, mut new) = (false, false);
    pause::panel(ctx, "worlds_panel", LIST_WIDTH, opacity, active, |ui| {
        reveal::element(ui, cas.at(0), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(display(
                    "Your worlds",
                    theme::SIZE_HEADING + 4.0,
                    theme::CREAM,
                ));
                ui.label(
                    RichText::new(match n {
                        0 => "No worlds yet.".to_owned(),
                        1 => "1 world".to_owned(),
                        n => format!("{n} worlds"),
                    })
                    .size(theme::SIZE_CAPTION)
                    .color(color(theme::MUTED)),
                );
            });
        });
        ui.add_space(theme::SPACE_S);
        look::rule(ui, theme::RULE);
        ui.add_space(theme::SPACE_S);
        reveal::element(ui, cas.at(1), |ui| {
            if n == 0 {
                ui.allocate_ui(Vec2::new(ui.available_width(), 120.0), |ui| {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            RichText::new("Press New to make your first world.")
                                .size(theme::SIZE_BODY)
                                .color(color(theme::FAINT)),
                        );
                    });
                });
                return;
            }
            egui::ScrollArea::vertical()
                .max_height(LIST_H)
                .auto_shrink([false, true])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = theme::SPACE_XS;
                    let list = menu.worlds.list.clone();
                    for w in &list {
                        row(
                            ui,
                            w,
                            &mut opened,
                            &mut starred,
                            &mut hovered,
                            &mut recoloured,
                        );
                    }
                });
        });
        ui.add_space(theme::SPACE_M);
        reveal::element(ui, cas.at(2), |ui| {
            let half = (ui.available_width() - theme::SPACE_S) * 0.5;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = theme::SPACE_S;
                let b = widgets::button_lead(
                    ui,
                    "Back",
                    Tone::Stone,
                    half,
                    true,
                    None,
                    widgets::ICON_LEAD,
                );
                icons::draw_icon(
                    ui.painter(),
                    widgets::face_rect(&b).left_center() + Vec2::new(icons::ICON_X, 0.0),
                    Icon::Back,
                    theme::EMBER,
                    1.0,
                );
                back = b.clicked();
                let w = widgets::button_lead(
                    ui,
                    "New",
                    Tone::Primary,
                    half,
                    true,
                    None,
                    widgets::ICON_LEAD,
                );
                icons::draw_icon(
                    ui.painter(),
                    widgets::face_rect(&w).left_center() + Vec2::new(icons::ICON_X, 0.0),
                    Icon::Plus,
                    theme::SHADE,
                    1.0,
                );
                new = w.clicked();
            });
        });
    });
    // The row under the pointer: its plan is asked for once, so Play on it finds it built (the three most recent
    // worlds are asked for when the menu opens, see `prefetch_plans`).
    if let Some(w) = hovered.and_then(|id| menu.worlds.list.iter().find(|w| w.id == id)) {
        if menu.worlds.warm_for != Some(w.seed) {
            menu.worlds.warm_for = Some(w.seed);
            terrane_app::seed::prefetch_plans(vec![w.seed]);
        }
    }
    if let Some(id) = starred {
        let _ = worlds::toggle_favorite(terrane_app::seed::saves_dir(), id);
        // Reorder after the star has had its moment: favourites float to the top on the next open and after a beat.
        if let Some(w) = menu.worlds.list.iter_mut().find(|w| w.id == id) {
            w.favorite = !w.favorite;
        }
    }
    if let Some((id, hue)) = recoloured {
        let _ = worlds::set_hue(terrane_app::seed::saves_dir(), id, hue);
        if let Some(w) = menu.worlds.list.iter_mut().find(|w| w.id == id) {
            w.hue = hue;
        }
    }
    if let Some(id) = opened {
        acts.push(Act::OpenWorld(id));
    }
    if back {
        menu.escape();
    }
    if new {
        menu.open_new_world();
    }
}

/// A carved text well with a glyph at its left. Lights its edge while it has the keyboard.
fn field(
    ui: &mut Ui,
    id: Id,
    text: &mut String,
    hint: &str,
    icon: Icon,
    width: f32,
    max: usize,
) -> egui::Response {
    let focused = ui.ctx().memory(|m| m.has_focus(id));
    let slot = Vec2::new(width, theme::LIFT + icons::ICON_SIDE + theme::SHADOW_STEP);
    let (slot_rect, _) = ui.allocate_exact_size(slot, Sense::hover());
    let well = Rect::from_min_size(
        slot_rect.min + Vec2::new(0.0, theme::LIFT),
        Vec2::new(width, icons::ICON_SIDE),
    );
    let lit = ease(ui.ctx(), id.with("lit"), focused, 0.15);
    let p = ui.painter();
    look::chamfer_fill(p, well, theme::BUTTON_CHAMFER, alpha(theme::SHADE, 0.85));
    look::bevel(
        p,
        well,
        theme::BUTTON_CHAMFER,
        mix(theme::STROKE, theme::EMBER, lit),
        0.22 + 0.28 * lit,
    );
    icons::draw_icon(
        p,
        well.left_center() + Vec2::new(24.0, 0.0),
        icon,
        rgb(mix(theme::STROKE, theme::EMBER, lit)),
        0.85,
    );
    let out = ui.put(
        Rect::from_min_max(
            well.min + Vec2::new(48.0, 0.0),
            well.max - Vec2::new(12.0, 0.0),
        ),
        egui::TextEdit::singleline(text)
            .id(id)
            .char_limit(max)
            .hint_text(RichText::new(hint).color(color(theme::FAINT)))
            .font(egui::FontId::proportional(theme::SIZE_BODY + 2.0))
            .text_color(color(theme::CREAM))
            .vertical_align(egui::Align::Center)
            .frame(egui::Frame::NONE),
    );
    out
}

/// One size choice: a card with its name and block count that fills with ember when chosen.
fn size_chip(ui: &mut Ui, size: Size, chosen: bool, width: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 58.0), Sense::click());
    let id = Id::new(("size_chip", size.label()));
    let on = ease(ui.ctx(), id.with("on"), chosen, 0.2);
    let hot = ease(ui.ctx(), id.with("hot"), resp.hovered(), 0.12);
    let down = ease(
        ui.ctx(),
        id.with("down"),
        resp.is_pointer_button_down_on(),
        0.06,
    );
    let face = rect
        .shrink2(Vec2::new(0.0, 3.0))
        .translate(Vec2::new(0.0, -1.5 * hot + 2.0 * down));
    let p = ui.painter();
    look::chamfer_fill(
        p,
        face.translate(Vec2::new(0.0, 3.0)),
        theme::BUTTON_CHAMFER,
        alpha(theme::SHADE, 0.9),
    );
    let rest = if hot > 0.5 {
        theme::PANEL_HI
    } else {
        theme::PANEL
    };
    let fill = mix(rest, theme::EMBER_PRESSED, on * 0.55);
    look::chamfer_fill(p, face, theme::BUTTON_CHAMFER, fill);
    look::bevel(
        p,
        face,
        theme::BUTTON_CHAMFER,
        mix(theme::STROKE, theme::EMBER, on),
        0.22 + 0.3 * on,
    );
    let ink = mix(theme::MUTED, theme::CREAM, on.max(hot * 0.6));
    p.text(
        face.center() - Vec2::new(0.0, 9.0),
        egui::Align2::CENTER_CENTER,
        size.label(),
        look::display_font(theme::SIZE_BODY + 1.0),
        ink,
    );
    p.text(
        face.center() + Vec2::new(0.0, 11.0),
        egui::Align2::CENTER_CENTER,
        format!("{} blocks", thousands(size.blocks())),
        look::body_font(theme::SIZE_LABEL),
        mix(theme::FAINT, theme::GLOW, on),
    );
    resp.clicked()
}

/// The New World screen: name, seed and size, then Back and Create.
pub fn new_page(ctx: &Context, menu: &mut Menu, opacity: f32, active: bool, acts: &mut Vec<Act>) {
    // Header (0), name (1), seed (2), size (3), the room kept for later options (4), the buttons (5).
    let cas = Cascade::new(menu.page_reveal, 6, RISE);
    menu.worlds.warm_new();
    let (mut back, mut create) = (false, false);
    pause::panel(ctx, "new_world_panel", NEW_WIDTH, opacity, active, |ui| {
        reveal::element(ui, cas.at(0), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(display(
                    "New world",
                    theme::SIZE_HEADING + 4.0,
                    theme::CREAM,
                ));
                ui.label(
                    RichText::new("Name it, pick a seed and a size.")
                        .size(theme::SIZE_CAPTION)
                        .color(color(theme::MUTED)),
                );
            });
        });
        ui.add_space(theme::SPACE_S);
        look::rule(ui, theme::RULE);
        ui.add_space(theme::SPACE_M);
        let full = ui.available_width();
        let name_id = Id::new("new_world_name");
        reveal::element(ui, cas.at(1), |ui| {
            let r = field(
                ui,
                name_id,
                &mut menu.worlds.name,
                "World Name",
                Icon::Scroll,
                full,
                worlds::NAME_MAX,
            );
            if std::mem::take(&mut menu.worlds.focus_name) {
                r.request_focus();
            }
        });
        ui.add_space(theme::SPACE_S);
        let seed_id = Id::new("new_world_seed");
        let mut seed_resp = None;
        reveal::element(ui, cas.at(2), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = theme::SPACE_S;
                let fw = full - icons::ICON_SIDE - theme::SPACE_S;
                seed_resp = Some(field(
                    ui,
                    seed_id,
                    &mut menu.worlds.seed,
                    "Seed (Blank is Random)",
                    Icon::Sliders,
                    fw,
                    20,
                ));
                let at = Rect::from_min_size(
                    egui::pos2(
                        ui.max_rect().right() - icons::ICON_SIDE,
                        ui.min_rect().top(),
                    ),
                    Vec2::new(
                        icons::ICON_SIDE,
                        theme::LIFT + icons::ICON_SIDE + theme::SHADOW_STEP,
                    ),
                );
                let dice = ui
                    .scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                        icons::icon_button(ui, Icon::Dice).on_hover_text("A random seed")
                    })
                    .inner;
                if dice.clicked() {
                    menu.worlds.seed = terrane_app::seed::random().to_string();
                }
            });
        });
        ui.add_space(theme::SPACE_XS);
        // Only words need a note; a number or nothing says it all. The line keeps its height either way.
        let t = menu.worlds.seed.trim();
        let seed_hint = if !t.is_empty() && !t.bytes().all(|b| b.is_ascii_digit()) {
            "Words are turned into a number seed."
        } else {
            " "
        };
        ui.label(
            RichText::new(seed_hint)
                .size(theme::SIZE_CAPTION)
                .color(color(theme::FAINT)),
        );
        ui.add_space(theme::SPACE_M);
        reveal::element(ui, cas.at(3), |ui| {
            ui.horizontal(|ui| {
                let label = ui.label(
                    RichText::new("SIZE")
                        .size(theme::SIZE_LABEL)
                        .color(color(theme::EMBER)),
                );
                // A hairline that starts a little past the E and fades to nothing at the panel's right edge.
                ui.add_space(12.0);
                let (lane, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), label.rect.height()),
                    Sense::hover(),
                );
                let y = lane.center().y.round();
                let (left, right) = (alpha(theme::EMBER, 0.85), alpha(theme::EMBER, 0.0));
                let mut mesh = egui::Mesh::default();
                mesh.colored_vertex(egui::pos2(lane.left(), y), left);
                mesh.colored_vertex(egui::pos2(lane.right(), y), right);
                mesh.colored_vertex(egui::pos2(lane.right(), y + 1.0), right);
                mesh.colored_vertex(egui::pos2(lane.left(), y + 1.0), left);
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                ui.painter().add(egui::Shape::mesh(mesh));
            });
            ui.add_space(theme::SPACE_XS);
            let gap = theme::SPACE_S;
            let w = (full - 2.0 * gap) / 3.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for s in Size::ALL {
                    if size_chip(ui, s, menu.worlds.size == s, w) {
                        menu.worlds.size = s;
                    }
                }
            });
        });
        // Glyph colour: fifteen swatches from the chat palette, the chosen one ringed.
        reveal::element(ui, cas.at(4), |ui| {
            ui.add_space(theme::SPACE_M);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.label(
                    RichText::new("GLYPH COLOUR")
                        .size(theme::SIZE_LABEL)
                        .color(color(theme::EMBER)),
                );
                ui.add_space(8.0);
                for i in 0..worlds::HUE_COUNT {
                    let (c, name) = (worlds::hue_rgb(i as u8), worlds::hue_name(i as u8));
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                    let on = menu.worlds.hue as usize == i;
                    let p = ui.painter();
                    p.rect_filled(r.shrink(if on { 2.0 } else { 3.0 }), 2.0, color_of(c));
                    if on {
                        p.rect_stroke(
                            r,
                            2.0,
                            egui::Stroke::new(2.0, color(theme::CREAM)),
                            egui::StrokeKind::Inside,
                        );
                    }
                    if resp.on_hover_text(name).clicked() {
                        menu.worlds.hue = i as u8;
                    }
                }
            });
            if let Some(why) = &menu.worlds.error {
                ui.label(
                    RichText::new(why)
                        .size(theme::SIZE_CAPTION)
                        .color(color(theme::EMBER)),
                );
            }
        });
        ui.add_space(theme::SPACE_M);
        reveal::element(ui, cas.at(5), |ui| {
            let half = (ui.available_width() - theme::SPACE_S) * 0.5;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = theme::SPACE_S;
                let b = widgets::button_lead(
                    ui,
                    "Back",
                    Tone::Stone,
                    half,
                    true,
                    None,
                    widgets::ICON_LEAD,
                );
                icons::draw_icon(
                    ui.painter(),
                    widgets::face_rect(&b).left_center() + Vec2::new(icons::ICON_X, 0.0),
                    Icon::Back,
                    theme::EMBER,
                    1.0,
                );
                back = b.clicked();
                let c = widgets::button_lead(
                    ui,
                    "Create",
                    Tone::Primary,
                    half,
                    true,
                    None,
                    widgets::ICON_LEAD,
                );
                icons::draw_icon(
                    ui.painter(),
                    widgets::face_rect(&c).left_center() + Vec2::new(icons::ICON_X, 0.0),
                    Icon::Plus,
                    theme::SHADE,
                    1.0,
                );
                create = c.clicked();
            });
        });
        if let Some(r) = seed_resp {
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                create = true;
            }
        }
    });
    if back {
        menu.escape();
    }
    if create {
        let seed = menu.worlds.effective_seed();
        match worlds::create_hued(
            terrane_app::seed::saves_dir(),
            &menu.worlds.name,
            seed,
            menu.worlds.size,
            Some(menu.worlds.hue),
        ) {
            Ok(w) => {
                menu.worlds.error = None;
                acts.push(Act::OpenWorld(w.id));
            }
            Err(e) => menu.worlds.error = Some(format!("Could not save the new world: {e}")),
        }
    }
}

impl Menu {
    /// Open the world list from the title's Play.
    pub fn open_worlds(&mut self) {
        self.worlds.loaded = false;
        self.go(Page::Worlds);
    }

    /// Open the New World screen from the list.
    pub fn open_new_world(&mut self) {
        self.worlds.reset_form();
        self.go(Page::NewWorld);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_seed_uses_the_one_picked_at_open() {
        let mut s = State::default();
        s.pending = 4242;
        assert_eq!(s.effective_seed(), 4242);
        s.seed = "  ".into();
        assert_eq!(s.effective_seed(), 4242);
        s.seed = "2026".into();
        assert_eq!(s.effective_seed(), 2026);
        s.seed = "cairn".into();
        assert_eq!(s.effective_seed(), terrane_app::seed::from_text("cairn"));
    }

    #[test]
    fn opening_the_form_picks_a_new_pending_seed_and_forgets_the_last_warm() {
        let mut s = State::default();
        s.warm_for = Some(5);
        s.reset_form();
        assert!(s.warm_for.is_none());
        assert!(s.pending <= terrane_app::seed::RANDOM_MAX);
    }
}
