//! Generated from `bot/knowledge/swaps.py` by tools/py2rs.py.
//!
//! Standing in for an ingredient: what to use instead of the thing that has run out.
//!
//! The answers lane owns this domain. A cook who has started a recipe and found the butter gone
//! asks one thing, in a dozen shapes - "what can i use instead of butter", "i've no butter, what
//! can i use", "can i use oil instead of butter", "butter substitute" - so the shape of the ask is
//! one shared tuple (SWAP_ASK below) on every row, and the ingredient is the row's own key.
//!
//! Why this is a domain of its own rather than a corner of cooking.py: the rows that answer a
//! substitution question elsewhere are keyed on their own subject, and a loose ask word of theirs
//! takes the swap line first. `oil-smoking` keys on the fat words including "butter" and asks for
//! "can i use" (that is how "can i still use it" after frying is asked), so "what can i use instead
//! of butter" was answered with where to pour the pan of spent oil. The nutrition rows do the same
//! for sugar, honey and chocolate ("swap rather than erase" is an answer about cutting down, not
//! about baking), and the keeping rows take anything that names a food with "out of" in it. Each
//! row here is therefore gated twice: the ingredient has to be named, and the line has to be asking
//! for a stand-in. A line that is only about the ingredient still reaches the row it should, which
//! is why every entry below names in its `avoid` list the other questions about its own ingredient
//! (keeping it, cooking with it, how much of it, what it does to you).
//!
//! The `bias` on these rows is the one place in the knowledge base where more than 2 is right, and
//! it is measured rather than taste. A swap row scores 5 on a line like "what can i use instead of
//! butter" - the ingredient's word and the phrase "instead of" - and `oil-smoking` scores the same 5
//! and carries bias 5, because its key holds the fat words and its ask holds "can i use" (how "can
//! i still use it" after frying is asked); it had to outrank the pudding rows and did it that way.
//! So any row here whose ingredient is a fat needs 6 to be in front of it, and that is the whole
//! of FAT_SWAP. Every other row needs 2, which is the nudge cooking.py's own swap rows use to beat
//! the ingredient rows beside them.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 270;
const K: u32 = 48988;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 21734;
    pub const G_entry: u32 = 21735;
    pub const G_ANSWERS: u32 = 21736;
    pub const G_SWAP_ASK: u32 = 21737;
    pub const G_FAT_SWAP: u32 = 21738;
    pub const G__other_way_round: u32 = 21739;
    pub const G_NOT_A_SWAP: u32 = 21740;
    pub const G_NOT_A_SWAP_EITHER: u32 = 21741;
    pub const G__the_chilli_swap: u32 = 21742;
    pub const G_TASTE_SAID: u32 = 21743;
    pub const G_ASKS_FOR_A_SWAP: u32 = 21744;
    pub const G_LEAVE_OUT_ASK: u32 = 21745;
    pub const G_REFUSED_ASK: u32 = 21746;
    pub const G_REFUSED_FOR: u32 = 21747;
    pub const G__asks_for_a_swap: u32 = 21748;
    pub const G__refused_food: u32 = 21749;
    pub const G_ENTRIES: u32 = 21750;
    pub const G__SWAP_STOP: u32 = 21751;
    pub const G__MAKE_ASK: u32 = 21752;
    pub const G__SWAP_SAID: u32 = 21753;
    pub const G__swapped_out: u32 = 21754;
    pub const G__fenced: u32 = 21755;
    pub const G__fence_every_row: u32 = 21756;
    pub const G__names: u32 = 21757;
    pub const G__same_word: u32 = 21758;
    pub const G__inside: u32 = 21759;
    pub const G__the_other_side_of_a_swap: u32 = 21760;
}


/// The phrases a line uses when the *other* ingredient is the one being replaced.
///
/// "Can I use oil instead of butter" is a question about the pair, and cooking.py already
/// answers those pairs one by one with its own verdict rows ("yes, use three-quarters of the
/// weight and expect a denser crumb"). A row here is the answer to a missing ingredient, so it
/// stands down whenever the line names another ingredient as the one being swapped out - which
/// is the only reading of "instead of X" when X is not this row's own word.
pub fn _other_way_round(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_others = a[0].clone();
    return Ok(V::tuple({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&v_others)? {
    let v_word = x2;
    for x3 in rt::iter(&V::tuple(vec![rt::add(rt::k(K + 0 /* instead of  */), &v_word)?, rt::add(rt::k(K + 1 /* in place of  */), &v_word)?]))? {
    let v_phrase = x3;
    l1.push(v_phrase.clone());
    }
    }
l1 }));
}
static SIG__other_way_round: rt::Sig = rt::Sig { name: "_other_way_round", params: &[], positional: 0, vararg: true, kwarg: false };

/// Which form of chilli the line is short of, and what stands in for that one.
pub fn _the_chilli_swap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_after = V::Undef;
    let mut v_short_of_powder = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_reading.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 3 /*  */).clone() } }))?)?, rt::k(K + 2 /*   */))?;
    v_after = rt::method(rt::k(K + 2 /*   */), "join", &[self::_swapped_out(&[v_text.clone()])?], &[])?;
    v_short_of_powder = { let o8 = V::Bool(rt::contains(&v_after, rt::k(K + 7 /* powder */))?); if rt::truthy(&o8) { o8 } else { { let o7 = V::Bool(rt::contains(&v_after, rt::k(K + 6 /* flakes */))?); if rt::truthy(&o7) { o7 } else { rt::b(B::re_search, &[rt::k(K + 5).clone(), v_text.clone()], &[])? } } } };
    if rt::truthy(&v_short_of_powder) {
        return Ok(rt::k(K + 8).clone());
    }
    return Ok(rt::k(K + 9).clone());
}
static SIG__the_chilli_swap: rt::Sig = rt::Sig { name: "_the_chilli_swap", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks what to have in the place of the food it names.
///
/// The gate on the row itself: a taste with no ask in it is somebody saying what they will not
/// eat, and the store answers that with a note, or the food's own "no onion then" plan row does.
/// Letting this row win those lines took the answer away rather than giving a better one.
pub fn _asks_for_a_swap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_at = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o9 = rt::get(&{ let o11 = v_understood.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 3 /*  */).clone() } }))?)?, rt::k(K + 2 /*   */))?;
    if !{ let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::g(n::G_ASKS_FOR_A_SWAP))? {
    let v_phrase = x13;
    if rt::contains(&v_text, &v_phrase)? { r12 = true; break 'g12; }
    }
r12 } {
        return Ok(V::Bool(false));
    }
    'l15: for x14 in rt::iter(rt::k(K + 10))? {
        v_phrase = x14;
        v_at = rt::method(&v_text, "find", &[v_phrase.clone()], &[])?;
        if (rt::ge(&v_at, &V::Int(0))? && { let mut r16 = false;
        'g16: for x17 in rt::iter(&rt::g(n::G_REFUSED_FOR))? {
        let v_name = x17;
        if rt::contains(&rt::slice(&v_text, &v_at, &V::None, &V::None)?, &v_name)? { r16 = true; break 'g16; }
        }
r16 }) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__asks_for_a_swap: rt::Sig = rt::Sig { name: "_asks_for_a_swap", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What to put in the place of the food the line says it will not eat.
///
/// A line that names the food after "instead of" is the shortage question, not the taste: the
/// row for that food answers "what can i use instead of mushrooms" with tinned or frozen ones,
/// which is the right answer to a pantry and the wrong one to a person who cannot stand them.
/// This row stands down there and the food's own swap row takes the turn.
pub fn _refused_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_at = V::Undef;
    let mut v_name = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::join(rt::k(K + 2 /*   */), { let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&{ let o20 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o20) { o20 } else { V::list(vec![]) } })? {
    let v_word = x19;
    l18.push(rt::lower(&rt::str(&v_word))?);
    }
l18 })?)?, rt::k(K + 2 /*   */))?;
    v_text = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o21 = rt::get(&{ let o23 = v_understood.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 3 /*  */).clone() } }))?)?, rt::k(K + 2 /*   */))?;
    if !{ let mut r24 = false;
    'g24: for x25 in rt::iter(&rt::g(n::G_ASKS_FOR_A_SWAP))? {
    let v_phrase = x25;
    if rt::contains(&v_text, &v_phrase)? { r24 = true; break 'g24; }
    }
r24 } {
        return Ok(V::None);
    }
    'l27: for x26 in rt::iter(rt::k(K + 10))? {
        v_phrase = x26;
        v_at = rt::method(&v_text, "find", &[v_phrase.clone()], &[])?;
        if (rt::ge(&v_at, &V::Int(0))? && { let mut r28 = false;
        'g28: for x29 in rt::iter(&rt::g(n::G_REFUSED_FOR))? {
        let v_name = x29;
        if rt::contains(&rt::slice(&v_text, &v_at, &V::None, &V::None)?, &v_name)? { r28 = true; break 'g28; }
        }
r28 }) {
            return Ok(V::None);
        }
    }
    'l31: for x30 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_REFUSED_FOR)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x30;
        if (rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 2 /*   */), &v_name)?, rt::k(K + 2 /*   */))?)? || rt::eq(&rt::strip(&v_said)?, &v_name)) {
            return Ok(rt::index(&rt::g(n::G_REFUSED_FOR), &v_name)?);
        }
    }
    return Ok(V::None);
}
static SIG__refused_food: rt::Sig = rt::Sig { name: "_refused_food", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The ingredient the line names after "instead of", as the words it used.
pub fn _swapped_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_position = V::Undef;
    let mut v_word = V::Undef;
    let mut v_following = V::Undef;
    v_said = V::list(vec![]);
    v_words = rt::split(&rt::method(&rt::method(&rt::lower(&rt::str(&{ let o32 = v_text.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 3 /*  */).clone() } }))?, "replace", &[rt::k(K + 12 /* , */).clone(), rt::k(K + 2 /*   */).clone()], &[])?, "replace", &[rt::k(K + 13 /* . */).clone(), rt::k(K + 2 /*   */).clone()], &[])?)?;
    'l34: for x33 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w35 = x33;
        let u35 = rt::unpack(&w35, 2)?;
        v_position = u35[0].clone();
        v_word = u35[1].clone();
        if !rt::eq_str(&v_word, "instead") {
            continue 'l34;
        }
        if (rt::ge(&rt::add(&v_position, &V::Int(1))?, &V::int(rt::len(&v_words)?))? || !rt::eq_str(&rt::index(&v_words, &rt::add(&v_position, &V::Int(1))?)?, "of")) {
            continue 'l34;
        }
        'l37: for x36 in rt::iter(&rt::slice(&v_words, &rt::add(&v_position, &V::Int(2))?, &V::None, &V::None)?)? {
            v_following = x36;
            if rt::contains(&rt::g(n::G__SWAP_STOP), &v_following)? {
                break 'l37;
            }
            let _ = rt::method(&v_said, "append", &[v_following.clone()], &[])?;
        }
    }
    return Ok(v_said.clone());
}
static SIG__swapped_out: rt::Sig = rt::Sig { name: "_swapped_out", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The row's reply, with two general stand-downs in front of it.
///
/// The first is the phrase itself rather than a list of pairs: a row answers nothing when the
/// line names something else as the thing being replaced and the row does not own one of those
/// words ("instead of plain flour" on the cheese row). `_the_other_side_of_a_swap` can only
/// name the pairs the file already knows about.
///
/// The second is the dish ask: a shortage inside "what can i make" wants something to eat, not
/// another kind of the same ingredient.
pub fn _fenced(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_own = V::Undef;
    let mut v_taste_row = V::Undef;
    let mut v_answer = V::Undef;
    v_own = V::set({ let mut t38 = rt::Set::default();
    for x39 in rt::iter(&self::_names(&[rt::index(&rt::getattr(&v_row, "key")?, &V::Int(0))?])?)? {
    let v_name = x39;
    for x40 in rt::iter(&rt::split(&rt::lower(&rt::str(&v_name))?)?)? {
    let v_word = x40;
    let y38 = v_word.clone();
    rt::set_put(&mut t38, y38)?;
    }
    }
t38 });
    v_taste_row = V::Bool(rt::eq_str(&rt::str(&{ let o41 = rt::b(B::getattr_, &[v_row.clone(), rt::k(K + 17 /* id */).clone(), rt::k(K + 3 /*  */).clone()], &[])?; if rt::truthy(&o41) { o41 } else { rt::k(K + 3 /*  */).clone() } }), "swap-what-i-will-not-eat"));
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_own = v_own.clone(); let v_row = v_row.clone(); let v_said = v_said.clone(); let v_taste_row = v_taste_row.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_swapped = V::Undef;
    let mut v_asking_for_a_dish = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o42 = rt::get(&{ let o44 = v_understood.clone(); if rt::truthy(&o44) { o44 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o42) { o42 } else { rt::k(K + 3 /*  */).clone() } }))?)?, rt::k(K + 2 /*   */))?;
    v_swapped = self::_swapped_out(&[v_text.clone()])?;
    if (rt::truthy(&v_swapped) && !{ let mut r45 = false;
    'g45: for x46 in rt::iter(&v_swapped)? {
    let v_word = x46;
    for x47 in rt::iter(&v_own)? {
    let v_mine = x47;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_mine.clone()])?) { r45 = true; break 'g45; }
    }
    }
r45 }) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if (!rt::truthy(&v_taste_row) && { let mut r48 = false;
    'g48: for x49 in rt::iter(&rt::g(n::G_TASTE_SAID))? {
    let v_phrase = x49;
    if rt::contains(&v_text, &v_phrase)? { r48 = true; break 'g48; }
    }
r48 } && { let mut r50 = false;
    'g50: for x51 in rt::iter(&rt::g(n::G_ASKS_FOR_A_SWAP))? {
    let v_phrase = x51;
    if rt::contains(&v_text, &v_phrase)? { r50 = true; break 'g50; }
    }
r50 } && { let mut r52 = false;
    'g52: for x53 in rt::iter(&self::_names(&[rt::index(&rt::getattr(&v_row, "key")?, &V::Int(0))?])?)? {
    let v_name = x53;
    if !!rt::contains(&rt::str(&v_name), rt::k(K + 2 /*   */))? { continue; }
    if rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&v_name))?)?, rt::k(K + 2 /*   */))?)? { r52 = true; break 'g52; }
    }
r52 }) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_asking_for_a_dish = V::Bool({ let mut r54 = false;
    'g54: for x55 in rt::iter(&rt::g(n::G__MAKE_ASK))? {
    let v_phrase = x55;
    if rt::contains(&v_text, &v_phrase)? { r54 = true; break 'g54; }
    }
r54 });
    if (rt::truthy(&v_asking_for_a_dish) && !{ let mut r56 = false;
    'g56: for x57 in rt::iter(&rt::g(n::G__SWAP_SAID))? {
    let v_phrase = x57;
    if rt::contains(&v_text, &v_phrase)? { r56 = true; break 'g56; }
    }
r56 }) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(if rt::truthy(&rt::b(B::callable, &[v_said.clone()], &[])?) { rt::call(&v_said.clone(), &[v_memory.clone(), v_understood.clone()], &[])? } else { v_said.clone() });
}) };
    return Ok(v_answer.clone());
}
static SIG__fenced: rt::Sig = rt::Sig { name: "_fenced", params: &["row", "said"], positional: 2, vararg: false, kwarg: false };

/// Every row is fenced, so a row added later is fenced without being told to be.
pub fn _fence_every_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rows = a[0].clone();
    let mut v_row = V::Undef;
    'l59: for x58 in rt::iter(&v_rows)? {
        v_row = x58;
        let w60 = self::_fenced(&[v_row.clone(), rt::getattr(&v_row, "reply")?])?;
        rt::setattr(&v_row, "reply", w60)?;
    }
    Ok(V::None)
}
static SIG__fence_every_row: rt::Sig = rt::Sig { name: "_fence_every_row", params: &["rows"], positional: 1, vararg: false, kwarg: false };

/// The alternative names of one key part, as written ("olive oil" gives one name).
pub fn _names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    return Ok(rt::b(B::tuple, &[if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) }], &[])?);
}
static SIG__names: rt::Sig = rt::Sig { name: "_names", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// True for "olive" and "olives", so a plural never reads as a different ingredient.
pub fn _same_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    return Ok(V::Bool(rt::eq(&rt::method(&rt::lower(&rt::str(&v_one))?, "rstrip", &[rt::k(K + 18 /* s */).clone()], &[])?, &rt::method(&rt::lower(&rt::str(&v_other))?, "rstrip", &[rt::k(K + 18 /* s */).clone()], &[])?)));
}
static SIG__same_word: rt::Sig = rt::Sig { name: "_same_word", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// True when every word of `name` is a word of the row's own name.
///
/// The word forms are loose, so "instead of olives" also matches "instead of olive oil": a row
/// that stood down on it would stand down on its own question.
pub fn _inside(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_mine = a[1].clone();
    return Ok(V::Bool({ let mut r61 = true;
    'g61: for x62 in rt::iter(&rt::split(&rt::str(&v_name))?)? {
    let v_word = x62;
    if !{ let mut r63 = false;
    'g63: for x64 in rt::iter(&v_mine)? {
    let v_own = x64;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_own.clone()])?) { r63 = true; break 'g63; }
    }
r63 } { r61 = false; break 'g61; }
    }
r61 }));
}
static SIG__inside: rt::Sig = rt::Sig { name: "_inside", params: &["name", "mine"], positional: 2, vararg: false, kwarg: false };

/// Give every row the name of every *other* ingredient, on the far side of "instead of".
///
/// "Can I use butter instead of oil in a cake" is a question about the oil that has run out, and
/// both rows are reachable from it: the butter row has the butter, the words "can i use" and
/// "instead of", and the oil row has the oil. Half of the lines people write in this shape were
/// answered by the wrong side of it, because which ingredient is missing is told by the words
/// after "instead of" and the matcher weighs every word the same.
///
/// So a row stands down whenever another ingredient in this file is named as the one being
/// replaced. It costs nothing on the question the row is for: a swap line names the ingredient
/// that has gone and no second one ("what can i use instead of butter", "no butter left"), and
/// when it does name a second one that second ingredient is the missing one, and its own row -
/// or cooking.py's verdict for the pair - answers it.
///
/// Two names are left out. One is the row's own name, since "instead of cream cheese" is the
/// cream cheese row's line. The other is a name whose words all sit inside the row's own name
/// (see _inside). Only the first key part is read - the second is SWAP_ASK, and its words are
/// the ask, never a thing a cook can be short of.
pub fn _the_other_side_of_a_swap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rows = a[0].clone();
    let mut v_row = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_own_words = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_other = V::Undef;
    let mut v_name = V::Undef;
    'l66: for x65 in rt::iter(&v_rows)? {
        v_row = x65;
        v_mine = V::set({ let mut t67 = rt::Set::default();
        for x68 in rt::iter(&self::_names(&[rt::index(&rt::getattr(&v_row, "key")?, &V::Int(0))?])?)? {
        let v_name = x68;
        let y67 = rt::lower(&rt::str(&v_name))?;
        rt::set_put(&mut t67, y67)?;
        }
t67 });
        v_own_words = V::set({ let mut t69 = rt::Set::default();
        for x70 in rt::iter(&v_mine)? {
        let v_name = x70;
        for x71 in rt::iter(&rt::split(&v_name)?)? {
        let v_word = x71;
        let y69 = v_word.clone();
        rt::set_put(&mut t69, y69)?;
        }
        }
t69 });
        v_phrases = V::list(vec![]);
        'l73: for x72 in rt::iter(&v_rows)? {
            v_other = x72;
            if rt::is(&v_other, &v_row) {
                continue 'l73;
            }
            'l75: for x74 in rt::iter(&self::_names(&[rt::index(&rt::getattr(&v_other, "key")?, &V::Int(0))?])?)? {
                v_name = x74;
                if (rt::contains(&v_mine, &rt::lower(&rt::str(&v_name))?)? || rt::truthy(&self::_inside(&[v_name.clone(), v_own_words.clone()])?)) {
                    continue 'l75;
                }
                let _ = rt::method(&v_phrases, "append", &[rt::add(rt::k(K + 0 /* instead of  */), &rt::str(&v_name))?], &[])?;
                let _ = rt::method(&v_phrases, "append", &[rt::add(rt::k(K + 1 /* in place of  */), &rt::str(&v_name))?], &[])?;
            }
        }
        if rt::truthy(&v_phrases) {
            let w76 = rt::add(&rt::getattr(&v_row, "avoid")?, &rt::b(B::tuple, &[v_phrases.clone()], &[])?)?;
            rt::setattr(&v_row, "avoid", w76)?;
        }
    }
    Ok(V::None)
}
static SIG__the_other_side_of_a_swap: rt::Sig = rt::Sig { name: "_the_other_side_of_a_swap", params: &["rows"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 19).clone());
    rt::gset(n::G_SWAP_ASK, rt::k(K + 20).clone());
    rt::gset(n::G_FAT_SWAP, V::Int(6));
    rt::gset(n::G__other_way_round, rt::def(&SIG__other_way_round, vec![], self::_other_way_round));
    rt::gset(n::G_NOT_A_SWAP, rt::k(K + 21).clone());
    rt::gset(n::G_NOT_A_SWAP_EITHER, rt::k(K + 22).clone());
    rt::gset(n::G__the_chilli_swap, rt::def(&SIG__the_chilli_swap, vec![], self::_the_chilli_swap));
    rt::gset(n::G_TASTE_SAID, rt::k(K + 23).clone());
    rt::gset(n::G_ASKS_FOR_A_SWAP, rt::k(K + 24).clone());
    rt::gset(n::G_LEAVE_OUT_ASK, rt::k(K + 25).clone());
    rt::gset(n::G_REFUSED_ASK, rt::add(&rt::g_checked(n::G_TASTE_SAID, "TASTE_SAID")?, &rt::g_checked(n::G_ASKS_FOR_A_SWAP, "ASKS_FOR_A_SWAP")?)?);
    rt::gset(n::G_REFUSED_FOR, rt::k(K + 26).clone());
    rt::gset(n::G__asks_for_a_swap, rt::def(&SIG__asks_for_a_swap, vec![], self::_asks_for_a_swap));
    rt::gset(n::G__refused_food, rt::def(&SIG__refused_food, vec![], self::_refused_food));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i77: Vec<V> = Vec::new();
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 16 /* swap-what-i-will-not-eat */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_TASTE_SAID, "TASTE_SAID")?, &rt::g_checked(n::G_LEAVE_OUT_ASK, "LEAVE_OUT_ASK")?)?, rt::g_checked(n::G_REFUSED_ASK, "REFUSED_ASK")?]), rt::g(n::G__refused_food), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 27))?, V::Int(2), rt::add(&rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, &rt::g_checked(n::G_REFUSED_ASK, "REFUSED_ASK")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_a_swap), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 28 /* swap-butter-plain */).clone(), V::tuple(vec![rt::k(K + 29).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 30).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &self::_other_way_round(&[V::tuple(vec![rt::k(K + 31 /* margarine */).clone(), rt::k(K + 32 /* oil */).clone(), rt::k(K + 33 /* lard */).clone(), rt::k(K + 34 /* ghee */).clone(), rt::k(K + 35 /* shortening */).clone()])])?)?, rt::k(K + 36))?, rt::g_checked(n::G_FAT_SWAP, "FAT_SWAP")?, rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 37 /* swap-margarine */).clone(), V::tuple(vec![rt::k(K + 38).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 39).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &self::_other_way_round(&[V::tuple(vec![rt::k(K + 40 /* butter */).clone(), rt::k(K + 32 /* oil */).clone(), rt::k(K + 33 /* lard */).clone(), rt::k(K + 34 /* ghee */).clone(), rt::k(K + 35 /* shortening */).clone()])])?)?, rt::k(K + 41))?, rt::g_checked(n::G_FAT_SWAP, "FAT_SWAP")?, rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 42 /* swap-lard */).clone(), V::tuple(vec![rt::k(K + 43).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 44).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), rt::g_checked(n::G_FAT_SWAP, "FAT_SWAP")?, rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 45 /* swap-oil-baking */).clone(), rt::k(K + 46).clone(), rt::k(K + 47).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &self::_other_way_round(&[V::tuple(vec![rt::k(K + 40 /* butter */).clone(), rt::k(K + 31 /* margarine */).clone(), rt::k(K + 33 /* lard */).clone(), rt::k(K + 34 /* ghee */).clone()])])?)?, rt::k(K + 48))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 49 /* swap-oil-plain */).clone(), V::tuple(vec![rt::k(K + 50).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 51).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &self::_other_way_round(&[V::tuple(vec![rt::k(K + 40 /* butter */).clone(), rt::k(K + 31 /* margarine */).clone(), rt::k(K + 33 /* lard */).clone(), rt::k(K + 34 /* ghee */).clone()])])?)?, rt::k(K + 52))?, rt::g_checked(n::G_FAT_SWAP, "FAT_SWAP")?, rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 53 /* swap-sugar */).clone(), V::tuple(vec![rt::k(K + 54).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 55).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &self::_other_way_round(&[V::tuple(vec![rt::k(K + 56 /* honey */).clone(), rt::k(K + 57 /* syrup */).clone(), rt::k(K + 58 /* treacle */).clone()])])?)?, rt::k(K + 59))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 60 /* swap-honey */).clone(), V::tuple(vec![rt::k(K + 61).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 62).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &self::_other_way_round(&[V::tuple(vec![rt::k(K + 63 /* sugar */).clone(), rt::k(K + 57 /* syrup */).clone(), rt::k(K + 58 /* treacle */).clone()])])?)?, rt::k(K + 64))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 65 /* swap-golden-syrup */).clone(), V::tuple(vec![rt::k(K + 66).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 67).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 68))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 69 /* swap-chocolate */).clone(), V::tuple(vec![rt::k(K + 70).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 71).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 72))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 73 /* swap-cream-cheese */).clone(), V::tuple(vec![rt::k(K + 74).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 75).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 76))?, V::Int(3), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 77 /* swap-sour-cream */).clone(), V::tuple(vec![rt::k(K + 78).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 79).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 80))?, V::Int(3), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 81 /* swap-mayonnaise */).clone(), V::tuple(vec![rt::k(K + 82).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 83).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 84 /* swap-vinegar */).clone(), V::tuple(vec![rt::k(K + 85).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 86).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 87))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 88 /* swap-stock */).clone(), V::tuple(vec![rt::k(K + 89).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 90).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 91))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 92 /* swap-breadcrumbs */).clone(), V::tuple(vec![rt::k(K + 93).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 94).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 95 /* swap-parmesan */).clone(), V::tuple(vec![rt::k(K + 96).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 97).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 98))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 99 /* swap-tomato-puree */).clone(), V::tuple(vec![rt::k(K + 100).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 101).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 102 /* swap-coconut-milk */).clone(), V::tuple(vec![rt::k(K + 103).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 104).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 105 /* swap-oats */).clone(), V::tuple(vec![rt::k(K + 106).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 107).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 108))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 109 /* swap-suet */).clone(), V::tuple(vec![rt::k(K + 110).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 111).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 112 /* swap-garlic */).clone(), V::tuple(vec![rt::k(K + 113).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 114).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 115))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 116 /* swap-onion */).clone(), V::tuple(vec![rt::k(K + 117).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 118).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 119))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 120 /* swap-fresh-herbs */).clone(), V::tuple(vec![rt::k(K + 121).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 122).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 123))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 124 /* swap-flour */).clone(), V::tuple(vec![rt::k(K + 125).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 126).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 127))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 128 /* swap-bread-flour */).clone(), V::tuple(vec![rt::k(K + 129).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 130).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 131))?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 132 /* swap-cheese */).clone(), V::tuple(vec![rt::k(K + 133).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 134).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 135))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 136 /* swap-dried-tomatoes */).clone(), V::tuple(vec![rt::k(K + 137).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 138).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 139 /* swap-double-cream */).clone(), V::tuple(vec![rt::k(K + 140).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 141).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 142 /* swap-ricotta */).clone(), V::tuple(vec![rt::k(K + 143).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 144).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 145 /* swap-mascarpone */).clone(), V::tuple(vec![rt::k(K + 146).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 147).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 148 /* swap-condensed-milk */).clone(), V::tuple(vec![rt::k(K + 149).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 150).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 151 /* swap-evaporated-milk */).clone(), V::tuple(vec![rt::k(K + 152).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 153).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 154 /* swap-soy-sauce */).clone(), V::tuple(vec![rt::k(K + 155).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 156).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 157 /* swap-worcestershire */).clone(), V::tuple(vec![rt::k(K + 158).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 159).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 160 /* swap-fish-sauce */).clone(), V::tuple(vec![rt::k(K + 161).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 162).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 163 /* swap-oyster-sauce */).clone(), V::tuple(vec![rt::k(K + 164).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 165).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 166 /* swap-mustard */).clone(), V::tuple(vec![rt::k(K + 167).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 168).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 169 /* swap-ketchup */).clone(), V::tuple(vec![rt::k(K + 170).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 171).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 172 /* swap-tahini */).clone(), V::tuple(vec![rt::k(K + 173).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 174).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 175 /* swap-anchovies */).clone(), V::tuple(vec![rt::k(K + 176).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 177).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 178 /* swap-capers */).clone(), V::tuple(vec![rt::k(K + 179).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 180).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 181 /* swap-cheddar */).clone(), V::tuple(vec![rt::k(K + 182).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 183).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 184 /* swap-mozzarella */).clone(), V::tuple(vec![rt::k(K + 185).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 186).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 187 /* swap-feta */).clone(), V::tuple(vec![rt::k(K + 188).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 189).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 190 /* swap-bacon */).clone(), V::tuple(vec![rt::k(K + 191).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 192).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 193 /* swap-pancetta */).clone(), V::tuple(vec![rt::k(K + 194).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 195).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 196 /* swap-chorizo */).clone(), V::tuple(vec![rt::k(K + 197).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 198).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 199 /* swap-ginger */).clone(), V::tuple(vec![rt::k(K + 200).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 201).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 202 /* swap-chilli */).clone(), V::tuple(vec![rt::k(K + 203).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::g(n::G__the_chilli_swap), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 204 /* swap-cumin */).clone(), V::tuple(vec![rt::k(K + 205).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 206).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 207 /* swap-paprika */).clone(), V::tuple(vec![rt::k(K + 208).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 209).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 210 /* swap-cinnamon */).clone(), V::tuple(vec![rt::k(K + 211).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 212).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 213 /* swap-vanilla */).clone(), V::tuple(vec![rt::k(K + 214).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 215).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 216 /* swap-cocoa */).clone(), V::tuple(vec![rt::k(K + 217).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 218).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 219 /* swap-gelatine */).clone(), V::tuple(vec![rt::k(K + 220).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 221).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 222 /* swap-lentils */).clone(), V::tuple(vec![rt::k(K + 223).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 224).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 225 /* swap-chickpeas */).clone(), V::tuple(vec![rt::k(K + 226).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 227).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 228 /* swap-beans */).clone(), V::tuple(vec![rt::k(K + 229).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 230).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::g_checked(n::G_FAT_SWAP, "FAT_SWAP")?, rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 231 /* swap-saffron */).clone(), V::tuple(vec![rt::k(K + 232).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 233).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 234 /* swap-raisins */).clone(), V::tuple(vec![rt::k(K + 235).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 236).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 237 /* swap-dates */).clone(), V::tuple(vec![rt::k(K + 238).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 239).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 240 /* swap-banana */).clone(), V::tuple(vec![rt::k(K + 241).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 242).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 243 /* swap-apple-sauce */).clone(), V::tuple(vec![rt::k(K + 244).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 245).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 246 /* swap-olive-oil */).clone(), V::tuple(vec![rt::k(K + 247).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 248).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::g_checked(n::G_FAT_SWAP, "FAT_SWAP")?, rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 249 /* swap-olives */).clone(), V::tuple(vec![rt::k(K + 250).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 251).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 252 /* swap-creamed-coconut */).clone(), V::tuple(vec![rt::k(K + 253).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 254).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 255 /* swap-semolina */).clone(), V::tuple(vec![rt::k(K + 256).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 257).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 258 /* swap-polenta */).clone(), V::tuple(vec![rt::k(K + 259).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 260).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 261 /* swap-beer */).clone(), V::tuple(vec![rt::k(K + 262).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 263).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 264 /* swap-bicarbonate */).clone(), V::tuple(vec![rt::k(K + 265).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 266).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 267))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 268 /* swap-leeks */).clone(), V::tuple(vec![rt::k(K + 269).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 270).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 271 /* swap-couscous */).clone(), V::tuple(vec![rt::k(K + 272).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 273).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 274 /* swap-bulgur */).clone(), V::tuple(vec![rt::k(K + 275).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 276).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 277 /* swap-quinoa */).clone(), V::tuple(vec![rt::k(K + 278).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 279).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 280 /* swap-pearl-barley */).clone(), V::tuple(vec![rt::k(K + 281).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 282).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 283 /* swap-ground-almonds */).clone(), V::tuple(vec![rt::k(K + 284).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 285).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 286))?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 287 /* swap-pine-nuts */).clone(), V::tuple(vec![rt::k(K + 288).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 289).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 290 /* swap-walnuts */).clone(), V::tuple(vec![rt::k(K + 291).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 292).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 293 /* swap-peanut-butter */).clone(), V::tuple(vec![rt::k(K + 294).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 295).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 296))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 297 /* swap-sesame-oil */).clone(), V::tuple(vec![rt::k(K + 298).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 299).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 300))?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 301 /* swap-spinach */).clone(), V::tuple(vec![rt::k(K + 302).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 303).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 304 /* swap-peas */).clone(), V::tuple(vec![rt::k(K + 305).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 306).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?, rt::k(K + 307))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 308 /* swap-mushrooms */).clone(), V::tuple(vec![rt::k(K + 309).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 310).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 311))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 312 /* swap-courgette */).clone(), V::tuple(vec![rt::k(K + 313).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 314).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 315 /* swap-aubergine */).clone(), V::tuple(vec![rt::k(K + 316).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 317).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 318 /* swap-peppers */).clone(), V::tuple(vec![rt::k(K + 319).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 320).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 321))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 322 /* swap-celery */).clone(), V::tuple(vec![rt::k(K + 323).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 324).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 325 /* swap-harissa */).clone(), V::tuple(vec![rt::k(K + 326).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 327).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 328 /* swap-miso */).clone(), V::tuple(vec![rt::k(K + 329).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 330).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 331 /* swap-curry-paste */).clone(), V::tuple(vec![rt::k(K + 332).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 333).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 334))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 335 /* swap-maple-syrup */).clone(), V::tuple(vec![rt::k(K + 336).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 337).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 338))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 339 /* swap-brandy */).clone(), V::tuple(vec![rt::k(K + 340).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 341).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 342))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 343 /* swap-tofu */).clone(), V::tuple(vec![rt::k(K + 344).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 345).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 346))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 347 /* swap-paneer */).clone(), V::tuple(vec![rt::k(K + 348).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 349).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 350 /* swap-halloumi */).clone(), V::tuple(vec![rt::k(K + 351).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 352).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 353 /* swap-jam */).clone(), V::tuple(vec![rt::k(K + 354).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 355).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 356))?, V::Int(4), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 357 /* swap-rice */).clone(), V::tuple(vec![rt::k(K + 358).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 359).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 360))?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 361 /* swap-pasta */).clone(), V::tuple(vec![rt::k(K + 362).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 363).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 364))?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 365 /* swap-tinned-tomatoes */).clone(), V::tuple(vec![rt::k(K + 366).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 367).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 368))?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 369 /* swap-oat-milk */).clone(), V::tuple(vec![rt::k(K + 370).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 371).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 372 /* swap-cocoa-butter */).clone(), V::tuple(vec![rt::k(K + 373).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 374).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 375))?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 376 /* swap-digestive-biscuits */).clone(), V::tuple(vec![rt::k(K + 377).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 378).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 379))?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 380 /* swap-noodles */).clone(), V::tuple(vec![rt::k(K + 381).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 382).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 383 /* swap-bread */).clone(), V::tuple(vec![rt::k(K + 384).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 385).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 386))?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 387 /* swap-brown-sauce */).clone(), V::tuple(vec![rt::k(K + 388).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 389).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 390))?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 391 /* swap-gravy */).clone(), V::tuple(vec![rt::k(K + 392).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 393).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 394))?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 395 /* swap-tortillas */).clone(), V::tuple(vec![rt::k(K + 396).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 397).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 398))?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 399 /* swap-sriracha */).clone(), V::tuple(vec![rt::k(K + 400).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 401).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 402 /* swap-pineapple */).clone(), V::tuple(vec![rt::k(K + 403).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 404).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, rt::k(K + 405))?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i77.push(crate::knowledge::lookup::entry(&[rt::k(K + 406 /* swap-cream-of-tartar */).clone(), V::tuple(vec![rt::k(K + 407).clone(), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?]), rt::k(K + 408).clone(), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, &rt::g_checked(n::G_NOT_A_SWAP_EITHER, "NOT_A_SWAP_EITHER")?)?, V::Int(5), rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i77 }));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__SWAP_STOP, rt::k(K + 409).clone());
    rt::gset(n::G__MAKE_ASK, rt::k(K + 410).clone());
    rt::gset(n::G__SWAP_SAID, rt::k(K + 411).clone());
    rt::gset(n::G__swapped_out, rt::def(&SIG__swapped_out, vec![], self::_swapped_out));
    rt::gset(n::G__fenced, rt::def(&SIG__fenced, vec![], self::_fenced));
    rt::gset(n::G__fence_every_row, rt::def(&SIG__fence_every_row, vec![], self::_fence_every_row));
    rt::gset(n::G__names, rt::def(&SIG__names, vec![], self::_names));
    rt::gset(n::G__same_word, rt::def(&SIG__same_word, vec![], self::_same_word));
    rt::gset(n::G__inside, rt::def(&SIG__inside, vec![], self::_inside));
    rt::gset(n::G__the_other_side_of_a_swap, rt::def(&SIG__the_other_side_of_a_swap, vec![], self::_the_other_side_of_a_swap));
    let _ = self::_the_other_side_of_a_swap(&[rt::g_checked(n::G_ENTRIES, "ENTRIES")?])?;
    let _ = self::_fence_every_row(&[rt::g_checked(n::G_ENTRIES, "ENTRIES")?])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
