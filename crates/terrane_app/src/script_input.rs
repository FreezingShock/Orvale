//! Scripted input: a text file of timed key, mouse, scroll and look steps, state checks and screenshots,
//! replayed inside the app. Turn it on with TERRANE_INPUT=<script file>. The window stays hidden and inactive,
//! the cursor is never touched, and no OS input is sent: every step goes to the app's own handlers, so a run
//! cannot reach the desktop it runs on.
//!
//! Script lines ('#' starts a comment; blank lines are skipped). Lines run in order. Only the waits take time:
//!   wait <frames>                 do nothing for N frames
//!   wait_ms <milliseconds>        do nothing for this long (wall clock)
//!   wait_landed <timeout ms>      wait for the body to fall and land (fails at the timeout)
//!   wait_settled <timeout ms>     wait until the world is fully streamed in and every reveal has finished (reports the
//!                                 time it took; fails at the timeout). Counts from the line, never from earlier.
//!   wait_game <ms>                wait this much of the game's own time (timed rules, however slow the machine)
//!   wait_blow <timeout ms>        wait until another hostile blow or arrow reaches the player
//!   wait_line <phase> <ms>        wait until the cast line is flying, floating, nibble, bite, done or none
//!   wait_near <timeout ms>        after a teleport: wait until the ground within 64 blocks is all sent (reports the time)
//!   expect replays <max>          at most <max> chunk reveals played over ground already drawn
//!   expect holes <max>            at most <max> chunks were dropped so far while wanted ground was left undrawn
//!   key down|up|tap <Key>         a key pressed, released, or pressed and released on the next frame
//!   mouse move <x> <y>            the pointer at window pixels x, y (menus and hover see it)
//!   mouse down|up left|right      a button pressed or released where the pointer is
//!   click left|right [x y]        move (when x y are given), press, release on the next frame
//!   drag <x0> <y0> <x1> <y1> <n>  left button from x0,y0 to x1,y1 over n frames
//!   scroll <lines>                wheel up (positive) or down (negative)
//!   look <dx> <dy>                raw mouse motion, as turning the view
//!   chat open|close               the chat box, as T and Escape
//!   chat type <text>              types text into the open box (spaces kept)
//!   chat send                     sends the open box's line, as Enter
//!   say <line>                    opens the box, types the line and sends it (`say /tp 0 80 0` runs a command)
//!   stand_return                  in a dimension: stand in front of its return portal, facing it
//!   conjure <slot> [keep]         conjure the gateway of this wheel slot, as a pick on the wheel does; with `keep` it
//!                                 never closes by itself, so slow shots cannot outlast it
//!   wait_far_side <timeout ms>    wait until a gateway is open and the ground on its far side is loaded
//!   wait_dimension <id|none> <ms>  wait until the player is in this dimension (fails at the timeout)
//!   wait_guide <n> <timeout ms>   wait until exactly this many steps of the guide are done (fails at the timeout)
//!   expect dimension <id|none>    the dimension the player is in (none = the main world)
//!   shot <name>                   a PNG named <name>.png in the output folder, taken on this frame
//!   log [label]                   a line of state (pack, chat, menu, selected slot) in the report
//!   expect count <item> <n>       the bag holds exactly n of <item>
//!   expect pouch <n>              the pouch in the book holds exactly n pieces
//!   expect side <item|none>       the piece picked in the book's second pen (at the player's side)
//!   wait_for <ms> <check, as after expect>
//!   tap <control> | hover <control> | talk <role> | film <name> <frames> <gap ms>
//!   expect pack|chat|menu|trade|wheel open|closed
//!   expect selected <slot>        the hotbar slot picked, 0 to 8
//!   give <item> <n>               put n of <item> in the bag, as a pickup would (setup for a check)
//!   side <item>                   put one <item> in the book's second pen and bring it to the player's side
//!   wield <item>                  put one <item> (gear or material) on the selected hotbar key, replacing what was there
//!   expect mana <min> <max>       the player's mana left is within min and max
//!   collect <item> <n>            count n of <item> in the Collections, as a break would (a tier claimed shows its card)
//!   expect card open|closed       the collection unlock card is on screen and armed for a click or the book key
//!   quest track <key>             pin the quest or crop errand (kindling, garden_wheat...) to the sidebar tracker, or unpin it
//!   quest open <key>              turn the open book to the Quests page with that quest's window open
//!   quest take <name>             take the errand of the crowd figure called <name> (hallie, wenna...), no talk box
//!   expect pinned <key|none>      the quest is pinned (`none`: nothing is)
//!   quit                          end the run here
//!
//! Key names are winit's KeyCode names: KeyA to KeyZ, Digit0 to Digit9, Escape, Tab, Space, Enter, Backspace,
//! ShiftLeft, ControlLeft, AltLeft, ArrowUp, ArrowDown, ArrowLeft, ArrowRight, F1 to F12.
//!
//! The report (`report.txt` in the output folder) lists each log line and each expect, PASS or FAIL. A run with
//! a failed expect exits with status 1.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use winit::keyboard::KeyCode;

/// A mouse button in a script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseKey {
    Left,
    Right,
    Middle,
}

/// A count `expect parried`, `expect stunned` and `expect wounded` read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tally {
    Parried,
    Stunned,
    Wounded,
}

/// A state the app reports and a script checks with `expect`.
#[derive(Clone, Debug, PartialEq)]
pub enum Check {
    Count {
        item: String,
        n: u32,
    },
    /// The bag holds at least n of the item (`expect count_min`), for a result that depends on game time.
    CountMin {
        item: String,
        n: u32,
    },
    /// The bag and the sacks together hold at least n of the item (`expect have_min`): a picked-up flower goes to its
    /// sack first, so a pickup is seen here and not in `count`.
    HaveMin {
        item: String,
        n: u32,
    },
    /// The barrels of the world hold at least n of the item in all (`expect barrel_min`): a Grower's harvest.
    BarrelMin {
        item: String,
        n: u32,
    },
    /// At least `min` kills of the creature named `creature` are on record (`expect kills zombie 3`).
    Kills {
        creature: String,
        min: u32,
    },
    /// This many steps of the guided first hour are done, counted in order (`expect guide <n>`).
    Guide {
        done: usize,
    },
    /// The first bag (`charms`) or the Companions pen (`companions`) holds exactly n pieces, whichever page is open.
    Bag {
        companions: bool,
        n: usize,
    },
    /// The pouch (the bag without slots in the book) holds exactly n pieces.
    Pouch {
        n: usize,
    },
    /// The piece picked in the book's second pen (the one at the player's side) is the item key (`none` for nobody).
    Side {
        item: String,
    },
    /// The quest or errand `key` is pinned to the sidebar tracker (`expect pinned <key>`; `none`: nothing is pinned).
    Pinned {
        key: String,
    },
    /// The bag slot `n` holds the item key (`none` for empty). Bag slots run 0 to 35; 0 to 8 are the hotbar's.
    SlotBag {
        n: usize,
        item: String,
    },
    /// The hotbar cell `col` (0 to 8) points at a bag slot that holds the item key (`none` for empty).
    SlotHot {
        col: usize,
        item: String,
    },
    /// The crafting grid cell `cell` (0 to 3) holds the item key (`none` for empty).
    Grid {
        cell: usize,
        item: String,
        /// How many the cell holds, when the script says (`expect grid 0 oak_log 7`).
        count: Option<u32>,
    },
    /// The item is held in all of the bag, the crafting cells and the hand, adding to `n`: nothing was lost or copied.
    Owned {
        item: String,
        n: u32,
    },
    /// The hand holds a stack (`true`: a stack held by click or dragged) or is empty (`false`).
    Hand(bool),
    Pack(bool),
    /// The gateway wheel.
    Wheel(bool),
    /// The trade menu, with someone's offers in it.
    Trade(bool),
    /// The book face of the Pack (the Pack's second face): open or closed.
    Book(bool),
    Chat(bool),
    /// The sign box is open or closed.
    Sign(bool),
    /// Line `i` of the sign aimed at (or being written) says exactly this.
    SignLine {
        i: usize,
        text: String,
    },
    Menu(bool),
    /// The fullscreen world map: open or closed.
    Map(bool),
    /// The collection unlock card is on screen and armed.
    Card(bool),
    /// The debug plate's preset: `fps`, `compact` or `full` (F3 steps through them).
    Debug(String),
    /// The weather being held is this `/weather` word, or `natural` while the climate decides.
    Weather(String),
    /// The time choice nearest the clock (or the hour it is sweeping to), such as `Night`.
    Time(String),
    Selected(usize),
    /// The creative window's selected tab: 0 is All, then the categories in order.
    CreativeTab(usize),
    /// The creative window's search text (one word, so `expect creative search stone`).
    CreativeSearch(String),
    /// The bag key of the stack in the selected hotbar slot (`none` when the hand is empty).
    Held(String),
    /// The name of the block the aim meets (`none` when nothing is aimed at).
    Aimed(String),
    /// The share of the last hostile blow or arrow that got through the guard: 1 whole, 0 turned aside.
    Blow(f32),
    /// Blows turned aside whole, creatures held still by a stun, or creatures that have lost health: from, to.
    Tally(Tally, u32, u32),
    /// Exactly this many across bag and sacks (`expect have`).
    Have {
        item: String,
        n: u32,
    },
    /// The cast line's state (`expect line floating`): flying, floating, nibble, bite, done, or none with no line out.
    Line(String),
    /// The aim meets anything but this block (cut soil reads wet, tilled or plain dirt depending on the moment).
    AimedNot(String),
    /// The gear slot `slot` (a name such as `helmet`, index 0 to 3 in `Armour` order) holds the item key `item`.
    /// An empty `item` means the slot is empty (written `none` in a script).
    Gear {
        slot: &'static str,
        index: usize,
        item: String,
    },
    /// The player's feet (bottom centre of the body) are within `tol` blocks of `at` on every axis.
    Pos {
        at: [f32; 3],
        tol: f32,
    },
    /// At most `max` reveals played over ground that was already drawn (a replayed animation).
    Replays {
        max: u32,
    },
    /// At most `max` chunks were dropped while the ground they covered was still wanted and undrawn.
    Holes {
        max: u32,
    },
    /// At most `max` world threads are alive: the current one and any retired one still saving.
    WorldThreads(usize),
    /// No seed switch is building or waiting (`expect switch_idle`).
    SwitchIdle,
    /// At least `0` chunks are in the pool (`expect chunks 500`): the world has loaded.
    Chunks(usize),
    /// The breath left, in seconds, is within `min` and `max` (inclusive).
    Breath {
        min: f32,
        max: f32,
    },
    /// The player's health is within `min` and `max` (inclusive).
    Health {
        min: f32,
        max: f32,
    },
    /// The dimension the player is in (`expect dimension <id|none>`), `None` for the main world.
    Dimension(Option<u32>),
    /// The player's mana left is within `min` and `max` (inclusive).
    Mana {
        min: f32,
        max: f32,
    },
    /// The settings' bind text for an action, by its file name (`key_<name>`), e.g. `pack` = `Ctrl+KeyP`.
    Bind {
        action: String,
        text: String,
    },
    /// The player's feet moved at least `min` blocks across the ground (x and z) since the last `mark`.
    Moved {
        min: f32,
    },
}

/// One thing the app does when a step runs.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Key {
        code: KeyCode,
        pressed: bool,
    },
    Move {
        x: f32,
        y: f32,
    },
    Button {
        button: MouseKey,
        pressed: bool,
    },
    Scroll(f32),
    Look(f64, f64),
    /// Stands in front of the dimension's return portal, facing it (`stand_return`).
    StandReturn,
    /// Conjures the gateway of this wheel slot, as picking it on the wheel does (`conjure <slot>`).
    Conjure(usize),
    /// Lets the conjured gateway stand for ever (`conjure <slot> keep`).
    KeepGateway,
    /// Turns on flight for the rest of the run: no gravity and no falling, so a `stand` view holds still.
    Hold,
    /// Keeps the player's own figure out of the frame for the rest of the run (overhead views).
    NoBody,
    /// Jumps the growth clock ahead (`tick skip`).
    SkipTicks(u64),
    /// Puts the feet at `at` and turns the view to `yaw` and `pitch` (radians, `yaw = atan2(dz, dx)`), with no fall.
    Stand {
        at: [f32; 3],
        yaw: f32,
        pitch: f32,
    },
    /// Stands `dist` blocks from the nearest crowd figure whose role is `role` ("any" for every one), facing it.
    FaceCrowd {
        dist: f32,
        role: String,
    },
    /// Moves the pointer this far from the middle of the window (`mouse middle <x> <y>`), whatever its size.
    FromMiddle {
        x: f32,
        y: f32,
    },
    /// Stands by the nearest crowd figure of this role and speaks to it, as the use key does (`talk <role>`).
    Talk(String),
    Give {
        item: String,
        n: u32,
        /// A reforge prefix's bare name, e.g. `swift`, for gear.
        prefix: Option<String>,
    },
    /// Puts one of the item on the selected hotbar key.
    Wield(String),
    /// Puts one of the item in the book's second pen and brings it to the player's side.
    Side(String),
    /// Pins the quest or errand to the sidebar tracker if it is not pinned, unpins it if it is (`quest track <key>`),
    /// as the Quests page's Track button does.
    QuestTrack(String),
    /// Turns the open book to the Quests page with this quest's window open (`quest open <key>`).
    QuestOpen(String),
    /// Takes the errand a named crowd figure gives, by first name, as choosing "Any work for me?" does (`quest take <name>`).
    QuestTake(String),
    /// Counts `n` of the item in the Collections, as breaking its block would.
    Collect {
        item: String,
        n: u32,
    },
    /// Makes one of a recipe from the bag, as the pack's crafting does (`craft <recipe>`).
    Craft(String),
    /// Buys from the nearest person who sells something for money (`trade buy`).
    TradeBuy,
    /// One blow of the held item on the nearest creature of this name (`strike Zombie`).
    Strike(String),
    /// Farming XP as harvesting gives it (`farm_xp <n>`).
    FarmXp(u64),
    /// A hit far over the health bar (`die`).
    Die,
    Chat(bool),
    /// Types this text into the open chat box, as keys would.
    ChatType(String),
    /// Types this text into the focused menu field (egui text), as the window's text input would.
    MenuType(String),
    /// A key for the focused menu field: `enter`, `up` or `down` (`menu key enter`).
    MenuKey(egui::Key),
    /// Sends the open chat box's line, as Enter does.
    ChatSend,
    /// Types this text into the open sign box's live line, as keys would.
    SignType(String),
    /// A key for the open sign box: `enter` (next line, or done on the last), `back` (Backspace) or `esc`.
    SignKey(String),
    Shot(String),
    Log(String),
    /// Remembers where the feet are now, for a later `expect moved`.
    Mark,
    Expect(Check),
    Quit,
}

/// A parsed line: an action, or a wait between actions.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Act(Act),
    Frames(u32),
    Millis(u64),
    /// Holds the script until the body has left the ground and come back down, or until the timeout (ms).
    Landed(u64),
    /// Holds the script until the world has streamed in and every reveal has finished, or until the timeout (ms).
    Settled(u64),
    /// Holds the script until the breath left is within `min..=max` and the health is at most `health`, or the
    /// timeout (ms). Game time runs slower than the clock on a software GPU, so a fixed wait cannot time these.
    Vitals {
        min: f32,
        max: f32,
        health: f32,
        ms: u64,
    },
    /// Holds the script until the ground within 64 blocks has streamed in (after the world started on it), or the timeout (ms).
    Near(u64),
    /// Holds the script until a gateway is open with the ground on its far side loaded, or the timeout (ms).
    FarSide(u64),
    /// Holds the script until the player is in this dimension (`None` the main world), or the timeout (ms).
    InDimension(Option<u32>, u64),
    /// Holds the script until this many steps of the guide are done, or the timeout (ms).
    Steps(usize, u64),
    /// Wait until this many ms of the game's own time have passed (a slow machine takes longer in real time).
    Game(u64),
    /// Wait until another hostile blow or arrow reaches the player, for at most this many ms.
    Blow(u64),
    /// Wait until the cast line is in this state (see `Check::Line`), for at most this many ms.
    Line(String, u64),
    /// Holds the script until the aim no longer meets this block, or until the timeout (ms).
    AimOff(String, u64),
    /// Moves to the control noted under this name (`targets.rs`) once it is drawn and still, then presses it if `press`.
    /// Fails at `TARGET_MS`.
    Target {
        name: String,
        press: bool,
    },
    /// Waits until this check holds (`wait_for <ms> <check>`). Fails after the time, and `TARGET_FRAMES` frames.
    WaitFor(Check, u64),
    /// A shot kept in memory, so saving it does not hold up the frames after it (`film`).
    Frame(String),
    /// Saves the frames kept so far.
    Develop,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Wait {
    Idle,
    /// Waiting for `Runner::hoped` to hold.
    Check {
        deadline: Instant,
        frames: u32,
    },
    /// Waiting for the control named in `Runner::target`. `at` is where the last frame saw it, and `still` for how many
    /// frames it has been there.
    Target {
        press: bool,
        deadline: Instant,
        at: [f32; 2],
        still: u32,
        frames: u32,
    },
    Vitals {
        min: f32,
        max: f32,
        health: f32,
        deadline: Instant,
    },
    Frames(u32),
    Until(Instant),
    /// A shot was asked for and has not been saved yet.
    Shot,
    /// Waiting for the aim to leave the block named in `Runner::aim_wait`, until the deadline.
    AimOff {
        deadline: Instant,
    },
    /// Waiting for a landing. `airborne` is set once the feet have left the ground.
    Landed {
        deadline: Instant,
        airborne: bool,
    },
    /// Waiting for the nearby ground. `started` is set once the world thread has queued work (its nearest queued chunk
    /// became finite), so a teleport just before the line is not read as already done.
    /// Until a gateway is open onto loaded ground (`want` none), or the player is in the dimension wanted.
    Gateway {
        want: Option<Option<u32>>,
        since: Instant,
        deadline: Instant,
    },
    Steps {
        want: usize,
        deadline: Instant,
    },
    /// Waiting for the blow count to pass what it was at the first `blow_frame` after the step.
    Blow {
        deadline: Instant,
        from: Option<u32>,
    },
    /// Waiting for `ms` of game time, counted from the first `game_frame` after the step.
    Game {
        ms: u64,
        start: Option<f32>,
    },
    /// Waiting for the cast line to reach `Script::line_wait`.
    Line {
        deadline: Instant,
    },
    Near {
        deadline: Instant,
        since: Instant,
        started: bool,
    },
    /// Waiting for the world to stream in. Settled is only believed after `MIN_SETTLE_MS`, because the world thread's
    /// last report predates the line (a teleport just before it would otherwise read as already loaded).
    Settled {
        deadline: Instant,
        since: Instant,
    },
}

/// Least time a `wait_settled` waits before it believes the world's report (the report is sent every 250 ms).
const MIN_SETTLE_MS: u64 = 700;

/// How long a `tap` or `hover` waits for its control, and for how many frames the control must stand still.
const TARGET_MS: u64 = 15_000;
const TARGET_STILL: u32 = 3;
/// The frames it gets at the least, since a slow renderer draws few in that time.
const TARGET_FRAMES: u32 = 60;

/// Replays a parsed script one frame at a time, and keeps the report.
pub struct Runner {
    ops: Vec<Op>,
    pc: usize,
    wait: Wait,
    /// The block the aim must leave, for a `wait_aim_off`.
    aim_wait: String,
    /// The control a `tap` or `hover` waits for.
    target: String,
    /// The state a `wait_for` waits for.
    hoped: Option<Check>,
    /// The frames of a `film`, kept until `Op::Develop` saves them, and whether the shot asked for is one of them.
    film: Vec<Kept>,
    filming: bool,
    /// The line state a `wait_line` is waiting for.
    line_wait: String,
    /// The name of the shot the app must take this frame, while one is asked for.
    shot: Option<String>,
    /// The pointer as the script last moved it, in window pixels.
    pub pointer: [f32; 2],
    /// The feet's place at the last `mark`, for `expect moved`.
    pub mark: Option<[f32; 3]>,
    pub out: PathBuf,
    pub report: Vec<String>,
    pub failed: u32,
    pub quit: bool,
}

/// One frame of a `film`.
struct Kept {
    name: String,
    rgba: Vec<u8>,
    size: (u32, u32),
    at: Instant,
}

impl Runner {
    pub fn new(ops: Vec<Op>, out: PathBuf) -> Runner {
        Runner {
            ops,
            pc: 0,
            wait: Wait::Idle,
            aim_wait: String::new(),
            target: String::new(),
            hoped: None,
            film: Vec::new(),
            filming: false,
            line_wait: String::new(),
            shot: None,
            pointer: [0.0, 0.0],
            mark: None,
            out,
            report: Vec::new(),
            failed: 0,
            quit: false,
        }
    }

    /// The actions due on this frame. Call once per frame, before the frame draws. Stops at the next wait.
    pub fn advance(&mut self, now: Instant) -> Vec<Act> {
        let mut due = Vec::new();
        match self.wait {
            Wait::Frames(n) if n > 1 => {
                self.wait = Wait::Frames(n - 1);
                return due;
            }
            Wait::Frames(_) => self.wait = Wait::Idle,
            Wait::Until(t) if now < t => return due,
            Wait::Until(_) => self.wait = Wait::Idle,
            Wait::Shot
            | Wait::Target { .. }
            | Wait::Check { .. }
            | Wait::Landed { .. }
            | Wait::AimOff { .. }
            | Wait::Settled { .. }
            | Wait::Vitals { .. }
            | Wait::Near { .. }
            | Wait::Gateway { .. }
            | Wait::Steps { .. }
            | Wait::Line { .. }
            | Wait::Game { .. }
            | Wait::Blow { .. } => return due,
            Wait::Idle => {}
        }
        while self.wait == Wait::Idle && self.pc < self.ops.len() && !self.quit {
            let op = self.ops[self.pc].clone();
            self.pc += 1;
            match op {
                Op::Act(Act::Quit) => self.quit = true,
                Op::Act(Act::Shot(name)) => {
                    self.shot = Some(name.clone());
                    self.wait = Wait::Shot;
                    due.push(Act::Shot(name));
                }
                Op::Act(act) => due.push(act),
                Op::Frame(name) => {
                    self.shot = Some(name);
                    self.filming = true;
                    self.wait = Wait::Shot;
                }
                Op::Develop => self.develop(),
                Op::WaitFor(check, ms) => {
                    self.hoped = Some(check);
                    self.wait = Wait::Check {
                        deadline: now + Duration::from_millis(ms),
                        frames: 0,
                    };
                }
                Op::Target { name, press } => {
                    self.target = name;
                    self.wait = Wait::Target {
                        press,
                        deadline: now + Duration::from_millis(TARGET_MS),
                        at: [f32::NAN; 2],
                        still: 0,
                        frames: 0,
                    };
                }
                Op::Frames(n) => self.wait = Wait::Frames(n),
                Op::Millis(ms) => self.wait = Wait::Until(now + Duration::from_millis(ms)),
                Op::AimOff(name, ms) => {
                    self.aim_wait = name;
                    self.wait = Wait::AimOff {
                        deadline: now + Duration::from_millis(ms),
                    };
                }
                Op::FarSide(ms) => {
                    self.wait = Wait::Gateway {
                        want: None,
                        since: now,
                        deadline: now + Duration::from_millis(ms),
                    }
                }
                Op::InDimension(want, ms) => {
                    self.wait = Wait::Gateway {
                        want: Some(want),
                        since: now,
                        deadline: now + Duration::from_millis(ms),
                    }
                }
                Op::Steps(want, ms) => {
                    self.wait = Wait::Steps {
                        want,
                        deadline: now + Duration::from_millis(ms),
                    }
                }
                Op::Blow(ms) => {
                    self.wait = Wait::Blow {
                        deadline: now + Duration::from_millis(ms),
                        from: None,
                    }
                }
                Op::Game(ms) => self.wait = Wait::Game { ms, start: None },
                Op::Line(phase, ms) => {
                    self.line_wait = phase;
                    self.wait = Wait::Line {
                        deadline: now + Duration::from_millis(ms),
                    };
                }
                Op::Near(ms) => {
                    self.wait = Wait::Near {
                        deadline: now + Duration::from_millis(ms),
                        since: now,
                        started: false,
                    }
                }
                Op::Vitals {
                    min,
                    max,
                    health,
                    ms,
                } => {
                    self.wait = Wait::Vitals {
                        min,
                        max,
                        health,
                        deadline: now + Duration::from_millis(ms),
                    };
                    return due;
                }
                Op::Settled(ms) => {
                    self.wait = Wait::Settled {
                        deadline: now + Duration::from_millis(ms),
                        since: now,
                    }
                }
                Op::Landed(ms) => {
                    self.wait = Wait::Landed {
                        deadline: now + Duration::from_millis(ms),
                        airborne: false,
                    }
                }
            }
        }
        due
    }

    /// True when every line has run and no wait or shot is pending: the app may close and write the report.
    pub fn done(&self) -> bool {
        self.wait == Wait::Idle && (self.quit || self.pc >= self.ops.len())
    }

    /// The shot name to take on this frame, if one is asked for and not yet taken.
    pub fn shot_request(&self) -> Option<&str> {
        self.shot.as_deref()
    }

    /// The state a `wait_for` waits for, if any.
    pub fn hoped(&self) -> Option<&Check> {
        self.hoped.as_ref()
    }

    /// Called once per frame with whether the hoped state holds, and the report's line for it.
    pub fn hoped_frame(&mut self, pass: bool, text: String, now: Instant) {
        let Wait::Check { deadline, frames } = &mut self.wait else {
            return;
        };
        *frames += 1;
        if pass || (now >= *deadline && *frames >= TARGET_FRAMES) {
            self.wait = Wait::Idle;
            self.hoped = None;
            self.record(pass, text.replacen("expect", "wait_for", 1));
        }
    }

    /// The control the script waits for, if any.
    pub fn target(&self) -> Option<&str> {
        matches!(self.wait, Wait::Target { .. }).then_some(self.target.as_str())
    }

    /// Called once per frame with where the wanted control is, in window pixels. Once it is drawn and still, the steps
    /// that move there (and press) take the wait's place in the script.
    pub fn target_frame(&mut self, found: Option<[f32; 2]>, now: Instant) {
        let Wait::Target {
            press,
            deadline,
            at,
            still,
            frames,
        } = self.wait
        else {
            return;
        };
        let here = found.unwrap_or([f32::NAN; 2]);
        let near = (here[0] - at[0]).abs() < 0.5 && (here[1] - at[1]).abs() < 0.5;
        let still = if near { still + 1 } else { 0 };
        if still >= TARGET_STILL {
            let [x, y] = here;
            let mut steps = vec![Op::Act(Act::Move { x, y }), Op::Frames(TARGET_STILL)];
            if press {
                // Down and up on one frame: a slow renderer drops a press held over a long frame.
                for pressed in [true, false] {
                    steps.push(Op::Act(Act::Button {
                        button: MouseKey::Left,
                        pressed,
                    }));
                }
            }
            self.ops.splice(self.pc..self.pc, steps);
            self.wait = Wait::Idle;
            let word = if press { "tap" } else { "hover" };
            self.record(true, format!("{word} {} (at {x:.0} {y:.0})", self.target));
        } else if now >= deadline && frames >= TARGET_FRAMES {
            self.wait = Wait::Idle;
            self.record(false, format!("no control called {} is drawn", self.target));
        } else {
            self.wait = Wait::Target {
                press,
                deadline,
                at: here,
                still,
                frames: frames + 1,
            };
        }
    }

    /// Save the frames a `film` kept, with the time each was taken.
    fn develop(&mut self) {
        let film = std::mem::take(&mut self.film);
        let Some(first) = film.first().map(|k| k.at) else {
            return;
        };
        for k in film {
            let path = self.out.join(format!("{}.png", k.name));
            let ms = k.at.duration_since(first).as_millis();
            match std::fs::create_dir_all(&self.out)
                .and_then(|()| crate::capture::write_png(&path, &k.rgba, k.size.0, k.size.1))
            {
                Ok(()) => {
                    self.report
                        .push(format!("film {} at {ms} ms -> {}", k.name, path.display()))
                }
                Err(e) => self.record(false, format!("film {}: {e}", k.name)),
            }
        }
    }

    /// Save the frame the app just read back as the requested shot, then carry on with the script.
    pub fn save_shot(&mut self, rgba: &[u8], width: u32, height: u32) -> std::io::Result<PathBuf> {
        let name = self.shot.take().unwrap_or_else(|| "shot".to_string());
        if std::mem::take(&mut self.filming) {
            let path = self.out.join(format!("{name}.png"));
            self.film.push(Kept {
                name,
                rgba: rgba.to_vec(),
                size: (width, height),
                at: Instant::now(),
            });
            self.wait = Wait::Idle;
            return Ok(path);
        }
        std::fs::create_dir_all(&self.out)?;
        let path = self.out.join(format!("{name}.png"));
        crate::capture::write_png(&path, rgba, width, height)?;
        self.wait = Wait::Idle;
        self.report
            .push(format!("shot {name} -> {}", path.display()));
        Ok(path)
    }

    /// Called once per frame with the body's ground state, before `advance`. A `wait_landed` ends on the first
    /// ground contact after the body has been in the air, so the health read follows the landing's damage and
    /// comes before regeneration starts. It fails at its timeout.
    /// Called once per frame with the name of the block the aim meets. A `wait_aim_off` ends once the aim no longer
    /// meets the block it waits on; it fails at its timeout.
    pub fn aim_frame(&mut self, aimed: &str, now: Instant) {
        if let Wait::AimOff { deadline } = self.wait {
            if aimed != self.aim_wait {
                self.wait = Wait::Idle;
                self.report
                    .push(format!("wait_aim_off: the aim left {}", self.aim_wait));
            } else if now >= deadline {
                self.wait = Wait::Idle;
                self.failed += 1;
                self.report.push(format!(
                    "FAIL wait_aim_off: still on {} at the timeout",
                    self.aim_wait
                ));
            }
        }
    }

    /// Called once per frame with whether the world is fully streamed in. A `wait_settled` ends when it is, and says how
    /// long it took; it fails at its timeout.
    /// True once a `wait_settled` has waited `MIN_SETTLE_MS`: the app should now ask the world thread to say when it has
    /// caught up (a `Cmd::Sync`), because its own last report may predate the step that moved the player.
    pub fn settle_ask(&self, now: Instant) -> bool {
        matches!(self.wait, Wait::Settled { since, .. } if now.duration_since(since).as_millis() as u64 >= MIN_SETTLE_MS)
    }

    /// Called once per frame with how many blows have reached the player. Ends a `wait_blow`.
    pub fn blow_frame(&mut self, blows: u32, now: Instant) {
        if let Wait::Blow { deadline, from } = self.wait {
            let start = from.unwrap_or(blows);
            if blows > start {
                self.wait = Wait::Idle;
            } else if now >= deadline {
                self.wait = Wait::Idle;
                self.failed += 1;
                self.report.push("FAIL wait_blow: no blow".to_string());
            } else {
                self.wait = Wait::Blow {
                    deadline,
                    from: Some(start),
                };
            }
        }
    }

    /// Called once per frame with the game clock in seconds. Ends a `wait_game`.
    pub fn game_frame(&mut self, clock: f32) {
        if let Wait::Game { ms, start } = self.wait {
            let from = start.unwrap_or(clock);
            self.wait = if (clock - from) * 1000.0 >= ms as f32 {
                Wait::Idle
            } else {
                Wait::Game {
                    ms,
                    start: Some(from),
                }
            };
        }
    }

    /// Called once per frame with the cast line's state. A `wait_line` ends when it matches; it fails at its timeout.
    pub fn line_frame(&mut self, phase: &str, now: Instant) {
        if let Wait::Line { deadline } = self.wait {
            if phase == self.line_wait {
                self.wait = Wait::Idle;
            } else if now >= deadline {
                self.wait = Wait::Idle;
                self.failed += 1;
                self.report.push(format!(
                    "FAIL wait_line {}: still {phase} at the timeout",
                    self.line_wait
                ));
            }
        }
    }

    /// Called once per frame with the distance in blocks to the nearest chunk the world thread still has queued.
    pub fn near_frame(&mut self, nearest: f32, now: Instant) {
        if let Wait::Near {
            deadline,
            since,
            started,
        } = self.wait
        {
            let ms = now.duration_since(since).as_millis() as u64;
            let started = started || nearest.is_finite();
            if started && nearest >= 64.0 {
                self.wait = Wait::Idle;
                self.report.push(format!(
                    "PASS wait_near: ground within 64 blocks after {ms} ms"
                ));
            } else if now >= deadline {
                self.wait = Wait::Idle;
                self.failed += 1;
                self.report.push(format!(
                    "FAIL wait_near: nearest queued chunk {nearest:.0} blocks after {ms} ms"
                ));
            } else {
                self.wait = Wait::Near {
                    deadline,
                    since,
                    started,
                };
            }
        }
    }

    /// Called once per frame with whether a gateway is open onto loaded ground, and the dimension the player is in. Ends a
    /// `wait_far_side` or a `wait_dimension`; either fails at its timeout.
    pub fn gateway_frame(&mut self, far_side: bool, dimension: Option<u32>, now: Instant) {
        if let Wait::Gateway {
            want,
            since,
            deadline,
        } = self.wait
        {
            let done = want.map_or(far_side, |d| d == dimension);
            if !done && now < deadline {
                return;
            }
            self.wait = Wait::Idle;
            if !done {
                self.failed += 1;
            }
            let word = if done { "PASS" } else { "FAIL" };
            let ms = now.duration_since(since).as_millis();
            self.report.push(match want {
                None => format!("{word} wait_far_side: after {ms} ms"),
                Some(d) => format!("{word} wait_dimension {d:?}: in {dimension:?} after {ms} ms"),
            });
        }
    }

    /// Called once per frame with the guide's steps done. Ends a `wait_guide`; it fails at its timeout.
    pub fn steps_frame(&mut self, done: usize, now: Instant) {
        if let Wait::Steps { want, deadline } = self.wait {
            if done != want && now < deadline {
                return;
            }
            self.wait = Wait::Idle;
            let word = if done == want {
                "PASS"
            } else {
                self.failed += 1;
                "FAIL"
            };
            self.report
                .push(format!("{word} wait_guide {want} (got {done})"));
        }
    }

    /// Called once per frame with the breath left and the health. A `wait_vitals` ends when both are in range; it
    /// fails at its timeout.
    pub fn vitals_frame(&mut self, breath: f32, hp: f32, now: Instant) {
        if let Wait::Vitals {
            min,
            max,
            health,
            deadline,
        } = self.wait
        {
            let ok = (min..=max).contains(&breath) && hp <= health;
            if ok || now >= deadline {
                self.wait = Wait::Idle;
                if !ok {
                    self.failed += 1;
                }
                let word = if ok { "PASS" } else { "FAIL" };
                self.report.push(format!(
                    "{word} wait_vitals: breath {breath:.1}, health {hp:.1}"
                ));
            }
        }
    }

    pub fn settled_frame(&mut self, ready: bool, why: impl FnOnce() -> String, now: Instant) {
        if let Wait::Settled { deadline, since } = self.wait {
            let ms = now.duration_since(since).as_millis() as u64;
            if ready && ms >= MIN_SETTLE_MS {
                self.wait = Wait::Idle;
                self.report
                    .push(format!("PASS wait_settled: streamed in after {ms} ms"));
            } else if now >= deadline {
                self.wait = Wait::Idle;
                self.failed += 1;
                self.report.push(format!(
                    "FAIL wait_settled: not streamed in after {ms} ms ({})",
                    why()
                ));
            }
        }
    }

    pub fn landed_frame(&mut self, on_ground: bool, now: Instant) {
        if let Wait::Landed { deadline, airborne } = self.wait {
            if !on_ground {
                self.wait = Wait::Landed {
                    deadline,
                    airborne: true,
                };
            } else if airborne {
                self.wait = Wait::Idle;
                self.report
                    .push("wait_landed: back on the ground".to_string());
            }
            if now >= deadline && matches!(self.wait, Wait::Landed { .. }) {
                self.wait = Wait::Idle;
                self.failed += 1;
                self.report
                    .push("FAIL wait_landed: no landing before the timeout".to_string());
            }
        }
    }

    /// Record a shot that could not be saved, and let the script go on.
    pub fn shot_failed(&mut self, why: &str) {
        let name = self.shot.take().unwrap_or_default();
        self.wait = Wait::Idle;
        self.failed += 1;
        self.report.push(format!("FAIL shot {name}: {why}"));
    }

    /// Record one checked state.
    pub fn record(&mut self, pass: bool, text: String) {
        if !pass {
            self.failed += 1;
        }
        self.report
            .push(format!("{} {text}", if pass { "PASS" } else { "FAIL" }));
    }

    /// Write the report file. Returns its path.
    pub fn write_report(&self) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(&self.out)?;
        let path = self.out.join("report.txt");
        std::fs::write(&path, self.report.join("\n") + "\n")?;
        Ok(path)
    }
}

/// Parse a whole script. Errors name the line number.
pub fn parse(text: &str) -> Result<Vec<Op>, String> {
    let mut ops = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let code = raw.split('#').next().unwrap_or("");
        let line = code.trim();
        if line.is_empty() {
            continue;
        }
        let at = |msg: String| format!("line {}: {msg} ('{line}')", i + 1);
        parse_line(line, code, &mut ops).map_err(at)?;
    }
    Ok(ops)
}

/// One script line. `line` is the line without its comment or outer spaces; `code` is the same text with only the
/// comment cut, so `chat type` keeps a trailing space (`chat type /give ` opens the argument list).
fn parse_line(line: &str, code: &str, ops: &mut Vec<Op>) -> Result<(), String> {
    // The text of `chat type` keeps its spaces and slashes, so it is taken from the code.
    if let Some(text) = code
        .trim_start()
        .trim_end_matches('\r')
        .strip_prefix("chat type ")
    {
        ops.push(Op::Act(Act::ChatType(text.to_string())));
        return Ok(());
    }
    // `sign type <text>` types into the open sign box's live line (spaces kept).
    if let Some(text) = code
        .trim_start()
        .trim_end_matches('\r')
        .strip_prefix("sign type ")
    {
        ops.push(Op::Act(Act::SignType(text.to_string())));
        return Ok(());
    }
    // `expect sign_line <i> <text>`: spaces in the text kept.
    if let Some(rest) = code
        .trim_start()
        .trim_end_matches('\r')
        .strip_prefix("expect sign_line ")
    {
        let (i, text) = rest.split_once(' ').unwrap_or((rest, ""));
        let i: usize = i
            .parse()
            .map_err(|_| format!("bad line number in `{line}`"))?;
        ops.push(Op::Act(Act::Expect(Check::SignLine {
            i,
            text: text.to_string(),
        })));
        return Ok(());
    }
    // `menu type <text>` types into the focused menu field, such as the creative search box.
    if let Some(text) = code
        .trim_start()
        .trim_end_matches('\r')
        .strip_prefix("menu type ")
    {
        ops.push(Op::Act(Act::MenuType(text.to_string())));
        return Ok(());
    }
    // `menu key <enter|up|down>` presses that key in the focused menu field, such as a search bar.
    if let Some(name) = code
        .trim_start()
        .trim_end_matches('\r')
        .strip_prefix("menu key ")
    {
        let key = match name.trim() {
            "enter" => egui::Key::Enter,
            "up" => egui::Key::ArrowUp,
            "down" => egui::Key::ArrowDown,
            other => return Err(format!("menu key: unknown key `{other}` (enter, up, down)")),
        };
        ops.push(Op::Act(Act::MenuKey(key)));
        return Ok(());
    }
    // `say <line>` opens the chat box, types the line and sends it, as a player would. A line that starts with a
    // slash runs as a command, for example `say /tp 0 80 0`.
    if let Some(text) = line.trim().strip_prefix("say ") {
        ops.push(Op::Act(Act::Chat(true)));
        ops.push(Op::Act(Act::ChatType(text.to_string())));
        ops.push(Op::Act(Act::ChatSend));
        return Ok(());
    }
    let w: Vec<&str> = line.split_whitespace().collect();
    match w.as_slice() {
        ["wait", n] => {
            let n = num::<u32>(n)?;
            if n > 0 {
                ops.push(Op::Frames(n));
            }
        }
        ["wait_ms", ms] => ops.push(Op::Millis(num(ms)?)),
        ["wait_landed", ms] => ops.push(Op::Landed(num(ms)?)),
        ["wait_far_side", ms] => ops.push(Op::FarSide(num(ms)?)),
        ["wait_dimension", "none", ms] => ops.push(Op::InDimension(None, num(ms)?)),
        ["wait_dimension", id, ms] => ops.push(Op::InDimension(Some(num(id)?), num(ms)?)),
        ["wait_near", ms] => ops.push(Op::Near(num(ms)?)),
        ["wait_guide", n, ms] => ops.push(Op::Steps(num(n)?, num(ms)?)),
        ["wait_vitals", min, max, health, ms] => ops.push(Op::Vitals {
            min: num(min)?,
            max: num(max)?,
            health: num(health)?,
            ms: num(ms)?,
        }),
        ["expect", "weather", w] => ops.push(Op::Act(Act::Expect(Check::Weather(w.to_string())))),
        ["expect", "time", t] => ops.push(Op::Act(Act::Expect(Check::Time(t.to_string())))),
        ["expect", "breath", min, max] => ops.push(Op::Act(Act::Expect(Check::Breath {
            min: num(min)?,
            max: num(max)?,
        }))),
        ["wait_settled", ms] => ops.push(Op::Settled(num(ms)?)),
        ["wait_aim_off", name, ms] => ops.push(Op::AimOff(name.to_string(), num(ms)?)),
        ["key", state, name] => {
            let code = key_code(name).ok_or_else(|| format!("unknown key {name}"))?;
            match *state {
                "down" => ops.push(Op::Act(Act::Key {
                    code,
                    pressed: true,
                })),
                "up" => ops.push(Op::Act(Act::Key {
                    code,
                    pressed: false,
                })),
                "tap" => {
                    ops.push(Op::Act(Act::Key {
                        code,
                        pressed: true,
                    }));
                    ops.push(Op::Frames(1));
                    ops.push(Op::Act(Act::Key {
                        code,
                        pressed: false,
                    }));
                }
                _ => return Err("key takes down, up or tap".into()),
            }
        }
        ["mouse", "move", x, y] => ops.push(Op::Act(Act::Move {
            x: num(x)?,
            y: num(y)?,
        })),
        ["mouse", "middle", x, y] => ops.push(Op::Act(Act::FromMiddle {
            x: num(x)?,
            y: num(y)?,
        })),
        ["mouse", "down", b] => ops.push(Op::Act(Act::Button {
            button: button(b)?,
            pressed: true,
        })),
        ["mouse", "up", b] => ops.push(Op::Act(Act::Button {
            button: button(b)?,
            pressed: false,
        })),
        ["wait_for", ms, check @ ..] => {
            let mut found = Vec::new();
            let expect = format!("expect {}", check.join(" "));
            parse_line(&expect, &expect, &mut found)?;
            match found.pop() {
                Some(Op::Act(Act::Expect(check))) => ops.push(Op::WaitFor(check, num(ms)?)),
                _ => return Err(format!("wait_for: `{}` is not a check", check.join(" "))),
            }
        }
        ["tap", name] => ops.push(Op::Target {
            name: name.to_string(),
            press: true,
        }),
        ["hover", name] => ops.push(Op::Target {
            name: name.to_string(),
            press: false,
        }),
        ["talk", role] => ops.push(Op::Act(Act::Talk(role.to_string()))),
        ["film", name, n, gap] => {
            for i in 0..num::<u32>(n)? {
                ops.push(Op::Frame(format!("{name}_{i:02}")));
                ops.push(Op::Millis(num(gap)?));
            }
            ops.push(Op::Develop);
        }
        ["click", b] => click(button(b)?, None, ops),
        ["click", b, x, y] => click(button(b)?, Some((num(x)?, num(y)?)), ops),
        ["drag", x0, y0, x1, y1, n] => {
            let (x0, y0, x1, y1): (f32, f32, f32, f32) = (num(x0)?, num(y0)?, num(x1)?, num(y1)?);
            let n: u32 = num(n)?;
            if n == 0 {
                return Err("drag needs at least 1 step".into());
            }
            ops.push(Op::Act(Act::Move { x: x0, y: y0 }));
            ops.push(Op::Act(Act::Button {
                button: MouseKey::Left,
                pressed: true,
            }));
            for i in 1..=n {
                let t = i as f32 / n as f32;
                ops.push(Op::Frames(1));
                ops.push(Op::Act(Act::Move {
                    x: x0 + (x1 - x0) * t,
                    y: y0 + (y1 - y0) * t,
                }));
            }
            ops.push(Op::Frames(1));
            ops.push(Op::Act(Act::Button {
                button: MouseKey::Left,
                pressed: false,
            }));
        }
        ["scroll", n] => ops.push(Op::Act(Act::Scroll(num(n)?))),
        ["look", dx, dy] => ops.push(Op::Act(Act::Look(num(dx)?, num(dy)?))),
        ["stand", x, y, z, yaw, pitch] => ops.push(Op::Act(Act::Stand {
            at: [num(x)?, num(y)?, num(z)?],
            yaw: num(yaw)?,
            pitch: num(pitch)?,
        })),
        ["face_crowd", dist, role] => ops.push(Op::Act(Act::FaceCrowd {
            dist: num(dist)?,
            role: role.to_string(),
        })),
        ["craft", recipe] => ops.push(Op::Act(Act::Craft(recipe.to_string()))),
        ["trade", "buy"] => ops.push(Op::Act(Act::TradeBuy)),
        ["strike", creature] => ops.push(Op::Act(Act::Strike(creature.to_string()))),
        ["farm_xp", n] => ops.push(Op::Act(Act::FarmXp(num(n)?))),
        ["die"] => ops.push(Op::Act(Act::Die)),
        ["expect", "guide", n] => ops.push(Op::Act(Act::Expect(Check::Guide { done: num(n)? }))),
        ["hold"] => ops.push(Op::Act(Act::Hold)),
        ["nobody"] => ops.push(Op::Act(Act::NoBody)),
        ["chat", "open"] => ops.push(Op::Act(Act::Chat(true))),
        ["chat", "close"] => ops.push(Op::Act(Act::Chat(false))),
        ["chat", "send"] => ops.push(Op::Act(Act::ChatSend)),
        ["sign", key] if matches!(*key, "enter" | "back" | "esc") => {
            ops.push(Op::Act(Act::SignKey((*key).to_string())))
        }
        ["shot", name] => ops.push(Op::Act(Act::Shot(name.to_string()))),
        ["log"] => ops.push(Op::Act(Act::Log(String::new()))),
        ["mark"] => ops.push(Op::Act(Act::Mark)),
        ["expect", "replays", max] => {
            ops.push(Op::Act(Act::Expect(Check::Replays { max: num(max)? })))
        }
        ["expect", "holes", max] => ops.push(Op::Act(Act::Expect(Check::Holes { max: num(max)? }))),
        ["expect", "moved", min] => ops.push(Op::Act(Act::Expect(Check::Moved { min: num(min)? }))),
        ["log", label @ ..] => ops.push(Op::Act(Act::Log(label.join(" ")))),
        ["expect", "count", item, n] => ops.push(Op::Act(Act::Expect(Check::Count {
            item: item.to_string(),
            n: num(n)?,
        }))),
        ["expect", "count_min", item, n] => ops.push(Op::Act(Act::Expect(Check::CountMin {
            item: item.to_string(),
            n: num(n)?,
        }))),
        ["expect", "have", item, n] => ops.push(Op::Act(Act::Expect(Check::Have {
            item: item.to_string(),
            n: num(n)?,
        }))),
        ["expect", "have_min", item, n] => ops.push(Op::Act(Act::Expect(Check::HaveMin {
            item: item.to_string(),
            n: num(n)?,
        }))),
        ["expect", "barrel_min", item, n] => ops.push(Op::Act(Act::Expect(Check::BarrelMin {
            item: item.to_string(),
            n: num(n)?,
        }))),
        ["expect", "kills", creature, min] => ops.push(Op::Act(Act::Expect(Check::Kills {
            creature: creature.to_string(),
            min: num(min)?,
        }))),
        ["expect", "bag", which @ ("charms" | "companions"), n] => {
            ops.push(Op::Act(Act::Expect(Check::Bag {
                companions: *which == "companions",
                n: num(n)?,
            })))
        }
        ["expect", "pouch", n] => ops.push(Op::Act(Act::Expect(Check::Pouch { n: num(n)? }))),
        ["expect", "pack", s] => ops.push(Op::Act(Act::Expect(Check::Pack(open(s)?)))),
        ["expect", "wheel", s] => ops.push(Op::Act(Act::Expect(Check::Wheel(open(s)?)))),
        ["expect", "trade", s] => ops.push(Op::Act(Act::Expect(Check::Trade(open(s)?)))),
        ["expect", "book", s] => ops.push(Op::Act(Act::Expect(Check::Book(open(s)?)))),
        ["expect", "sign", s] => ops.push(Op::Act(Act::Expect(Check::Sign(open(s)?)))),
        ["expect", "chat", s] => ops.push(Op::Act(Act::Expect(Check::Chat(open(s)?)))),
        ["expect", "card", s] => ops.push(Op::Act(Act::Expect(Check::Card(open(s)?)))),
        ["expect", "menu", s] => ops.push(Op::Act(Act::Expect(Check::Menu(open(s)?)))),
        ["expect", "map", s] => ops.push(Op::Act(Act::Expect(Check::Map(open(s)?)))),
        ["expect", "debug", s] if matches!(*s, "fps" | "compact" | "full") => {
            ops.push(Op::Act(Act::Expect(Check::Debug(s.to_string()))))
        }
        ["expect", "debug", _] => return Err("say fps, compact or full".into()),
        ["expect", "bind", action, text] => ops.push(Op::Act(Act::Expect(Check::Bind {
            action: action.to_string(),
            text: text.to_string(),
        }))),
        ["expect", "gear", slot, item] => {
            let (slot, index) = gear_slot(slot)?;
            ops.push(Op::Act(Act::Expect(Check::Gear {
                slot,
                index,
                item: if *item == "none" {
                    String::new()
                } else {
                    item.to_string()
                },
            })));
        }
        ["expect", "health", min, max] => ops.push(Op::Act(Act::Expect(Check::Health {
            min: num(min)?,
            max: num(max)?,
        }))),
        ["stand_return"] => ops.push(Op::Act(Act::StandReturn)),
        ["conjure", slot] => ops.push(Op::Act(Act::Conjure(num(slot)?))),
        ["conjure", slot, "keep"] => {
            ops.push(Op::Act(Act::Conjure(num(slot)?)));
            ops.push(Op::Act(Act::KeepGateway));
        }
        ["expect", "dimension", "none"] => ops.push(Op::Act(Act::Expect(Check::Dimension(None)))),
        ["expect", "dimension", id] => {
            ops.push(Op::Act(Act::Expect(Check::Dimension(Some(num(id)?)))))
        }
        ["expect", "mana", min, max] => ops.push(Op::Act(Act::Expect(Check::Mana {
            min: num(min)?,
            max: num(max)?,
        }))),
        ["wield", item] => ops.push(Op::Act(Act::Wield(item.to_string()))),
        ["side", item] => ops.push(Op::Act(Act::Side(item.to_string()))),
        ["expect", "world_threads", n] => {
            ops.push(Op::Act(Act::Expect(Check::WorldThreads(num::<usize>(n)?))))
        }
        ["expect", "switch_idle"] => ops.push(Op::Act(Act::Expect(Check::SwitchIdle))),
        ["expect", "chunks", n] => ops.push(Op::Act(Act::Expect(Check::Chunks(num::<usize>(n)?)))),
        ["expect", "pos", x, y, z] => ops.push(Op::Act(Act::Expect(Check::Pos {
            at: [num(x)?, num(y)?, num(z)?],
            tol: 0.5,
        }))),
        ["expect", "pos", x, y, z, tol] => ops.push(Op::Act(Act::Expect(Check::Pos {
            at: [num(x)?, num(y)?, num(z)?],
            tol: num(tol)?,
        }))),
        ["expect", "side", item] => ops.push(Op::Act(Act::Expect(Check::Side {
            item: none_or(item),
        }))),
        ["expect", "slot", "bag", n, item] => {
            let n: usize = num(n)?;
            if n > 35 {
                return Err("the bag has slots 0 to 35".into());
            }
            ops.push(Op::Act(Act::Expect(Check::SlotBag {
                n,
                item: none_or(item),
            })));
        }
        ["expect", "slot", "hot", col, item] => {
            let col: usize = num(col)?;
            if col > 8 {
                return Err("the hotbar has cells 0 to 8".into());
            }
            ops.push(Op::Act(Act::Expect(Check::SlotHot {
                col,
                item: none_or(item),
            })));
        }
        ["expect", "grid", cell, item, rest @ ..] => {
            let cell: usize = num(cell)?;
            if cell > 3 {
                return Err("the crafting grid has cells 0 to 3".into());
            }
            let count = match rest {
                [] => None,
                [n] => Some(num(n)?),
                _ => return Err("expect grid <cell> <item> [count]".into()),
            };
            ops.push(Op::Act(Act::Expect(Check::Grid {
                cell,
                item: none_or(item),
                count,
            })));
        }
        ["expect", "owned", item, n] => {
            ops.push(Op::Act(Act::Expect(Check::Owned {
                item: item.to_string(),
                n: num(n)?,
            })));
        }
        ["expect", "hand", "held"] => ops.push(Op::Act(Act::Expect(Check::Hand(true)))),
        ["expect", "hand", "empty"] => ops.push(Op::Act(Act::Expect(Check::Hand(false)))),
        ["expect", "held", item] => ops.push(Op::Act(Act::Expect(Check::Held(item.to_string())))),
        ["expect", "aimed_not", name] => {
            ops.push(Op::Act(Act::Expect(Check::AimedNot(name.to_string()))))
        }
        ["expect", "line", phase] => ops.push(Op::Act(Act::Expect(Check::Line(phase.to_string())))),
        ["wait_game", ms] => ops.push(Op::Game(num(ms)?)),
        ["wait_line", phase, ms] => ops.push(Op::Line(phase.to_string(), num(ms)?)),
        ["expect", "blow", share] => ops.push(Op::Act(Act::Expect(Check::Blow(num(share)?)))),
        ["expect", what @ ("parried" | "stunned" | "wounded"), min, max] => {
            let what = match *what {
                "parried" => Tally::Parried,
                "stunned" => Tally::Stunned,
                _ => Tally::Wounded,
            };
            ops.push(Op::Act(Act::Expect(Check::Tally(
                what,
                num(min)?,
                num(max)?,
            ))))
        }
        ["wait_blow", ms] => ops.push(Op::Blow(num(ms)?)),
        ["expect", "aimed", name] => ops.push(Op::Act(Act::Expect(Check::Aimed(name.to_string())))),
        ["expect", "aimed_not", name] => {
            ops.push(Op::Act(Act::Expect(Check::AimedNot(name.to_string()))))
        }
        ["expect", "creative", "tab", n] => {
            ops.push(Op::Act(Act::Expect(Check::CreativeTab(num(n)?))))
        }
        ["expect", "creative", "search"] => {
            ops.push(Op::Act(Act::Expect(Check::CreativeSearch(String::new()))))
        }
        ["expect", "creative", "search", text] => ops.push(Op::Act(Act::Expect(
            Check::CreativeSearch(text.to_string()),
        ))),
        ["expect", "selected", n] => {
            let n: usize = num(n)?;
            if n > 8 {
                return Err("the hotbar has slots 0 to 8".into());
            }
            ops.push(Op::Act(Act::Expect(Check::Selected(n))));
        }
        ["give", item, n] => ops.push(Op::Act(Act::Give {
            item: item.to_string(),
            n: num(n)?,
            prefix: None,
        })),
        ["give", item, n, prefix] => ops.push(Op::Act(Act::Give {
            item: item.to_string(),
            n: num(n)?,
            prefix: Some(prefix.to_string()),
        })),
        ["collect", item, n] => ops.push(Op::Act(Act::Collect {
            item: item.to_string(),
            n: num(n)?,
        })),
        ["quest", "track", key] => ops.push(Op::Act(Act::QuestTrack(key.to_string()))),
        ["quest", "open", key] => ops.push(Op::Act(Act::QuestOpen(key.to_string()))),
        ["quest", "take", name] => ops.push(Op::Act(Act::QuestTake(name.to_string()))),
        ["expect", "pinned", key] => {
            ops.push(Op::Act(Act::Expect(Check::Pinned { key: none_or(key) })))
        }
        ["tick", "skip", n] => ops.push(Op::Act(Act::SkipTicks(num(n)?))),
        ["quit"] => ops.push(Op::Act(Act::Quit)),
        _ => return Err("unknown line".into()),
    }
    Ok(())
}

/// A click: move (when a place is given), press now, release on the next frame.
fn click(button: MouseKey, at: Option<(f32, f32)>, ops: &mut Vec<Op>) {
    if let Some((x, y)) = at {
        ops.push(Op::Act(Act::Move { x, y }));
    }
    ops.push(Op::Act(Act::Button {
        button,
        pressed: true,
    }));
    ops.push(Op::Frames(1));
    ops.push(Op::Act(Act::Button {
        button,
        pressed: false,
    }));
}

/// The armour slot a name means, with its index in `Armour` order.
fn gear_slot(name: &str) -> Result<(&'static str, usize), String> {
    match name {
        "helmet" => Ok(("helmet", 0)),
        "chestplate" | "chest" => Ok(("chestplate", 1)),
        "leggings" => Ok(("leggings", 2)),
        "boots" => Ok(("boots", 3)),
        _ => Err(format!(
            "'{name}' is not a gear slot: helmet, chestplate, leggings or boots"
        )),
    }
}

fn num<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse().map_err(|_| format!("'{s}' is not a number"))
}

fn button(s: &str) -> Result<MouseKey, String> {
    match s {
        "left" => Ok(MouseKey::Left),
        "right" => Ok(MouseKey::Right),
        "middle" => Ok(MouseKey::Middle),
        _ => Err("the mouse button is left, right or middle".into()),
    }
}

/// An item key from a script, where `none` means empty.
fn none_or(item: &str) -> String {
    if item == "none" {
        String::new()
    } else {
        item.to_string()
    }
}

fn open(s: &str) -> Result<bool, String> {
    match s {
        "open" => Ok(true),
        "closed" => Ok(false),
        _ => Err("say open or closed".into()),
    }
}

/// The winit key for a script's key name (see the module's list).
pub fn key_code(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    const LETTERS: [KeyCode; 26] = [
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO,
        KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
    ];
    const DIGITS: [KeyCode; 10] = [
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    ];
    const FUNCTION: [KeyCode; 12] = [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12];
    if let Some(l) = name.strip_prefix("Key") {
        let b = l.as_bytes();
        if b.len() == 1 && b[0].is_ascii_uppercase() {
            return Some(LETTERS[(b[0] - b'A') as usize]);
        }
    }
    if let Some(d) = name.strip_prefix("Digit") {
        if let Ok(i) = d.parse::<usize>() {
            return DIGITS.get(i).copied();
        }
    }
    if let Some(f) = name.strip_prefix('F') {
        if let Ok(i) = f.parse::<usize>() {
            if (1..=12).contains(&i) {
                return Some(FUNCTION[i - 1]);
            }
        }
    }
    Some(match name {
        "Escape" => Escape,
        "Tab" => Tab,
        "Space" => Space,
        "Enter" => Enter,
        "Backspace" => Backspace,
        "ShiftLeft" => ShiftLeft,
        "ShiftRight" => ShiftRight,
        "ControlLeft" => ControlLeft,
        "ControlRight" => ControlRight,
        "AltLeft" => AltLeft,
        "ArrowUp" => ArrowUp,
        "ArrowDown" => ArrowDown,
        "ArrowLeft" => ArrowLeft,
        "ArrowRight" => ArrowRight,
        _ => return None,
    })
}

/// Read the script file named by TERRANE_INPUT and parse it.
pub fn from_file(path: &Path) -> Result<Vec<Op>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    parse(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gateway_waits_end_on_state_and_fail_at_the_timeout() {
        let t0 = Instant::now();
        let gate = |want| Wait::Gateway {
            want,
            since: t0,
            deadline: t0 + Duration::from_millis(100),
        };
        let mut run = Runner::new(parse("wait_far_side 100").unwrap(), PathBuf::new());
        run.wait = gate(None);
        run.gateway_frame(false, None, t0);
        assert!(matches!(run.wait, Wait::Gateway { .. }), "still loading");
        run.gateway_frame(true, None, t0);
        assert!(matches!(run.wait, Wait::Idle) && run.failed == 0);
        run.wait = gate(Some(Some(1)));
        run.gateway_frame(true, None, t0 + Duration::from_millis(101));
        assert!(matches!(run.wait, Wait::Idle) && run.failed == 1);
    }

    #[test]
    fn the_stream_checks_parse() {
        assert_eq!(
            parse("wait_settled 40000\nexpect holes 0").unwrap(),
            vec![
                Op::Settled(40000),
                Op::Act(Act::Expect(Check::Holes { max: 0 }))
            ]
        );
        assert!(parse("wait_settled soon").is_err());
        assert!(parse("expect holes").is_err());
    }

    #[test]
    fn gear_and_position_checks_parse() {
        let ops = parse("expect gear chest wood_chestplate\nexpect gear boots none\nexpect pos 1 62.5 -3\nexpect pos 1 62 -3 2").unwrap();
        assert_eq!(
            ops[0],
            Op::Act(Act::Expect(Check::Gear {
                slot: "chestplate",
                index: 1,
                item: "wood_chestplate".into(),
            }))
        );
        assert_eq!(
            ops[1],
            Op::Act(Act::Expect(Check::Gear {
                slot: "boots",
                index: 3,
                item: String::new(),
            }))
        );
        assert_eq!(
            ops[2],
            Op::Act(Act::Expect(Check::Pos {
                at: [1.0, 62.5, -3.0],
                tol: 0.5,
            }))
        );
        assert_eq!(
            ops[3],
            Op::Act(Act::Expect(Check::Pos {
                at: [1.0, 62.0, -3.0],
                tol: 2.0,
            }))
        );
        assert_eq!(
            parse("expect health 84 86").unwrap()[0],
            Op::Act(Act::Expect(Check::Health {
                min: 84.0,
                max: 86.0,
            }))
        );
        assert!(
            parse("expect gear ring some_item").is_err(),
            "unknown slot is refused"
        );
        assert!(
            parse("expect pos 1 2").is_err(),
            "a position needs three numbers"
        );
    }

    #[test]
    fn wait_for_ends_when_its_check_holds() {
        let now = Instant::now();
        let mut r = Runner::new(parse("wait_for 100 sign open").unwrap(), PathBuf::new());
        r.advance(now);
        assert_eq!(r.hoped(), Some(&Check::Sign(true)));
        r.hoped_frame(false, String::new(), now + Duration::from_millis(200));
        assert!(r.hoped().is_some(), "a slow renderer gets its frames");
        r.hoped_frame(true, String::new(), now);
        assert!(r.hoped().is_none() && r.advance(now).is_empty() && r.done());
        assert_eq!(r.failed, 0);
        assert!(parse("wait_for 100 nonsense").is_err());
    }

    #[test]
    fn a_tap_waits_for_its_control_to_stand_still() {
        let now = Instant::now();
        let mut r = Runner::new(parse("tap play\nlog done").unwrap(), PathBuf::new());
        assert!(r.advance(now).is_empty());
        assert_eq!(r.target(), Some("play"));
        // Sliding in, then at rest.
        for x in [10.0, 20.0, 30.0, 30.0, 30.0] {
            r.target_frame(Some([x, 5.0]), now);
        }
        assert_eq!(r.target(), Some("play"));
        r.target_frame(Some([30.0, 5.0]), now);
        assert_eq!(r.advance(now), vec![Act::Move { x: 30.0, y: 5.0 }]);
        assert_eq!(r.failed, 0);
    }

    #[test]
    fn a_tap_on_a_missing_control_fails_and_presses_nothing() {
        let now = Instant::now();
        let mut r = Runner::new(parse("tap play").unwrap(), PathBuf::new());
        r.advance(now);
        for _ in 0..=TARGET_FRAMES {
            r.target_frame(None, now + Duration::from_millis(TARGET_MS));
        }
        assert_eq!(r.failed, 1);
        assert!(r.advance(now).is_empty() && r.done());
    }

    #[test]
    fn click_is_press_then_release_next_frame() {
        let ops = parse("click left 10 20").unwrap();
        assert_eq!(ops[0], Op::Act(Act::Move { x: 10.0, y: 20.0 }));
        assert_eq!(
            ops[1],
            Op::Act(Act::Button {
                button: MouseKey::Left,
                pressed: true
            })
        );
        assert_eq!(ops[2], Op::Frames(1));
        assert_eq!(
            ops[3],
            Op::Act(Act::Button {
                button: MouseKey::Left,
                pressed: false
            })
        );
    }

    #[test]
    fn stand_sets_the_feet_and_the_view() {
        let ops = parse("stand 507.5 181 509.5 1.57 -0.2").unwrap();
        assert_eq!(
            ops,
            vec![Op::Act(Act::Stand {
                at: [507.5, 181.0, 509.5],
                yaw: 1.57,
                pitch: -0.2
            })]
        );
        assert!(parse("stand 1 2 3").is_err());
    }

    #[test]
    fn tap_presses_and_releases_with_a_frame_between() {
        let ops = parse("key tap KeyM").unwrap();
        assert_eq!(ops.len(), 3);
        assert_eq!(ops[1], Op::Frames(1));
    }

    #[test]
    fn drag_steps_interpolate_and_end_released() {
        let ops = parse("drag 0 0 100 0 4").unwrap();
        let moves: Vec<f32> = ops
            .iter()
            .filter_map(|o| match o {
                Op::Act(Act::Move { x, .. }) => Some(*x),
                _ => None,
            })
            .collect();
        assert_eq!(moves, vec![0.0, 25.0, 50.0, 75.0, 100.0]);
        assert_eq!(
            ops.last(),
            Some(&Op::Act(Act::Button {
                button: MouseKey::Left,
                pressed: false
            }))
        );
    }

    #[test]
    fn checks_and_comments_parse() {
        let ops =
            parse("# a comment\nexpect count stone 3 # trailing\nexpect pack closed\nwait_ms 50")
                .unwrap();
        assert_eq!(
            ops,
            vec![
                Op::Act(Act::Expect(Check::Count {
                    item: "stone".into(),
                    n: 3
                })),
                Op::Act(Act::Expect(Check::Pack(false))),
                Op::Millis(50),
            ]
        );
    }

    #[test]
    fn bad_lines_name_their_number() {
        let err = parse("wait 2\nkey down Nope").unwrap_err();
        assert!(err.starts_with("line 2"), "{err}");
        assert!(parse("expect selected 9").is_err());
        assert!(parse("mouse move x 2").is_err());
    }

    #[test]
    fn key_names_map_to_winit_codes() {
        assert_eq!(key_code("KeyM"), Some(KeyCode::KeyM));
        assert_eq!(key_code("Digit3"), Some(KeyCode::Digit3));
        assert_eq!(key_code("F12"), Some(KeyCode::F12));
        assert_eq!(key_code("ShiftLeft"), Some(KeyCode::ShiftLeft));
        assert_eq!(key_code("Bogus"), None);
    }

    #[test]
    fn runner_waits_for_frames_and_stops_at_a_shot() {
        let ops = parse("key down KeyW\nwait 2\nkey up KeyW\nshot a\nkey down KeyS").unwrap();
        let mut r = Runner::new(ops, PathBuf::from("/tmp/x"));
        let now = Instant::now();
        assert_eq!(r.advance(now).len(), 1); // key down, then the wait of 2 frames starts
        assert!(r.advance(now).is_empty()); // frame 1 of 2
        assert_eq!(r.advance(now).len(), 2); // wait over: key up, then the shot starts
        assert_eq!(r.shot_request(), Some("a"));
        assert!(r.advance(now).is_empty()); // held until the shot is saved
        assert!(!r.done());
    }
}

#[cfg(test)]
mod pan_script_tests {
    #[test]
    fn fast_pan_script_parses() {
        let text = include_str!("../../../docs/workflow/input-scripts/pan_fast_turns.input");
        assert!(
            super::parse(text).is_ok(),
            "pan_fast_turns.input does not parse"
        );
    }
}
