//! RustBot's Chinese engine: rules that read Chinese directly, with no translation step.
//!
//! Ported by hand from [pybot-cn](https://github.com/eust-w/pybot-cn), and held against it turn by
//! turn by `tools/parity_cn.py`. What the engine knows is in `data/`, as text files that can be edited
//! directly; the format is described in [`rules::book`].

#[macro_use]
extern crate rules;

mod lunar;
mod modules;
pub mod number;
pub mod text;

pub use modules::{scripted, ENGINE};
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
