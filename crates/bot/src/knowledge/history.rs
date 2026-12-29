//! Generated from `bot/knowledge/history.py` by tools/py2rs.py.
//!
//! History: the events and people ordinary people ask about, in a nutshell.
//!
//! The answers lane owns this domain. One Entry per event or person, keyed by the words that
//! identify it, so "who built the pyramids", "when were the pyramids built" and "pyramids of
//! giza" all reach the same answer. Facts are the short version a friend would give: the date,
//! the who and the one thing that makes it make sense. Where a date is genuinely argued about
//! (for example the end of the Hundred Years War) the answer says so instead of picking a side.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 191;
const K: u32 = 29846;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 16538;
    pub const G_entry: u32 = 16539;
    pub const G_ANSWERS: u32 = 16540;
    pub const G_COLD_WAR: u32 = 16541;
    pub const G_COLD_WAR_WINNER: u32 = 16542;
    pub const G_ASKS_WHO_WON: u32 = 16543;
    pub const G__cold_war: u32 = 16544;
    pub const G__OTHER_SEX: u32 = 16545;
    pub const G__OTHER_AGE: u32 = 16546;
    pub const G__OTHER_COUNTRY: u32 = 16547;
    pub const G__US: u32 = 16548;
    pub const G__WOMEN: u32 = 16549;
    pub const G__not_the_other_sex_or_country: u32 = 16550;
    pub const G__HISTORY_OF_THE_VOTE: u32 = 16551;
    pub const G__about_the_change: u32 = 16552;
    pub const G__WALK_THE_WALL: u32 = 16553;
    pub const G__how_long_to_walk_the_wall: u32 = 16554;
    pub const G_ENTRIES: u32 = 16555;
    pub const G_NOT_A_PERSON: u32 = 16556;
    pub const G_PERSON_ROWS: u32 = 16557;
    pub const G__row: u32 = 16558;
    pub const G_PAST: u32 = 16559;
    pub const G_MADE: u32 = 16560;
    pub const G_PAST_NAMES: u32 = 16561;
    pub const G_PAST_FOLLOW: u32 = 16562;
    pub const G_MADE_NAMES: u32 = 16563;
    pub const G_PAST_ASK: u32 = 16564;
    pub const G_MADE_ASK: u32 = 16565;
    pub const G_PAST_LONG: u32 = 16566;
    pub const G_PAST_DEAD: u32 = 16567;
    pub const G_PAST_WON: u32 = 16568;
    pub const G_PAST_BUILT: u32 = 16569;
    pub const G_NOT_THE_THING: u32 = 16570;
    pub const G__named_row: u32 = 16571;
    pub const G__said: u32 = 16572;
    pub const G_names_a_row: u32 = 16573;
    pub const G_FOLLOW_ON_ASK: u32 = 16574;
    pub const G__asks_after_a_name: u32 = 16575;
    pub const G_names_a_row_or_a_question_after_one: u32 = 16576;
    pub const G_a_short_question_about_the_last_one: u32 = 16577;
    pub const G__the_row_behind: u32 = 16578;
    pub const G_the_past_named: u32 = 16579;
    pub const G_the_inventor: u32 = 16580;
    pub const G_FIRST_ASKS: u32 = 16581;
    pub const G_FIRST_NOT_THEIRS: u32 = 16582;
    pub const G_FIRST_DEEDS: u32 = 16583;
}


pub fn _cold_war(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_won = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 1 /* [^a-z]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o1 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    v_won = V::Bool({ let mut r2 = false;
    'g2: for x3 in rt::iter(&rt::g(n::G_ASKS_WHO_WON))? {
    let v_word = x3;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 4 /*  %s  */), &v_word)?)? { r2 = true; break 'g2; }
    }
r2 });
    return Ok(rt::add(&rt::g(n::G_COLD_WAR), &if rt::truthy(&v_won) { rt::g(n::G_COLD_WAR_WINNER) } else { rt::k(K + 2 /*  */).clone() })?);
}
static SIG__cold_war: rt::Sig = rt::Sig { name: "_cold_war", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about women voting in Britain, the only vote this row has.
pub fn _not_the_other_sex_or_country(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::k(K + 2 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::lower(&rt::str(&{ let o5 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o5) { o5 } else { { let o4 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    }
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[rt::split(&rt::method(&rt::method(&rt::method(&v_text, "replace", &[rt::k(K + 6 /* ? */).clone(), rt::k(K + 0 /*   */).clone()], &[])?, "replace", &[rt::k(K + 7 /* , */).clone(), rt::k(K + 0 /*   */).clone()], &[])?, "replace", &[rt::k(K + 8 /* . */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?], &[])?;
    if !rt::meets(&v_words, &rt::g(n::G__WOMEN))? {
        return Ok(V::Bool(false));
    }
    if (rt::meets(&v_words, &rt::g(n::G__OTHER_SEX))? || rt::meets(&v_words, &rt::g(n::G__OTHER_COUNTRY))?) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&v_words, &rt::g(n::G__OTHER_AGE))? {
        return Ok(V::Bool(false));
    }
    if { let mut r6 = false;
    'g6: for x7 in rt::iter(&rt::g(n::G__US))? {
    let v_phrase = x7;
    if rt::contains(&rt::add(&rt::add(rt::k(K + 0 /*   */), &v_text)?, rt::k(K + 0 /*   */))?, &v_phrase)? { r6 = true; break 'g6; }
    }
r6 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__not_the_other_sex_or_country: rt::Sig = rt::Sig { name: "_not_the_other_sex_or_country", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A guard: the history of the vote answers a line about the change, not the age today.
pub fn _about_the_change(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_text = V::Undef;
    v_reading = { let o9 = v_reading.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::lower(&{ let o11 = rt::get(&v_reading, rt::k(K + 5 /* clean */))?; if rt::truthy(&o11) { o11 } else { { let o10 = rt::get(&v_reading, rt::k(K + 3 /* text */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    return Ok(V::Bool(!rt::is_none(&rt::method(&rt::g(n::G__HISTORY_OF_THE_VOTE), "search", &[v_text.clone()], &[])?)));
}
static SIG__about_the_change: rt::Sig = rt::Sig { name: "_about_the_change", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The walking time when the line asks to walk it, and the length of the wall otherwise.
pub fn _how_long_to_walk_the_wall(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_length = V::Undef;
    let mut v_text = V::Undef;
    v_length = rt::k(K + 9).clone();
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::str(&{ let o13 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o13) { o13 } else { { let o12 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 2 /*  */).clone() } } } }))?, rt::k(K + 0 /*   */))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__WALK_THE_WALL), "search", &[v_text.clone()], &[])?) {
        return Ok(v_length.clone());
    }
    return Ok(rt::k(K + 10).clone());
}
static SIG__how_long_to_walk_the_wall: rt::Sig = rt::Sig { name: "_how_long_to_walk_the_wall", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The table row a line names, longest name first, or None if it names none of them.
pub fn _named_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_table = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_best_len = V::Undef;
    let mut v_row = V::Undef;
    let mut v_name = V::Undef;
    if { let mut r14 = false;
    'g14: for x15 in rt::iter(&rt::g(n::G_NOT_THE_THING))? {
    let v_word = x15;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 11 /* \\b */))?, v_text.clone()], &[])?) { r14 = true; break 'g14; }
    }
r14 } {
        return Ok(V::None);
    }
    v_best = V::None;
    v_best_len = V::Int(0);
    'l17: for x16 in rt::iter(&rt::method(&v_table, "values", &[], &[])?)? {
        v_row = x16;
        if { let mut r18 = false;
        'g18: for x19 in rt::iter(&rt::method(&v_row, "get", &[rt::k(K + 12 /* off */).clone(), rt::k(K + 13).clone()], &[])?)? {
        let v_word = x19;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 11 /* \\b */))?, v_text.clone()], &[])?) { r18 = true; break 'g18; }
        }
r18 } {
            continue 'l17;
        }
        'l21: for x20 in rt::iter(&rt::index(&v_row, rt::k(K + 14 /* names */))?)? {
            v_name = x20;
            if (rt::gt(&V::int(rt::len(&v_name)?), &v_best_len)? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 11 /* \\b */))?, v_text.clone()], &[])?)) {
                let p22_0 = v_row.clone();
                let p22_1 = V::int(rt::len(&v_name)?);
                v_best = p22_0;
                v_best_len = p22_1;
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__named_row: rt::Sig = rt::Sig { name: "_named_row", params: &["table", "text"], positional: 2, vararg: false, kwarg: false };

/// The line as read, plus the words before the reader repaired them.
///
/// The reader turns a word ending in -in into -ing ("stalin" comes out "stalling", and "saladin"
/// "salading"), which would lose a name the line plainly says. A name is a name in either form,
/// so both are searched.
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_parts = V::Undef;
    v_reading = { let o24 = v_reading.clone(); if rt::truthy(&o24) { o24 } else { V::dict(rt::Dict::default()) } };
    v_parts = V::tuple(vec![rt::get(&v_reading, rt::k(K + 15 /* plain */))?, rt::get(&v_reading, rt::k(K + 5 /* clean */))?, rt::get(&v_reading, rt::k(K + 3 /* text */))?]);
    return Ok(rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&v_parts)? {
    let v_part = x26;
    if !rt::truthy(&v_part) { continue; }
    l25.push(v_part.clone());
    }
l25 })?)?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// A guard: the table takes a line only when the row it names is a row of its own.
///
/// Reading the line again at the reply is not enough. An entry a callable declines has already
/// won the line the lookup measured it against, so "why did world war one start" came back as
/// the table (and passed the war's own cause card over) even though the table said nothing
/// about it. The guard is asked while the line is being scored, so the table is not there.
pub fn names_a_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_table = a[0].clone();
    let mut v_guard = V::Undef;
    v_guard = { static SIG: rt::Sig = rt::Sig { name: "guard", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_table = v_table.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    return Ok(V::Bool(!rt::is_none(&self::_named_row(&[v_table.clone(), self::_said(&[v_reading.clone()])?])?)));
}) };
    return Ok(v_guard.clone());
}
static SIG_names_a_row: rt::Sig = rt::Sig { name: "names_a_row", params: &["table"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is a short question about somebody the last exchange already named.
pub fn _asks_after_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(!rt::is_none(&rt::method(&rt::g(n::G_FOLLOW_ON_ASK), "search", &[v_text.clone()], &[])?)));
}
static SIG__asks_after_a_name: rt::Sig = rt::Sig { name: "_asks_after_a_name", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The table's guard, which also lets through a question about the last row it named.
///
/// A bare "what did he build" names nobody, so the plain guard refuses it before the reply is
/// written and the follow-up of a history answer can never reach the table. The reply itself
/// reads memory, finds the row the last exchange named, and answers only when there is one.
pub fn names_a_row_or_a_question_after_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_table = a[0].clone();
    let mut v_guard = V::Undef;
    v_guard = { static SIG: rt::Sig = rt::Sig { name: "guard", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_table = v_table.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_text = V::Undef;
    v_text = self::_said(&[v_reading.clone()])?;
    if !rt::is_none(&self::_named_row(&[v_table.clone(), v_text.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_asks_after_a_name(&[v_text.clone()])?);
}) };
    return Ok(v_guard.clone());
}
static SIG_names_a_row_or_a_question_after_one: rt::Sig = rt::Sig { name: "names_a_row_or_a_question_after_one", params: &["table"], positional: 1, vararg: false, kwarg: false };

/// The follow-up row's guard: a short question that names nothing, about the row just named.
///
/// A long question that puts a subject of its own in the line is that subject's question, even
/// when it has a "they" in it: "why did they build the berlin wall" is the wall's row, and the
/// follow-up only took it because "they" and "build" were both there. Six words is the longest
/// a question about a pronoun runs ("when did he finish the great eastern" is more than that).
pub fn a_short_question_about_the_last_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_table = a[0].clone();
    let mut v_guard = V::Undef;
    v_guard = { static SIG: rt::Sig = rt::Sig { name: "guard", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_table = v_table.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_text = V::Undef;
    v_reading = { let o28 = v_reading.clone(); if rt::truthy(&o28) { o28 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::lower(&{ let o30 = rt::get(&v_reading, rt::k(K + 5 /* clean */))?; if rt::truthy(&o30) { o30 } else { { let o29 = rt::get(&v_reading, rt::k(K + 3 /* text */))?; if rt::truthy(&o29) { o29 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    if !rt::is_none(&self::_named_row(&[v_table.clone(), self::_said(&[v_reading.clone()])?])?) {
        return Ok(V::Bool(false));
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(6))? {
        return Ok(V::Bool(false));
    }
    return Ok(self::_asks_after_a_name(&[v_text.clone()])?);
}) };
    return Ok(v_guard.clone());
}
static SIG_a_short_question_about_the_last_one: rt::Sig = rt::Sig { name: "a_short_question_about_the_last_one", params: &["table"], positional: 1, vararg: false, kwarg: false };

/// The table row the last exchange named, when this line asks about it and names nobody.
pub fn _the_row_behind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_before = V::Undef;
    if !rt::is_none(&self::_named_row(&[rt::g(n::G_PAST), v_text.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_asks_after_a_name(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o32 = v_memory.clone(); if rt::truthy(&o32) { o32 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::isa(&v_last, &[B::dict]) {
        return Ok(V::None);
    }
    v_before = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l33: Vec<V> = Vec::new();
    for x34 in rt::iter(rt::k(K + 17))? {
    let v_key = x34;
    l33.push(rt::str(&{ let o35 = rt::get(&v_last, &v_key)?; if rt::truthy(&o35) { o35 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l33 })?)?;
    return Ok(self::_named_row(&[rt::g(n::G_PAST), v_before.clone()])?);
}
static SIG__the_row_behind: rt::Sig = rt::Sig { name: "_the_row_behind", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The table's answer to the question the line asks about the thing it names.
pub fn the_past_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_row = V::Undef;
    v_text = self::_said(&[v_reading.clone()])?;
    v_row = self::_named_row(&[rt::g(n::G_PAST), v_text.clone()])?;
    if rt::is_none(&v_row) {
        v_row = self::_the_row_behind(&[v_memory.clone(), v_text.clone()])?;
    }
    if rt::is_none(&v_row) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::get(&v_row, rt::k(K + 18 /* dead */))?) && rt::truthy(&rt::method(&rt::g(n::G_PAST_DEAD), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::index(&v_row, rt::k(K + 18 /* dead */))?);
    }
    if (rt::truthy(&rt::get(&v_row, rt::k(K + 19 /* won */))?) && rt::truthy(&rt::method(&rt::g(n::G_PAST_WON), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::index(&v_row, rt::k(K + 19 /* won */))?);
    }
    if (rt::truthy(&rt::get(&v_row, rt::k(K + 20 /* built */))?) && rt::truthy(&rt::method(&rt::g(n::G_PAST_BUILT), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::index(&v_row, rt::k(K + 20 /* built */))?);
    }
    if (rt::truthy(&rt::get(&v_row, rt::k(K + 21 /* long */))?) && rt::truthy(&rt::method(&rt::g(n::G_PAST_LONG), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::index(&v_row, rt::k(K + 21 /* long */))?);
    }
    return Ok(rt::index(&v_row, rt::k(K + 22 /* tell */))?);
}
static SIG_the_past_named: rt::Sig = rt::Sig { name: "the_past_named", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Who made the thing the line names, or None so another entry can answer.
pub fn the_inventor(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_row = V::Undef;
    v_text = { let o39 = rt::get(&{ let o41 = v_reading.clone(); if rt::truthy(&o41) { o41 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* plain */))?; if rt::truthy(&o39) { o39 } else { { let o36 = rt::get(&{ let o38 = v_reading.clone(); if rt::truthy(&o38) { o38 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 2 /*  */).clone() } } } };
    v_row = self::_named_row(&[rt::g(n::G_MADE), rt::lower(&v_text)?])?;
    return Ok(if !rt::is_none(&v_row) { rt::index(&v_row, rt::k(K + 22 /* tell */))? } else { V::None });
}
static SIG_the_inventor: rt::Sig = rt::Sig { name: "the_inventor", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 23).clone());
    rt::gset(n::G_COLD_WAR, rt::k(K + 24).clone());
    rt::gset(n::G_COLD_WAR_WINNER, rt::k(K + 25 /*  The West won it: the Soviet Union broke up in 1991. */).clone());
    rt::gset(n::G_ASKS_WHO_WON, rt::k(K + 26).clone());
    rt::gset(n::G__cold_war, rt::def(&SIG__cold_war, vec![], self::_cold_war));
    rt::gset(n::G__OTHER_SEX, rt::b(B::frozenset, &[rt::k(K + 27).clone()], &[])?);
    rt::gset(n::G__OTHER_AGE, rt::b(B::frozenset, &[rt::k(K + 28).clone()], &[])?);
    rt::gset(n::G__OTHER_COUNTRY, rt::b(B::frozenset, &[rt::k(K + 29).clone()], &[])?);
    rt::gset(n::G__US, rt::k(K + 30).clone());
    rt::gset(n::G__WOMEN, rt::b(B::frozenset, &[rt::k(K + 31).clone()], &[])?);
    rt::gset(n::G__not_the_other_sex_or_country, rt::def(&SIG__not_the_other_sex_or_country, vec![], self::_not_the_other_sex_or_country));
    rt::gset(n::G__HISTORY_OF_THE_VOTE, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G__about_the_change, rt::def(&SIG__about_the_change, vec![], self::_about_the_change));
    rt::gset(n::G__WALK_THE_WALL, rt::pattern(rt::k(K + 33 /* \\b(?:walk|walks|walking|hike|hikes|hiking|hiked)\\b */), &V::Int(2))?);
    rt::gset(n::G__how_long_to_walk_the_wall, rt::def(&SIG__how_long_to_walk_the_wall, vec![], self::_how_long_to_walk_the_wall));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i42: Vec<V> = Vec::new();
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 34 /* pyramids-giza */).clone(), rt::k(K + 35).clone(), rt::k(K + 36).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 37 /* roman-empire-split */).clone(), rt::k(K + 38).clone(), rt::k(K + 39).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 40 /* roman-empire-fall */).clone(), rt::k(K + 41).clone(), rt::k(K + 42).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 43 /* stonehenge */).clone(), rt::k(K + 44).clone(), rt::k(K + 45).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 46 /* cleopatra */).clone(), rt::k(K + 47).clone(), rt::k(K + 48).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 49 /* columbus */).clone(), rt::k(K + 50).clone(), rt::k(K + 51).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 52 /* castles */).clone(), rt::k(K + 53).clone(), rt::k(K + 54).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 55 /* magna-carta */).clone(), rt::k(K + 56).clone(), rt::k(K + 57).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 58 /* hundred-years-war */).clone(), rt::k(K + 59).clone(), rt::k(K + 60).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 61 /* black-death */).clone(), rt::k(K + 62).clone(), rt::k(K + 63).clone(), rt::k(K + 64).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 65 /* vikings */).clone(), rt::k(K + 66).clone(), rt::k(K + 67).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 68 /* printing-press */).clone(), rt::k(K + 69).clone(), rt::k(K + 70).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 71 /* renaissance */).clone(), rt::k(K + 72).clone(), rt::k(K + 73).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 74 /* shakespeare */).clone(), rt::k(K + 75).clone(), rt::k(K + 76).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 77 /* great-fire-london */).clone(), rt::k(K + 78).clone(), rt::k(K + 79).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 80 /* gunpowder-plot */).clone(), rt::k(K + 81).clone(), rt::k(K + 82).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 83 /* french-revolution */).clone(), rt::k(K + 84).clone(), rt::k(K + 85).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 86 /* the-reformation */).clone(), rt::k(K + 87).clone(), rt::k(K + 88).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 89 /* stone-age */).clone(), rt::k(K + 90).clone(), rt::k(K + 91).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 92 /* bronze-age */).clone(), rt::k(K + 93).clone(), rt::k(K + 94).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 95 /* iron-age */).clone(), rt::k(K + 96).clone(), rt::k(K + 97).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 98 /* middle-ages */).clone(), rt::k(K + 99).clone(), rt::k(K + 100).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 101 /* d-day */).clone(), rt::k(K + 102).clone(), rt::k(K + 103).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 104 /* roaring-twenties */).clone(), rt::k(K + 105).clone(), rt::k(K + 106).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 107 /* great-famine */).clone(), rt::k(K + 108).clone(), rt::k(K + 109).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 110 /* american-independence */).clone(), rt::k(K + 111).clone(), rt::k(K + 112).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 113 /* industrial-revolution */).clone(), rt::k(K + 114).clone(), rt::k(K + 115).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 116 /* telephone */).clone(), rt::k(K + 117).clone(), rt::k(K + 118).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 119 /* ww1-start */).clone(), rt::k(K + 120).clone(), rt::k(K + 121).clone(), rt::k(K + 122).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 123 /* ww1-end */).clone(), rt::k(K + 124).clone(), rt::k(K + 125).clone(), rt::k(K + 122).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 126 /* ww2-start */).clone(), rt::k(K + 127).clone(), rt::k(K + 128).clone(), rt::k(K + 122).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 129 /* ww2-end */).clone(), rt::k(K + 130).clone(), rt::k(K + 131).clone(), rt::k(K + 122).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 132 /* titanic */).clone(), rt::k(K + 133).clone(), rt::k(K + 134).clone(), rt::k(K + 135).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 136 /* titanic-lifeboats */).clone(), rt::k(K + 137).clone(), rt::k(K + 138).clone(), rt::k(K + 139).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 140 /* titanic-built */).clone(), rt::k(K + 141).clone(), rt::k(K + 142).clone(), rt::k(K + 143).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 144 /* cold-war */).clone(), rt::k(K + 145).clone(), rt::g(n::G__cold_war), rt::k(K + 146).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 147 /* berlin-wall */).clone(), rt::k(K + 148).clone(), rt::k(K + 149).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 150 /* moon-landing */).clone(), rt::k(K + 151).clone(), rt::k(K + 152).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 153 /* first-in-space */).clone(), rt::k(K + 154).clone(), rt::k(K + 155).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 156 /* mandela */).clone(), rt::k(K + 157).clone(), rt::k(K + 158).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 159 /* suffragettes */).clone(), rt::k(K + 160).clone(), rt::k(K + 161).clone(), rt::k(K + 162).clone(), V::Int(0), rt::k(K + 163).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_the_other_sex_or_country), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 164 /* the-franchise */).clone(), rt::k(K + 165).clone(), rt::k(K + 166).clone(), rt::k(K + 167).clone(), V::Int(0), rt::k(K + 168).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 169 /* vote-at-18 */).clone(), rt::k(K + 170).clone(), rt::k(K + 171).clone(), rt::k(K + 172).clone(), V::Int(0), rt::k(K + 173).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 174 /* black-vote */).clone(), rt::k(K + 175).clone(), rt::k(K + 176).clone(), rt::k(K + 177).clone(), V::Int(0), rt::k(K + 178).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 179 /* the-voting-age-changed */).clone(), rt::k(K + 180).clone(), rt::k(K + 181).clone(), rt::k(K + 182).clone(), V::Int(0), rt::k(K + 183).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__about_the_change), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 184 /* ottoman-empire */).clone(), rt::k(K + 185).clone(), rt::k(K + 186).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 187 /* apartheid */).clone(), rt::k(K + 188).clone(), rt::k(K + 189).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 190 /* first-writing */).clone(), rt::k(K + 191).clone(), rt::k(K + 192).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 193 /* crusades */).clone(), rt::k(K + 194).clone(), rt::k(K + 195).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 196 /* ancient-egypt-mummification */).clone(), rt::k(K + 197).clone(), rt::k(K + 198).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 199 /* henry-viii */).clone(), rt::k(K + 200).clone(), rt::k(K + 201).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 202 /* tudors */).clone(), rt::k(K + 203).clone(), rt::k(K + 204).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 205 /* romans-left-britain */).clone(), rt::k(K + 206).clone(), rt::k(K + 207).clone(), rt::k(K + 208).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 209 /* battle-hastings */).clone(), rt::k(K + 210).clone(), rt::k(K + 211).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 212 /* trafalgar */).clone(), rt::k(K + 213).clone(), rt::k(K + 214).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 215 /* napoleon */).clone(), rt::k(K + 216).clone(), rt::k(K + 217).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 218 /* the-blitz */).clone(), rt::k(K + 219).clone(), rt::k(K + 220).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 221 /* victorian-era */).clone(), rt::k(K + 222).clone(), rt::k(K + 223).clone(), rt::k(K + 224).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 225 /* queen-victoria */).clone(), rt::k(K + 226).clone(), rt::k(K + 227).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 228 /* churchill */).clone(), rt::k(K + 229).clone(), rt::k(K + 230).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 231 /* treaty-of-versailles */).clone(), rt::k(K + 232).clone(), rt::k(K + 233).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 234 /* chernobyl */).clone(), rt::k(K + 235).clone(), rt::k(K + 236).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 237 /* holocaust */).clone(), rt::k(K + 238).clone(), rt::k(K + 239).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 240 /* julius-caesar */).clone(), rt::k(K + 241).clone(), rt::k(K + 242).clone(), rt::k(K + 243).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 244 /* roman-empire-start */).clone(), rt::k(K + 245).clone(), rt::k(K + 246).clone(), rt::k(K + 247).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 248 /* romans-invade-britain */).clone(), rt::k(K + 249).clone(), rt::k(K + 250).clone(), rt::k(K + 251).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 252 /* space-race */).clone(), rt::k(K + 253).clone(), rt::k(K + 254).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 255 /* america-joins-ww2 */).clone(), rt::k(K + 256).clone(), rt::k(K + 257).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 258 /* aztecs */).clone(), rt::k(K + 259).clone(), rt::k(K + 260).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 261 /* silk-road */).clone(), rt::k(K + 262).clone(), rt::k(K + 263).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 264 /* gandhi */).clone(), rt::k(K + 265).clone(), rt::k(K + 266).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 267 /* great-depression */).clone(), rt::k(K + 268).clone(), rt::k(K + 269).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 270 /* slavery-abolished */).clone(), rt::k(K + 271).clone(), rt::k(K + 272).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 273 /* american-civil-war */).clone(), rt::k(K + 274).clone(), rt::k(K + 275).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 276 /* kingdom-vs-empire */).clone(), rt::k(K + 277).clone(), rt::k(K + 278).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 279 /* cromwell */).clone(), rt::k(K + 280).clone(), rt::k(K + 281).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 282 /* norman-conquest */).clone(), rt::k(K + 283).clone(), rt::k(K + 284).clone(), rt::k(K + 285).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 286 /* elizabeth-i */).clone(), rt::k(K + 287).clone(), rt::k(K + 288).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 289 /* martin-luther-king */).clone(), rt::k(K + 290).clone(), rt::k(K + 291).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 292 /* india-independence */).clone(), rt::k(K + 293).clone(), rt::k(K + 294).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 295 /* iron-curtain */).clone(), rt::k(K + 296).clone(), rt::k(K + 297).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 298 /* hitler */).clone(), rt::k(K + 299).clone(), rt::k(K + 300).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 301 /* battle-of-britain */).clone(), rt::k(K + 302).clone(), rt::k(K + 303).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 304 /* spanish-armada */).clone(), rt::k(K + 305).clone(), rt::k(K + 306).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 307 /* tudor-end */).clone(), rt::k(K + 308).clone(), rt::k(K + 309).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 310 /* romans-in-britain */).clone(), rt::k(K + 311).clone(), rt::k(K + 312).clone(), rt::k(K + 313).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 314 /* martin-luther */).clone(), rt::k(K + 315).clone(), rt::k(K + 316).clone(), rt::k(K + 317).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 318 /* first-prime-minister */).clone(), rt::k(K + 319).clone(), rt::k(K + 320).clone(), rt::k(K + 321).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 322 /* berlin-wall-built */).clone(), rt::k(K + 323).clone(), rt::k(K + 324).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 325 /* boston-tea-party */).clone(), rt::k(K + 326).clone(), rt::k(K + 327).clone(), rt::k(K + 328).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 329 /* hundred-years-war-about */).clone(), rt::k(K + 330).clone(), rt::k(K + 331).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 332 /* einstein */).clone(), rt::k(K + 333).clone(), rt::k(K + 334).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 335 /* newton */).clone(), rt::k(K + 336).clone(), rt::k(K + 337).clone(), rt::k(K + 338).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 339 /* darwin */).clone(), rt::k(K + 340).clone(), rt::k(K + 341).clone(), rt::k(K + 342).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 343 /* nightingale */).clone(), rt::k(K + 344).clone(), rt::k(K + 345).clone(), rt::k(K + 346).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 347 /* curie */).clone(), rt::k(K + 348).clone(), rt::k(K + 349).clone(), rt::k(K + 350).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 351 /* mozart */).clone(), rt::k(K + 352).clone(), rt::k(K + 353).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 354 /* beethoven */).clone(), rt::k(K + 355).clone(), rt::k(K + 356).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 357 /* van-gogh */).clone(), rt::k(K + 358).clone(), rt::k(K + 359).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 360 /* picasso */).clone(), rt::k(K + 361).clone(), rt::k(K + 362).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 363 /* da-vinci */).clone(), rt::k(K + 364).clone(), rt::k(K + 365).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 366 /* alexander-the-great */).clone(), rt::k(K + 367).clone(), rt::k(K + 368).clone(), rt::k(K + 369).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 370 /* neil-armstrong */).clone(), rt::k(K + 371).clone(), rt::k(K + 372).clone(), rt::k(K + 373).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 374 /* light-bulb */).clone(), rt::k(K + 375).clone(), rt::k(K + 376).clone(), rt::k(K + 377).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 378 /* great-wall-china */).clone(), rt::k(K + 379).clone(), rt::k(K + 380).clone(), rt::k(K + 381).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 382 /* great-wall-length */).clone(), rt::k(K + 383).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_how_long_to_walk_the_wall(&[v_understood.clone()])?)
}) }, rt::k(K + 384).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 385 /* roman-empire-duration */).clone(), rt::k(K + 386).clone(), rt::k(K + 387).clone(), rt::k(K + 388).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 389 /* cold-war-end */).clone(), rt::k(K + 390).clone(), rt::k(K + 391).clone(), rt::k(K + 392).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 393 /* ww2-winner */).clone(), rt::k(K + 394).clone(), rt::k(K + 395).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 396 /* ww1-winner */).clone(), rt::k(K + 397).clone(), rt::k(K + 398).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 399 /* ww2-deaths */).clone(), rt::k(K + 400).clone(), rt::k(K + 401).clone(), rt::k(K + 402).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 403 /* gutenberg */).clone(), rt::k(K + 404).clone(), rt::k(K + 405).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 406 /* princess-diana */).clone(), rt::k(K + 407).clone(), rt::k(K + 408).clone(), rt::k(K + 409).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 410 /* abraham-lincoln */).clone(), rt::k(K + 411).clone(), rt::k(K + 412).clone(), rt::k(K + 413).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 414 /* aristotle */).clone(), rt::k(K + 415).clone(), rt::k(K + 416).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 417 /* plato */).clone(), rt::k(K + 418).clone(), rt::k(K + 419).clone(), rt::k(K + 420).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 421 /* socrates */).clone(), rt::k(K + 422).clone(), rt::k(K + 423).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 424 /* genghis-khan */).clone(), rt::k(K + 425).clone(), rt::k(K + 426).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 427 /* karl-marx */).clone(), rt::k(K + 428).clone(), rt::k(K + 429).clone(), rt::k(K + 430).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 431 /* freud */).clone(), rt::k(K + 432).clone(), rt::k(K + 433).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 434 /* tesla */).clone(), rt::k(K + 435).clone(), rt::k(K + 436).clone(), rt::k(K + 437).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 438 /* stephen-hawking */).clone(), rt::k(K + 439).clone(), rt::k(K + 440).clone(), rt::k(K + 441).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 442 /* guy-fawkes */).clone(), rt::k(K + 443).clone(), rt::k(K + 444).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 445 /* william-the-conqueror */).clone(), rt::k(K + 446).clone(), rt::k(K + 447).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 448 /* emmeline-pankhurst */).clone(), rt::k(K + 449).clone(), rt::k(K + 450).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 451 /* joan-of-arc */).clone(), rt::k(K + 452).clone(), rt::k(K + 453).clone(), rt::k(K + 454).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 455 /* tutankhamun */).clone(), rt::k(K + 456).clone(), rt::k(K + 457).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 458 /* marie-antoinette */).clone(), rt::k(K + 459).clone(), rt::k(K + 460).clone(), rt::k(K + 461).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 462 /* amelia-earhart */).clone(), rt::k(K + 463).clone(), rt::k(K + 464).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 465 /* boudicca */).clone(), rt::k(K + 466).clone(), rt::k(K + 467).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 468 /* mother-teresa */).clone(), rt::k(K + 469).clone(), rt::k(K + 470).clone(), rt::k(K + 471).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 472 /* first-king-england */).clone(), rt::k(K + 473).clone(), rt::k(K + 474).clone(), rt::k(K + 475).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 476 /* aztecs-fall */).clone(), rt::k(K + 477).clone(), rt::k(K + 478).clone(), rt::k(K + 479).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 480 /* transatlantic-slave-trade */).clone(), rt::k(K + 481).clone(), rt::k(K + 482).clone(), rt::k(K + 483).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 484 /* korean-war */).clone(), rt::k(K + 485).clone(), rt::k(K + 486).clone(), rt::k(K + 487).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 488 /* dust-bowl */).clone(), rt::k(K + 489).clone(), rt::k(K + 490).clone(), rt::k(K + 491).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 492 /* waterloo */).clone(), rt::k(K + 493).clone(), rt::k(K + 494).clone(), rt::k(K + 495).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 496 /* ireland-partition */).clone(), rt::k(K + 497).clone(), rt::k(K + 498).clone(), rt::k(K + 499).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 500 /* inca-empire */).clone(), rt::k(K + 501).clone(), rt::k(K + 502).clone(), rt::k(K + 503).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 504 /* anglo-saxons */).clone(), rt::k(K + 505).clone(), rt::k(K + 506).clone(), rt::k(K + 507).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 508 /* enlightenment */).clone(), rt::k(K + 509).clone(), rt::k(K + 510).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 511 /* opium-war */).clone(), rt::k(K + 512).clone(), rt::k(K + 513).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i42.push(crate::knowledge::lookup::entry(&[rt::k(K + 514 /* soviet-collapse */).clone(), rt::k(K + 515).clone(), rt::k(K + 516).clone(), rt::k(K + 517).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i42 }));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_NOT_A_PERSON, rt::k(K + 518).clone());
    rt::gset(n::G_PERSON_ROWS, rt::b(B::frozenset, &[rt::k(K + 519).clone()], &[])?);
    'l44: for x43 in rt::iter(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?)? {
        rt::gset(n::G__row, x43);
        if rt::contains(&rt::g_checked(n::G_PERSON_ROWS, "PERSON_ROWS")?, &rt::getattr(&rt::g_checked(n::G__row, "_row")?, "id")?)? {
            let w45 = rt::add(&rt::getattr(&rt::g_checked(n::G__row, "_row")?, "avoid")?, &rt::g_checked(n::G_NOT_A_PERSON, "NOT_A_PERSON")?)?;
            rt::setattr(&rt::g_checked(n::G__row, "_row")?, "avoid", w45)?;
        }
    }
    rt::gset(n::G_PAST, rt::k(K + 520).clone());
    rt::gset(n::G_MADE, rt::k(K + 521).clone());
    rt::gset(n::G_PAST_NAMES, V::tuple({ let mut l46: Vec<V> = Vec::new();
    for x47 in rt::iter(&rt::method(&rt::g_checked(n::G_PAST, "PAST")?, "values", &[], &[])?)? {
    let v_row = x47;
    for x48 in rt::iter(&rt::index(&v_row, rt::k(K + 14 /* names */))?)? {
    let v_name = x48;
    l46.push(v_name.clone());
    }
    }
l46 }));
    rt::gset(n::G_PAST_FOLLOW, rt::k(K + 522).clone());
    rt::gset(n::G_MADE_NAMES, V::tuple({ let mut l49: Vec<V> = Vec::new();
    for x50 in rt::iter(&rt::method(&rt::g_checked(n::G_MADE, "MADE")?, "values", &[], &[])?)? {
    let v_row = x50;
    for x51 in rt::iter(&rt::index(&v_row, rt::k(K + 14 /* names */))?)? {
    let v_name = x51;
    l49.push(v_name.clone());
    }
    }
l49 }));
    rt::gset(n::G_PAST_ASK, rt::k(K + 523).clone());
    rt::gset(n::G_MADE_ASK, rt::k(K + 524).clone());
    rt::gset(n::G_PAST_LONG, rt::pattern(rt::k(K + 525 /* \\b(?:how long|long|lasted|last)\\b */), &V::Int(2))?);
    rt::gset(n::G_PAST_DEAD, rt::pattern(rt::k(K + 526), &V::Int(2))?);
    rt::gset(n::G_PAST_WON, rt::pattern(rt::k(K + 527 /* \\b(?:who won|won|win|winner|victor|beat|defeat|defeated)\\b */), &V::Int(2))?);
    rt::gset(n::G_PAST_BUILT, rt::pattern(rt::k(K + 528), &V::Int(2))?);
    rt::gset(n::G_NOT_THE_THING, rt::k(K + 529).clone());
    rt::gset(n::G__named_row, rt::def(&SIG__named_row, vec![], self::_named_row));
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G_names_a_row, rt::def(&SIG_names_a_row, vec![], self::names_a_row));
    rt::gset(n::G_FOLLOW_ON_ASK, rt::pattern(rt::k(K + 530), &V::Int(2))?);
    rt::gset(n::G__asks_after_a_name, rt::def(&SIG__asks_after_a_name, vec![], self::_asks_after_a_name));
    rt::gset(n::G_names_a_row_or_a_question_after_one, rt::def(&SIG_names_a_row_or_a_question_after_one, vec![], self::names_a_row_or_a_question_after_one));
    rt::gset(n::G_a_short_question_about_the_last_one, rt::def(&SIG_a_short_question_about_the_last_one, vec![], self::a_short_question_about_the_last_one));
    rt::gset(n::G__the_row_behind, rt::def(&SIG__the_row_behind, vec![], self::_the_row_behind));
    rt::gset(n::G_the_past_named, rt::def(&SIG_the_past_named, vec![], self::the_past_named));
    rt::gset(n::G_the_inventor, rt::def(&SIG_the_inventor, vec![], self::the_inventor));
    rt::gset(n::G_FIRST_ASKS, rt::k(K + 531).clone());
    rt::gset(n::G_FIRST_NOT_THEIRS, rt::k(K + 532).clone());
    rt::gset(n::G_FIRST_DEEDS, rt::k(K + 533).clone());
    let mut y52 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z52 = V::list({ let mut i53: Vec<V> = Vec::new();
i53.extend(rt::collect(&V::list({ let mut l54: Vec<V> = Vec::new();
    for x55 in rt::iter(&rt::g_checked(n::G_FIRST_DEEDS, "FIRST_DEEDS")?)? {
    let v_deed = x55;
    l54.push(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 534 /* first-to- */), &rt::method(&rt::index(&rt::index(&v_deed, &V::Int(0))?, &V::Int(0))?, "replace", &[rt::k(K + 0 /*   */).clone(), rt::k(K + 535 /* - */).clone()], &[])?)?, V::tuple(vec![rt::index(&v_deed, &V::Int(0))?, rt::g_checked(n::G_FIRST_ASKS, "FIRST_ASKS")?]), rt::index(&v_deed, &V::Int(1))?, rt::g_checked(n::G_FIRST_NOT_THEIRS, "FIRST_NOT_THEIRS")?, V::Int(0), rt::g_checked(n::G_FIRST_ASKS, "FIRST_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l54 }))?); i53 });
    rt::iadd(&mut y52, &z52)?;
    rt::gset(n::G_ENTRIES, y52);
    Ok(())
}

fn init_3() -> R<()> {
    let mut y56 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z56 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 536 /* the-past-named */).clone(), V::tuple(vec![rt::g_checked(n::G_PAST_NAMES, "PAST_NAMES")?, rt::g_checked(n::G_PAST_ASK, "PAST_ASK")?]), rt::g(n::G_the_past_named), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::names_a_row_or_a_question_after_one(&[rt::g_checked(n::G_PAST, "PAST")?])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 537 /* the-past-follow-on */).clone(), V::tuple(vec![rt::g_checked(n::G_PAST_FOLLOW, "PAST_FOLLOW")?, rt::g_checked(n::G_PAST_ASK, "PAST_ASK")?]), rt::g(n::G_the_past_named), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::a_short_question_about_the_last_one(&[rt::g_checked(n::G_PAST, "PAST")?])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 538 /* who-invented-it */).clone(), V::tuple(vec![rt::g_checked(n::G_MADE_NAMES, "MADE_NAMES")?, rt::g_checked(n::G_MADE_ASK, "MADE_ASK")?]), rt::g(n::G_the_inventor), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::names_a_row(&[rt::g_checked(n::G_MADE, "MADE")?])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y56, &z56)?;
    rt::gset(n::G_ENTRIES, y56);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    Ok(())
}
