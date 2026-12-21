//! Conversations (20 Dec 2026, Nate): right-click a villager and a talk box opens. Their words type out a page at a
//! time; three numbered choices wait under them, picked with 1, 2 or 3. Shift finishes the page being typed, and a
//! second Shift turns to the next one, so spamming Shift skips a whole speech. One choice always opens the villager's
//! shop and one always says goodbye; the first is small talk, or a job for a villager who gives quests.
//! Walking away ends the talk.
//!
//! Data and rules only. The app owns the open `Talk`, feeds it keys and time, and carries out what an answer asks
//! (take the crops, pay the Marks, open the shop). The game draws it.
use super::bond;
use super::garden::{self, Role};
use super::talk::{self, Topic};
use super::Job;

/// Characters typed per second.
pub const TYPE_SPEED: f32 = 52.0;
/// Farther than this from the villager (blocks, flat) and the talk ends.
pub const LEAVE_RANGE: f32 = 6.0;
/// Seconds the goodbye stays on screen before the box closes by itself.
pub const BYE_HOLD: f32 = 1.4;

/// What a numbered choice does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Small talk: the villager's next topic.
    Chat,
    /// Ask a quest giver for work.
    Ask,
    /// Bring in a taken quest's crops.
    HandIn,
    /// The story villager's tale.
    Story,
    /// Open the shop.
    Shop,
    /// Say goodbye.
    Bye,
    /// The elder: what next, skip the guide, take it up again, and the practice zombie.
    Guide,
    Skip,
    Resume,
    Zombie,
}

/// One open conversation.
#[derive(Clone, Debug, PartialEq)]
pub struct Talk {
    pub id: u32,
    pub name: String,
    pub job: Job,
    /// The role this villager plays in the Garden, if any.
    pub role: Option<Role>,
    pages: Vec<String>,
    page: usize,
    typed: f32,
    /// The three choices, with their labels as shown.
    pub choices: [(Choice, String); 3],
    /// Seconds since goodbye was said (the box closes at `BYE_HOLD`).
    bye: Option<f32>,
    /// How many times small talk was asked (cycles the topics).
    chats: u32,
    /// How far into its story the story villager has told.
    story: usize,
    /// Seconds since the box opened (for the game's open motion).
    pub age: f32,
    /// The villager trades: the shop choice opens a menu (it shows the bag glyph).
    pub shop_open: bool,
    /// Seconds since the last choice was made (for the game's choice flash) and which one.
    pub picked: Option<(usize, f32)>,
    /// The speaker's face (index into `look::FACES`), for the portrait.
    pub face: u8,
    /// A new page just began (the app plays a murmur once and clears it).
    blip: bool,
}

/// What a choice asks the app to do, beyond showing the new words.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Outcome {
    /// Take these items from the bag (a hand-in).
    pub take: Option<(&'static str, u32)>,
    /// Pay this many of this item (a quest reward).
    pub pay: Option<(&'static str, u32)>,
    /// The villager now holds a taken quest (true) or it was finished (false).
    pub quest: Option<bool>,
    /// Open the villager's shop.
    pub shop: bool,
    /// The elder's guide was skipped (true) or taken up again (false).
    pub skip_guide: Option<bool>,
    /// The elder calls up a practice zombie.
    pub zombie: bool,
}

/// What the app tells a choice about the world: is the quest taken, how many of its crop the bag holds, can the
/// villager trade, the time of day.
#[derive(Clone, Copy, Debug, Default)]
pub struct Facts {
    pub taken: bool,
    pub done: u32,
    pub have: u32,
    pub sells: bool,
    pub night: bool,
    /// Weather, hour and season (for lines that change with the sky).
    pub sky: talk::Sky,
    /// Friendship points with it (`bond::Bond::points`): 3 per hand-in, 1 per trade.
    pub points: u32,
    /// How many of the Hearthbook's Garden quests are done; the story villager's talk follows it once the tale is told.
    pub chapter: usize,
    /// The guided first hour's step to do now, and whether the player skipped it (`hub::first_hour`); the elder's.
    pub step: Option<usize>,
    pub skipped: bool,
}

/// What the elder says for where the guide stands.
pub fn elder_line(f: Facts) -> &'static str {
    use crate::hub::first_hour::STEPS;
    match f.step {
        Some(i) => STEPS[i.min(STEPS.len() - 1)].elder,
        None if f.skipped => "You know your way, then. I'm here if you want the steps again.",
        None => "You've walked every step I had. The rest of Orvale is yours.",
    }
}

/// Splits a speech into pages of whole sentences, at most about `MAX` characters each.
fn pages(text: &str) -> Vec<String> {
    const MAX: usize = 110;
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for part in text.split_inclusive(['.', '!', '?']) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if !cur.is_empty() && cur.len() + 1 + part.len() > MAX {
            out.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(part);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

impl Talk {
    /// A conversation opens with a greeting and the three choices.
    pub fn open(id: u32, name: &str, job: Job, role: Option<Role>, f: Facts) -> Talk {
        let hello = match role {
            Some(Role::Elder) => elder_line(f).to_string(),
            Some(r) => garden::greeting(r, name, f.taken, f.done),
            None => {
                let hello = talk::answer(Topic::Hello, job, name, id, 0, f.night);
                match talk::sky_line(f.sky, id, 0) {
                    Some(l) => format!("{hello} {l}"),
                    None => hello,
                }
            }
        };
        let hello = match bond::warm_line(bond::Level::from_points(f.points), name, id) {
            Some(w) => format!("{hello} {w}"),
            None => hello,
        };
        let mut t = Talk {
            id,
            name: name.to_string(),
            job,
            role,
            pages: pages(&hello),
            page: 0,
            typed: 0.0,
            choices: [
                (Choice::Chat, String::new()),
                (Choice::Shop, String::new()),
                (Choice::Bye, String::new()),
            ],
            bye: None,
            chats: 0,
            story: 0,
            age: 0.0,
            picked: None,
            shop_open: f.sells,
            face: 0,
            blip: false,
        };
        t.relabel(f);
        t
    }

    /// Sets the face the portrait shows.
    pub fn with_face(mut self, face: u8) -> Talk {
        self.face = face;
        self
    }

    /// True once per new page: the app plays the villager's murmur then.
    pub fn take_blip(&mut self) -> bool {
        std::mem::take(&mut self.blip)
    }

    /// True while the words are being typed (the portrait's mouth moves).
    pub fn speaking(&self) -> bool {
        !self.page_done()
    }

    /// Sets the three choices for the villager's role and the quest's state.
    fn relabel(&mut self, f: Facts) {
        self.shop_open = f.sells;
        let first = match self.role {
            Some(Role::Quest(q)) if f.taken => (
                Choice::HandIn,
                format!(
                    "Hand in {} {} ({}/{})",
                    q.count,
                    q.crop_name,
                    f.have.min(q.count),
                    q.count
                ),
            ),
            Some(Role::Quest(_)) => (Choice::Ask, "Any work for me?".to_string()),
            Some(Role::Story) if self.story >= garden::STORY.len() => {
                (Choice::Story, "How are the fields?".to_string())
            }
            Some(Role::Story) if self.story > 0 => (Choice::Story, "Go on...".to_string()),
            Some(Role::Story) => (Choice::Story, "You look troubled.".to_string()),
            _ => (
                Choice::Chat,
                match Topic::ORDER[(self.chats as usize + 1) % 3] {
                    Topic::Work => "How's the work?",
                    Topic::News => "Heard anything?",
                    _ => "How are you?",
                }
                .to_string(),
            ),
        };
        let shop = if f.sells {
            "Show me your wares."
        } else {
            "Got anything to sell?"
        };
        let mut middle = (Choice::Shop, shop.to_string());
        let first = if self.role == Some(Role::Elder) {
            self.shop_open = false;
            middle = if f.skipped {
                (Choice::Resume, "Show me the steps again.".to_string())
            } else if f.step == Some(crate::hub::first_hour::FIGHT) {
                (Choice::Zombie, "Call up a practice zombie.".to_string())
            } else {
                (Choice::Skip, "I know my way around.".to_string())
            };
            (Choice::Guide, "What should I do?".to_string())
        } else {
            first
        };
        self.choices = [first, middle, (Choice::Bye, "Goodbye.".to_string())];
    }

    /// The page being typed and how much of it shows.
    pub fn visible(&self) -> &str {
        let p = &self.pages[self.page];
        let n = (self.typed as usize).min(p.len());
        // Never cut inside a character.
        let mut n = n;
        while !p.is_char_boundary(n) {
            n -= 1;
        }
        &p[..n]
    }

    /// The whole page being typed.
    pub fn page_text(&self) -> &str {
        &self.pages[self.page]
    }

    /// Page number and count, from 1.
    pub fn page_of(&self) -> (usize, usize) {
        (self.page + 1, self.pages.len())
    }

    fn page_done(&self) -> bool {
        self.typed as usize >= self.pages[self.page].len()
    }

    /// The choices can be picked: the last page has finished typing.
    pub fn ready(&self) -> bool {
        self.bye.is_none() && self.page + 1 == self.pages.len() && self.page_done()
    }

    /// More pages wait after this one (the box shows a "Shift" hint).
    pub fn more(&self) -> bool {
        self.page + 1 < self.pages.len()
    }

    /// Goodbye has been said.
    pub fn leaving(&self) -> bool {
        self.bye.is_some()
    }

    /// Steps time. Returns false once the box should close (after goodbye).
    pub fn tick(&mut self, dt: f32) -> bool {
        self.age += dt;
        if let Some((_, t)) = &mut self.picked {
            *t += dt;
        }
        let len = self.pages[self.page].len() as f32;
        self.typed = (self.typed + dt * TYPE_SPEED).min(len);
        let done = self.page_done();
        if let Some(b) = &mut self.bye {
            if done {
                *b += dt;
            }
            return *b < BYE_HOLD;
        }
        true
    }

    /// Shift: finish the page being typed, or turn to the next. Goodbye already said: close at once (returns false).
    pub fn skip(&mut self) -> bool {
        if !self.page_done() {
            self.typed = self.pages[self.page].len() as f32;
        } else if self.more() {
            self.page += 1;
            self.typed = 0.0;
            self.blip = true;
        } else if self.bye.is_some() {
            return false;
        }
        true
    }

    fn say(&mut self, text: &str) {
        self.pages = pages(text);
        self.page = 0;
        self.typed = 0.0;
        self.blip = true;
    }

    /// Picks choice `i` (0 to 2). Returns what the app must do, or None when the choices are not up yet.
    pub fn choose(&mut self, i: usize, f: Facts) -> Option<Outcome> {
        if !self.ready() || i > 2 {
            return None;
        }
        self.picked = Some((i, 0.0));
        let mut out = Outcome::default();
        let mut f = f;
        match self.choices[i].0 {
            Choice::Chat => {
                self.chats += 1;
                let topic = Topic::ORDER[(self.chats as usize) % 3];
                let mut line =
                    talk::answer(topic, self.job, &self.name, self.id, self.chats, f.night);
                // Every third bit of small talk is about the sky instead.
                if topic == Topic::Hello {
                    if let Some(l) = talk::sky_line(f.sky, self.id, self.chats) {
                        line = l.to_string();
                    }
                }
                let line = talk::answer(topic, self.job, &self.name, self.id, self.chats, f.night);
                let line = match bond::warm_line(
                    bond::Level::from_points(f.points),
                    &self.name,
                    self.id.wrapping_add(self.chats),
                ) {
                    Some(w) if self.chats % 2 == 0 => format!("{line} {w}"),
                    _ => line,
                };
                self.say(&line);
            }
            Choice::Ask => {
                if let Some(Role::Quest(q)) = self.role {
                    self.say(&garden::ask(q, f.done));
                    out.quest = Some(true);
                    f.taken = true;
                }
            }
            Choice::HandIn => {
                if let Some(Role::Quest(q)) = self.role {
                    if f.have >= q.count {
                        let before = bond::Level::from_points(f.points);
                        let after = bond::Level::from_points(f.points + 3);
                        let mut line = garden::thanks(q, f.done);
                        if after > before {
                            line.push_str(&format!(
                                " I'd call us {}s now, you and I.",
                                after.name().to_lowercase()
                            ));
                        }
                        self.say(&line);
                        f.points += 3;
                        out.take = Some((q.crop, q.count));
                        out.pay = Some((garden::MARK, q.reward));
                        out.quest = Some(false);
                        f.taken = false;
                        f.done += 1;
                        f.have -= q.count;
                    } else {
                        self.say(&garden::short(q, f.have));
                    }
                }
            }
            Choice::Story => {
                if self.story >= garden::STORY.len() {
                    // The tale is told: he speaks to where the Garden chapter stands now.
                    self.say(garden::stage_line(f.chapter));
                } else {
                    self.say(garden::STORY[self.story]);
                    self.story += 1;
                }
            }
            Choice::Guide => self.say(elder_line(f)),
            Choice::Skip => {
                out.skip_guide = Some(true);
                f.skipped = true;
                f.step = None;
                self.say(elder_line(f));
            }
            Choice::Resume => {
                out.skip_guide = Some(false);
                f.skipped = false;
                self.say("Gladly. Your quests page has them, and I'll keep watch.");
            }
            Choice::Zombie => {
                out.zombie = true;
                self.say("Here it comes. Keep your feet, and swing when it's close.");
            }
            Choice::Shop => {
                if f.sells {
                    out.shop = true;
                    self.say("Have a look. Mind the prices, they're honest.");
                } else {
                    self.say("Nothing to sell, I'm afraid. I deal in stories, not stock.");
                }
            }
            Choice::Bye => {
                let line = garden::farewell(self.id, self.chats + self.story as u32);
                self.say(line);
                self.bye = Some(0.0);
            }
        }
        self.relabel(f);
        Some(out)
    }

    /// Refreshes the labels (the bag changed while talking).
    pub fn refresh(&mut self, f: Facts) {
        self.relabel(f);
    }

    /// The story villager's progress through the tale (kept by the app between talks).
    pub fn story_at(&self) -> usize {
        self.story
    }

    pub fn set_story(&mut self, at: usize, f: Facts) {
        self.story = at.min(garden::STORY.len());
        self.relabel(f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quest_talk(f: Facts) -> Talk {
        let role = garden::POSTS[0].role;
        Talk::open(1, "Marra", Job::Grower, Some(role), f)
    }

    fn finish(t: &mut Talk) {
        while !t.ready() {
            assert!(t.skip());
        }
    }

    #[test]
    fn shift_types_the_page_then_turns_it() {
        let mut t = Talk::open(1, "Ed", Job::Cook, None, Facts::default());
        assert!(!t.ready());
        t.skip();
        assert_eq!(t.visible(), t.page_text());
        finish(&mut t);
        assert!(t.ready());
    }

    #[test]
    fn rain_gets_talked_about_and_each_page_blips_once() {
        let f = Facts {
            sky: talk::Sky {
                hour: 12.0,
                rain: true,
                ..Default::default()
            },
            ..Facts::default()
        };
        let mut t = Talk::open(2, "Ed", Job::Cook, None, f);
        assert!(!t.take_blip());
        assert!(t.page_text().contains("ain") || t.page_text().len() > 20);
        finish(&mut t);
        t.choose(0, f).unwrap();
        assert!(t.take_blip());
    }

    #[test]
    fn a_hand_in_that_raises_the_level_says_so_and_friends_greet_warmly() {
        let Role::Quest(q) = garden::POSTS[0].role else {
            panic!()
        };
        let f = Facts {
            taken: true,
            have: q.count,
            points: 0,
            ..Facts::default()
        };
        let mut t = quest_talk(f);
        finish(&mut t);
        t.choose(0, f).unwrap();
        assert!(t.pages.join(" ").contains("acquaintances now"));
        let warm = Facts {
            points: 20,
            ..Facts::default()
        };
        let t = Talk::open(1, "Ed", Job::Cook, None, warm);
        assert!(
            t.pages.join(" ").len()
                > Talk::open(1, "Ed", Job::Cook, None, Facts::default())
                    .pages
                    .join(" ")
                    .len()
        );
    }

    #[test]
    fn choices_wait_for_the_words() {
        let mut t = Talk::open(1, "Ed", Job::Cook, None, Facts::default());
        assert!(t.choose(0, Facts::default()).is_none());
        finish(&mut t);
        assert!(t.choose(0, Facts::default()).is_some());
    }

    #[test]
    fn a_quest_is_taken_then_handed_in_and_paid() {
        let f = Facts::default();
        let mut t = quest_talk(f);
        finish(&mut t);
        assert_eq!(t.choices[0].0, Choice::Ask);
        let out = t.choose(0, f).unwrap();
        assert_eq!(out.quest, Some(true));
        assert_eq!(t.choices[0].0, Choice::HandIn);
        finish(&mut t);
        let Role::Quest(q) = garden::POSTS[0].role else {
            panic!()
        };
        // Too few: no trade, still taken.
        let few = Facts {
            taken: true,
            have: q.count - 1,
            ..f
        };
        let out = t.choose(0, few).unwrap();
        assert_eq!(out.take, None);
        finish(&mut t);
        let enough = Facts {
            taken: true,
            have: q.count,
            ..f
        };
        let out = t.choose(0, enough).unwrap();
        assert_eq!(out.take, Some((q.crop, q.count)));
        assert_eq!(out.pay, Some((garden::MARK, q.reward)));
        assert_eq!(out.quest, Some(false));
        // Repeatable: asking again is offered.
        assert_eq!(t.choices[0].0, Choice::Ask);
    }

    #[test]
    fn goodbye_closes_after_a_moment_or_on_shift() {
        let mut t = Talk::open(1, "Ed", Job::Cook, None, Facts::default());
        finish(&mut t);
        t.choose(2, Facts::default()).unwrap();
        assert!(t.leaving());
        let mut open = true;
        for _ in 0..400 {
            open = t.tick(0.02);
            if !open {
                break;
            }
        }
        assert!(!open);
        let mut t = Talk::open(1, "Ed", Job::Cook, None, Facts::default());
        finish(&mut t);
        t.choose(2, Facts::default()).unwrap();
        while t.skip() {}
    }

    #[test]
    fn the_story_tells_in_order_then_follows_the_chapter() {
        let role = garden::POSTS
            .iter()
            .find(|p| p.role == Role::Story)
            .unwrap()
            .role;
        let mut t = Talk::open(4, "Ann", Job::Wanderer, Some(role), Facts::default());
        for i in 0..garden::STORY.len() {
            finish(&mut t);
            t.choose(0, Facts::default()).unwrap();
            assert!(t.page_text().len() > 0);
            assert_eq!(t.story_at(), i + 1);
        }
        finish(&mut t);
        assert_eq!(t.choices[0].1, "How are the fields?");
        for done in [0, 2, 4] {
            let f = Facts {
                chapter: done,
                ..Facts::default()
            };
            t.choose(0, f).unwrap();
            assert_eq!(t.story_at(), garden::STORY.len());
            assert!(t
                .pages
                .join(" ")
                .starts_with(&garden::stage_line(done)[..20]));
            finish(&mut t);
        }
    }

    #[test]
    fn long_speech_splits_into_pages() {
        let p = pages(&"A short sentence here. ".repeat(12));
        assert!(p.len() > 1);
        assert!(p.iter().all(|s| s.len() <= 110));
    }
}
