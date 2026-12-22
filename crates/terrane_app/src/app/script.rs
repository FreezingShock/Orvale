//! Scripted input (TERRANE_INPUT): the script's steps run through the same handlers the window's events use
//! (keys, clicks, scroll, look, the chat box), the pointer goes to egui, and the checks read the state the app
//! already keeps. The parsing, the timing and the report are in `script_input.rs`; this file only connects them.
use super::App;
use crate::script_input::{Act, Check, MouseKey, Runner, Tally};
use std::time::Instant;
use winit::event::MouseScrollDelta;

impl App {
    /// Run the steps due on this frame. Called at the top of each frame, before the frame draws.
    pub(super) fn script_frame(&mut self) {
        let Some(mut run) = self.script.take() else {
            return;
        };
        let now = Instant::now();
        run.landed_frame(self.player.body.on_ground, now);
        run.steps_frame(self.guide_done(), now);
        run.blow_frame(self.character.attack.blows, now);
        run.game_frame(self.character.time);
        run.line_frame(&self.line_state(), now);
        run.vitals_frame(self.breath_left(), self.vitals.hp, now);
        // The world thread's stats are sent between its passes, and a pass can block on a mesh batch for seconds, so
        // "on screen" in them can predate a teleport. Ask it directly: it answers once it has caught up.
        if run.settle_ask(now) {
            if self.settle_sync.is_none() {
                self.settle_serial += 1;
                let id = (1u64 << 40) + self.settle_serial;
                self.settle_sync = Some((id, false));
                let _ = self.to_world.send(crate::worker::Cmd::Sync(id));
            }
        } else {
            self.settle_sync = None;
        }
        let why = || {
            let pool = self
                .gpu
                .as_ref()
                .map_or(String::new(), |g| g.pool.reveal_state());
            format!("world synced {:?}, {pool}", self.settle_sync)
        };
        run.gateway_frame(self.far_side_ready(), self.travel_dimension(), now);
        run.near_frame(
            self.gpu
                .as_ref()
                .map_or(f32::INFINITY, |g| g.pool.nearest_queued()),
            now,
        );
        run.settled_frame(self.world_settled(), why, now);
        run.aim_frame(self.aimed_name(), now);
        if let Some(name) = run.target() {
            let found = self.gpu.as_ref().and_then(|g| {
                let ctx = g.ui.ctx();
                let at = crate::targets::find(ctx, name)?.to_vec2() * ctx.pixels_per_point();
                Some([at.x, at.y])
            });
            run.target_frame(found, now);
        }
        if let Some(check) = run.hoped() {
            let (pass, text) = self.script_check(check);
            run.hoped_frame(pass, text, now);
        }
        for act in run.advance(now) {
            let what = match &act {
                Act::Key { code, pressed } => format!("key {code:?} {pressed}"),
                _ => "other".to_string(),
            };
            let t_act = Instant::now();
            self.script_act(&mut run, act);
            let ms = t_act.elapsed().as_secs_f32() * 1e3;
            if ms > 15.0 {
                crate::pool::log_mark(&format!("script act {what} took {ms:.0} ms"));
            }
        }
        self.script = Some(run);
    }

    /// The cast line's state as a script names it, or `none` with no line out.
    fn line_state(&self) -> String {
        let line = self.character.fishing.line.as_ref();
        line.map_or("none".into(), |l| {
            let word = format!("{:?}", l.phase).to_lowercase();
            word.split([' ', '{']).next().unwrap_or("").to_string()
        })
    }

    /// The world is fully streamed in: the world thread has nothing queued, and no chunk is still revealing.
    fn world_settled(&self) -> bool {
        self.settle_sync.is_some_and(|(_, done)| done)
            && self.gpu.as_ref().is_some_and(|g| g.pool.reveal_idle())
    }

    fn script_act(&mut self, run: &mut Runner, act: Act) {
        match act {
            Act::Key { code, pressed } => {
                // Shift is also a modifier for the UI, so a scripted shift-click reads as shift-click.
                if matches!(
                    code,
                    winit::keyboard::KeyCode::ShiftLeft | winit::keyboard::KeyCode::ShiftRight
                ) {
                    if let Some(gpu) = self.gpu.as_mut() {
                        gpu.ui.set_shift(pressed);
                    }
                }
                self.on_key(code, pressed, false)
            }
            Act::Move { x, y } => {
                run.pointer = [x, y];
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.ui.inject_pointer(run.pointer);
                }
            }
            Act::FromMiddle { x, y } => {
                if let Some(gpu) = self.gpu.as_ref() {
                    let size = gpu.window.inner_size();
                    let (w, h) = (size.width as f32, size.height as f32);
                    self.script_act(
                        run,
                        Act::Move {
                            x: w * 0.5 + x,
                            y: h * 0.5 + y,
                        },
                    );
                }
            }
            Act::Button { button, pressed } => {
                let egui_button = match button {
                    MouseKey::Left => egui::PointerButton::Primary,
                    MouseKey::Right => egui::PointerButton::Secondary,
                    MouseKey::Middle => egui::PointerButton::Middle,
                };
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.ui.inject_button(run.pointer, egui_button, pressed);
                }
                // The same calls as the window's mouse events in `window_event`.
                let key = match button {
                    MouseKey::Left => crate::keys::MouseKey::Left,
                    MouseKey::Right => crate::keys::MouseKey::Right,
                    MouseKey::Middle => crate::keys::MouseKey::Middle,
                };
                if pressed {
                    self.on_mouse(key);
                } else {
                    self.on_mouse_release(key);
                }
            }
            Act::Scroll(lines) => {
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.ui.inject_wheel(lines);
                }
                self.on_scroll(MouseScrollDelta::LineDelta(0.0, lines));
            }
            Act::MenuType(text) => {
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.ui.inject_text(&text);
                }
            }
            Act::MenuKey(key) => {
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.ui.inject_key(key);
                }
            }
            Act::Give { item, n, prefix } => {
                let given = match &prefix {
                    Some(p) => self.give_prefixed(&item, n, p),
                    None => self.give_material(&item, n),
                };
                let label = match &prefix {
                    Some(p) => format!("give {item} {n} {p}"),
                    None => format!("give {item} {n}"),
                };
                match given {
                    Ok(_) => run.report.push(label),
                    Err(e) => run.record(false, format!("{label}: {e}")),
                }
            }
            Act::Collect { item, n } => {
                let now = self.wave_clock();
                let claimed = self.profile.collections.record(&item, n);
                for tier in claimed {
                    super::notify::tier_up_effects(
                        &mut self.profile.collections,
                        &mut *self.game,
                        &item,
                        tier,
                        now,
                        true,
                    );
                }
                run.report.push(format!("collect {item} {n}"));
            }
            Act::QuestTrack(key) => match self.script_quest_track(&key) {
                Some(on) => run.report.push(format!(
                    "quest track {key} ({})",
                    if on { "pinned" } else { "unpinned" }
                )),
                None => run.record(false, format!("quest track {key}: no such quest")),
            },
            Act::Craft(key) => {
                let ok = self.script_craft(&key);
                run.record(ok, format!("craft {key}"));
            }
            Act::TradeBuy => {
                let ok = self.script_trade_buy();
                run.record(ok, "trade buy".to_string());
            }
            Act::Strike(name) => {
                // A miss is no failure: a script strikes until the thing is down.
                let hit = self.script_strike(&name);
                let left = hit.map_or_else(|| "none".into(), |h| format!("health left {h:.0}"));
                run.report.push(format!("strike {name} ({left})"));
            }
            Act::FarmXp(n) => {
                self.farming_xp(n);
                run.report.push(format!("farm_xp {n}"));
            }
            Act::Die => {
                let dead = self.script_die();
                run.record(dead, "die".to_string());
            }
            Act::QuestTake(name) => {
                let ok = self.script_quest_take(&name);
                run.record(ok, format!("quest take {name}"));
            }
            Act::QuestOpen(key) => {
                if self.script_quest_open(&key) {
                    run.report.push(format!("quest open {key}"));
                } else {
                    run.record(false, format!("quest open {key}: no such quest"));
                }
            }
            Act::Look(dx, dy) => self.on_look(dx, dy),
            Act::NoBody => self.hide_body = true,
            Act::SkipTicks(n) => {
                crate::worker::SKIPPED_TICKS.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
            }
            Act::Conjure(slot) => self.gateway_conjure(slot),
            Act::KeepGateway => {
                if let Some((gate, _)) = self.gateway.live.as_mut() {
                    gate.keep();
                }
            }
            Act::StandReturn => {
                if let Some((at, yaw)) = self.return_approach() {
                    self.script_act(
                        run,
                        Act::Stand {
                            at,
                            yaw,
                            pitch: 0.0,
                        },
                    );
                }
            }
            Act::FaceCrowd { dist, role } => {
                let ok = self.face_crowd(dist, &role);
                run.record(ok, format!("face_crowd {dist} {role}"));
            }
            Act::Talk(role) => {
                let ok = self.script_talk(&role);
                run.record(ok, format!("talk {role}"));
            }
            Act::Side(item) => {
                let ok = self.script_side(&item);
                run.record(ok, format!("side {item}"));
            }
            Act::Wield(item) => match self.wield(&item) {
                Ok(_) => run.report.push(format!("wield {item}")),
                Err(e) => run.record(false, format!("wield {item}: {e}")),
            },
            Act::Hold => {
                // Flight: no gravity, no collision, so the camera stays where a `stand` put it.
                self.player.body.fly = true;
                self.player.body.vel = [0.0; 3];
            }
            Act::Stand { at, yaw, pitch } => {
                // No settle at the spawn: the script puts the body where it means it to be.
                self.spawn_settle = false;
                self.player.body.feet = at;
                self.player.body.vel = [0.0; 3];
                self.player.yaw = yaw;
                self.player.pitch = pitch;
                self.player.pos = glam::Vec3::from_array(self.player.body.eye());
            }
            Act::Chat(true) => {
                if !self.chat.open {
                    self.open_chat("");
                }
            }
            Act::Chat(false) => {
                if self.chat.open {
                    self.close_chat();
                }
            }
            Act::ChatType(text) => {
                if self.chat.open {
                    self.chat.typing.type_text(&text);
                } else {
                    run.record(false, format!("chat type {text}: the chat box is closed"));
                }
            }
            Act::SignType(text) => match self.sign_edit.as_mut() {
                Some(e) => e.type_text(&text),
                None => run.record(false, format!("sign type {text}: the sign box is closed")),
            },
            Act::SignKey(key) => {
                if self.sign_edit.is_none() {
                    run.record(false, format!("sign {key}: the sign box is closed"));
                } else if key == "esc"
                    || (key == "enter" && self.sign_edit.as_mut().is_some_and(|e| e.enter()))
                {
                    self.close_sign_editor();
                } else if key == "back" {
                    if let Some(e) = self.sign_edit.as_mut() {
                        e.backspace();
                    }
                }
            }
            Act::ChatSend => {
                if self.chat.open {
                    self.send_chat();
                }
            }
            // The frame takes the picture (see `frame.rs`); the runner holds the script until it is saved.
            Act::Shot(_) => {}
            Act::Log(label) => {
                let line = format!(
                    "state mode {:?} pack {} book {} chat {} menu {} selected {} mouse {} held {:?} aimed {} feet {:.2} {:.2} {:.2} hp {:.1} particles {}/{} dropped {} seed {} ground {} creatures {} crowd {}",
                    self.mode.mode(),
                    open_word(self.hud.pack_open),
                    open_word(self.hud.book_open),
                    open_word(self.chat.open),
                    open_word(self.game.menu_open()),
                    self.profile.hotbar.selected(),
                    if self.input.grabbed {
                        "captured"
                    } else {
                        "free"
                    },
                    self.profile.hotbar.held_block(&self.profile.inventory),
                    self.aimed_name(),
                    self.player.body.feet[0],
                    self.player.body.feet[1],
                    self.player.body.feet[2],
                    self.vitals.hp,
                    self.character.particles.len(),
                    self.character.particles.cap(),
                    self.character.particles.dropped,
                    self.seed,
                    self.collision
                        .ground_under(self.player.body.feet)
                        .map_or("unloaded".to_string(), |y| format!("{y:.0}")),
                    {
                        // Alive creatures by kind, e.g. "3 Sheep:2 Deer:1".
                        let mut kinds: Vec<(String, usize)> = Vec::new();
                        for c in self.creatures.iter() {
                            let k = format!("{:?}", c.kind);
                            match kinds.iter_mut().find(|e| e.0 == k) {
                                Some(e) => e.1 += 1,
                                None => kinds.push((k, 1)),
                            }
                        }
                        let parts: Vec<String> =
                            kinds.iter().map(|e| format!("{}:{}", e.0, e.1)).collect();
                        format!("{} {}", self.creatures.len(), parts.join(" "))
                    },
                    self.crowd_report(),
                );
                let text = if label.is_empty() {
                    line
                } else {
                    format!("{label}: {line}")
                };
                run.report.push(format!("log {text}"));
            }
            Act::Mark => run.mark = Some(self.player.body.feet),
            Act::Expect(Check::Moved { min }) => {
                let feet = self.player.body.feet;
                let (pass, text) = match run.mark {
                    Some(at) => {
                        let moved = ((feet[0] - at[0]).powi(2) + (feet[2] - at[2]).powi(2)).sqrt();
                        (
                            moved >= min,
                            format!("expect moved {min} (moved {moved:.2} blocks on the ground)"),
                        )
                    }
                    None => (false, "expect moved: no mark set".to_string()),
                };
                run.record(pass, text);
            }
            Act::Expect(check) => {
                let (pass, text) = self.script_check(&check);
                run.record(pass, text);
            }
            Act::Quit => {}
        }
    }

    /// Whether a checked state holds right now, and the line the report shows for it.
    /// The name of the block the aim meets, as the blocks table names it (`none` when nothing is aimed at).
    fn aimed_name(&self) -> &'static str {
        self.aimed.map_or("none", |a| a.name)
    }

    fn script_check(&self, check: &Check) -> (bool, String) {
        match check {
            Check::Count { item, n } => {
                let got = self.profile.inventory.count(item);
                (got == *n, format!("expect count {item} {n} (got {got})"))
            }
            Check::CountMin { item, n } => {
                let got = self.profile.inventory.count(item);
                (
                    got >= *n,
                    format!("expect count_min {item} {n} (got {got})"),
                )
            }
            Check::Have { item, n } => {
                let got = self.profile.inventory.count(item) + self.profile.sacks.count(item);
                (
                    got == *n,
                    format!("expect have {item} {n} (got {got}, bag and sacks)"),
                )
            }
            Check::HaveMin { item, n } => {
                let got = self.profile.inventory.count(item) + self.profile.sacks.count(item);
                (
                    got >= *n,
                    format!("expect have_min {item} {n} (got {got}, bag and sacks)"),
                )
            }
            Check::BarrelMin { item, n } => {
                let got = self.barrel_total(item);
                (
                    got >= *n,
                    format!("expect barrel_min {item} {n} (got {got})"),
                )
            }
            Check::Guide { done } => {
                let got = self.guide_done();
                (got == *done, format!("expect guide {done} (got {got})"))
            }
            Check::Kills { creature, min } => {
                let got = self.profile.creature_kills(creature);
                (
                    got >= *min,
                    format!("expect kills {creature} {min} (got {got})"),
                )
            }
            Check::Bag { companions, n } => {
                let got = self.profile.bag_len(*companions);
                let name = if *companions { "companions" } else { "charms" };
                (got == *n, format!("expect bag {name} {n} (got {got})"))
            }
            Check::Pouch { n } => {
                let got = self.profile.pouch_len();
                (got == *n, format!("expect pouch {n} (got {got})"))
            }
            Check::Pack(want) => {
                let got = self.hud.pack_open;
                (
                    got == *want,
                    format!("expect pack {} (got {})", open_word(*want), open_word(got)),
                )
            }
            Check::Map(want) => {
                let got = self.map.full.open;
                (
                    got == *want,
                    format!("expect map {} (got {})", open_word(*want), open_word(got)),
                )
            }
            Check::Wheel(want) => {
                let got = self.gateway.wheel.open;
                (
                    got == *want,
                    format!("expect wheel {} (got {})", open_word(*want), open_word(got)),
                )
            }
            Check::Trade(want) => {
                let got = self.hud.pack_open && self.hud.trade.is_some();
                (
                    got == *want,
                    format!("expect trade {} (got {})", open_word(*want), open_word(got)),
                )
            }
            Check::Book(want) => {
                let got = self.hud.book_open;
                (
                    got == *want,
                    format!("expect book {} (got {})", open_word(*want), open_word(got)),
                )
            }
            Check::Sign(want) => {
                let got = self.sign_edit.is_some();
                (
                    got == *want,
                    format!("expect sign {} (got {})", open_word(*want), open_word(got)),
                )
            }
            Check::SignLine { i, text } => {
                let got = self
                    .sign_edit
                    .as_ref()
                    .map(|e| e.text.lines[*i].clone())
                    .or_else(|| {
                        let cell = self.aimed?.block;
                        Some(self.sign_texts.get(&cell)?.lines[*i].clone())
                    })
                    .unwrap_or_default();
                (
                    got == *text,
                    format!("expect sign_line {i} `{text}` (got `{got}`)"),
                )
            }
            Check::Chat(want) => {
                let got = self.chat.open;
                (
                    got == *want,
                    format!("expect chat {} (got {})", open_word(*want), open_word(got)),
                )
            }
            Check::Weather(want) => {
                let got = self.weather.held_word().unwrap_or("natural");
                (got == want, format!("expect weather {want} (got {got})"))
            }
            Check::Time(want) => {
                let got = self.sky.time_word();
                (got == want, format!("expect time {want} (got {got})"))
            }
            Check::Debug(want) => {
                let got = self.fps.preset.name().to_lowercase();
                (got == *want, format!("expect debug {want} (got {got})"))
            }
            Check::Card(want) => {
                let got = self.game.tier_card_answerable(self.wave_clock());
                (
                    got == *want,
                    format!("expect card {} (got {})", open_word(*want), open_word(got)),
                )
            }
            Check::Menu(want) => {
                let got = self.game.menu_open();
                (
                    got == *want,
                    format!("expect menu {} (got {})", open_word(*want), open_word(got)),
                )
            }
            Check::Side { item } => {
                let got = self.profile.companions.active_key().unwrap_or("");
                (
                    got == item,
                    format!("expect side {} (got {})", shown(item), shown(got)),
                )
            }
            Check::Pinned { key } => {
                let pins = &self.profile.quest_tracks;
                let ok = if key.is_empty() || key == "none" {
                    pins.is_empty()
                } else {
                    pins.iter().any(|k| k == key)
                };
                (
                    ok,
                    format!("expect pinned {key} (pins: {})", pins.join(",")),
                )
            }
            Check::SlotBag { n, item } => {
                let got = self.profile.bag_key(*n);
                (
                    got == item,
                    format!("expect slot bag {n} {} (got {got})", shown(item)),
                )
            }
            Check::SlotHot { col, item } => {
                let got = self
                    .profile
                    .hotbar
                    .binding(*col)
                    .map_or("", |b| self.profile.bag_key(b));
                (
                    got == item,
                    format!("expect slot hot {col} {} (got {got})", shown(item)),
                )
            }
            Check::Grid { cell, item, count } => {
                let (got, n) = self.hud.grid[*cell].map_or(("", 0), |(k, n)| (k, n));
                let counted = count.is_none_or(|c| c == n);
                (
                    got == item && counted,
                    format!(
                        "expect grid {cell} {} {} (got {} x{n})",
                        shown(item),
                        count.map_or(String::new(), |c| format!("x{c}")),
                        shown(got)
                    ),
                )
            }
            Check::Owned { item, n } => {
                let got = self.hud.owned(&self.profile, item);
                (
                    got == *n,
                    format!("expect owned {item} {n} (bag + grid + hand = {got})"),
                )
            }
            Check::Hand(held) => {
                // A stack in the hand: one held by click or dragged from the bag, or one taken from the creative grid.
                let got = self.hud.drag.is_some() || self.hud.creative_hand.is_some();
                (
                    got == *held,
                    format!(
                        "expect hand {} (got {})",
                        if *held { "held" } else { "empty" },
                        if got { "held" } else { "empty" }
                    ),
                )
            }
            Check::Held(item) => {
                let got = self.profile.held_key();
                (got == item, format!("expect held {item} (got {got})"))
            }
            Check::Aimed(name) => {
                let got = self.aimed_name();
                (got == name, format!("expect aimed {name} (got {got})"))
            }
            Check::Blow(share) => {
                let a = &self.character.attack;
                let (got, n) = (a.last_share, a.blows);
                (
                    n > 0 && (got - share).abs() < 0.01,
                    format!("expect blow {share} (got {got} of {n} blows)"),
                )
            }
            Check::Tally(what, min, max) => {
                let got = match what {
                    Tally::Parried => self.character.attack.parried,
                    // Longer than any plain hit's stagger.
                    Tally::Stunned => self.creatures.stunned(0.45) as u32,
                    Tally::Wounded => self.creatures.wounded() as u32,
                };
                (
                    (*min..=*max).contains(&got),
                    format!("expect {what:?} {min} {max} (got {got})").to_lowercase(),
                )
            }
            Check::Line(phase) => {
                let got = self.line_state();
                (got == *phase, format!("expect line {phase} (got {got})"))
            }
            Check::AimedNot(name) => {
                let got = self.aimed_name();
                (
                    got != name && got != "none",
                    format!("expect aimed_not {name} (got {got})"),
                )
            }
            Check::Selected(n) => {
                let got = self.profile.hotbar.selected();
                (got == *n, format!("expect selected {n} (got {got})"))
            }
            Check::CreativeSearch(text) => {
                let got = self.hud.creative_search.clone();
                (
                    got == *text,
                    format!("expect creative search {text} (got {got:?})"),
                )
            }
            Check::CreativeTab(n) => {
                let got = self.hud.creative_tab;
                (got == *n, format!("expect creative tab {n} (got {got})"))
            }
            Check::Gear { slot, index, item } => {
                let got = self
                    .profile
                    .equipment
                    .armour
                    .get(*index)
                    .and_then(|g| g.as_ref().map(|g| g.item))
                    .unwrap_or("");
                let want = if item.is_empty() {
                    "none"
                } else {
                    item.as_str()
                };
                let shown = if got.is_empty() { "none" } else { got };
                (
                    got == item,
                    format!("expect gear {slot} {want} (got {shown})"),
                )
            }
            Check::WorldThreads(max) => {
                let alive = self.retired.iter().filter(|t| !t.is_finished()).count()
                    + usize::from(self.world_thread.is_some());
                (
                    alive <= *max,
                    format!("expect world_threads at most {max} (got {alive})"),
                )
            }
            Check::SwitchIdle => {
                let idle = self.switch_idle();
                (
                    idle,
                    format!(
                        "expect switch_idle (got {})",
                        if idle { "idle" } else { "busy" }
                    ),
                )
            }
            Check::Chunks(min) => {
                let n = self.gpu.as_ref().map_or(0, |g| g.pool.chunks.len());
                (n >= *min, format!("expect chunks at least {min} (got {n})"))
            }
            Check::Dimension(want) => {
                let now = self.travel_dimension();
                (
                    now == *want,
                    format!("expect dimension {want:?} (got {now:?})"),
                )
            }
            Check::Mana { min, max } => {
                let mana = self.mana_left();
                (
                    (*min..=*max).contains(&mana),
                    format!("expect mana {min} to {max} (got {mana:.1})"),
                )
            }
            Check::Breath { min, max } => {
                let air = self.breath_left();
                (
                    (*min..=*max).contains(&air),
                    format!("expect breath {min} to {max} (got {air:.1})"),
                )
            }
            Check::Health { min, max } => {
                let hp = self.vitals.hp;
                (
                    (*min..=*max).contains(&hp),
                    format!("expect health {min} to {max} (got {hp:.1})"),
                )
            }
            Check::Pos { at, tol } => {
                let p = self.player.body.feet;
                let near = (0..3).all(|i| (p[i] - at[i]).abs() <= *tol);
                (
                    near,
                    format!(
                        "expect pos {} {} {} within {tol} (got {:.1} {:.1} {:.1})",
                        at[0], at[1], at[2], p[0], p[1], p[2]
                    ),
                )
            }
            Check::Replays { max } => {
                let got = self.gpu.as_ref().map_or(0, |g| g.pool.replays);
                (
                    got <= *max,
                    format!("expect replays {max} or fewer (got {got})"),
                )
            }
            Check::Holes { max } => {
                let got = self.world_stats.holes;
                (
                    got <= *max,
                    format!("expect holes {max} or fewer (got {got})"),
                )
            }
            Check::Bind { action, text } => {
                let got = crate::keys::setting_index(action)
                    .map(|i| self.settings.keys[i].clone())
                    .unwrap_or_else(|| "no such action".into());
                (
                    got == *text,
                    format!("expect bind {action} {text} (got {got})"),
                )
            }
            // Handled in `script_act`, where the mark is kept.
            Check::Moved { .. } => (false, "expect moved is read against a mark".to_string()),
        }
    }

    /// Write the report and note whether a check failed. Called once, when the script is done.
    pub(super) fn finish_script(&mut self) {
        let Some(run) = self.script.as_ref() else {
            return;
        };
        match run.write_report() {
            Ok(path) => eprintln!("script: report {}", path.display()),
            Err(e) => eprintln!("script: report not written: {e}"),
        }
        self.script_failed = run.failed > 0;
        if run.failed > 0 {
            eprintln!("script: {} check(s) failed", run.failed);
        }
    }
}

/// How a key shows in a report: `none` for an empty one.
fn shown(item: &str) -> &str {
    if item.is_empty() {
        "none"
    } else {
        item
    }
}

fn open_word(open: bool) -> &'static str {
    if open {
        "open"
    } else {
        "closed"
    }
}
