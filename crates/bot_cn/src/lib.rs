//! PyBot's Chinese engine: rules that read Chinese directly, with no translation step.
//!
//! Ported by hand from [pybot-cn](https://github.com/eust-w/pybot-cn), and held against it turn by
//! turn by `tools/parity_cn.py`. What the engine knows is in `data/`, as text files that can be edited
//! directly; the format is described in [`modules::scripted`].

#[macro_use]
mod re;

mod lunar;
mod modules;
mod number;
mod random;
pub mod runtime;
pub mod text;

pub use runtime::{turn, turn_at, Memory};
pub use text::{detect, Lang};
