//! Generated from `bot/modules/a_cake_between_its_layers.py` by tools/py2rs.py.
//!
//! A cake asked what goes between its layers is the filling question, not five other cards.
//!
//! Six wordings of the same everyday question reached five other rows on main: "what can i put
//! between the layers of a cake" was a punt, "what cream goes in a victoria sponge" and "what goes in
//! the middle of a lemon cake" were the sponge weights, "what filling for a coffee cake" and "how do
//! i fill a cake" were how long buttercream keeps, and the two splitting lines were worse than punts -
//! "how do i layer a cake" was the haircut card, whose key holds a bare "layers", and "how do i cut a
//! cake in half" was "Divide it by 2: half of 46 is 23".
//!
//! The cake is in every one of those lines, so the reading is the two halves of the question: a cake
//! named, and a word that says *between* - filling, middle, layers, split, half, which cream, which
//! jam. Asking is part of it: a cake that sank, domed or is raw in the middle is a fault, and "i cut
//! myself a slice of cake" is a cut with a knife in it.
//!
//! Then the matcher is asked what the line reaches, and a row that answers a cake keeps the turn: the
//! recipe for a named cake ("how do i make a cream cake"), how long it keeps, how many calories, the
//! buttercream in grams, the tin for a birthday cake. Only the rows that answered the wrong thing
//! stand down, listed once in `NOT_THE_CAKE_ROW`, and a punt has nothing to lose.
//!
//! A module rather than a row because the rows that took these lines - the haircut, the halving sum,
//! the sponge weights - are in files at the repository's size cap and each would need its own avoid.
//! The card is written once here and answers every way of asking it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 404;
const K: u32 = 65962;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32161;
    pub const G_find: u32 = 32162;
    pub const G_understand: u32 = 32163;
    pub const G_PRIORITY: u32 = 32164;
    pub const G_ANSWERS_INSTEAD: u32 = 32165;
    pub const G_A_CAKE: u32 = 32166;
    pub const G_BETWEEN: u32 = 32167;
    pub const G_NOT_ASKING: u32 = 32168;
    pub const G_NOT_THE_CAKE_ROW: u32 = 32169;
    pub const G_THE_FILLING: u32 = 32170;
    pub const G_asks_about_its_layers: u32 = 32171;
    pub const G_respond: u32 = 32172;
    pub const G__the_row: u32 = 32173;
}


/// True when the line asks where the filling or the split goes in a cake.
pub fn asks_about_its_layers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_said, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    if !rt::contains(rt::k(K + 0), &rt::get(&v_said, rt::k(K + 1 /* kind */))?)? {
        return Ok(V::Bool(false));
    }
    v_text = rt::join(rt::k(K + 2 /*   */), { let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&V::tuple(vec![rt::get(&v_said, rt::k(K + 3 /* clean */))?, rt::get(&v_said, rt::k(K + 4 /* text */))?]))? {
    let v_part = x2;
    if !rt::isa(&v_part, &[B::str]) { continue; }
    l1.push(rt::str(&v_part));
    }
l1 })?;
    if rt::isa(&rt::get(&v_said, rt::k(K + 5 /* words */))?, &[B::list, B::tuple]) {
        v_text = rt::add(&rt::add(&v_text, rt::k(K + 2 /*   */))?, &rt::join(rt::k(K + 2 /*   */), { let mut l3: Vec<V> = Vec::new();
        for x4 in rt::iter(&rt::index(&v_said, rt::k(K + 5 /* words */))?)? {
        let v_word = x4;
        l3.push(rt::str(&v_word));
        }
l3 })?)?;
    }
    if !rt::truthy(&rt::strip(&v_text)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_CAKE), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_BETWEEN), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_ASKING), "search", &[v_text.clone()], &[])?))));
}
static SIG_asks_about_its_layers: rt::Sig = rt::Sig { name: "asks_about_its_layers", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_row = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_said = crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&self::asks_about_its_layers(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    v_row = self::_the_row(&[v_text.clone(), v_memory.clone()])?;
    if (!rt::is_none(&v_row) && !rt::contains(&rt::g(n::G_NOT_THE_CAKE_ROW), &rt::b(B::getattr_, &[v_row.clone(), rt::k(K + 6 /* id */).clone(), rt::k(K + 7 /*  */).clone()], &[])?)?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_THE_FILLING));
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _the_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r5: Result<(), rt::Exc> = 't5: {
        return Ok(rt::tr!('t5, crate::knowledge::lookup::find(&[rt::tr!('t5, crate::understanding::understand(&[v_text.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }])), V::None, V::None, V::Bool(false)])));
        Ok(())
    };
    if let Err(e5) = r5 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__the_row: rt::Sig = rt::Sig { name: "_the_row", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_find, rt::import_from(crate::knowledge::lookup::ID, "find")?);
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_PRIORITY, V::Int(1200));
    rt::gset(n::G_ANSWERS_INSTEAD, rt::k(K + 8).clone());
    rt::gset(n::G_A_CAKE, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_BETWEEN, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G_NOT_ASKING, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_NOT_THE_CAKE_ROW, rt::b(B::frozenset, &[rt::k(K + 12).clone()], &[])?);
    rt::gset(n::G_THE_FILLING, rt::k(K + 13).clone());
    rt::gset(n::G_asks_about_its_layers, rt::def(&SIG_asks_about_its_layers, vec![], self::asks_about_its_layers));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G__the_row, rt::def(&SIG__the_row, vec![], self::_the_row));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
