//! Generated from `bot/modules/record_due.py` by tools/py2rs.py.
//!
//! A thing of theirs with a date on it is the holder's to answer, not a search.
//!
//! "Will my parcel come before friday" and "is my library book due back" name a record the person
//! owns and a date only the holder can see. The fallback used to send them to a search, and the
//! place pools could read the parcel as "my account" and answer about a bank balance, or read the
//! library card as a venue and answer about opening hours. Both are the wrong subject.
//!
//! So this module answers only a line that names one of those records and asks about its state or
//! date, and it says the two things a friend can: I cannot see it from here, and this is where it
//! lives. Everything else, including "how do i return my order" (a procedure) and "my order of the
//! words" (not a record at all), passes.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 478;
const K: u32 = 70165;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 36390;
    pub const G_PRIORITY: u32 = 36391;
    pub const G__RECORD: u32 = 36392;
    pub const G__QUALIFIED: u32 = 36393;
    pub const G__ASK: u32 = 36394;
    pub const G__STATE_AFTER: u32 = 36395;
    pub const G__NOT_THE_STATE: u32 = 36396;
    pub const G__DELIVERY_STATE: u32 = 36397;
    pub const G__LIBRARY_CARD: u32 = 36398;
    pub const G__LIBRARY_LOAN: u32 = 36399;
    pub const G__DELIVERY: u32 = 36400;
    pub const G__the_record: u32 = 36401;
    pub const G_LIBRARY_CARD_LINES: u32 = 36402;
    pub const G_LIBRARY_LOAN_LINES: u32 = 36403;
    pub const G_LIBRARY_LATE_LINES: u32 = 36404;
    pub const G__LATE: u32 = 36405;
    pub const G__BARE_STATE: u32 = 36406;
    pub const G__LOST: u32 = 36407;
    pub const G_LIBRARY_LOST_LINES: u32 = 36408;
    pub const G_DELIVERY_LINES: u32 = 36409;
    pub const G_DELIVERY_TROUBLE_LINES: u32 = 36410;
    pub const G_DELIVERY_AGAIN_LINES: u32 = 36411;
    pub const G__TROUBLE: u32 = 36412;
    pub const G__AGAIN: u32 = 36413;
    pub const G_respond: u32 = 36414;
    pub const G__pick: u32 = 36415;
}


/// The person's own record the line names, or None.
pub fn _the_record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    'l2: for x1 in rt::iter(&rt::method(&rt::g(n::G__RECORD), "finditer", &[v_clean.clone()], &[])?)? {
        v_match = x1;
        if !rt::truthy(&rt::method(&rt::g(n::G__QUALIFIED), "match", &[v_clean.clone(), rt::method(&v_match, "end", &[], &[])?], &[])?) {
            return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 1 /* thing */).clone()], &[])?)?)?], &[])?);
        }
    }
    return Ok(V::None);
}
static SIG__the_record: rt::Sig = rt::Sig { name: "_the_record", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_record = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_clean) || !(rt::truthy(&rt::method(&rt::g(n::G__ASK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__STATE_AFTER), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__BARE_STATE), "search", &[v_clean.clone()], &[])?))) {
        return Ok(V::None);
    }
    v_record = self::_the_record(&[v_clean.clone()])?;
    if rt::is_none(&v_record) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_THE_STATE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G__LIBRARY_CARD), &v_record)? || rt::contains(&rt::g(n::G__LIBRARY_LOAN), &v_record)?) {
        if rt::truthy(&rt::method(&rt::g(n::G__LOST), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_LIBRARY_LOST_LINES), v_memory.clone()])?);
        }
    }
    if rt::contains(&rt::g(n::G__LIBRARY_CARD), &v_record)? {
        return Ok(self::_pick(&[rt::g(n::G_LIBRARY_CARD_LINES), v_memory.clone()])?);
    }
    if rt::contains(&rt::g(n::G__LIBRARY_LOAN), &v_record)? {
        if rt::truthy(&rt::method(&rt::g(n::G__LATE), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_LIBRARY_LATE_LINES), v_memory.clone()])?);
        }
        return Ok(self::_pick(&[rt::g(n::G_LIBRARY_LOAN_LINES), v_memory.clone()])?);
    }
    if rt::contains(&rt::g(n::G__DELIVERY), &v_record)? {
        if !rt::truthy(&rt::method(&rt::g(n::G__DELIVERY_STATE), "search", &[v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G__TROUBLE), "search", &[v_clean.clone()], &[])?) {
            if rt::truthy(&rt::method(&rt::g(n::G__AGAIN), "search", &[v_clean.clone()], &[])?) {
                return Ok(self::_pick(&[rt::g(n::G_DELIVERY_AGAIN_LINES), v_memory.clone()])?);
            }
            return Ok(self::_pick(&[rt::g(n::G_DELIVERY_TROUBLE_LINES), v_memory.clone()])?);
        }
        return Ok(self::_pick(&[rt::g(n::G_DELIVERY_LINES), v_memory.clone()])?);
    }
    return Ok(V::None);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Two wordings, so a second record ask does not repeat the first reply word for word.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_line = V::Undef;
    let r4: Result<(), rt::Exc> = 't4: {
        v_last = rt::str(&{ let o5 = rt::tr!('t4, rt::get(&rt::tr!('t4, rt::index(&{ let o7 = rt::tr!('t4, rt::get(&v_memory, rt::k(K + 3 /* turns */))); if rt::truthy(&o7) { o7 } else { V::list(vec![V::dict(rt::Dict::default())]) } }, &V::Int(-1))), rt::k(K + 4 /* bot */))); if rt::truthy(&o5) { o5 } else { rt::k(K + 2 /*  */).clone() } });
        Ok(())
    };
    if let Err(e4) = r4 {
        if e4.is(&[rt::Kind::AttributeError, rt::Kind::IndexError, rt::Kind::TypeError]) {
            v_last = rt::k(K + 2 /*  */).clone();
        } else
        {
        return Err(e4);
        }
    }
    'l9: for x8 in rt::iter(&v_lines)? {
        v_line = x8;
        if !rt::eq(&v_line, &v_last) {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::index(&v_lines, &V::Int(0))?);
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["lines", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRIORITY, V::Int(-500));
    rt::gset(n::G__RECORD, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G__QUALIFIED, rt::pattern(rt::k(K + 6 /* \\s+(?:of|that|which)\\b */), &V::Int(2))?);
    rt::gset(n::G__ASK, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G__STATE_AFTER, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G__NOT_THE_STATE, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G__DELIVERY_STATE, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G__LIBRARY_CARD, rt::k(K + 11).clone());
    rt::gset(n::G__LIBRARY_LOAN, rt::k(K + 12).clone());
    rt::gset(n::G__DELIVERY, rt::k(K + 13).clone());
    rt::gset(n::G__the_record, rt::def(&SIG__the_record, vec![], self::_the_record));
    rt::gset(n::G_LIBRARY_CARD_LINES, rt::k(K + 14).clone());
    rt::gset(n::G_LIBRARY_LOAN_LINES, rt::k(K + 15).clone());
    rt::gset(n::G_LIBRARY_LATE_LINES, rt::k(K + 16).clone());
    rt::gset(n::G__LATE, rt::pattern(rt::k(K + 17 /* \\b(?:late|overdue)\\b */), &V::Int(2))?);
    rt::gset(n::G__BARE_STATE, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G__LOST, rt::pattern(rt::k(K + 19 /* \\b(?:lost|stolen)\\b */), &V::Int(2))?);
    rt::gset(n::G_LIBRARY_LOST_LINES, rt::k(K + 20).clone());
    rt::gset(n::G_DELIVERY_LINES, rt::k(K + 21).clone());
    rt::gset(n::G_DELIVERY_TROUBLE_LINES, rt::k(K + 22).clone());
    rt::gset(n::G_DELIVERY_AGAIN_LINES, rt::k(K + 23).clone());
    rt::gset(n::G__TROUBLE, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G__AGAIN, rt::pattern(rt::k(K + 25 /* \\bagain\\b */), &V::Int(2))?);
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![], self::_pick));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
