//! Generated from `bot/compose/a_document_lives_with_an_office.py` by tools/py2rs.py.
//!
//! A document is held by an office, not found near you.
//!
//! "where do i get the deeds", "where can i find the log book for my car", "where can i get a
//! probate record" are all "where do i get a thing" lines, and the reader for that shape answers
//! them the way it answers a bike tyre: a map app search for the thing and a ring before setting
//! off. There is no shop with a shelf of them. Somebody following that reply drives to a retail
//! park for a document that has one holder, and the holder is named on a form.
//!
//! What the bot knows here is small and does not go stale: which office holds a kind of record, and
//! that the office's own service is where the copy is ordered. So the reply says the office first -
//! the Land Registry for a title register, the DVLA for a V5C, the register office for a certificate,
//! the Probate Service for a grant - and only then what to have ready. It never says the bot can
//! look it up, and it never guesses an address or a fee.
//!
//! Nothing in here reads the world. The holder of each record is the part that is a fact, so it is
//! kept as data and the wording is chosen from a pool by the line, the way the rest of the composer
//! does it.
//!
//! The turn is taken only where the composer had nothing: a hedge, or the composer's own "I don't
//! know". A line the knowledge base answers - "where can i get my birth certificate" already gets
//! the register office from a card - keeps its own answer, because this reader is asked before the
//! map-app one and after everything that knows something.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 4;
const K: u32 = 118;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 101;
    pub const G_pick: u32 = 102;
    pub const G_AN_ASK: u32 = 103;
    pub const G_A_LOST: u32 = 104;
    pub const G_A_PERSON_LOST: u32 = 105;
    pub const G_THE_OFFICE_NAMES: u32 = 106;
    pub const G_THE_KINDS: u32 = 107;
    pub const G_THE_OFFICE: u32 = 108;
    pub const G_A_MAP_LINE: u32 = 109;
    pub const G_a_map_app_line: u32 = 110;
    pub const G__the_kind: u32 = 111;
    pub const G__names_the_office: u32 = 112;
    pub const G_a_lost_record: u32 = 113;
    pub const G_answer_for: u32 = 114;
}


/// True when the reply is the map-app reader's line about a thing to buy.
pub fn a_map_app_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool((rt::truthy(&v_reply) && rt::truthy(&rt::method(&rt::g(n::G_A_MAP_LINE), "match", &[rt::strip(&rt::str(&v_reply))?], &[])?))));
}
static SIG_a_map_app_line: rt::Sig = rt::Sig { name: "a_map_app_line", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The family of record the line names, or "" when it names none.
pub fn _the_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_name = V::Undef;
    let mut v_pattern = V::Undef;
    'l2: for x1 in rt::iter(&rt::g(n::G_THE_KINDS))? {
        let w3 = x1;
        let u3 = rt::unpack(&w3, 2)?;
        v_name = u3[0].clone();
        v_pattern = u3[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) {
            return Ok(v_name.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_kind: rt::Sig = rt::Sig { name: "_the_kind", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the reply already says who holds it.
pub fn _names_the_office(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_pattern = V::Undef;
    v_pattern = rt::get(&rt::g(n::G_THE_OFFICE_NAMES), &v_kind)?;
    return Ok(V::Bool((rt::truthy(&v_reply) && rt::truthy(&v_pattern) && rt::truthy(&rt::method(&v_pattern, "search", &[rt::str(&v_reply)], &[])?))));
}
static SIG__names_the_office: rt::Sig = rt::Sig { name: "_names_the_office", params: &["reply", "kind"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a record somebody has lost and the reply has not named its holder.
///
/// The composer reads "we lost the log book" as a feeling and answers it with sympathy. It is a
/// question about a replacement, and the office that issues one is the answer, so this stands
/// over that comfort line - but not over a card that already says DVLA, Land Registry or the
/// register office, and never when the thing lost is a person or a pet.
pub fn a_lost_record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_kind = V::Undef;
    v_clean = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o4 = v_text.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_clean) || !rt::truthy(&rt::method(&rt::g(n::G_A_LOST), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_LOST), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_kind = self::_the_kind(&[v_clean.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_names_the_office(&[v_reply.clone(), v_kind.clone()])?)));
}
static SIG_a_lost_record: rt::Sig = rt::Sig { name: "a_lost_record", params: &["text", "reply"], positional: 2, vararg: false, kwarg: false };

/// A reply naming the office that holds the record, or None.
///
/// Only a line that asks where to get one of these records reaches here: a question shape and a
/// named record. Everything else returns None, so the map-app reader and the rest of the chain
/// keep every ordinary "where do i get a thing" line.
///
/// A record somebody has lost is the same question said as a statement - "we lost the log
/// book" - and the composer answers it as a feeling ("That sounds rough"). The office is the
/// answer that helps, so a lost record is taken too, unless the reply already names the office
/// or the thing lost is a person or a pet rather than a record.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_clean = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_lost = V::Undef;
    let mut v_kind = V::Undef;
    v_clean = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    v_asked = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_AN_ASK), "search", &[v_clean.clone()], &[])?));
    v_lost = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_LOST), "search", &[v_clean.clone()], &[])?));
    if (!rt::truthy(&v_asked) && !rt::truthy(&v_lost)) {
        return Ok(V::None);
    }
    v_kind = self::_the_kind(&[v_clean.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_lost) && rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_LOST), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_lost) && !rt::truthy(&v_asked) && rt::truthy(&self::_names_the_office(&[v_reply.clone(), v_kind.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_THE_OFFICE), &v_kind)?, v_memory.clone(), v_clean.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_AN_ASK, rt::pattern(rt::k(K + 2), &V::Int(2))?);
    rt::gset(n::G_A_LOST, rt::pattern(rt::k(K + 3), &V::Int(2))?);
    rt::gset(n::G_A_PERSON_LOST, rt::pattern(rt::k(K + 4), &V::Int(2))?);
    rt::gset(n::G_THE_OFFICE_NAMES, { let mut d6 = rt::Dict::default();
rt::dict_put(&mut d6, rt::k(K + 5 /* deeds */).clone(), rt::pattern(rt::k(K + 6 /* land\\s+registry|registers\\s+of\\s+scotland|title\\s+register */), &V::Int(2))?)?;
rt::dict_put(&mut d6, rt::k(K + 7 /* logbook */).clone(), rt::pattern(rt::k(K + 8 /* \\bdvla\\b|\\bv5c\\b */), &V::Int(2))?)?;
rt::dict_put(&mut d6, rt::k(K + 9 /* will */).clone(), rt::pattern(rt::k(K + 10 /* solicitor|probate\\s+service|probate\\s+record */), &V::Int(2))?)?;
rt::dict_put(&mut d6, rt::k(K + 11 /* lease */).clone(), rt::pattern(rt::k(K + 12 /* landlord|managing\\s+agent|solicitor */), &V::Int(2))?)?;
rt::dict_put(&mut d6, rt::k(K + 13 /* certificate */).clone(), rt::pattern(rt::k(K + 14 /* register\\s+office|general\\s+register\\s+office */), &V::Int(2))?)?;
rt::dict_put(&mut d6, rt::k(K + 15 /* probate */).clone(), rt::pattern(rt::k(K + 16 /* probate\\s+service|gov\\.uk|solicitor */), &V::Int(2))?)?;
rt::dict_put(&mut d6, rt::k(K + 17 /* records */).clone(), rt::pattern(rt::k(K + 18 /* \\bgp\\b|surgery|practice */), &V::Int(2))?)?;
V::dict(d6) });
    rt::gset(n::G_THE_KINDS, V::tuple(vec![V::tuple(vec![rt::k(K + 15 /* probate */).clone(), rt::pattern(rt::k(K + 19), &V::Int(2))?]), V::tuple(vec![rt::k(K + 7 /* logbook */).clone(), rt::pattern(rt::k(K + 20), &V::Int(2))?]), V::tuple(vec![rt::k(K + 5 /* deeds */).clone(), rt::pattern(rt::k(K + 21), &V::Int(2))?]), V::tuple(vec![rt::k(K + 9 /* will */).clone(), rt::pattern(rt::k(K + 22), &V::Int(2))?]), V::tuple(vec![rt::k(K + 11 /* lease */).clone(), rt::pattern(rt::k(K + 23 /* \\b(?:lease|leases|tenancy\\s+agreement|assured\\s+shorthold)\\b */), &V::Int(2))?]), V::tuple(vec![rt::k(K + 13 /* certificate */).clone(), rt::pattern(rt::k(K + 24), &V::Int(2))?]), V::tuple(vec![rt::k(K + 17 /* records */).clone(), rt::pattern(rt::k(K + 25), &V::Int(2))?])]));
    rt::gset(n::G_THE_OFFICE, rt::k(K + 26).clone());
    rt::gset(n::G_A_MAP_LINE, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G_a_map_app_line, rt::def(&SIG_a_map_app_line, vec![], self::a_map_app_line));
    rt::gset(n::G__the_kind, rt::def(&SIG__the_kind, vec![], self::_the_kind));
    rt::gset(n::G__names_the_office, rt::def(&SIG__names_the_office, vec![], self::_names_the_office));
    rt::gset(n::G_a_lost_record, rt::def(&SIG_a_lost_record, vec![V::Undef, V::None], self::a_lost_record));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
