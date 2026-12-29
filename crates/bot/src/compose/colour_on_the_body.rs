//! Generated from `bot/compose/colour_on_the_body.py` by tools/py2rs.py.
//!
//! A colour on a part of the person's own body, and a blush, are answered rather than filed.
//!
//! "my back is red", "my neck is blotchy", "my face has gone bright red" are a person showing you
//! something. Every reading around them wants a shape of its own - a pain, an itch, a rash, a body
//! word the knowledge base knows - and a colour on its own is none of those, so the line fell to the
//! floor ("Got it. Is there anything you'd like a hand with?", "I'm listening — say more if it
//! helps."), which says nothing about the patch just mentioned. Some were worse than the floor: the
//! -ed catch-all read "red" as a past tense and answered "my arm is red" as an account of a nice day,
//! and "my ears went red" reached the laundry card.
//!
//! Two readings, one module:
//!
//! * a patch of colour on their own body gets what a patch like that usually is (contact or heat - a
//!   soap, a plant, sweat) and the one question that settles it: how long, and does it itch. Nothing
//!   is named as a diagnosis and no fact is invented; a pharmacist looks at the ones that spread or
//!   hurt.
//! * a face, cheek, neck or ear that goes red *in a moment* is a blush, not a patch. The advice for a
//!   patch - keep soap off it, let it settle - is about the wrong thing entirely for somebody telling
//!   you they go red when they talk to people, so it gets its own short answer and one question.
//!
//! It stands down for a colour that is not on a body (the wash, a carpet, the sky), somebody else's
//! body (a child, a partner, the dog), a symptom word beside the colour ("red and itchy" has its own
//! question, and a red patch that is hot or spreading is the one to get looked at today), the inside
//! of a mouth or an eye, and a colour that already has a reading of its own (a yellow skin is
//! jaundice, a black nail is blood under it, a purple patch is a bruise).
//!
//! Nothing else is claimed: `reply_for` returns None on every line this cannot read, so the line keeps
//! whatever answer it had.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 20;
const K: u32 = 761;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 636;
    pub const G_COLOUR: u32 = 637;
    pub const G_BLUSH: u32 = 638;
    pub const G_BODY_PARTS: u32 = 639;
    pub const G_ALSO_A_SYMPTOM: u32 = 640;
    pub const G_A_BURN: u32 = 641;
    pub const G_INSIDE: u32 = 642;
    pub const G_SOMEWHERE_ELSE: u32 = 643;
    pub const G_SOMEONE_ELSE: u32 = 644;
    pub const G_PETS: u32 = 645;
    pub const G_NOT_A_PATCH: u32 = 646;
    pub const G_PATCH_POOL: u32 = 647;
    pub const G_BLUSH_POOL: u32 = 648;
    pub const G_WORD: u32 = 649;
    pub const G__words: u32 = 650;
    pub const G__last_reply: u32 = 651;
    pub const G__pick: u32 = 652;
    pub const G__someone_elses: u32 = 653;
    pub const G__thread_names_a_pet: u32 = 654;
    pub const G_reply_for: u32 = 655;
}


pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_WORD), "findall", &[rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 0 /* ’ */).clone(), rt::k(K + 1 /* ' */).clone()], &[])?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// What the bot said on the turn before, if the store has it.
pub fn _last_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = { let o1 = rt::get(&{ let o3 = v_memory.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o1) { o1 } else { V::list(vec![]) } };
    'l5: for x4 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x4;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 3 /* bot */))?)) {
            return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&rt::index(&v_turn, rt::k(K + 3 /* bot */))?))?], &[])?);
        }
    }
    return Ok(rt::k(K + 5 /*  */).clone());
}
static SIG__last_reply: rt::Sig = rt::Sig { name: "_last_reply", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A wording for this line, never the whole of what the bot said last time.
///
/// The arbiter passes over a candidate that only repeats the bot's previous reply, and the line
/// after a patch is often another patch ("my neck is blotchy" then "my chest is red"): with one
/// wording chosen by the line alone the second turn would repeat the first and the arbiter would
/// hand the turn to whatever card the words matched - the wash card, for "i go bright red when i
/// talk to people". So the wording steps on when it would be the last one said again.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_start = V::Undef;
    let mut v_last = V::Undef;
    let mut v_step = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&v_pool) {
        return Ok(rt::k(K + 5 /*  */).clone());
    }
    v_start = rt::rem(&rt::b(B::sum, &[rt::generator({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&rt::lower(&v_line)?)? {
    let v_letter = x7;
    l6.push(rt::b(B::ord, &[v_letter.clone()], &[])?);
    }
l6 })], &[])?, &V::int(rt::len(&v_pool)?))?;
    v_last = self::_last_reply(&[v_memory.clone()])?;
    'l9: for x8 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_pool)?)], &[])?)? {
        v_step = x8;
        v_said = rt::index(&v_pool, &rt::rem(&rt::add(&v_start, &v_step)?, &V::int(rt::len(&v_pool)?))?)?;
        if (!rt::truthy(&v_last) || !rt::contains(&v_last, &rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&v_said)?], &[])?)?) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::index(&v_pool, &v_start)?);
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["pool", "line", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line says whose body it is and it is not the person typing.
///
/// "my son's arm", "my sons arm" and "his arm" are all somebody else. The plural is read by
/// dropping one trailing s, and only when what is left is a person word - "his" must not become
/// "hi" and slip through, which is how "the skin under his belly is red" was answered as the
/// person's own patch.
pub fn _someone_elses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_suffix = V::Undef;
    'l11: for x10 in rt::iter(&v_words)? {
        v_word = x10;
        if (rt::contains(&rt::g(n::G_SOMEONE_ELSE), &v_word)? || rt::contains(&rt::g(n::G_PETS), &v_word)?) {
            return Ok(V::Bool(true));
        }
        'l13: for x12 in rt::iter(rt::k(K + 6))? {
            v_suffix = x12;
            if (rt::truthy(&rt::method(&v_word, "endswith", &[v_suffix.clone()], &[])?) && rt::contains(&rt::bit_or(&rt::g(n::G_SOMEONE_ELSE), &rt::g(n::G_PETS))?, &rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_suffix)?))?, &V::None)?)?) {
                return Ok(V::Bool(true));
            }
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 7 /* s */).clone()], &[])?) && rt::contains(&rt::bit_or(&rt::g(n::G_SOMEONE_ELSE), &rt::g(n::G_PETS))?, &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__someone_elses: rt::Sig = rt::Sig { name: "_someone_elses", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the last few turns were about an animal, whose skin is not the person's.
pub fn _thread_names_a_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = { let o14 = rt::get(&{ let o16 = v_memory.clone(); if rt::truthy(&o16) { o16 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o14) { o14 } else { V::list(vec![]) } };
    v_seen = V::Int(0);
    'l18: for x17 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x17;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l18;
        }
        v_said = rt::lower(&rt::strip(&{ let o19 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 5 /*  */).clone() } })?)?;
        if !rt::truthy(&v_said) {
            continue 'l18;
        }
        let z20 = V::Int(1);
        rt::iadd(&mut v_seen, &z20)?;
        if rt::gt(&v_seen, &V::Int(4))? {
            break 'l18;
        }
        if rt::meets(&rt::b(B::set, &[self::_words(&[v_said.clone()])?], &[])?, &rt::g(n::G_PETS))? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__thread_names_a_pet: rt::Sig = rt::Sig { name: "_thread_names_a_pet", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer to a colour on the person's own body or a blush, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&{ let o21 = v_text.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 5 /*  */).clone() } })?, "replace", &[rt::k(K + 0 /* ’ */).clone(), rt::k(K + 1 /* ' */).clone()], &[])?)?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[self::_words(&[v_clean.clone()])?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_BLUSH), "search", &[v_clean.clone()], &[])?) {
        if (rt::truthy(&rt::method(&v_clean, "startswith", &[rt::k(K + 9 /* why */).clone()], &[])?) && !rt::meets(&v_words, &rt::const_set(rt::k(K + 10), true))?) {
            return Ok(V::None);
        }
        if (rt::meets(&v_words, &rt::g(n::G_SOMEWHERE_ELSE))? || rt::meets(&v_words, &rt::g(n::G_INSIDE))?) {
            return Ok(V::None);
        }
        if rt::truthy(&self::_someone_elses(&[v_words.clone()])?) {
            return Ok(V::None);
        }
        return Ok(self::_pick(&[rt::g(n::G_BLUSH_POOL), v_clean.clone(), v_memory.clone()])?);
    }
    if rt::is_none(&rt::method(&rt::g(n::G_COLOUR), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::meets(&v_words, &rt::g(n::G_BODY_PARTS))? {
        return Ok(V::None);
    }
    if rt::meets(&v_words, &rt::g(n::G_INSIDE))? {
        return Ok(V::None);
    }
    if rt::meets(&v_words, &rt::g(n::G_SOMEWHERE_ELSE))? {
        return Ok(V::None);
    }
    if rt::truthy(&self::_someone_elses(&[v_words.clone()])?) {
        return Ok(V::None);
    }
    if (rt::meets(&v_words, &rt::g(n::G_ALSO_A_SYMPTOM))? || rt::meets(&v_words, &rt::g(n::G_NOT_A_PATCH))? || rt::meets(&v_words, &rt::g(n::G_A_BURN))?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_thread_names_a_pet(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(self::_pick(&[rt::g(n::G_PATCH_POOL), v_clean.clone(), v_memory.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_COLOUR, rt::pattern(rt::k(K + 11 /* \\b(?:red|reddish|pink|pinkish|blotchy|blotches|flushed)\\b */), &V::Int(0))?);
    rt::gset(n::G_BLUSH, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_BODY_PARTS, rt::b(B::frozenset, &[rt::k(K + 13).clone()], &[])?);
    rt::gset(n::G_ALSO_A_SYMPTOM, rt::b(B::frozenset, &[rt::k(K + 14).clone()], &[])?);
    rt::gset(n::G_A_BURN, rt::b(B::frozenset, &[rt::k(K + 15).clone()], &[])?);
    rt::gset(n::G_INSIDE, rt::b(B::frozenset, &[rt::k(K + 16).clone()], &[])?);
    rt::gset(n::G_SOMEWHERE_ELSE, rt::b(B::frozenset, &[rt::k(K + 17).clone()], &[])?);
    rt::gset(n::G_SOMEONE_ELSE, rt::b(B::frozenset, &[rt::k(K + 18).clone()], &[])?);
    rt::gset(n::G_PETS, rt::b(B::frozenset, &[rt::k(K + 19).clone()], &[])?);
    rt::gset(n::G_NOT_A_PATCH, rt::b(B::frozenset, &[rt::k(K + 20).clone()], &[])?);
    rt::gset(n::G_PATCH_POOL, rt::k(K + 21).clone());
    rt::gset(n::G_BLUSH_POOL, rt::k(K + 22).clone());
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 23 /* [a-z']+ */), &V::Int(0))?);
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__last_reply, rt::def(&SIG__last_reply, vec![], self::_last_reply));
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![V::Undef, V::Undef, V::None], self::_pick));
    rt::gset(n::G__someone_elses, rt::def(&SIG__someone_elses, vec![], self::_someone_elses));
    rt::gset(n::G__thread_names_a_pet, rt::def(&SIG__thread_names_a_pet, vec![], self::_thread_names_a_pet));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
