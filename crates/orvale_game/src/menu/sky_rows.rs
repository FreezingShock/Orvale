//! The pause menu's sky picker: three rows (time of day, season, weather), each a name on the left and a strip of pixel
//! icons on the right. A click sets the sky at once and stays on the page, so choices can be tried one after another
//! against the world behind the menu. The row names the live choice, and the one under the pointer while there is one.
use super::look::{self, alpha, body_font, chamfer_fill, chamfer_line, color, mix};
use super::sky_glyphs as art;
use super::Menu;
use egui::{Align2, Id, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use orvale_core::glyphs::Glyph;
use orvale_core::theme::{self, Rgb};
use terrane_app::game::Act;
use terrane_app::menu::sprite;
use terrane_app::targets;
use terrane_ui::motion;
use terrane_ui::reveal::{self, Cascade};

/// One choice: its name, the hue of its icon and lit plate, and the icon.
struct Pick {
    name: &'static str,
    hue: Rgb,
    glyph: &'static Glyph,
}

const fn pick(name: &'static str, hue: Rgb, glyph: &'static Glyph) -> Pick {
    Pick { name, hue, glyph }
}

/// The times of day, named as in `seasons::CHOICES`.
const TIMES: [Pick; 6] = [
    pick("Morning", [0xFF, 0xB0, 0x8A], &art::MORNING),
    pick("Noon", [0xFF, 0xF0, 0x6A], &art::NOON),
    pick("Afternoon", [0xFF, 0xAA, 0x00], &art::AFTERNOON),
    pick("Evening", [0xFF, 0x7A, 0xC8], &art::EVENING),
    pick("Night", [0x8C, 0x9C, 0xFF], &art::NIGHT),
    pick("Midnight", [0x6F, 0xD8, 0xF0], &art::MIDNIGHT),
];
const SEASONS: [Pick; 4] = [
    pick("Spring", [0x8F, 0xE0, 0x7A], &art::SPRING),
    pick("Summer", [0xFF, 0x6E, 0x6E], &art::SUMMER),
    pick("Autumn", [0xF0, 0x8A, 0x3C], &art::AUTUMN),
    pick("Winter", [0xA8, 0xDC, 0xFF], &art::WINTER),
];
/// The weathers. The first gives the sky back to the climate; the rest are held until another is picked.
const WEATHERS: [(Option<&str>, Pick); 6] = [
    (None, pick("Natural", theme::EMBER, &art::NATURAL)),
    (Some("clear"), pick("Clear", [0xFF, 0xF0, 0x6A], &art::NOON)),
    (
        Some("cloudy"),
        pick("Cloudy", [0xC4, 0xCA, 0xDA], &art::CLOUDY),
    ),
    (Some("rain"), pick("Rain", [0x6C, 0x9C, 0xFF], &art::RAIN)),
    (Some("snow"), pick("Snow", [0xE8, 0xF6, 0xFF], &art::SNOW)),
    (
        Some("storm"),
        pick("Storm", [0xD0, 0x86, 0xFF], &art::STORM),
    ),
];

/// The height of a row's cells, the gap between them, and the room the name keeps on the left.
const CELL_H: f32 = 42.0;
const CELL_GAP: f32 = 6.0;
/// The gap between two rows, wide enough that a caption never reads as part of the row above it.
const ROW_GAP: f32 = 10.0;
const NAME_W: f32 = 146.0;
/// Seconds the world stays clear of the menu's blur after a pick, so the change is seen.
const SHOW_SECS: f64 = 1.8;

/// The three rows, as items `first` to `first + 2` of the page's cascade. Sets `menu.sky_peek` toward 1 while the picker
/// is in use, which lifts the blur off the world behind the menu.
pub fn show(ui: &mut Ui, menu: &mut Menu, acts: &mut Vec<Act>, cas: &Cascade, first: usize) {
    let sky = menu.sky;
    let top = ui.cursor().min;
    let at = |picks: &[Pick], name: &str| picks.iter().position(|p| p.name == name);
    let mut picked = false;
    if let Some(i) = reveal::element(ui, cas.at(first), |ui| {
        row(ui, "Time", &TIMES, at(&TIMES, sky.time), None)
    }) {
        if let Some((_, hour)) = orvale_core::seasons::CHOICES
            .iter()
            .find(|c| c.0 == TIMES[i].name)
        {
            acts.push(Act::SetTime(*hour));
            picked = true;
        }
    }
    ui.add_space(ROW_GAP);
    if let Some(i) = reveal::element(ui, cas.at(first + 1), |ui| {
        row(ui, "Season", &SEASONS, at(&SEASONS, sky.season), None)
    }) {
        acts.push(Act::SetSeason(i as u32));
        picked = true;
    }
    ui.add_space(ROW_GAP);
    let held = WEATHERS.iter().position(|w| w.0 == sky.held);
    let picks = WEATHERS.each_ref().map(|w| Pick { ..w.1 });
    // Left to the climate, the row also says what the climate is doing.
    let natural = format!("Natural · {}", sky.weather);
    let note = sky.held.is_none().then_some(natural.as_str());
    if let Some(i) = reveal::element(ui, cas.at(first + 2), |ui| {
        row(ui, "Weather", &picks, held, note)
    }) {
        acts.push(Act::SetWeather(WEATHERS[i].0));
        picked = true;
    }
    let now = ui.input(|i| i.time);
    if picked {
        menu.sky_picked = Some(now);
    }
    let area = Rect::from_min_max(top, Pos2::new(ui.max_rect().right(), ui.cursor().min.y));
    let fresh = menu.sky_picked.is_some_and(|t| now - t < SHOW_SECS);
    menu.sky_peek_to = (fresh || (ui.is_enabled() && ui.rect_contains_pointer(area))) as u8 as f32;
    if fresh {
        ui.ctx().request_repaint();
    }
}

/// One row. Returns the choice clicked this frame. `note` stands in for the live choice's name.
fn row(
    ui: &mut Ui,
    caption: &str,
    picks: &[Pick],
    current: Option<usize>,
    note: Option<&str>,
) -> Option<usize> {
    let id = Id::new(("sky_row", caption));
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), CELL_H), Sense::hover());
    let n = picks.len() as f32;
    let w = (rect.width() - NAME_W - (n - 1.0) * CELL_GAP) / n;
    let cell = |i: f32| {
        Rect::from_min_size(
            Pos2::new(rect.left() + NAME_W + i * (w + CELL_GAP), rect.top()),
            Vec2::new(w, CELL_H),
        )
    };
    let resps: Vec<egui::Response> = (0..picks.len())
        .map(|i| {
            targets::note(ui.ctx(), cell(i as f32), || {
                format!(
                    "{}/{}",
                    targets::slug(caption),
                    targets::slug(picks[i].name)
                )
            });
            ui.interact(cell(i as f32), id.with(i), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
        })
        .collect();
    let over = resps.iter().position(|r| r.hovered() || r.has_focus());
    let p = ui.painter();
    // The name: a small caption, and under it the live choice, or the one under the pointer in a lighter gold.
    p.text(
        rect.left_top() + Vec2::new(2.0, 9.0),
        Align2::LEFT_CENTER,
        caption.to_uppercase(),
        look::display_font(theme::SIZE_LABEL),
        color(theme::MUTED),
    );
    let (name, ink) = match (over.filter(|o| Some(*o) != current), current) {
        (Some(o), _) => (picks[o].name, theme::GLOW),
        (None, Some(c)) => (note.unwrap_or(picks[c].name), theme::CREAM),
        (None, None) => ("", theme::CREAM),
    };
    look::shadowed_text(
        p,
        rect.left_top() + Vec2::new(2.0, 30.0),
        Align2::LEFT_CENTER,
        name,
        body_font(theme::SIZE_BODY),
        ink,
        1.0,
    );
    for (i, (pick, resp)) in picks.iter().zip(&resps).enumerate() {
        let r = cell(i as f32);
        let hot =
            ui.ctx()
                .animate_bool_with_time(resp.id.with("hot"), over == Some(i), motion::FAST);
        let on =
            ui.ctx()
                .animate_bool_with_time(resp.id.with("on"), current == Some(i), motion::CLOSE);
        let down = resp.is_pointer_button_down_on() as u8 as f32;
        let face = r.translate(Vec2::new(0.0, 1.5 * down - 1.0 * hot));
        chamfer_fill(
            p,
            r.translate(Vec2::new(0.0, 2.0)),
            theme::BUTTON_CHAMFER,
            alpha(theme::SHADE, 0.9),
        );
        let base = mix(theme::NIGHT, pick.hue, 0.05 + 0.10 * hot + 0.20 * on);
        chamfer_fill(p, face, theme::BUTTON_CHAMFER, base);
        look::bevel(
            p,
            face,
            theme::BUTTON_CHAMFER,
            mix(theme::RULE, pick.hue, 0.25 + 0.5 * hot.max(on)),
            0.14 + 0.16 * hot,
        );
        // At rest an icon is a little dimmed, so the lit one leads the row.
        let t = 0.62 + 0.38 * hot.max(on);
        let ink: Rgb = std::array::from_fn(|k| {
            (theme::NIGHT[k] as f32 + (pick.hue[k] as f32 - theme::NIGHT[k] as f32) * t) as u8
        });
        sprite::draw_mono_centred(p, pick.glyph, ink, face.center(), 2.0);
    }
    // One gold frame marks the live choice, and slides to the next one.
    if let Some(c) = current {
        let x = glide(ui, id.with("frame"), c as f32);
        let r = cell(x);
        chamfer_line(
            ui.painter(),
            r.expand(1.0),
            theme::BUTTON_CHAMFER + 1.0,
            Stroke::new(2.0_f32, color(theme::EMBER)),
        );
    }
    resps.iter().position(|r| r.clicked())
}

/// A value that follows `to` smoothly from wherever it is, however often `to` changes. It starts at `to`.
fn glide(ui: &Ui, id: Id, to: f32) -> f32 {
    let was = ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(to);
    let dt = ui.input(|i| i.stable_dt).min(0.05);
    let mut now = was + (to - was) * (1.0 - (-dt * 20.0).exp());
    if (now - to).abs() < 0.004 {
        now = to;
    } else {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, now));
    now
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_is_one_the_game_knows() {
        for t in &TIMES {
            assert!(orvale_core::seasons::CHOICES.iter().any(|c| c.0 == t.name));
        }
        for (i, s) in SEASONS.iter().enumerate() {
            assert_eq!(orvale_core::seasons::NAMES[i], s.name);
        }
    }
}
