//! RustBot's Korean, Spanish, French, German, Russian and Arabic: one engine, and for each language a
//! folder in `data/` with its patterns, phrases and knowledge. Every language is a feature of this crate.
//!
//! There is no original to compare these rules with: `tests/` says what they should answer.

#[macro_use]
extern crate rules;

mod modules;
mod pack;
mod text;

pub use rules::runtime::{self, Memory};

/// A language as a module of its own, with its `turn` and `turn_at`.
macro_rules! language {
    ($(#[$doc:meta])* $name:ident, $code:literal, $script:ident) => {
        $(#[$doc])*
        #[cfg(feature = $code)]
        pub mod $name {
            use std::sync::LazyLock;

            use rules::book::Book;
            use rules::runtime::{Answer, Engine, Memory};

            use crate::modules::*;
            use crate::pack::Pack;
            use crate::text::{self, Script};

            const RIDDLES: &str = include_str!(concat!("../data/", $code, "/riddles.txt"));
            const BOOKS: [&str; 3] = [
                include_str!(concat!("../data/", $code, "/know.txt")),
                include_str!(concat!("../data/", $code, "/safety.txt")),
                include_str!(concat!("../data/", $code, "/talk.txt")),
            ];

            static PACK: LazyLock<Pack> =
                LazyLock::new(|| Pack::new($code, Script::$script, include_str!(concat!("../data/", $code, "/pack.txt")), RIDDLES));
            static BOOK: LazyLock<Book> = LazyLock::new(|| {
                scripted::book(
                    &PACK,
                    &BOOKS,
                    |s| text::bare(&text::normalize(Script::$script, s)),
                    |name| format!("{} ", PACK.say("address").replace("{name}", name)),
                    |title| PACK.say("unsure").replace("{title}", title),
                    |title, reply| PACK.say("perhaps").replace("{title}", title).replace("{reply}", reply),
                )
            });
            static ENGINE: Engine = Engine {
                modules: &[
                    ("calendar", |t| calendar::respond(&PACK, t)),
                    ("fallback", |t| fallback::respond(&PACK, t)),
                    ("followup", |t| followup::respond(&PACK, t)),
                    ("games", |t| games::respond(&PACK, t)),
                    ("geography", |t| geography::respond(&PACK, t)),
                    ("maths", |t| maths::respond(&PACK, t)),
                    ("profile", |t| profile::respond(&PACK, t)),
                    ("scripted", |t| scripted::respond(&BOOK, t)),
                    ("units", |t| units::respond(&PACK, t)),
                    ("words", |t| words::respond(&PACK, t)),
                ],
                normalize: |s| text::normalize(Script::$script, s),
                bare: text::bare,
                core: |s| PACK.core(s),
                is_question: |s| PACK.is_question(s),
                observe: |t| profile::observe(&PACK, t),
                fallback: "🙂",
            };

            /// One turn. Updates the memory in place.
            pub fn turn(text: &str, memory: &mut Memory) -> Answer {
                ENGINE.turn(text, memory)
            }

            /// [`turn`], with the clock given.
            pub fn turn_at(text: &str, memory: &mut Memory, now: chrono::NaiveDateTime) -> Answer {
                ENGINE.turn_at(text, memory, now)
            }

            #[cfg(test)]
            mod tests {
                use super::*;

                #[test]
                fn the_book_is_whole() {
                    scripted::check(&BOOK, turn);
                }
            }
        }
    };
}

language!(korean, "ko", Hangul);
language!(spanish, "es", Latin);
language!(french, "fr", Latin);
language!(german, "de", German);
language!(russian, "ru", Cyrillic);
language!(arabic, "ar", Arabic);
