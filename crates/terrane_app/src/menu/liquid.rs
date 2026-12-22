//! The liquid glass theme: the menus as real glass over the blurred world (see `terrane_ui::glass`).
//! Stone is the default look; glass is switched on by `TERRANE_MENU_THEME=glass`, or by a capture
//! preset with `+glass` in its name (for example `far_view+pause+glass`).
//!
//! The menu code calls these helpers where it would paint a stone fill. Each helper records a glass
//! panel for this frame. The app draws the panels in the order they were recorded, before egui paints
//! the text, lines and icons on top. The look (tints, refraction, corner radii) lives here, so the
//! engine stays free of it.
use super::widgets::{State, Tone};
use egui::{Context, Id, Rect, Ui};
use orvale_core::theme::{self, Rgb};
use terrane_ui::glass::Panel;

/// A tint: colour and how much of it covers the blur, 0 to 1.
pub type Tint = (Rgb, f32);

const ON: &str = "liquid_on";
const SINK: &str = "liquid_sink";

/// Glass panels are drawn with this corner radius, in points.
pub const PANEL_RADIUS: f32 = 10.0;
/// Buttons and fields.
pub const BUTTON_RADIUS: f32 = 8.0;
/// How far the rim of a panel bends the view, in points.
const PANEL_REFRACT: f32 = 26.0;
const BUTTON_REFRACT: f32 = 9.0;

/// Panels: the brand's night gradient, blue at the top and near-black purple at the foot.
const SHEET_TOP: Tint = (theme::BRAND_NIGHT_TOP, 0.80);
const SHEET_BOTTOM: Tint = (theme::BRAND_NIGHT_BOTTOM, 0.88);

/// The pause, seed and options screens: the world blurred and cooled.
pub const DIM_TOP: Tint = ([0x1E, 0x22, 0x33], 0.38);
pub const DIM_BOTTOM: Tint = ([0x3B, 0x35, 0x50], 0.50);

/// Whether the menus are glass. Glass is the default: `TERRANE_MENU_THEME=stone` turns it off for the whole run.
pub fn wanted_by_env() -> bool {
    !std::env::var("TERRANE_MENU_THEME").is_ok_and(|v| v.trim().eq_ignore_ascii_case("stone"))
}

/// True when the menus are drawn as glass this frame.
pub fn on(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::unique(ON)))
        .unwrap_or(false)
}

/// Start a frame: say whether it is glass, and clear the panels recorded last frame.
pub fn begin(ctx: &Context, glass: bool) {
    ctx.data_mut(|d| {
        d.insert_temp(Id::unique(ON), glass);
        d.insert_temp(Id::unique(SINK), Vec::<Panel>::new());
    });
}

/// End a frame: the panels recorded this frame, in the order they were recorded.
pub fn end(ctx: &Context) -> Vec<Panel> {
    ctx.data_mut(|d| d.remove_temp::<Vec<Panel>>(Id::unique(SINK)))
        .unwrap_or_default()
}

const LAYER: &str = "liquid_layer";
const SLIDE: &str = "liquid_slide";

/// Move the next glass panels by `offset` points, as the HUD's hide move does. `Vec2::ZERO` clears it.
pub fn set_slide(ctx: &Context, offset: egui::Vec2) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(SLIDE), offset));
}

/// Draw the next panels as one page layer: `opacity` fades their tint, and `scale` shrinks or grows them about the
/// centre of the screen, the same way the layer's egui content is scaled (see `pause::panel`). Outside a layer both
/// are 1. The blur itself cannot be faded from the menu side, so a fading glass panel loses its tint and size but
/// keeps a faint blur until it is gone.
pub fn set_layer(ctx: &Context, opacity: f32, scale: f32) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(LAYER), (opacity, scale)));
}

/// Leave the page layer: panels draw as they always did.
pub fn clear_layer(ctx: &Context) {
    set_layer(ctx, 1.0, 1.0);
    set_gate(ctx, true, true);
    set_morph(ctx, None);
}

const GATE: &str = "liquid_gate";
const MORPH: &str = "liquid_morph";
const LAST_SHEET: &str = "liquid_last_sheet";

/// Set which glass the next page layer may draw. `sheets` is the big panel behind a page; `small` is the glass
/// under its buttons, bars and tabs. A morph draws one sheet only, so the page that is leaving draws neither.
pub fn set_gate(ctx: &Context, sheets: bool, small: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(GATE), (sheets, small)));
}

/// Which glass the current layer may draw, as (sheets, small). Everything is allowed outside a layer.
fn gate(ctx: &Context) -> (bool, bool) {
    ctx.data(|d| d.get_temp::<(bool, bool)>(Id::unique(GATE)))
        .unwrap_or((true, true))
}

/// The morph's progress while one page replaces another, 0 at the old page and 1 at the new one. None when the
/// layers are not morphing, so each sheet is drawn where it is.
pub fn set_morph(ctx: &Context, progress: Option<f32>) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(MORPH), progress));
}

fn morph(ctx: &Context) -> Option<f32> {
    ctx.data(|d| d.get_temp::<Option<f32>>(Id::unique(MORPH)))
        .flatten()
}

/// The last sheet that was drawn while nothing was morphing. A morph starts from it.
fn last_sheet(ctx: &Context) -> Option<Rect> {
    ctx.data(|d| d.get_temp::<Option<Rect>>(Id::unique(LAST_SHEET)))
        .flatten()
}

/// The rect a sheet is drawn at. While a morph runs, one sheet moves from the last settled sheet's rect to this
/// page's rect, so its blur moves with it and it never doubles. Otherwise it is `rect`, remembered for the next morph.
pub fn sheet_rect(ctx: &Context, rect: Rect) -> Rect {
    match morph(ctx) {
        Some(p) => match last_sheet(ctx) {
            Some(from) => {
                let mix = |a: f32, b: f32| a + (b - a) * p;
                Rect::from_min_max(
                    egui::Pos2::new(mix(from.min.x, rect.min.x), mix(from.min.y, rect.min.y)),
                    egui::Pos2::new(mix(from.max.x, rect.max.x), mix(from.max.y, rect.max.y)),
                )
            }
            None => rect,
        },
        None => {
            ctx.data_mut(|d| d.insert_temp(Id::unique(LAST_SHEET), Some(rect)));
            rect
        }
    }
}

/// The page layer's (opacity, scale), set by `set_layer`.
pub fn layer(ctx: &Context) -> (f32, f32) {
    ctx.data(|d| d.get_temp::<(f32, f32)>(Id::unique(LAYER)))
        .unwrap_or((1.0, 1.0))
}

/// Fit a panel to the page layer it is drawn in. The scale is about the screen's centre, in pixels.
fn in_layer(ctx: &Context, mut p: Panel) -> Panel {
    let (opacity, scale) = layer(ctx);
    // The HUD's hide move slides its glass with its pieces (see `set_slide`). Scrims cover the screen and stay put.
    let slide = ctx
        .data(|d| d.get_temp::<egui::Vec2>(Id::unique(SLIDE)))
        .unwrap_or(egui::Vec2::ZERO);
    if slide != egui::Vec2::ZERO && !p.scrim {
        let ppp = ctx.pixels_per_point();
        p.rect[0] += slide.x * ppp;
        p.rect[1] += slide.y * ppp;
    }
    p.tint_top[3] *= opacity;
    p.tint_bottom[3] *= opacity;
    p.fade *= opacity;
    if scale != 1.0 && !p.scrim {
        let ppp = ctx.pixels_per_point();
        let c = ctx.content_rect().center();
        let (cx, cy) = (c.x * ppp, c.y * ppp);
        p.rect[0] = cx + (p.rect[0] - cx) * scale;
        p.rect[1] = cy + (p.rect[1] - cy) * scale;
        p.rect[2] *= scale;
        p.rect[3] *= scale;
        p.radius *= scale;
        p.refract *= scale;
    }
    p
}

fn push(ctx: &Context, panel: Panel) {
    let panel = in_layer(ctx, panel);
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<Panel>>(Id::unique(SINK))
            .push(panel)
    });
}

/// A small glass piece over `rect` (in points): a button, bar or tab. It is drawn only where the layer's gate allows.
fn panel(ctx: &Context, rect: Rect, radius: f32, refract: f32, rim: f32, top: Tint, bottom: Tint) {
    if !gate(ctx).1 {
        return;
    }
    panel_at(ctx, rect, radius, refract, rim, top, bottom);
}

/// A glass panel over `rect` (in points). `refract` and `rim` are in points and 0 to 1.
fn panel_at(
    ctx: &Context,
    rect: Rect,
    radius: f32,
    refract: f32,
    rim: f32,
    top: Tint,
    bottom: Tint,
) {
    // A rect clipped away to nothing has no glass to draw; a negative size would also break the radius clamp.
    if !rect.is_positive() {
        return;
    }
    let ppp = ctx.pixels_per_point();
    push(
        ctx,
        Panel {
            rect: [
                rect.min.x * ppp,
                rect.min.y * ppp,
                rect.width() * ppp,
                rect.height() * ppp,
            ],
            radius: radius * ppp,
            refract: refract * ppp,
            rim,
            tint_top: tint4(top),
            tint_bottom: tint4(bottom),
            scrim: false,
            fade: 1.0,
        },
    );
}

fn tint4(t: Tint) -> [f32; 4] {
    let c = t.0;
    [
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
        t.1,
    ]
}

/// The whole screen, blurred and tinted from `top` to `bottom`. Draw this first on a screen.
pub fn scrim(ctx: &Context, top: Tint, bottom: Tint) {
    let ppp = ctx.pixels_per_point();
    let screen = ctx.content_rect();
    push(
        ctx,
        Panel {
            rect: [
                screen.min.x * ppp,
                screen.min.y * ppp,
                screen.width() * ppp,
                screen.height() * ppp,
            ],
            radius: 0.0,
            refract: 0.0,
            rim: 0.0,
            tint_top: tint4(top),
            tint_bottom: tint4(bottom),
            scrim: true,
            fade: 1.0,
        },
    );
}

/// Keep a place in the draw order for a panel whose size is known only after its content is laid
/// out. Glass must sit behind the content, so the place is taken first. `sheet_at` fills it in.
pub fn reserve(ctx: &Context) -> usize {
    ctx.data_mut(|d| {
        let v = d.get_temp_mut_or_default::<Vec<Panel>>(Id::unique(SINK));
        v.push(Panel {
            rect: [0.0; 4],
            radius: 0.0,
            refract: 0.0,
            rim: 0.0,
            tint_top: [0.0; 4],
            tint_bottom: [0.0; 4],
            scrim: false,
            fade: 1.0,
        });
        v.len() - 1
    })
}

/// Fill the place `reserve` gave with a sheet over `rect`.
pub fn sheet_at(ctx: &Context, index: usize, rect: Rect) {
    // A layer that may not draw its sheet leaves the placeholder empty, which draws nothing.
    if !gate(ctx).0 {
        return;
    }
    let rect = sheet_rect(ctx, rect);
    let ppp = ctx.pixels_per_point();
    let (top, bottom) = (tint4(SHEET_TOP), tint4(SHEET_BOTTOM));
    let fitted = in_layer(
        ctx,
        Panel {
            rect: [
                rect.min.x * ppp,
                rect.min.y * ppp,
                rect.width() * ppp,
                rect.height() * ppp,
            ],
            radius: PANEL_RADIUS * ppp,
            refract: PANEL_REFRACT * ppp,
            rim: 1.0,
            tint_top: top,
            tint_bottom: bottom,
            scrim: false,
            fade: 1.0,
        },
    );
    ctx.data_mut(|d| {
        if let Some(p) = d
            .get_temp_mut_or_default::<Vec<Panel>>(Id::unique(SINK))
            .get_mut(index)
        {
            *p = fitted;
        }
    });
}

/// A menu panel (the pause, seed and options sheets).
pub fn sheet(ctx: &Context, rect: Rect) {
    if !gate(ctx).0 {
        return;
    }
    let rect = sheet_rect(ctx, rect);
    panel_at(
        ctx,
        rect,
        PANEL_RADIUS,
        PANEL_REFRACT,
        1.0,
        SHEET_TOP,
        SHEET_BOTTOM,
    );
}

/// A slider track, toggle track or tab. A thin glass bar with a light rim.
pub fn bar(ctx: &Context, rect: Rect, tint: Tint) {
    let r = rect.height() * 0.5;
    panel(ctx, rect, r, 2.0, 0.6, tint, tint);
}

/// A clear window cut into the glass above it: square corners, no tint, no rim and no bend, so only the blurred
/// background shows through. Record it after the sheet it sits on. The frame around it is drawn sharp by the caller.
pub fn window(ctx: &Context, rect: Rect) {
    let clear: Tint = (theme::NIGHT, 0.0);
    panel(ctx, rect, 0.0, 0.0, 0.0, clear, clear);
}

/// The body of a button, in glass. The label and the ember tick are painted by the caller.
pub fn button(ui: &Ui, face: Rect, tone: Tone, state: State, hot: f32) {
    let (top, bottom) = match (tone, state) {
        (_, State::Disabled) => ((theme::DUSK, 0.30), (theme::DUSK, 0.30)),
        (Tone::Primary, State::Press) => {
            ((theme::EMBER_PRESSED, 0.92), (theme::EMBER_PRESSED, 0.96))
        }
        (Tone::Primary, _) => (
            (mix_rgb(theme::EMBER, theme::FIRST_LIGHT, hot), 0.80),
            (mix_rgb(theme::EMBER_PRESSED, theme::EMBER, hot), 0.88),
        ),
        (Tone::Stone, State::Press) => ((theme::NIGHT, 0.80), (theme::NIGHT, 0.86)),
        (Tone::Stone, _) => (
            (mix_rgb([0x4C, 0x4C, 0x7A], theme::HAZE, hot), 0.78),
            (mix_rgb(theme::DUSK, theme::HAZE, hot), 0.86),
        ),
        // A clash: the same glass as stone, with a red cast.
        (Tone::Clash, State::Press) => (([0x3E, 0x08, 0x14], 0.92), ([0x3E, 0x08, 0x14], 0.96)),
        (Tone::Clash, _) => (
            (mix_rgb([0x9C, 0x1C, 0x2C], [0xB8, 0x2E, 0x3E], hot), 0.90),
            (mix_rgb([0x6E, 0x12, 0x20], [0x9C, 0x1C, 0x2C], hot), 0.94),
        ),
    };
    panel(
        ui.ctx(),
        face,
        BUTTON_RADIUS,
        BUTTON_REFRACT,
        0.8,
        top,
        bottom,
    );
}

/// A colour between `a` and `b` by `t` (0 gives `a`).
fn mix_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let f = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    [f(0), f(1), f(2)]
}

/// The selected tab in the options rail: a softer glass, with the ember bar drawn by the caller.
pub fn tab(ctx: &Context, rect: Rect) {
    panel(
        ctx,
        rect,
        8.0,
        4.0,
        0.7,
        (theme::DUSK, 0.55),
        (theme::DUSK, 0.62),
    );
}

/// The tint for a toggle or slider track. `t` is 0 when off and 1 when on.
pub fn track_tint(t: f32) -> Tint {
    (mix_rgb(theme::DUSK, theme::EMBER, t), 0.55)
}
