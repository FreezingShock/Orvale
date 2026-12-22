//! The options page: a column of tabs (Graphics, Performance, Sound, Controls, Interface) down the left, and the settings
//! of the chosen tab on the right. Opened from the title screen or the pause menu; Back or Esc returns to
//! where it was opened from.
use super::icons::{self, Icon};
use super::liquid;
use super::look::body_font;
use super::look::{self, color, display};
use super::search::Hit;
use super::widgets::{self, Tone};
use super::{Menu, Tab};
use egui::{Align, Context, Layout, Margin, RichText, Stroke, Ui};
use orvale_core::graphics_preset;
use orvale_core::settings::{Settings, DEFAULT_KEYS};
use orvale_core::theme;
use std::cell::Cell;
use terrane_app::hud::streak::ICON_CHOICES;
use terrane_app::keys::{Action, Map, Section};
use terrane_app::map::draw::Frame;
use terrane_app::targets;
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
/// Width of the search bar in the header.
const SEARCH_WIDTH: f32 = 300.0;
/// Widest a bind button gets, and the widest Reset and Unbind buttons beside it.
const KEY_WIDTH: f32 = 170.0;
const SMALL_WIDTH: f32 = 84.0;

/// The tabs, top to bottom: (name, tab, icon).
const TABS: [(&str, Tab, Icon); 5] = [
    ("Graphics", Tab::Graphics, Icon::Eye),
    ("Performance", Tab::Performance, Icon::Gauge),
    ("Sound", Tab::Sound, Icon::Speaker),
    ("Controls", Tab::Controls, Icon::Keys),
    ("Interface", Tab::Interface, Icon::Panel),
];

fn tab_name(tab: Tab) -> &'static str {
    TABS.iter().find(|t| t.1 == tab).map_or("", |t| t.0)
}

/// One setting on the page. Its `draw` is the real control, so the tabs and the search draw the same thing: a search
/// result is the setting itself, not a link to it.
struct Def {
    tab: Tab,
    /// The heading it sits under on its tab, and in a search result's crumb.
    group: &'static str,
    /// The row label, also the name the search lists it by.
    label: &'static str,
    /// Other words that find it.
    words: &'static str,
    /// One line of what it does and what it costs, shown as a tip on hover.
    tip: &'static str,
    draw: fn(&mut Ui, &mut Settings),
}

fn slide(
    ui: &mut Ui,
    label: &str,
    v: f64,
    range: (f64, f64),
    step: Option<f64>,
    shown: String,
) -> Option<f64> {
    widgets::slider(ui, label, v, range, step, &shown, None)
}

const OFF_LOW_HIGH: [&str; 3] = ["Off", "Low", "High"];

/// Every setting that is a plain row, in page order. Binds are drawn from the keys instead (see `controls`).
const DEFS: &[Def] = &[
    Def {
        tab: Tab::Graphics,
        group: "View",
        label: "Render distance",
        words: "view distance chunks draw far",
        tip: "How many chunks are drawn each way. The biggest cost on a weak machine.",
        draw: |ui, s| {
            if let Some(v) = slide(ui, "Render distance", s.view_distance as f64, (2.0, 12.0), Some(2.0), format!("{} chunks", s.view_distance)) {
                s.view_distance = v.round() as i32;
            }
        },
    },
    Def {
        tab: Tab::Graphics,
        group: "View",
        label: "Detail levels",
        words: "lod levels",
        tip: "How many coarser rings are drawn past the near world. More levels reach farther.",
        draw: |ui, s| {
            if let Some(v) = slide(ui, "Detail levels", s.detail_levels as f64, (3.0, 6.0), Some(1.0), format!("{}", s.detail_levels)) {
                s.detail_levels = v.round() as u8;
            }
        },
    },
    Def {
        tab: Tab::Graphics,
        group: "View",
        label: "Field of view",
        words: "fov zoom",
        tip: "How wide the camera sees, in degrees.",
        draw: |ui, s| {
            if let Some(v) = slide(ui, "Field of view", s.fov_deg as f64, (40.0, 90.0), Some(1.0), format!("{:.0}°", s.fov_deg)) {
                s.fov_deg = v as f32;
            }
        },
    },
    Def {
        tab: Tab::Graphics,
        group: "Look",
        label: "Leaf quality",
        words: "leaves trees foliage",
        tip: "Solid is cubes. Fancy adds the bushy edge. Leaves are the second-biggest cost.",
        draw: |ui, s| {
            if let Some(i) = choice(ui, "Leaf quality", &["Solid", "Fast", "Balanced", "Fancy"], s.leaf_quality.min(3) as usize) {
                s.leaf_quality = i as u8;
            }
        },
    },
    Def {
        tab: Tab::Graphics,
        group: "Look",
        label: "Cloud quality",
        words: "clouds sky volumetric",
        tip: "The volumetric clouds. High to Off saves about a fifth of the frame time on a mid GPU.",
        draw: |ui, s| {
            if let Some(i) = choice(ui, "Cloud quality", &OFF_LOW_HIGH, s.cloud_quality.min(2) as usize) {
                s.cloud_quality = i as u8;
            }
        },
    },
    Def {
        tab: Tab::Graphics,
        group: "Look",
        label: "Smooth lighting",
        words: "ambient occlusion shade",
        tip: "Soft shade in the corners where blocks meet. Cheap.",
        draw: |ui, s| {
            widgets::toggle(ui, "Smooth lighting", &mut s.smooth_lighting, None);
        },
    },
    Def {
        tab: Tab::Graphics,
        group: "Window",
        label: "Fullscreen",
        words: "window borderless",
        tip: "Borderless fullscreen. Read when the game starts.",
        draw: |ui, s| {
            widgets::toggle(ui, "Fullscreen", &mut s.fullscreen, None);
        },
    },
    Def {
        tab: Tab::Graphics,
        group: "Window",
        label: "V-sync",
        words: "vsync tearing sync",
        tip: "Waits for the screen before each frame. Stops tearing, adds a little delay.",
        draw: |ui, s| {
            widgets::toggle(ui, "V-sync", &mut s.vsync, None);
        },
    },
    Def {
        tab: Tab::Performance,
        group: "Frame rate",
        label: "Frame cap",
        words: "fps limit 30 60",
        tip: "Stops the game drawing faster than this. Saves power on a laptop.",
        draw: |ui, s| {
            // Stored order keeps the old values (0 off, 1 = 30, 2 = 60); the new caps follow.
            if let Some(i) = choice(
                ui,
                "Frame cap",
                &["Unlimited", "30", "60", "75", "90", "120", "144", "165", "240", "Match monitor"],
                s.frame_cap.min(9) as usize,
            ) {
                s.frame_cap = i as u8;
            }
        },
    },
    Def {
        tab: Tab::Performance,
        group: "Frame rate",
        label: "Unfocused cap",
        words: "background minimized unfocused fps limit idle",
        tip: "Frame cap while the window is in the background (1 is the lightest). Minimized draws nothing. Furnaces, time and weather catch up when you return.",
        draw: |ui, s| {
            if let Some(i) = choice(ui, "Unfocused cap", &["Same", "30", "15", "5", "1"], s.bg_frame_cap.min(4) as usize) {
                s.bg_frame_cap = i as u8;
            }
        },
    },
    Def {
        tab: Tab::Performance,
        group: "Frame rate",
        label: "Battery saver",
        words: "power laptop",
        tip: "30 FPS, no cloud shadows, fast leaves. Your own values come back when it is off.",
        draw: |ui, s| {
            widgets::toggle(ui, "Battery saver", &mut s.battery_saver, None);
        },
    },
    Def {
        tab: Tab::Performance,
        group: "Frame rate",
        label: "Saver on battery",
        words: "power laptop auto",
        tip: "Turns the saver on by itself while the laptop runs on battery.",
        draw: |ui, s| {
            widgets::toggle(ui, "Saver on battery", &mut s.auto_battery_saver, None);
        },
    },
    Def {
        tab: Tab::Performance,
        group: "Costly passes (next launch)",
        label: "God rays",
        words: "light shafts sun sky",
        tip: "The light shafts, one screen pass. About 8 ms on a 3060 Ti at High. Read at start.",
        draw: |ui, s| {
            if let Some(i) = choice(ui, "God rays", &OFF_LOW_HIGH, s.godrays.min(2) as usize) {
                s.godrays = i as u8;
            }
        },
    },
    Def {
        tab: Tab::Performance,
        group: "Costly passes (next launch)",
        label: "Half-resolution sky",
        words: "sky half clouds cheaper",
        tip: "Draws the sky at a quarter of the pixels. Cheaper, a little softer. Read at start.",
        draw: |ui, s| {
            widgets::toggle(ui, "Half-resolution sky", &mut s.sky_half, None);
        },
    },
    Def {
        tab: Tab::Performance,
        group: "Costly passes (next launch)",
        label: "Ground blend",
        words: "connected ground textures edges",
        tip: "Soft edges where ground blocks meet. Measured as free on the PC. Read at start.",
        draw: |ui, s| {
            widgets::toggle(ui, "Ground blend", &mut s.ground_blend, None);
        },
    },
    Def {
        tab: Tab::Performance,
        group: "Costly passes (next launch)",
        label: "Block pixel art",
        words: "block art patterns flat colours",
        tip: "Off draws flat palette colours, for timing. Read at start.",
        draw: |ui, s| {
            widgets::toggle(ui, "Block pixel art", &mut s.block_art, None);
        },
    },
    Def {
        tab: Tab::Performance,
        group: "Loading",
        label: "Seed switch",
        words: "world change ring assemble",
        tip: "How a new world comes in: Ring grows it from the middle, Assemble raises chunks as they arrive.",
        draw: |ui, s| {
            if let Some(i) = choice(ui, "Seed switch", &["Ring", "Assemble"], s.seed_switch.min(1) as usize) {
                s.seed_switch = i as u8;
            }
        },
    },
    Def {
        tab: Tab::Performance,
        group: "Loading",
        label: "Mesh threads",
        words: "worker threads cpu cores chunks",
        tip: "Threads that build chunk meshes. Auto uses the cores minus two. Read at start.",
        draw: |ui, s| {
            let shown = if s.worker_threads == 0 { "Auto".to_string() } else { format!("{}", s.worker_threads) };
            if let Some(v) = slide(ui, "Mesh threads", s.worker_threads as f64, (0.0, 16.0), Some(1.0), shown) {
                s.worker_threads = v.round() as u8;
            }
        },
    },
    Def {
        tab: Tab::Performance,
        group: "Testing (next launch)",
        label: "GPU timer",
        words: "gpu time frame profiler f3 debug",
        tip: "Times the GPU passes for the F3 plate. The timer itself costs a little. Read at start.",
        draw: |ui, s| {
            if let Some(i) = choice(ui, "GPU timer", &["Off", "With F3", "Always"], s.gpu_timer.min(2) as usize) {
                s.gpu_timer = i as u8;
            }
        },
    },
    Def {
        tab: Tab::Sound,
        group: "Volume",
        label: "Master volume",
        words: "audio loudness",
        tip: "Scales every sound.",
        draw: |ui, s| volume(ui, "Master volume", &mut s.master_volume),
    },
    Def {
        tab: Tab::Sound,
        group: "Volume",
        label: "Music volume",
        words: "audio",
        tip: "The score: calm tracks that arrive slowly, by place, time and mode. 0 turns it off.",
        draw: |ui, s| volume(ui, "Music volume", &mut s.music_volume),
    },
    Def {
        tab: Tab::Sound,
        group: "Volume",
        label: "World volume",
        words: "audio effects blocks footsteps",
        tip: "Blocks, footsteps and landings.",
        draw: |ui, s| volume(ui, "World volume", &mut s.effects_volume),
    },
    Def {
        tab: Tab::Sound,
        group: "Volume",
        label: "UI volume",
        words: "audio menus",
        tip: "Menus, slots, chat and level-ups.",
        draw: |ui, s| volume(ui, "UI volume", &mut s.ui_volume),
    },
    Def {
        tab: Tab::Sound,
        group: "Volume",
        label: "Ambient volume",
        words: "audio ambience wind water birds night cave",
        tip: "Wind, water, birds, crickets and the hum of caves.",
        draw: |ui, s| volume(ui, "Ambient volume", &mut s.ambient_volume),
    },
    Def {
        tab: Tab::Controls,
        group: "Mouse and camera",
        label: "Mouse sensitivity",
        words: "look aim speed",
        tip: "How fast the mouse turns the view.",
        draw: |ui, s| {
            if let Some(v) = slide(ui, "Mouse sensitivity", s.mouse_sensitivity as f64, (0.25, 3.0), None, format!("{:.2}×", s.mouse_sensitivity)) {
                s.mouse_sensitivity = v as f32;
            }
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Mouse and camera",
        label: "Invert vertical look",
        words: "invert y mouse",
        tip: "Moving the mouse up looks down.",
        draw: |ui, s| {
            widgets::toggle(ui, "Invert vertical look", &mut s.invert_y, None);
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Mouse and camera",
        label: "Smooth mouse look",
        words: "camera",
        tip: "Eases the turn over a few frames. Off is the raw feel.",
        draw: |ui, s| {
            widgets::toggle(ui, "Smooth mouse look", &mut s.smooth_look, None);
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Mouse and camera",
        label: "Head bob and landing dip",
        words: "camera walk",
        tip: "The eye bobs while walking and dips on a landing.",
        draw: |ui, s| {
            widgets::toggle(ui, "Head bob and landing dip", &mut s.head_bob, None);
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Mouse and camera",
        label: "Camera shake",
        words: "screen shake camera damage hit crit slam landing trauma",
        tip: "A small shake when you take damage, land a crit or a slam, or hit the ground hard.",
        draw: |ui, s| {
            widgets::toggle(ui, "Camera shake", &mut s.screen_shake, None);
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Mouse and camera",
        label: "Camera shake strength",
        words: "screen shake camera strength amount",
        tip: "How strong the shake is. Needs Camera shake on.",
        draw: |ui, s| {
            if let Some(v) = slide(ui, "Camera shake strength", s.shake_strength as f64, (0.25, 1.5), None, format!("{:.2}×", s.shake_strength)) {
                s.shake_strength = v as f32;
            }
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Mouse and camera",
        label: "Field of view effects",
        words: "fov sprint zoom bow draw widen camera",
        tip: "The view widens a little when you sprint and narrows as you draw a bow.",
        draw: |ui, s| {
            widgets::toggle(ui, "Field of view effects", &mut s.fov_effects, None);
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Mouse and camera",
        label: "Head bob height",
        words: "camera walk bob amount",
        tip: "How far the eye rises and falls as you walk. Needs Head bob on.",
        draw: |ui, s| {
            if let Some(v) = slide(ui, "Head bob height", s.bob_amount as f64, (0.25, 1.5), None, format!("{:.2}×", s.bob_amount)) {
                s.bob_amount = v as f32;
            }
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Movement",
        label: "Crisp stops",
        words: "movement slide ice momentum stop friction",
        tip: "Letting go of the walk keys stops you at once on the ground. Off brings back the softer glide.",
        draw: |ui, s| {
            widgets::toggle(ui, "Crisp stops", &mut s.crisp_stop, None);
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Movement",
        label: "Snappy feel",
        words: "movement air control swim landing sprint fov stairs step floaty",
        tip: "Firmer steering in the air and in water, a quicker landing, a wider view while sprinting and a smooth step up stairs. Off brings back the old floaty values.",
        draw: |ui, s| {
            widgets::toggle(ui, "Snappy feel", &mut s.snappy_feel, None);
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Mouse and camera",
        label: "Sword slash trail",
        words: "combat sword swing blade",
        tip: "A faint trail follows the blade through each hit.",
        draw: |ui, s| {
            widgets::toggle(ui, "Sword slash trail", &mut s.slash_trail, None);
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Mouse and camera",
        label: "Enchant outline",
        words: "enchanted item held hand rarity outline glow rim",
        tip: "A rarity-coloured outline round an enchanted item in your hand. With the glint also on you get both; turn one off to keep only the other.",
        draw: |ui, s| {
            widgets::toggle(ui, "Enchant outline", &mut s.enchant_outline, None);
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Mouse and camera",
        label: "Enchant glint",
        words: "enchanted item held hand rarity glint shine shimmer sparkle",
        tip: "A rarity-coloured shimmer with a band sweeping over an enchanted item in your hand.",
        draw: |ui, s| {
            widgets::toggle(ui, "Enchant glint", &mut s.enchant_glint, None);
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Mouse and camera",
        label: "Screen flash",
        words: "combat crit critical level flash glow screen",
        tip: "A soft glow at the screen's edges on a critical hit and a level up.",
        draw: |ui, s| {
            widgets::toggle(ui, "Screen flash", &mut s.screen_flash, None);
        },
    },
    Def {
        tab: Tab::Controls,
        group: "Mouse and camera",
        label: "Weighty hits",
        words: "combat hit stop knockback feel weight freeze creature",
        tip: "Crits and kills pause the swing a little longer, and heavy creatures are pushed less than light ones.",
        draw: |ui, s| {
            widgets::toggle(ui, "Weighty hits", &mut s.combat_feel, None);
        },
    },
    Def {
        tab: Tab::Interface,
        group: "Screen",
        label: "Menu and HUD size",
        words: "gui scale ui",
        tip: "The size of menus and the HUD.",
        draw: |ui, s| {
            if let Some(v) = slide(ui, "Menu and HUD size", s.gui_scale as f64, (0.75, 1.5), Some(0.25), format!("{:.0}%", s.gui_scale * 100.0)) {
                s.gui_scale = v as f32;
            }
        },
    },
    Def {
        tab: Tab::Interface,
        group: "Screen",
        label: "FPS counter",
        words: "frame rate",
        tip: "The frame rate in the top left corner.",
        draw: |ui, s| {
            widgets::toggle(ui, "FPS counter", &mut s.show_fps, None);
        },
    },
    Def {
        tab: Tab::Interface,
        group: "Screen",
        label: "Shift bar",
        words: "hotbar stack beside sprint",
        tip: "Where the sprint bar sits: above the vitals, or beside the hotbar.",
        draw: |ui, s| {
            if let Some(i) = choice(ui, "Shift bar", &["Stack", "Beside"], usize::from(s.shift_bar)) {
                s.shift_bar = i as u8;
            }
        },
    },
    Def {
        tab: Tab::Interface,
        group: "Screen",
        label: "Pickup burst icons",
        words: "items collect streak explode fly hotbar sack particles performance",
        tip: "When you stop collecting, the item bursts into tiny icons that fly to where it went. This is the most on screen at once.",
        draw: |ui, s| {
            let now = ICON_CHOICES.iter().position(|&n| n >= s.pickup_icons).unwrap_or(ICON_CHOICES.len() - 1);
            if let Some(i) = choice(ui, "Pickup burst icons", &["Off", "16", "32", "48", "64"], now) {
                s.pickup_icons = ICON_CHOICES[i];
            }
        },
    },
    Def {
        tab: Tab::Interface,
        group: "Screen",
        label: "Roman numeral enchant levels",
        words: "enchant enchantment level numbers tooltip roman",
        tip: "Enchant levels in tooltips as Roman numerals (V), or as plain numbers (5).",
        draw: |ui, s| {
            widgets::toggle(ui, "Roman numeral enchant levels", &mut s.roman_numerals, None);
        },
    },
    Def {
        tab: Tab::Interface,
        group: "Minimap",
        label: "Show the minimap",
        words: "map",
        tip: "The minimap in the top right corner.",
        draw: |ui, s| {
            widgets::toggle(ui, "Show the minimap", &mut s.minimap, None);
        },
    },
    Def {
        tab: Tab::Interface,
        group: "Minimap",
        label: "Minimap shape",
        words: "minimap frame circle shape plate hexagon",
        tip: "The shape of the minimap's frame.",
        draw: |ui, s| {
            let shapes: Vec<&str> = Frame::ALL.iter().map(|f| f.label()).collect();
            if let Some(i) = choice(ui, "Minimap shape", &shapes, usize::from(s.minimap_shape)) {
                s.minimap_shape = i as u8;
            }
        },
    },
    Def {
        tab: Tab::Interface,
        group: "Minimap",
        label: "Minimap size",
        words: "minimap",
        tip: "How big the minimap is, in interface points.",
        draw: |ui, s| {
            if let Some(v) = slide(ui, "Minimap size", f64::from(s.minimap_size), (120.0, 280.0), Some(20.0), format!("{}", s.minimap_size)) {
                s.minimap_size = v.round() as u16;
            }
        },
    },
    Def {
        tab: Tab::Interface,
        group: "Minimap",
        label: "Blocks across",
        words: "minimap zoom span",
        tip: "How many blocks the minimap shows from side to side. Fewer is closer.",
        draw: |ui, s| {
            if let Some(v) = slide(ui, "Blocks across", f64::from(s.minimap_span), (48.0, 512.0), Some(16.0), format!("{}", s.minimap_span)) {
                s.minimap_span = v.round() as u16;
            }
        },
    },
    Def {
        tab: Tab::Interface,
        group: "Minimap",
        label: "Turn with you (facing up)",
        words: "minimap rotate north",
        tip: "The map turns with you so ahead is always up.",
        draw: |ui, s| {
            widgets::toggle(ui, "Turn with you (facing up)", &mut s.minimap_rotate, None);
        },
    },
    Def {
        tab: Tab::Interface,
        group: "Minimap",
        label: "Info sidebar",
        words: "sidebar info quest weather dusk session xp companion",
        tip: "A panel under the minimap: time to dusk, weather, your quest, XP gained this session and your companion.",
        draw: |ui, s| {
            widgets::toggle(ui, "Info sidebar", &mut s.info_side, None);
        },
    },
];

fn volume(ui: &mut Ui, label: &str, value: &mut u8) {
    if let Some(v) = slide(
        ui,
        label,
        *value as f64,
        (0.0, 100.0),
        Some(5.0),
        format!("{}%", *value),
    ) {
        *value = v.round() as u8;
    }
}

/// The options page, drawn as one layer of the pause morph (see `pause::show`), so it fades and grows in and out
/// with the other pages. `opacity` fades it and `active` says whether it takes input. The dimmed world behind it is
/// drawn by the morph too.
pub fn page(ctx: &Context, menu: &mut Menu, s: &mut Settings, opacity: f32, active: bool) {
    // Tooltips read the numeral style from the enchant module, so a change here shows on the next tooltip.
    orvale_core::gameplay::enchant::set_roman(s.roman_numerals);
    let screen = ctx.content_rect();
    let width = PAGE_WIDTH.min(screen.width() - 64.0);
    let page =
        egui::Rect::from_center_size(screen.center(), egui::vec2(width, screen.height() - 64.0));
    // The search: settings match in `DEFS` and the binds, and show as their real controls. Hits that belong to
    // another menu (a recipe) come from the providers and are listed as links under them.
    let all = menu.search.results(&catalogue(s));
    let (own, pages): (Vec<Hit>, Vec<Hit>) = all.into_iter().partition(|h| h.target == OWN);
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
                ui.painter().extend(look::trim_shapes(ui.ctx(), page));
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
                            header(ui, menu, own.len() + pages.len())
                        });
                    if enter {
                        // Enter opens the first hit that lives in another menu; settings are already on screen.
                        if let Some(hit) = pages.get(menu.search.selected).cloned() {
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
                            let scroll_id = if searching {
                                egui::Id::unique("options_search")
                            } else {
                                egui::Id::unique(("options_tab", tab as u8))
                            };
                            terrane_app::menu::scroll::area(
                                ui,
                                scroll_id,
                                body_h,
                                terrane_app::menu::scroll::NOTCH_PX,
                                &super::scroll_look(),
                                |ui| {
                                    if searching {
                                        results_pane(ui, s, menu, &own, &pages);
                                        return;
                                    }
                                    match tab {
                                        Tab::Controls => controls(ui, s, menu, tab_p, focus),
                                        _ => plain_tab(ui, s, tab, tab_p, focus),
                                    }
                                },
                            );
                        });
                    });
                },
            );
        });
    // Scale about the screen's centre, as the pause panels do (see `pause::show`).
    let (_, scale) = liquid::layer(ctx);
    ctx.set_transform_layer(
        shown.response.layer_id,
        egui::emath::TSTransform::new(screen.center().to_vec2() * (1.0 - scale), scale),
    );
    ctx.move_to_top(shown.response.layer_id);
}

/// The header: the options mark, the title and, on the right, the search bar. Returns true when Enter was pressed
/// in the bar.
fn header(ui: &mut Ui, menu: &mut Menu, count: usize) -> bool {
    let enter = ui.horizontal(|ui| {
        // A glass plate with the sliders mark: this page is the options, so it wears the options icon, not the cairn.
        let (mark, _) = ui.allocate_exact_size(egui::vec2(56.0, 56.0), egui::Sense::hover());
        let plate = mark.shrink(6.0);
        look::chamfer_fill(ui.painter(), plate, 6.0, look::alpha(theme::DUSK, 0.85));
        look::chamfer_line(
            ui.painter(),
            plate,
            6.0,
            Stroke::new(1.0_f32, look::alpha(theme::EMBER, 0.7)),
        );
        icons::draw_icon(
            ui.painter(),
            plate.center(),
            Icon::Sliders,
            theme::EMBER,
            1.5,
        );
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
    // The tabs and Back come in one after another, as the page opens (items 1 to 6; the header is 0).
    let cas = Cascade::new(p, 7, RISE);
    ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
        ui.set_width(RAIL);
        for (k, (label, tab, icon)) in TABS.into_iter().enumerate() {
            let current = menu.tab == tab && !menu.search.active();
            let (clicked, rect) = reveal::element(ui, cas.at(k + 1), |ui| {
                widgets::tab_lead(ui, label, current, None, 30.0)
            });
            let ink = if current { theme::EMBER } else { theme::MUTED };
            icons::draw_icon(
                ui.painter(),
                egui::pos2(rect.left() + 32.0, rect.center().y),
                icon,
                ink,
                0.9,
            );
            if clicked {
                menu.search.clear();
                menu.set_tab(tab);
            }
            ui.add_space(4.0);
        }
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            if reveal::element(ui, cas.at(6), |ui| {
                widgets::button(ui, "Back", Tone::Stone, RAIL, true, None).clicked()
            }) {
                menu.escape();
            }
        });
    });
}

/// A tab made only of `DEFS` rows: its groups in order, each under its heading. The Graphics tab starts with the
/// preset row, the same three presets as the launcher.
fn plain_tab(ui: &mut Ui, s: &mut Settings, tab: Tab, p: f32, focus: Focus) {
    let defs: Vec<&Def> = DEFS.iter().filter(|d| d.tab == tab).collect();
    let rows = Rows::new(p, defs.len() + 12, &focus);
    rows.row(ui, tab_name(tab), |ui| widgets::heading(ui, tab_name(tab)));
    if tab == Tab::Graphics {
        preset_row(ui, s, &rows);
        ui.add_space(8.0);
    }
    if tab == Tab::Performance {
        rows.row(ui, "", |ui| {
            caption(
                ui,
                "Each cost is its own switch, for finding what slows a machine. Rows marked next launch are read when the game starts; a variable on the command line still wins.",
            )
        });
        ui.add_space(8.0);
    }
    if tab == Tab::Sound {
        rows.row(ui, "", |ui| {
            caption(ui, "Master scales every sound. World covers blocks and footsteps; UI covers menus and slots. Music comes and goes on its own, with quiet between tracks.")
        });
        ui.add_space(8.0);
    }
    let mut group = "";
    for d in defs {
        if d.group != group {
            group = d.group;
            if tab != Tab::Sound || group != "Volume" {
                ui.add_space(12.0);
                rows.row(ui, "", |ui| subheading(ui, group));
            }
        }
        row_with_tip(ui, &rows, d, s);
        ui.add_space(4.0);
    }
}

/// A row from `DEFS`, with its tip on hover.
fn row_with_tip(ui: &mut Ui, rows: &Rows, d: &Def, s: &mut Settings) {
    let top = ui.cursor().min;
    rows.row(ui, d.label, |ui| (d.draw)(ui, s));
    let rect = egui::Rect::from_min_max(top, egui::pos2(ui.max_rect().right(), ui.cursor().min.y));
    tip_on_hover(ui, rect, d.label, d.tip);
}

fn tip_on_hover(ui: &Ui, rect: egui::Rect, title: &str, tip: &str) {
    if tip.is_empty() || !ui.rect_contains_pointer(rect) || !ui.is_enabled() {
        return;
    }
    if let Some(p) = ui.ctx().pointer_hover_pos() {
        // Not while a button is held (a slider drag): the tip would sit on the knob.
        if ui.input(|i| i.pointer.any_down()) {
            return;
        }
        terrane_app::hud::show_label_tip(
            ui.ctx(),
            &terrane_app::hud::LabelTip {
                title,
                title_rgb: theme::EMBER,
                key: None,
                lines: &[tip],
                accent: theme::EMBER,
                bar: None,
            },
            p,
        );
    }
}

fn caption(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .size(theme::SIZE_CAPTION)
            .color(color(theme::FAINT)),
    );
}

/// A group heading inside a tab: smaller than the tab's own heading, cream, with a short ember bar.
fn subheading(ui: &mut Ui, text: &str) {
    ui.horizontal(|ui| {
        let (bar, _) = ui.allocate_exact_size(egui::vec2(3.0, 16.0), egui::Sense::hover());
        ui.painter().rect_filled(bar, 0.0, color(theme::EMBER));
        ui.add_space(4.0);
        ui.label(
            RichText::new(text.to_uppercase())
                .font(look::display_font(theme::SIZE_CAPTION + 1.0))
                .color(color(theme::CREAM)),
        );
    });
    ui.add_space(2.0);
}

/// The preset row: Low, Medium, High, the same bundles the launcher offers. The chosen one is lit while the five
/// settings hold its values; change one by hand and the row reads Custom.
fn preset_row(ui: &mut Ui, s: &mut Settings, rows: &Rows) {
    let now = graphics_preset::detect(s);
    let selected = now.and_then(|p| graphics_preset::PRESETS.iter().position(|q| *q == p));
    if let Some(i) = rows.row(ui, "Preset", |ui| {
        choice_sel(ui, "Preset", &["Low", "Medium", "High"], selected)
    }) {
        graphics_preset::PRESETS[i].apply(s);
    }
    rows.row(ui, "", |ui| {
        let text = match now {
            Some(p) => p.blurb().to_string(),
            None => "Custom. You changed one of the five settings a preset sets (render distance, detail levels, leaves, clouds, smooth lighting).".to_string(),
        };
        caption(ui, &text)
    });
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
    // The bind box matches an action's name, its bind text or its section, without case.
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
    let rows = Rows::new(p, 14 + sections.len() + shown.len(), &focus);
    rows.row(ui, "Controls", |ui| widgets::heading(ui, "Controls"));
    let mut group = "";
    for d in DEFS.iter().filter(|d| d.tab == Tab::Controls) {
        if d.group != group {
            group = d.group;
            rows.row(ui, "", |ui| subheading(ui, group));
        }
        row_with_tip(ui, &rows, d, s);
        ui.add_space(4.0);
    }
    ui.add_space(14.0);
    rows.row(ui, "", |ui| subheading(ui, "Keys"));
    rows.row(ui, "", |ui| {
        caption(
            ui,
            "Click a bind, then press the key you want. Hold Ctrl, Alt or Shift for a combo, or press a mouse button. Backspace clears it, Esc cancels. Esc itself is never bound. Red binds clash.",
        )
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
                            RichText::new("Filter the binds by name or key")
                                .color(color(theme::FAINT)),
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
        ui.add_space(12.0);
        rows.row(ui, "", |ui| subheading(ui, section.title()));
        for action in shown.iter().copied().filter(|a| a.section() == section) {
            rows.row(ui, action.label(), |ui| bind_row(ui, s, &map, menu, action));
            ui.add_space(6.0);
        }
    }
    if shown.is_empty() {
        rows.row(ui, "", |ui| {
            ui.label(
                RichText::new("No bind matches that.")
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

/// One bind: its name on the left (cut short with an ellipsis, never under the buttons), then Reset and Unbind,
/// and the bind button. The buttons shrink with the room, so nothing runs past the panel. A bind that another
/// action also uses is shown in red, and its tooltip names the other action.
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
    let avail = ui.available_width();
    let key_w = (avail * 0.30).clamp(110.0, KEY_WIDTH);
    let small_w = (avail * 0.13).clamp(60.0, SMALL_WIDTH);
    let buttons_w = key_w + 2.0 * small_w + 3.0 * theme::SPACE_S;
    let label_w = (avail - buttons_w).max(40.0);
    ui.allocate_ui_with_layout(
        egui::vec2(avail, theme::BUTTON_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            let ink = if clashes.is_empty() {
                theme::MUTED
            } else {
                CLASH_INK
            };
            ui.allocate_ui_with_layout(
                egui::vec2(label_w, theme::BUTTON_HEIGHT),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(action.label())
                                .size(theme::SIZE_BODY)
                                .color(color(ink)),
                        )
                        .truncate(),
                    );
                },
            );
            ui.spacing_mut().item_spacing.x = theme::SPACE_S;
            let tone = if !clashes.is_empty() {
                Tone::Clash
            } else if listening {
                Tone::Primary
            } else {
                Tone::Stone
            };
            let resp = widgets::button(ui, &text, tone, key_w, true, None);
            if !clashes.is_empty() {
                let names: Vec<&str> = clashes.iter().map(|a| a.label()).collect();
                resp.clone()
                    .on_hover_text(format!("Also bound to: {}", names.join(", ")));
            }
            if resp.clicked() {
                menu.listening = Some(i);
            }
            if widgets::button(ui, "Reset", Tone::Stone, small_w, !is_default, None).clicked() {
                s.keys[i] = DEFAULT_KEYS[i].to_string();
                if listening {
                    menu.listening = None;
                }
            }
            if widgets::button(ui, "Unbind", Tone::Stone, small_w, !is_unbound, None).clicked() {
                s.keys[i] = "none".to_string();
                if listening {
                    menu.listening = None;
                }
            }
        },
    );
}

/// A row of choices as text, for a setting with a few named values. See `choice_sel`.
fn choice(ui: &mut Ui, label: &str, options: &[&str], selected: usize) -> Option<usize> {
    choice_sel(ui, label, options, Some(selected))
}

/// How long the mark under the chosen one takes to slide to another choice.
const CHOICE_SLIDE_SECS: f32 = 0.14;
/// The room each side of a choice's word, the gap between two, and the height of a line of them.
const CHOICE_PAD: f32 = 10.0;
const CHOICE_GAP: f32 = 6.0;
const CHOICE_H: f32 = 34.0;

/// Where each choice goes, by its width, from `left`, on lines no wider than `width`. Returns the x of each and its line.
fn wrap_choices(widths: &[f32], width: f32) -> Vec<(f32, usize)> {
    let (mut x, mut line) = (0.0, 0);
    widths
        .iter()
        .map(|w| {
            if x > 0.0 && x + w > width {
                x = 0.0;
                line += 1;
            }
            let at = (x, line);
            x += w + CHOICE_GAP;
            at
        })
        .collect()
}

/// A row of choices. The label sits on the left and the choices against the right edge, where the switches are, when
/// they fit together. When they do not (the frame caps, the minimap shapes), the label takes its own line and the
/// choices wrap under it, at full size: a row that ran wider than the panel pushed every switch below it out of sight.
/// The chosen one is gold over a mark that slides to it, the one under the pointer a lighter gold, and the chosen one a
/// darker gold while another is under the pointer. The rest are light gray. `selected` is None when no choice holds
/// (a Custom preset). Returns the index clicked this frame.
fn choice_sel(
    ui: &mut Ui,
    label: &str,
    options: &[&str],
    selected: Option<usize>,
) -> Option<usize> {
    let width = ui.available_width();
    let font = look::body_font(theme::SIZE_BODY);
    let measure = |text: &str| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font.clone(), color(theme::CREAM))
            .size()
            .x
    };
    let label_w = measure(label);
    let widths: Vec<f32> = options
        .iter()
        .map(|o| measure(o) + 2.0 * CHOICE_PAD)
        .collect();
    let total = widths.iter().sum::<f32>() + CHOICE_GAP * (options.len() as f32 - 1.0);
    let stacked = label_w + 2.0 * CHOICE_PAD + total > width;
    let places = wrap_choices(&widths, width);
    let (label_h, lines) = if stacked {
        (28.0, places.last().map_or(1, |p| p.1 + 1))
    } else {
        (0.0, 1)
    };
    let (rect, row) = ui.allocate_exact_size(
        egui::vec2(width, label_h + CHOICE_H * lines as f32 + 6.0),
        egui::Sense::hover(),
    );
    // The first word's own padding hangs into the margin, so a wrapped line starts under the label.
    let origin = if stacked {
        rect.left_top() + egui::vec2(2.0 - CHOICE_PAD, label_h + 3.0)
    } else {
        egui::pos2(rect.right() - total, rect.top() + 3.0)
    };
    let label_y = if stacked {
        rect.top() + 3.0 + label_h * 0.5
    } else {
        rect.center().y
    };
    ui.painter().text(
        egui::pos2(rect.left() + 2.0, label_y),
        egui::Align2::LEFT_CENTER,
        label,
        font.clone(),
        color(theme::CREAM),
    );
    let cells: Vec<(egui::Rect, egui::Response)> = places
        .iter()
        .zip(&widths)
        .enumerate()
        .map(|(i, ((x, line), w))| {
            let cell = egui::Rect::from_min_size(
                origin + egui::vec2(*x, *line as f32 * CHOICE_H),
                egui::vec2(*w, CHOICE_H),
            );
            targets::note(ui.ctx(), cell, || {
                format!("{}/{}", targets::slug(label), targets::slug(options[i]))
            });
            (
                cell,
                ui.interact(cell, row.id.with(i), egui::Sense::click()),
            )
        })
        .collect();
    let any_hovered = cells.iter().any(|(_, r)| r.hovered());
    let mut clicked = None;
    for (i, (cell, resp)) in cells.iter().enumerate() {
        if resp.clicked() {
            clicked = Some(i);
        }
        let hot = ui
            .ctx()
            .animate_bool_with_time(resp.id.with("hot"), resp.hovered(), 0.10);
        let ink = if selected == Some(i) {
            let dim = ui.ctx().animate_bool_with_time(
                resp.id.with("dim"),
                any_hovered && !resp.hovered(),
                0.10,
            );
            look::mix(theme::EMBER, theme::EMBER_PRESSED, dim)
        } else {
            look::mix(theme::FAINT, theme::GLOW, hot)
        };
        ui.painter().text(
            cell.center(),
            egui::Align2::CENTER_CENTER,
            options[i],
            font.clone(),
            ink,
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    if let Some((cell, _)) = selected.and_then(|i| cells.get(i)) {
        // Measured from the row, so scrolling the page does not make the mark lag behind.
        let ease = |key: &str, to: f32| {
            ui.ctx()
                .animate_value_with_time(row.id.with(key), to, CHOICE_SLIDE_SECS)
        };
        let left = rect.left() + ease("mark_x", cell.left() + CHOICE_PAD - rect.left());
        let wide = ease("mark_w", cell.width() - 2.0 * CHOICE_PAD);
        let y = rect.top() + ease("mark_y", cell.bottom() - 4.0 - rect.top());
        ui.painter().rect_filled(
            egui::Rect::from_min_size(egui::pos2(left, y), egui::vec2(wide, 2.0)),
            0.0,
            color(theme::EMBER),
        );
    }
    clicked
}

/// The `Hit::target` of a setting or bind this page draws itself.
const OWN: &str = "options";

/// Every setting the page lists, for the search: its name, where it lives, and other words that find it. Binds come
/// from the keys, with their current key as a hidden word, so "ctrl" finds what Ctrl does.
fn catalogue(s: &Settings) -> Vec<Hit> {
    let mut out: Vec<Hit> = DEFS
        .iter()
        .map(|d| Hit {
            title: d.label.to_string(),
            crumb: format!("{} · {}", tab_name(d.tab), d.group),
            keys: format!("{} {} {}", tab_name(d.tab), d.group, d.words),
            target: OWN.to_string(),
            focus: d.label.to_string(),
        })
        .collect();
    let map = Map::from_settings(s);
    for action in Action::ALL {
        out.push(Hit {
            title: action.label().to_string(),
            crumb: format!("Controls · {}", action.section().title()),
            keys: format!("controls key bind {}", bind_text(&map, action)),
            target: OWN.to_string(),
            focus: action.label().to_string(),
        });
    }
    out
}

/// Go to a hit that belongs to another menu (a recipe, a Hearthbook page): left in `Menu::pending_jump` for whoever
/// owns that menu. Settings never come here: the search shows them as their controls.
fn jump(menu: &mut Menu, hit: &Hit) {
    menu.pending_jump = Some(hit.clone());
    menu.search.clear();
}

/// The search results: every matching setting as its real control, grouped by tab, best match first inside a tab,
/// then the links to other menus. One page, so a setting from Graphics and one from Controls sit together.
fn results_pane(ui: &mut Ui, s: &mut Settings, menu: &mut Menu, own: &[Hit], pages: &[Hit]) {
    ui.add_space(4.0);
    let terms = menu.search.terms();
    let total = own.len() + pages.len();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!(
                "{} {} for “{}”",
                total,
                if total == 1 { "result" } else { "results" },
                menu.search.text.trim()
            ))
            .size(theme::SIZE_CAPTION)
            .color(color(theme::MUTED)),
        );
    });
    if total == 0 {
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                "Nothing matches that. Try a shorter word, such as “fov”, “clouds” or “jump”.",
            )
            .size(theme::SIZE_BODY)
            .color(color(theme::MUTED)),
        );
        return;
    }
    let map = Map::from_settings(s);
    for tab in TABS.iter().map(|t| t.1) {
        let hits: Vec<&Hit> = own
            .iter()
            .filter(|h| h.crumb.starts_with(tab_name(tab)))
            .collect();
        if hits.is_empty() {
            continue;
        }
        ui.add_space(12.0);
        widgets::heading(ui, tab_name(tab));
        for hit in hits {
            // Where it lives, with the matched letters in gold, then the control itself.
            ui.horizontal(|ui| {
                ui.add_space(2.0);
                let group = hit
                    .crumb
                    .split_once(" · ")
                    .map_or(hit.crumb.as_str(), |c| c.1);
                let job = super::search::highlighted_crumb(group, &terms);
                ui.label(job);
            });
            if let Some(d) = DEFS
                .iter()
                .find(|d| d.label == hit.title && hit.crumb.starts_with(tab_name(d.tab)))
            {
                let top = ui.cursor().min;
                (d.draw)(ui, s);
                let rect = egui::Rect::from_min_max(
                    top,
                    egui::pos2(ui.max_rect().right(), ui.cursor().min.y),
                );
                tip_on_hover(ui, rect, d.label, d.tip);
            } else if let Some(action) = Action::ALL.into_iter().find(|a| a.label() == hit.title) {
                bind_row(ui, s, &map, menu, action);
            }
            ui.add_space(6.0);
        }
    }
    if !pages.is_empty() {
        ui.add_space(12.0);
        widgets::heading(ui, "Elsewhere in the game");
        if let Some(i) = menu.search.list(ui, pages) {
            let hit = pages[i].clone();
            jump(menu, &hit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_wrap_inside_the_row() {
        let widths = [80.0; 10];
        let at = wrap_choices(&widths, 300.0);
        assert!(at.iter().all(|(x, _)| x + 80.0 <= 300.0));
        assert_eq!(at.last().unwrap().1, 3);
        assert_eq!(wrap_choices(&[400.0], 300.0), vec![(0.0, 0)]);
    }

    #[test]
    fn every_setting_is_listed_once_and_the_search_finds_it() {
        let s = Settings::default();
        let cat = catalogue(&s);
        for d in DEFS {
            assert_eq!(
                DEFS.iter().filter(|e| e.label == d.label).count(),
                1,
                "{} is listed twice",
                d.label
            );
            let terms = crate::menu::search::terms_of(d.label);
            let r = crate::menu::search::rank(cat.clone(), &terms);
            assert!(
                r.iter().any(|h| h.title == d.label),
                "{} not found",
                d.label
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

    #[test]
    fn the_search_finds_settings_across_tabs() {
        let cat = catalogue(&Settings::default());
        let r = crate::menu::search::rank(cat, &crate::menu::search::terms_of("sky"));
        let tabs: Vec<&str> = r
            .iter()
            .map(|h| h.crumb.split(' ').next().unwrap())
            .collect();
        assert!(tabs.contains(&"Graphics") && tabs.contains(&"Performance"));
    }
}
