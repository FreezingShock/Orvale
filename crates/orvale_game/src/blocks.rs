//! The game's block menus: the chest and the furnace. Opening one, its panel above the Pack, the shift-click moves,
//! the furnace's smelting in game time, and the world's block contents saved beside the player save.
//!
//! The engine asks through the `Game` hooks (`use_block`, `block_menu`, `tick_blocks`, `load_blocks`, `save_blocks`)
//! and knows nothing of chests. The open block's contents are held here while its panel is up, so the map never changes
//! under the panel, and they go back in the map when the Pack closes.

use egui::{pos2, vec2, Align2, Area, Context, Id, Order, Rect, Sense};
use orvale_core::containers::store::{self, ContainerSaver};
use orvale_core::containers::{furnace, Container, Containers, Filter, Kind, Pos, Process};
use orvale_core::gameplay::inventory::Stack;
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::smelting;
use orvale_core::theme;
use std::cell::RefCell;
use std::path::PathBuf;
use terrane_app::hud::{self, pack, Face, Hud};

/// One furnace step, in seconds of game time. Twenty steps a second.
const STEP: f32 = 0.05;
/// The most steps run in one frame, so a long stall does not stop the game to catch up.
const MAX_STEPS: u32 = 20;

/// Slot size and gap, in points. The Pack uses the same slot size, so the two read as one set.
const SLOT: f32 = 50.0;
const GAP: f32 = 6.0;
const PITCH: f32 = SLOT + GAP;
const PAD: f32 = 14.0;
const TITLE_H: f32 = 30.0;
/// The room between the menu's panel and the Pack's top edge.
const ABOVE_PACK: f32 = 10.0;
/// The furnace bars: thickness in points.
const BAR: f32 = 6.0;

/// What the game keeps for the blocks: every block's contents, the open one, and the saver.
#[derive(Default)]
pub struct Blocks {
    /// The world's containers by position, without the open one.
    containers: Containers,
    /// The open container and its position, while its panel is up.
    open: Option<(Pos, Container)>,
    /// Writes `containers.dat` for the open world when its contents change.
    saver: ContainerSaver,
    /// The open world's save folder.
    dir: Option<PathBuf>,
    /// Game time not yet spent on furnace steps.
    clock: f32,
}

/// The `Blocks` cell the game holds. The window draws through a shared reference, so the blocks sit in a `RefCell`.
pub type Cell = RefCell<Blocks>;

impl Blocks {
    /// Opens the block at `pos` (its stored contents, or new ones) and asks the Pack to open on gear, so the bag shows
    /// below the panel. Returns false when the block has no menu.
    pub fn open(&mut self, pos: Pos, name: &str, hud: &mut Hud) -> bool {
        let Some(kind) = Kind::for_block(name) else {
            return false;
        };
        self.close();
        let container = self
            .containers
            .remove(&pos)
            .unwrap_or_else(|| Container::new(kind));
        self.open = Some((pos, container));
        hud.menu_takes_shift = true;
        hud.open_face(Face::Gear);
        true
    }

    /// Puts the open container back in the map. Does nothing when none is open.
    pub fn close(&mut self) {
        if let Some((pos, container)) = self.open.take() {
            self.containers.insert(pos, container);
        }
    }

    /// Runs the furnaces for `dt` seconds of game time, and closes the menu once the Pack has closed.
    pub fn tick(&mut self, dt: f32, hud: &Hud) {
        if !hud.pack_open {
            self.close();
        }
        self.clock += dt;
        let mut steps = 0;
        while self.clock >= STEP && steps < MAX_STEPS {
            self.clock -= STEP;
            steps += 1;
            for c in self.containers.values_mut() {
                furnace::tick(c);
            }
            if let Some((_, c)) = self.open.as_mut() {
                furnace::tick(c);
            }
        }
        if steps == MAX_STEPS {
            self.clock = 0.0;
        }
    }

    /// Writes the contents if they changed. The open container is written in its place in the map.
    pub fn save(&mut self) {
        let Some(dir) = self.dir.clone() else {
            return;
        };
        let mut all = self.containers.clone();
        if let Some((pos, c)) = self.open.as_ref() {
            all.insert(*pos, c.clone());
        }
        if let Err(e) = self.saver.save(&dir, &all) {
            eprintln!("containers not saved: {e}");
        }
    }

    /// Reads a world's contents. A damaged file leaves the map empty, is kept, and is never overwritten.
    pub fn load(&mut self, dir: &std::path::Path, writable: bool) -> Option<String> {
        self.containers.clear();
        self.open = None;
        self.clock = 0.0;
        self.saver.open(writable);
        self.dir = Some(dir.to_path_buf());
        match store::read(dir) {
            Ok(all) => {
                self.containers = all;
                None
            }
            Err(why) => {
                self.saver.open(false);
                Some(format!(
                    "Chests and furnaces in this world could not be read ({why}). They start empty, and the file is kept."
                ))
            }
        }
    }

    /// Draws the open menu above the Pack, and applies the bag shift-clicks queued for it.
    pub fn draw(&mut self, ctx: &Context, hud: &mut Hud, profile: &mut Profile) {
        // The shift-clicks queued this frame: each moves its stack into the open container.
        let requests = std::mem::take(&mut hud.shift_requests);
        if let Some((_, c)) = self.open.as_mut() {
            for bag in requests {
                if c.shift_from_bag(&mut profile.inventory, bag) > 0 {
                    hud.cues.push(orvale_core::sound::Event::SlotClick);
                }
            }
        }
        let Some((_, container)) = self.open.as_mut() else {
            hud.menu_takes_shift = false;
            return;
        };
        if !hud.pack_open {
            return;
        }
        let screen = ctx.content_rect();
        let rect = panel_rect(screen, container);
        let title = container.layout().title;
        let defs = container.layout().slots;
        let process = container.layout().process;
        let mut moved = false;

        Area::new(stable_id("hud_block_menu"))
            .fixed_pos(rect.min)
            .order(Order::Middle)
            .fade_in(false)
            .sense(Sense::hover())
            .show(ctx, |ui| {
                ui.set_min_size(rect.size());
                let p = ui.painter().clone();
                pack::panel(&p, rect.min, rect.width(), rect.height());
                p.text(
                    rect.min + vec2(PAD, TITLE_H * 0.5 - 2.0),
                    Align2::LEFT_CENTER,
                    title,
                    hud::body_bold(16.0),
                    hud::colour(theme::CREAM),
                );
                for (i, def) in defs.iter().enumerate() {
                    let r = slot_rect(rect.min, def.at);
                    let resp = ui.interact(r, stable_id(("block_slot", i)), Sense::click());
                    hud::paint_slot(
                        &p,
                        r,
                        container.slots[i].as_ref(),
                        false,
                        None,
                        resp.hovered(),
                    );
                    if resp.clicked() && ui.input(|input| input.modifiers.shift) {
                        if container.shift_to_bag(i, &mut profile.inventory) > 0 {
                            moved = true;
                        }
                    }
                    if resp.hovered() {
                        resp.on_hover_text(slot_label(def.label, def.filter));
                    }
                }
                if let Some(Process::Smelt {
                    input,
                    fuel,
                    output,
                }) = process
                {
                    if let Some(state) = container.smelting {
                        let fuel_r = slot_rect(rect.min, defs[fuel].at);
                        let burn = if state.burn_total == 0 {
                            0.0
                        } else {
                            state.burn_left as f32 / state.burn_total as f32
                        };
                        bar_fill(
                            &p,
                            Rect::from_min_size(
                                pos2(fuel_r.left(), fuel_r.bottom() + 4.0),
                                vec2(SLOT, BAR),
                            ),
                            burn,
                            hud::colour(theme::EMBER),
                        );
                        let in_r = slot_rect(rect.min, defs[input].at);
                        let out_r = slot_rect(rect.min, defs[output].at);
                        let ticks = match &container.slots[input] {
                            Some(Stack::Material { key, .. }) => {
                                smelting::smelt_for(key).map(|s| s.ticks)
                            }
                            _ => None,
                        }
                        .unwrap_or(1)
                        .max(1);
                        let done = (state.progress as f32 / ticks as f32).min(1.0);
                        let arrow = Rect::from_min_max(
                            pos2(in_r.right() + 8.0, in_r.center().y - BAR * 0.5),
                            pos2(out_r.left() - 8.0, in_r.center().y + BAR * 0.5),
                        );
                        bar_fill(&p, arrow, done, hud::colour(theme::GLOW));
                    }
                }
            });
        if moved {
            hud.cues.push(orvale_core::sound::Event::SlotClick);
        }
        hud.menu_takes_shift = true;
        ctx.move_to_top(egui::LayerId::new(
            Order::Middle,
            stable_id("hud_block_menu"),
        ));
    }
}

/// A fixed id for a menu's area, so its layer can be moved to the top each frame. The id must stay the same frame to
/// frame, which `Id::unique` does not give.
#[allow(deprecated)]
fn stable_id(salt: impl std::hash::Hash + std::fmt::Debug) -> Id {
    Id::new(salt)
}

/// The number of columns and rows a layout's cells span.
fn grid_size(c: &Container) -> (u8, u8) {
    let cols = c
        .layout()
        .slots
        .iter()
        .map(|s| s.at.0 + 1)
        .max()
        .unwrap_or(1);
    let rows = c
        .layout()
        .slots
        .iter()
        .map(|s| s.at.1 + 1)
        .max()
        .unwrap_or(1);
    (cols, rows)
}

/// The panel's size in points for the container's grid.
fn panel_size(c: &Container) -> egui::Vec2 {
    let (cols, rows) = grid_size(c);
    vec2(
        f32::from(cols) * PITCH - GAP + 2.0 * PAD,
        TITLE_H + f32::from(rows) * PITCH - GAP + PAD,
    )
}

/// Where the panel goes: centred over the Pack, just above it, kept on screen.
fn panel_rect(screen: Rect, c: &Container) -> Rect {
    let pack = pack::panel_rect(screen);
    let size = panel_size(c);
    let left = pack.center().x - size.x * 0.5;
    let top = (pack.top() - ABOVE_PACK - size.y).max(screen.top() + ABOVE_PACK);
    Rect::from_min_size(pos2(left, top), size)
}

/// The rectangle of a slot at layout cell `at`, inside the panel at `origin`.
fn slot_rect(origin: egui::Pos2, at: (u8, u8)) -> Rect {
    let min = origin
        + vec2(
            PAD + f32::from(at.0) * PITCH,
            TITLE_H + f32::from(at.1) * PITCH,
        );
    Rect::from_min_size(min, vec2(SLOT, SLOT))
}

/// A slot's hover label: its name and what it takes.
fn slot_label(label: &'static str, filter: Filter) -> String {
    let rule = match filter {
        Filter::Any => "takes any item",
        Filter::Input => "takes items it can smelt",
        Filter::Fuel => "takes fuel only",
        Filter::TakeOnly => "take only",
    };
    if label.is_empty() {
        rule.to_owned()
    } else {
        format!("{label}: {rule}")
    }
}

/// Paints a bar's track, then its fill from the left, `fraction` of the way across.
fn bar_fill(p: &egui::Painter, r: Rect, fraction: f32, fill: egui::Color32) {
    p.rect_filled(r, 0.0, hud::colour(theme::SHADE));
    let k = fraction.clamp(0.0, 1.0);
    if k > 0.0 {
        p.rect_filled(
            Rect::from_min_size(r.min, vec2(r.width() * k, r.height())),
            0.0,
            fill,
        );
    }
    p.rect_stroke(
        r,
        0.0,
        egui::Stroke::new(1.0, hud::colour(theme::RULE)),
        egui::StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use orvale_core::containers::furnace::Smelting;
    use orvale_core::gameplay::inventory::Stack;

    #[test]
    fn opening_a_chest_then_closing_puts_it_back_in_the_map() {
        let mut b = Blocks::default();
        let mut hud = Hud::default();
        assert!(b.open([1, 2, 3], "chest", &mut hud));
        assert!(hud.menu_takes_shift);
        b.close();
        assert!(b.containers.contains_key(&[1, 2, 3]));
        assert_eq!(b.containers[&[1, 2, 3]].kind, Kind::Chest);
    }

    #[test]
    fn a_block_without_a_menu_is_not_opened() {
        let mut b = Blocks::default();
        let mut hud = Hud::default();
        assert!(!b.open([0, 0, 0], "cobble", &mut hud));
        assert!(b.open.is_none());
    }

    #[test]
    fn a_furnace_smelts_while_its_menu_is_open_and_the_result_is_kept() {
        let mut b = Blocks::default();
        let mut hud = Hud::default();
        b.open([4, 4, 4], "furnace", &mut hud);
        hud.pack_open = true;
        let smelt = smelting::SMELTS[0];
        let fuel = smelting::FUELS[0];
        if let Some((_, c)) = b.open.as_mut() {
            c.slots[0] = Some(Stack::Material {
                key: smelt.input,
                count: 1,
            });
            c.slots[1] = Some(Stack::Material {
                key: fuel.key,
                count: 1,
            });
        }
        // Enough game time to light the fuel and finish one smelt.
        // One frame runs at most MAX_STEPS steps, so feed the time a frame at a time.
        for _ in 0..(smelt.ticks + 5) {
            b.tick(STEP, &hud);
        }
        b.close();
        let out = &b.containers[&[4, 4, 4]].slots[2];
        assert_eq!(
            out,
            &Some(Stack::Material {
                key: smelt.output,
                count: 1
            })
        );
    }

    #[test]
    fn closing_the_pack_closes_the_menu_on_the_next_tick() {
        let mut b = Blocks::default();
        let mut hud = Hud::default();
        b.open([9, 9, 9], "chest", &mut hud);
        hud.pack_open = false;
        b.tick(0.0, &hud);
        assert!(b.open.is_none());
        assert!(b.containers.contains_key(&[9, 9, 9]));
    }

    #[test]
    fn a_saved_furnace_keeps_its_burn_and_progress() {
        let dir = std::env::temp_dir().join(format!("orvale-blocks-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut b = Blocks::default();
        assert!(b.load(&dir, true).is_none());
        let mut c = Container::new(Kind::Furnace);
        c.smelting = Some(Smelting {
            burn_left: 7,
            burn_total: 9,
            progress: 3,
        });
        b.containers.insert([0, 0, 0], c.clone());
        b.save();
        let mut again = Blocks::default();
        assert!(again.load(&dir, true).is_none());
        assert_eq!(again.containers[&[0, 0, 0]], c);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
