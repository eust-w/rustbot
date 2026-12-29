//! RustBot's Japanese engine: rules that read Japanese directly, with no translation step.
//!
//! PyBot has no Japanese, so there is no original to compare these rules with: `tests/talk.rs` says what
//! they should answer. What the engine knows is in `data/`, as text files that can be edited directly.

#[macro_use]
extern crate rules;

mod modules;
mod number;
pub mod text;

pub use rules::runtime::{self, Memory};
use rules::{random, re};

/// One turn. Updates the memory in place.
pub fn turn(text: &str, memory: &mut Memory) -> runtime::Answer {
    modules::ENGINE.turn(text, memory)
}

/// [`turn`], with the clock given.
pub fn turn_at(text: &str, memory: &mut Memory, now: chrono::NaiveDateTime) -> runtime::Answer {
    modules::ENGINE.turn_at(text, memory, now)
}
