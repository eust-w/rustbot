//! Generated from `bot/knowledge/meat_in_a_card.py` by tools/py2rs.py.
//!
//! The meat a card uses as an ingredient, when the vegetarian version is one word.
//!
//! Every row in the kitchen is written for everyone, and a row that is about something else can still
//! name meat in passing: "how do i make gravy" is answered by a card that starts "Whisk the flour into
//! the meat juices off the heat before adding stock". `cooking.fits_the_diet` drops any card with a
//! meat word in it, which is right for a card that is *about* the meat - "how do i roast a chicken"
//! has nothing to offer a vegetarian - and wrong for a card where the meat is the fat in the pan. The
//! person in `long-chat-05` said they were vegetarian at turn two and asked how to make gravy at turn
//! ten, and got nothing.
//!
//! `DAIRY_SWAPS` in `cooking` already does this one layer in: "softened in butter" is served as
//! "softened in oil" rather than thrown away. This is the same shape at the meat layer, where the swap
//! is one word and the instruction does not change:
//!
//!     meat juices                      -> vegetable juices     (the same pan, same deglazing)
//!     chicken / beef / ham stock       -> vegetable stock       (the same liquid, same amount)
//!     chicken / beef / ham stock cubes -> vegetable stock cubes
//!
//! Two things are deliberately not here. Nothing is swapped on a line that names that food itself:
//! "can i freeze chicken stock" is a question about chicken stock, which is the pot and not the
//! question of what they eat. And nothing is swapped in a clause already talking about the plant
//! version, so "vegetable stock instead of chicken stock" keeps both halves.
//!
//! A card that is really about a cut of meat is not rescued by this: it still says "roast the
//! chicken" after the swap, and `fits_the_diet` refuses it exactly as before.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 221;
const K: u32 = 37406;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 18998;
    pub const G_cooking: u32 = 18999;
    pub const G_ENTRIES: u32 = 19000;
    pub const G_MEAT_IN_A_CARD_SWAPS: u32 = 19001;
    pub const G_MEAT_OR_FISH: u32 = 19002;
    pub const G_swapped_out: u32 = 19003;
}


/// The reply with the meat it uses as an ingredient swapped, or `text` unchanged.
///
/// Only ever called for a person who does not eat meat or fish, and only ever widens what they
/// can be served: a card with no meat word in it is untouched, a clause already about the plant
/// version is untouched, and a line that named the food keeps the food.
pub fn swapped_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_avoided = a[2].clone();
    let mut v_said_here = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_swap = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::strip(&v_text)?)) {
        return Ok(v_text.clone());
    }
    if (!rt::is_none(&v_avoided) && !rt::meets(&rt::b(B::set, &[v_avoided.clone()], &[])?, &rt::b(B::set, &[rt::g(n::G_MEAT_OR_FISH)], &[])?)?) {
        return Ok(v_text.clone());
    }
    if rt::truthy(&rt::method(&rt::g(crate::knowledge::cooking::n::G_PLANT_SAID), "search", &[v_text.clone()], &[])?) {
        return Ok(v_text.clone());
    }
    v_said_here = rt::lower(&rt::str(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    'l3: for x2 in rt::iter(&rt::g(n::G_MEAT_IN_A_CARD_SWAPS))? {
        let w4 = x2;
        let u4 = rt::unpack(&w4, 2)?;
        v_pattern = u4[0].clone();
        v_swap = u4[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_said_here.clone()], &[])?) {
            continue 'l3;
        }
        v_text = crate::knowledge::cooking::_rewritten_outside_swaps(&[v_text.clone(), v_pattern.clone(), v_swap.clone(), V::None])?;
    }
    return Ok(v_text.clone());
}
static SIG_swapped_out: rt::Sig = rt::Sig { name: "swapped_out", params: &["text", "line", "avoided"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_cooking, rt::import_from(crate::knowledge::ID, "cooking")?);
    rt::gset(n::G_ENTRIES, V::list(vec![]));
    rt::gset(n::G_MEAT_IN_A_CARD_SWAPS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 1 /* \\bmeat juices\\b */), &V::Int(2))?, rt::k(K + 2 /* vegetable juices */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 3 /* \\b(?:chicken|beef|ham|turkey|lamb|pork|fish)\\s+stock\\b */), &V::Int(2))?, rt::k(K + 4 /* vegetable stock */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 5 /* \\b(?:chicken|beef|ham|turkey|lamb|pork)\\s+stocks?\\s+cubes?\\b */), &V::Int(2))?, rt::k(K + 6 /* vegetable stock cubes */).clone()])]));
    rt::gset(n::G_MEAT_OR_FISH, rt::k(K + 7).clone());
    rt::gset(n::G_swapped_out, rt::def(&SIG_swapped_out, vec![V::Undef, rt::k(K + 0 /*  */).clone(), V::None], self::swapped_out));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
