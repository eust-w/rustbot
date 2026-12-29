//! Generated from `bot/compose/saidby.py` by tools/py2rs.py.
//!
//! A wish inside quotation marks belongs to the person who said it, not to the one who typed it.
//!
//! People bring other people's words to the bot all the time, and the line looks like a wish of
//! their own because the words of a wish are in it:
//!
//!     she texted me "we need to talk" and nothing else
//!         -> "Talk" and nothing else — fair enough. What's stopped it happening so far?"
//!     he texted "i want to see you tonight" and i panicked
//!         -> "Worth doing. What would you like help with first?"
//!     my mum keeps saying "i want to see the grandkids more"
//!         -> "See the grandkids more" — fair enough. What's stopped it happening so far?"
//!
//! Each of those is a plan pool reading somebody else's `i want` as the person's own, and the first
//! and third say a fragment of a quotation back - half a sentence with a stray quote mark in it.
//! The person is not asking for help doing the thing; they are holding what was said to them.
//!
//! Two things live here so they cannot drift apart:
//!
//! * `reads_as_somebody_elses_wish(text)` - the reading. It needs a quotation of at least two words,
//!   a verb of saying with a person in front of it, and a wish or a hard thing to say inside the
//!   quotation. Anything else stands down: a word quoted to be picked on ("i want something called
//!   "sourdough"") is not this, and neither is a sign or a note ("the note said "no parking after
//!   6""), because nobody said it to the person.
//! * `reply_for(text, memory)` - the wording. It asks about the person holding it, never about the
//!   wish: the thing to help with is what they are left feeling, not the quotation.
//!
//! The chat module reads both (`bot/modules/chat.py`): the plan reply ("Worth doing") and the thing
//! reply ("fair enough") both stand down for a line this answers, and a card the knowledge base can
//! answer keeps its turn, because this is read from inside chat, not in front of it. That last part
//! was a promise this module did not keep: the reading only asked whether the line was somebody
//! else's words, never whether something else could answer them, so two lines with a card of their
//! own were asked what went through the person's head instead:
//!
//!     my son said "i hate you" and went to his room
//!         -> "That's a big thing to have said to you."  where the child card says not to argue
//!     my wife said "i want a divorce" last night
//!         -> "Hard to be on the end of that one."  where the money card has the first move
//!
//! `_the_card_keeps_its_turn` asks the module that owns the base, so the rule is the base's answer
//! and not a list of subjects kept here (cream-flag, #routing 179).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 93;
const K: u32 = 8035;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9249;
    pub const G_pick: u32 = 9250;
    pub const G_QUOTED: u32 = 9251;
    pub const G_SAID: u32 = 9252;
    pub const G_SAID_TO_ME: u32 = 9253;
    pub const G_A_WISH: u32 = 9254;
    pub const G_A_DECLARATION: u32 = 9255;
    pub const G_NOT_SPOKEN_TO_THEM: u32 = 9256;
    pub const G_OWN_SAYING: u32 = 9257;
    pub const G_OWN_SUBJECT: u32 = 9258;
    pub const G_OWN_FILLER: u32 = 9259;
    pub const G_THEY_SAID: u32 = 9260;
    pub const G_THEY_SAID_AGAIN: u32 = 9261;
    pub const G_THEY_DECLARED: u32 = 9262;
    pub const G_ASKING_ABOUT_IT: u32 = 9263;
    pub const G_WHO: u32 = 9264;
    pub const G_the_quotation: u32 = 9265;
    pub const G__the_one_who_said_it: u32 = 9266;
    pub const G__before_the_quotation: u32 = 9267;
    pub const G_said_by_the_person: u32 = 9268;
    pub const G_reads_as_somebody_elses_wish: u32 = 9269;
    pub const G_A_PRONOUN_HEAD: u32 = 9270;
    pub const G__who_phrase: u32 = 9271;
    pub const G__fits_the_head: u32 = 9272;
    pub const G__the_card_keeps_its_turn: u32 = 9273;
    pub const G_reply_for: u32 = 9274;
}


/// The first sentence somebody said, or "" when the line quotes nobody.
pub fn the_quotation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_QUOTED), "search", &[rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&{ let o3 = rt::method(&v_found, "group", &[V::Int(1)], &[])?; if rt::truthy(&o3) { o3 } else { { let o2 = rt::method(&v_found, "group", &[V::Int(2)], &[])?; if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } } } })?], &[])?);
}
static SIG_the_quotation: rt::Sig = rt::Sig { name: "the_quotation", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words for the person who said it: "my wife", "he", or "" when nobody is named.
pub fn _the_one_who_said_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_who = V::Undef;
    v_found = rt::method(&rt::g(n::G_SAID), "search", &[rt::str(&{ let o4 = v_text.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_who = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 2 /* who */).clone()], &[])?)?)?], &[])?;
    if rt::contains(rt::k(K + 3), &v_who)? {
        return Ok(v_who.clone());
    }
    return Ok(v_who.clone());
}
static SIG__the_one_who_said_it: rt::Sig = rt::Sig { name: "_the_one_who_said_it", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words in front of the first quotation: "so i texted him " of "so i texted him "i want..."".
pub fn _before_the_quotation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_QUOTED), "search", &[v_text.clone()], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::slice(&v_text, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__before_the_quotation: rt::Sig = rt::Sig { name: "_before_the_quotation", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the quotation is the person's own message: "so i texted him "i want to see you"".
///
/// The verb of saying's own subject decides it. `i said`, `i texted him`, `we replied` mean the
/// words came from the person typing; `he said`, `my wife texted` mean they came at them. Only
/// the words in front of the quotation are read, so a line that reports one and sends one is
/// still read by whichever came first.
pub fn said_by_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&rt::split(&rt::lower(&self::_before_the_quotation(&[v_text.clone()])?)?)?)? {
    let v_word = x6;
    l5.push(rt::method(&v_word, "strip", &[rt::k(K + 4 /* ,.!?;: */).clone()], &[])?);
    }
l5 });
    'l8: for x7 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x7;
        if !rt::truthy(&rt::method(&rt::g(n::G_OWN_SAYING), "fullmatch", &[rt::index(&v_words, &v_index)?], &[])?) {
            continue 'l8;
        }
        'l10: for x9 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_words, &V::None, &v_index, &V::None)?], &[])?)? {
            v_word = x9;
            if rt::contains(&rt::g(n::G_OWN_FILLER), &v_word)? {
                continue 'l10;
            }
            return Ok(V::Bool(rt::contains(&rt::g(n::G_OWN_SUBJECT), &v_word)?));
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(false));
}
static SIG_said_by_the_person: rt::Sig = rt::Sig { name: "said_by_the_person", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line brings somebody else's wish or hard words, quoted, to the bot.
pub fn reads_as_somebody_elses_wish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_quoted = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || (!rt::contains(&v_said, rt::k(K + 5 /* \" */))? && !rt::contains(&v_said, rt::k(K + 6 /* “ */))?)) {
        return Ok(V::Bool(false));
    }
    v_quoted = self::the_quotation(&[v_said.clone()])?;
    if (!rt::truthy(&v_quoted) || rt::lt(&V::int(rt::len(&rt::split(&v_quoted)?)?), &V::Int(2))?) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_A_WISH), "search", &[v_quoted.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DECLARATION), "search", &[v_quoted.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_SPOKEN_TO_THEM), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKING_ABOUT_IT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::said_by_the_person(&[v_said.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_SAID), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAID_TO_ME), "search", &[v_said.clone()], &[])?))));
}
static SIG_reads_as_somebody_elses_wish: rt::Sig = rt::Sig { name: "reads_as_somebody_elses_wish", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The person as the subject of the reply when the head is a pronoun, else "".
pub fn _who_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_who = V::Undef;
    v_who = self::_the_one_who_said_it(&[v_text.clone()])?;
    if (!rt::truthy(&v_who) || !rt::contains(&rt::g(n::G_A_PRONOUN_HEAD), &rt::index(&rt::split(&v_who)?, &V::Int(0))?)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::add(&rt::method(&rt::slice(&v_who, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_who, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__who_phrase: rt::Sig = rt::Sig { name: "_who_phrase", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Drop the lines that open on a person the line did not name that way.
pub fn _fits_the_head(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_who = a[1].clone();
    return Ok(V::Bool((!rt::contains(&v_line, rt::k(K + 7 /* {Who} */))? || rt::truthy(&v_who))));
}
static SIG__fits_the_head: rt::Sig = rt::Sig { name: "_fits_the_head", params: &["line", "who"], positional: 2, vararg: false, kwarg: false };

/// True when the knowledge base has a card for the line, which then keeps its turn.
///
/// The reply here asks about the person holding the words, which is right when nothing else can
/// answer them. When the base does answer them it is the better reply by every rule in STYLE.md -
/// it says what to do about the thing, not how the person might be feeling about it - so this
/// reading stands down and `bot/modules/answers.py` says its piece. Asked of the module that
/// owns the base rather than of a subject list here, so a card added there needs nothing added
/// here.
pub fn _the_card_keeps_its_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    let r12: Result<(), rt::Exc> = 't12: {
        let _ = rt::tr!('t12, rt::import_from(crate::modules::ID, "answers"));
        Ok(())
    };
    if let Err(e12) = r12 {
        {
            return Ok(V::Bool(false));
        }
    }
    let r13: Result<(), rt::Exc> = 't13: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t13, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_text.clone(), if rt::is_none(&v_memory) { V::dict(rt::Dict::default()) } else { v_memory.clone() }], &[])))));
        Ok(())
    };
    if let Err(e13) = r13 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_card_keeps_its_turn: rt::Sig = rt::Sig { name: "_the_card_keeps_its_turn", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// One reply that asks about the person holding somebody else's words, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_who = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_again = V::Undef;
    let mut v_lines = V::Undef;
    if !rt::truthy(&self::reads_as_somebody_elses_wish(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_card_keeps_its_turn(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o15 = v_text.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_who = self::_who_phrase(&[v_said.clone()])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_DECLARATION), "search", &[self::the_quotation(&[v_said.clone()])?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_WISH), "search", &[self::the_quotation(&[v_said.clone()])?], &[])?)) {
        v_pool = rt::b(B::list, &[rt::g(n::G_THEY_DECLARED)], &[])?;
    } else {
        v_again = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 8).clone(), v_said.clone()], &[])?));
        v_lines = if rt::truthy(&v_again) { rt::g(n::G_THEY_SAID_AGAIN) } else { rt::g(n::G_THEY_SAID) };
        v_pool = V::list({ let mut l16: Vec<V> = Vec::new();
        for x17 in rt::iter(&v_lines)? {
        let v_line = x17;
        if !rt::truthy(&self::_fits_the_head(&[v_line.clone(), v_who.clone()])?) { continue; }
        l16.push(v_line.clone());
        }
l16 });
    }
    return Ok(crate::compose::pick(&[V::list({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&v_pool)? {
    let v_line = x19;
    l18.push(rt::method(&v_line, "format", &[], &[("Who", v_who.clone())])?);
    }
l18 }), v_memory.clone(), v_said.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_QUOTED, rt::pattern(rt::k(K + 9 /* \"([^\"]{3,300})\"|\\u201c([^\\u201d]{3,300})\\u201d */), &V::Int(0))?);
    rt::gset(n::G_SAID, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G_SAID_TO_ME, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_A_WISH, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_A_DECLARATION, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_NOT_SPOKEN_TO_THEM, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_OWN_SAYING, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_OWN_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 16 /* i i'd id we we'd weve i've ive */))?], &[])?);
    rt::gset(n::G_OWN_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 17))?], &[])?);
    rt::gset(n::G_THEY_SAID, rt::k(K + 18).clone());
    rt::gset(n::G_THEY_SAID_AGAIN, rt::k(K + 19).clone());
    rt::gset(n::G_THEY_DECLARED, rt::k(K + 20).clone());
    rt::gset(n::G_ASKING_ABOUT_IT, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G_WHO, rt::pattern(rt::k(K + 22 /* \\b(my|his|her|their|our|the)\\s+([a-z][a-z'-]*)\\b */), &V::Int(2))?);
    rt::gset(n::G_the_quotation, rt::def(&SIG_the_quotation, vec![], self::the_quotation));
    rt::gset(n::G__the_one_who_said_it, rt::def(&SIG__the_one_who_said_it, vec![], self::_the_one_who_said_it));
    rt::gset(n::G__before_the_quotation, rt::def(&SIG__before_the_quotation, vec![], self::_before_the_quotation));
    rt::gset(n::G_said_by_the_person, rt::def(&SIG_said_by_the_person, vec![], self::said_by_the_person));
    rt::gset(n::G_reads_as_somebody_elses_wish, rt::def(&SIG_reads_as_somebody_elses_wish, vec![], self::reads_as_somebody_elses_wish));
    rt::gset(n::G_A_PRONOUN_HEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 23 /* he she they someone somebody everyone everybody */))?], &[])?);
    rt::gset(n::G__who_phrase, rt::def(&SIG__who_phrase, vec![], self::_who_phrase));
    rt::gset(n::G__fits_the_head, rt::def(&SIG__fits_the_head, vec![], self::_fits_the_head));
    rt::gset(n::G__the_card_keeps_its_turn, rt::def(&SIG__the_card_keeps_its_turn, vec![], self::_the_card_keeps_its_turn));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
