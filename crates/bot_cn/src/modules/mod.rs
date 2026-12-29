//! The modules, each proposing replies to the lines it understands.

mod calendar;
mod fallback;
mod followup;
mod games;
mod geography;
mod idioms;
mod maths;
mod poems;
pub mod profile;
pub mod scripted;
mod units;
mod words;

use crate::runtime::{Replies, Turn};

type Respond = fn(&mut Turn) -> Replies;

/// Every module by name. Between equal scores the earlier one wins.
pub const ALL: [(&str, Respond); 12] = [
    ("calendar_cn", calendar::respond),
    ("fallback", fallback::respond),
    ("followup", followup::respond),
    ("games", games::respond),
    ("geography", geography::respond),
    ("idioms", idioms::respond),
    ("maths", maths::respond),
    ("poems", poems::respond),
    ("profile", profile::respond),
    ("scripted", scripted::respond),
    ("units", units::respond),
    ("words", words::respond),
];
