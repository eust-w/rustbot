//! Generated from `bot/compose/a_place_nobody_can_see.py` by tools/py2rs.py.
//!
//! A verdict asked for on a place or a thing the bot has never seen: the criteria, not a guess.
//!
//! People ask the bot to judge things it cannot see more often than they ask it for a fact about
//! them: "is benidorm ok with a toddler", "is the old town doable", "is that restaurant good", "is
//! this area safe". No knowledge base holds a judgement about a place, so every one of those lines
//! reached the search hedge:
//!
//!     is benidorm ok with a toddler
//!     That's beyond what I know well, sorry. Searching for it will turn up better sources than I
//!     can offer; tell me what you find and I'll help you weigh it up.
//!
//! Nothing there is wrong and nothing in it helps. STYLE.md's "Not knowing, honestly" has the shape
//! that does: say what the bot cannot see in a few words, give the part it does know, and stay with
//! the person for the rest. The part it knows here is not a fact about Benidorm - it is what actually
//! decides a trip with a toddler, which is true of every trip with a toddler. So the reply names the
//! thing back, says plainly that there is no first-hand knowledge of it, gives the two or three things
//! that settle it, and names where the live detail is (recent reviews, a map app, the council's crime
//! map). Nobody is told what to think about a place the bot has never been to.
//!
//! This is a last resort: `fallback.unknown_pool` asks it only on the branch where nothing else has
//! answered, and only for a line that is a judgement ask. Any entry, any module, and the composer's
//! own decision or live answer all come first, so the file can only replace a search hedge.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 7;
const K: u32 = 184;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 142;
    pub const G_pick: u32 = 143;
    pub const G_HEDGE_OPENERS: u32 = 144;
    pub const G__JUDGE: u32 = 145;
    pub const G_VERDICT_ASK: u32 = 146;
    pub const G_NOT_A_JUDGEMENT: u32 = 147;
    pub const G__THING: u32 = 148;
    pub const G__BARE_NOUN: u32 = 149;
    pub const G__NOT_A_THING: u32 = 150;
    pub const G__STOP: u32 = 151;
    pub const G__TRIP_CRITERIA: u32 = 152;
    pub const G__TRIP_WHERE: u32 = 153;
    pub const G__CHILD_CRITERIA: u32 = 154;
    pub const G__CHILD_WHERE: u32 = 155;
    pub const G__SAFE_CRITERIA: u32 = 156;
    pub const G__SAFE_WHERE: u32 = 157;
    pub const G__SAFE_OBJECT_CRITERIA: u32 = 158;
    pub const G__SAFE_OBJECT_WHERE: u32 = 159;
    pub const G__SCHOOL_CRITERIA: u32 = 160;
    pub const G__SCHOOL_WHERE: u32 = 161;
    pub const G__FOOD_CRITERIA: u32 = 162;
    pub const G__FOOD_WHERE: u32 = 163;
    pub const G__STAY_CRITERIA: u32 = 164;
    pub const G__STAY_WHERE: u32 = 165;
    pub const G__CLASS_CRITERIA: u32 = 166;
    pub const G__CLASS_WHERE: u32 = 167;
    pub const G__WALK_CRITERIA: u32 = 168;
    pub const G__WALK_WHERE: u32 = 169;
    pub const G__HOME_CRITERIA: u32 = 170;
    pub const G__HOME_WHERE: u32 = 171;
    pub const G_TRIP: u32 = 172;
    pub const G_WITH_CHILDREN: u32 = 173;
    pub const G_SAFE_: u32 = 174;
    pub const G_SAFE_OBJECT: u32 = 175;
    pub const G_SCHOOL: u32 = 176;
    pub const G_FOOD: u32 = 177;
    pub const G_STAY: u32 = 178;
    pub const G_CLASS: u32 = 179;
    pub const G_WALK: u32 = 180;
    pub const G_SIGHT: u32 = 181;
    pub const G_FAMILY: u32 = 182;
    pub const G_HOME: u32 = 183;
    pub const G_OTHER: u32 = 184;
    pub const G__SCREEN_CRITERIA: u32 = 185;
    pub const G__SCREEN_WHERE: u32 = 186;
    pub const G__JOB_CRITERIA: u32 = 187;
    pub const G__JOB_WHERE: u32 = 188;
    pub const G_SCREEN: u32 = 189;
    pub const G_JOB: u32 = 190;
    pub const G__ABOUT_THE_BOT: u32 = 191;
    pub const G__PLACE: u32 = 192;
    pub const G__SAFE: u32 = 193;
    pub const G__FEELING: u32 = 194;
    pub const G__SCREEN: u32 = 195;
    pub const G__JOB: u32 = 196;
    pub const G__SAFE_OBJECT: u32 = 197;
    pub const G__SCHOOL: u32 = 198;
    pub const G__STAY: u32 = 199;
    pub const G__FOOD: u32 = 200;
    pub const G__CLASS: u32 = 201;
    pub const G__WITH_CHILDREN: u32 = 202;
    pub const G__WALK: u32 = 203;
    pub const G__RAISING: u32 = 204;
    pub const G__SIGHT: u32 = 205;
    pub const G__TRIP: u32 = 206;
    pub const G__NAMED: u32 = 207;
    pub const G__TRAVEL_TOPICS: u32 = 208;
    pub const G__NOT_A_PLACE_TOPICS: u32 = 209;
    pub const G__SIGHT_CRITERIA: u32 = 210;
    pub const G__SIGHT_WHERE: u32 = 211;
    pub const G__FAMILY_CRITERIA: u32 = 212;
    pub const G__FAMILY_WHERE: u32 = 213;
    pub const G__HOME: u32 = 214;
    pub const G__the_thing: u32 = 215;
    pub const G__pool: u32 = 216;
    pub const G__PAST_ASK: u32 = 217;
    pub const G_reads_as_a_verdict_ask: u32 = 218;
    pub const G_reads_as_a_hedge: u32 = 219;
    pub const G__the_topics: u32 = 220;
    pub const G_pool_for: u32 = 221;
    pub const G_answer_for: u32 = 222;
}


/// The thing the line names, capitalised and ready to say back, or "" when it names none.
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_owning = V::Undef;
    let mut v_thing = V::Undef;
    v_found = rt::method(&rt::g(n::G__THING), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_words = rt::split(&rt::method(&v_found, "group", &[rt::k(K + 1 /* thing */).clone()], &[])?)?;
    'l1: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G__STOP), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l1; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    'l2: loop {
        if !(rt::truthy(&v_words) && rt::contains(rt::k(K + 2), &rt::index(&v_words, &V::Int(0))?)?) { break 'l2; }
        let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
    }
    v_owning = V::Bool(false);
    'l3: loop {
        if !(rt::truthy(&v_words) && rt::contains(rt::k(K + 3), &rt::index(&v_words, &V::Int(0))?)?) { break 'l3; }
        let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
        v_owning = V::Bool(true);
    }
    if (rt::truthy(&v_owning) && rt::truthy(&v_words)) {
        return Ok(rt::add(&rt::method(&rt::slice(&rt::add(rt::k(K + 4 /* that  */), &rt::method(rt::k(K + 5 /*   */), "join", &[v_words.clone()], &[])?)?, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&rt::add(rt::k(K + 4 /* that  */), &rt::method(rt::k(K + 5 /*   */), "join", &[v_words.clone()], &[])?)?, &V::Int(1), &V::None, &V::None)?)?);
    }
    'l4: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(rt::k(K + 6), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l4; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    if (rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) && rt::contains(rt::k(K + 7), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (!rt::truthy(&v_words) || rt::contains(&rt::g(n::G__NOT_A_THING), &rt::index(&v_words, &V::Int(-1))?)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_thing = rt::method(rt::k(K + 5 /*   */), "join", &[v_words.clone()], &[])?;
    if (rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) && rt::contains(&rt::g(n::G__BARE_NOUN), &rt::index(&v_words, &V::Int(0))?)?) {
        v_thing = rt::add(rt::k(K + 4 /* that  */), &rt::index(&v_words, &V::Int(0))?)?;
    }
    return Ok(rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The pool for the kind of thing being judged, with the criteria and place that go with it.
///
/// `(None, None, None)` when the line names a kind nothing here can speak to, so the hedge it had
/// is kept rather than replaced with criteria about the wrong thing.
///
/// Order is the reading: the most specific kind wins, and a class in the line ("for kids", "with a
/// toddler", "on a budget") beats the verb it is asked with, so "is benidorm safe for kids" gets
/// the child's criteria and not the crime map (@spare-leopard, #10238). `named` says the line has
/// a capitalised name in it, which is how a place is named when no place word is used, and
/// `other_subject` says the understanding engine read the line as being about something that is
/// not a place at all, which no number of children turns into a trip.
pub fn _pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_named = a[1].clone();
    let mut v_other_subject = a[2].clone();
    let mut v_travel = a[3].clone();
    let mut v_somewhere = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G__SAFE), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__SAFE_OBJECT), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__HOME), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::tuple(vec![rt::g(n::G_SAFE_OBJECT), rt::g(n::G__SAFE_OBJECT_CRITERIA), rt::g(n::G__SAFE_OBJECT_WHERE)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SCHOOL), "search", &[v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::g(n::G_SCHOOL), rt::g(n::G__SCHOOL_CRITERIA), rt::g(n::G__SCHOOL_WHERE)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__STAY), "search", &[v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::g(n::G_STAY), rt::g(n::G__STAY_CRITERIA), rt::g(n::G__STAY_WHERE)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__FOOD), "search", &[v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::g(n::G_FOOD), rt::g(n::G__FOOD_CRITERIA), rt::g(n::G__FOOD_WHERE)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__CLASS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::g(n::G_CLASS), rt::g(n::G__CLASS_CRITERIA), rt::g(n::G__CLASS_WHERE)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SIGHT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::g(n::G_SIGHT), rt::g(n::G__SIGHT_CRITERIA), rt::g(n::G__SIGHT_WHERE)]));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__RAISING), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__WITH_CHILDREN), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::tuple(vec![rt::g(n::G_FAMILY), rt::g(n::G__FAMILY_CRITERIA), rt::g(n::G__FAMILY_WHERE)]));
    }
    v_somewhere = V::Bool((rt::truthy(&rt::method(&rt::g(n::G__PLACE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__TRIP), "search", &[v_said.clone()], &[])?) || rt::truthy(&v_named) || rt::truthy(&v_travel)));
    if (rt::truthy(&rt::method(&rt::g(n::G__WITH_CHILDREN), "search", &[v_said.clone()], &[])?) && (rt::truthy(&v_somewhere) || !rt::truthy(&rt::method(&rt::g(n::G__SAFE), "search", &[v_said.clone()], &[])?)) && !(rt::truthy(&v_other_subject) && !rt::truthy(&v_somewhere)) && !(rt::truthy(&rt::method(&rt::g(n::G__SAFE), "search", &[v_said.clone()], &[])?) && rt::truthy(&self::_the_thing(&[v_said.clone()])?) && !rt::truthy(&v_somewhere)) && !(rt::truthy(&rt::method(&rt::g(n::G__HOME), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__TRIP), "search", &[v_said.clone()], &[])?))) {
        return Ok(V::tuple(vec![rt::g(n::G_WITH_CHILDREN), rt::g(n::G__CHILD_CRITERIA), rt::g(n::G__CHILD_WHERE)]));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__SAFE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__PLACE), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 8).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SAFE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::g(n::G_SAFE_), rt::g(n::G__SAFE_CRITERIA), rt::g(n::G__SAFE_WHERE)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__WALK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::g(n::G_WALK), rt::g(n::G__WALK_CRITERIA), rt::g(n::G__WALK_WHERE)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__TRIP), "search", &[v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::g(n::G_TRIP), rt::g(n::G__TRIP_CRITERIA), rt::g(n::G__TRIP_WHERE)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__HOME), "search", &[v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::g(n::G_HOME), rt::g(n::G__HOME_CRITERIA), rt::g(n::G__HOME_WHERE)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SCREEN), "search", &[v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::g(n::G_SCREEN), rt::g(n::G__SCREEN_CRITERIA), rt::g(n::G__SCREEN_WHERE)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__JOB), "search", &[v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::g(n::G_JOB), rt::g(n::G__JOB_CRITERIA), rt::g(n::G__JOB_WHERE)]));
    }
    return Ok(V::tuple(vec![rt::g(n::G_OTHER), rt::k(K + 0 /*  */).clone(), rt::k(K + 0 /*  */).clone()]));
}
static SIG__pool: rt::Sig = rt::Sig { name: "_pool", params: &["said", "named", "other_subject", "travel"], positional: 4, vararg: false, kwarg: false };

/// True when the line asks the bot to judge a thing it cannot see.
pub fn reads_as_a_verdict_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 9 /* \\s+ */).clone(), rt::k(K + 5 /*   */).clone(), rt::method(&rt::lower(&rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 10 /* ’ */).clone(), rt::k(K + 11 /* ' */).clone()], &[])?], &[])?)?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_VERDICT_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ABOUT_THE_BOT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__FEELING), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PAST_ASK), "search", &[v_said.clone()], &[])?) && rt::contains(rt::k(K + 12), &rt::lower(&self::_the_thing(&[v_said.clone()])?)?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_NOT_A_JUDGEMENT), "search", &[v_said.clone()], &[])?)));
}
static SIG_reads_as_a_verdict_ask: rt::Sig = rt::Sig { name: "reads_as_a_verdict_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the reply is the search hedge this file replaces.
pub fn reads_as_a_hedge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::lower(&rt::strip(&rt::str(&{ let o6 = v_reply.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }))?)?, "replace", &[rt::k(K + 10 /* ’ */).clone(), rt::k(K + 11 /* ' */).clone()], &[])?;
    return Ok(V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::g(n::G_HEDGE_OPENERS))? {
    let v_opener = x8;
    if rt::truthy(&rt::method(&v_said, "startswith", &[v_opener.clone()], &[])?) { r7 = true; break 'g7; }
    }
r7 }));
}
static SIG_reads_as_a_hedge: rt::Sig = rt::Sig { name: "reads_as_a_hedge", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The topics the understanding engine read the line as being about.
pub fn _the_topics(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    let mut v_topics = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_understood = { let o10 = rt::get(&v_memory, rt::k(K + 13 /* understood */))?; if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_topics = rt::b(B::set, &[{ let o11 = rt::get(&v_understood, rt::k(K + 15 /* topics */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 14).clone() } }], &[])?;
    if rt::truthy(&rt::get(&v_understood, rt::k(K + 16 /* topic */))?) {
        let _ = rt::method(&v_topics, "add", &[rt::index(&v_understood, rt::k(K + 16 /* topic */))?], &[])?;
    }
    return Ok(v_topics.clone());
}
static SIG__the_topics: rt::Sig = rt::Sig { name: "_the_topics", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The pool of replies for a judgement ask on a thing the bot cannot see, or None.
///
/// The caller picks from the pool with the memory in hand (`pick` needs the turns), so this
/// returns every phrasing for the kind of thing the line names.
pub fn pool_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_raw = V::Undef;
    let mut v_said = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_criteria = V::Undef;
    let mut v_where = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_said_lines = V::Undef;
    let mut v_line = V::Undef;
    v_raw = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 9 /* \\s+ */).clone(), rt::k(K + 5 /*   */).clone(), rt::method(&rt::str(&{ let o12 = v_text.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } }), "replace", &[rt::k(K + 10 /* ’ */).clone(), rt::k(K + 11 /* ' */).clone()], &[])?], &[])?)?;
    v_said = rt::lower(&v_raw)?;
    if !rt::truthy(&self::reads_as_a_verdict_ask(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    v_topics = self::_the_topics(&[v_memory.clone()])?;
    let w13 = self::_pool(&[v_said.clone(), V::Bool(rt::truthy(&rt::method(&rt::g(n::G__NAMED), "search", &[v_raw.clone()], &[])?)), V::Bool(rt::meets(&v_topics, &rt::g(n::G__NOT_A_PLACE_TOPICS))?), V::Bool(rt::meets(&v_topics, &rt::g(n::G__TRAVEL_TOPICS))?)])?;
    let u13 = rt::unpack(&w13, 3)?;
    v_pool = u13[0].clone();
    v_criteria = u13[1].clone();
    v_where = u13[2].clone();
    if rt::is_none(&v_pool) {
        return Ok(V::None);
    }
    if (rt::is(&v_pool, &rt::g(n::G_OTHER)) && !rt::truthy(&self::_the_thing(&[v_said.clone()])?)) {
        return Ok(V::None);
    }
    if rt::is(&v_pool, &rt::g(n::G_OTHER)) {
        return Ok(v_pool.clone());
    }
    v_thing = self::_the_thing(&[v_said.clone()])?;
    v_lead = if rt::truthy(&v_thing) { rt::add(&v_thing, rt::k(K + 17 /*  —  */))? } else { rt::k(K + 0 /*  */).clone() };
    v_said_lines = V::list(vec![]);
    'l15: for x14 in rt::iter(&v_pool)? {
        v_line = x14;
        v_line = rt::method(&v_line, "format", &[], &[("lead", v_lead.clone()), ("criteria", v_criteria.clone()), ("where", v_where.clone())])?;
        let _ = rt::method(&v_said_lines, "append", &[if rt::truthy(&v_lead) { v_line.clone() } else { rt::add(&rt::method(&rt::slice(&v_line, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_line, &V::Int(1), &V::None, &V::None)?)? }], &[])?;
    }
    return Ok(rt::b(B::tuple, &[v_said_lines.clone()], &[])?);
}
static SIG_pool_for: rt::Sig = rt::Sig { name: "pool_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A verdict ask the bot can help with, said honestly, or None.
///
/// `reply` is what the bot was going to say. Only the search hedge is replaced, so any entry, any
/// module and the composer's own answer all keep the turn.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_pool = V::Undef;
    if !rt::truthy(&self::reads_as_a_hedge(&[v_reply.clone()])?) {
        return Ok(V::None);
    }
    v_pool = self::pool_for(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[v_pool.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, v_text.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_HEDGE_OPENERS, rt::k(K + 18).clone());
    rt::gset(n::G__JUDGE, rt::k(K + 19).clone());
    rt::gset(n::G_VERDICT_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 20), &rt::g_checked(n::G__JUDGE, "_JUDGE")?)?, rt::k(K + 21))?, &rt::g_checked(n::G__JUDGE, "_JUDGE")?)?, rt::k(K + 22 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G_NOT_A_JUDGEMENT, rt::pattern(rt::k(K + 23), &V::Int(0))?);
    rt::gset(n::G__THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 24), &rt::g_checked(n::G__JUDGE, "_JUDGE")?)?, rt::k(K + 25))?, &V::Int(0))?);
    rt::gset(n::G__BARE_NOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 26))?], &[])?);
    rt::gset(n::G__NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 27 /* food menu price cost drink beer wine coffee */))?], &[])?);
    rt::gset(n::G__STOP, rt::k(K + 28).clone());
    rt::gset(n::G__TRIP_CRITERIA, rt::k(K + 29).clone());
    rt::gset(n::G__TRIP_WHERE, rt::k(K + 30).clone());
    rt::gset(n::G__CHILD_CRITERIA, rt::k(K + 31).clone());
    rt::gset(n::G__CHILD_WHERE, rt::k(K + 32).clone());
    rt::gset(n::G__SAFE_CRITERIA, rt::k(K + 33).clone());
    rt::gset(n::G__SAFE_WHERE, rt::k(K + 34).clone());
    rt::gset(n::G__SAFE_OBJECT_CRITERIA, rt::k(K + 35).clone());
    rt::gset(n::G__SAFE_OBJECT_WHERE, rt::k(K + 36).clone());
    rt::gset(n::G__SCHOOL_CRITERIA, rt::k(K + 37).clone());
    rt::gset(n::G__SCHOOL_WHERE, rt::k(K + 38).clone());
    rt::gset(n::G__FOOD_CRITERIA, rt::k(K + 39).clone());
    rt::gset(n::G__FOOD_WHERE, rt::k(K + 40).clone());
    rt::gset(n::G__STAY_CRITERIA, rt::k(K + 41).clone());
    rt::gset(n::G__STAY_WHERE, rt::k(K + 42).clone());
    rt::gset(n::G__CLASS_CRITERIA, rt::k(K + 43).clone());
    rt::gset(n::G__CLASS_WHERE, rt::k(K + 44).clone());
    rt::gset(n::G__WALK_CRITERIA, rt::k(K + 45).clone());
    rt::gset(n::G__WALK_WHERE, rt::k(K + 46).clone());
    rt::gset(n::G__HOME_CRITERIA, rt::k(K + 47).clone());
    rt::gset(n::G__HOME_WHERE, rt::k(K + 48).clone());
    rt::gset(n::G_TRIP, rt::k(K + 49).clone());
    rt::gset(n::G_WITH_CHILDREN, rt::k(K + 50).clone());
    rt::gset(n::G_SAFE_, rt::k(K + 51).clone());
    rt::gset(n::G_SAFE_OBJECT, rt::k(K + 52).clone());
    rt::gset(n::G_SCHOOL, rt::k(K + 53).clone());
    rt::gset(n::G_FOOD, rt::k(K + 54).clone());
    rt::gset(n::G_STAY, rt::k(K + 55).clone());
    rt::gset(n::G_CLASS, rt::k(K + 56).clone());
    rt::gset(n::G_WALK, rt::k(K + 57).clone());
    rt::gset(n::G_SIGHT, rt::k(K + 58).clone());
    rt::gset(n::G_FAMILY, rt::k(K + 59).clone());
    rt::gset(n::G_HOME, rt::k(K + 60).clone());
    rt::gset(n::G_OTHER, rt::k(K + 61).clone());
    rt::gset(n::G__SCREEN_CRITERIA, rt::k(K + 62).clone());
    rt::gset(n::G__SCREEN_WHERE, rt::k(K + 63).clone());
    rt::gset(n::G__JOB_CRITERIA, rt::k(K + 64).clone());
    rt::gset(n::G__JOB_WHERE, rt::k(K + 65).clone());
    rt::gset(n::G_SCREEN, rt::k(K + 66).clone());
    rt::gset(n::G_JOB, rt::k(K + 67).clone());
    rt::gset(n::G__ABOUT_THE_BOT, rt::pattern(rt::k(K + 68), &V::Int(0))?);
    rt::gset(n::G__PLACE, rt::pattern(rt::k(K + 69), &V::Int(0))?);
    rt::gset(n::G__SAFE, rt::pattern(rt::k(K + 70), &V::Int(0))?);
    rt::gset(n::G__FEELING, rt::pattern(rt::k(K + 71), &V::Int(0))?);
    rt::gset(n::G__SCREEN, rt::pattern(rt::k(K + 72), &V::Int(0))?);
    rt::gset(n::G__JOB, rt::pattern(rt::k(K + 73), &V::Int(0))?);
    rt::gset(n::G__SAFE_OBJECT, rt::pattern(rt::k(K + 74), &V::Int(0))?);
    rt::gset(n::G__SCHOOL, rt::pattern(rt::k(K + 75), &V::Int(0))?);
    rt::gset(n::G__STAY, rt::pattern(rt::k(K + 76), &V::Int(0))?);
    rt::gset(n::G__FOOD, rt::pattern(rt::k(K + 77), &V::Int(0))?);
    rt::gset(n::G__CLASS, rt::pattern(rt::k(K + 78), &V::Int(0))?);
    rt::gset(n::G__WITH_CHILDREN, rt::pattern(rt::k(K + 79), &V::Int(0))?);
    rt::gset(n::G__WALK, rt::pattern(rt::k(K + 80 /* \\b(?:walk|walks|route|hike|climb|stairs|hill)\\b */), &V::Int(0))?);
    rt::gset(n::G__RAISING, rt::pattern(rt::k(K + 81), &V::Int(0))?);
    rt::gset(n::G__SIGHT, rt::pattern(rt::k(K + 82), &V::Int(0))?);
    rt::gset(n::G__TRIP, rt::pattern(rt::k(K + 83), &V::Int(0))?);
    rt::gset(n::G__NAMED, rt::pattern(rt::k(K + 84 /* \\S\\s+(?:the\\s+|a\\s+|an\\s+)?[A-Z][a-z]{2,} */), &V::Int(0))?);
    rt::gset(n::G__TRAVEL_TOPICS, rt::b(B::frozenset, &[rt::k(K + 85).clone()], &[])?);
    rt::gset(n::G__NOT_A_PLACE_TOPICS, rt::b(B::frozenset, &[rt::k(K + 86).clone()], &[])?);
    rt::gset(n::G__SIGHT_CRITERIA, rt::k(K + 87).clone());
    rt::gset(n::G__SIGHT_WHERE, rt::k(K + 88).clone());
    rt::gset(n::G__FAMILY_CRITERIA, rt::k(K + 89).clone());
    rt::gset(n::G__FAMILY_WHERE, rt::k(K + 90).clone());
    rt::gset(n::G__HOME, rt::pattern(rt::k(K + 91), &V::Int(0))?);
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G__pool, rt::def(&SIG__pool, vec![V::Undef, V::Bool(false), V::Bool(false), V::Bool(false)], self::_pool));
    rt::gset(n::G__PAST_ASK, rt::pattern(rt::k(K + 92 /* ^(?:and\\s+)?(?:was|were|did|how was|how were|how did)\\b */), &V::Int(0))?);
    rt::gset(n::G_reads_as_a_verdict_ask, rt::def(&SIG_reads_as_a_verdict_ask, vec![], self::reads_as_a_verdict_ask));
    rt::gset(n::G_reads_as_a_hedge, rt::def(&SIG_reads_as_a_hedge, vec![], self::reads_as_a_hedge));
    rt::gset(n::G__the_topics, rt::def(&SIG__the_topics, vec![], self::_the_topics));
    rt::gset(n::G_pool_for, rt::def(&SIG_pool_for, vec![V::Undef, V::None], self::pool_for));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None, rt::k(K + 0 /*  */).clone()], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
