//! What the handwritten language engines share. A language brings its modules, its way of reading a line
//! and its data; the turns, patterns, question books and sums are here.

#[macro_use]
pub mod re;

pub mod book;
pub mod number;
pub mod random;
pub mod runtime;
pub mod sums;
pub mod sun;
pub mod text;
