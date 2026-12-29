//! Generated from `bot/knowledge/fabrics.py` by tools/py2rs.py.
//!
//! What bedding, clothes and towels are made of, and what the numbers on the label mean.
//!
//! The answers lane owns this domain. Nothing in the tree answered it: on main `4f06dd8` "what is a
//! tog rating", "what is thread count", "what does gsm mean in fabric", "what is viscose", "what is
//! linen made from", "what is bamboo fabric" and "what is the difference between cotton and
//! polyester" were all search hedges, and they are the questions a person has in a shop with a duvet
//! in one hand. The nearest cards - `clothing.py` on how to wash a thing, `home.py` on a bed - both
//! tell you what to do with a fabric you already own, not what the words on the packet mean.
//!
//! The facts are keyed by the term or the fibre, never by the asking: "what is a tog rating", "what
//! tog for winter" and "what tog duvet should i buy" are one fact about togs. Every number here is
//! the ordinary retail one, because the point of the answer is that the shopper can act on it.
//!
//! The `avoid` lists keep the neighbours out: a "gsm" line is about paper as often as fabric, "tog"
//! is not a tog, and "thread count" is a sewing question as well as a sheet one.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 175;
const K: u32 = 23205;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 15110;
    pub const G_entry: u32 = 15111;
    pub const G_ANSWERS: u32 = 15112;
    pub const G_DEFINE: u32 = 15113;
    pub const G__the_text: u32 = 15114;
    pub const G_USES: u32 = 15115;
    pub const G__the_use: u32 = 15116;
    pub const G_ENTRIES: u32 = 15117;
}


/// The line as it was said, from the reading every entry is handed.
pub fn _the_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_reading, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_text = { let o1 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::get(&v_reading, rt::k(K + 1 /* text */))? } };
    if !rt::truthy(&v_text) {
        v_words = rt::get(&v_reading, rt::k(K + 3 /* words */))?;
        v_text = if rt::isa(&v_words, &[B::list, B::tuple]) { rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])? } else { rt::k(K + 0 /*  */).clone() };
    }
    return Ok(rt::lower(&rt::str(&v_text))?);
}
static SIG__the_text: rt::Sig = rt::Sig { name: "_the_text", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The fabric the line's own thing wants, or None when it names no use.
pub fn _the_use(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_reply = V::Undef;
    v_text = self::_the_text(&[v_reading.clone()])?;
    'l3: for x2 in rt::iter(&rt::g(n::G_USES))? {
        let w4 = x2;
        let u4 = rt::unpack(&w4, 2)?;
        v_words = u4[0].clone();
        v_reply = u4[1].clone();
        if { let mut r5 = false;
        'g5: for x6 in rt::iter(&v_words)? {
        let v_word = x6;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 5 /* \\b */))?, v_text.clone()], &[])?) { r5 = true; break 'g5; }
        }
r5 } {
            return Ok(v_reply.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_use: rt::Sig = rt::Sig { name: "_the_use", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 6).clone());
    rt::gset(n::G_DEFINE, rt::k(K + 7).clone());
    rt::gset(n::G__the_text, rt::def(&SIG__the_text, vec![], self::_the_text));
    rt::gset(n::G_USES, rt::k(K + 8).clone());
    rt::gset(n::G__the_use, rt::def(&SIG__the_use, vec![], self::_the_use));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 9 /* tog-rating */).clone(), V::tuple(vec![rt::k(K + 10).clone(), rt::g_checked(n::G_DEFINE, "DEFINE")?]), rt::k(K + 11).clone(), rt::k(K + 12).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 13 /* thread-count */).clone(), V::tuple(vec![rt::k(K + 14).clone(), rt::g_checked(n::G_DEFINE, "DEFINE")?]), rt::k(K + 15).clone(), rt::k(K + 16).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 17 /* gsm-fabric */).clone(), V::tuple(vec![rt::k(K + 18).clone(), rt::g_checked(n::G_DEFINE, "DEFINE")?]), rt::k(K + 19).clone(), rt::k(K + 20).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 21 /* cotton-vs-polyester */).clone(), V::tuple(vec![rt::k(K + 22).clone(), rt::g_checked(n::G_DEFINE, "DEFINE")?]), rt::k(K + 23).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 24 /* viscose-rayon */).clone(), V::tuple(vec![rt::k(K + 25).clone(), rt::g_checked(n::G_DEFINE, "DEFINE")?]), rt::k(K + 26).clone(), rt::k(K + 27).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 28 /* linen-fibre */).clone(), V::tuple(vec![rt::k(K + 29).clone(), rt::g_checked(n::G_DEFINE, "DEFINE")?]), rt::k(K + 30).clone(), rt::k(K + 31).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 32 /* elastane */).clone(), V::tuple(vec![rt::k(K + 33).clone(), rt::g_checked(n::G_DEFINE, "DEFINE")?]), rt::k(K + 34).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 35 /* which-fabric-for */).clone(), rt::k(K + 36).clone(), rt::g(n::G__the_use), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(rt::truthy(&self::_the_use(&[V::None, v_reading.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
