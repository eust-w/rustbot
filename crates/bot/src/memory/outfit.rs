//! Generated from `bot/memory/outfit.py` by tools/py2rs.py.
//!
//! What to wear, said about the occasion already on the table.
//!
//! People do not repeat the occasion. Once they have said the thing is happening, the next question
//! about it is only the part they have not worked out:
//!
//!     my sister is getting married in june
//!     im not sure what to wear
//!     and what about shoes
//!
//! On its own, "im not sure what to wear" is a blank - the bot answered "Thanks for telling me - I'm
//! here if you want to dig into any of that.", which is the reply for a feeling, not for a person
//! choosing an outfit - and "and what about shoes" was a search hedge. Written out with the occasion
//! in the words an entry is keyed on ("what should i wear to my sister's wedding", "what shoes should
//! i wear to a wedding") the same two lines reach the outfit answer: not white or cream to a wedding,
//! a colour they feel good in, shoes they can stand in.
//!
//! What is in here:
//!
//! - `the_occasion(memory)` finds the occasion the chat is on - a wedding, an interview, a party, a
//!   funeral - and says it as a thing: "a wedding", or "my sister's wedding" when the chat named
//!   who it is. The entries answer "to my sister's wedding" and "to a wedding" alike, so the named
//!   one is only used when the relation is the person's own.
//! - `written_out(text, memory)` returns the question to answer, or None. It only fires when the
//!   line is about what to wear and names no occasion of its own, so "what should i wear to a
//!   wedding" is left alone, and a chat with nothing on the calendar keeps "Tell me what the day is
//!   - work, a meal out, a long walk - and I will say what to put on."

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 345;
const K: u32 = 59932;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27343;
    pub const G_OCCASIONS: u32 = 27344;
    pub const G_RELATION: u32 = 27345;
    pub const G_WHAT_TO_WEAR: u32 = 27346;
    pub const G_PART: u32 = 27347;
    pub const G_PART_ASK: u32 = 27348;
    pub const G_PUT_ON_A_THING: u32 = 27349;
    pub const G_MONTHS: u32 = 27350;
    pub const G_RECENT: u32 = 27351;
    pub const G_WORD: u32 = 27352;
    pub const G__recent: u32 = 27353;
    pub const G__an: u32 = 27354;
    pub const G_PAST_OCCASION: u32 = 27355;
    pub const G__A_DEATH: u32 = 27356;
    pub const G_the_occasion: u32 = 27357;
    pub const G__the_last_answer: u32 = 27358;
    pub const G_CLOTHING_WORDS: u32 = 27359;
    pub const G__the_answer_already_gave_it: u32 = 27360;
    pub const G_PERMISSION_ASK: u32 = 27361;
    pub const G_NOT_THIS: u32 = 27362;
    pub const G_A_COLOUR: u32 = 27363;
    pub const G_the_sentence_answered: u32 = 27364;
    pub const G__names_an_occasion: u32 = 27365;
    pub const G_GOING_SOMEWHERE: u32 = 27366;
    pub const G__names_its_own_outing: u32 = 27367;
    pub const G_written_out: u32 = 27368;
}


/// The last few things the person said, newest first, as one lower-case string.
pub fn _recent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_said = V::list(vec![]);
    'l3: for x1 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o2 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o2) { o2 } else { V::list(vec![]) } }, &rt::neg(&rt::g(n::G_RECENT))?, &V::None, &V::None)?], &[])?)? {
        v_turn = x1;
        if rt::isa(&v_turn, &[B::dict]) {
            v_text = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o4 = rt::get(&v_turn, rt::k(K + 3 /* user */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
            if rt::truthy(&v_text) {
                let _ = rt::method(&v_said, "append", &[v_text.clone()], &[])?;
            }
        }
    }
    return Ok(v_said.clone());
}
static SIG__recent: rt::Sig = rt::Sig { name: "_recent", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The article a word takes: "an interview", "a wedding".
pub fn _an(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    return Ok(rt::add(&if rt::contains(rt::k(K + 4 /* aeiou */), &rt::slice(&v_phrase, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 5 /* an  */).clone() } else { rt::k(K + 6 /* a  */).clone() }, &v_phrase)?);
}
static SIG__an: rt::Sig = rt::Sig { name: "_an", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The occasion the chat is on, as "a wedding" or "my sister's wedding", or None.
pub fn the_occasion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v__key = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_who = V::Undef;
    v_said = self::_recent(&[v_memory.clone()])?;
    'l6: for x5 in rt::iter(&v_said)? {
        v_text = x5;
        'l8: for x7 in rt::iter(&rt::g(n::G_OCCASIONS))? {
            let w9 = x7;
            let u9 = rt::unpack(&w9, 3)?;
            v_pattern = u9[0].clone();
            v__key = u9[1].clone();
            v_phrase = u9[2].clone();
            if !rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) {
                continue 'l8;
            }
            if (rt::truthy(&rt::method(&rt::g(n::G_PAST_OCCASION), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_DEATH), "search", &[v_text.clone()], &[])?)) {
                continue 'l8;
            }
            v_who = rt::method(&rt::g(n::G_RELATION), "search", &[v_text.clone()], &[])?;
            if rt::truthy(&v_who) {
                return Ok(rt::rem(rt::k(K + 7 /* my %s's %s */), &V::tuple(vec![rt::method(&v_who, "group", &[V::Int(1)], &[])?, rt::index(&rt::split(&v_phrase)?, &V::Int(-1))?]))?);
            }
            return Ok(v_phrase.clone());
        }
    }
    return Ok(V::None);
}
static SIG_the_occasion: rt::Sig = rt::Sig { name: "the_occasion", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What the bot said last, lower-case: the answer a part of the outfit is asked about.
pub fn _the_last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_turns = V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&{ let o12 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o12) { o12 } else { V::list(vec![]) } })? {
    let v_turn = x11;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l10.push(v_turn.clone());
    }
l10 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o13 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 8 /* bot */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?);
}
static SIG__the_last_answer: rt::Sig = rt::Sig { name: "_the_last_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last reply was already the outfit answer for this occasion.
///
/// The second turn earns the card ("im not sure what to wear" -> the wedding answer, where main
/// read a feeling back). A third turn that asks about a colour or a part of the same outfit was
/// then answered with the card again in other words - "and what about shoes" got the colour
/// warning, and "will black be alright" got "that is everything i have on that one" - which is
/// the bot repeating itself. The pre-pass has done its job at that point, so the follow-up is
/// left to the path it took before this module existed.
pub fn _the_answer_already_gave_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_last = V::Undef;
    v_last = self::_the_last_answer(&[v_memory.clone()])?;
    if !rt::truthy(&v_last) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&V::set({ let mut t14 = rt::Set::default();
    for x15 in rt::iter(&rt::method(&rt::g(n::G_CLOTHING_WORDS), "findall", &[v_last.clone()], &[])?)? {
    let v_word = x15;
    let y14 = rt::lower(&v_word)?;
    rt::set_put(&mut t14, y14)?;
    }
t14 }))?), &V::Int(2))?));
}
static SIG__the_answer_already_gave_it: rt::Sig = rt::Sig { name: "_the_answer_already_gave_it", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the bot's last answer that answers a follow-up about one thing, or None.
///
/// The card for the occasion is already on the screen, and the person asks about one thing in it:
/// "will black be alright" after an answer that said black or dark colours are the thing. Both
/// sides left that with a shrug ("that is everything I have on that one, so I would only repeat
/// myself") while the sentence holding the answer was one line up. The sentence that names the
/// thing is the answer, so it is handed over as it was said, and a card whose sentence says not
/// to wear the thing still says not to: "will white be alright" gets the sentence that warns
/// against it.
pub fn the_sentence_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_last = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_lead = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_line = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?, "strip", &[rt::k(K + 9 /*  .!, */).clone()], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(12))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::the_occasion(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_PART), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_COLOUR), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_PART_ASK), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PERMISSION_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_last = self::_the_last_answer(&[v_memory.clone()])?;
    if (!rt::truthy(&v_last) || rt::lt(&V::int(rt::len(&rt::split(&v_last)?)?), &V::Int(6))?) {
        return Ok(V::None);
    }
    v_sentences = V::list({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 10 /* (?<=[.!?])\\s+ */).clone(), v_last.clone()], &[])?)? {
    let v_one = x17;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l16.push(v_one.clone());
    }
l16 });
    if rt::lt(&V::int(rt::len(&v_sentences)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_words = rt::add(&rt::b(B::sorted, &[rt::b(B::set, &[rt::method(&rt::g(n::G_A_COLOUR), "findall", &[v_line.clone()], &[])?], &[])?], &[])?, &rt::b(B::sorted, &[rt::b(B::set, &[rt::method(&rt::g(n::G_PART), "findall", &[v_line.clone()], &[])?], &[])?], &[])?)?;
    'l19: for x18 in rt::iter(&v_words)? {
        v_word = x18;
        if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 11 /* \\b */))?, v_last.clone()], &[])?) {
            continue 'l19;
        }
        'l21: for x20 in rt::iter(&v_sentences)? {
            v_sentence = x20;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 11 /* \\b */))?, v_sentence.clone()], &[])?) {
                v_sentence = rt::strip(&v_sentence)?;
                if !rt::truthy(&v_sentence) {
                    continue 'l21;
                }
                if rt::truthy(&rt::method(&rt::index(&v_sentence, &V::Int(0))?, "isalpha", &[], &[])?) {
                    v_sentence = rt::add(&rt::method(&rt::index(&v_sentence, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_sentence, &V::Int(1), &V::None, &V::None)?)?;
                }
                if rt::truthy(&rt::method(&rt::g(n::G_NOT_THIS), "search", &[v_sentence.clone()], &[])?) {
                    v_lead = rt::k(K + 12 /* Careful -  */).clone();
                } else {
                    if rt::truthy(&rt::method(&rt::g(n::G_NOT_THIS), "search", &[v_line.clone()], &[])?) {
                        v_lead = rt::k(K + 13 /* Then  */).clone();
                    } else {
                        v_lead = rt::k(K + 14 /* Yes -  */).clone();
                    }
                }
                return Ok(rt::add(&rt::add(&v_lead, &rt::lower(&rt::index(&v_sentence, &V::Int(0))?)?)?, &rt::slice(&v_sentence, &V::Int(1), &V::None, &V::None)?)?);
            }
        }
    }
    return Ok(V::None);
}
static SIG_the_sentence_answered: rt::Sig = rt::Sig { name: "the_sentence_answered", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _names_an_occasion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool({ let mut r22 = false;
    'g22: for x23 in rt::iter(&rt::g(n::G_OCCASIONS))? {
    let u24 = rt::unpack(&x23, 3)?;
    let v_pattern = u24[0].clone();
    let v__key = u24[1].clone();
    let v__phrase = u24[2].clone();
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) { r22 = true; break 'g22; }
    }
r22 }));
}
static SIG__names_an_occasion: rt::Sig = rt::Sig { name: "_names_an_occasion", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the ask goes somewhere of its own, so the chat's occasion is not what it is about.
pub fn _names_its_own_outing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_GOING_SOMEWHERE), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_names_an_occasion(&[v_text.clone()])?)));
}
static SIG__names_its_own_outing: rt::Sig = rt::Sig { name: "_names_its_own_outing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The outfit question the line is asking, or None when the line is not one.
///
/// "im not sure what to wear" after a wedding is "what should i wear to a wedding" and "and
/// what about shoes" is "what shoes should i wear to a wedding".
pub fn written_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_worn = V::Undef;
    let mut v_shaped = V::Undef;
    let mut v_occasion = V::Undef;
    let mut v_part = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_line = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?, "strip", &[rt::k(K + 9 /*  .!, */).clone()], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(12))?) {
        return Ok(V::None);
    }
    v_worn = rt::method(&rt::g(n::G_PUT_ON_A_THING), "search", &[v_line.clone()], &[])?;
    if (rt::truthy(&v_worn) && !rt::truthy(&rt::method(&rt::g(n::G_CLOTHING_WORDS), "search", &[rt::method(&v_worn, "group", &[V::Int(1)], &[])?], &[])?)) {
        return Ok(V::None);
    }
    v_shaped = { let o26 = rt::method(&rt::g(n::G_WHAT_TO_WEAR), "search", &[v_line.clone()], &[])?; if rt::truthy(&o26) { o26 } else { { let o25 = rt::method(&rt::g(n::G_PART), "search", &[v_line.clone()], &[])?; if !rt::truthy(&o25) { o25 } else { rt::method(&rt::g(n::G_PART_ASK), "search", &[v_line.clone()], &[])? } } } };
    if !rt::truthy(&v_shaped) {
        return Ok(V::None);
    }
    v_occasion = self::the_occasion(&[v_memory.clone()])?;
    if !rt::truthy(&v_occasion) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_answer_already_gave_it(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_names_an_occasion(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_names_its_own_outing(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_TO_WEAR), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::rem(rt::k(K + 15 /* what should i wear to %s */), &v_occasion)?);
    }
    v_part = rt::method(&rt::g(n::G_PART), "search", &[v_line.clone()], &[])?;
    if (rt::truthy(&v_part) && rt::truthy(&rt::method(&rt::g(n::G_PART_ASK), "search", &[v_line.clone()], &[])?)) {
        if !rt::contains(&self::_the_last_answer(&[v_memory.clone()])?, &rt::method(&v_part, "group", &[V::Int(0)], &[])?)? {
            return Ok(V::None);
        }
        return Ok(rt::rem(rt::k(K + 16 /* what %s should i wear to %s */), &V::tuple(vec![rt::method(&v_part, "group", &[V::Int(0)], &[])?, v_occasion.clone()]))?);
    }
    return Ok(V::None);
}
static SIG_written_out: rt::Sig = rt::Sig { name: "written_out", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_OCCASIONS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 17), &V::Int(0))?, rt::k(K + 18 /* wedding */).clone(), rt::k(K + 19 /* a wedding */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 20 /* \\b(?:interviews?|interviewing)\\b */), &V::Int(0))?, rt::k(K + 21 /* interview */).clone(), rt::k(K + 22 /* an interview */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 23), &V::Int(0))?, rt::k(K + 24 /* work */).clone(), rt::k(K + 25 /* my new job */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 26), &V::Int(0))?, rt::k(K + 27 /* party */).clone(), rt::k(K + 28 /* a party */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 29 /* \\b(?:funerals?|burial|cremation|wake|memorial)\\b */), &V::Int(0))?, rt::k(K + 30 /* funeral */).clone(), rt::k(K + 31 /* a funeral */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 32), &V::Int(0))?, rt::k(K + 30 /* funeral */).clone(), rt::k(K + 31 /* a funeral */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 33 /* \\b(?:christenings?|baptisms?|naming ceremony)\\b */), &V::Int(0))?, rt::k(K + 34 /* christening */).clone(), rt::k(K + 35 /* a christening */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 36 /* \\b(?:graduations?|graduating|prom|leavers? do)\\b */), &V::Int(0))?, rt::k(K + 37 /* graduation */).clone(), rt::k(K + 38 /* a graduation */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 39 /* \\b(?:festivals?|gigs?|concerts?|gig\\b)\\b */), &V::Int(0))?, rt::k(K + 40 /* gig */).clone(), rt::k(K + 41 /* a gig */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 42 /* \\b(?:barbecues?|bbqs?|cookout)\\b */), &V::Int(0))?, rt::k(K + 43 /* barbecue */).clone(), rt::k(K + 44 /* a barbecue */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 45), &V::Int(0))?, rt::k(K + 46 /* meal out */).clone(), rt::k(K + 47 /* a meal out */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 48 /* \\bchurch\\b */), &V::Int(0))?, rt::k(K + 49 /* church */).clone(), rt::k(K + 49 /* church */).clone()])]));
    rt::gset(n::G_RELATION, rt::pattern(rt::k(K + 50), &V::Int(0))?);
    rt::gset(n::G_WHAT_TO_WEAR, rt::pattern(rt::k(K + 51), &V::Int(0))?);
    rt::gset(n::G_PART, rt::pattern(rt::k(K + 52), &V::Int(0))?);
    rt::gset(n::G_PART_ASK, rt::pattern(rt::k(K + 53), &V::Int(0))?);
    rt::gset(n::G_PUT_ON_A_THING, rt::pattern(rt::k(K + 54), &V::Int(0))?);
    rt::gset(n::G_MONTHS, rt::split(rt::k(K + 55))?);
    rt::gset(n::G_RECENT, V::Int(5));
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 56 /* [a-z']+ */), &V::Int(0))?);
    rt::gset(n::G__recent, rt::def(&SIG__recent, vec![], self::_recent));
    rt::gset(n::G__an, rt::def(&SIG__an, vec![], self::_an));
    rt::gset(n::G_PAST_OCCASION, rt::pattern(rt::k(K + 57 /* \\b(?:had|went\\s+to|been\\s+to|was\\s+at|were\\s+at)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_DEATH, rt::pattern(rt::k(K + 58), &V::Int(0))?);
    rt::gset(n::G_the_occasion, rt::def(&SIG_the_occasion, vec![], self::the_occasion));
    rt::gset(n::G__the_last_answer, rt::def(&SIG__the_last_answer, vec![], self::_the_last_answer));
    rt::gset(n::G_CLOTHING_WORDS, rt::pattern(rt::k(K + 59), &V::Int(2))?);
    rt::gset(n::G__the_answer_already_gave_it, rt::def(&SIG__the_answer_already_gave_it, vec![], self::_the_answer_already_gave_it));
    rt::gset(n::G_PERMISSION_ASK, rt::pattern(rt::k(K + 60), &V::Int(2))?);
    rt::gset(n::G_NOT_THIS, rt::pattern(rt::k(K + 61 /* \\b(?:not|never|avoid|don'?t|doesn'?t|no|unless)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_COLOUR, rt::pattern(rt::k(K + 62), &V::Int(0))?);
    rt::gset(n::G_the_sentence_answered, rt::def(&SIG_the_sentence_answered, vec![], self::the_sentence_answered));
    rt::gset(n::G__names_an_occasion, rt::def(&SIG__names_an_occasion, vec![], self::_names_an_occasion));
    rt::gset(n::G_GOING_SOMEWHERE, rt::pattern(rt::k(K + 63), &V::Int(0))?);
    rt::gset(n::G__names_its_own_outing, rt::def(&SIG__names_its_own_outing, vec![], self::_names_its_own_outing));
    rt::gset(n::G_written_out, rt::def(&SIG_written_out, vec![], self::written_out));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
