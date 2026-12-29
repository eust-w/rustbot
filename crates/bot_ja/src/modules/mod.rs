//! The modules, each proposing replies to the lines it understands.

mod calendar;
mod fallback;
mod followup;
mod games;
mod geography;
mod maths;
mod poems;
mod profile;
mod proverbs;
mod scripted;
mod units;
mod words;

use rules::runtime::Engine;

use crate::text;

pub static ENGINE: Engine = Engine {
    modules: &[
        ("calendar_ja", calendar::respond),
        ("fallback", fallback::respond),
        ("followup", followup::respond),
        ("games", games::respond),
        ("geography", geography::respond),
        ("maths", maths::respond),
        ("poems", poems::respond),
        ("profile", profile::respond),
        ("proverbs", proverbs::respond),
        ("scripted", scripted::respond),
        ("units", units::respond),
        ("words", words::respond),
    ],
    normalize: text::normalize,
    bare: text::bare,
    core: text::core,
    is_question: text::is_question,
    observe: profile::observe,
    fallback: "うん、続けてください。",
};
