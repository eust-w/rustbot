//! What RustBot answers in Chinese beyond the rules of pybot-cn.
//!
//! `bot_cn` is held to its original turn by turn, so nothing is added there. A line that it has no answer
//! to, or only a guess, comes here; every other reply is still its own, except that a cry for help which it
//! takes for something else is answered from `data/safety.txt`. The knowledge is plain text in
//! `data/`: books in the format of [`rules::book`], other ways to say a thing in `rewrites.txt`, and facts
//! that `tools/wikidata.py` imports.

#[macro_use]
extern crate rules;

pub mod asked;
mod book;
mod facts;
mod followup;
mod reckon;
mod rewrite;
mod similar;

use bot_cn::text;
pub use rules::runtime::{self, Memory};
use rules::runtime::{Answer, Engine, Replies, Turn};

/// The highest score of a reply of `bot_cn` that says it does not know, or guesses.
const UNSURE: i64 = 90;

/// The lowest score of an answer to a cry for help.
const DANGER: i64 = 900;

/// The score of what was worked out, which is above that of any rule but those on safety.
const WORKED_OUT: i64 = 800;

type Module = (&'static str, fn(&mut Turn) -> Replies);

const fn engine(modules: &'static [Module]) -> Engine {
    Engine {
        modules,
        normalize: text::normalize,
        bare: text::bare,
        core: text::core,
        is_question: text::is_question,
        observe: |_| {},
        fallback: "",
    }
}

static ENGINE: Engine = engine(&[
    ("facts", facts::respond),
    ("followup", followup::respond),
    ("more", book::respond),
    ("asked", asked::respond),
    ("rewrite", rewrite::respond),
    ("similar", similar::respond),
]);

static SAFETY: Engine = engine(&[("safety", book::danger)]);

/// Goes before the rules, which explain how such a thing is worked out but do not do it.
static RECKON: Engine = engine(&[("reckon", reckon::respond)]);

/// One turn. Updates the memory in place.
pub fn turn(text: &str, memory: &mut Memory) -> Answer {
    turn_at(text, memory, chrono::Local::now().naive_local())
}

/// [`turn`], with the clock given.
pub fn turn_at(text: &str, memory: &mut Memory, now: chrono::NaiveDateTime) -> Answer {
    // A cry for help is answered as one, whatever else the line could mean.
    let danger = SAFETY.turn_at(text, &mut Memory::default(), now).module.is_some();
    let (other, sure) = if danger {
        (&SAFETY, DANGER - 1)
    } else if RECKON.turn_at(text, &mut Memory::default(), now).module.is_some() {
        (&RECKON, WORKED_OUT - 1)
    } else {
        (&ENGINE, UNSURE)
    };
    let believe = asked::believer(&text::core(&text::normalize(text)));
    bot_cn::ENGINE.turn_or(other, sure, &believe, text, memory, now)
}
