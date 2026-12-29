//! Generated from `bot/memory/reject.py` by tools/py2rs.py.
//!
//! They turned down the answer the bot just gave, and it owes them another one.
//!
//! "whats a good film tonight" / "nah not that one" is a conversation still going somewhere. Main
//! answers it by saying the line back - "Got it — nah not that one." - which is the coldest reply
//! there is: the three films the bot named a turn ago are still on the screen, one of them has been
//! ruled out, and the person is asking, in four words, for the next one. The same shape arrives as
//! "dont fancy it", "ive seen it", "already read that one", "not for me" and "nah not those".
//!
//! So this reads the refusal and the answer it refuses. Two rules keep it to the lines it is good
//! at:
//!
//! * the whole line has to be the refusal. Every word, once the chat-speak is taken off, has to be
//!   a word for turning something down or one of the pronouns that point at it ("that", "it",
//!   "those"). "nah just eggs and some rice" is a person saying what they have, not a refusal, and
//!   one word this module does not know sends the turn back to the rest of the bot.
//! * the answer has to have offered things to choose between, read out of the bot's own last reply
//!   the way "you pick" is (bot/memory/choice.py). A refusal of advice with no choice in it ("do i
//!   need a coat" / "not today") is not a choice to make again, and the ordinary pools answer it.
//!
//! What comes back is one of the things the bot itself offered, never a new fact: a title, a dish
//! or a price it can read off its own last reply. When the line rules the whole list out ("ive seen
//! all those") there is nothing left to hand over from it, so the reply asks the one thing that
//! lets the bot pick again - what they did like - rather than offering the same list a second time.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 362;
const K: u32 = 60595;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27811;
    pub const G_pick: u32 = 27812;
    pub const G_choice: u32 = 27813;
    pub const G_recent: u32 = 27814;
    pub const G_MEMORY_STORE: u32 = 27815;
    pub const G_FILLER: u32 = 27816;
    pub const G_NEGATION: u32 = 27817;
    pub const G_OBJECT: u32 = 27818;
    pub const G_JUDGED: u32 = 27819;
    pub const G_DONE: u32 = 27820;
    pub const G_POSSESSION: u32 = 27821;
    pub const G_A_HAVE_ALREADY: u32 = 27822;
    pub const G__I_HAVE: u32 = 27823;
    pub const G_KNOWN: u32 = 27824;
    pub const G__ASKS_THE_BOT: u32 = 27825;
    pub const G__WHOLE_LIST: u32 = 27826;
    pub const G__OFFER_NOT_A_LIST: u32 = 27827;
    pub const G_ANOTHER: u32 = 27828;
    pub const G_PICK_AGAIN: u32 = 27829;
    pub const G_ALL_OF_THEM: u32 = 27830;
    pub const G_ONE_LEFT: u32 = 27831;
    pub const G_ONE_TAKEN: u32 = 27832;
    pub const G__THE_LOT: u32 = 27833;
    pub const G_THE_MOST_A_LIST: u32 = 27834;
    pub const G__words: u32 = 27835;
    pub const G__SOMEONE_ELSE_HAS_IT: u32 = 27836;
    pub const G_refusal: u32 = 27837;
    pub const G_STOPS_ON_AN_INITIAL: u32 = 27838;
    pub const G_NAME_GOES_ON: u32 = 27839;
    pub const G__the_whole_name: u32 = 27840;
    pub const G__tidy: u32 = 27841;
    pub const G__NOT_A_NAME: u32 = 27842;
    pub const G__STEP_START: u32 = 27843;
    pub const G__CLAUSE_VERB: u32 = 27844;
    pub const G__TITLE: u32 = 27845;
    pub const G__by_title: u32 = 27846;
    pub const G__a_choice_of_things: u32 = 27847;
    pub const G_TRIED_THE_LOT: u32 = 27848;
    pub const G__the_offer_reply: u32 = 27849;
    pub const G__options: u32 = 27850;
    pub const G__NOT_A_THING_START: u32 = 27851;
    pub const G__A_REASON: u32 = 27852;
    pub const G__a_list_of_causes: u32 = 27853;
    pub const G__a_noun_phrase: u32 = 27854;
    pub const G__OR_CHOICE: u32 = 27855;
    pub const G__said_by_them: u32 = 27856;
    pub const G__offered: u32 = 27857;
    pub const G__FENCE: u32 = 27858;
    pub const G__HELD_THE_FENCE: u32 = 27859;
    pub const G_FENCED_OUT: u32 = 27860;
    pub const G__the_fence: u32 = 27861;
    pub const G__the_whole_lot: u32 = 27862;
    pub const G_offers_a_choice: u32 = 27863;
    pub const G__the_names: u32 = 27864;
    pub const G__the_lot_and_the_verb: u32 = 27865;
    pub const G_reply_for: u32 = 27866;
}


/// The line as words, chat-speak and courtesies stripped, or None when it is not a refusal.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_words = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_word = V::Undef;
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::contains(&v_low, rt::k(K + 4 /* ? */))?) {
        return Ok(V::None);
    }
    v_low = rt::method(&v_low, "strip", &[rt::k(K + 5 /* .,;:!-…  */).clone()], &[])?;
    v_low = rt::b(B::re_sub, &[rt::k(K + 6 /* \\b(?:do not|did not|does not)\\b */).clone(), rt::k(K + 7 /* dont */).clone(), v_low.clone()], &[])?;
    v_low = rt::b(B::re_sub, &[rt::k(K + 8 /* n['\\u2019]t\\b */).clone(), rt::k(K + 9 /*  not */).clone(), v_low.clone()], &[])?;
    v_words = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&rt::split(&v_low)?)? {
    let v_w = x3;
    l2.push(rt::method(&v_w, "strip", &[rt::k(K + 10 /* .,;:!- */).clone()], &[])?);
    }
l2 });
    v_words = V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&v_words)? {
    let v_w = x5;
    if !rt::truthy(&v_w) { continue; }
    l4.push(v_w.clone());
    }
l4 });
    v_kept = V::list(vec![]);
    'l7: for x6 in rt::iter(&v_words)? {
        v_word = x6;
        if (rt::eq_str(&v_word, "all") && rt::truthy(&v_kept) && rt::eq_str(&rt::index(&v_kept, &V::Int(-1))?, "at")) {
            let _ = rt::method(&v_kept, "pop", &[], &[])?;
            continue 'l7;
        }
        let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
    }
    return Ok(V::list({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&v_kept)? {
    let v_w = x9;
    if !!rt::contains(&rt::g(n::G_FILLER), &v_w)? { continue; }
    l8.push(v_w.clone());
    }
l8 }));
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line turns something down and says nothing else.
///
/// `offer` is the bot's own last reply. It is the only place a word the module does not know can
/// come from, because the thing turned down is often named rather than pointed at: "already had
/// the frittata" and "seen the others" after the bot put a frittata and a ghost story on the
/// screen. A name the offer does not contain is a line about something else - "nah just eggs and
/// some rice" is a person saying what they have - and it goes back to the rest of the bot.
pub fn refusal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_offer = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_unknown = V::Undef;
    let mut v_named = V::Undef;
    let mut v_judged = V::Undef;
    let mut v_points_at_the_whole = V::Undef;
    v_words = self::_words(&[v_text.clone()])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(7))? || rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSE_HAS_IT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_unknown = V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&v_words)? {
    let v_w = x11;
    if !!rt::contains(&rt::g(n::G_KNOWN), &v_w)? { continue; }
    l10.push(v_w.clone());
    }
l10 });
    if rt::truthy(&v_unknown) {
        v_named = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 13 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o12 = v_offer.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?;
        if (!rt::truthy(&v_named) || rt::gt(&V::int(rt::len(&v_unknown)?), &V::Int(3))? || !{ let mut r13 = true;
        'g13: for x14 in rt::iter(&v_unknown)? {
        let v_w = x14;
        if !rt::contains(&v_named, &v_w)? { r13 = false; break 'g13; }
        }
r13 }) {
            return Ok(V::Bool(false));
        }
    }
    if rt::contains(&rt::g(n::G__ASKS_THE_BOT), &rt::index(&v_words, &V::Int(0))?)? {
        return Ok(V::Bool(false));
    }
    v_judged = V::set({ let mut t15 = rt::Set::default();
    for x16 in rt::iter(&v_words)? {
    let v_w = x16;
    if !rt::contains(&rt::g(n::G_DONE), &v_w)? { continue; }
    let y15 = v_w.clone();
    rt::set_put(&mut t15, y15)?;
    }
t15 });
    if (rt::truthy(&v_judged) && rt::le(&v_judged, &rt::g(n::G_POSSESSION))? && !{ let mut r17 = false;
    'g17: for x18 in rt::iter(&v_words)? {
    let v_w = x18;
    if rt::contains(&rt::g(n::G_NEGATION), &v_w)? { r17 = true; break 'g17; }
    }
r17 } && !rt::truthy(&rt::method(&rt::g(n::G_A_HAVE_ALREADY), "search", &[rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__I_HAVE), "match", &[rt::str(&{ let o19 = v_text.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r20 = false;
    'g20: for x21 in rt::iter(&v_words)? {
    let v_w = x21;
    if (rt::contains(&rt::g(n::G_NEGATION), &v_w)? || rt::contains(&rt::g(n::G_DONE), &v_w)?) { r20 = true; break 'g20; }
    }
r20 } {
        v_points_at_the_whole = { let o24 = rt::method(&rt::g(n::G__WHOLE_LIST), "search", &[rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?], &[])?; if !rt::truthy(&o24) { o24 } else { V::Bool({ let mut r22 = true;
        'g22: for x23 in rt::iter(&v_words)? {
        let v_w = x23;
        if !rt::contains(&rt::g(n::G_OBJECT), &v_w)? { r22 = false; break 'g22; }
        }
r22 }) } };
        if !rt::truthy(&v_points_at_the_whole) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool({ let mut r25 = false;
    'g25: for x26 in rt::iter(&v_words)? {
    let v_w = x26;
    if (rt::contains(&rt::g(n::G_OBJECT), &v_w)? || rt::contains(&rt::g(n::G_JUDGED), &v_w)?) { r25 = true; break 'g25; }
    }
r25 }));
}
static SIG_refusal: rt::Sig = rt::Sig { name: "refusal", params: &["text", "offer"], positional: 2, vararg: false, kwarg: false };

/// The option, finished off when the reader cut it short on the full stop of an initial.
pub fn _the_whole_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_option = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_core = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    v_option = rt::strip(&rt::str(&{ let o27 = v_option.clone(); if rt::truthy(&o27) { o27 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G_STOPS_ON_AN_INITIAL), "search", &[v_option.clone()], &[])?) {
        return Ok(v_option.clone());
    }
    v_core = rt::method(&rt::index(&rt::split(&v_option)?, &V::Int(-1))?, "rstrip", &[rt::k(K + 14 /* . */).clone()], &[])?;
    v_found = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 15 /* \\b */), &rt::b(B::re_escape, &[v_core.clone()], &[])?)?, &rt::getattr(&rt::g(n::G_NAME_GOES_ON), "pattern")?)?, v_reply.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(v_option.clone());
    }
    v_rest = rt::method(&rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?, "rstrip", &[rt::k(K + 14 /* . */).clone()], &[])?;
    return Ok(rt::add(&rt::add(&if rt::truthy(&rt::method(&v_option, "endswith", &[rt::k(K + 14 /* . */).clone()], &[])?) { v_option.clone() } else { rt::add(&v_option, rt::k(K + 14 /* . */))? }, rt::k(K + 0 /*   */))?, &v_rest)?);
}
static SIG__the_whole_name: rt::Sig = rt::Sig { name: "_the_whole_name", params: &["option", "reply"], positional: 2, vararg: false, kwarg: false };

/// One option as it can be said back: the name, without a note the reader cut in half.
///
/// The italics reader takes a short tail after a title as the bot's note on it ("*Knives Out*
/// for a clever whodunnit") and keeps it, which reads well. A bracketed note arrives cut off at
/// the comma inside it ("The Thursday Murder Club (funny"), and half a bracket is worse than no
/// note at all.
///
/// A figure is not a thing to choose: "6 minutes for a runny yolk, 7 for jammy, 9 to 10 for
/// hard boiled" is one answer with times in it, and the answer to "not that" after a boiled
/// egg was never "7 for jammy".
pub fn _tidy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_option = a[0].clone();
    let mut v_words = V::Undef;
    v_option = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 16 /* \\s*\\([^)]*$ */).clone(), rt::k(K + 1 /*  */).clone(), rt::str(&{ let o28 = v_option.clone(); if rt::truthy(&o28) { o28 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)?;
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 17 /* ^(?:\\d|[£$€]\\s*\\d) */).clone(), v_option.clone()], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_option = rt::b(B::re_sub, &[rt::k(K + 18 /* ^(A|An|The) (?=[a-z]) */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::lower(&rt::method(&v_m, "group", &[V::Int(1)], &[])?)?)
}) }, v_option.clone()], &[])?;
    if !(rt::lt(&V::Int(2), &V::int(rt::len(&v_option)?))? && rt::le(&V::int(rt::len(&rt::split(&v_option)?)?), &V::Int(10))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_words = rt::split(&rt::lower(&v_option)?)?;
    if (rt::contains(&rt::g(n::G__STEP_START), &rt::index(&v_words, &V::Int(0))?)? || { let mut r29 = false;
    'g29: for x30 in rt::iter(&rt::slice(&v_words, &V::Int(1), &V::Int(3), &V::None)?)? {
    let v_w = x30;
    if rt::contains(&rt::g(n::G__CLAUSE_VERB), &v_w)? { r29 = true; break 'g29; }
    }
r29 }) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_option.clone());
}
static SIG__tidy: rt::Sig = rt::Sig { name: "_tidy", params: &["option"], positional: 1, vararg: false, kwarg: false };

/// The reply's titles, in the order it gave them, each with its note when that survived.
///
/// bot/memory/choice.py drops an option whose note is a clause of its own: "*Arrival* if you'd
/// rather think" is not a way of saying "Arrival", so the third film of three never reaches the
/// list, and two refusals then run the offer out instead of naming it. The title is the thing to
/// choose whatever the note after it says, so a title the reader dropped comes back as itself -
/// a bare "Arrival" is what a friend would say.
pub fn _by_title(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_titles = a[0].clone();
    let mut v_options = a[1].clone();
    let mut v_ordered = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_title = V::Undef;
    let mut v_low = V::Undef;
    let mut v_said = V::Undef;
    let mut v_rest = V::Undef;
    if rt::lt(&V::int(rt::len(&v_titles)?), &V::Int(2))? {
        return Ok(v_options.clone());
    }
    let p31_0 = V::list(vec![]);
    let p31_1 = rt::b(B::set, &[], &[])?;
    v_ordered = p31_0;
    v_seen = p31_1;
    'l33: for x32 in rt::iter(&v_titles)? {
        v_title = x32;
        v_low = rt::lower(&v_title)?;
        v_said = 'n34: {         for x35 in rt::iter(&v_options)? {
        let v_o = x35;
        if !rt::truthy(&rt::method(&rt::lower(&v_o)?, "startswith", &[v_low.clone()], &[])?) { continue; }
        break 'n34 v_o.clone();
        }
rt::k(K + 1 /*  */).clone() };
        if (rt::truthy(&v_said) && !rt::eq(&rt::lower(&v_said)?, &v_low)) {
            v_rest = rt::strip(&rt::slice(&v_said, &V::int(rt::len(&v_title)?), &V::None, &V::None)?)?;
            if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 19 /* ^(?:,|or\\b|and\\b|\\*) */).clone(), v_rest.clone(), V::Int(2)], &[])?) {
                v_said = rt::strip(&rt::slice(&v_said, &V::None, &V::int(rt::len(&v_title)?), &V::None)?)?;
            }
        }
        if !rt::truthy(&v_said) {
            v_said = 'n36: {             for x37 in rt::iter(&v_options)? {
            let v_o = x37;
            if !rt::contains(&rt::lower(&v_o)?, &v_low)? { continue; }
            break 'n36 v_o.clone();
            }
rt::k(K + 1 /*  */).clone() };
        }
        v_said = { let o38 = v_said.clone(); if rt::truthy(&o38) { o38 } else { v_title.clone() } };
        if rt::contains(&v_seen, &rt::lower(&v_said)?)? {
            continue 'l33;
        }
        let _ = rt::method(&v_seen, "add", &[rt::lower(&v_said)?], &[])?;
        let _ = rt::method(&v_ordered, "append", &[v_said.clone()], &[])?;
    }
    return Ok(if rt::ge(&V::int(rt::len(&v_ordered)?), &V::Int(2))? { v_ordered.clone() } else { v_options.clone() });
}
static SIG__by_title: rt::Sig = rt::Sig { name: "_by_title", params: &["titles", "options"], positional: 2, vararg: false, kwarg: false };

/// True when the reply put things up to choose between, not advice with a list in it.
///
/// A reply can read as a list to `choice.options_in` without offering a choice: the nail-biting
/// answer ends "give that hand something else to do: a ring to twist, a pen, a stress ball",
/// and a person who says "ive tried everything" after it was told "Fair enough, none of those
/// then. What did you enjoy last? I'll pick something in that vein." - the wording for a
/// shortlist of films. Those three are steps of the advice, not things to pick one of. A real
/// shortlist says "or" ("... a frittata in 20, or a salmon traybake") or stars its titles.
pub fn _a_choice_of_things(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    v_reply = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o39 = v_reply.clone(); if rt::truthy(&o39) { o39 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    return Ok(V::Bool((rt::ge(&V::int(rt::len(&V::set({ let mut t40 = rt::Set::default();
    for x41 in rt::iter(&rt::method(&rt::g(n::G__TITLE), "findall", &[v_reply.clone()], &[])?)? {
    let v_title = x41;
    let y40 = rt::lower(&v_title)?;
    rt::set_put(&mut t40, y40)?;
    }
t40 }))?), &V::Int(2))? || rt::truthy(&rt::method(&rt::g(n::G__OR_CHOICE), "search", &[v_reply.clone()], &[])?))));
}
static SIG__a_choice_of_things: rt::Sig = rt::Sig { name: "_a_choice_of_things", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The bot's own reply that put things up to choose between, or "".
///
/// The refusal can be two turns after the offer ("nah not that one" / "nah not that either"),
/// so the reply that counts as the offer is found the same way `_offered` finds it, not taken
/// from the last turn alone.
pub fn _the_offer_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_reply = V::Undef;
    'l43: for x42 in rt::iter(&rt::b(B::reversed, &[crate::memory::recent(&[v_memory.clone(), V::Int(4)])?], &[])?)? {
        v_turn = x42;
        v_reply = rt::str(&{ let o44 = rt::get(&{ let o46 = v_turn.clone(); if rt::truthy(&o46) { o46 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* bot */))?; if rt::truthy(&o44) { o44 } else { rt::k(K + 1 /*  */).clone() } });
        if (rt::truthy(&v_reply) && rt::ge(&V::int(rt::len(&self::_options(&[v_reply.clone()])?)?), &V::Int(2))?) {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_offer_reply: rt::Sig = rt::Sig { name: "_the_offer_reply", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The things one reply offered to choose between, or [] when it offered no choice.
pub fn _options(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_titles = V::Undef;
    let mut v_options = V::Undef;
    let mut v_known = V::Undef;
    let mut v_short = V::Undef;
    v_reply = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o47 = v_reply.clone(); if rt::truthy(&o47) { o47 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_reply) || rt::truthy(&rt::method(&rt::g(n::G__OFFER_NOT_A_LIST), "search", &[v_reply.clone()], &[])?)) {
        return Ok(V::list(vec![]));
    }
    v_titles = V::list({ let mut l48: Vec<V> = Vec::new();
    for x49 in rt::iter(&rt::method(&rt::g(n::G__TITLE), "findall", &[v_reply.clone()], &[])?)? {
    let v_t = x49;
    l48.push(self::_tidy(&[v_t.clone()])?);
    }
l48 });
    v_titles = V::list({ let mut l50: Vec<V> = Vec::new();
    for x51 in rt::iter(&v_titles)? {
    let v_t = x51;
    if !(rt::truthy(&v_t) && !rt::truthy(&rt::method(&rt::g(n::G__NOT_A_NAME), "search", &[v_t.clone()], &[])?)) { continue; }
    l50.push(v_t.clone());
    }
l50 });
    v_options = V::list({ let mut l52: Vec<V> = Vec::new();
    for x53 in rt::iter(&crate::memory::choice::options_in(&[v_reply.clone()])?)? {
    let v_o = x53;
    l52.push(self::_tidy(&[self::_the_whole_name(&[v_o.clone(), v_reply.clone()])?])?);
    }
l52 });
    v_options = V::list({ let mut l54: Vec<V> = Vec::new();
    for x55 in rt::iter(&v_options)? {
    let v_o = x55;
    if !(rt::truthy(&v_o) && !rt::truthy(&rt::method(&rt::g(n::G__NOT_A_NAME), "search", &[v_o.clone()], &[])?)) { continue; }
    l54.push(v_o.clone());
    }
l54 });
    v_options = self::_by_title(&[v_titles.clone(), v_options.clone()])?;
    v_known = V::set({ let mut t56 = rt::Set::default();
    for x57 in rt::iter(&v_titles)? {
    let v_t = x57;
    let y56 = rt::lower(&v_t)?;
    rt::set_put(&mut t56, y56)?;
    }
t56 });
    v_options = V::list({ let mut l58: Vec<V> = Vec::new();
    for x59 in rt::iter(&v_options)? {
    let v_o = x59;
    if !(rt::gt(&V::int(rt::len(&rt::split(&v_o)?)?), &V::Int(1))? || rt::contains(&v_known, &rt::lower(&v_o)?)?) { continue; }
    l58.push(v_o.clone());
    }
l58 });
    v_short = V::list({ let mut l60: Vec<V> = Vec::new();
    for x61 in rt::iter(&v_options)? {
    let v_o = x61;
    if !rt::le(&V::int(rt::len(&rt::split(&v_o)?)?), &V::Int(8))? { continue; }
    l60.push(v_o.clone());
    }
l60 });
    v_options = { let o62 = v_short.clone(); if rt::truthy(&o62) { o62 } else { v_options.clone() } };
    if rt::lt(&V::int(rt::len(&v_options)?), &V::Int(2))? {
        return Ok(V::list(vec![]));
    }
    if (rt::lt(&V::int(rt::len(&v_titles)?), &V::Int(2))? && !rt::truthy(&rt::method(&rt::g(n::G__OR_CHOICE), "search", &[v_reply.clone()], &[])?)) {
        if !(rt::contains(&v_reply, rt::k(K + 21 /* : */))? && rt::ge(&V::int(rt::len(&v_options)?), &V::Int(3))? && { let mut r63 = true;
        'g63: for x64 in rt::iter(&v_options)? {
        let v_o = x64;
        if !rt::truthy(&self::_a_noun_phrase(&[v_o.clone()])?) { r63 = false; break 'g63; }
        }
r63 }) {
            return Ok(V::list(vec![]));
        }
    }
    if rt::truthy(&self::_a_list_of_causes(&[v_reply.clone(), v_options.clone()])?) {
        return Ok(V::list(vec![]));
    }
    return Ok(v_options.clone());
}
static SIG__options: rt::Sig = rt::Sig { name: "_options", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the "or" list the options came from is a reason rather than an offer.
///
/// Only the sentence the option sits in is read, and only the words in front of it: a genuine
/// offer explains itself afterwards ("Saturday market, or the library if it rains"), which is the
/// opposite order and stays an offer.
pub fn _a_list_of_causes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_options = a[1].clone();
    let mut v_flat = V::Undef;
    let mut v_option = V::Undef;
    let mut v_at = V::Undef;
    let mut v_before = V::Undef;
    let mut v_stop = V::Undef;
    let mut v_cut = V::Undef;
    v_flat = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o65 = v_reply.clone(); if rt::truthy(&o65) { o65 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    'l67: for x66 in rt::iter(&v_options)? {
        v_option = x66;
        v_at = rt::method(&rt::lower(&v_flat)?, "find", &[rt::lower(&rt::str(&v_option))?], &[])?;
        if rt::lt(&v_at, &V::Int(0))? {
            continue 'l67;
        }
        v_before = rt::slice(&v_flat, &V::None, &v_at, &V::None)?;
        'l69: for x68 in rt::iter(rt::k(K + 22))? {
            v_stop = x68;
            v_cut = rt::method(&v_before, "rfind", &[v_stop.clone()], &[])?;
            if rt::gt(&v_cut, &V::Int(0))? {
                v_before = rt::slice(&v_before, &rt::add(&v_cut, &V::int(rt::len(&v_stop)?))?, &V::None, &V::None)?;
            }
        }
        if rt::truthy(&rt::method(&rt::g(n::G__A_REASON), "search", &[v_before.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_list_of_causes: rt::Sig = rt::Sig { name: "_a_list_of_causes", params: &["reply", "options"], positional: 2, vararg: false, kwarg: false };

/// True when an option reads as the name of a thing rather than a piece of a sentence.
pub fn _a_noun_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_option = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::lower(&rt::str(&{ let o70 = v_option.clone(); if rt::truthy(&o70) { o70 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    return Ok(V::Bool((rt::truthy(&v_words) && !rt::contains(&rt::g(n::G__NOT_A_THING_START), &rt::index(&v_words, &V::Int(0))?)?)));
}
static SIG__a_noun_phrase: rt::Sig = rt::Sig { name: "_a_noun_phrase", params: &["option"], positional: 1, vararg: false, kwarg: false };

/// True when the person's own line says every word of `option`.
///
/// A time after a dish is how long it takes, not part of its name: the offer says "Quick: tuna
/// pasta in 15, a frittata in 20", and a person who says "already had the frittata" has named
/// the frittata. The time stays in the line the module writes, because "how about a frittata in
/// 20?" is the useful form and "how about a frittata?" loses how long it takes.
pub fn _said_by_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_option = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_every_word = V::Undef;
    let mut v_name = V::Undef;
    v_option = rt::b(B::re_sub, &[rt::k(K + 23 /* \\s+in\\s+\\d+\\s*(?:minutes?|mins?|min)?\\s*$ */).clone(), rt::k(K + 1 /*  */).clone(), rt::str(&{ let o71 = v_option.clone(); if rt::truthy(&o71) { o71 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
    v_said = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 13 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o72 = v_text.clone(); if rt::truthy(&o72) { o72 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?;
    v_every_word = { static SIG: rt::Sig = rt::Sig { name: "every_word", params: &["name"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l73: Vec<V> = Vec::new();
    for x74 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 13 /* [a-z']+ */).clone(), rt::lower(&v_name)?], &[])?)? {
    let v_w = x74;
    if !!rt::contains(rt::k(K + 24), &v_w)? { continue; }
    l73.push(v_w.clone());
    }
l73 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r77 = true;
    'g77: for x78 in rt::iter(&v_words)? {
    let v_w = x78;
    if !rt::contains(&v_said, &v_w)? { r77 = false; break 'g77; }
    }
r77 })));
}) };
    if rt::truthy(&rt::call(&v_every_word.clone(), &[v_option.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_name = rt::index(&rt::b(B::re_split, &[rt::k(K + 25 /* \\s+(?:for|if|which|when|that|to|in|about)\\s+ */).clone(), v_option.clone()], &[("maxsplit", V::Int(1))])?, &V::Int(0))?;
    return Ok({ let o79 = V::Bool(rt::gt(&V::int(rt::len(&rt::split(&v_name)?)?), &V::Int(1))?); if !rt::truthy(&o79) { o79 } else { rt::call(&v_every_word.clone(), &[v_name.clone()], &[])? } });
}
static SIG__said_by_them: rt::Sig = rt::Sig { name: "_said_by_them", params: &["option", "text"], positional: 2, vararg: false, kwarg: false };

/// The offer the refusal is about, as the options of it the bot has not named again.
///
/// A second refusal ("then *Knives Out*" / "nah not that one either") is about the same offer
/// as the first, so the search walks back over the replies this module itself wrote - the ones
/// that hand over another option and name no list - and stops at any other reply. Options the
/// bot has already handed over are taken out, so the third refusal gets the third film and a
/// fourth gets the question that lets the bot pick again. None when no reply in reach offered
/// a choice, which is the whole of the difference between "not my answer" and "not my line".
pub fn _offered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_start = V::Undef;
    let mut v_index = V::Undef;
    let mut v_left = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_named = V::Undef;
    v_turns = V::list({ let mut l80: Vec<V> = Vec::new();
    for x81 in rt::iter(&crate::memory::recent(&[v_memory.clone(), V::Int(4)])?)? {
    let v_turn = x81;
    l80.push(if rt::isa(&v_turn, &[B::dict]) { v_turn.clone() } else { V::dict(rt::Dict::default()) });
    }
l80 });
    v_start = V::None;
    'l84: for x83 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x83;
        if rt::ge(&V::int(rt::len(&self::_options(&[{ let o85 = rt::get(&rt::index(&v_turns, &v_index)?, rt::k(K + 20 /* bot */))?; if rt::truthy(&o85) { o85 } else { rt::k(K + 1 /*  */).clone() } }])?)?), &V::Int(2))? {
            v_start = v_index.clone();
            break 'l84;
        }
    }
    if rt::is_none(&v_start) {
        return Ok(V::None);
    }
    if { let mut r86 = false;
    'g86: for x87 in rt::iter(&rt::slice(&v_turns, &rt::add(&v_start, &V::Int(1))?, &V::None, &V::None)?)? {
    let v_turn = x87;
    if !rt::eq(&rt::str(&{ let o88 = rt::get(&v_turn, rt::k(K + 26 /* module */))?; if rt::truthy(&o88) { o88 } else { rt::k(K + 1 /*  */).clone() } }), &rt::g(n::G_MEMORY_STORE)) { r86 = true; break 'g86; }
    }
r86 } {
        return Ok(V::None);
    }
    v_left = rt::b(B::list, &[self::_options(&[{ let o89 = rt::get(&rt::index(&v_turns, &v_start)?, rt::k(K + 20 /* bot */))?; if rt::truthy(&o89) { o89 } else { rt::k(K + 1 /*  */).clone() } }])?], &[])?;
    'l91: for x90 in rt::iter(&rt::slice(&v_turns, &rt::add(&v_start, &V::Int(1))?, &V::None, &V::None)?)? {
        v_turn = x90;
        v_line = rt::str(&{ let o92 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o92) { o92 } else { rt::k(K + 1 /*  */).clone() } });
        v_named = V::list({ let mut l93: Vec<V> = Vec::new();
        for x94 in rt::iter(&v_left)? {
        let v_option = x94;
        if !rt::truthy(&self::_said_by_them(&[v_option.clone(), v_line.clone()])?) { continue; }
        l93.push(v_option.clone());
        }
l93 });
        v_left = if rt::truthy(&v_named) { V::list({ let mut l95: Vec<V> = Vec::new();
        for x96 in rt::iter(&v_left)? {
        let v_option = x96;
        if !!rt::contains(&v_named, &v_option)? { continue; }
        l95.push(v_option.clone());
        }
l95 }) } else { rt::slice(&v_left, &V::Int(1), &V::None, &V::None)? };
    }
    return Ok(v_left.clone());
}
static SIG__offered: rt::Sig = rt::Sig { name: "_offered", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The thing the person ruled out in the request, when the offer that came back ignored it.
///
/// `i fancy a film but not a scary one` is a request with a fence in it, and the film entry
/// answered with the list of scares ("For a proper scare: Get Out, A Quiet Place, Hereditary").
/// Every later turn-down then walked that same list - "then Get Out?", "how about Hereditary?" -
/// so the fence cannot be read one title at a time: the offer's own lead-in is matched against
/// the word the person ruled out, and the whole list stands down.
pub fn _the_fence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_offer = V::Undef;
    let mut v_options = V::Undef;
    let mut v_request = V::Undef;
    let mut v_index = V::Undef;
    let mut v_ruled_out = V::Undef;
    let mut v_started = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_words = V::Undef;
    let mut v_fence = V::Undef;
    let mut v_word = V::Undef;
    v_turns = V::list({ let mut l97: Vec<V> = Vec::new();
    for x98 in rt::iter(&crate::memory::recent(&[v_memory.clone(), V::Int(3)])?)? {
    let v_turn = x98;
    l97.push(if rt::isa(&v_turn, &[B::dict]) { v_turn.clone() } else { V::dict(rt::Dict::default()) });
    }
l97 });
    let p100_0 = rt::k(K + 1 /*  */).clone();
    let p100_1 = V::list(vec![]);
    let p100_2 = rt::k(K + 1 /*  */).clone();
    v_offer = p100_0;
    v_options = p100_1;
    v_request = p100_2;
    let mut else102 = true;
    'l102: for x101 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x101;
        v_offer = rt::str(&{ let o103 = rt::get(&rt::index(&v_turns, &v_index)?, rt::k(K + 20 /* bot */))?; if rt::truthy(&o103) { o103 } else { rt::k(K + 1 /*  */).clone() } });
        v_options = self::_options(&[v_offer.clone()])?;
        if rt::ge(&V::int(rt::len(&v_options)?), &V::Int(2))? {
            v_request = rt::str(&{ let o104 = rt::get(&rt::index(&v_turns, &v_index)?, rt::k(K + 27 /* user */))?; if rt::truthy(&o104) { o104 } else { rt::k(K + 1 /*  */).clone() } });
            else102 = false;
            break 'l102;
        }
    }
    if else102 {
        return Ok(V::None);
    }
    v_ruled_out = V::list({ let mut l105: Vec<V> = Vec::new();
    for x106 in rt::iter(&rt::method(&rt::g(n::G__FENCE), "findall", &[v_request.clone()], &[])?)? {
    let v_word = x106;
    if !!rt::contains(&rt::g(n::G_KNOWN), &v_word)? { continue; }
    l105.push(v_word.clone());
    }
l105 });
    if !rt::truthy(&v_ruled_out) {
        return Ok(V::None);
    }
    v_started = V::list({ let mut l107: Vec<V> = Vec::new();
    for x108 in rt::iter(&v_options)? {
    let v_option = x108;
    if !rt::gt(&rt::method(&v_offer, "find", &[v_option.clone()], &[])?, &V::Int(0))? { continue; }
    l107.push(rt::method(&v_offer, "find", &[v_option.clone()], &[])?);
    }
l107 });
    v_lead = if rt::truthy(&v_started) { rt::slice(&v_offer, &V::None, &rt::b(B::min, &[v_started.clone()], &[])?, &V::None)? } else { rt::slice(&v_offer, &V::None, &V::Int(80), &V::None)? };
    if rt::truthy(&rt::method(&rt::g(n::G__HELD_THE_FENCE), "search", &[v_lead.clone()], &[])?) {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l109: Vec<V> = Vec::new();
    for x110 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 13 /* [a-z']+ */).clone(), rt::lower(&v_lead)?], &[])?)? {
    let v_word = x110;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? { continue; }
    l109.push(v_word.clone());
    }
l109 });
    'l112: for x111 in rt::iter(&v_ruled_out)? {
        v_fence = x111;
        'l114: for x113 in rt::iter(&v_words)? {
            v_word = x113;
            if rt::eq(&rt::slice(&v_word, &V::None, &V::Int(4), &V::None)?, &rt::slice(&v_fence, &V::None, &V::Int(4), &V::None)?) {
                return Ok(v_fence.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_fence: rt::Sig = rt::Sig { name: "_the_fence", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// "both" or "all three", for however many of them are still on the table.
pub fn _the_whole_lot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_count = V::Undef;
    v_count = V::int(rt::len(&{ let o115 = v_options.clone(); if rt::truthy(&o115) { o115 } else { V::list(vec![]) } })?);
    if rt::eq(&v_count, &V::Int(2)) {
        return Ok(rt::k(K + 28 /* both */).clone());
    }
    return Ok(rt::add(rt::k(K + 29 /* all  */), &rt::method(&{ let mut d116 = rt::Dict::default();
rt::dict_put(&mut d116, V::Int(3), rt::k(K + 30 /* three */).clone())?;
rt::dict_put(&mut d116, V::Int(4), rt::k(K + 31 /* four */).clone())?;
rt::dict_put(&mut d116, V::Int(5), rt::k(K + 32 /* five */).clone())?;
V::dict(d116) }, "get", &[v_count.clone(), rt::k(K + 33 /* of them */).clone()], &[])?)?);
}
static SIG__the_whole_lot: rt::Sig = rt::Sig { name: "_the_whole_lot", params: &["options"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last reply put two or more things up to choose between.
///
/// A line that says the whole lot means something different either side of this: after three
/// films "ive tried them all" says the list is out, and after a paragraph of advice it is a
/// report that they have done what the advice said. The reader of the report asks this before
/// it reads the line. A reply whose list is not a choice at all (`_a_choice_of_things`) is a
/// paragraph of advice: the nail-biting answer's "give that hand something else to do: a ring
/// to twist, a pen, a stress ball" was read as a shortlist, so "ive tried everything" after it
/// was answered as a list refused rather than as a report on the advice.
pub fn offers_a_choice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reply = V::Undef;
    if rt::lt(&V::int(rt::len(&{ let o117 = self::_offered(&[v_memory.clone()])?; if rt::truthy(&o117) { o117 } else { V::list(vec![]) } })?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    v_reply = self::_the_offer_reply(&[v_memory.clone()])?;
    return Ok(if rt::truthy(&v_reply) { self::_a_choice_of_things(&[v_reply.clone()])? } else { V::Bool(false) });
}
static SIG_offers_a_choice: rt::Sig = rt::Sig { name: "offers_a_choice", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The options as one list read aloud: "a, b and c".
pub fn _the_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_said = V::Undef;
    v_said = V::list({ let mut l118: Vec<V> = Vec::new();
    for x119 in rt::iter(&v_options)? {
    let v_o = x119;
    if !rt::truthy(&v_o) { continue; }
    l118.push(rt::str(&v_o));
    }
l118 });
    if rt::lt(&V::int(rt::len(&v_said)?), &V::Int(2))? {
        return Ok(if rt::truthy(&v_said) { rt::index(&v_said, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() });
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 34 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 35 /*  and  */))?, &rt::index(&v_said, &V::Int(-1))?)?);
}
static SIG__the_names: rt::Sig = rt::Sig { name: "_the_names", params: &["options"], positional: 1, vararg: false, kwarg: false };

/// (had the lot, wants the lot) for one line, read off the word that means all of it.
///
/// "them all please" and "all of them" carry no word for having had them, so they are a person
/// taking the lot. "ive read them all" and "seen them all" carry the had-it verb and are a
/// refusal of the whole list. A line with neither ("none of those", "not that one") points at
/// the list rather than covering it, and is the turn-down the pool below is for.
pub fn _the_lot_and_the_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_the_lot = V::Undef;
    v_the_lot = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__THE_LOT), "search", &[rt::method(rt::k(K + 0 /*   */), "join", &[v_lines.clone()], &[])?], &[])?));
    return Ok(V::tuple(vec![{ let o122 = v_the_lot.clone(); if !rt::truthy(&o122) { o122 } else { V::Bool({ let mut r120 = false;
    'g120: for x121 in rt::iter(&v_lines)? {
    let v_w = x121;
    if rt::contains(&rt::g(n::G_DONE), &v_w)? { r120 = true; break 'g120; }
    }
r120 }) } }, v_the_lot.clone()]));
}
static SIG__the_lot_and_the_verb: rt::Sig = rt::Sig { name: "_the_lot_and_the_verb", params: &["lines"], positional: 1, vararg: false, kwarg: false };

/// Another of the options the bot just offered, or a question that lets it pick again.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_answer = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_offered = V::Undef;
    let mut v_fence = V::Undef;
    let mut v_said = V::Undef;
    let mut v_left = V::Undef;
    let mut v_named_by_them = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_had_them_all = V::Undef;
    let mut v_wants_them_all = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_which = V::Undef;
    let mut v_names = V::Undef;
    let mut v_option = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_answer = rt::k(K + 1 /*  */).clone();
    'l124: for x123 in rt::iter(&rt::b(B::reversed, &[crate::memory::recent(&[v_memory.clone(), V::Int(2)])?], &[])?)? {
        v_turn = x123;
        v_answer = rt::str(&{ let o125 = rt::get(&{ let o127 = v_turn.clone(); if rt::truthy(&o127) { o127 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* bot */))?; if rt::truthy(&o125) { o125 } else { rt::k(K + 1 /*  */).clone() } });
        if rt::truthy(&v_answer) {
            break 'l124;
        }
    }
    if !rt::truthy(&self::refusal(&[v_text.clone(), v_answer.clone()])?) {
        return Ok(V::None);
    }
    v_offered = self::_offered(&[v_memory.clone()])?;
    if rt::is_none(&v_offered) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_TRIED_THE_LOT), "search", &[rt::str(&v_text)], &[])?) && !rt::truthy(&self::_a_choice_of_things(&[self::_the_offer_reply(&[v_memory.clone()])?])?)) {
        return Ok(V::None);
    }
    v_fence = self::_the_fence(&[v_memory.clone()])?;
    if rt::truthy(&v_fence) {
        v_said = rt::method(&crate::compose::pick(&[rt::g(n::G_FENCED_OUT), v_memory.clone(), rt::str(&v_text)])?, "format", &[], &[("kind", v_fence.clone())])?;
        return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
    }
    v_left = rt::b(B::list, &[v_offered.clone()], &[])?;
    v_named_by_them = V::list({ let mut l128: Vec<V> = Vec::new();
    for x129 in rt::iter(&v_left)? {
    let v_o = x129;
    if !rt::truthy(&self::_said_by_them(&[v_o.clone(), v_text.clone()])?) { continue; }
    l128.push(v_o.clone());
    }
l128 });
    v_left = if rt::truthy(&v_named_by_them) { V::list({ let mut l130: Vec<V> = Vec::new();
    for x131 in rt::iter(&v_left)? {
    let v_o = x131;
    if !!rt::contains(&v_named_by_them, &v_o)? { continue; }
    l130.push(v_o.clone());
    }
l130 }) } else { rt::slice(&v_left, &V::Int(1), &V::None, &V::None)? };
    v_lines = self::_words(&[v_text.clone()])?;
    let w133 = self::_the_lot_and_the_verb(&[{ let o132 = v_lines.clone(); if rt::truthy(&o132) { o132 } else { V::list(vec![]) } }])?;
    let u133 = rt::unpack(&w133, 2)?;
    v_had_them_all = u133[0].clone();
    v_wants_them_all = u133[1].clone();
    if rt::gt(&V::int(rt::len(&v_offered)?), &rt::g(n::G_THE_MOST_A_LIST))? {
        let q134 = V::Bool(false);
        v_had_them_all = q134.clone();
        v_wants_them_all = q134.clone();
    }
    if rt::lt(&V::int(rt::len(&v_offered)?), &V::Int(2))? {
        if (rt::truthy(&v_had_them_all) || !(rt::truthy(&v_left) || rt::truthy(&v_wants_them_all))) {
            return Ok(crate::compose::pick(&[rt::g(n::G_PICK_AGAIN), v_memory.clone(), rt::str(&v_text)])?);
        }
        v_pool = if rt::truthy(&v_wants_them_all) { rt::g(n::G_ONE_TAKEN) } else { rt::g(n::G_ONE_LEFT) };
        v_said = rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), rt::str(&v_text)])?, "format", &[], &[("option", rt::index(&{ let o135 = v_left.clone(); if rt::truthy(&o135) { o135 } else { v_offered.clone() } }, &V::Int(0))?)])?;
        return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
    }
    let p136_0 = self::_the_whole_lot(&[v_offered.clone()])?;
    let p136_1 = self::_the_names(&[v_offered.clone()])?;
    v_which = p136_0;
    v_names = p136_1;
    if rt::truthy(&v_had_them_all) {
        return Ok(crate::compose::pick(&[rt::g(n::G_PICK_AGAIN), v_memory.clone(), rt::str(&v_text)])?);
    }
    if rt::truthy(&v_wants_them_all) {
        v_said = rt::method(&crate::compose::pick(&[rt::g(n::G_ALL_OF_THEM), v_memory.clone(), rt::str(&v_text)])?, "format", &[], &[("which", v_which.clone()), ("names", v_names.clone())])?;
        return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
    }
    if (!rt::truthy(&v_left) || (rt::truthy(&v_lines) && rt::truthy(&rt::method(&rt::g(n::G__WHOLE_LIST), "search", &[rt::method(rt::k(K + 0 /*   */), "join", &[v_lines.clone()], &[])?], &[])?))) {
        return Ok(crate::compose::pick(&[rt::g(n::G_PICK_AGAIN), v_memory.clone(), rt::str(&v_text)])?);
    }
    v_option = rt::index(&v_left, &V::Int(0))?;
    v_said = rt::method(&crate::compose::pick(&[rt::g(n::G_ANOTHER), v_memory.clone(), rt::str(&v_text)])?, "format", &[], &[("option", v_option.clone())])?;
    return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_choice, rt::import_from(crate::memory::ID, "choice")?);
    rt::gset(n::G_recent, rt::import_from(crate::memory::ID, "recent")?);
    rt::gset(n::G_MEMORY_STORE, rt::k(K + 36 /* memory_store */).clone());
    rt::gset(n::G_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 37))?], &[])?);
    rt::gset(n::G_NEGATION, rt::b(B::frozenset, &[rt::split(rt::k(K + 38))?], &[])?);
    rt::gset(n::G_OBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 39))?], &[])?);
    rt::gset(n::G_JUDGED, rt::b(B::frozenset, &[rt::split(rt::k(K + 40))?], &[])?);
    rt::gset(n::G_DONE, rt::b(B::frozenset, &[rt::split(rt::k(K + 41 /* seen saw watched read tried had ate eaten got heard done */))?], &[])?);
    rt::gset(n::G_POSSESSION, rt::b(B::frozenset, &[rt::k(K + 42).clone()], &[])?);
    rt::gset(n::G_A_HAVE_ALREADY, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G__I_HAVE, rt::pattern(rt::k(K + 44 /* ^\\s*(?:i\\s+have|ive|i\\s+got|we\\s+have|weve|we\\s+got)\\b */), &V::Int(2))?);
    rt::gset(n::G_KNOWN, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_FILLER, "FILLER")?, &rt::g_checked(n::G_NEGATION, "NEGATION")?)?, &rt::g_checked(n::G_OBJECT, "OBJECT")?)?, &rt::g_checked(n::G_JUDGED, "JUDGED")?)?, &rt::g_checked(n::G_DONE, "DONE")?)?);
    rt::gset(n::G__ASKS_THE_BOT, rt::b(B::frozenset, &[rt::split(rt::k(K + 45))?], &[])?);
    rt::gset(n::G__WHOLE_LIST, rt::pattern(rt::k(K + 46), &V::Int(2))?);
    rt::gset(n::G__OFFER_NOT_A_LIST, rt::pattern(rt::k(K + 47 /* \\?\\s*$ */), &V::Int(0))?);
    rt::gset(n::G_ANOTHER, rt::k(K + 48).clone());
    rt::gset(n::G_PICK_AGAIN, rt::k(K + 49).clone());
    rt::gset(n::G_ALL_OF_THEM, rt::k(K + 50).clone());
    rt::gset(n::G_ONE_LEFT, rt::k(K + 51).clone());
    rt::gset(n::G_ONE_TAKEN, rt::k(K + 52).clone());
    rt::gset(n::G__THE_LOT, rt::pattern(rt::k(K + 53 /* \\b(?:all|every|everything|both)\\b */), &V::Int(2))?);
    rt::gset(n::G_THE_MOST_A_LIST, V::Int(5));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__SOMEONE_ELSE_HAS_IT, rt::pattern(rt::k(K + 54), &V::Int(2))?);
    rt::gset(n::G_refusal, rt::def(&SIG_refusal, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::refusal));
    rt::gset(n::G_STOPS_ON_AN_INITIAL, rt::pattern(rt::k(K + 55 /* (?:^|\\s)[A-Z]\\.?$ */), &V::Int(0))?);
    rt::gset(n::G_NAME_GOES_ON, rt::pattern(rt::k(K + 56), &V::Int(0))?);
    rt::gset(n::G__the_whole_name, rt::def(&SIG__the_whole_name, vec![], self::_the_whole_name));
    rt::gset(n::G__tidy, rt::def(&SIG__tidy, vec![], self::_tidy));
    rt::gset(n::G__NOT_A_NAME, rt::pattern(rt::k(K + 57 /* [()\\[\\];:!?] */), &V::Int(0))?);
    rt::gset(n::G__STEP_START, rt::b(B::frozenset, &[rt::split(rt::k(K + 58))?], &[])?);
    rt::gset(n::G__CLAUSE_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 59))?], &[])?);
    rt::gset(n::G__TITLE, rt::pattern(rt::k(K + 60 /* \\*([^*\\n]{2,40})\\* */), &V::Int(0))?);
    rt::gset(n::G__by_title, rt::def(&SIG__by_title, vec![], self::_by_title));
    rt::gset(n::G__a_choice_of_things, rt::def(&SIG__a_choice_of_things, vec![], self::_a_choice_of_things));
    rt::gset(n::G_TRIED_THE_LOT, rt::pattern(rt::k(K + 61), &V::Int(2))?);
    rt::gset(n::G__the_offer_reply, rt::def(&SIG__the_offer_reply, vec![], self::_the_offer_reply));
    rt::gset(n::G__options, rt::def(&SIG__options, vec![], self::_options));
    rt::gset(n::G__NOT_A_THING_START, rt::b(B::frozenset, &[rt::split(rt::k(K + 62))?], &[])?);
    rt::gset(n::G__A_REASON, rt::pattern(rt::k(K + 63), &V::Int(2))?);
    rt::gset(n::G__a_list_of_causes, rt::def(&SIG__a_list_of_causes, vec![], self::_a_list_of_causes));
    rt::gset(n::G__a_noun_phrase, rt::def(&SIG__a_noun_phrase, vec![], self::_a_noun_phrase));
    rt::gset(n::G__OR_CHOICE, rt::pattern(rt::k(K + 64), &V::Int(2))?);
    rt::gset(n::G__said_by_them, rt::def(&SIG__said_by_them, vec![], self::_said_by_them));
    rt::gset(n::G__offered, rt::def(&SIG__offered, vec![], self::_offered));
    rt::gset(n::G__FENCE, rt::pattern(rt::k(K + 65), &V::Int(2))?);
    rt::gset(n::G__HELD_THE_FENCE, rt::pattern(rt::k(K + 66 /* \\b(?:without|no|not|nothing|non)\\b */), &V::Int(2))?);
    rt::gset(n::G_FENCED_OUT, rt::k(K + 67).clone());
    rt::gset(n::G__the_fence, rt::def(&SIG__the_fence, vec![], self::_the_fence));
    rt::gset(n::G__the_whole_lot, rt::def(&SIG__the_whole_lot, vec![], self::_the_whole_lot));
    rt::gset(n::G_offers_a_choice, rt::def(&SIG_offers_a_choice, vec![], self::offers_a_choice));
    rt::gset(n::G__the_names, rt::def(&SIG__the_names, vec![], self::_the_names));
    rt::gset(n::G__the_lot_and_the_verb, rt::def(&SIG__the_lot_and_the_verb, vec![], self::_the_lot_and_the_verb));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
