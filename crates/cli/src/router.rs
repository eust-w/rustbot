//! Gives each line to the engine of its language, within one conversation.
//!
//! Each language is a feature of this crate, so a build can have one of them or several. With only
//! one, every line goes to it.

#[cfg(feature = "en")]
use std::cell::OnceCell;

#[cfg(feature = "en")]
use bot::runtime as english;

#[cfg(not(any(feature = "en", feature = "zh")))]
compile_error!("enable at least one language: --features en, zh or both");

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lang {
    #[cfg(feature = "en")]
    En,
    #[cfg(feature = "zh")]
    Zh,
}

pub struct Language {
    /// Its name on the command line.
    pub code: &'static str,
    pub lang: Lang,
    /// Where its rules were ported from.
    pub source: &'static str,
}

/// The languages of this build. The first answers what could be in any of them.
pub const LANGUAGES: &[Language] = &[
    #[cfg(feature = "en")]
    Language { code: "en", lang: Lang::En, source: "huggingface/pybot 24cbc0439e07" },
    #[cfg(feature = "zh")]
    Language { code: "zh", lang: Lang::Zh, source: "eust-w/pybot-cn f78c1af" },
];

/// The engines. The English one is loaded by the first line that needs it.
pub struct Bot {
    #[cfg(feature = "en")]
    english: OnceCell<english::Bot>,
    /// The only language to answer in; None goes by the line.
    lang: Option<Lang>,
}

/// One conversation's memory: a part for each engine, and the language last spoken.
#[derive(Default)]
pub struct Memory {
    #[cfg(feature = "en")]
    english: english::Memory,
    #[cfg(feature = "zh")]
    chinese: bot_cn::Memory,
    lang: Option<Lang>,
}

pub struct Turn {
    pub reply: String,
    pub module: Option<&'static str>,
}

/// The language a line is in, if that can be told. `under_way` is whether something was said before.
#[cfg(all(feature = "en", feature = "zh"))]
fn detect(text: &str, under_way: bool) -> Option<Lang> {
    bot_cn::detect(text, under_way).map(|lang| match lang {
        bot_cn::Lang::En => Lang::En,
        bot_cn::Lang::Zh => Lang::Zh,
    })
}

#[cfg(not(all(feature = "en", feature = "zh")))]
fn detect(_: &str, _: bool) -> Option<Lang> {
    None
}

impl Bot {
    pub fn new(lang: Option<Lang>) -> Bot {
        Bot {
            #[cfg(feature = "en")]
            english: OnceCell::new(),
            lang,
        }
    }

    /// One turn. Updates the memory in place.
    pub fn turn(&self, text: &str, memory: &mut Memory) -> Turn {
        // A line that could be in either language, such as a sum, stays with the one being spoken.
        let spoken = || detect(text, memory.lang.is_some()).or(memory.lang).unwrap_or(LANGUAGES[0].lang);
        let lang = self.lang.unwrap_or_else(spoken);
        memory.lang = Some(lang);
        match lang {
            #[cfg(feature = "en")]
            Lang::En => {
                #[cfg(feature = "zh")]
                if let Some(name) = &memory.chinese.user.name {
                    memory.english.suggest_name(name);
                }
                let turn = self.english.get_or_init(english::Bot::load).turn(text, &mut memory.english);
                Turn { reply: turn.reply, module: turn.module }
            }
            #[cfg(feature = "zh")]
            Lang::Zh => {
                #[cfg(feature = "en")]
                if memory.chinese.user.name.is_none() {
                    memory.chinese.user.name = memory.english.name();
                }
                let turn = bot_cn::turn(text, &mut memory.chinese);
                Turn { reply: turn.reply, module: turn.module }
            }
        }
    }
}
