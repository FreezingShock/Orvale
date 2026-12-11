//! One search for every menu: a text bar, a ranked list of hits with the matched letters in gold, and a hook for
//! other parts of the game to add their own hits. It knows no game text. The caller builds the hits for what it
//! can show (the options page lists every setting) and decides what a chosen hit does; `Hit::target` and
//! `Hit::focus` are opaque strings the caller reads back.
use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Key, Sense, Stroke, Ui};
use orvale_core::theme;
use terrane_app::menu::look::{self, alpha, body_font, color};

/// One thing the search can take the player to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// The name shown, matched against the text typed.
    pub title: String,
    /// Where it lives, shown on the right ("Graphics", "Controls · Movement").
    pub crumb: String,
    /// Extra words that also match (the current key of a bind, other names for a setting). Never shown.
    pub keys: String,
    /// Where to go: read back by the caller.
    pub target: String,
    /// Which row to light up when it gets there: read back by the caller.
    pub focus: String,
}

/// Something that adds hits of its own, such as a recipe viewer. Register it with `Search::register`.
pub trait Provider {
    /// The hits for these lower-case words. May return more than match; `Search` filters and ranks them.
    fn hits(&self, terms: &[String]) -> Vec<Hit>;
}

/// The search bar's state and the providers that feed it.
#[derive(Default)]
pub struct Search {
    pub text: String,
    /// The highlighted result, moved by the arrow keys.
    pub selected: usize,
    want_focus: bool,
    providers: Vec<Box<dyn Provider>>,
}

/// What the bar did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BarOut {
    /// Enter was pressed in the bar.
    pub enter: bool,
}

const BAR_ID: &str = "menu_search_bar";
const ROW_H: f32 = 34.0;
const MAX_HITS: usize = 40;

impl Search {
    /// Add a source of hits. The recipe viewer calls this with its own provider.
    pub fn register(&mut self, provider: Box<dyn Provider>) {
        self.providers.push(provider);
    }

    /// True while something is typed: the page shows results instead of its normal body.
    pub fn active(&self) -> bool {
        !self.terms().is_empty()
    }

    /// The typed words, lower case.
    pub fn terms(&self) -> Vec<String> {
        terms_of(&self.text)
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.selected = 0;
    }

    /// Ask the bar to take the keyboard on its next frame (Ctrl+F).
    pub fn focus(&mut self) {
        self.want_focus = true;
    }

    /// The hits that match, best first: `own` (what the page lists itself) and every provider's.
    pub fn results(&self, own: &[Hit]) -> Vec<Hit> {
        let terms = self.terms();
        if terms.is_empty() {
            return Vec::new();
        }
        let mut all: Vec<Hit> = own.to_vec();
        for p in &self.providers {
            all.extend(p.hits(&terms));
        }
        rank(all, &terms)
    }

    /// Draw the bar. Up and Down move the selection by `count` results, Enter is reported.
    pub fn bar(&mut self, ui: &mut Ui, width: f32, count: usize) -> BarOut {
        let id = egui::Id::unique(BAR_ID);
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::F)) {
            self.want_focus = true;
        }
        if self.want_focus {
            ctx.memory_mut(|m| m.request_focus(id));
            self.want_focus = false;
        }
        let focused = ctx.memory(|m| m.has_focus(id));
        let before = self.text.clone();
        // A bevelled, chamfered well like the seed field: a search glyph on the left, the text centred between, and a
        // Ctrl+F key pill on the right while the bar is empty. The edge turns ember while it has the keyboard.
        let h = 44.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, h), Sense::hover());
        {
            let p = ui.painter();
            look::chamfer_fill(p, rect, theme::BUTTON_CHAMFER, alpha(theme::SHADE, 0.85));
            look::bevel(
                p,
                rect,
                theme::BUTTON_CHAMFER,
                if focused {
                    color(theme::EMBER)
                } else {
                    color(theme::STROKE)
                },
                if focused { 0.5 } else { 0.22 },
            );
            if focused {
                look::chamfer_line(
                    p,
                    rect.shrink(1.0),
                    theme::BUTTON_CHAMFER,
                    Stroke::new(1.0_f32, alpha(theme::EMBER, 0.8)),
                );
            }
            // The glass: a ring and a handle.
            let c = egui::pos2(rect.left() + 20.0, rect.center().y - 1.0);
            let ink = if focused {
                color(theme::EMBER)
            } else {
                color(theme::MUTED)
            };
            p.circle_stroke(c, 5.5, Stroke::new(1.7_f32, ink));
            p.line_segment(
                [c + egui::vec2(4.0, 4.0), c + egui::vec2(9.0, 9.0)],
                Stroke::new(1.9_f32, ink),
            );
        }
        let show_pill = self.text.is_empty() && !focused;
        let pill_w = 52.0;
        let edit_rect = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 38.0, rect.top()),
            egui::pos2(
                rect.right() - if show_pill { pill_w + 18.0 } else { 12.0 },
                rect.bottom(),
            ),
        );
        let edit = ui.put(
            edit_rect,
            egui::TextEdit::singleline(&mut self.text)
                .id(id)
                .hint_text(egui::RichText::new("Search settings").color(color(theme::FAINT)))
                .font(body_font(theme::SIZE_BODY))
                .text_color(color(theme::CREAM))
                .align(egui::Align2::LEFT_CENTER)
                .frame(egui::Frame::NONE),
        );
        if show_pill {
            let pill = egui::Rect::from_center_size(
                egui::pos2(rect.right() - 12.0 - pill_w / 2.0, rect.center().y),
                egui::vec2(pill_w, 22.0),
            );
            let p = ui.painter();
            p.rect_filled(pill, 4.0, alpha(theme::DUSK, 0.9));
            p.rect_stroke(
                pill,
                4.0,
                Stroke::new(1.0_f32, color(theme::STROKE)),
                egui::StrokeKind::Inside,
            );
            p.text(
                pill.center(),
                egui::Align2::CENTER_CENTER,
                "Ctrl F",
                body_font(theme::SIZE_CAPTION),
                color(theme::MUTED),
            );
        }
        // A single-line field gives up focus on Enter. With no hit to jump to, keep it, so the next typed word still
        // reaches the bar.
        if edit.lost_focus() && count == 0 && ctx.input(|i| i.key_pressed(Key::Enter)) {
            self.want_focus = true;
        }
        if self.text != before {
            self.selected = 0;
        }
        let mut out = BarOut::default();
        if focused && count > 0 {
            let (down, up, enter) = ctx.input_mut(|i| {
                (
                    i.consume_key(egui::Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(egui::Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(egui::Modifiers::NONE, Key::Enter),
                )
            });
            if down {
                self.selected = (self.selected + 1) % count;
            }
            if up {
                self.selected = (self.selected + count - 1) % count;
            }
            out.enter = enter;
        }
        self.selected = self.selected.min(count.saturating_sub(1));
        out
    }

    /// Draw the ranked hits, one per row. Returns the index clicked this frame.
    pub fn list(&mut self, ui: &mut Ui, hits: &[Hit]) -> Option<usize> {
        let terms = self.terms();
        if hits.is_empty() {
            ui.label(
                egui::RichText::new("No setting matches that.")
                    .size(theme::SIZE_BODY)
                    .color(color(theme::MUTED)),
            );
            return None;
        }
        let mut clicked = None;
        for (i, hit) in hits.iter().enumerate() {
            let (rect, resp) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), ROW_H), Sense::click());
            if resp.hovered() {
                self.selected = i;
            }
            let on = i == self.selected;
            let p = ui.painter();
            if on {
                p.rect_filled(rect, theme::CONTROL_RADIUS, alpha(theme::EMBER, 0.12));
                p.rect_filled(
                    egui::Rect::from_min_size(rect.min, egui::vec2(3.0, rect.height())),
                    0.0,
                    color(theme::EMBER),
                );
            }
            let galley = p.layout_job(highlighted(&hit.title, &terms, on));
            p.galley(
                egui::pos2(rect.left() + 14.0, rect.center().y - galley.size().y / 2.0),
                galley,
                color(theme::CREAM),
            );
            p.text(
                egui::pos2(rect.right() - 12.0, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                &hit.crumb,
                body_font(theme::SIZE_CAPTION),
                color(theme::FAINT),
            );
            if resp.clicked() {
                clicked = Some(i);
            }
        }
        clicked
    }
}

/// A layout in which each matched run of `title` is gold and the rest cream.
fn highlighted(title: &str, terms: &[String], on: bool) -> LayoutJob {
    let font = body_font(theme::SIZE_BODY);
    let plain = TextFormat::simple(font.clone(), color(theme::CREAM));
    let lit = TextFormat::simple(
        font,
        if on {
            color(theme::EMBER)
        } else {
            color(theme::EMBER_SOFT)
        },
    );
    let mut job = LayoutJob::default();
    let spans = match_spans(title, terms);
    let mut at = 0;
    for (a, b) in spans {
        if a > at {
            job.append(&title[at..a], 0.0, plain.clone());
        }
        job.append(&title[a..b], 0.0, lit.clone());
        at = b;
    }
    if at < title.len() {
        job.append(&title[at..], 0.0, plain);
    }
    job.halign = Align::LEFT;
    job
}

/// A crumb ("Graphics · View") as a label, with the matched letters in gold.
pub fn highlighted_crumb(crumb: &str, terms: &[String]) -> LayoutJob {
    let font = body_font(theme::SIZE_CAPTION);
    let plain = TextFormat::simple(font.clone(), color(theme::FAINT));
    let lit = TextFormat::simple(font, color(theme::EMBER_SOFT));
    let mut job = LayoutJob::default();
    let mut at = 0;
    for (a, b) in match_spans(crumb, terms) {
        if a > at {
            job.append(&crumb[at..a], 0.0, plain.clone());
        }
        job.append(&crumb[a..b], 0.0, lit.clone());
        at = b;
    }
    if at < crumb.len() {
        job.append(&crumb[at..], 0.0, plain);
    }
    job
}

/// The lower-case words of a query.
pub fn terms_of(text: &str) -> Vec<String> {
    text.split_whitespace().map(|t| t.to_lowercase()).collect()
}

/// Byte ranges of `title` that a term matches, merged and in order. Case-insensitive; only ASCII lower-casing is
/// compared byte for byte, so a title with other letters simply gets no highlight rather than a wrong one.
pub fn match_spans(title: &str, terms: &[String]) -> Vec<(usize, usize)> {
    if !title.is_ascii() {
        return Vec::new();
    }
    let low = title.to_ascii_lowercase();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for t in terms {
        if t.is_empty() || !t.is_ascii() {
            continue;
        }
        let mut from = 0;
        while let Some(p) = low[from..].find(t.as_str()) {
            spans.push((from + p, from + p + t.len()));
            from += p + t.len();
        }
    }
    spans.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (a, b) in spans {
        match merged.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => merged.push((a, b)),
        }
    }
    merged
}

/// How well a hit matches: lower is better, None when a word is missing. A word at the start of the title beats one
/// inside a word, which beats one only in the crumb or the hidden keys.
fn score(hit: &Hit, terms: &[String]) -> Option<u32> {
    let title = hit.title.to_lowercase();
    let rest = format!("{} {}", hit.crumb.to_lowercase(), hit.keys.to_lowercase());
    // The title without its dashes and spaces, so "vsync" finds "V-sync" first.
    let flat: String = title.chars().filter(|c| c.is_alphanumeric()).collect();
    let mut total = 0;
    for t in terms {
        total += if title.starts_with(t.as_str()) || flat.starts_with(t.as_str()) {
            0
        } else if title
            .split(|c: char| !c.is_alphanumeric())
            .any(|w| w.starts_with(t.as_str()))
        {
            1
        } else if title.contains(t.as_str()) {
            2
        } else if rest.contains(t.as_str()) {
            3
        } else {
            return None;
        };
    }
    Some(total)
}

/// The hits that match all `terms`, best first, in their given order among equals, at most `MAX_HITS`.
pub fn rank(hits: Vec<Hit>, terms: &[String]) -> Vec<Hit> {
    let mut scored: Vec<(u32, usize, Hit)> = hits
        .into_iter()
        .enumerate()
        .filter_map(|(i, h)| score(&h, terms).map(|s| (s, i, h)))
        .collect();
    scored.sort_by_key(|(s, i, _)| (*s, *i));
    scored
        .into_iter()
        .take(MAX_HITS)
        .map(|(_, _, h)| h)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(title: &str, crumb: &str, keys: &str) -> Hit {
        Hit {
            title: title.into(),
            crumb: crumb.into(),
            keys: keys.into(),
            target: String::new(),
            focus: title.into(),
        }
    }

    #[test]
    fn every_word_must_match_and_title_matches_come_first() {
        let hits = vec![
            hit("Frame cap", "Graphics", "fps limit"),
            hit("FPS counter", "Interface", ""),
            hit("Sprint", "Controls", "ctrl"),
        ];
        let r = rank(hits.clone(), &terms_of("fps"));
        assert_eq!(r[0].title, "FPS counter");
        assert_eq!(r[1].title, "Frame cap");
        assert_eq!(r.len(), 2);
        assert!(rank(hits, &terms_of("fps ctrl")).is_empty());
    }

    #[test]
    fn spans_merge_and_ignore_case() {
        assert_eq!(
            match_spans("Render distance", &terms_of("DIS re")),
            vec![(0, 2), (7, 10)]
        );
        assert_eq!(
            match_spans("Field of view", &terms_of("ie")),
            vec![(1, 3), (10, 12)]
        );
    }

    #[test]
    fn a_blank_query_matches_nothing() {
        let mut s = Search::default();
        s.text = "   ".into();
        assert!(!s.active());
        assert!(s.results(&[hit("A", "B", "")]).is_empty());
    }
}
