//! Generated from `bot/knowledge/painting_faults.py` by tools/py2rs.py.
//!
//! Three paint questions that hold no surface word, and so fell between the cards.
//!
//! Most painting questions name the thing being painted - a door, a wall, a window, a radiator -
//! and a row that owns that thing answers them. These three name no surface, or name one the
//! other cards read the other way round, and each was answered with something from another job:
//!
//!   how do i paint over gloss                   a finish named on its own is paint *already on*
//!   how do i stop brush marks when painting     something, and "over gloss" is the sanding
//!   gloss                                       question. The acrylics card for a beginner
//!                                               answered it instead, because the only row that
//!                                               holds gloss wants a surface word beside it.
//!
//!   my door is painted shut                     a skin of paint bridging a door to its frame is
//!   the door is stuck shut with paint           a job to undo, not a door to paint. It was told
//!                                               to take the door off and paint the edges, and
//!                                               once that a stuck door wanted planing because it
//!                                               was swollen with damp.
//!
//!   im painting the banister                    the trim in a room is either the thing being
//!   how do i paint skirting boards              painted or the thing to be kept clean, and the
//!                                               cards hold every word of both readings. The
//!                                               protect-the-skirting row answered the first, so
//!                                               the trim being painted has a row of its own.
//!
//! Why a file: these are the faults and the trim, not a surface, and every existing painting
//! card is keyed by its surface. Keeping them here also keeps the three readings of the same
//! words in one place, where the guards that tell them apart can be read together.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 235;
const K: u32 = 40485;

/// Where this module keeps its names.
pub mod n {
    pub const G_a_food_is_being_kept: u32 = 19693;
    pub const G_entry: u32 = 19694;
    pub const G_ANSWERS: u32 = 19695;
    pub const G__PAINT_WORD: u32 = 19696;
    pub const G__A_FINISH: u32 = 19697;
    pub const G__A_SURFACE: u32 = 19698;
    pub const G__A_ACCIDENT: u32 = 19699;
    pub const G__A_WAIT: u32 = 19700;
    pub const G__A_STRIPPER: u32 = 19701;
    pub const G__THE_TRIM: u32 = 19702;
    pub const G__ON_THE_WAY: u32 = 19703;
    pub const G__A_MARK: u32 = 19704;
    pub const G__A_LEAKING: u32 = 19705;
    pub const G__A_OVER: u32 = 19706;
    pub const G__words: u32 = 19707;
    pub const G__paint_is_the_subject: u32 = 19708;
    pub const G__a_finish_with_no_surface: u32 = 19709;
    pub const G__the_paint_has_sealed_it: u32 = 19710;
    pub const G__the_trim_is_what_is_painted: u32 = 19711;
    pub const G__a_stain_under_the_coat: u32 = 19712;
    pub const G_ENTRIES: u32 = 19713;
}


pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 0).clone());
    }
    return Ok(V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 0).clone() } })? {
    let v_word = x2;
    l1.push(rt::method(&rt::lower(&rt::str(&v_word))?, "strip", &[rt::k(K + 2 /* ,.;:!? */).clone()], &[])?);
    }
l1 }));
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about paint going on a surface, not a food about to be kept.
pub fn _paint_is_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::a_food_is_being_kept(&[v_understood.clone()])?)));
}
static SIG__paint_is_the_subject: rt::Sig = rt::Sig { name: "_paint_is_the_subject", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A finish named on its own: the coat going over what is already there.
///
/// "how do i paint over gloss" and "i want to paint matt gloss over satin" name no surface, so
/// no card that owns a surface can answer them, and the coat over a finish is the sanding one.
/// A line that names the surface instead ("how do i paint over gloss paint on a door", "gloss
/// on the woodwork") belongs to the card for that surface, and a coat that has to dry, a coat
/// that landed on a carpet and a finish being taken off are three other cards' questions.
pub fn _a_finish_with_no_surface(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    if !rt::truthy(&self::_paint_is_the_subject(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_words = self::_words(&[v_understood.clone()])?;
    if !{ let mut r4 = false;
    'g4: for x5 in rt::iter(&v_words)? {
    let v_word = x5;
    if rt::contains(&rt::g(n::G__A_FINISH), &v_word)? { r4 = true; break 'g4; }
    }
r4 } {
        return Ok(V::Bool(false));
    }
    if { let mut r6 = false;
    'g6: for x7 in rt::iter(&v_words)? {
    let v_word = x7;
    if rt::contains(&rt::g(n::G__A_SURFACE), &v_word)? { r6 = true; break 'g6; }
    }
r6 } {
        return Ok(V::Bool(false));
    }
    if { let mut r8 = false;
    'g8: for x9 in rt::iter(&v_words)? {
    let v_word = x9;
    if (rt::contains(&rt::g(n::G__A_ACCIDENT), &v_word)? || rt::contains(&rt::g(n::G__A_WAIT), &v_word)? || rt::contains(&rt::g(n::G__A_STRIPPER), &v_word)?) { r8 = true; break 'g8; }
    }
r8 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_finish_with_no_surface: rt::Sig = rt::Sig { name: "_a_finish_with_no_surface", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line itself names the paint that sealed the door.
///
/// "wont shut" and "wont close" are a swollen door's words, so this row wants the paint in the
/// line, not only in the chat before it: after a turn about a tin, "the door wont shut" belongs
/// to the swollen-door card.
pub fn _the_paint_has_sealed_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::truthy(&self::_paint_is_the_subject(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r10 = false;
    'g10: for x11 in rt::iter(&self::_words(&[v_understood.clone()])?)? {
    let v_word = x11;
    if rt::contains(&rt::g(n::G__PAINT_WORD), &v_word)? { r10 = true; break 'g10; }
    }
r10 }));
}
static SIG__the_paint_has_sealed_it: rt::Sig = rt::Sig { name: "_the_paint_has_sealed_it", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line paints the trim itself, rather than protecting it from a wall's paint.
///
/// Both readings hold every word of the family - "im painting the banister" and "how do i stop
/// paint getting on the skirting" - so the difference is position: the trim straight after the
/// paint word is what is being painted, and the trim after a preposition is what is to be kept
/// clean.
pub fn _the_trim_is_what_is_painted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&self::_paint_is_the_subject(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_words = self::_words(&[v_understood.clone()])?;
    'l13: for x12 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w14 = x12;
        let u14 = rt::unpack(&w14, 2)?;
        v_at = u14[0].clone();
        v_word = u14[1].clone();
        if !rt::contains(&rt::g(n::G__PAINT_WORD), &v_word)? {
            continue 'l13;
        }
        'l16: for x15 in rt::iter(&rt::slice(&v_words, &rt::add(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(5))?, &V::None)?)? {
            v_said = x15;
            if rt::contains(&rt::g(n::G__ON_THE_WAY), &v_said)? {
                break 'l16;
            }
            if rt::contains(&rt::g(n::G__THE_TRIM), &v_said)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_trim_is_what_is_painted: rt::Sig = rt::Sig { name: "_the_trim_is_what_is_painted", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A mark already in the surface, with a coat going over it: the blocking question.
///
/// "how do i paint over a stain" was the acrylics hobby card. The stain is not paint and it is
/// not dirt to scrub off now that the coat is the subject: what stops it creaping back through
/// is a coat of stain block, and knots want shellac on them. A stain on a carpet, a sofa or a
/// shirt is the cleaning card's, and water coming through a wall is the damp card's, because a
/// stain-block primer over a leak is a patch over a fault.
pub fn _a_stain_under_the_coat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    if !rt::truthy(&self::_paint_is_the_subject(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_words = self::_words(&[v_understood.clone()])?;
    if !{ let mut r17 = false;
    'g17: for x18 in rt::iter(&v_words)? {
    let v_word = x18;
    if rt::contains(&rt::g(n::G__A_MARK), &v_word)? { r17 = true; break 'g17; }
    }
r17 } {
        return Ok(V::Bool(false));
    }
    if { let mut r19 = false;
    'g19: for x20 in rt::iter(&v_words)? {
    let v_word = x20;
    if (rt::contains(&rt::g(n::G__A_ACCIDENT), &v_word)? || rt::contains(&rt::g(n::G__A_LEAKING), &v_word)?) { r19 = true; break 'g19; }
    }
r19 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r21 = false;
    'g21: for x22 in rt::iter(&v_words)? {
    let v_word = x22;
    if (rt::contains(&rt::g(n::G__A_OVER), &v_word)? || rt::contains(&rt::g(n::G__A_FINISH), &v_word)? || rt::eq_str(&v_word, "paint") || rt::eq_str(&v_word, "painting")) { r21 = true; break 'g21; }
    }
r21 }));
}
static SIG__a_stain_under_the_coat: rt::Sig = rt::Sig { name: "_a_stain_under_the_coat", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_food_is_being_kept, rt::import_from(crate::knowledge::lookup::ID, "a_food_is_being_kept")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 5).clone());
    rt::gset(n::G__PAINT_WORD, rt::k(K + 6).clone());
    rt::gset(n::G__A_FINISH, rt::k(K + 7).clone());
    rt::gset(n::G__A_SURFACE, rt::k(K + 8).clone());
    rt::gset(n::G__A_ACCIDENT, rt::k(K + 9).clone());
    rt::gset(n::G__A_WAIT, rt::k(K + 10).clone());
    rt::gset(n::G__A_STRIPPER, rt::k(K + 11).clone());
    rt::gset(n::G__THE_TRIM, rt::k(K + 12).clone());
    rt::gset(n::G__ON_THE_WAY, rt::k(K + 13).clone());
    rt::gset(n::G__A_MARK, rt::k(K + 14).clone());
    rt::gset(n::G__A_LEAKING, rt::k(K + 15).clone());
    rt::gset(n::G__A_OVER, rt::k(K + 16).clone());
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__paint_is_the_subject, rt::def(&SIG__paint_is_the_subject, vec![], self::_paint_is_the_subject));
    rt::gset(n::G__a_finish_with_no_surface, rt::def(&SIG__a_finish_with_no_surface, vec![], self::_a_finish_with_no_surface));
    rt::gset(n::G__the_paint_has_sealed_it, rt::def(&SIG__the_paint_has_sealed_it, vec![], self::_the_paint_has_sealed_it));
    rt::gset(n::G__the_trim_is_what_is_painted, rt::def(&SIG__the_trim_is_what_is_painted, vec![], self::_the_trim_is_what_is_painted));
    rt::gset(n::G__a_stain_under_the_coat, rt::def(&SIG__a_stain_under_the_coat, vec![], self::_a_stain_under_the_coat));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 17 /* painted-shut */).clone(), rt::k(K + 18).clone(), rt::k(K + 19).clone(), rt::k(K + 20).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_paint_has_sealed_it), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 21 /* a-coat-over-a-finish */).clone(), rt::k(K + 22).clone(), rt::k(K + 23).clone(), rt::add(&rt::add(&rt::add(rt::k(K + 24), &rt::g_checked(n::G__A_ACCIDENT, "_A_ACCIDENT")?)?, &rt::g_checked(n::G__A_WAIT, "_A_WAIT")?)?, &rt::g_checked(n::G__A_STRIPPER, "_A_STRIPPER")?)?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_finish_with_no_surface), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 25 /* the-trim-is-what-is-painted */).clone(), V::tuple(vec![rt::k(K + 26).clone(), rt::g_checked(n::G__THE_TRIM, "_THE_TRIM")?]), rt::k(K + 27).clone(), rt::k(K + 28).clone(), V::Int(4), rt::k(K + 29).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_trim_is_what_is_painted), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 30 /* a-stain-under-the-coat */).clone(), rt::k(K + 31).clone(), rt::k(K + 32).clone(), rt::add(&rt::add(&rt::add(rt::k(K + 33), &rt::g_checked(n::G__A_ACCIDENT, "_A_ACCIDENT")?)?, &rt::g_checked(n::G__A_LEAKING, "_A_LEAKING")?)?, &rt::g_checked(n::G__A_WAIT, "_A_WAIT")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_stain_under_the_coat), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
