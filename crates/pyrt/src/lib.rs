//! The parts of Python's semantics that PyBot's rules depend on.
//!
//! The rules in the `bot` crate are ported function by function and keep their dynamic data model,
//! so this crate supplies it: values, `re`, `random`, sets that iterate in CPython's order, dates
//! and number formatting.

pub mod builtins;
pub mod call;
pub mod ext;
pub mod iter;
pub mod literal;
pub mod methods;
pub mod ops;
pub mod random;
pub mod regex;
pub mod rt;
pub mod set;
pub mod text;
pub mod value;
