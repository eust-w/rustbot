//! A turn: every module may propose replies, and the one with the highest score is said.
//!
//! What a reply would change in the memory is part of the proposal, so a reply that is not picked
//! leaves no trace. A module that fails is skipped, and a turn never fails.

use chrono::{Local, NaiveDateTime};

use crate::random;
use crate::re::Re;

/// How much of each end of a very long line is read closely, in characters.
const EDGE: usize = 150;

/// A module could not deal with the line. Its replies are dropped.
#[derive(Debug, PartialEq)]
pub struct Fail;

pub type Replies = Result<Vec<Reply>, Fail>;

/// What the last question was about, so that 「那日本呢」 can ask it again of something else.
#[derive(Debug, Clone, PartialEq)]
pub struct Slot {
    pub kind: &'static str,
    pub old: String,
    pub question: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Game {
    Riddle { index: usize },
    Guess { number: usize, tries: usize },
    Chain { last: String, used: Vec<String> },
}

/// What saying a reply changes in the memory.
#[derive(Debug, Clone, Default)]
struct Effects {
    topic: Option<String>,
    poem: Option<String>,
    last_number: Option<String>,
    riddles_seen: Option<Vec<usize>>,
    /// `Some(None)` clears it.
    slot: Option<Option<Slot>>,
    game: Option<Game>,
}

#[derive(Debug, Clone)]
pub struct Reply {
    pub score: i64,
    pub text: String,
    pub module: Option<&'static str>,
    effects: Effects,
}

impl Reply {
    pub fn new(score: i64, text: impl Into<String>) -> Reply {
        Reply { score, text: text.into(), module: None, effects: Effects::default() }
    }

    /// What the reply is about, if it says.
    pub fn about(&self) -> Option<&str> {
        self.effects.topic.as_deref()
    }

    /// The reply as the only proposal.
    pub fn only(self) -> Replies {
        Ok(vec![self])
    }

    pub fn module(self, module: &'static str) -> Reply {
        Reply { module: Some(module), ..self }
    }

    pub fn topic(mut self, title: &str) -> Reply {
        self.effects.topic = Some(title.into());
        self
    }

    pub fn poem(mut self, title: &str) -> Reply {
        self.effects.poem = Some(title.into());
        self
    }

    pub fn last_number(mut self, number: String) -> Reply {
        self.effects.last_number = Some(number);
        self
    }

    pub fn riddles_seen(mut self, seen: Vec<usize>) -> Reply {
        self.effects.riddles_seen = Some(seen);
        self
    }

    pub fn game(mut self, game: Game) -> Reply {
        self.effects.game = Some(game);
        self
    }

    pub fn slot(self, kind: &'static str, old: &str, question: &str) -> Reply {
        self.set_slot(Some(Slot { kind, old: old.into(), question: question.into() }))
    }

    pub fn set_slot(mut self, slot: Option<Slot>) -> Reply {
        self.effects.slot = Some(slot);
        self
    }

    /// The slot the reply sets, if it sets or clears one.
    pub fn sets_slot(&self) -> Option<&Option<Slot>> {
        self.effects.slot.as_ref()
    }
}

/// What the user has said about themselves.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct User {
    pub name: Option<String>,
    pub surname: Option<String>,
    pub age: Option<u32>,
    pub city: Option<String>,
    pub home: Option<String>,
    pub job: Option<String>,
    pub birthday: Option<String>,
    pub pet: Option<String>,
    /// Family, friends and pets with their names.
    pub others: Vec<(String, String)>,
    pub likes: Vec<String>,
    pub dislikes: Vec<String>,
    pub allergies: Vec<String>,
    pub notes: Vec<String>,
}

impl User {
    /// Someone's name, by who they are to the user.
    pub fn set_other(&mut self, who: &str, name: &str) {
        match self.others.iter_mut().find(|o| o.0 == who) {
            Some(other) => other.1 = name.into(),
            None => self.others.push((who.into(), name.into())),
        }
    }
}

/// Add a value to a list that has each only once.
pub fn add(values: &mut Vec<String>, value: &str) {
    if !values.iter().any(|v| v == value) {
        values.push(value.into());
    }
}

/// Something learned from a line.
#[derive(Debug, Clone, PartialEq)]
pub enum Fact {
    Name,
    Surname(String),
    Age(u32),
    City(String),
    Home(String),
    Job(String),
    Birthday(String),
    Other(String, String),
    Pet(String),
    Like(String),
    Dislike(String),
    Allergy(String),
    Note(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Said {
    pub user: String,
    pub bot: String,
    pub module: Option<&'static str>,
}

/// One conversation's memory.
#[derive(Debug, Clone, Default)]
pub struct Memory {
    pub user: User,
    pub topic: Option<String>,
    pub poem: Option<String>,
    pub last_number: Option<String>,
    pub riddles_seen: Vec<usize>,
    pub slot: Option<Slot>,
    pub game: Option<Game>,
    pub turns: Vec<Said>,
}

impl Memory {
    fn apply(&mut self, effects: Effects) {
        // A game lasts only while its replies go on setting it.
        self.game = effects.game;
        fn set<T>(old: &mut Option<T>, new: Option<T>) {
            if new.is_some() {
                *old = new;
            }
        }
        set(&mut self.topic, effects.topic);
        set(&mut self.poem, effects.poem);
        set(&mut self.last_number, effects.last_number);
        if let Some(seen) = effects.riddles_seen {
            self.riddles_seen = seen;
        }
        if let Some(slot) = effects.slot {
            self.slot = slot;
        }
    }
}

type Respond = fn(&mut Turn) -> Replies;

/// A language: how its lines are read, and the modules that answer them.
pub struct Engine {
    /// Every module by name. Between equal scores the earlier one wins.
    pub modules: &'static [(&'static str, Respond)],
    /// One form for everything that can be written in several ways, with punctuation.
    pub normalize: fn(&str) -> String,
    /// The words alone, without punctuation and spaces.
    pub bare: fn(&str) -> String,
    /// Also without politeness and particles.
    pub core: fn(&str) -> String,
    pub is_question: fn(&str) -> bool,
    /// Learns from a line before any module answers it.
    pub observe: fn(&mut Turn),
    /// The reply when no module has one.
    pub fallback: &'static str,
}

/// The line as the modules see it.
pub struct Turn<'a> {
    engine: &'static Engine,
    pub raw: String,
    /// Normalized, with punctuation.
    pub n: String,
    /// Without punctuation.
    pub t: String,
    /// Also without politeness and particles.
    pub core: String,
    /// All of a long line, without punctuation: a cry for help in the middle must not be missed.
    pub full: String,
    pub question: bool,
    pub now: NaiveDateTime,
    pub memory: &'a mut Memory,
    /// Set when a follow-up asks an earlier question again.
    pub again: bool,
    pub learned: Vec<Fact>,
}

impl<'a> Turn<'a> {
    pub fn new(engine: &'static Engine, raw: &str, memory: &'a mut Memory, now: NaiveDateTime, again: bool) -> Turn<'a> {
        let chars: Vec<char> = raw.chars().collect();
        let n = if chars.len() <= 2 * EDGE {
            (engine.normalize)(raw)
        } else {
            let ends = chars[..EDGE].iter().chain(&['。']).chain(&chars[chars.len() - EDGE..]);
            (engine.normalize)(&ends.collect::<String>())
        };
        Turn {
            engine,
            raw: raw.into(),
            t: (engine.bare)(&n),
            core: (engine.core)(&n),
            full: (engine.bare)(&(engine.normalize)(raw)),
            question: (engine.is_question)(&n),
            n,
            now,
            memory,
            again,
            learned: Vec::new(),
        }
    }

    pub fn has(&self, pattern: &Re) -> bool {
        pattern.is_match(&self.t)
    }

    pub fn whole(&self, pattern: &Re) -> bool {
        pattern.full(&self.core).is_some() || pattern.full(&self.t).is_some()
    }

    /// What an engine would reply to another line at this point, the best first.
    pub fn ask(&mut self, engine: &'static Engine, text: &str) -> Vec<Reply> {
        propose(&mut Turn::new(engine, text, self.memory, self.now, true))
    }
}

/// One of the options at random, if possible not one of the last few things said.
pub fn pick<'a, S: AsRef<str>>(options: &'a [S], memory: &Memory) -> &'a str {
    let recent = &memory.turns[memory.turns.len().saturating_sub(6)..];
    let fresh: Vec<&'a S> = options.iter().filter(|o| !recent.iter().any(|t| t.bot == o.as_ref())).collect();
    if fresh.is_empty() {
        random::choice(options).as_ref()
    } else {
        let fresh = *random::choice(&fresh);
        fresh.as_ref()
    }
}

/// Every module's proposals, the best first.
fn propose(turn: &mut Turn) -> Vec<Reply> {
    let mut found = Vec::new();
    for (name, respond) in turn.engine.modules {
        if let Ok(replies) = respond(turn) {
            found.extend(replies.into_iter().map(|r| Reply { module: r.module.or(Some(name)), ..r }));
        }
    }
    found.sort_by_key(|r| std::cmp::Reverse(r.score));
    found
}

/// The last question again, about something else.
pub fn ask_again(turn: &mut Turn, new: &str) -> Replies {
    let Some(slot) = turn.memory.slot.clone().filter(|_| !turn.again) else {
        return Ok(vec![]);
    };
    let is_year = slot.old.chars().all(|c| pyrt::text::decimal_value(c).is_some());
    let new = if is_year { new.strip_suffix('年').unwrap_or(new) } else { new };
    let asked = slot.question.replacen(&slot.old, new, 1);
    if asked == slot.question {
        return Ok(vec![]);
    }
    // The question is asked as if there had been none before it.
    turn.memory.slot = None;
    let found = propose(&mut Turn::new(turn.engine, &asked, turn.memory, turn.now, true));
    turn.memory.slot = Some(slot);
    let best = found.into_iter().find(|r| r.score >= 450 && r.sets_slot().is_some());
    Ok(best.map(|r| Reply::new(430, r.text.as_str()).set_slot(r.sets_slot().cloned().flatten())).into_iter().collect())
}

/// What a turn came to.
pub struct Answer {
    pub reply: String,
    pub module: Option<&'static str>,
    pub candidates: Vec<Reply>,
}

/// Whether to keep a reply.
pub type Believe<'a> = &'a dyn Fn(&Reply) -> bool;

impl Engine {
    /// One turn. Updates the memory in place.
    pub fn turn(&'static self, text: &str, memory: &mut Memory) -> Answer {
        self.turn_at(text, memory, Local::now().naive_local())
    }

    /// [`Engine::turn`], with the clock given.
    pub fn turn_at(&'static self, text: &str, memory: &mut Memory, now: NaiveDateTime) -> Answer {
        self.answer(None, text, memory, now)
    }

    /// [`Engine::turn_at`], where a line with no reply that scores above `sure` goes on to another engine.
    /// That one is heard only if it is surer; otherwise the turn is what it would be without it.
    /// `believe` says which of the replies of either to keep.
    pub fn turn_or(
        &'static self,
        other: &'static Engine,
        sure: i64,
        believe: Believe,
        text: &str,
        memory: &mut Memory,
        now: NaiveDateTime,
    ) -> Answer {
        self.answer(Some((other, sure, believe)), text, memory, now)
    }

    fn answer(
        &'static self,
        other: Option<(&'static Engine, i64, Believe)>,
        text: &str,
        memory: &mut Memory,
        now: NaiveDateTime,
    ) -> Answer {
        let mut turn = Turn::new(self, text, memory, now, false);
        (self.observe)(&mut turn);
        let mut candidates = propose(&mut turn);
        if let Some((other, sure, believe)) = other {
            candidates.retain(believe);
            let score = candidates.first().map_or(0, |r| r.score);
            if score <= sure {
                let mut found = propose(&mut Turn::new(other, text, memory, now, false));
                found.retain(believe);
                if found.first().is_some_and(|r| r.score > score) {
                    candidates = found;
                }
            }
        }
        let best = candidates.first().cloned().unwrap_or_else(|| Reply::new(0, self.fallback));
        memory.apply(best.effects);
        memory.turns.push(Said { user: text.into(), bot: best.text.clone(), module: best.module });
        Answer { reply: best.text, module: best.module, candidates }
    }
}
