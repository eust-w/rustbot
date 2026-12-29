//! Generated from `bot/compose/news_ask.py` by tools/py2rs.py.
//!
//! A line that names the news and nothing else is the ask with the words left out.
//!
//! "anything in the news", "the headlines", "news about the strike" carry no question mark, so the
//! asking gate in `bot/compose/fallback.py` dropped them and the line was met with a nod ("I'm
//! listening - say more if it helps") as though the person had told the bot something, or with the
//! nothing-much pool's "None that I know of", which claims the bot has looked and found nothing.
//!
//! What makes a line this ask is its shape, not a list of phrasings: an asking frame, then the news
//! word, then nothing but where or when it is, or one thing it is about. A line that puts anything
//! else after the word is about the person's own business and keeps its own answer - "i have news"
//! is an announcement the nod answers, "news from the hospital" is about someone they know, "no
//! news yet" is a verdict they have already reached.
//!
//! This module answers only the lines it is good at and says nothing about any other line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 57;
const K: u32 = 5805;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7549;
    pub const G_A_FRAME: u32 = 7550;
    pub const G_A_NEWS_DOING: u32 = 7551;
    pub const G_A_VERDICT: u32 = 7552;
    pub const G_THEIR_OWN: u32 = 7553;
    pub const G_A_REPORT_VERB: u32 = 7554;
    pub const G_A_YEAR: u32 = 7555;
    pub const G_reads_as_an_ask_for_the_news: u32 = 7556;
}


/// True when the line asks for the news and says nothing else about it.
pub fn reads_as_an_ask_for_the_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::strip(&{ let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })?, "strip", &[rt::k(K + 1 /*  .! */).clone()], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_FRAME), "match", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_NEWS_DOING), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_VERDICT), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_REPORT_VERB), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_YEAR), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_reads_as_an_ask_for_the_news: rt::Sig = rt::Sig { name: "reads_as_an_ask_for_the_news", params: &["clean"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_FRAME, rt::pattern(rt::k(K + 2), &V::Int(0))?);
    rt::gset(n::G_A_NEWS_DOING, rt::pattern(rt::k(K + 3), &V::Int(0))?);
    rt::gset(n::G_A_VERDICT, rt::pattern(rt::k(K + 4), &V::Int(0))?);
    rt::gset(n::G_THEIR_OWN, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G_A_REPORT_VERB, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_A_YEAR, rt::pattern(rt::k(K + 7 /* \\b(?:19|20)\\d\\d\\b */), &V::Int(0))?);
    rt::gset(n::G_reads_as_an_ask_for_the_news, rt::def(&SIG_reads_as_an_ask_for_the_news, vec![], self::reads_as_an_ask_for_the_news));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
