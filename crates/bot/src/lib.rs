//! PyBot's rules in Rust.
//!
//! `compose`, `knowledge`, `memory`, `modules` and `understanding` are generated from the original
//! by `tools/py2rs.py`, one Rust module per Python module. `runtime` is written by hand.

pub mod compose;
mod hot;
pub mod knowledge;
pub mod memory;
pub mod modules;
pub mod runtime;
mod table;
pub mod understanding;

/// The id of the root package, `bot`, in [`table::MODULES`].
pub const ID: u16 = 0;
