//! Gives each line to the engine of its language, within one conversation.

#[cfg(feature = "en")]
use std::cell::OnceCell;
use std::collections::HashMap;

#[cfg(feature = "en")]
use bot::runtime as english;
use rules::runtime as native;

use crate::language::{detect, Lang, LANGUAGES};
use crate::topic::Topic;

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
    /// Those of the handwritten engines.
    native: HashMap<Lang, native::Memory>,
    lang: Option<Lang>,
    /// What it is about, for a follow-up in another language.
    topic: Option<Topic>,
    /// A name the user asked one engine to forget, which the others are not to bring back.
    forgotten: Option<String>,
    /// What was found on the network, when the user allows it to be used.
    #[cfg(feature = "online")]
    online: Option<online::Online>,
}

impl Memory {
    #[cfg(feature = "online")]
    pub fn online(act: bool) -> Memory {
        let online = online::Online::default();
        let online = if act { online.acting(Box::new(online::driver::Cua)) } else { online };
        Memory { online: Some(online), ..Memory::default() }
    }

    /// What the user is called, in whichever language it was told.
    #[cfg(feature = "online")]
    fn name(&self, lang: Lang) -> Option<String> {
        #[cfg(feature = "en")]
        if lang == Lang::En {
            return self.english.name().or_else(|| self.name_from_others(lang));
        }
        self.native.get(&lang).and_then(|m| m.user.name.clone()).or_else(|| self.name_from_others(lang))
    }

    /// The user's name as an engine other than that of `lang` knows it. English, which also takes for names
    /// what is none, comes last.
    fn name_from_others(&self, lang: Lang) -> Option<String> {
        let others = LANGUAGES.iter().map(|l| l.lang).filter(|l| *l != lang);
        let native = others.filter_map(|l| self.native.get(&l)?.user.name.clone()).next();
        #[cfg(feature = "en")]
        let native = native.or_else(|| if lang == Lang::En { None } else { self.english.name() });
        native.filter(|n| self.forgotten.as_ref() != Some(n))
    }
}

pub struct Turn {
    pub reply: String,
    pub module: Option<&'static str>,
    /// Its lines are to be kept, as those of code.
    pub lines: bool,
}

/// Whether the rules had no answer to a question, which is when they talk of what they cannot know.
#[cfg(feature = "online")]
fn unsure(lang: Lang, turn: &Turn) -> bool {
    match (lang, turn.module) {
        #[cfg(feature = "en")]
        (Lang::En, module) => {
            matches!(module, None | Some("greeting"))
                && rules::re!(r"(?i)beyond what I know|can't (?:see|check|look)|from here|Wikipedia|official|search|only get what you type|publishes it|That's the lot I have|don't know")
                    .is_match(&turn.reply)
        }
        (_, None | Some("fallback")) => true,
        (_, Some("identity")) => turn.reply.contains("联网"),
        _ => false,
    }
}

/// One turn of the handwritten engine of a language.
fn native(lang: Lang) -> fn(&str, &mut native::Memory) -> native::Answer {
    match lang {
        #[cfg(feature = "zh")]
        Lang::Zh => bot_cn_more::turn,
        #[cfg(feature = "ja")]
        Lang::Ja => bot_ja::turn,
        #[cfg(feature = "ko")]
        Lang::Ko => bot_intl::korean::turn,
        #[cfg(feature = "es")]
        Lang::Es => bot_intl::spanish::turn,
        #[cfg(feature = "fr")]
        Lang::Fr => bot_intl::french::turn,
        #[cfg(feature = "de")]
        Lang::De => bot_intl::german::turn,
        #[cfg(feature = "ru")]
        Lang::Ru => bot_intl::russian::turn,
        #[cfg(feature = "ar")]
        Lang::Ar => bot_intl::arabic::turn,
        #[allow(unreachable_patterns)]
        _ => unreachable!("only the languages of this build are chosen"),
    }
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
        #[allow(unused_mut)]
        let mut turn = self.rules(text, memory);
        #[cfg(feature = "online")]
        if let (Some(mut online), Some(lang)) = (memory.online.take(), memory.lang) {
            let name = memory.name(lang);
            let code = LANGUAGES.iter().find(|l| l.lang == lang).map_or("en", |l| l.code);
            let safety = turn.module == Some("safety");
            let offline =
                online::Offline { lang: code, unsure: unsure(lang, &turn), reply: &turn.reply, safety, name: name.as_deref() };
            if let Some(found) = online.answer(text, &offline) {
                turn = Turn { reply: found.text, module: Some(found.module), lines: true };
            }
            memory.online = Some(online);
        }
        turn
    }

    /// What the rules make of a line.
    fn rules(&self, text: &str, memory: &mut Memory) -> Turn {
        // A line that could be in any language, such as a sum, stays with the one being spoken.
        let spoken = || detect(text, memory.lang).or(memory.lang).unwrap_or(LANGUAGES[0].lang);
        let lang = self.lang.unwrap_or_else(spoken);
        let switched = memory.lang.replace(lang).is_some_and(|before| before != lang);
        let asked = memory.topic.filter(|_| switched).and_then(|topic| topic.question(lang));
        memory.topic = Topic::after(text, memory.topic);
        let known = memory.name_from_others(lang);
        #[cfg(feature = "en")]
        if lang == Lang::En {
            if let Some(name) = known {
                memory.english.suggest_name(&name);
            }
            let turn = self.english.get_or_init(english::Bot::load).turn(text, &mut memory.english);
            return Turn { reply: turn.reply, module: turn.module, lines: false };
        }
        // The engine also learns a name told in another language.
        let own = memory.native.entry(lang).or_default();
        own.user.name = own.user.name.take().or(known);
        if switched {
            // What was last asked in this language is no longer what the conversation is about.
            own.slot = asked;
        }
        let before = own.user.name.clone();
        let turn = native(lang)(text, own);
        if own.user.name.is_none() && before.is_some() {
            memory.forgotten = before;
        }
        Turn { reply: turn.reply, module: turn.module, lines: false }
    }
}
