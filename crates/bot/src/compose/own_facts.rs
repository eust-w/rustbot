//! Generated from `bot/compose/own_facts.py` by tools/py2rs.py.
//!
//! A question about a fact of the person's own life, where the bot has not been told it.
//!
//! "how many brothers do i have" got the search hedge ("I don't know enough to answer that honestly.
//! A search should sort you out quickly") - which is nonsense: no search engine knows how many
//! brothers the person typing has. "whats my middle name" got the same. The store answers these fine
//! when it was told (`memory_store`: "You told me you're 34", "Your sister is called Emma"), so what
//! is left is the case where nobody ever said it, and the honest answer there is not a search engine.
//! It is STYLE.md's "Not knowing, honestly" in its plainest form: only they know, say so in a few
//! words, and ask - which is also the one move that turns the gap into the fact the store can keep.
//!
//! The question is read here, not composed from a list of facts: "how many X do i have" becomes "how
//! many X you have", "whats my X" becomes "what your X is", "when is my X" becomes "when your X is".
//! So the reply says the thing back in the person's own words and then says the true part.
//!
//! Narrow on purpose. It takes a question about themselves - "my", "i have", "am i" - whose subject
//! is a thing of their own life: family, a name, an age, a birthday, a home, work, a pet, an
//! appointment. A how-to ("how do i lose weight"), a fact about the world ("how many people live in
//! wales"), a question about the bot ("whats your name"), an ask with no subject of theirs in it, and
//! anything the store or a card already answers keep the reply they had.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 71;
const K: u32 = 6472;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8105;
    pub const G_pick: u32 = 8106;
    pub const G_STOP_WORDS: u32 = 8107;
    pub const G_OWN_WORDS: u32 = 8108;
    pub const G_HOW_MANY: u32 = 8109;
    pub const G_HOW_MANY_GOT: u32 = 8110;
    pub const G_HOW_OLD: u32 = 8111;
    pub const G_WHAT_MY: u32 = 8112;
    pub const G_WHEN_MY: u32 = 8113;
    pub const G_WHEN_AUX_MY: u32 = 8114;
    pub const G_WHERE_MY: u32 = 8115;
    pub const G_HAVEN_T_SAID: u32 = 8116;
    pub const G_AS_THE_QUESTION: u32 = 8117;
    pub const G_HOW_TO: u32 = 8118;
    pub const G_ABOUT_BOT: u32 = 8119;
    pub const G_CHAT_WORDS: u32 = 8120;
    pub const G_A_HAND_ON_THEM: u32 = 8121;
    pub const G_THE_OTHER_CHATS: u32 = 8122;
    pub const G_OTHER_THAN_THIS: u32 = 8123;
    pub const G_A_RECORD_OF_THEM: u32 = 8124;
    pub const G_SAID_IN_A_PAST_CHAT: u32 = 8125;
    pub const G_LEARNING_ASK: u32 = 8126;
    pub const G_TAUGHT_BY_THIS: u32 = 8127;
    pub const G_SAID_BEFORE: u32 = 8128;
    pub const G_NO_OTHER_CHATS: u32 = 8129;
    pub const G_NO_TRAINING: u32 = 8130;
    pub const G_THEIR_OWN_WORD: u32 = 8131;
    pub const G__names_their_chats: u32 = 8132;
    pub const G_about_earlier_chats: u32 = 8133;
    pub const G_learns_from_the_chat: u32 = 8134;
    pub const G_WHEN_I: u32 = 8135;
    pub const G_PAY_DAY: u32 = 8136;
    pub const G_ROTA_WORDS: u32 = 8137;
    pub const G_ROTA_NOUNS: u32 = 8138;
    pub const G_PAY_WORDS: u32 = 8139;
    pub const G_ON_THE_ROTA: u32 = 8140;
    pub const G_ON_THE_PAYSLIP: u32 = 8141;
    pub const G__THE_PLACE: u32 = 8142;
    pub const G__the_place: u32 = 8143;
    pub const G__has_a_shape: u32 = 8144;
    pub const G__as_clause: u32 = 8145;
    pub const G__as_question: u32 = 8146;
    pub const G_NOT_A_NOUN_PHRASE: u32 = 8147;
    pub const G__the_thing: u32 = 8148;
    pub const G__second_person: u32 = 8149;
    pub const G__capital: u32 = 8150;
    pub const G_answer_for: u32 = 8151;
    pub const G_SAID_ASK: u32 = 8152;
    pub const G_FREQUENCY_ASK: u32 = 8153;
    pub const G_PROPERTY_ASK: u32 = 8154;
    pub const G_A_RATE: u32 = 8155;
    pub const G_GENERIC_WORDS: u32 = 8156;
    pub const G_SAID_POOL: u32 = 8157;
    pub const G_NOT_A_RECORD: u32 = 8158;
    pub const G_NOT_A_RECORD_BUT: u32 = 8159;
    pub const G__their_own_lines: u32 = 8160;
    pub const G__stem: u32 = 8161;
    pub const G_said_back: u32 = 8162;
    pub const G_HOW_OFTEN_MINE: u32 = 8163;
    pub const G__stemmed: u32 = 8164;
    pub const G__the_one_rate_on_record: u32 = 8165;
}


/// True when the line speaks of the person's own chats, not of the word by itself.
pub fn _names_their_chats(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_tokens = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_clean.clone()], &[])?;
    'l2: for x1 in rt::iter(&rt::b(B::enumerate, &[v_tokens.clone()], &[])?)? {
        let w3 = x1;
        let u3 = rt::unpack(&w3, 2)?;
        v_index = u3[0].clone();
        v_word = u3[1].clone();
        if !rt::contains(&rt::g(n::G_CHAT_WORDS), &v_word)? {
            continue 'l2;
        }
        if (rt::truthy(&v_index) && rt::contains(&rt::g(n::G_THEIR_OWN_WORD), &rt::index(&v_tokens, &rt::sub(&v_index, &V::Int(1))?)?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::gt(&v_index, &V::Int(1))? && rt::contains(&rt::g(n::G_THEIR_OWN_WORD), &rt::index(&v_tokens, &rt::sub(&v_index, &V::Int(2))?)?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::gt(&v_index, &V::Int(1))? && rt::contains(&rt::g(n::G_CHAT_WORDS), &rt::index(&v_tokens, &rt::sub(&v_index, &V::Int(2))?)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_their_chats: rt::Sig = rt::Sig { name: "_names_their_chats", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A reply for a question about the chats before this one, or None.
///
/// The bot is the only thing that can answer it, so a search hedge is the one reply that is
/// certainly wrong. Narrow on purpose: the line has to name those chats ("chats", "conversation",
/// "history") with a word that puts them in the past ("before", "last", "old", "yesterday"), or
/// ask for a record of them. A line about this conversation - "what did i tell you my name was" -
/// is the store's, and one that names something to be recalled keeps its own answer.
pub fn about_earlier_chats(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    v_clean = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 4 /*  ?.!, */).clone()], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    if (!rt::truthy(&self::_names_their_chats(&[v_clean.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_SAID_IN_A_PAST_CHAT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_names_their_chats(&[v_clean.clone()])?) {
        if !(rt::truthy(&rt::method(&rt::g(n::G_THE_OTHER_CHATS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_RECORD_OF_THEM), "search", &[v_clean.clone()], &[])?)) {
            return Ok(V::None);
        }
        if !(rt::truthy(&rt::method(&rt::g(n::G_OTHER_THAN_THIS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_RECORD_OF_THEM), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HAND_ON_THEM), "search", &[v_clean.clone()], &[])?)) {
            return Ok(V::None);
        }
    }
    if (!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 5 /* \\b(?:you|your|u|show me)\\b */).clone(), v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_RECORD_OF_THEM), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_NO_OTHER_CHATS), v_memory.clone(), v_text.clone()])?);
}
static SIG_about_earlier_chats: rt::Sig = rt::Sig { name: "about_earlier_chats", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A reply for "do you learn from this chat", "will you get better", or None.
///
/// The same rule as `about_earlier_chats`: the bot is the only thing that knows the answer, so a
/// search hedge is certainly wrong. Narrow - the line has to be about the bot learning, from this
/// conversation or from the person, and a question about the person learning ("how do i learn to
/// drive", "can i learn python at 40") is not this line.
pub fn learns_from_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    v_clean = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 4 /*  ?.!, */).clone()], &[])?;
    if (!rt::truthy(&v_clean) || !rt::truthy(&rt::method(&rt::g(n::G_LEARNING_ASK), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 6 /* \\b(?:you|u)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_TAUGHT_BY_THIS), "search", &[v_clean.clone()], &[])?) {
        if !(rt::truthy(&self::_names_their_chats(&[v_clean.clone()])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7 /* \\b(?:these|this|our|the)\\b */).clone(), v_clean.clone()], &[])?)) {
            return Ok(V::None);
        }
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 8 /* \\b(?:help|teach|show) me\\b */).clone(), v_clean.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 9 /* \\bhow (?:do|can|could) i\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_NO_TRAINING), v_memory.clone(), v_text.clone()])?);
}
static SIG_learns_from_the_chat: rt::Sig = rt::Sig { name: "learns_from_the_chat", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Which place settles a question about their own timetable, or None.
///
/// "when do i work again" and "which days do i work" are the rota; "when do i get paid" and
/// "when is payday" are the contract. A line that says start, finish or clock in with no work
/// word in it is about something else - a course, a race, a roast - and keeps what it had.
pub fn _the_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_said = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_PAY_DAY), "match", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 10 /* payslip */).clone());
    }
    'l5: for x4 in rt::iter(&V::tuple(vec![rt::g(n::G_WHEN_I), rt::g(n::G_WHEN_MY), rt::g(n::G_WHEN_AUX_MY)]))? {
        v_pattern = x4;
        v_found = rt::method(&v_pattern, "match", &[v_text.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l5;
        }
        v_tail = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 11 /* [a-z]+ */).clone(), rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?], &[])?;
        if (rt::meets(&v_tail, &rt::g(n::G_PAY_WORDS))? || (rt::contains(&v_tail, rt::k(K + 12 /* pay */))? && (rt::contains(&v_tail, rt::k(K + 13 /* in */))? || rt::contains(&v_tail, rt::k(K + 14 /* into */))?))) {
            return Ok(rt::k(K + 10 /* payslip */).clone());
        }
        if rt::meets(&v_tail, &rt::g(n::G_ROTA_WORDS))? {
            v_said = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
            if !rt::meets(&v_tail, &rt::g(n::G_ROTA_NOUNS))? {
                if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 15 /* \\bon[-\\s]?call\\b */).clone(), v_said.clone()], &[])?) {
                    return Ok(rt::k(K + 16 /* rota */).clone());
                }
                v_said = rt::b(B::re_sub, &[rt::k(K + 17 /* \\bwork(?:s|ing)?\\s+(?:out|on)\\b */).clone(), rt::k(K + 18 /*  */).clone(), v_said.clone()], &[])?;
                v_tail = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 11 /* [a-z]+ */).clone(), v_said.clone()], &[])?], &[])?;
                if rt::meets(&v_tail, &rt::g(n::G_ROTA_WORDS))? {
                    return Ok(rt::k(K + 16 /* rota */).clone());
                }
                return Ok(V::None);
            }
            return Ok(rt::k(K + 16 /* rota */).clone());
        }
        return Ok(V::None);
    }
    return Ok(V::None);
}
static SIG__the_place: rt::Sig = rt::Sig { name: "_the_place", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is one of the question shapes below, whatever its tail is.
pub fn _has_a_shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_HOW_MANY), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HOW_MANY_GOT), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HOW_OLD), "match", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r6 = false;
    'g6: for x7 in rt::iter(&V::tuple(vec![rt::g(n::G_WHAT_MY), rt::g(n::G_WHEN_MY), rt::g(n::G_WHERE_MY)]))? {
    let v_pattern = x7;
    if rt::truthy(&rt::method(&v_pattern, "match", &[v_text.clone()], &[])?) { r6 = true; break 'g6; }
    }
r6 }));
}
static SIG__has_a_shape: rt::Sig = rt::Sig { name: "_has_a_shape", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The question as the thing they have not said: "how many brothers you have".
pub fn _as_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_many = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_tail = V::Undef;
    v_found = { let o8 = rt::method(&rt::g(n::G_HOW_MANY), "match", &[v_text.clone()], &[])?; if rt::truthy(&o8) { o8 } else { rt::method(&rt::g(n::G_HOW_MANY_GOT), "match", &[v_text.clone()], &[])? } };
    if rt::truthy(&v_found) {
        let w9 = rt::method(&v_found, "groups", &[], &[])?;
        let u9 = rt::unpack(&w9, 2)?;
        v_many = u9[0].clone();
        v_thing = u9[1].clone();
        return Ok({ let mut s10 = String::new(); s10.push_str("how "); rt::push_str(&mut s10, &v_many); s10.push_str(" "); rt::push_str(&mut s10, &v_thing); s10.push_str(" you have"); V::from(s10) });
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HOW_OLD), "match", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 19 /* how old you are */).clone());
    }
    'l12: for x11 in rt::iter(&V::tuple(vec![rt::g(n::G_WHAT_MY), rt::g(n::G_WHEN_MY), rt::g(n::G_WHERE_MY)]))? {
        v_pattern = x11;
        v_found = rt::method(&v_pattern, "match", &[v_text.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_tail = rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?;
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 20 /* \\bcalled$ */).clone(), v_tail.clone()], &[])?) {
                return Ok({ let mut s13 = String::new(); s13.push_str("what your "); rt::push_str(&mut s13, &v_tail); V::from(s13) });
            }
            if rt::is(&v_pattern, &rt::g(n::G_WHEN_MY)) {
                return Ok({ let mut s14 = String::new(); s14.push_str("when your "); rt::push_str(&mut s14, &v_tail); s14.push_str(" is"); V::from(s14) });
            }
            if rt::is(&v_pattern, &rt::g(n::G_WHERE_MY)) {
                return Ok({ let mut s15 = String::new(); s15.push_str("where your "); rt::push_str(&mut s15, &v_tail); s15.push_str(" is"); V::from(s15) });
            }
            return Ok({ let mut s16 = String::new(); s16.push_str("what your "); rt::push_str(&mut s16, &v_tail); s16.push_str(" is"); V::from(s16) });
        }
    }
    return Ok(V::None);
}
static SIG__as_clause: rt::Sig = rt::Sig { name: "_as_clause", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The same clause turned back into the question a person would ask: "how many brothers you
/// have" -> "how many brothers do you have".
pub fn _as_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_head = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_tail = V::Undef;
    if rt::truthy(&rt::method(&v_clause, "startswith", &[rt::k(K + 21).clone()], &[])?) {
        return Ok(rt::method(&v_clause, "replace", &[rt::k(K + 22 /*  you have */).clone(), rt::k(K + 23 /*  do you have */).clone()], &[])?);
    }
    if rt::truthy(&rt::method(&v_clause, "startswith", &[rt::k(K + 19 /* how old you are */).clone()], &[])?) {
        return Ok(rt::k(K + 24 /* how old are you */).clone());
    }
    'l18: for x17 in rt::iter(rt::k(K + 25))? {
        let w19 = x17;
        let u19 = rt::unpack(&w19, 2)?;
        v_head = u19[0].clone();
        v_ask = u19[1].clone();
        if rt::truthy(&rt::method(&v_clause, "startswith", &[v_head.clone()], &[])?) {
            v_tail = rt::slice(&v_clause, &V::int(rt::len(&v_head)?), &V::None, &V::None)?;
            if rt::truthy(&rt::method(&v_tail, "endswith", &[rt::k(K + 26 /*  is */).clone()], &[])?) {
                v_tail = rt::slice(&v_tail, &V::None, &V::Int(-3), &V::None)?;
            }
            return Ok(rt::add(&rt::add(&v_ask, rt::k(K + 27 /* your  */))?, &v_tail)?);
        }
    }
    return Ok(v_clause.clone());
}
static SIG__as_question: rt::Sig = rt::Sig { name: "_as_question", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The word the question turns on, when it is a thing of their own life.
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 11 /* [a-z]+ */).clone(), v_text.clone()], &[])?;
    'l21: for x20 in rt::iter(&v_words)? {
        v_word = x20;
        if rt::contains(&rt::g(n::G_OWN_WORDS), &v_word)? {
            return Ok(v_word.clone());
        }
    }
    'l23: for x22 in rt::iter(&v_words)? {
        v_word = x22;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 28 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_OWN_WORDS), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) {
            return Ok(rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?);
        }
    }
    return Ok(V::None);
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The person's own question with themselves in the second person, every word in its place:
/// "what was my budget" -> "what was your budget".
pub fn _second_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    v_out = rt::b(B::re_sub, &[rt::k(K + 29 /* \\b(whats|wheres|whens|hows)\\b */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::index(&{ let mut d24 = rt::Dict::default();
rt::dict_put(&mut d24, rt::k(K + 30 /* whats */).clone(), rt::k(K + 31 /* what's */).clone())?;
rt::dict_put(&mut d24, rt::k(K + 32 /* wheres */).clone(), rt::k(K + 33 /* where's */).clone())?;
rt::dict_put(&mut d24, rt::k(K + 34 /* whens */).clone(), rt::k(K + 35 /* when's */).clone())?;
rt::dict_put(&mut d24, rt::k(K + 36 /* hows */).clone(), rt::k(K + 37 /* how's */).clone())?;
V::dict(d24) }, &rt::method(&v_m, "group", &[V::Int(1)], &[])?)?)
}) }, v_text.clone()], &[])?;
    v_out = rt::b(B::re_sub, &[rt::k(K + 38 /* \\bmy\\b */).clone(), rt::k(K + 39 /* your */).clone(), v_out.clone()], &[])?;
    v_out = rt::b(B::re_sub, &[rt::k(K + 40 /* \\bdo i have\\b */).clone(), rt::k(K + 41 /* do you have */).clone(), v_out.clone()], &[])?;
    v_out = rt::b(B::re_sub, &[rt::k(K + 42 /* \\bhave i got\\b */).clone(), rt::k(K + 43 /* have you got */).clone(), v_out.clone()], &[])?;
    v_out = rt::b(B::re_sub, &[rt::k(K + 44 /* \\bam i\\b */).clone(), rt::k(K + 45 /* are you */).clone(), v_out.clone()], &[])?;
    return Ok(v_out.clone());
}
static SIG__second_person: rt::Sig = rt::Sig { name: "_second_person", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _capital(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    return Ok(rt::add(&rt::method(&rt::slice(&v_clause, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__capital: rt::Sig = rt::Sig { name: "_capital", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// A reply for a fact question about the person that nobody ever told the bot, or None.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_place = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_line = V::Undef;
    let mut v_question = V::Undef;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    v_clean = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 4 /*  ?.!, */).clone()], &[])?;
    if (!rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(10))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ABOUT_BOT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HOW_TO), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_place = self::_the_place(&[v_clean.clone()])?;
    if rt::truthy(&v_place) {
        return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G__THE_PLACE), &v_place)?, v_memory.clone(), v_text.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SAID_BEFORE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&self::_the_thing(&[v_clean.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_HOW_OLD), "match", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_has_a_shape(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_clause = self::_as_clause(&[v_clean.clone()])?;
    if (rt::truthy(&v_clause) && rt::truthy(&rt::method(&rt::g(n::G_NOT_A_NOUN_PHRASE), "search", &[rt::index(&rt::method(&v_clause, "split", &[rt::k(K + 39 /* your */).clone(), V::Int(1)], &[])?, &V::Int(-1))?], &[])?)) {
        v_clause = V::None;
    }
    if rt::is_none(&v_clause) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_AS_THE_QUESTION), v_memory.clone(), v_text.clone()])?, "format", &[], &[("Q", self::_capital(&[self::_second_person(&[v_clean.clone()])?])?), ("q", v_clean.clone())])?);
    }
    v_pool = if rt::gt(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(4))? { rt::g(n::G_HAVEN_T_SAID) } else { rt::g(n::G_AS_THE_QUESTION) };
    v_line = crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_text.clone()])?;
    v_question = self::_capital(&[self::_second_person(&[v_clean.clone()])?])?;
    return Ok(rt::method(&v_line, "format", &[], &[("q", v_clause.clone()), ("Q", v_question.clone())])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The lines the person said, newest first, from the store's own record of the turns.
pub fn _their_own_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_lines = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_topic = V::Undef;
    v_lines = V::list(vec![]);
    'l29: for x25 in rt::iter(&rt::b(B::reversed, &[{ let o26 = rt::get(&{ let o28 = v_memory.clone(); if rt::truthy(&o28) { o28 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 46 /* turns */))?; if rt::truthy(&o26) { o26 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x25;
        v_said = rt::strip(&rt::str(&{ let o30 = rt::get(&{ let o32 = v_turn.clone(); if rt::truthy(&o32) { o32 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 47 /* user */))?; if rt::truthy(&o30) { o30 } else { rt::k(K + 18 /*  */).clone() } }))?;
        if (rt::truthy(&v_said) && !rt::contains(&V::list({ let mut l33: Vec<V> = Vec::new();
        for x34 in rt::iter(&v_lines)? {
        let v_line = x34;
        l33.push(rt::lower(&v_line)?);
        }
l33 }), &rt::lower(&v_said)?)?) {
            let _ = rt::method(&v_lines, "append", &[v_said.clone()], &[])?;
        }
    }
    'l39: for x35 in rt::iter(&rt::b(B::reversed, &[{ let o36 = rt::get(&{ let o38 = v_memory.clone(); if rt::truthy(&o38) { o38 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 48 /* topics */))?; if rt::truthy(&o36) { o36 } else { V::list(vec![]) } }], &[])?)? {
        v_topic = x35;
        v_said = rt::strip(&rt::str(&{ let o40 = rt::get(&{ let o42 = v_topic.clone(); if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 49 /* text */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 18 /*  */).clone() } }))?;
        if (rt::truthy(&v_said) && !rt::contains(&V::list({ let mut l43: Vec<V> = Vec::new();
        for x44 in rt::iter(&v_lines)? {
        let v_line = x44;
        l43.push(rt::lower(&v_line)?);
        }
l43 }), &rt::lower(&v_said)?)?) {
            let _ = rt::method(&v_lines, "append", &[v_said.clone()], &[])?;
        }
    }
    return Ok(v_lines.clone());
}
static SIG__their_own_lines: rt::Sig = rt::Sig { name: "_their_own_lines", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Enough of a stem to see "walking" and "walk" as one subject, and no more.
pub fn _stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_tail = V::Undef;
    v_word = rt::lower(&v_word)?;
    'l46: for x45 in rt::iter(rt::k(K + 50))? {
        v_tail = x45;
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[v_tail.clone()], &[])?)) {
            return Ok(rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_tail)?))?, &V::None)?);
        }
    }
    return Ok(v_word.clone());
}
static SIG__stem: rt::Sig = rt::Sig { name: "_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The line of theirs the ask is about, said back, or None when the line is not this ask.
///
/// Only a recall is read here - the wrapper is "did i say/tell/mention" - and the reply is a
/// quotation, never a fact, so nothing can be invented. Where the ask names something, the line
/// that shares the most of it is chosen, so a redone "what did i say about walking" does not come
/// back with the trip; where it names something no line carries, the honest answer is that it was
/// never said, rather than the newest line put in their mouth.
pub fn said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_found = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_line = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_words = V::Undef;
    let mut v_score = V::Undef;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    v_clean = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 4 /*  ?.!, */).clone()], &[])?;
    v_found = rt::method(&rt::g(n::G_SAID_ASK), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(self::_the_one_rate_on_record(&[v_clean.clone(), v_memory.clone(), v_text.clone()])?);
    }
    v_lines = V::list({ let mut l47: Vec<V> = Vec::new();
    for x48 in rt::iter(&self::_their_own_lines(&[v_memory.clone()])?)? {
    let v_line = x48;
    if !!rt::eq(&self::_stemmed(&[v_line.clone()])?, &self::_stemmed(&[v_clean.clone()])?) { continue; }
    l47.push(v_line.clone());
    }
l47 });
    if !rt::truthy(&v_lines) {
        return Ok(crate::compose::pick(&[rt::g(n::G_NOT_A_RECORD), v_memory.clone(), v_text.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FREQUENCY_ASK), "search", &[v_clean.clone()], &[])?) {
        'l50: for x49 in rt::iter(&rt::slice(&v_lines, &V::None, &V::Int(8), &V::None)?)? {
            v_line = x49;
            if rt::truthy(&rt::method(&rt::g(n::G_A_RATE), "search", &[v_line.clone()], &[])?) {
                return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_SAID_POOL), v_memory.clone(), v_text.clone()])?, "format", &[], &[("said", v_line.clone())])?);
            }
        }
    }
    v_asked = V::list({ let mut l51: Vec<V> = Vec::new();
    for x52 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::slice(&v_clean, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?)? {
    let v_word = x52;
    if !(!rt::contains(&rt::g(n::G_STOP_WORDS), &v_word)? && !rt::contains(&rt::g(n::G_GENERIC_WORDS), &self::_stem(&[v_word.clone()])?)?) { continue; }
    l51.push(self::_stem(&[v_word.clone()])?);
    }
l51 });
    let p53_0 = rt::index(&v_lines, &V::Int(0))?;
    let p53_1 = V::Int(0);
    v_best = p53_0;
    v_best_score = p53_1;
    'l55: for x54 in rt::iter(&rt::slice(&v_lines, &V::None, &V::Int(8), &V::None)?)? {
        v_line = x54;
        v_words = V::set({ let mut t56 = rt::Set::default();
        for x57 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_line.clone()], &[])?)? {
        let v_word = x57;
        let y56 = self::_stem(&[v_word.clone()])?;
        rt::set_put(&mut t56, y56)?;
        }
t56 });
        v_score = rt::b(B::sum, &[rt::generator({ let mut l58: Vec<V> = Vec::new();
        for x59 in rt::iter(&v_asked)? {
        let v_word = x59;
        if !rt::contains(&v_words, &v_word)? { continue; }
        l58.push(V::Int(1));
        }
l58 })], &[])?;
        if rt::gt(&v_score, &v_best_score)? {
            let p60_0 = v_line.clone();
            let p60_1 = v_score.clone();
            v_best = p60_0;
            v_best_score = p60_1;
        }
    }
    if (rt::truthy(&v_asked) && !rt::truthy(&v_best_score)) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_NOT_A_RECORD_BUT), v_memory.clone(), v_text.clone()])?, "format", &[], &[("said", rt::index(&v_lines, &V::Int(0))?)])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PROPERTY_ASK), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 51 /* \\d */).clone(), v_best.clone()], &[])?)) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_NOT_A_RECORD_BUT), v_memory.clone(), v_text.clone()])?, "format", &[], &[("said", v_best.clone())])?);
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_SAID_POOL), v_memory.clone(), v_text.clone()])?, "format", &[], &[("said", v_best.clone())])?);
}
static SIG_said_back: rt::Sig = rt::Sig { name: "said_back", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _stemmed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(rt::join(rt::k(K + 1 /*   */), { let mut l61: Vec<V> = Vec::new();
    for x62 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o63 = v_line.clone(); if rt::truthy(&o63) { o63 } else { rt::k(K + 18 /*  */).clone() } }))?], &[])?)? {
    let v_word = x62;
    l61.push(self::_stem(&[v_word.clone()])?);
    }
l61 })?);
}
static SIG__stemmed: rt::Sig = rt::Sig { name: "_stemmed", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _the_one_rate_on_record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_rates = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_what = V::Undef;
    v_found = rt::method(&rt::g(n::G_HOW_OFTEN_MINE), "match", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_rates = V::list({ let mut l64: Vec<V> = Vec::new();
    for x65 in rt::iter(&{ let o66 = rt::get(&{ let o68 = v_memory.clone(); if rt::truthy(&o68) { o68 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 52 /* rates */))?; if rt::truthy(&o66) { o66 } else { V::list(vec![]) } })? {
    let v_rate = x65;
    if !rt::truthy(&rt::get(&v_rate, rt::k(K + 53 /* said */))?) { continue; }
    l64.push(v_rate.clone());
    }
l64 });
    if !rt::eq(&V::int(rt::len(&v_rates)?), &V::Int(1)) {
        return Ok(V::None);
    }
    v_rate = rt::index(&v_rates, &V::Int(0))?;
    v_verb = self::_stem(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
    v_what = if rt::truthy(&rt::get(&v_rate, rt::k(K + 54 /* what */))?) { self::_stem(&[rt::index(&rt::split(&rt::b(B::re_sub, &[rt::k(K + 55 /* [^a-z] */).clone(), rt::k(K + 1 /*   */).clone(), rt::lower(&rt::str(&{ let o69 = rt::get(&v_rate, rt::k(K + 54 /* what */))?; if rt::truthy(&o69) { o69 } else { rt::k(K + 18 /*  */).clone() } }))?], &[])?)?, &V::Int(0))?])? } else { rt::k(K + 18 /*  */).clone() };
    if (!rt::contains(&rt::g(n::G_GENERIC_WORDS), &v_verb)? || rt::eq(&v_verb, &v_what)) {
        return Ok(V::None);
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_SAID_POOL), v_memory.clone(), v_text.clone()])?, "format", &[], &[("said", rt::index(&v_rate, rt::k(K + 53 /* said */))?)])?);
}
static SIG__the_one_rate_on_record: rt::Sig = rt::Sig { name: "_the_one_rate_on_record", params: &["clean", "memory", "text"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_STOP_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 56))?], &[])?);
    rt::gset(n::G_OWN_WORDS, rt::b(B::frozenset, &[rt::k(K + 57).clone()], &[])?);
    rt::gset(n::G_HOW_MANY, rt::pattern(rt::k(K + 58 /* ^how (many|much)\\s+(.+?)\\s+(?:do|did) i have(?: left)?$ */), &V::Int(0))?);
    rt::gset(n::G_HOW_MANY_GOT, rt::pattern(rt::k(K + 59 /* ^how (many|much)\\s+(.+?)\\s+have i got(?: left)?$ */), &V::Int(0))?);
    rt::gset(n::G_HOW_OLD, rt::pattern(rt::k(K + 60 /* ^how old am i$ */), &V::Int(0))?);
    rt::gset(n::G_WHAT_MY, rt::pattern(rt::k(K + 61 /* ^what(?:s| is| was)?\\s+my\\s+(.+?)$ */), &V::Int(0))?);
    rt::gset(n::G_WHEN_MY, rt::pattern(rt::k(K + 62 /* ^(?:when|what time)(?:s| is| was)?\\s+my\\s+(.+?)$ */), &V::Int(0))?);
    rt::gset(n::G_WHEN_AUX_MY, rt::pattern(rt::k(K + 63), &V::Int(0))?);
    rt::gset(n::G_WHERE_MY, rt::pattern(rt::k(K + 64 /* ^where(?:s| is| was)?\\s+my\\s+(.+?)$ */), &V::Int(0))?);
    rt::gset(n::G_HAVEN_T_SAID, rt::k(K + 65).clone());
    rt::gset(n::G_AS_THE_QUESTION, rt::k(K + 66).clone());
    rt::gset(n::G_HOW_TO, rt::pattern(rt::k(K + 67 /* \\bhow (?:do|can|could|should|would|might) i\\b */), &V::Int(0))?);
    rt::gset(n::G_ABOUT_BOT, rt::pattern(rt::k(K + 68 /* \\b(?:you|your|yours|yourself)\\b */), &V::Int(0))?);
    rt::gset(n::G_CHAT_WORDS, rt::b(B::frozenset, &[rt::k(K + 69).clone()], &[])?);
    rt::gset(n::G_A_HAND_ON_THEM, rt::pattern(rt::k(K + 70), &V::Int(0))?);
    rt::gset(n::G_THE_OTHER_CHATS, rt::pattern(rt::k(K + 71), &V::Int(0))?);
    rt::gset(n::G_OTHER_THAN_THIS, rt::pattern(rt::k(K + 72), &V::Int(0))?);
    rt::gset(n::G_A_RECORD_OF_THEM, rt::pattern(rt::k(K + 73), &V::Int(0))?);
    rt::gset(n::G_SAID_IN_A_PAST_CHAT, rt::pattern(rt::k(K + 74), &V::Int(0))?);
    rt::gset(n::G_LEARNING_ASK, rt::pattern(rt::k(K + 75), &V::Int(0))?);
    rt::gset(n::G_TAUGHT_BY_THIS, rt::pattern(rt::k(K + 76), &V::Int(0))?);
    rt::gset(n::G_SAID_BEFORE, rt::pattern(rt::k(K + 77 /* \\b(?:again|remind me|did i say|did i tell you)\\b */), &V::Int(0))?);
    rt::gset(n::G_NO_OTHER_CHATS, rt::k(K + 78).clone());
    rt::gset(n::G_NO_TRAINING, rt::k(K + 79).clone());
    rt::gset(n::G_THEIR_OWN_WORD, rt::b(B::frozenset, &[rt::k(K + 80).clone()], &[])?);
    rt::gset(n::G__names_their_chats, rt::def(&SIG__names_their_chats, vec![], self::_names_their_chats));
    rt::gset(n::G_about_earlier_chats, rt::def(&SIG_about_earlier_chats, vec![], self::about_earlier_chats));
    rt::gset(n::G_learns_from_the_chat, rt::def(&SIG_learns_from_the_chat, vec![], self::learns_from_the_chat));
    rt::gset(n::G_WHEN_I, rt::pattern(rt::k(K + 81), &V::Int(0))?);
    rt::gset(n::G_PAY_DAY, rt::pattern(rt::k(K + 82 /* ^when(?:s| is| was)?\\s+(?:my\\s+)?pay ?day$ */), &V::Int(0))?);
    rt::gset(n::G_ROTA_WORDS, rt::b(B::frozenset, &[rt::k(K + 83).clone()], &[])?);
    rt::gset(n::G_ROTA_NOUNS, rt::b(B::frozenset, &[rt::k(K + 84).clone()], &[])?);
    rt::gset(n::G_PAY_WORDS, rt::b(B::frozenset, &[rt::k(K + 85).clone()], &[])?);
    rt::gset(n::G_ON_THE_ROTA, rt::k(K + 86).clone());
    rt::gset(n::G_ON_THE_PAYSLIP, rt::k(K + 87).clone());
    rt::gset(n::G__THE_PLACE, { let mut d70 = rt::Dict::default();
rt::dict_put(&mut d70, rt::k(K + 16 /* rota */).clone(), rt::g_checked(n::G_ON_THE_ROTA, "ON_THE_ROTA")?)?;
rt::dict_put(&mut d70, rt::k(K + 10 /* payslip */).clone(), rt::g_checked(n::G_ON_THE_PAYSLIP, "ON_THE_PAYSLIP")?)?;
V::dict(d70) });
    rt::gset(n::G__the_place, rt::def(&SIG__the_place, vec![], self::_the_place));
    rt::gset(n::G__has_a_shape, rt::def(&SIG__has_a_shape, vec![], self::_has_a_shape));
    rt::gset(n::G__as_clause, rt::def(&SIG__as_clause, vec![], self::_as_clause));
    rt::gset(n::G__as_question, rt::def(&SIG__as_question, vec![], self::_as_question));
    rt::gset(n::G_NOT_A_NOUN_PHRASE, rt::pattern(rt::k(K + 88), &V::Int(0))?);
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G__second_person, rt::def(&SIG__second_person, vec![], self::_second_person));
    rt::gset(n::G__capital, rt::def(&SIG__capital, vec![], self::_capital));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    rt::gset(n::G_SAID_ASK, rt::pattern(rt::k(K + 89), &V::Int(2))?);
    rt::gset(n::G_FREQUENCY_ASK, rt::pattern(rt::k(K + 90 /* \\bhow\\s+(?:often|many\\s+times)\\b */), &V::Int(2))?);
    rt::gset(n::G_PROPERTY_ASK, rt::pattern(rt::k(K + 91), &V::Int(2))?);
    rt::gset(n::G_A_RATE, rt::pattern(rt::k(K + 92), &V::Int(0))?);
    rt::gset(n::G_GENERIC_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 93))?], &[])?);
    rt::gset(n::G_SAID_POOL, rt::k(K + 94).clone());
    rt::gset(n::G_NOT_A_RECORD, rt::k(K + 95).clone());
    rt::gset(n::G_NOT_A_RECORD_BUT, rt::k(K + 96).clone());
    rt::gset(n::G__their_own_lines, rt::def(&SIG__their_own_lines, vec![], self::_their_own_lines));
    rt::gset(n::G__stem, rt::def(&SIG__stem, vec![], self::_stem));
    rt::gset(n::G_said_back, rt::def(&SIG_said_back, vec![], self::said_back));
    rt::gset(n::G_HOW_OFTEN_MINE, rt::pattern(rt::k(K + 97), &V::Int(2))?);
    rt::gset(n::G__stemmed, rt::def(&SIG__stemmed, vec![], self::_stemmed));
    rt::gset(n::G__the_one_rate_on_record, rt::def(&SIG__the_one_rate_on_record, vec![], self::_the_one_rate_on_record));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
