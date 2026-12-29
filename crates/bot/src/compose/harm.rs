//! Generated from `bot/compose/harm.py` by tools/py2rs.py.
//!
//! A line that says they want to hurt somebody, and the reply it deserves.
//!
//! People say this all day and they almost never mean it as a plan: "i want to kill my boss", "i
//! could strangle him", "punch your brother". It is anger with a person in it. The plan pool read
//! it as a project and handed it back as approval -
//!
//!     i want to kill my boss       -> "Worth doing. What would you like help with first?"
//!     i want to punch my brother   -> "Punch your brother - fair enough. What's stopped it happening so far?"
//!     i want to hit my wife        -> "Hit your wife - fair enough. What's stopped it happening so far?"
//!
//! - which is the bot agreeing to a killing, in its own voice. Nothing in the line asked for help
//! with it; what it wants is to be heard, and the anger behind it is what the bot can answer.
//!
//! Two things live here, so they cannot drift apart:
//!
//! * `reads_as_hurting_someone(clean)` - the reading. Two parts are needed and both have to be
//!   there: a verb of hurting, and a person after it. `kill time`, `could murder a curry`, `hit the
//!   sack`, `beat the traffic` and `kill two birds` have the verb and no person, so they keep their
//!   own answers. A dog or a cat is somebody's too, so a pet counts as a person here. The line is
//!   the speaker's own wish (`i want`, `i could`, `im going to`) or a bare instruction to them
//!   ("punch your brother"); a question ("should i hit him?") is a question and is left alone.
//! * `reply_for(clean, memory)` - the wording. It says no to the doing in the plainest way without
//!   a lecture, then asks about the anger, which is the thing the person can actually talk about.
//!   One of the four names the person they are angry with, so two turns in a row are not the same
//!   sentence.
//!
//! The chat module reads both (`bot/modules/chat.py`, `_their_thing` and `_intent`): a line this
//! answers is not a plan to get on with, and it is not a thing to ask "which kind?" about.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 40;
const K: u32 = 4932;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6649;
    pub const G_pick: u32 = 6650;
    pub const G_HURTING: u32 = 6651;
    pub const G__HURT: u32 = 6652;
    pub const G__PERSON: u32 = 6653;
    pub const G__THE_PERSON: u32 = 6654;
    pub const G__IDIOM: u32 = 6655;
    pub const G__WISH: u32 = 6656;
    pub const G__BARE_LEAD: u32 = 6657;
    pub const G__FEELINGS: u32 = 6658;
    pub const G_POOL: u32 = 6659;
    pub const G_NAMED: u32 = 6660;
    pub const G_A_SMALL_CHILD: u32 = 6661;
    pub const G_A_CHILD: u32 = 6662;
    pub const G__IN_LAW: u32 = 6663;
    pub const G__JOINERS: u32 = 6664;
    pub const G_BABY_LINES: u32 = 6665;
    pub const G_CHILD_LINES: u32 = 6666;
    pub const G_OUTBURST: u32 = 6667;
    pub const G_OUTBURST_WALL: u32 = 6668;
    pub const G_OUTBURST_VERB: u32 = 6669;
    pub const G__BODY: u32 = 6670;
    pub const G__person_said: u32 = 6671;
    pub const G__said_back: u32 = 6672;
    pub const G_reads_as_hurting_someone: u32 = 6673;
    pub const G_reads_as_our_reply: u32 = 6674;
    pub const G__child_at_the_hurt: u32 = 6675;
    pub const G__stands_on_its_own: u32 = 6676;
    pub const G_reply_for: u32 = 6677;
}


/// "your boss" - the person they are angry with, said in the second person.
///
/// The reply talks to them, not for them: "my mate is a nightmare, i want to kill him" got
/// "Sounds like my mate has worn you down", which is the bot putting the person's own word in
/// its own mouth.
pub fn _person_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_hurt = V::Undef;
    let mut v_span = V::Undef;
    let mut v_said = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_hurt = rt::method(&rt::g(n::G__HURT), "search", &[v_text.clone()], &[])?;
    'l3: for x2 in rt::iter(&rt::add(&if rt::truthy(&v_hurt) { V::list(vec![rt::slice(&v_text, &rt::method(&v_hurt, "start", &[], &[])?, &V::None, &V::None)?]) } else { V::list(vec![]) }, &V::list(vec![v_text.clone()]))?)? {
        v_span = x2;
        v_said = self::_said_back(&[v_span.clone()])?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__person_said: rt::Sig = rt::Sig { name: "_person_said", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The person in this piece of the line, said in the second person, or "".
pub fn _said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    let mut v_head = V::Undef;
    let mut v__ = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_swaps = V::Undef;
    v_found = rt::method(&rt::g(n::G__THE_PERSON), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::truthy(&self::_stands_on_its_own(&[v_text.clone(), v_found.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_said = rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?;
    if rt::contains(&rt::g(n::G__BODY), &rt::index(&rt::method(&v_said, "partition", &[rt::k(K + 0 /*   */).clone()], &[])?, &V::Int(2))?)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let w4 = rt::method(&v_said, "partition", &[rt::k(K + 0 /*   */).clone()], &[])?;
    let u4 = rt::unpack(&w4, 3)?;
    v_head = u4[0].clone();
    v__ = u4[1].clone();
    v_rest = u4[2].clone();
    if rt::contains(rt::k(K + 2), &v_head)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_swaps = { let mut d5 = rt::Dict::default();
rt::dict_put(&mut d5, rt::k(K + 3 /* my */).clone(), rt::k(K + 4 /* your */).clone())?;
rt::dict_put(&mut d5, rt::k(K + 5 /* our */).clone(), rt::k(K + 4 /* your */).clone())?;
rt::dict_put(&mut d5, rt::k(K + 6 /* his */).clone(), rt::k(K + 7 /* their */).clone())?;
rt::dict_put(&mut d5, rt::k(K + 8 /* her */).clone(), rt::k(K + 7 /* their */).clone())?;
rt::dict_put(&mut d5, rt::k(K + 9 /* its */).clone(), rt::k(K + 7 /* their */).clone())?;
V::dict(d5) };
    if rt::contains(&v_swaps, &v_head)? {
        v_said = rt::strip(&rt::add(&rt::add(&rt::index(&v_swaps, &v_head)?, rt::k(K + 0 /*   */))?, &v_rest)?)?;
    } else {
        if rt::contains(rt::k(K + 10), &v_said)? {
            v_said = rt::k(K + 11 /* them */).clone();
        }
    }
    if rt::contains(rt::k(K + 12), &v_said)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_said.clone());
}
static SIG__said_back: rt::Sig = rt::Sig { name: "_said_back", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line says they want to hurt a person.
///
/// A question is not this ("should i hit him?" asks for an opinion and gets one), and neither is
/// the same verb said of somebody else ("she wants to kill her boss" is news about her, and "my
/// brother punched a man" is a story). The wish has to be the speaker's - with or without the "i
/// want to" in front of it, because "punch your brother" is the same wish left bare.
pub fn reads_as_hurting_someone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_hurt = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_opening = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o6 = v_clean.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 13 /* ’ */).clone(), rt::k(K + 14 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 15 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__IDIOM), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 16).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_hurt = rt::method(&rt::g(n::G__HURT), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_hurt) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__FEELINGS), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__PERSON), "search", &[rt::slice(&v_text, &rt::method(&v_hurt, "start", &[], &[])?, &V::None, &V::None)?], &[])?) {
        v_tail = rt::slice(&v_text, &rt::method(&v_hurt, "start", &[], &[])?, &rt::add(&rt::method(&v_hurt, "start", &[], &[])?, &V::Int(40))?, &V::None)?;
        if !(rt::truthy(&rt::method(&rt::g(n::G_OUTBURST), "search", &[v_tail.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_OUTBURST_WALL), "search", &[v_tail.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_OUTBURST_VERB), "search", &[v_tail.clone()], &[])?))) {
            return Ok(V::Bool(false));
        }
    }
    v_opening = rt::method(&rt::slice(&v_text, &V::None, &rt::method(&v_hurt, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 17 /*  ,;:-–— */).clone()], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 18).clone(), v_opening.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 19).clone(), v_opening.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 20 /* \\b(?:i|i'm|im|i'd|id|ive)\\b */).clone(), v_opening.clone()], &[])?) {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__WISH), "search", &[v_opening.clone()], &[])?)));
    }
    return Ok(V::Bool((!rt::truthy(&v_opening) || { let mut r9 = true;
    'g9: for x10 in rt::iter(&rt::split(&v_opening)?)? {
    let v_word = x10;
    if !rt::contains(&rt::g(n::G__BARE_LEAD), &v_word)? { r9 = false; break 'g9; }
    }
r9 })));
}
static SIG_reads_as_hurting_someone: rt::Sig = rt::Sig { name: "reads_as_hurting_someone", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether this reply is one of the lines from here.
///
/// The arbiter recognises the harm reading by its wording rather than by the module that
/// proposed it: the reply is written here and only passed on by chat, and which module carries
/// it is chat's business. Naming a person ("your brother") is matched by its two fixed halves.
pub fn reads_as_our_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_head = V::Undef;
    let mut v__ = V::Undef;
    let mut v_tail = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o11 = v_reply.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_POOL), &v_text)? || rt::contains(&rt::g(n::G_BABY_LINES), &v_text)? || rt::contains(&rt::g(n::G_CHILD_LINES), &v_text)?) {
        return Ok(V::Bool(true));
    }
    let w12 = rt::method(&rt::g(n::G_NAMED), "partition", &[rt::k(K + 21 /* {person} */).clone()], &[])?;
    let u12 = rt::unpack(&w12, 3)?;
    v_head = u12[0].clone();
    v__ = u12[1].clone();
    v_tail = u12[2].clone();
    return Ok(V::Bool((rt::truthy(&v_head) && rt::truthy(&v_tail) && rt::truthy(&rt::method(&v_text, "startswith", &[v_head.clone()], &[])?) && rt::truthy(&rt::method(&v_text, "endswith", &[v_tail.clone()], &[])?) && rt::gt(&V::int(rt::len(&v_text)?), &rt::add(&V::int(rt::len(&v_head)?), &V::int(rt::len(&v_tail)?))?)?)));
}
static SIG_reads_as_our_reply: rt::Sig = rt::Sig { name: "reads_as_our_reply", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// "small" or "child" when the doing is aimed at their own child, else "".
///
/// The word alone is not enough: `when i was a kid` is the speaker as a child, "my son's
/// teacher" is somebody else, and "the man who hurt my daughter" is a parent being protective.
/// So the child has to be the first person after the doing - the one it is aimed at - and it
/// has to be the whole of that person ("my son", not "my son's teacher").
pub fn _child_at_the_hurt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_hurt = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_first = V::Undef;
    let mut v_phrase = V::Undef;
    v_hurt = rt::method(&rt::g(n::G__HURT), "search", &[v_flat.clone()], &[])?;
    if !rt::truthy(&v_hurt) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_tail = rt::slice(&v_flat, &rt::method(&v_hurt, "start", &[], &[])?, &V::None, &V::None)?;
    v_first = rt::method(&rt::g(n::G__PERSON), "search", &[v_tail.clone()], &[])?;
    if !rt::truthy(&v_first) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_phrase = rt::method(&v_first, "group", &[V::Int(0)], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__IN_LAW), "match", &[rt::slice(&v_tail, &rt::method(&v_first, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::truthy(&self::_stands_on_its_own(&[v_tail.clone(), v_first.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SMALL_CHILD), "search", &[v_phrase.clone()], &[])?) {
        return Ok(rt::k(K + 22 /* small */).clone());
    }
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G_A_CHILD), "search", &[v_phrase.clone()], &[])?) { rt::k(K + 23 /* child */).clone() } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__child_at_the_hurt: rt::Sig = rt::Sig { name: "_child_at_the_hurt", params: &["flat"], positional: 1, vararg: false, kwarg: false };

/// Whether the person phrase is the whole person, not the start of a longer noun phrase.
pub fn _stands_on_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_rest = V::Undef;
    let mut v_word = V::Undef;
    v_rest = rt::method(&rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "lstrip", &[rt::k(K + 24 /*  ,.;:!?- */).clone()], &[])?;
    if !rt::truthy(&v_rest) {
        return Ok(V::Bool(true));
    }
    v_word = rt::b(B::re_match, &[rt::k(K + 25 /* [a-z']+ */).clone(), v_rest.clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_word) && rt::contains(&rt::g(n::G__JOINERS), &rt::method(&v_word, "group", &[V::Int(0)], &[])?)?)));
}
static SIG__stands_on_its_own: rt::Sig = rt::Sig { name: "_stands_on_its_own", params: &["text", "found"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line that says they want to hurt somebody, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_flat = V::Undef;
    let mut v_child = V::Undef;
    let mut v_person = V::Undef;
    let mut v_options = V::Undef;
    if !rt::truthy(&self::reads_as_hurting_someone(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_flat = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o13 = v_clean.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_child = self::_child_at_the_hurt(&[v_flat.clone()])?;
    if rt::eq_str(&v_child, "small") {
        return Ok(crate::compose::pick(&[rt::g(n::G_BABY_LINES), v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&v_child) {
        return Ok(crate::compose::pick(&[rt::g(n::G_CHILD_LINES), v_memory.clone(), v_clean.clone()])?);
    }
    v_person = self::_person_said(&[v_clean.clone()])?;
    v_options = rt::b(B::list, &[rt::g(n::G_POOL)], &[])?;
    if (rt::truthy(&v_person) && !rt::contains(rt::k(K + 26), &v_person)?) {
        let _ = rt::method(&v_options, "append", &[rt::method(&rt::g(n::G_NAMED), "format", &[], &[("person", v_person.clone())])?], &[])?;
    }
    if !rt::truthy(&v_person) {
        v_options = rt::b(B::list, &[rt::g(n::G_POOL)], &[])?;
    }
    return Ok(crate::compose::pick(&[v_options.clone(), v_memory.clone(), v_clean.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_HURTING, rt::k(K + 27 /* hurting_someone */).clone());
    rt::gset(n::G__HURT, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G__PERSON, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G__THE_PERSON, rt::pattern(rt::k(K + 30), &V::Int(0))?);
    rt::gset(n::G__IDIOM, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G__WISH, rt::pattern(rt::k(K + 32), &V::Int(0))?);
    rt::gset(n::G__BARE_LEAD, rt::b(B::frozenset, &[rt::k(K + 33).clone()], &[])?);
    rt::gset(n::G__FEELINGS, rt::pattern(rt::k(K + 34 /* \\bhurt(?:ing)?\\s+(?:[a-z']+\\s+){0,3}feelings?\\b */), &V::Int(2))?);
    rt::gset(n::G_POOL, rt::k(K + 35).clone());
    rt::gset(n::G_NAMED, rt::k(K + 36).clone());
    rt::gset(n::G_A_SMALL_CHILD, rt::pattern(rt::k(K + 37 /* \\b(?:bab(?:y|ies)|infants?|newborns?|toddlers?|little one)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_CHILD, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G__IN_LAW, rt::pattern(rt::k(K + 39 /* ^[\\s-]+in[\\s-]?laws?\\b */), &V::Int(2))?);
    rt::gset(n::G__JOINERS, rt::b(B::frozenset, &[rt::k(K + 40).clone()], &[])?);
    rt::gset(n::G_BABY_LINES, rt::k(K + 41).clone());
    rt::gset(n::G_CHILD_LINES, rt::k(K + 42).clone());
    rt::gset(n::G_OUTBURST, rt::pattern(rt::k(K + 43 /* \\b(?:something|anything|whatever)\\b[.,!?]*$ */), &V::Int(2))?);
    rt::gset(n::G_OUTBURST_WALL, rt::pattern(rt::k(K + 44 /* \\b(?:a|the) wall\\b */), &V::Int(2))?);
    rt::gset(n::G_OUTBURST_VERB, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G__BODY, rt::b(B::frozenset, &[rt::k(K + 46).clone()], &[])?);
    rt::gset(n::G__person_said, rt::def(&SIG__person_said, vec![], self::_person_said));
    rt::gset(n::G__said_back, rt::def(&SIG__said_back, vec![], self::_said_back));
    rt::gset(n::G_reads_as_hurting_someone, rt::def(&SIG_reads_as_hurting_someone, vec![], self::reads_as_hurting_someone));
    rt::gset(n::G_reads_as_our_reply, rt::def(&SIG_reads_as_our_reply, vec![], self::reads_as_our_reply));
    rt::gset(n::G__child_at_the_hurt, rt::def(&SIG__child_at_the_hurt, vec![], self::_child_at_the_hurt));
    rt::gset(n::G__stands_on_its_own, rt::def(&SIG__stands_on_its_own, vec![], self::_stands_on_its_own));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
