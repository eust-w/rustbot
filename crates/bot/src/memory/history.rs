//! Generated from `bot/memory/history.py` by tools/py2rs.py.
//!
//! Questions about the conversation as a whole: what have we been on, and what came first.
//!
//! The conversation lane owns this. Two things people ask about a chat they have been having have
//! no other home on main:
//!
//! - what have we talked about ("what have we covered?", "summarise our chat")
//! - what came first ("what was the first thing I said?", "where did we start?")
//!
//! "What did I say about X?" is read from the fact by the store's own recall (the `what did i say
//! about the boiler` path), so nothing here quotes a single line back.
//!
//! The data is already there: memory["turns"], memory["topics"], written by
//! bot/modules/memory_store.py. Nothing here replies; memory_store words the answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 323;
const K: u32 = 58558;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26283;
    pub const G_topics: u32 = 26284;
    pub const G_TALKED_ABOUT: u32 = 26285;
    pub const G_FIRST_THING: u32 = 26286;
    pub const G_FIRST_SAID_BY_BOT: u32 = 26287;
    pub const G_RECALL_ABOUT: u32 = 26288;
    pub const G_SAID_ABOUT_HEAD: u32 = 26289;
    pub const G_CHAT_QUESTION: u32 = 26290;
    pub const G_REMIND_ME_RECAP: u32 = 26291;
    pub const G_WHERE_WE_WERE: u32 = 26292;
    pub const G_STORE_SUMMARY: u32 = 26293;
    pub const G_RECALL_SHAPE: u32 = 26294;
    pub const G__flat: u32 = 26295;
    pub const G_the_thing_named: u32 = 26296;
    pub const G_MY_SAID_ABOUT_HEAD: u32 = 26297;
    pub const G_the_thing_they_named: u32 = 26298;
    pub const G_asked: u32 = 26299;
    pub const G_NOTHING_SAID: u32 = 26300;
    pub const G_GREETING_WITH_AN_ADDRESS: u32 = 26301;
    pub const G__nothing_said: u32 = 26302;
    pub const G_about_the_chat: u32 = 26303;
    pub const G_not_a_subject: u32 = 26304;
    pub const G_CLAIMS_A_PAST: u32 = 26305;
    pub const G_GREETS_A_RETURN: u32 = 26306;
    pub const G_ANSWERS_AN_EARLIER_TURN: u32 = 26307;
    pub const G_NO_CONTENT_WORDS: u32 = 26308;
    pub const G_brings_nothing_of_its_own: u32 = 26309;
    pub const G_an_earlier_turn: u32 = 26310;
    pub const G_a_past_that_is_not_there: u32 = 26311;
    pub const G_first_bot_line: u32 = 26312;
    pub const G__earlier_turns: u32 = 26313;
    pub const G_A_THEY_ASKED: u32 = 26314;
    pub const G__a_line_they_asked: u32 = 26315;
    pub const G__the_forms: u32 = 26316;
    pub const G_the_earlier_turn: u32 = 26317;
    pub const G_first_line: u32 = 26318;
    pub const G_topic_lines: u32 = 26319;
    pub const G_LOOK_BACK: u32 = 26320;
    pub const G_THEIR_NEWS: u32 = 26321;
    pub const G_A_QUESTION: u32 = 26322;
    pub const G_A_WANT: u32 = 26323;
    pub const G_A_BARE_YES: u32 = 26324;
    pub const G_turns_before: u32 = 26325;
    pub const G_the_turn_before: u32 = 26326;
    pub const G_nothing_said_before: u32 = 26327;
    pub const G_the_lines_before: u32 = 26328;
    pub const G_the_line_before: u32 = 26329;
    pub const G_is_their_news: u32 = 26330;
    pub const G_the_news_turn_before: u32 = 26331;
    pub const G_the_earlier_line: u32 = 26332;
    pub const G_the_earlier_lines_that: u32 = 26333;
    pub const G_only_with_an_earlier_turn: u32 = 26334;
    pub const G_the_last_answer: u32 = 26335;
    pub const G__a_note_not_an_answer: u32 = 26336;
    pub const G__a_hedge: u32 = 26337;
    pub const G_the_answer_on_screen: u32 = 26338;
    pub const G_the_turn_the_answer_came_from: u32 = 26339;
    pub const G_the_answer_is_a_card: u32 = 26340;
}


/// "What have we talked about?" as plain words, punctuation stripped from the ends.
pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&v_text))?, "replace", &[rt::k(K + 1 /* ’ */).clone(), rt::k(K + 2 /* ' */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 3 /*  ?.!, */).clone()], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing a "what did you say about X" names, or "" when there is no such thing.
pub fn the_thing_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    v_low = rt::method(&self::_flat(&[v_text.clone()])?, "strip", &[rt::k(K + 3 /*  ?.!, */).clone()], &[])?;
    v_match = rt::method(&rt::g(n::G_SAID_ABOUT_HEAD), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 4 /*  */).clone());
    }
    v_thing = rt::method(&rt::method(&v_match, "group", &[rt::k(K + 5 /* thing */).clone()], &[])?, "strip", &[rt::k(K + 3 /*  ?.!, */).clone()], &[])?;
    if (!rt::truthy(&v_thing) || rt::contains(rt::k(K + 6), &v_thing)?) {
        return Ok(rt::k(K + 4 /*  */).clone());
    }
    return Ok(v_thing.clone());
}
static SIG_the_thing_named: rt::Sig = rt::Sig { name: "the_thing_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing a "what did i say about X" names, or "" when there is no such thing.
///
/// The mirror of `the_thing_named`, which reads the bot's side. Kept apart from it because the
/// two are answered from different turns: what they said about the tablets is their own line,
/// and what the bot said about the tablets is its answer, and reading one as the other handed
/// back the bot's advice where the person's line was asked for.
pub fn the_thing_they_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    v_low = rt::method(&self::_flat(&[v_text.clone()])?, "strip", &[rt::k(K + 3 /*  ?.!, */).clone()], &[])?;
    v_match = rt::method(&rt::g(n::G_MY_SAID_ABOUT_HEAD), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 4 /*  */).clone());
    }
    v_thing = rt::method(&rt::method(&v_match, "group", &[rt::k(K + 5 /* thing */).clone()], &[])?, "strip", &[rt::k(K + 3 /*  ?.!, */).clone()], &[])?;
    v_thing = rt::b(B::re_sub, &[rt::k(K + 7 /* \\s+ */).clone(), rt::k(K + 0 /*   */).clone(), v_thing.clone()], &[])?;
    if (!rt::truthy(&v_thing) || rt::contains(rt::k(K + 6), &v_thing)?) {
        return Ok(rt::k(K + 4 /*  */).clone());
    }
    return Ok(v_thing.clone());
}
static SIG_the_thing_they_named: rt::Sig = rt::Sig { name: "the_thing_they_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Which conversation question this is: 'topics', 'first' or None.
///
/// `memory` is not needed for the answers here; it is passed so a caller can ask about the
/// line in the store's own kept state without a second signature.
pub fn asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    v_low = self::_flat(&[v_text.clone()])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_WHERE_WE_WERE), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STORE_SUMMARY), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_REMIND_ME_RECAP), "search", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_RECALL_ABOUT), "search", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::the_thing_named(&[v_low.clone()])?) {
        return Ok(rt::k(K + 8 /* said_about */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FIRST_SAID_BY_BOT), "search", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 9 /* first_bot */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FIRST_THING), "search", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 10 /* first */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TALKED_ABOUT), "search", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 11 /* topics */).clone());
    }
    return Ok(V::None);
}
static SIG_asked: rt::Sig = rt::Sig { name: "asked", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A greeting, a thank you or a request to be entertained: not a subject.
pub fn _nothing_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = self::_flat(&[v_text.clone()])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_NOTHING_SAID), "fullmatch", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GREETING_WITH_AN_ADDRESS), "fullmatch", &[v_low.clone()], &[])?))));
}
static SIG__nothing_said: rt::Sig = rt::Sig { name: "_nothing_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for anything that asks about the conversation itself, answered or not.
///
/// A line like "what else have we talked about" that nothing answers is still a question about
/// the chat, so it must not come back later quoted as a subject we have been on.
pub fn about_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = self::_flat(&[v_text.clone()])?;
    return Ok(V::Bool((rt::truthy(&self::asked(&[v_low.clone(), V::None])?) || rt::truthy(&rt::method(&rt::g(n::G_RECALL_ABOUT), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CHAT_QUESTION), "search", &[v_low.clone()], &[])?))));
}
static SIG_about_the_chat: rt::Sig = rt::Sig { name: "about_the_chat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Nothing we can say we have been on: a chat question, an ask about what they told you,
/// a greeting, or a joke request.
pub fn not_a_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok({ let o2 = self::about_the_chat(&[v_text.clone()])?; if rt::truthy(&o2) { o2 } else { { let o1 = self::_nothing_said(&[v_text.clone()])?; if rt::truthy(&o1) { o1 } else { V::Bool(rt::truthy(&rt::method(&rt::g(n::G_RECALL_SHAPE), "search", &[self::_flat(&[v_text.clone()])?], &[])?)) } } } });
}
static SIG_not_a_subject: rt::Sig = rt::Sig { name: "not_a_subject", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line has no subject of its own, only a point back at the conversation.
pub fn brings_nothing_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 12 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r4 = true;
    'g4: for x5 in rt::iter(&v_words)? {
    let v_word = x5;
    if !rt::contains(&rt::g(n::G_NO_CONTENT_WORDS), &v_word)? { r4 = false; break 'g4; }
    }
r4 }));
}
static SIG_brings_nothing_of_its_own: rt::Sig = rt::Sig { name: "brings_nothing_of_its_own", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the conversation has a turn before this one.
///
/// The runtime appends a turn after the modules answer it, so an empty history is the opening
/// line. One reading of that, so every reply that leans on the chat asks the same question of the
/// same place. `text` is the line being answered: a turn carrying those words is this line and
/// not an earlier one, which matters to a reader that cannot rely on the store having recorded
/// the line yet.
pub fn an_earlier_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::_earlier_turns(&[v_memory.clone(), v_text.clone()])?)));
}
static SIG_an_earlier_turn: rt::Sig = rt::Sig { name: "an_earlier_turn", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// True when a reply leans on a conversation that has not happened yet.
///
/// One question, asked by every reply that speaks about the chat: is there an earlier turn? The
/// replies that say there is come in two kinds - the ones that point back at it ("welcome back",
/// "where were we", "you mentioned", "as I said") and the ones that answer it ("good to hear",
/// "nice one, how did the rest of it go", "thanks for telling me"), and the second kind is only
/// wrong when `said` - the person's line - brings nothing of its own. A caller that does not have
/// the line to hand (`said` left out) gets the pointing-back list only, which needs no gate.
pub fn a_past_that_is_not_there(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_low = V::Undef;
    if rt::truthy(&self::an_earlier_turn(&[v_memory.clone(), rt::default(n::G_an_earlier_turn, 1)])?) {
        return Ok(V::Bool(false));
    }
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o6 = v_reply.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 4 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CLAIMS_A_PAST), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GREETS_A_RETURN), "match", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::is_none(&v_said) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::brings_nothing_of_its_own(&[v_said.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::g(n::G_ANSWERS_AN_EARLIER_TURN))? {
    let v_frame = x8;
    if rt::contains(&v_low, &v_frame)? { r7 = true; break 'g7; }
    }
r7 }));
}
static SIG_a_past_that_is_not_there: rt::Sig = rt::Sig { name: "a_past_that_is_not_there", params: &["reply", "memory", "said"], positional: 3, vararg: false, kwarg: false };

/// The first thing the bot said in this conversation, or ''.
pub fn first_bot_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 13 /* turns */))?;
    if rt::isa(&v_turns, &[B::list]) {
        'l10: for x9 in rt::iter(&v_turns)? {
            v_turn = x9;
            if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&rt::method(&v_turn, "get", &[rt::k(K + 14 /* bot */).clone(), rt::k(K + 4 /*  */).clone()], &[])?))?)) {
                return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&rt::index(&v_turn, rt::k(K + 14 /* bot */))?))?], &[])?);
            }
        }
    }
    return Ok(rt::k(K + 4 /*  */).clone());
}
static SIG_first_bot_line: rt::Sig = rt::Sig { name: "first_bot_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Every turn of theirs before this line, oldest first.
///
/// The store writes the line being answered into memory["turns"] as it observes it, so the
/// newest turn is this line itself and is not an earlier one. Comparing the words rather than
/// dropping the last turn keeps this right for a reader called with a line the store has not
/// seen yet.
pub fn _earlier_turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_out = V::Undef;
    let mut v_row = V::Undef;
    let mut v_line = V::Undef;
    v_mine = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?)?;
    v_out = V::list(vec![]);
    'l14: for x12 in rt::iter(&{ let o13 = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 13 /* turns */))? } else { V::None }; if rt::truthy(&o13) { o13 } else { V::list(vec![]) } })? {
        v_row = x12;
        if !rt::isa(&v_row, &[B::dict]) {
            continue 'l14;
        }
        v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o15 = rt::get(&v_row, rt::k(K + 15 /* user */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?;
        if (rt::truthy(&v_line) && !rt::eq(&rt::lower(&v_line)?, &v_mine)) {
            let _ = rt::method(&v_out, "append", &[v_row.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__earlier_turns: rt::Sig = rt::Sig { name: "_earlier_turns", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the turn is a question of theirs, not something they told the chat.
pub fn _a_line_they_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_THEY_ASKED), "search", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o16 = rt::get(&{ let o18 = v_row.clone(); if rt::truthy(&o18) { o18 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* user */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?], &[])?)));
}
static SIG__a_line_they_asked: rt::Sig = rt::Sig { name: "_a_line_they_asked", params: &["row"], positional: 1, vararg: false, kwarg: false };

/// The words and the verb forms of each - "walking" asks about a line that says "walk".
///
/// `topics.content` takes the ending off what it keeps, so the ask and the line can miss each
/// other ("walking" against "walk"), and the ask then fell back to the newest line and handed
/// back something said about another thing.
pub fn _the_forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    v_out = rt::b(B::set, &[], &[])?;
    'l21: for x19 in rt::iter(&{ let o20 = v_words.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 16).clone() } })? {
        v_word = x19;
        let z22 = crate::memory::topics::forms(&[v_word.clone()])?;
        rt::ior(&mut v_out, &z22)?;
    }
    return Ok(v_out.clone());
}
static SIG__the_forms: rt::Sig = rt::Sig { name: "_the_forms", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The turn of theirs this line is about, or None when the chat holds no earlier one.
///
/// The one check for "is there an earlier turn?", and for which one. An ask that names a thing
/// ("what did i say about lisbon") is about the turn that names it, not about the newest line:
/// a chat that says "im saving 3000 for a trip to lisbon" and then "the flights are about 120
/// each" answers the lisbon ask from the first line, where reading the newest line handed back
/// a figure given for something else. When the line names nothing, or names something no turn
/// has, the newest turn is the honest one.
pub fn the_earlier_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_about = a[2].clone();
    let mut v_earlier = V::Undef;
    let mut v_told = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_scored = V::Undef;
    let mut v_best = V::Undef;
    v_earlier = self::_earlier_turns(&[v_memory.clone(), v_text.clone()])?;
    if !rt::truthy(&v_earlier) {
        return Ok(V::None);
    }
    v_told = V::list({ let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&v_earlier)? {
    let v_row = x24;
    if !!rt::truthy(&self::_a_line_they_asked(&[v_row.clone()])?) { continue; }
    l23.push(v_row.clone());
    }
l23 });
    if rt::truthy(&v_told) {
        v_earlier = v_told.clone();
    }
    v_thing = { let o26 = v_about.clone(); if rt::truthy(&o26) { o26 } else { { let o25 = self::the_thing_they_named(&[v_text.clone()])?; if rt::truthy(&o25) { o25 } else { self::the_thing_named(&[v_text.clone()])? } } } };
    v_wanted = if rt::truthy(&v_thing) { self::_the_forms(&[crate::memory::topics::content(&[v_thing.clone()])?])? } else { rt::b(B::set, &[], &[])? };
    if !rt::truthy(&v_wanted) {
        return Ok(rt::index(&v_earlier, &V::Int(-1))?);
    }
    v_scored = V::list({ let mut l27: Vec<V> = Vec::new();
    for x28 in rt::iter(&v_earlier)? {
    let v_row = x28;
    l27.push(V::tuple(vec![V::int(rt::len(&rt::bit_and(&v_wanted, &self::_the_forms(&[crate::memory::topics::content(&[{ let o29 = rt::get(&v_row, rt::k(K + 15 /* user */))?; if rt::truthy(&o29) { o29 } else { rt::k(K + 4 /*  */).clone() } }])?])?)?)?), v_row.clone()]));
    }
l27 });
    v_best = rt::b(B::max, &[rt::generator({ let mut l30: Vec<V> = Vec::new();
    for x31 in rt::iter(&v_scored)? {
    let u32 = rt::unpack(&x31, 2)?;
    let v_hit = u32[0].clone();
    let v__row = u32[1].clone();
    l30.push(v_hit.clone());
    }
l30 })], &[])?;
    if !rt::truthy(&v_best) {
        return Ok(rt::index(&v_earlier, &V::Int(-1))?);
    }
    return Ok(rt::index(&V::list({ let mut l33: Vec<V> = Vec::new();
    for x34 in rt::iter(&v_scored)? {
    let u35 = rt::unpack(&x34, 2)?;
    let v_hit = u35[0].clone();
    let v_row = u35[1].clone();
    if !rt::eq(&v_hit, &v_best) { continue; }
    l33.push(v_row.clone());
    }
l33 }), &V::Int(-1))?);
}
static SIG_the_earlier_turn: rt::Sig = rt::Sig { name: "the_earlier_turn", params: &["memory", "text", "about"], positional: 3, vararg: false, kwarg: false };

/// The first thing the user said in this conversation, or ''.
pub fn first_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 13 /* turns */))?;
    if rt::isa(&v_turns, &[B::list]) {
        'l37: for x36 in rt::iter(&v_turns)? {
            v_turn = x36;
            if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&rt::method(&v_turn, "get", &[rt::k(K + 15 /* user */).clone(), rt::k(K + 4 /*  */).clone()], &[])?))?)) {
                return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&rt::index(&v_turn, rt::k(K + 15 /* user */))?))?], &[])?);
            }
        }
    }
    return Ok(rt::k(K + 4 /*  */).clone());
}
static SIG_first_line: rt::Sig = rt::Sig { name: "first_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The subjects the conversation has been on, oldest first, as the user put them.
pub fn topic_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_limit = a[1].clone();
    let mut v_seen = V::Undef;
    let mut v_out = V::Undef;
    let mut v_records = V::Undef;
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_turn = V::Undef;
    let p38_0 = rt::b(B::set, &[], &[])?;
    let p38_1 = V::list(vec![]);
    v_seen = p38_0;
    v_out = p38_1;
    v_records = rt::get(&v_memory, rt::k(K + 11 /* topics */))?;
    'l40: for x39 in rt::iter(&if rt::isa(&v_records, &[B::list]) { v_records.clone() } else { V::list(vec![]) })? {
        v_record = x39;
        if !rt::isa(&v_record, &[B::dict]) {
            continue 'l40;
        }
        v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&rt::method(&v_record, "get", &[rt::k(K + 17 /* text */).clone(), rt::k(K + 4 /*  */).clone()], &[])?))?], &[])?;
        if (!rt::truthy(&v_text) || rt::contains(&v_seen, &rt::lower(&v_text)?)? || rt::truthy(&self::not_a_subject(&[v_text.clone()])?)) {
            continue 'l40;
        }
        let _ = rt::method(&v_seen, "add", &[rt::lower(&v_text)?], &[])?;
        let _ = rt::method(&v_out, "append", &[v_text.clone()], &[])?;
    }
    v_turns = rt::get(&v_memory, rt::k(K + 13 /* turns */))?;
    v_last = rt::k(K + 4 /*  */).clone();
    'l42: for x41 in rt::iter(&rt::b(B::reversed, &[if rt::isa(&v_turns, &[B::list]) { v_turns.clone() } else { V::list(vec![]) }], &[])?)? {
        v_turn = x41;
        if (!rt::isa(&v_turn, &[B::dict]) || !rt::truthy(&rt::strip(&rt::str(&rt::method(&v_turn, "get", &[rt::k(K + 15 /* user */).clone(), rt::k(K + 4 /*  */).clone()], &[])?))?)) {
            continue 'l42;
        }
        if rt::eq_str(&rt::get(&v_turn, rt::k(K + 19 /* module */))?, "memory_store") {
            continue 'l42;
        }
        v_last = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&rt::index(&v_turn, rt::k(K + 15 /* user */))?))?], &[])?;
        break 'l42;
    }
    if (rt::truthy(&v_last) && !rt::contains(&v_seen, &rt::lower(&v_last)?)? && !rt::truthy(&self::not_a_subject(&[v_last.clone()])?)) {
        let _ = rt::method(&v_out, "append", &[v_last.clone()], &[])?;
    }
    return Ok(rt::slice(&v_out, &rt::neg(&v_limit)?, &V::None, &V::None)?);
}
static SIG_topic_lines: rt::Sig = rt::Sig { name: "topic_lines", params: &["memory", "limit"], positional: 2, vararg: false, kwarg: false };

/// Every turn the chat has had before this one, oldest first. Never raises.
pub fn turns_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 13 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list({ let mut l43: Vec<V> = Vec::new();
    for x44 in rt::iter(&v_turns)? {
    let v_turn = x44;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l43.push(v_turn.clone());
    }
l43 }));
}
static SIG_turns_before: rt::Sig = rt::Sig { name: "turns_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The newest turn before this one, as a dict, or None when the chat has none.
///
/// `an_earlier_turn` above is the yes-or-no that most readers want; this is the same question
/// answered with the turn itself, for a reader that wants to read it.
pub fn the_turn_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = self::turns_before(&[v_memory.clone()])?;
    return Ok(if rt::truthy(&v_turns) { rt::index(&v_turns, &V::Int(-1))? } else { V::None });
}
static SIG_the_turn_before: rt::Sig = rt::Sig { name: "the_turn_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether this line is the first thing they have said.
///
/// Read from `turns_before` rather than from `an_earlier_turn`: a `turns` list of things that are
/// not turns holds nothing a reader can lean on, so it is as good as no earlier turn at all.
pub fn nothing_said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::turns_before(&[v_memory.clone()])?)));
}
static SIG_nothing_said_before: rt::Sig = rt::Sig { name: "nothing_said_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What they said in the last `look_back` turns, oldest first, empties dropped.
pub fn the_lines_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_look_back = a[1].clone();
    let mut v_said = V::Undef;
    v_said = V::list({ let mut l45: Vec<V> = Vec::new();
    for x46 in rt::iter(&rt::slice(&self::turns_before(&[v_memory.clone()])?, &rt::neg(&v_look_back)?, &V::None, &V::None)?)? {
    let v_turn = x46;
    l45.push(rt::strip(&rt::str(&{ let o47 = rt::get(&v_turn, rt::k(K + 15 /* user */))?; if rt::truthy(&o47) { o47 } else { rt::k(K + 4 /*  */).clone() } }))?);
    }
l45 });
    return Ok(V::list({ let mut l48: Vec<V> = Vec::new();
    for x49 in rt::iter(&v_said)? {
    let v_line = x49;
    if !rt::truthy(&v_line) { continue; }
    l48.push(v_line.clone());
    }
l48 }));
}
static SIG_the_lines_before: rt::Sig = rt::Sig { name: "the_lines_before", params: &["memory", "look_back"], positional: 2, vararg: false, kwarg: false };

/// What they said in the newest earlier turn, or ''.
pub fn the_line_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_look_back = a[1].clone();
    let mut v_lines = V::Undef;
    v_lines = self::the_lines_before(&[v_memory.clone(), v_look_back.clone()])?;
    return Ok(if rt::truthy(&v_lines) { rt::index(&v_lines, &V::Int(-1))? } else { rt::k(K + 4 /*  */).clone() });
}
static SIG_the_line_before: rt::Sig = rt::Sig { name: "the_line_before", params: &["memory", "look_back"], positional: 2, vararg: false, kwarg: false };

/// Whether a line is news of theirs, rather than a question, a want or a bare "yes".
///
/// A reader that asks back a detail the person left out needs a line that could have left one
/// out: "i got the job" has, "how much" has not, and "i want to go to rome" has a price tag
/// rather than a detail.
pub fn is_their_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o50 = v_line.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_said)?)?), &v_words)? {
        return Ok(V::Bool(false));
    }
    v_low = rt::lower(&v_said)?;
    if (rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 20 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION), "match", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_BARE_YES), "match", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_WANT), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_THEIR_NEWS), "search", &[v_low.clone()], &[])?)));
}
static SIG_is_their_news: rt::Sig = rt::Sig { name: "is_their_news", params: &["line", "words"], positional: 2, vararg: false, kwarg: false };

/// What they said in the newest earlier turn that was their news, or ''.
///
/// "is it worth getting a flu jab" / "how much does it cost" has no news in it to leave a detail
/// out of, and neither has the bare "yes" after a plan, so both answer '' and the reader that
/// asked declines instead of asking the person their own question back.
pub fn the_news_turn_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_line = V::Undef;
    'l52: for x51 in rt::iter(&rt::b(B::reversed, &[self::the_lines_before(&[v_memory.clone(), rt::default(n::G_the_lines_before, 1)])?], &[])?)? {
        v_line = x51;
        if rt::truthy(&self::is_their_news(&[v_line.clone(), v_words.clone()])?) {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::k(K + 4 /*  */).clone());
}
static SIG_the_news_turn_before: rt::Sig = rt::Sig { name: "the_news_turn_before", params: &["memory", "words"], positional: 2, vararg: false, kwarg: false };

/// The newest earlier line of theirs that matches `pattern`, or ''.
///
/// The pattern may be compiled or a string. This is how a follow-up finds its antecedent: "what
/// are their names" looks back for the line that named more than one person, and finds it however
/// the person happened to word it.
pub fn the_earlier_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_pattern = a[1].clone();
    let mut v_look_back = a[2].clone();
    let mut v_line = V::Undef;
    if rt::isa(&v_pattern, &[B::str]) {
        v_pattern = rt::b(B::re_compile, &[v_pattern.clone(), V::Int(2)], &[])?;
    }
    'l54: for x53 in rt::iter(&rt::b(B::reversed, &[self::the_lines_before(&[v_memory.clone(), v_look_back.clone()])?], &[])?)? {
        v_line = x53;
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_line.clone()], &[])?) {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::k(K + 4 /*  */).clone());
}
static SIG_the_earlier_line: rt::Sig = rt::Sig { name: "the_earlier_line", params: &["memory", "pattern", "look_back"], positional: 3, vararg: false, kwarg: false };

/// Every earlier line of theirs that matches, newest last.
pub fn the_earlier_lines_that(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_pattern = a[1].clone();
    let mut v_look_back = a[2].clone();
    if rt::isa(&v_pattern, &[B::str]) {
        v_pattern = rt::b(B::re_compile, &[v_pattern.clone(), V::Int(2)], &[])?;
    }
    return Ok(V::list({ let mut l55: Vec<V> = Vec::new();
    for x56 in rt::iter(&self::the_lines_before(&[v_memory.clone(), v_look_back.clone()])?)? {
    let v_line = x56;
    if !rt::truthy(&rt::method(&v_pattern, "search", &[v_line.clone()], &[])?) { continue; }
    l55.push(v_line.clone());
    }
l55 }));
}
static SIG_the_earlier_lines_that: rt::Sig = rt::Sig { name: "the_earlier_lines_that", params: &["memory", "pattern", "look_back"], positional: 3, vararg: false, kwarg: false };

/// Wrap a store reader so it answers only when the chat has a turn before this one.
///
/// A reader that hands back what was said cannot be right on the first line of a chat, whatever
/// its patterns say; used as a decorator it saves each one from its own copy of the check.
pub fn only_with_an_earlier_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reader = a[0].clone();
    let mut v_guarded = V::Undef;
    v_guarded = { static SIG: rt::Sig = rt::Sig { name: "guarded", params: &["memory"], positional: 1, vararg: true, kwarg: true }; let defaults = vec![]; let v_reader = v_reader.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_args = a[1].clone();
    let mut v_kwargs = a[2].clone();
    if rt::truthy(&self::nothing_said_before(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(rt::call(&v_reader.clone(), &{ let mut i57: Vec<V> = Vec::new();
i57.push(v_memory.clone());
i57.extend(rt::collect(&v_args)?); i57 }, &{ let mut w58: Vec<(&'static str, V)> = Vec::new(); w58.extend(rt::keywords(&v_kwargs)?); w58 })?);
}) };
    let w59 = rt::b(B::getattr_, &[v_reader.clone(), rt::k(K + 21 /* __name__ */).clone(), rt::k(K + 22 /* guarded */).clone()], &[])?;
    rt::setattr(&v_guarded, "__name__", w59)?;
    return Ok(v_guarded.clone());
}
static SIG_only_with_an_earlier_turn: rt::Sig = rt::Sig { name: "only_with_an_earlier_turn", params: &["reader"], positional: 1, vararg: false, kwarg: false };

/// The bot's last line as it was written, or "" when there is no earlier turn.
///
/// This is the raw line, notes and hedges included: what the person can see. A caller that wants
/// the answer rather than the last line asks `the_answer_on_screen`, which steps back over the
/// turns that are not answers.
pub fn the_last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    v_said = V::list({ let mut l60: Vec<V> = Vec::new();
    for x61 in rt::iter(&self::turns_before(&[v_memory.clone()])?)? {
    let v_one = x61;
    if !rt::truthy(&rt::strip(&rt::str(&{ let o62 = rt::get(&v_one, rt::k(K + 14 /* bot */))?; if rt::truthy(&o62) { o62 } else { rt::k(K + 4 /*  */).clone() } }))?) { continue; }
    l60.push(rt::get(&v_one, rt::k(K + 14 /* bot */))?);
    }
l60 });
    return Ok(if rt::truthy(&v_said) { rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&rt::index(&v_said, &V::Int(-1))?))?], &[])? } else { rt::k(K + 4 /*  */).clone() });
}
static SIG_the_last_answer: rt::Sig = rt::Sig { name: "the_last_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _a_note_not_an_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    let _ = rt::import_from(crate::compose::ID, "verdict")?;
    return Ok({ let o63 = crate::compose::verdict::takes_a_fact_back(&[v_said.clone()])?; if rt::truthy(&o63) { o63 } else { crate::compose::fallback::is_said_it_already(&[v_said.clone()])? } });
}
static SIG__a_note_not_an_answer: rt::Sig = rt::Sig { name: "_a_note_not_an_answer", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn _a_hedge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_flat = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    v_flat = rt::lower(&v_said)?;
    return Ok({ let o66 = crate::compose::fallback::_is_a_hedge(&[v_said.clone()])?; if rt::truthy(&o66) { o66 } else { V::Bool({ let mut r64 = false;
    'g64: for x65 in rt::iter(&rt::g(crate::compose::fallback::n::G_PUNT))? {
    let v_punt = x65;
    if rt::contains(&v_flat, &v_punt)? { r64 = true; break 'g64; }
    }
r64 }) } });
}
static SIG__a_hedge: rt::Sig = rt::Sig { name: "_a_hedge", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The knowledge answer the person is looking at, or "" when the last turns hold none.
///
/// This is the answer a follow-up is read from, so it steps back past the composer's notes and
/// past a hedge - neither is an answer - and it stops at the first real answer only when that
/// answer came from the knowledge base or a safety card. A turn of the store's own, or of small
/// talk, is not an answer to come back with, and "" is what the caller needs to pass.
pub fn the_answer_on_screen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_within = a[1].clone();
    let mut v_modules = a[2].clone();
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_seen = V::Int(0);
    'l68: for x67 in rt::iter(&rt::b(B::reversed, &[self::turns_before(&[v_memory.clone()])?], &[])?)? {
        v_turn = x67;
        v_said = rt::strip(&rt::str(&{ let o69 = rt::get(&v_turn, rt::k(K + 14 /* bot */))?; if rt::truthy(&o69) { o69 } else { rt::k(K + 4 /*  */).clone() } }))?;
        if !rt::truthy(&v_said) {
            continue 'l68;
        }
        let z70 = V::Int(1);
        rt::iadd(&mut v_seen, &z70)?;
        if rt::gt(&v_seen, &v_within)? {
            break 'l68;
        }
        if rt::truthy(&self::_a_note_not_an_answer(&[v_said.clone()])?) {
            continue 'l68;
        }
        if !rt::contains(&v_modules, &rt::str(&{ let o71 = rt::get(&v_turn, rt::k(K + 19 /* module */))?; if rt::truthy(&o71) { o71 } else { rt::k(K + 4 /*  */).clone() } }))? {
            return Ok(rt::k(K + 4 /*  */).clone());
        }
        if rt::truthy(&self::_a_hedge(&[v_said.clone()])?) {
            return Ok(rt::k(K + 4 /*  */).clone());
        }
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_said)?], &[])?);
    }
    return Ok(rt::k(K + 4 /*  */).clone());
}
static SIG_the_answer_on_screen: rt::Sig = rt::Sig { name: "the_answer_on_screen", params: &["memory", "within", "modules"], positional: 3, vararg: false, kwarg: false };

/// The turn dict `the_answer_on_screen` read, or None - for callers that need the module.
pub fn the_turn_the_answer_came_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_within = a[1].clone();
    let mut v_answer = V::Undef;
    let mut v_turn = V::Undef;
    v_answer = self::the_answer_on_screen(&[v_memory.clone(), v_within.clone(), rt::default(n::G_the_answer_on_screen, 2)])?;
    if !rt::truthy(&v_answer) {
        return Ok(V::None);
    }
    'l73: for x72 in rt::iter(&rt::b(B::reversed, &[self::turns_before(&[v_memory.clone()])?], &[])?)? {
        v_turn = x72;
        if rt::eq(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o74 = rt::get(&v_turn, rt::k(K + 14 /* bot */))?; if rt::truthy(&o74) { o74 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?, &v_answer) {
            return Ok(v_turn.clone());
        }
    }
    return Ok(V::None);
}
static SIG_the_turn_the_answer_came_from: rt::Sig = rt::Sig { name: "the_turn_the_answer_came_from", params: &["memory", "within"], positional: 2, vararg: false, kwarg: false };

/// Whether the answer on the screen is a safety card rather than a knowledge entry.
pub fn the_answer_is_a_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_within = a[1].clone();
    let mut v_turn = V::Undef;
    v_turn = self::the_turn_the_answer_came_from(&[v_memory.clone(), v_within.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_turn) && rt::eq_str(&rt::str(&{ let o76 = rt::get(&v_turn, rt::k(K + 19 /* module */))?; if rt::truthy(&o76) { o76 } else { rt::k(K + 4 /*  */).clone() } }), "safety"))));
}
static SIG_the_answer_is_a_card: rt::Sig = rt::Sig { name: "the_answer_is_a_card", params: &["memory", "within"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_TALKED_ABOUT, rt::pattern(rt::k(K + 24), &V::Int(0))?);
    rt::gset(n::G_FIRST_THING, rt::pattern(rt::k(K + 25), &V::Int(0))?);
    rt::gset(n::G_FIRST_SAID_BY_BOT, rt::pattern(rt::k(K + 26), &V::Int(0))?);
    rt::gset(n::G_RECALL_ABOUT, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G_SAID_ABOUT_HEAD, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G_CHAT_QUESTION, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G_REMIND_ME_RECAP, rt::pattern(rt::k(K + 30), &V::Int(0))?);
    rt::gset(n::G_WHERE_WE_WERE, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_STORE_SUMMARY, rt::pattern(rt::k(K + 32), &V::Int(0))?);
    rt::gset(n::G_RECALL_SHAPE, rt::pattern(rt::k(K + 33), &V::Int(0))?);
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G_the_thing_named, rt::def(&SIG_the_thing_named, vec![], self::the_thing_named));
    rt::gset(n::G_MY_SAID_ABOUT_HEAD, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G_the_thing_they_named, rt::def(&SIG_the_thing_they_named, vec![], self::the_thing_they_named));
    rt::gset(n::G_asked, rt::def(&SIG_asked, vec![V::Undef, V::None], self::asked));
    rt::gset(n::G_NOTHING_SAID, rt::pattern(rt::k(K + 35), &V::Int(0))?);
    rt::gset(n::G_GREETING_WITH_AN_ADDRESS, rt::pattern(rt::k(K + 36), &V::Int(0))?);
    rt::gset(n::G__nothing_said, rt::def(&SIG__nothing_said, vec![], self::_nothing_said));
    rt::gset(n::G_about_the_chat, rt::def(&SIG_about_the_chat, vec![], self::about_the_chat));
    rt::gset(n::G_not_a_subject, rt::def(&SIG_not_a_subject, vec![], self::not_a_subject));
    rt::gset(n::G_CLAIMS_A_PAST, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_GREETS_A_RETURN, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G_ANSWERS_AN_EARLIER_TURN, rt::k(K + 39).clone());
    rt::gset(n::G_NO_CONTENT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 40))?], &[])?);
    rt::gset(n::G_brings_nothing_of_its_own, rt::def(&SIG_brings_nothing_of_its_own, vec![], self::brings_nothing_of_its_own));
    rt::gset(n::G_an_earlier_turn, rt::def(&SIG_an_earlier_turn, vec![V::Undef, rt::k(K + 4 /*  */).clone()], self::an_earlier_turn));
    rt::gset(n::G_a_past_that_is_not_there, rt::def(&SIG_a_past_that_is_not_there, vec![V::Undef, V::Undef, V::None], self::a_past_that_is_not_there));
    rt::gset(n::G_first_bot_line, rt::def(&SIG_first_bot_line, vec![], self::first_bot_line));
    rt::gset(n::G__earlier_turns, rt::def(&SIG__earlier_turns, vec![V::Undef, rt::k(K + 4 /*  */).clone()], self::_earlier_turns));
    rt::gset(n::G_A_THEY_ASKED, rt::pattern(rt::k(K + 41), &V::Int(2))?);
    rt::gset(n::G__a_line_they_asked, rt::def(&SIG__a_line_they_asked, vec![], self::_a_line_they_asked));
    rt::gset(n::G__the_forms, rt::def(&SIG__the_forms, vec![], self::_the_forms));
    rt::gset(n::G_the_earlier_turn, rt::def(&SIG_the_earlier_turn, vec![V::Undef, rt::k(K + 4 /*  */).clone(), rt::k(K + 4 /*  */).clone()], self::the_earlier_turn));
    rt::gset(n::G_first_line, rt::def(&SIG_first_line, vec![], self::first_line));
    rt::gset(n::G_topic_lines, rt::def(&SIG_topic_lines, vec![V::Undef, V::Int(3)], self::topic_lines));
    rt::gset(n::G_LOOK_BACK, V::Int(8));
    rt::gset(n::G_THEIR_NEWS, rt::pattern(rt::k(K + 42 /* \\b(?:i|we|my|our|me|mine|us)\\b|\\bive\\b|\\bim\\b */), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G_A_WANT, rt::pattern(rt::k(K + 44), &V::Int(2))?);
    rt::gset(n::G_A_BARE_YES, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G_turns_before, rt::def(&SIG_turns_before, vec![], self::turns_before));
    rt::gset(n::G_the_turn_before, rt::def(&SIG_the_turn_before, vec![], self::the_turn_before));
    rt::gset(n::G_nothing_said_before, rt::def(&SIG_nothing_said_before, vec![], self::nothing_said_before));
    rt::gset(n::G_the_lines_before, rt::def(&SIG_the_lines_before, vec![V::Undef, rt::g_checked(n::G_LOOK_BACK, "LOOK_BACK")?], self::the_lines_before));
    rt::gset(n::G_the_line_before, rt::def(&SIG_the_line_before, vec![V::Undef, rt::g_checked(n::G_LOOK_BACK, "LOOK_BACK")?], self::the_line_before));
    rt::gset(n::G_is_their_news, rt::def(&SIG_is_their_news, vec![V::Undef, V::Int(3)], self::is_their_news));
    rt::gset(n::G_the_news_turn_before, rt::def(&SIG_the_news_turn_before, vec![V::Undef, V::Int(3)], self::the_news_turn_before));
    rt::gset(n::G_the_earlier_line, rt::def(&SIG_the_earlier_line, vec![V::Undef, V::Undef, rt::g_checked(n::G_LOOK_BACK, "LOOK_BACK")?], self::the_earlier_line));
    rt::gset(n::G_the_earlier_lines_that, rt::def(&SIG_the_earlier_lines_that, vec![V::Undef, V::Undef, rt::g_checked(n::G_LOOK_BACK, "LOOK_BACK")?], self::the_earlier_lines_that));
    rt::gset(n::G_only_with_an_earlier_turn, rt::def(&SIG_only_with_an_earlier_turn, vec![], self::only_with_an_earlier_turn));
    rt::gset(n::G_the_last_answer, rt::def(&SIG_the_last_answer, vec![], self::the_last_answer));
    rt::gset(n::G__a_note_not_an_answer, rt::def(&SIG__a_note_not_an_answer, vec![], self::_a_note_not_an_answer));
    rt::gset(n::G__a_hedge, rt::def(&SIG__a_hedge, vec![], self::_a_hedge));
    rt::gset(n::G_the_answer_on_screen, rt::def(&SIG_the_answer_on_screen, vec![V::Undef, V::Int(3), rt::k(K + 46).clone()], self::the_answer_on_screen));
    rt::gset(n::G_the_turn_the_answer_came_from, rt::def(&SIG_the_turn_the_answer_came_from, vec![V::Undef, V::Int(3)], self::the_turn_the_answer_came_from));
    rt::gset(n::G_the_answer_is_a_card, rt::def(&SIG_the_answer_is_a_card, vec![V::Undef, V::Int(3)], self::the_answer_is_a_card));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
