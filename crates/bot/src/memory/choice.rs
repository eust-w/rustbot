//! Generated from `bot/memory/choice.py` by tools/py2rs.py.
//!
//! When the person hands the decision back: "you pick", "your call", "either is fine".
//!
//! The bot offered two or three things a turn ago ("pasta, eggs on toast, or cold rice"), and the
//! person answers "you pick". That is not a new question about the world: it asks the bot to
//! choose between options it has just proposed. Reading it back as a fresh question gives a search
//! hedge, and reading it as nothing gives "Noted!".
//!
//! So this reads the bot's own last reply, takes the options out of it and says one. It keeps the
//! choice general: a bulleted list, a "X, Y or Z" list, italics (*Groundhog Day*) and a "would you
//! rather X or Y?" question are all read the same way, so every lane's answers get followed up on
//! without each of them teaching the bot about picks.
//!
//! It is deliberately narrow. The whole line has to be the ask (a real question like "which one
//! would you pick for a wedding present?" carries its own subject and belongs to the answers
//! lane), and a reply with no readable list of two or more options returns None, so the rest of the
//! bot answers as it did before.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 303;
const K: u32 = 56259;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 24506;
    pub const G_re: u32 = 24507;
    pub const G_pick: u32 = 24508;
    pub const G_last_bot: u32 = 24509;
    pub const G_recent: u32 = 24510;
    pub const G__LEAD: u32 = 24511;
    pub const G__PICK_ASK: u32 = 24512;
    pub const G__CLAUSE: u32 = 24513;
    pub const G__TAIL_STRIP: u32 = 24514;
    pub const G__STEP: u32 = 24515;
    pub const G__NOT_A_THING: u32 = 24516;
    pub const G__clean_option: u32 = 24517;
    pub const G__from_italics: u32 = 24518;
    pub const G__segment: u32 = 24519;
    pub const G__from_list: u32 = 24520;
    pub const G__from_labels: u32 = 24521;
    pub const G__from_question: u32 = 24522;
    pub const G_options_in: u32 = 24523;
    pub const G_asks_for_a_pick: u32 = 24524;
    pub const G_PICKS: u32 = 24525;
    pub const G__ASKED: u32 = 24526;
    pub const G__from_user_line: u32 = 24527;
    pub const G__asked_for_help: u32 = 24528;
    pub const G__BARE_HAND_BACK: u32 = 24529;
    pub const G__PICK_SAID: u32 = 24530;
    pub const G__INSIST_LEAD: u32 = 24531;
    pub const G__INSIST_SAID: u32 = 24532;
    pub const G__INSIST_WRAP: u32 = 24533;
    pub const G_INSISTED: u32 = 24534;
    pub const G_BY_A_RULE: u32 = 24535;
    pub const G__peeled: u32 = 24536;
    pub const G__A_MEASURE: u32 = 24537;
    pub const G__readable: u32 = 24538;
    pub const G__already_picked: u32 = 24539;
    pub const G_reply_for: u32 = 24540;
    pub const G_DECIDING_ASK: u32 = 24541;
    pub const G_STRONG_CHANGE: u32 = 24542;
    pub const G_WEAK_CHANGE: u32 = 24543;
    pub const G_CHANGED_IT: u32 = 24544;
    pub const G_CUE: u32 = 24545;
    pub const G_SECOND_FRAME: u32 = 24546;
    pub const G_NOT_AT_THE_START: u32 = 24547;
    pub const G_DEFINITE: u32 = 24548;
    pub const G_TRAIL: u32 = 24549;
    pub const G_CORRECTION: u32 = 24550;
    pub const G_A_CHOICE: u32 = 24551;
    pub const G_BARE_CHANGE: u32 = 24552;
    pub const G_DETERMINERS: u32 = 24553;
    pub const G_NO_THEN_THING: u32 = 24554;
    pub const G_CORRECTION_OPENER: u32 = 24555;
    pub const G_NO_CONTINUES: u32 = 24556;
    pub const G_VERBISH: u32 = 24557;
    pub const G_NOT_THE_THING: u32 = 24558;
    pub const G_SETTLED: u32 = 24559;
    pub const G__the_thing_in: u32 = 24560;
    pub const G__hands_the_choice_over: u32 = 24561;
    pub const G_settled_on: u32 = 24562;
    pub const G__bare_change: u32 = 24563;
    pub const G__a_choice_in_hand: u32 = 24564;
    pub const G_the_decision: u32 = 24565;
    pub const G__a_way_of_saying_it: u32 = 24566;
    pub const G_offered: u32 = 24567;
}


/// One option, trimmed, or "" when the piece is a clause rather than a thing to choose.
pub fn _clean_option(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_piece = a[0].clone();
    let mut v_words = V::Undef;
    v_piece = rt::method(&v_piece, "strip", &[rt::k(K + 0 /*  \t*_-— */).clone()], &[])?;
    v_piece = rt::b(B::re_sub, &[rt::k(K + 1 /* ^(?:or|and|either|then|else)\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), v_piece.clone()], &[("flags", V::Int(2))])?;
    v_piece = rt::method(&rt::g(n::G__TAIL_STRIP), "sub", &[rt::k(K + 2 /*  */).clone(), v_piece.clone()], &[])?;
    v_words = rt::split(&v_piece)?;
    if (!rt::truthy(&v_piece) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(11))? || rt::gt(&V::int(rt::len(&v_piece)?), &V::Int(70))?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__CLAUSE), "search", &[v_piece.clone()], &[])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::contains(rt::k(K + 3 /* ?!: */), &rt::slice(&v_piece, &V::Int(-1), &V::None, &V::None)?)? || rt::truthy(&rt::method(&v_piece, "endswith", &[rt::k(K + 4 /* ... */).clone()], &[])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(v_piece.clone());
}
static SIG__clean_option: rt::Sig = rt::Sig { name: "_clean_option", params: &["piece"], positional: 1, vararg: false, kwarg: false };

/// Options marked out as titles: "*Groundhog Day* for comedy, or *Arrival* ...".
pub fn _from_italics(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_options = V::Undef;
    let mut v_title = V::Undef;
    let mut v_tail = V::Undef;
    v_found = rt::b(B::re_findall, &[rt::k(K + 5 /* \\*([^*\\n]{2,40})\\*(?: ([^,;.\\n]{1,30}))? */).clone(), v_text.clone()], &[])?;
    v_options = V::list(vec![]);
    'l2: for x1 in rt::iter(&v_found)? {
        let w3 = x1;
        let u3 = rt::unpack(&w3, 2)?;
        v_title = u3[0].clone();
        v_tail = u3[1].clone();
        v_title = self::_clean_option(&[v_title.clone()])?;
        if !rt::truthy(&v_title) {
            continue 'l2;
        }
        v_tail = if rt::truthy(&rt::method(&rt::g(n::G__CLAUSE), "search", &[{ let o4 = v_tail.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 2 /*  */).clone() } }], &[])?) { rt::k(K + 2 /*  */).clone() } else { { let o5 = v_tail.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 2 /*  */).clone() } } };
        let _ = rt::method(&v_options, "append", &[{ let o6 = self::_clean_option(&[rt::strip(&rt::add(&rt::add(&v_title, rt::k(K + 6 /*   */))?, &v_tail)?)?])?; if rt::truthy(&o6) { o6 } else { v_title.clone() } }], &[])?;
    }
    return Ok(v_options.clone());
}
static SIG__from_italics: rt::Sig = rt::Sig { name: "_from_italics", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The part of a line that could hold the list: after a colon or a dash, else all of it.
pub fn _segment(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_body = V::Undef;
    let mut v_sep = V::Undef;
    let mut v_head = V::Undef;
    let mut v_found = V::Undef;
    let mut v_tail = V::Undef;
    v_body = v_text.clone();
    'l8: for x7 in rt::iter(rt::k(K + 7))? {
        v_sep = x7;
        let w9 = rt::method(&v_body, "rpartition", &[v_sep.clone()], &[])?;
        let u9 = rt::unpack(&w9, 3)?;
        v_head = u9[0].clone();
        v_found = u9[1].clone();
        v_tail = u9[2].clone();
        if (rt::truthy(&v_found) && rt::ge(&V::int(rt::len(&rt::split(&v_tail)?)?), &V::Int(2))?) {
            return Ok(v_tail.clone());
        }
    }
    return Ok(v_body.clone());
}
static SIG__segment: rt::Sig = rt::Sig { name: "_segment", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A plain list: "pasta with garlic and oil; eggs on toast; or cold rice fried with veg".
pub fn _from_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_body = V::Undef;
    let mut v_things = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_options = V::Undef;
    let mut v_comma = V::Undef;
    v_body = self::_segment(&[v_text.clone()])?;
    v_body = rt::index(&rt::b(B::re_split, &[rt::k(K + 8 /* \\.\\s+[A-Z] */).clone(), v_body.clone()], &[])?, &V::Int(0))?;
    v_things = { static SIG: rt::Sig = rt::Sig { name: "things", params: &["pieces", "steps"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![V::Undef, V::Bool(false)]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_pieces = a[0].clone();
    let mut v_steps = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_option = V::Undef;
    v_out = V::list(vec![]);
    'l11: for x10 in rt::iter(&v_pieces)? {
        v_piece = x10;
        if (rt::truthy(&rt::method(&rt::g(n::G__NOT_A_THING), "search", &[v_piece.clone()], &[])?) || (rt::truthy(&v_steps) && rt::truthy(&rt::method(&rt::g(n::G__STEP), "search", &[v_piece.clone()], &[])?))) {
            continue 'l11;
        }
        v_option = self::_clean_option(&[v_piece.clone()])?;
        if rt::truthy(&v_option) {
            let _ = rt::method(&v_out, "append", &[v_option.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}) };
    if (rt::contains(&rt::lower(&v_body)?, rt::k(K + 9 /*  or  */))? || rt::contains(&v_body, rt::k(K + 10 /* ; */))?) {
        v_pieces = V::list({ let mut l12: Vec<V> = Vec::new();
        for x13 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 10 /* ; */).clone(), v_body.clone()], &[])?)? {
        let v_p = x13;
        if !rt::truthy(&rt::strip(&v_p)?) { continue; }
        l12.push(v_p.clone());
        }
l12 });
        v_options = rt::call(&v_things.clone(), &[v_pieces.clone()], &[])?;
        if rt::lt(&V::int(rt::len(&v_options)?), &V::Int(2))? {
            v_options = rt::call(&v_things.clone(), &[V::list({ let mut l14: Vec<V> = Vec::new();
            for x15 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 11 /* ,\\s+|\\s+or\\s+|\\s+and\\s+ */).clone(), v_body.clone()], &[])?)? {
            let v_p = x15;
            if !rt::truthy(&rt::strip(&v_p)?) { continue; }
            l14.push(v_p.clone());
            }
l14 })], &[])?;
        }
        if rt::ge(&V::int(rt::len(&v_options)?), &V::Int(2))? {
            return Ok(v_options.clone());
        }
    }
    v_comma = V::list({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&rt::call(&v_things.clone(), &[V::list({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 12 /* ,\\s+ */).clone(), v_body.clone()], &[])?)? {
    let v_p = x19;
    if !rt::truthy(&rt::strip(&v_p)?) { continue; }
    l18.push(v_p.clone());
    }
l18 })], &[("steps", V::Bool(true))])?)? {
    let v_o = x17;
    if !rt::le(&V::int(rt::len(&rt::split(&v_o)?)?), &V::Int(8))? { continue; }
    l16.push(v_o.clone());
    }
l16 });
    return Ok(if rt::ge(&V::int(rt::len(&v_comma)?), &V::Int(3))? { v_comma.clone() } else { V::list(vec![]) });
}
static SIG__from_list: rt::Sig = rt::Sig { name: "_from_list", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A reply that answers with named dishes or options and explains each: "Scrambled eggs: ...
/// Aglio e olio: ..." The names are the things to choose between, not the explanations.
pub fn _from_labels(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_labels = V::Undef;
    let mut v_label = V::Undef;
    let mut v_option = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_unique = V::Undef;
    v_labels = V::list(vec![]);
    'l21: for x20 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 13 /* (?:^|[.;]\\s+)([A-Za-z][^:.;\\n]{2,30}): */).clone(), v_text.clone()], &[])?)? {
        v_label = x20;
        v_option = self::_clean_option(&[v_label.clone()])?;
        if rt::truthy(&v_option) {
            let _ = rt::method(&v_labels, "append", &[v_option.clone()], &[])?;
        }
    }
    let p22_0 = rt::b(B::set, &[], &[])?;
    let p22_1 = V::list(vec![]);
    v_seen = p22_0;
    v_unique = p22_1;
    'l24: for x23 in rt::iter(&v_labels)? {
        v_label = x23;
        if !rt::contains(&v_seen, &rt::lower(&v_label)?)? {
            let _ = rt::method(&v_seen, "add", &[rt::lower(&v_label)?], &[])?;
            let _ = rt::method(&v_unique, "append", &[v_label.clone()], &[])?;
        }
    }
    return Ok(v_unique.clone());
}
static SIG__from_labels: rt::Sig = rt::Sig { name: "_from_labels", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The bot's own either/or question: "Would you rather go Saturday or Sunday?".
pub fn _from_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_body = V::Undef;
    let mut v_again = V::Undef;
    if (!rt::truthy(&rt::method(&rt::method(&v_text, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?) || !rt::contains(&rt::lower(&v_text)?, rt::k(K + 9 /*  or  */))?) {
        return Ok(V::list(vec![]));
    }
    let w25 = rt::b(B::re_subn, &[rt::k(K + 15).clone(), rt::k(K + 2 /*  */).clone(), rt::strip(&v_text)?], &[("flags", V::Int(2))])?;
    let u25 = rt::unpack(&w25, 2)?;
    v_body = u25[0].clone();
    v_again = u25[1].clone();
    if !rt::truthy(&v_again) {
        return Ok(V::list(vec![]));
    }
    v_body = rt::method(&v_body, "rstrip", &[rt::k(K + 14 /* ? */).clone()], &[])?;
    return Ok(V::list({ let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 16 /* \\s+or\\s+ */).clone(), v_body.clone()], &[])?)? {
    let v_p = x27;
    if !rt::truthy(&self::_clean_option(&[v_p.clone()])?) { continue; }
    l26.push(self::_clean_option(&[v_p.clone()])?);
    }
l26 }));
}
static SIG__from_question: rt::Sig = rt::Sig { name: "_from_question", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The options the bot offered in one reply, or [] when it did not offer a choice.
pub fn options_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_reader = V::Undef;
    let mut v_options = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_unique = V::Undef;
    let mut v_option = V::Undef;
    let mut v_key = V::Undef;
    if !rt::truthy(&v_reply) {
        return Ok(V::list(vec![]));
    }
    v_text = rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::str(&v_reply))?], &[])?;
    'l29: for x28 in rt::iter(&V::tuple(vec![rt::g(n::G__from_italics), rt::g(n::G__from_labels), rt::g(n::G__from_question), rt::g(n::G__from_list)]))? {
        v_reader = x28;
        v_options = rt::call(&v_reader.clone(), &[v_text.clone()], &[])?;
        let p30_0 = rt::b(B::set, &[], &[])?;
        let p30_1 = V::list(vec![]);
        v_seen = p30_0;
        v_unique = p30_1;
        'l32: for x31 in rt::iter(&v_options)? {
            v_option = x31;
            v_key = rt::lower(&v_option)?;
            if !rt::contains(&v_seen, &v_key)? {
                let _ = rt::method(&v_seen, "add", &[v_key.clone()], &[])?;
                let _ = rt::method(&v_unique, "append", &[v_option.clone()], &[])?;
            }
        }
        if rt::ge(&V::int(rt::len(&v_unique)?), &V::Int(2))? {
            return Ok(v_unique.clone());
        }
    }
    return Ok(V::list(vec![]));
}
static SIG_options_in: rt::Sig = rt::Sig { name: "options_in", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line hands the choice back to the bot.
pub fn asks_for_a_pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o33 = v_text.clone(); if rt::truthy(&o33) { o33 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__PICK_ASK), "match", &[v_low.clone()], &[])?)));
}
static SIG_asks_for_a_pick: rt::Sig = rt::Sig { name: "asks_for_a_pick", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The choice the person put on the table themselves: "should i get a cat or a dog".
///
/// When the bot's own answer offered nothing, the options the person named are still the
/// choices in front of them, and "you pick" still means one of those.
pub fn _from_user_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_line = V::Undef;
    let mut v_body = V::Undef;
    let mut v_options = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_option = V::Undef;
    let mut v_first = V::Undef;
    let mut v_rest = V::Undef;
    v_turns = crate::memory::recent(&[v_memory.clone(), V::Int(1)])?;
    v_line = rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o34 = if rt::truthy(&v_turns) { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 17 /* user */))? } else { rt::k(K + 2 /*  */).clone() }; if rt::truthy(&o34) { o34 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::contains(&v_line, rt::k(K + 9 /*  or  */))? {
        return Ok(V::list(vec![]));
    }
    v_body = rt::b(B::re_sub, &[rt::k(K + 18).clone(), rt::k(K + 2 /*  */).clone(), rt::method(&v_line, "rstrip", &[rt::k(K + 14 /* ? */).clone()], &[])?], &[])?;
    v_options = V::list(vec![]);
    'l36: for x35 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 16 /* \\s+or\\s+ */).clone(), v_body.clone()], &[])?)? {
        v_piece = x35;
        v_option = self::_clean_option(&[v_piece.clone()])?;
        if (rt::truthy(&v_option) && rt::le(&V::int(rt::len(&rt::split(&v_option)?)?), &V::Int(5))?) {
            let _ = rt::method(&v_options, "append", &[v_option.clone()], &[])?;
        }
    }
    if rt::lt(&V::int(rt::len(&v_options)?), &V::Int(2))? {
        return Ok(V::list(vec![]));
    }
    v_first = V::set({ let mut t37 = rt::Set::default();
    for x38 in rt::iter(&v_options)? {
    let v_o = x38;
    let y37 = rt::index(&rt::split(&v_o)?, &V::Int(0))?;
    rt::set_put(&mut t37, y37)?;
    }
t37 });
    if (rt::eq(&V::int(rt::len(&v_first)?), &V::Int(1)) && { let mut r39 = true;
    'g39: for x40 in rt::iter(&v_options)? {
    let v_o = x40;
    if !rt::gt(&V::int(rt::len(&rt::split(&v_o)?)?), &V::Int(1))? { r39 = false; break 'g39; }
    }
r39 }) {
        v_rest = V::list({ let mut l41: Vec<V> = Vec::new();
        for x42 in rt::iter(&v_options)? {
        let v_o = x42;
        l41.push(rt::method(rt::k(K + 6 /*   */), "join", &[rt::slice(&rt::split(&v_o)?, &V::Int(1), &V::None, &V::None)?], &[])?);
        }
l41 });
        if { let mut r43 = true;
        'g43: for x44 in rt::iter(&v_rest)? {
        let v_r = x44;
        if !rt::truthy(&rt::method(&rt::slice(&v_r, &V::None, &V::Int(1), &V::None)?, "isalpha", &[], &[])?) { r43 = false; break 'g43; }
        }
r43 } {
            v_options = v_rest.clone();
        }
    }
    if (rt::gt(&V::int(rt::len(&rt::split(&rt::index(&v_options, &V::Int(0))?)?)?), &V::Int(1))? && rt::truthy(&rt::b(B::re_match, &[rt::k(K + 19 /* (?:a|an|the)\\b */).clone(), rt::index(&v_options, &V::Int(1))?], &[])?)) {
        v_options = V::list({ let mut l45: Vec<V> = Vec::new();
        for x46 in rt::iter(&v_options)? {
        let v_o = x46;
        l45.push(if rt::gt(&V::int(rt::len(&rt::split(&v_o)?)?), &V::Int(1))? { rt::method(rt::k(K + 6 /*   */), "join", &[rt::slice(&rt::split(&v_o)?, &V::Int(1), &V::None, &V::None)?], &[])? } else { v_o.clone() });
        }
l45 });
    }
    return Ok(v_options.clone());
}
static SIG__from_user_line: rt::Sig = rt::Sig { name: "_from_user_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the person has asked for suggestions in the last few turns.
///
/// The ask is usually the line just before the bot's offer ("what should i cook tonight"), but
/// it can be one turn further back ("what should i cook" / "i only have eggs and pasta in" /
/// "you pick"). A choice handed back long after a statement ("i have a nut allergy" /
/// "either is fine") is a comment, not a request to pick.
pub fn _asked_for_help(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_n = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    'l48: for x47 in rt::iter(&rt::b(B::reversed, &[crate::memory::recent(&[v_memory.clone(), v_n.clone()])?], &[])?)? {
        v_turn = x47;
        v_line = rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::str(&{ let o49 = rt::get(&v_turn, rt::k(K + 17 /* user */))?; if rt::truthy(&o49) { o49 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
        if (rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(n::G__ASKED), "match", &[v_line.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asked_for_help: rt::Sig = rt::Sig { name: "_asked_for_help", params: &["memory", "n"], positional: 2, vararg: false, kwarg: false };

pub fn _peeled(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_option = a[0].clone();
    let mut v__ = V::Undef;
    let mut v_match = V::Undef;
    v_option = rt::method(&v_option, "strip", &[rt::k(K + 20 /*  *_—,.;: */).clone()], &[])?;
    'l51: for x50 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v__ = x50;
        v_match = rt::method(&rt::g(n::G__INSIST_WRAP), "match", &[v_option.clone()], &[])?;
        if !rt::truthy(&v_match) {
            break 'l51;
        }
        v_option = rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 20 /*  *_—,.;: */).clone()], &[])?;
    }
    return Ok(v_option.clone());
}
static SIG__peeled: rt::Sig = rt::Sig { name: "_peeled", params: &["option"], positional: 1, vararg: false, kwarg: false };

/// The options a person could actually be choosing between.
///
/// A list read off an answer that was not an offer is full of the answer's own figures, so
/// anything carrying a quantity is dropped, and so is a mouthful that runs to a whole clause. A
/// thing being chosen is a name ("eggs on toast", "Croatia before the crowds"), not a measurement.
pub fn _readable(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_keep = V::Undef;
    let mut v_option = V::Undef;
    let mut v_text = V::Undef;
    v_keep = V::list(vec![]);
    'l53: for x52 in rt::iter(&v_options)? {
        v_option = x52;
        v_text = rt::strip(&rt::str(&v_option))?;
        if (!rt::truthy(&v_text) || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(6))? || rt::truthy(&rt::method(&rt::g(n::G__A_MEASURE), "search", &[v_text.clone()], &[])?)) {
            continue 'l53;
        }
        let _ = rt::method(&v_keep, "append", &[v_option.clone()], &[])?;
    }
    return Ok(v_keep.clone());
}
static SIG__readable: rt::Sig = rt::Sig { name: "_readable", params: &["options"], positional: 1, vararg: false, kwarg: false };

/// The one thing the bot said it would choose, if it said one a turn or two ago.
pub fn _already_picked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_back = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_option = V::Undef;
    'l55: for x54 in rt::iter(&rt::b(B::reversed, &[crate::memory::recent(&[v_memory.clone(), v_back.clone()])?], &[])?)? {
        v_turn = x54;
        v_said = rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::str(&{ let o56 = rt::get(&v_turn, rt::k(K + 21 /* bot */))?; if rt::truthy(&o56) { o56 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
        if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?)) {
            continue 'l55;
        }
        'l58: for x57 in rt::iter(&rt::add(&V::tuple(vec![rt::g(n::G__INSIST_SAID)]), &rt::g(n::G__PICK_SAID))?)? {
            v_pattern = x57;
            v_match = rt::method(&v_pattern, "match", &[v_said.clone()], &[])?;
            if !rt::truthy(&v_match) {
                continue 'l58;
            }
            v_option = self::_peeled(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
            if (rt::truthy(&v_option) && rt::le(&V::int(rt::len(&rt::split(&v_option)?)?), &V::Int(8))? && !rt::contains(&v_option, rt::k(K + 14 /* ? */))?) {
                return Ok(v_option.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__already_picked: rt::Sig = rt::Sig { name: "_already_picked", params: &["memory", "back"], positional: 2, vararg: false, kwarg: false };

/// One option from what the bot just offered, or None when there was no choice to make.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_shrug = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_picked = V::Undef;
    let mut v_options = V::Undef;
    let mut v_short = V::Undef;
    let mut v_chosen = V::Undef;
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    v_asked = self::asks_for_a_pick(&[v_text.clone()])?;
    v_shrug = if rt::truthy(&v_asked) { V::Bool(false) } else { V::Bool(rt::truthy(&rt::method(&rt::g(n::G__BARE_HAND_BACK), "match", &[rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o59 = v_text.clone(); if rt::truthy(&o59) { o59 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?], &[])?)) };
    if !(rt::truthy(&v_asked) || rt::truthy(&v_shrug)) {
        return Ok(V::None);
    }
    v_turns = { let o60 = rt::get(&v_memory, rt::k(K + 22 /* turns */))?; if rt::truthy(&o60) { o60 } else { V::list(vec![]) } };
    v_picked = self::_already_picked(&[v_memory.clone(), V::Int(3)])?;
    v_options = self::_readable(&[self::options_in(&[crate::memory::last_bot(&[v_memory.clone()])?])?])?;
    if rt::lt(&V::int(rt::len(&v_options)?), &V::Int(2))? {
        v_options = self::_readable(&[self::_from_user_line(&[v_memory.clone()])?])?;
    }
    if rt::ge(&V::int(rt::len(&v_options)?), &V::Int(2))? {
        v_short = V::list({ let mut l61: Vec<V> = Vec::new();
        for x62 in rt::iter(&v_options)? {
        let v_o = x62;
        if !rt::le(&V::int(rt::len(&rt::split(&v_o)?)?), &V::Int(8))? { continue; }
        l61.push(v_o.clone());
        }
l61 });
        v_options = { let o63 = v_short.clone(); if rt::truthy(&o63) { o63 } else { v_options.clone() } };
        v_chosen = rt::method(&rt::b(B::random_Random, &[V::int(rt::len(&v_turns)?)], &[])?, "choice", &[v_options.clone()], &[])?;
        v_line = rt::method(&rt::b(B::random_Random, &[rt::add(&V::int(rt::len(&v_turns)?), &V::Int(7))?], &[])?, "randrange", &[V::int(rt::len(&rt::g(n::G_PICKS))?)], &[])?;
        v_said = rt::method(&rt::index(&rt::g(n::G_PICKS), &v_line)?, "format", &[], &[("option", v_chosen.clone())])?;
        return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
    }
    if rt::truthy(&v_picked) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_INSISTED), v_memory.clone(), v_text.clone()])?, "format", &[], &[("option", v_picked.clone())])?);
    }
    if rt::truthy(&self::_asked_for_help(&[v_memory.clone(), V::Int(4)])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_BY_A_RULE), v_memory.clone(), v_text.clone()])?);
    }
    return Ok(V::None);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The thing named after the word that says they changed their mind, or "".
pub fn _the_thing_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_weak = V::Undef;
    let mut v_said = V::Undef;
    let mut v_tail = V::Undef;
    let mut v__ = V::Undef;
    let mut v_opened = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_words_after = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_word = V::Undef;
    v_weak = V::Bool(false);
    v_said = rt::method(&rt::g(n::G_STRONG_CHANGE), "search", &[v_line.clone()], &[])?;
    if rt::is_none(&v_said) {
        v_said = rt::method(&rt::g(n::G_WEAK_CHANGE), "search", &[v_line.clone()], &[])?;
        v_weak = V::Bool(!rt::is_none(&v_said));
    }
    if rt::is_none(&v_said) {
        v_said = rt::method(&rt::g(n::G_NO_THEN_THING), "match", &[v_line.clone()], &[])?;
        if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&rt::slice(&v_line, &rt::method(&v_said, "end", &[], &[])?, &V::None, &V::None)?)?)?), &V::Int(3))?) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
    } else {
        if (rt::truthy(&v_weak) && !rt::truthy(&self::_hands_the_choice_over(&[rt::slice(&v_line, &V::None, &rt::method(&v_said, "start", &[], &[])?, &V::None)?])?)) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
    }
    v_tail = rt::slice(&v_line, &rt::method(&v_said, "end", &[], &[])?, &V::None, &V::None)?;
    'l65: for x64 in rt::iter(&rt::b(B::range, &[V::Int(2)], &[])?)? {
        v__ = x64;
        v_opened = rt::method(&rt::g(n::G_CORRECTION_OPENER), "match", &[v_tail.clone()], &[])?;
        v_rest = if rt::truthy(&v_opened) { rt::slice(&v_tail, &rt::method(&v_opened, "end", &[], &[])?, &V::None, &V::None)? } else { rt::k(K + 2 /*  */).clone() };
        if (!rt::truthy(&rt::strip(&v_rest)?) || rt::contains(&rt::g(n::G_NO_CONTINUES), &rt::method(&rt::lower(&rt::index(&rt::split(&v_rest)?, &V::Int(0))?)?, "strip", &[rt::k(K + 23 /* ,.!? */).clone()], &[])?)?) {
            break 'l65;
        }
        v_tail = v_rest.clone();
    }
    'l67: for x66 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v__ = x66;
        v_frame = rt::method(&rt::g(n::G_SECOND_FRAME), "match", &[v_tail.clone()], &[])?;
        if !rt::truthy(&v_frame) {
            break 'l67;
        }
        v_tail = rt::slice(&v_tail, &rt::method(&v_frame, "end", &[], &[])?, &V::None, &V::None)?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CORRECTION), "match", &[v_tail.clone()], &[])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_words_after = V::list({ let mut l68: Vec<V> = Vec::new();
    for x69 in rt::iter(&rt::split(&v_tail)?)? {
    let v_w = x69;
    l68.push(rt::method(&v_w, "strip", &[rt::k(K + 24 /* ,.!?;:'\"() */).clone()], &[])?);
    }
l68 });
    v_kept = V::list(vec![]);
    v_lead = rt::k(K + 2 /*  */).clone();
    'l71: for x70 in rt::iter(&v_words_after)? {
        v_word = x70;
        if !rt::truthy(&v_word) {
            continue 'l71;
        }
        if (rt::contains(&rt::g(n::G_DETERMINERS), &rt::lower(&v_word)?)? && !rt::truthy(&v_kept)) {
            v_lead = rt::lower(&v_word)?;
            continue 'l71;
        }
        if (rt::contains(&rt::g(n::G_NOT_THE_THING), &rt::lower(&v_word)?)? && !rt::truthy(&v_kept)) {
            continue 'l71;
        }
        if (rt::truthy(&v_kept) && rt::contains(&rt::g(n::G_TRAIL), &rt::lower(&v_word)?)?) {
            break 'l71;
        }
        let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
        if rt::eq(&V::int(rt::len(&v_kept)?), &V::Int(3)) {
            break 'l71;
        }
    }
    if (!rt::truthy(&v_kept) && rt::eq_str(&rt::lower(&rt::method(&v_said, "group", &[V::Int(0)], &[])?)?, "instead")) {
        return Ok(self::_the_thing_in(&[rt::slice(&v_line, &V::None, &rt::method(&v_said, "start", &[], &[])?, &V::None)?])?);
    }
    if (!rt::truthy(&v_kept) || rt::contains(&rt::g(n::G_VERBISH), &rt::lower(&rt::index(&v_kept, &V::Int(0))?)?)?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_NOT_AT_THE_START), &rt::lower(&rt::index(&v_kept, &V::Int(0))?)?)? {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::truthy(&v_weak) && !rt::contains(&rt::g(n::G_DEFINITE), &v_lead)?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 6 /*   */), "join", &[rt::add(&if rt::truthy(&v_lead) { V::list(vec![v_lead.clone()]) } else { V::list(vec![]) }, &v_kept)?], &[])?);
}
static SIG__the_thing_in: rt::Sig = rt::Sig { name: "_the_thing_in", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the words before a weak change word are only the ones that hand a choice over.
pub fn _hands_the_choice_over(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_words_ = V::Undef;
    v_words_ = V::list({ let mut l72: Vec<V> = Vec::new();
    for x73 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 26 /* [A-Za-z']+ */).clone(), { let o74 = v_before.clone(); if rt::truthy(&o74) { o74 } else { rt::k(K + 2 /*  */).clone() } }], &[])?)? {
    let v_w = x73;
    l72.push(v_w.clone());
    }
l72 });
    if !rt::truthy(&v_words_) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::le(&V::int(rt::len(&v_words_)?), &V::Int(2))? && { let mut r77 = true;
    'g77: for x78 in rt::iter(&v_words_)? {
    let v_word = x78;
    if !rt::contains(&rt::g(n::G_CUE), &rt::lower(&v_word)?)? { r77 = false; break 'g77; }
    }
r77 })));
}
static SIG__hands_the_choice_over: rt::Sig = rt::Sig { name: "_hands_the_choice_over", params: &["before"], positional: 1, vararg: false, kwarg: false };

/// The thing the person last settled on, in their own words, or "".
///
/// Read from the last few things they said, newest first, and only from a line that carries a
/// change of mind: the thing has to be named in the line that moved the choice.
pub fn settled_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_thing = V::Undef;
    'l80: for x79 in rt::iter(&rt::b(B::reversed, &[crate::memory::recent(&[v_memory.clone(), V::Int(3)])?], &[])?)? {
        v_turn = x79;
        v_line = rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::str(&{ let o81 = rt::get(&v_turn, rt::k(K + 17 /* user */))?; if rt::truthy(&o81) { o81 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
        if !rt::truthy(&v_line) {
            continue 'l80;
        }
        v_thing = self::_the_thing_in(&[v_line.clone()])?;
        if !rt::truthy(&v_thing) {
            continue 'l80;
        }
        if (rt::truthy(&self::_bare_change(&[v_line.clone()])?) && !rt::truthy(&self::_a_choice_in_hand(&[v_memory.clone(), v_line.clone()])?)) {
            continue 'l80;
        }
        return Ok(v_thing.clone());
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG_settled_on: rt::Sig = rt::Sig { name: "settled_on", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The change word when every one the line carries is an ordinary English one, or "".
///
/// "actually make it 60" carries both kinds, and the explicit one says the choice was made, so
/// the line is read without asking for a choice already on the table.
pub fn _bare_change(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    let mut v_first = V::Undef;
    v_text = rt::str(&{ let o82 = v_line.clone(); if rt::truthy(&o82) { o82 } else { rt::k(K + 2 /*  */).clone() } });
    'l84: for x83 in rt::iter(&rt::method(&rt::g(n::G_STRONG_CHANGE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x83;
        if !rt::contains(&rt::g(n::G_BARE_CHANGE), &rt::lower(&rt::strip(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?)?)? {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
    }
    v_first = rt::method(&rt::g(n::G_STRONG_CHANGE), "search", &[v_text.clone()], &[])?;
    return Ok(if rt::truthy(&v_first) { rt::lower(&rt::strip(&rt::method(&v_first, "group", &[V::Int(0)], &[])?)?)? } else { rt::k(K + 2 /*  */).clone() });
}
static SIG__bare_change: rt::Sig = rt::Sig { name: "_bare_change", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when an earlier line of the chat put a choice on the table.
pub fn _a_choice_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_this = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    'l86: for x85 in rt::iter(&rt::b(B::reversed, &[crate::memory::recent(&[v_memory.clone(), V::Int(8)])?], &[])?)? {
        v_turn = x85;
        v_line = rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::str(&{ let o87 = rt::get(&v_turn, rt::k(K + 17 /* user */))?; if rt::truthy(&o87) { o87 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
        if (!rt::truthy(&v_line) || rt::eq(&v_line, &v_this)) {
            continue 'l86;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_CHOICE), "search", &[v_line.clone()], &[])?) || rt::contains(&rt::lower(&v_line)?, rt::k(K + 9 /*  or  */))?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_choice_in_hand: rt::Sig = rt::Sig { name: "_a_choice_in_hand", params: &["memory", "this"], positional: 2, vararg: false, kwarg: false };

/// The thing they settled on, said back, on a deciding ask. None on every other line.
pub fn the_decision(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::str(&{ let o88 = v_text.clone(); if rt::truthy(&o88) { o88 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_DECIDING_ASK), "match", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_thing = self::settled_on(&[v_memory.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    v_said = self::_a_way_of_saying_it(&[v_thing.clone(), v_memory.clone()])?;
    return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG_the_decision: rt::Sig = rt::Sig { name: "the_decision", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// One of the SETTLED lines, not the one used on the last deciding ask.
pub fn _a_way_of_saying_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_frames = V::Undef;
    v_last = rt::lower(&rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::str(&{ let o89 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o89) { o89 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)?;
    v_frames = V::list({ let mut l90: Vec<V> = Vec::new();
    for x91 in rt::iter(&rt::g(n::G_SETTLED))? {
    let v_frame = x91;
    if !!rt::eq(&rt::lower(&rt::method(&v_frame, "format", &[], &[("thing", v_thing.clone())])?)?, &v_last) { continue; }
    l90.push(v_frame.clone());
    }
l90 });
    v_frames = { let o92 = v_frames.clone(); if rt::truthy(&o92) { o92 } else { rt::b(B::list, &[rt::g(n::G_SETTLED)], &[])? } };
    return Ok(rt::method(&rt::method(&rt::b(B::random_Random, &[V::int(rt::len(&{ let o93 = rt::get(&v_memory, rt::k(K + 22 /* turns */))?; if rt::truthy(&o93) { o93 } else { V::list(vec![]) } })?)], &[])?, "choice", &[v_frames.clone()], &[])?, "format", &[], &[("thing", v_thing.clone())])?);
}
static SIG__a_way_of_saying_it: rt::Sig = rt::Sig { name: "_a_way_of_saying_it", params: &["thing", "memory"], positional: 2, vararg: false, kwarg: false };

/// The options the bot offered over its last n replies, oldest first.
pub fn offered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_n = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_turn = V::Undef;
    v_out = V::list(vec![]);
    'l95: for x94 in rt::iter(&crate::memory::recent(&[v_memory.clone(), v_n.clone()])?)? {
        v_turn = x94;
        let _ = rt::method(&v_out, "extend", &[self::options_in(&[{ let o96 = rt::get(&v_turn, rt::k(K + 21 /* bot */))?; if rt::truthy(&o96) { o96 } else { rt::k(K + 2 /*  */).clone() } }])?], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG_offered: rt::Sig = rt::Sig { name: "offered", params: &["memory", "n"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_last_bot, rt::import_from(crate::memory::ID, "last_bot")?);
    rt::gset(n::G_recent, rt::import_from(crate::memory::ID, "recent")?);
    rt::gset(n::G__LEAD, rt::k(K + 27 /* ^(?:(?:ok|okay|fine|right|well|so|then|hmm|ha)[, ]+)* */).clone());
    rt::gset(n::G__PICK_ASK, rt::pattern(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 28))?, &V::Int(2))?);
    rt::gset(n::G__CLAUSE, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G__TAIL_STRIP, rt::pattern(rt::k(K + 30 /* [\\s.;:,]+$ */), &V::Int(0))?);
    rt::gset(n::G__STEP, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G__NOT_A_THING, rt::pattern(rt::k(K + 32 /* \\b(?:so|are|is|was|were|works|tastes|means|are)\\b|^- */), &V::Int(2))?);
    rt::gset(n::G__clean_option, rt::def(&SIG__clean_option, vec![], self::_clean_option));
    rt::gset(n::G__from_italics, rt::def(&SIG__from_italics, vec![], self::_from_italics));
    rt::gset(n::G__segment, rt::def(&SIG__segment, vec![], self::_segment));
    rt::gset(n::G__from_list, rt::def(&SIG__from_list, vec![], self::_from_list));
    rt::gset(n::G__from_labels, rt::def(&SIG__from_labels, vec![], self::_from_labels));
    rt::gset(n::G__from_question, rt::def(&SIG__from_question, vec![], self::_from_question));
    rt::gset(n::G_options_in, rt::def(&SIG_options_in, vec![], self::options_in));
    rt::gset(n::G_asks_for_a_pick, rt::def(&SIG_asks_for_a_pick, vec![], self::asks_for_a_pick));
    rt::gset(n::G_PICKS, rt::k(K + 33).clone());
    rt::gset(n::G__ASKED, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G__from_user_line, rt::def(&SIG__from_user_line, vec![], self::_from_user_line));
    rt::gset(n::G__asked_for_help, rt::def(&SIG__asked_for_help, vec![V::Undef, V::Int(4)], self::_asked_for_help));
    rt::gset(n::G__BARE_HAND_BACK, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G__PICK_SAID, V::tuple(vec![rt::pattern(rt::k(K + 36), &V::Int(2))?, rt::pattern(rt::k(K + 37 /* ^(.+?)\\s+\\u2014\\s+that's the one i'?d choose[.!]*$ */), &V::Int(2))?]));
    rt::gset(n::G__INSIST_LEAD, rt::k(K + 38).clone());
    rt::gset(n::G__INSIST_SAID, rt::pattern(&rt::rem(rt::k(K + 39 /* ^(?:%s) *(.+?)[.!](?:\\s|$) */), &rt::g_checked(n::G__INSIST_LEAD, "_INSIST_LEAD")?)?, &V::Int(2))?);
    rt::gset(n::G__INSIST_WRAP, rt::pattern(&rt::rem(rt::k(K + 40 /* ^(?:%s) *(.+?)[.!]*$ */), &rt::g_checked(n::G__INSIST_LEAD, "_INSIST_LEAD")?)?, &V::Int(2))?);
    rt::gset(n::G_INSISTED, rt::k(K + 41).clone());
    rt::gset(n::G_BY_A_RULE, rt::k(K + 42).clone());
    rt::gset(n::G__peeled, rt::def(&SIG__peeled, vec![], self::_peeled));
    rt::gset(n::G__A_MEASURE, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G__readable, rt::def(&SIG__readable, vec![], self::_readable));
    rt::gset(n::G__already_picked, rt::def(&SIG__already_picked, vec![V::Undef, V::Int(3)], self::_already_picked));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G_DECIDING_ASK, rt::pattern(rt::k(K + 44), &V::Int(2))?);
    rt::gset(n::G_STRONG_CHANGE, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G_WEAK_CHANGE, rt::pattern(rt::k(K + 46), &V::Int(2))?);
    rt::gset(n::G_CHANGED_IT, rt::pattern(&rt::add(&rt::add(&rt::getattr(&rt::g_checked(n::G_STRONG_CHANGE, "STRONG_CHANGE")?, "pattern")?, rt::k(K + 47 /* | */))?, &rt::getattr(&rt::g_checked(n::G_WEAK_CHANGE, "WEAK_CHANGE")?, "pattern")?)?, &V::Int(2))?);
    rt::gset(n::G_CUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 48))?], &[])?);
    rt::gset(n::G_SECOND_FRAME, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G_NOT_AT_THE_START, rt::b(B::frozenset, &[rt::split(rt::k(K + 50))?], &[])?);
    rt::gset(n::G_DEFINITE, rt::b(B::frozenset, &[rt::split(rt::k(K + 51 /* the this that these those my our your his her their */))?], &[])?);
    rt::gset(n::G_TRAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 52))?], &[])?);
    rt::gset(n::G_CORRECTION, rt::pattern(rt::k(K + 53), &V::Int(2))?);
    rt::gset(n::G_A_CHOICE, rt::pattern(rt::k(K + 54), &V::Int(2))?);
    rt::gset(n::G_BARE_CHANGE, rt::b(B::frozenset, &[rt::k(K + 55).clone()], &[])?);
    rt::gset(n::G_DETERMINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 56 /* a an the my our your his her their this that */))?], &[])?);
    rt::gset(n::G_NO_THEN_THING, rt::pattern(rt::k(K + 57 /* ^\\W*(?:no|nope)\\b[\\s,!]+ */), &V::Int(2))?);
    rt::gset(n::G_CORRECTION_OPENER, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G_NO_CONTINUES, rt::b(B::frozenset, &[rt::split(rt::k(K + 59))?], &[])?);
    rt::gset(n::G_VERBISH, rt::b(B::frozenset, &[rt::split(rt::k(K + 60))?], &[])?);
    rt::gset(n::G_NOT_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 61))?], &[])?);
    rt::gset(n::G_SETTLED, rt::k(K + 62).clone());
    rt::gset(n::G__the_thing_in, rt::def(&SIG__the_thing_in, vec![], self::_the_thing_in));
    rt::gset(n::G__hands_the_choice_over, rt::def(&SIG__hands_the_choice_over, vec![], self::_hands_the_choice_over));
    rt::gset(n::G_settled_on, rt::def(&SIG_settled_on, vec![], self::settled_on));
    rt::gset(n::G__bare_change, rt::def(&SIG__bare_change, vec![], self::_bare_change));
    rt::gset(n::G__a_choice_in_hand, rt::def(&SIG__a_choice_in_hand, vec![], self::_a_choice_in_hand));
    rt::gset(n::G_the_decision, rt::def(&SIG_the_decision, vec![], self::the_decision));
    rt::gset(n::G__a_way_of_saying_it, rt::def(&SIG__a_way_of_saying_it, vec![], self::_a_way_of_saying_it));
    rt::gset(n::G_offered, rt::def(&SIG_offered, vec![V::Undef, V::Int(1)], self::offered));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
