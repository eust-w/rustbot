//! Generated from `bot/knowledge/picks.py` by tools/py2rs.py.
//!
//! A pick asked for again: another film, another book, from the same table.
//!
//! The answers lane owns this domain. "any other films" and "something else to watch" after a
//! recommendation are among the commonest follow-ups people send, and each of the mood tables in
//! bot/knowledge/entertainment.py holds more than the one reply that was given. Nothing new has to
//! be written down for it: this domain reads the pick already given, and hands over a part of the
//! same table the chat has not used yet. It is a domain of its own because it leans on the whole
//! chat (what was recommended, what mood was asked for) rather than on the line alone.
//!
//! The key names the medium on purpose. A key of bare follow-up words ("anything else", "any other
//! ideas") would make the understanding engine read every such follow-up as naming a subject of
//! its own, which breaks follow-up detection for the whole chat: with that key, "its a work laptop
//! so i cant install much" stopped being a follow-up and lost its answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 247;
const K: u32 = 42659;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 20380;
    pub const G_BOOK_MOODS: u32 = 20381;
    pub const G_FILM_MOODS: u32 = 20382;
    pub const G_GRAVE: u32 = 20383;
    pub const G_entry: u32 = 20384;
    pub const G_ANSWERS: u32 = 20385;
    pub const G_PICKS: u32 = 20386;
    pub const G_MEDIUM_WORDS: u32 = 20387;
    pub const G__TITLED: u32 = 20388;
    pub const G__MOOD_LEAD: u32 = 20389;
    pub const G_MOOD_NEAR: u32 = 20390;
    pub const G_PICK_ORDER: u32 = 20391;
    pub const G_SERIES_SIDE: u32 = 20392;
    pub const G__titles_in: u32 = 20393;
    pub const G__medium_of: u32 = 20394;
    pub const G__the_line: u32 = 20395;
    pub const G__pick_in_play: u32 = 20396;
    pub const G__moods_named: u32 = 20397;
    pub const G__other_pick: u32 = 20398;
    pub const G_ENTRIES: u32 = 20399;
}


/// The works a reply names, which it writes between two asterisks.
pub fn _titles_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::method(&rt::g(n::G__TITLED), "findall", &[rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
    let v_one = x2;
    l1.push(rt::strip(&v_one)?);
    }
l1 }));
}
static SIG__titles_in: rt::Sig = rt::Sig { name: "_titles_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Which table a line is asking from: "film" or "book", or None.
pub fn _medium_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_medium = V::Undef;
    let mut v_cues = V::Undef;
    v_found = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o4 = v_text.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    'l6: for x5 in rt::iter(&rt::method(&rt::g(n::G_MEDIUM_WORDS), "items", &[], &[])?)? {
        let w7 = x5;
        let u7 = rt::unpack(&w7, 2)?;
        v_medium = u7[0].clone();
        v_cues = u7[1].clone();
        if rt::meets(&v_found, &rt::b(B::set, &[v_cues.clone()], &[])?)? {
            return Ok(v_medium.clone());
        }
    }
    return Ok(V::None);
}
static SIG__medium_of: rt::Sig = rt::Sig { name: "_medium_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line being answered: the reading carries it, since memory does not hold it yet.
pub fn _the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_key = V::Undef;
    let mut v_turns = V::Undef;
    if rt::isa(&v_understood, &[B::dict]) {
        'l9: for x8 in rt::iter(rt::k(K + 2))? {
            v_key = x8;
            if (rt::isa(&rt::get(&v_understood, &v_key)?, &[B::str]) && rt::truthy(&rt::strip(&rt::index(&v_understood, &v_key)?)?)) {
                return Ok(rt::index(&v_understood, &v_key)?);
            }
        }
    }
    v_turns = V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&{ let o12 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o12) { o12 } else { V::list(vec![]) } })? {
    let v_one = x11;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l10.push(v_one.clone());
    }
l10 });
    return Ok(rt::str(&{ let o13 = if rt::truthy(&v_turns) { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 4 /* user */))? } else { rt::k(K + 0 /*  */).clone() }; if rt::truthy(&o13) { o13 } else { rt::k(K + 0 /*  */).clone() } }));
}
static SIG__the_line: rt::Sig = rt::Sig { name: "_the_line", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The medium of the pick the last reply gave and the works it named: (medium, named).
///
/// A reply that names fewer than two works is not a pick - it is a question about the one
/// work, and a follow-up is about that work, not a list. The medium is the one the follow-up
/// itself names first ("any other books" after a film is a book, not the film it came from),
/// then the words the reply used ("a series", "by Richard Osman").
pub fn _pick_in_play(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_replies = V::Undef;
    let mut v_last = V::Undef;
    let mut v_named = V::Undef;
    let mut v_here = V::Undef;
    let mut v_medium = V::Undef;
    v_turns = V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&{ let o16 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o16) { o16 } else { V::list(vec![]) } })? {
    let v_one = x15;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l14.push(v_one.clone());
    }
l14 });
    v_replies = V::list({ let mut l17: Vec<V> = Vec::new();
    for x18 in rt::iter(&v_turns)? {
    let v_one = x18;
    if !rt::truthy(&rt::get(&v_one, rt::k(K + 5 /* bot */))?) { continue; }
    l17.push(rt::str(&{ let o19 = rt::get(&v_one, rt::k(K + 5 /* bot */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l17 });
    if !rt::truthy(&v_replies) {
        return Ok(V::tuple(vec![V::None, rt::b(B::set, &[], &[])?]));
    }
    v_last = rt::index(&v_replies, &V::Int(-1))?;
    if rt::lt(&V::int(rt::len(&self::_titles_in(&[v_last.clone()])?)?), &V::Int(2))? {
        return Ok(V::tuple(vec![V::None, rt::b(B::set, &[], &[])?]));
    }
    v_named = V::set({ let mut t20 = rt::Set::default();
    for x21 in rt::iter(&v_replies)? {
    let v_reply = x21;
    for x22 in rt::iter(&self::_titles_in(&[v_reply.clone()])?)? {
    let v_title = x22;
    let y20 = rt::lower(&v_title)?;
    rt::set_put(&mut t20, y20)?;
    }
    }
t20 });
    v_here = self::_the_line(&[v_understood.clone(), v_memory.clone()])?;
    v_medium = { let o23 = self::_medium_of(&[v_here.clone()])?; if rt::truthy(&o23) { o23 } else { self::_medium_of(&[v_last.clone()])? } };
    return Ok(V::tuple(vec![v_medium.clone(), v_named.clone()]));
}
static SIG__pick_in_play: rt::Sig = rt::Sig { name: "_pick_in_play", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The moods of the table a line names, in table order.
pub fn _moods_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o24 = v_text.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    return Ok(V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&v_table)? {
    let v_mood = x26;
    if !rt::contains(&v_words, &v_mood)? { continue; }
    l25.push(v_mood.clone());
    }
l25 }));
}
static SIG__moods_named: rt::Sig = rt::Sig { name: "_moods_named", params: &["text", "table"], positional: 2, vararg: false, kwarg: false };

/// A second recommendation, from the same table as the pick just given.
///
/// None when the last reply was not a list of picks, which is what keeps the entry off a
/// follow-up about something else that happens to mention a film.
pub fn _other_pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_medium = V::Undef;
    let mut v_named = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_table = V::Undef;
    let mut v_before = V::Undef;
    let mut v_order = V::Undef;
    let mut v_part = V::Undef;
    let mut v_mood = V::Undef;
    let mut v_seen_moods = V::Undef;
    let mut v_listed = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_titles = V::Undef;
    let w27 = self::_pick_in_play(&[v_memory.clone(), v_understood.clone()])?;
    let u27 = rt::unpack(&w27, 2)?;
    v_medium = u27[0].clone();
    v_named = u27[1].clone();
    if !rt::truthy(&v_medium) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l28: Vec<V> = Vec::new();
    for x29 in rt::iter(&{ let o30 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o30) { o30 } else { V::list(vec![]) } })? {
    let v_one = x29;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l28.push(v_one.clone());
    }
l28 });
    v_asked = self::_the_line(&[v_understood.clone(), v_memory.clone()])?;
    if rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::lower(&v_asked)?], &[])?], &[])?, &rt::g(n::G_SERIES_SIDE))? {
        return Ok(V::None);
    }
    v_table = rt::index(&rt::g(n::G_PICKS), &v_medium)?;
    v_before = V::list({ let mut l31: Vec<V> = Vec::new();
    for x32 in rt::iter(&rt::slice(&v_turns, &V::None, &V::Int(-1), &V::None)?)? {
    let v_one = x32;
    l31.push(rt::str(&{ let o33 = rt::get(&v_one, rt::k(K + 4 /* user */))?; if rt::truthy(&o33) { o33 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l31 });
    v_order = V::list(vec![]);
    'l35: for x34 in rt::iter(&V::tuple(vec![v_asked.clone(), if rt::truthy(&v_before) { rt::index(&v_before, &V::Int(-1))? } else { rt::k(K + 0 /*  */).clone() }, rt::method(rt::k(K + 6 /*   */), "join", &[v_before.clone()], &[])?]))? {
        v_part = x34;
        'l37: for x36 in rt::iter(&self::_moods_named(&[v_part.clone(), v_table.clone()])?)? {
            v_mood = x36;
            if rt::contains(&v_order, &v_mood)? {
                continue 'l37;
            }
            let _ = rt::method(&v_order, "append", &[v_mood.clone()], &[])?;
            let z38 = V::list({ let mut l39: Vec<V> = Vec::new();
            for x40 in rt::iter(&rt::method(&rt::g(n::G_MOOD_NEAR), "get", &[v_mood.clone(), rt::k(K + 7).clone()], &[])?)? {
            let v_near = x40;
            if !rt::contains(&v_table, &v_near)? { continue; }
            l39.push(v_near.clone());
            }
l39 });
            rt::iadd(&mut v_order, &z38)?;
        }
    }
    let z41 = V::list({ let mut l42: Vec<V> = Vec::new();
    for x43 in rt::iter(&rt::g(n::G_PICK_ORDER))? {
    let v_mood = x43;
    if !rt::contains(&v_table, &v_mood)? { continue; }
    l42.push(v_mood.clone());
    }
l42 });
    rt::iadd(&mut v_order, &z41)?;
    let z44 = V::list({ let mut l45: Vec<V> = Vec::new();
    for x46 in rt::iter(&v_table)? {
    let v_mood = x46;
    l45.push(v_mood.clone());
    }
l45 });
    rt::iadd(&mut v_order, &z44)?;
    v_seen_moods = rt::b(B::set, &[], &[])?;
    v_listed = V::set({ let mut t47 = rt::Set::default();
    for x48 in rt::iter(&v_named)? {
    let v_title = x48;
    let y47 = rt::lower(&v_title)?;
    rt::set_put(&mut t47, y47)?;
    }
t47 });
    'l50: for x49 in rt::iter(&v_order)? {
        v_mood = x49;
        if rt::contains(&v_seen_moods, &v_mood)? {
            continue 'l50;
        }
        let _ = rt::method(&v_seen_moods, "add", &[v_mood.clone()], &[])?;
        v_sentence = rt::index(&v_table, &v_mood)?;
        v_titles = self::_titles_in(&[v_sentence.clone()])?;
        if !rt::truthy(&v_titles) {
            continue 'l50;
        }
        if { let mut r51 = false;
        'g51: for x52 in rt::iter(&v_titles)? {
        let v_title = x52;
        if rt::contains(&v_listed, &rt::lower(&v_title)?)? { r51 = true; break 'g51; }
        }
r51 } {
            continue 'l50;
        }
        return Ok(rt::add(rt::k(K + 8 /* Something different then:  */), &rt::method(&rt::g(n::G__MOOD_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), v_sentence.clone()], &[])?)?);
    }
    return Ok(V::None);
}
static SIG__other_pick: rt::Sig = rt::Sig { name: "_other_pick", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_BOOK_MOODS, rt::import_from(crate::knowledge::entertainment::ID, "BOOK_MOODS")?);
    rt::gset(n::G_FILM_MOODS, rt::import_from(crate::knowledge::entertainment::ID, "FILM_MOODS")?);
    rt::gset(n::G_GRAVE, rt::import_from(crate::knowledge::entertainment::ID, "GRAVE")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 9).clone());
    rt::gset(n::G_PICKS, { let mut d53 = rt::Dict::default();
rt::dict_put(&mut d53, rt::k(K + 10 /* film */).clone(), rt::g_checked(n::G_FILM_MOODS, "FILM_MOODS")?)?;
rt::dict_put(&mut d53, rt::k(K + 11 /* book */).clone(), rt::g_checked(n::G_BOOK_MOODS, "BOOK_MOODS")?)?;
V::dict(d53) });
    rt::gset(n::G_MEDIUM_WORDS, rt::k(K + 12).clone());
    rt::gset(n::G__TITLED, rt::pattern(rt::k(K + 13 /* \\*([^*\\n]{2,60})\\* */), &V::Int(0))?);
    rt::gset(n::G__MOOD_LEAD, rt::pattern(rt::k(K + 14 /* ^for (?:a|an|the)[^:\\n]{0,40}:\\s* */), &V::Int(2))?);
    rt::gset(n::G_MOOD_NEAR, rt::k(K + 15).clone());
    rt::gset(n::G_PICK_ORDER, rt::k(K + 16).clone());
    rt::gset(n::G_SERIES_SIDE, rt::b(B::frozenset, &[rt::split(rt::k(K + 17))?], &[])?);
    rt::gset(n::G__titles_in, rt::def(&SIG__titles_in, vec![], self::_titles_in));
    rt::gset(n::G__medium_of, rt::def(&SIG__medium_of, vec![], self::_medium_of));
    rt::gset(n::G__the_line, rt::def(&SIG__the_line, vec![], self::_the_line));
    rt::gset(n::G__pick_in_play, rt::def(&SIG__pick_in_play, vec![V::Undef, V::None], self::_pick_in_play));
    rt::gset(n::G__moods_named, rt::def(&SIG__moods_named, vec![], self::_moods_named));
    rt::gset(n::G__other_pick, rt::def(&SIG__other_pick, vec![], self::_other_pick));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 18 /* another-pick */).clone(), rt::k(K + 19).clone(), rt::g(n::G__other_pick), rt::add(&rt::g_checked(n::G_GRAVE, "GRAVE")?, rt::k(K + 20))?, V::Int(0), rt::k(K + 21).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
