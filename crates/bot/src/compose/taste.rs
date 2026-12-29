//! Generated from `bot/compose/taste.py` by tools/py2rs.py.
//!
//! A stated like or dislike of a thing is an opener, not a fact to file.
//!
//! Every one of these came back as the person's own words handed to them:
//!
//!     i hate mondays        -> "Noted: you hate mondays."
//!     i hate cooking        -> "Noted: you hate cooking."
//!     i love the rain       -> "Noted: you love the rain."
//!     i hate the dark       -> "Noted: you hate the dark."
//!     i dont like christmas -> "Noted: you don't like christmas."
//!
//! The same line said with "cant stand" or "dreading" reached the listening pool instead
//! ("Thanks for telling me - I'm here if you want to dig into any of that"), and "i cant wait for
//! friday" reached the shrug ("Got it. Is there anything you'd like a hand with?").
//!
//! None of those is a reply. A like or a dislike is the easiest thing in the world to answer: a
//! friend takes the side the person took, and asks one thing about the thing. That is the whole
//! reading here. When the line names a thing the reply uses it; when it does not, the reply is
//! short and warm and asks the same question without it.
//!
//! What it refuses, because other readings own those turns:
//!
//!   - a person, or what a person does - "i hate my sister", "i hate the way he talks to me". A
//!     dislike of a person is a relationship, not a taste, and the ones worth answering are the
//!     hard ones;
//!   - the person themselves - "i hate myself", "i hate my life". That is not a taste and it is
//!     not this module's to name;
//!   - a symptom - "i hate feeling like this", "i hate being ill" - which the mood and health
//!     readings answer;
//!   - a question ("why do i hate mondays"), which asks for a reason rather than stating a taste.
//!
//! Two things the reading has to get right, because the frame carries the words:
//!
//!   - the way they have it is not part of the thing. "i like my coffee strong" is a taste in
//!     coffee, and "Your coffee strong - I can see why" is not English. The manner comes off the
//!     thing and back into the reply as its own word ("Strong, then. What is it about your coffee
//!     that you like?"). A possessive is not enough on its own: "my new bike" and "my little
//!     garden" are the thing itself, so only a last word that names a way of being ("strong",
//!     "weak", "runny", "well done") comes off, and never across a linking word;
//!   - a taste said about the bot is a compliment. "i like your hair" is not the person telling
//!     you about their own hair - the reply turns "my" round into "your", so a "your" already in
//!     the line was said about the bot, and asking what they like about their own hair is the
//!     wrong friend. It is answered as the compliment it is.
//!
//! It runs inside the greeting module, so it only ever speaks for lines nothing else wanted
//! (README.md, "Interface"): a module with its own answer still takes the turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 100;
const K: u32 = 8244;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9413;
    pub const G_fallback: u32 = 9414;
    pub const G__A_PERSON: u32 = 9415;
    pub const G__A_SOMEONE: u32 = 9416;
    pub const G__A_PERSON_DESCRIBED: u32 = 9417;
    pub const G__ABOUT_WORK: u32 = 9418;
    pub const G__ABOUT_ME: u32 = 9419;
    pub const G__A_SYMPTOM: u32 = 9420;
    pub const G__A_ASK: u32 = 9421;
    pub const G__A_DEED: u32 = 9422;
    pub const G__A_SECOND_CLAUSE: u32 = 9423;
    pub const G__LEAD_SUBJECT: u32 = 9424;
    pub const G__LEAD: u32 = 9425;
    pub const G__A_STANCE: u32 = 9426;
    pub const G__A_STANCE_NO_SUBJECT: u32 = 9427;
    pub const G__A_DREAD: u32 = 9428;
    pub const G__A_WAIT: u32 = 9429;
    pub const G__TWO_STANCES: u32 = 9430;
    pub const G__DISLIKE_VERBS: u32 = 9431;
    pub const G__LIKE_VERBS: u32 = 9432;
    pub const G_A_DISLIKE: u32 = 9433;
    pub const G_A_LIKE: u32 = 9434;
    pub const G_A_LIKE_OWN: u32 = 9435;
    pub const G_A_LIKE_PET: u32 = 9436;
    pub const G_A_LIKE_DOING: u32 = 9437;
    pub const G_A_DISLIKE_DOING: u32 = 9438;
    pub const G_A_DISLIKE_PET: u32 = 9439;
    pub const G_A_DREAD: u32 = 9440;
    pub const G_A_LIKE_MANNER: u32 = 9441;
    pub const G_A_DISLIKE_MANNER: u32 = 9442;
    pub const G_A_THE_BOT_LIKED: u32 = 9443;
    pub const G_A_THE_BOT_DISLIKED: u32 = 9444;
    pub const G_A_WAIT: u32 = 9445;
    pub const G__BY_KIND: u32 = 9446;
    pub const G__THE_BOTS: u32 = 9447;
    pub const G__MANNER_WORDS: u32 = 9448;
    pub const G__A_MANNER_PHRASE: u32 = 9449;
    pub const G__A_LINKING_WORD: u32 = 9450;
    pub const G__split_manner: u32 = 9451;
    pub const G__a_manner_kind: u32 = 9452;
    pub const G__THEIR_OWN: u32 = 9453;
    pub const G__AN_ANIMAL: u32 = 9454;
    pub const G__AN_INFINITIVE: u32 = 9455;
    pub const G__A_CLAUSE_WORD: u32 = 9456;
    pub const G__NOT_A_DOING: u32 = 9457;
    pub const G__DOUBLING: u32 = 9458;
    pub const G__IRREGULAR_DOING: u32 = 9459;
    pub const G__a_doing: u32 = 9460;
    pub const G__the_doing: u32 = 9461;
    pub const G__is_an_animal: u32 = 9462;
    pub const G__the_stance: u32 = 9463;
    pub const G__clean: u32 = 9464;
    pub const G__A_PRONOUN: u32 = 9465;
    pub const G__NOT_A_THING: u32 = 9466;
    pub const G__TAIL_FILLER: u32 = 9467;
    pub const G__DEMONSTRATIVE: u32 = 9468;
    pub const G__a_pointed_at_thing: u32 = 9469;
    pub const G__the_thing: u32 = 9470;
    pub const G__the_manner: u32 = 9471;
    pub const G_reads_as_a_taste: u32 = 9472;
    pub const G__read: u32 = 9473;
    pub const G__PROPER: u32 = 9474;
    pub const G__as_a_name: u32 = 9475;
    pub const G__in_a_sentence: u32 = 9476;
    pub const G__as_yours: u32 = 9477;
    pub const G__at_the_front: u32 = 9478;
    pub const G_reply_for: u32 = 9479;
}


/// (the thing, the way they have it): "my tea weak" is ("my tea", "weak").
///
/// A manner comes off only when the object opens on the person's possessive, the last word is
/// one that says how a thing is, and nothing between them links the two into a single phrase.
pub fn _split_manner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_head = V::Undef;
    let mut v_last = V::Undef;
    v_words = rt::split(&v_thing)?;
    if (rt::eq(&V::int(rt::len(&v_words)?), &V::Int(2)) && rt::contains(&rt::g(n::G__MANNER_WORDS), &rt::lower(&rt::index(&v_words, &V::Int(-1))?)?)? && !rt::contains(rt::k(K + 0), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
        return Ok(V::tuple(vec![rt::index(&v_words, &V::Int(0))?, rt::lower(&rt::index(&v_words, &V::Int(-1))?)?]));
    }
    if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(3))? || !rt::contains(rt::k(K + 1), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
        return Ok(V::tuple(vec![v_thing.clone(), rt::k(K + 2 /*  */).clone()]));
    }
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?;
    v_phrase = rt::method(&rt::g(n::G__A_MANNER_PHRASE), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_phrase) {
        v_head = rt::strip(&rt::slice(&v_said, &V::None, &rt::method(&rt::lower(&v_said)?, "index", &[rt::method(&v_phrase, "group", &[V::Int(0)], &[])?], &[])?, &V::None)?)?;
        if (rt::truthy(&v_head) && !{ let mut r1 = false;
        'g1: for x2 in rt::iter(&rt::split(&v_head)?)? {
        let v_word = x2;
        if rt::contains(&rt::g(n::G__A_LINKING_WORD), &rt::lower(&v_word)?)? { r1 = true; break 'g1; }
        }
r1 }) {
            return Ok(V::tuple(vec![rt::add(&rt::add(&rt::index(&v_words, &V::Int(0))?, rt::k(K + 3 /*   */))?, &v_head)?, rt::lower(&rt::method(&v_phrase, "group", &[V::Int(0)], &[])?)?]));
        }
        return Ok(V::tuple(vec![v_thing.clone(), rt::k(K + 2 /*  */).clone()]));
    }
    v_last = rt::method(&rt::lower(&rt::index(&v_words, &V::Int(-1))?)?, "strip", &[rt::k(K + 4 /* .,!;: */).clone()], &[])?;
    if !rt::contains(&rt::g(n::G__MANNER_WORDS), &v_last)? {
        return Ok(V::tuple(vec![v_thing.clone(), rt::k(K + 2 /*  */).clone()]));
    }
    if { let mut r3 = false;
    'g3: for x4 in rt::iter(&rt::slice(&v_words, &V::Int(1), &V::Int(-1), &V::None)?)? {
    let v_word = x4;
    if rt::contains(&rt::g(n::G__A_LINKING_WORD), &rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 4 /* .,!;: */).clone()], &[])?)? { r3 = true; break 'g3; }
    }
r3 } {
        return Ok(V::tuple(vec![v_thing.clone(), rt::k(K + 2 /*  */).clone()]));
    }
    return Ok(V::tuple(vec![rt::method(rt::k(K + 3 /*   */), "join", &[rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?], &[])?, v_last.clone()]));
}
static SIG__split_manner: rt::Sig = rt::Sig { name: "_split_manner", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The pool for a thing and a manner said together; the kind's own pool otherwise.
pub fn _a_manner_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    return Ok(rt::method(&{ let mut d5 = rt::Dict::default();
rt::dict_put(&mut d5, rt::k(K + 5 /* like */).clone(), rt::k(K + 6 /* like_manner */).clone())?;
rt::dict_put(&mut d5, rt::k(K + 7 /* like_own */).clone(), rt::k(K + 6 /* like_manner */).clone())?;
rt::dict_put(&mut d5, rt::k(K + 8 /* dislike */).clone(), rt::k(K + 9 /* dislike_manner */).clone())?;
V::dict(d5) }, "get", &[v_kind.clone(), v_kind.clone()], &[])?);
}
static SIG__a_manner_kind: rt::Sig = rt::Sig { name: "_a_manner_kind", params: &["kind"], positional: 1, vararg: false, kwarg: false };

/// The doing said as a name: "cook" is "cooking", "swim" is "swimming".
pub fn _a_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_verb = a[0].clone();
    v_verb = rt::lower(&v_verb)?;
    if rt::contains(&rt::g(n::G__IRREGULAR_DOING), &v_verb)? {
        return Ok(rt::index(&rt::g(n::G__IRREGULAR_DOING), &v_verb)?);
    }
    if rt::truthy(&rt::method(&v_verb, "endswith", &[rt::k(K + 10 /* ie */).clone()], &[])?) {
        return Ok(rt::add(&rt::slice(&v_verb, &V::None, &V::Int(-2), &V::None)?, rt::k(K + 11 /* ying */))?);
    }
    if (rt::truthy(&rt::method(&v_verb, "endswith", &[rt::k(K + 12 /* e */).clone()], &[])?) && !rt::truthy(&rt::method(&v_verb, "endswith", &[rt::k(K + 13).clone()], &[])?)) {
        return Ok(rt::add(&rt::slice(&v_verb, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 14 /* ing */))?);
    }
    if rt::contains(&rt::g(n::G__DOUBLING), &v_verb)? {
        return Ok(rt::add(&rt::add(&v_verb, &rt::index(&v_verb, &V::Int(-1))?)?, rt::k(K + 14 /* ing */))?);
    }
    return Ok(rt::add(&v_verb, rt::k(K + 14 /* ing */))?);
}
static SIG__a_doing: rt::Sig = rt::Sig { name: "_a_doing", params: &["verb"], positional: 1, vararg: false, kwarg: false };

/// The doing a stance about "to <verb>" is about, capitalised, or "" when it is not one.
pub fn _the_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_doing = V::Undef;
    v_match = rt::method(&rt::g(n::G__AN_INFINITIVE), "match", &[{ let o6 = v_thing.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 2 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_verb = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 15 /* verb */).clone()], &[])?)?;
    v_rest = rt::strip(&{ let o7 = rt::method(&v_match, "group", &[rt::k(K + 16 /* rest */).clone()], &[])?; if rt::truthy(&o7) { o7 } else { rt::k(K + 2 /*  */).clone() } })?;
    if (rt::contains(&rt::g(n::G__NOT_A_DOING), &v_verb)? || !rt::truthy(&v_verb)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::truthy(&v_rest) && (rt::gt(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(2))? || { let mut r8 = false;
    'g8: for x9 in rt::iter(&rt::split(&v_rest)?)? {
    let v_w = x9;
    if rt::contains(&rt::g(n::G__A_CLAUSE_WORD), &v_w)? { r8 = true; break 'g8; }
    }
r8 })) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_doing = self::_a_doing(&[v_verb.clone()])?;
    return Ok(rt::method(&rt::add(&v_doing, &if rt::truthy(&v_rest) { rt::add(rt::k(K + 3 /*   */), &v_rest)? } else { rt::k(K + 2 /*  */).clone() })?, "capitalize", &[], &[])?);
}
static SIG__the_doing: rt::Sig = rt::Sig { name: "_the_doing", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// True when the thing of theirs is the animal they live with.
pub fn _is_an_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_last = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G__THEIR_OWN), "match", &[{ let o10 = v_thing.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 2 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&rt::split(&rt::lower(&v_thing)?)?)? {
    let v_w = x12;
    if !!rt::contains(rt::k(K + 1), &v_w)? { continue; }
    l11.push(v_w.clone());
    }
l11 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_words, &V::Int(-1))?;
    if rt::contains(&rt::g(n::G__AN_ANIMAL), &v_last)? {
        return Ok(V::Bool(true));
    }
    return Ok({ let o13 = rt::method(&v_last, "endswith", &[rt::k(K + 17 /* s */).clone()], &[])?; if !rt::truthy(&o13) { o13 } else { V::Bool(rt::contains(&rt::g(n::G__AN_ANIMAL), &rt::slice(&v_last, &V::None, &V::Int(-1), &V::None)?)?) } });
}
static SIG__is_an_animal: rt::Sig = rt::Sig { name: "_is_an_animal", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// (kind, thing) for the words after the verb: a doing, an animal of theirs, or the thing.
///
/// None when the words after the verb are a clause and not a thing at all ("to think im
/// organised", "to know the price first"): those lines have an answer already, and a frame
/// around half a clause is worse than the answer it replaces.
pub fn _the_stance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_liked = a[1].clone();
    let mut v_doing = V::Undef;
    v_doing = self::_the_doing(&[v_thing.clone()])?;
    if rt::truthy(&v_doing) {
        return Ok(V::tuple(vec![if rt::truthy(&v_liked) { rt::k(K + 18 /* like_doing */).clone() } else { rt::k(K + 19 /* dislike_doing */).clone() }, v_doing.clone()]));
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 20 /* ^to\\s+[a-z] */).clone(), { let o14 = v_thing.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 2 /*  */).clone() } }, V::Int(2)], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_is_an_animal(&[v_thing.clone()])?) {
        return Ok(V::tuple(vec![if rt::truthy(&v_liked) { rt::k(K + 21 /* like_pet */).clone() } else { rt::k(K + 22 /* dislike_pet */).clone() }, v_thing.clone()]));
    }
    if (rt::truthy(&v_liked) && rt::truthy(&rt::method(&rt::g(n::G__THEIR_OWN), "match", &[v_thing.clone()], &[])?)) {
        return Ok(V::tuple(vec![rt::k(K + 7 /* like_own */).clone(), v_thing.clone()]));
    }
    return Ok(V::tuple(vec![if rt::truthy(&v_liked) { rt::k(K + 5 /* like */).clone() } else { rt::k(K + 8 /* dislike */).clone() }, v_thing.clone()]));
}
static SIG__the_stance: rt::Sig = rt::Sig { name: "_the_stance", params: &["thing", "liked"], positional: 2, vararg: false, kwarg: false };

/// The line as words: lowercased, filler in front taken off, no trailing punctuation.
pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o15 = v_text.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 23 /* ^(?:hi|hey|hello|yo|so|well|oh|god|honestly|anyway)[,!\\s]+ */).clone(), rt::k(K + 2 /*  */).clone(), v_said.clone()], &[])?;
    return Ok(rt::method(&v_said, "strip", &[rt::k(K + 24 /*  .!, */).clone()], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for a pointing word that has the thing it points at after it.
pub fn _a_pointed_at_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::lower(&{ let o16 = v_thing.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 2 /*  */).clone() } })?)?;
    return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G__DEMONSTRATIVE), &rt::index(&v_words, &V::Int(0))?)? && !rt::contains(rt::k(K + 25), &rt::index(&v_words, &V::Int(1))?)?)));
}
static SIG__a_pointed_at_thing: rt::Sig = rt::Sig { name: "_a_pointed_at_thing", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The words after the verb as they were said, or "" when they cannot carry a reply.
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_raw = a[0].clone();
    let mut v_thing = V::Undef;
    v_thing = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o17 = v_raw.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 26 /*  .!,;: */).clone()], &[])?;
    v_thing = rt::method(&rt::method(&rt::g(n::G__TAIL_FILLER), "sub", &[rt::k(K + 2 /*  */).clone(), v_thing.clone()], &[])?, "strip", &[rt::k(K + 26 /*  .!,;: */).clone()], &[])?;
    if (!rt::truthy(&v_thing) || rt::gt(&V::int(rt::len(&rt::split(&v_thing)?)?), &V::Int(5))?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::contains(&rt::g(n::G__A_PRONOUN), &rt::index(&rt::split(&rt::lower(&v_thing)?)?, &V::Int(0))?)? && !rt::truthy(&self::_a_pointed_at_thing(&[v_thing.clone()])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_DEED), "match", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_SECOND_CLAUSE), "search", &[v_thing.clone()], &[])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_A_THING), "match", &[v_thing.clone()], &[])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::index(&self::_split_manner(&[v_thing.clone()])?, &V::Int(0))?);
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["raw"], positional: 1, vararg: false, kwarg: false };

/// The way they have it, when the object names a thing and a manner: "my tea weak" -> "weak".
pub fn _the_manner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_raw = a[0].clone();
    let mut v_thing = V::Undef;
    v_thing = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o18 = v_raw.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 26 /*  .!,;: */).clone()], &[])?;
    v_thing = rt::method(&rt::method(&rt::g(n::G__TAIL_FILLER), "sub", &[rt::k(K + 2 /*  */).clone(), v_thing.clone()], &[])?, "strip", &[rt::k(K + 26 /*  .!,;: */).clone()], &[])?;
    if (!rt::truthy(&v_thing) || rt::gt(&V::int(rt::len(&rt::split(&v_thing)?)?), &V::Int(5))?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::index(&self::_split_manner(&[v_thing.clone()])?, &V::Int(1))?);
}
static SIG__the_manner: rt::Sig = rt::Sig { name: "_the_manner", params: &["raw"], positional: 1, vararg: false, kwarg: false };

/// (kind, thing) for a line that only states a like or a dislike, else None.
///
/// `kind` is one of "dislike", "like", "dread", "wait"; `thing` is the words after the verb, or
/// "" when the line reads as a taste but names nothing a reply can carry. `_read` is the same
/// reading with the manner kept, which is what `reply_for` needs.
pub fn reads_as_a_taste(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_read = V::Undef;
    v_read = self::_read(&[v_text.clone()])?;
    return Ok(if rt::truthy(&v_read) { V::tuple(vec![rt::index(&v_read, &V::Int(0))?, rt::index(&v_read, &V::Int(1))?]) } else { V::None });
}
static SIG_reads_as_a_taste: rt::Sig = rt::Sig { name: "reads_as_a_taste", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// (kind, thing, manner) for a line that only states a like or a dislike, else None.
pub fn _read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_match = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_manner = V::Undef;
    let mut v_read = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_thing = V::Undef;
    v_said = self::_clean(&[v_text.clone()])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 27 /* ? */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::fallback_chain::_loves_someone(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_PERSON), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_SOMEONE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ABOUT_ME), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_PERSON_DESCRIBED), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_SYMPTOM), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ABOUT_WORK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__TWO_STANCES), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l20: for x19 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G__A_STANCE), V::None]), V::tuple(vec![rt::g(n::G__A_STANCE_NO_SUBJECT), V::None]), V::tuple(vec![rt::g(n::G__A_DREAD), rt::k(K + 28 /* dread */).clone()]), V::tuple(vec![rt::g(n::G__A_WAIT), rt::k(K + 29 /* wait */).clone()])]))? {
        let w21 = x19;
        let u21 = rt::unpack(&w21, 2)?;
        v_pattern = u21[0].clone();
        v_kind = u21[1].clone();
        v_match = rt::method(&v_pattern, "match", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l20;
        }
        if !rt::truthy(&self::_the_thing(&[rt::method(&v_match, "group", &[rt::k(K + 30 /* thing */).clone()], &[])?])?) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G__A_ASK), "search", &[rt::method(&v_match, "group", &[rt::k(K + 30 /* thing */).clone()], &[])?], &[])?) {
            return Ok(V::None);
        }
        v_raw = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[rt::k(K + 30 /* thing */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 26 /*  .!,;: */).clone()], &[])?;
        if rt::truthy(&rt::method(&rt::g(n::G__THE_BOTS), "match", &[v_raw.clone()], &[])?) {
            if rt::truthy(&v_kind) {
                return Ok(V::tuple(vec![if rt::eq_str(&v_kind, "wait") { rt::k(K + 31 /* the_bot_liked */).clone() } else { rt::k(K + 32 /* the_bot_disliked */).clone() }, rt::k(K + 2 /*  */).clone(), rt::k(K + 2 /*  */).clone()]));
            }
            v_verb = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 15 /* verb */).clone()], &[])?)?)?], &[])?;
            return Ok(V::tuple(vec![if rt::contains(&rt::g(n::G__LIKE_VERBS), &v_verb)? { rt::k(K + 31 /* the_bot_liked */).clone() } else { rt::k(K + 32 /* the_bot_disliked */).clone() }, rt::k(K + 2 /*  */).clone(), rt::k(K + 2 /*  */).clone()]));
        }
        v_manner = self::_the_manner(&[v_raw.clone()])?;
        if rt::truthy(&v_kind) {
            return Ok(V::tuple(vec![v_kind.clone(), self::_the_thing(&[v_raw.clone()])?, rt::k(K + 2 /*  */).clone()]));
        }
        if rt::is(&v_pattern, &rt::g(n::G__A_STANCE_NO_SUBJECT)) {
            v_read = self::_the_stance(&[self::_the_thing(&[v_raw.clone()])?, V::Bool(false)])?;
            if !rt::truthy(&v_read) {
                return Ok(V::None);
            }
            return Ok(V::tuple(vec![if rt::truthy(&v_manner) { self::_a_manner_kind(&[rt::index(&v_read, &V::Int(0))?])? } else { rt::index(&v_read, &V::Int(0))? }, rt::index(&v_read, &V::Int(1))?, v_manner.clone()]));
        }
        v_verb = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 15 /* verb */).clone()], &[])?)?)?], &[])?;
        v_subject = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 33 /* subj */).clone()], &[])?)?)?], &[])?;
        if (rt::contains(rt::k(K + 34), &v_subject)? && rt::contains(rt::k(K + 35), &v_verb)?) {
            return Ok(V::None);
        }
        v_thing = self::_the_thing(&[v_raw.clone()])?;
        if rt::contains(&rt::g(n::G__DISLIKE_VERBS), &v_verb)? {
            v_read = self::_the_stance(&[v_thing.clone(), V::Bool(false)])?;
        } else {
            if rt::contains(&rt::g(n::G__LIKE_VERBS), &v_verb)? {
                if (rt::eq_str(&v_verb, "prefer") && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 37 /* \\bto\\b */).clone(), v_thing.clone()], &[])?)) {
                    return Ok(V::None);
                }
                v_read = self::_the_stance(&[v_thing.clone(), V::Bool(true)])?;
            } else {
                return Ok(V::None);
            }
        }
        if !rt::truthy(&v_read) {
            return Ok(V::None);
        }
        return Ok(V::tuple(vec![if rt::truthy(&v_manner) { self::_a_manner_kind(&[rt::index(&v_read, &V::Int(0))?])? } else { rt::index(&v_read, &V::Int(0))? }, rt::index(&v_read, &V::Int(1))?, v_manner.clone()]));
    }
    return Ok(V::None);
}
static SIG__read: rt::Sig = rt::Sig { name: "_read", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The first word of the thing with its capital back, when it is a name rather than a word.
pub fn _as_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_head = V::Undef;
    v_words = rt::method(&v_thing, "split", &[rt::k(K + 3 /*   */).clone(), V::Int(1)], &[])?;
    v_head = rt::method(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, "strip", &[rt::k(K + 38 /* ,. */).clone()], &[])?;
    if !rt::contains(&rt::g(n::G__PROPER), &v_head)? {
        return Ok(v_thing.clone());
    }
    return Ok(rt::add(&rt::add(&rt::method(&rt::index(&rt::index(&v_words, &V::Int(0))?, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&rt::index(&v_words, &V::Int(0))?, &V::Int(1), &V::None, &V::None)?)?, &if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? { rt::add(rt::k(K + 3 /*   */), &rt::index(&v_words, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() })?);
}
static SIG__as_a_name: rt::Sig = rt::Sig { name: "_as_a_name", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The person's own words for the thing, lowercased mid-line: "the rain", not "The rain".
pub fn _in_a_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    if (!rt::truthy(&v_thing) || (rt::eq(&self::_as_a_name(&[v_thing.clone()])?, &v_thing) && rt::contains(&rt::g(n::G__PROPER), &rt::method(&rt::lower(&rt::index(&rt::method(&v_thing, "split", &[rt::k(K + 3 /*   */).clone()], &[])?, &V::Int(0))?)?, "strip", &[rt::k(K + 38 /* ,. */).clone()], &[])?)?)) {
        return Ok(v_thing.clone());
    }
    return Ok(rt::add(&rt::lower(&rt::index(&v_thing, &V::Int(0))?)?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__in_a_sentence: rt::Sig = rt::Sig { name: "_in_a_sentence", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The person's own thing as the bot would name it: "my flat" is "your flat" to a friend.
pub fn _as_yours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    return Ok(rt::b(B::re_sub, &[rt::k(K + 39 /* ^(my|our)\\b */).clone(), rt::k(K + 40 /* your */).clone(), v_thing.clone()], &[("flags", V::Int(2))])?);
}
static SIG__as_yours: rt::Sig = rt::Sig { name: "_as_yours", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The person's own words for the thing, with a capital, for a line that opens on it.
pub fn _at_the_front(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    return Ok(if rt::truthy(&v_thing) { rt::add(&rt::method(&rt::index(&v_thing, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)? } else { rt::k(K + 2 /*  */).clone() });
}
static SIG__at_the_front: rt::Sig = rt::Sig { name: "_at_the_front", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The reply for a stated like or dislike, or None when the line is not one.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_manner = V::Undef;
    let mut v_options = V::Undef;
    v_read = self::_read(&[v_text.clone()])?;
    if !rt::truthy(&v_read) {
        return Ok(V::None);
    }
    let w22 = v_read.clone();
    let u22 = rt::unpack(&w22, 3)?;
    v_kind = u22[0].clone();
    v_thing = u22[1].clone();
    v_manner = u22[2].clone();
    v_thing = self::_as_a_name(&[self::_as_yours(&[v_thing.clone()])?])?;
    v_options = V::list({ let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&rt::index(&rt::g(n::G__BY_KIND), &v_kind)?)? {
    let v_line = x24;
    l23.push(rt::method(&v_line, "format", &[], &[("thing", if rt::truthy(&rt::method(&v_line, "startswith", &[rt::k(K + 41 /* {thing} */).clone()], &[])?) { self::_at_the_front(&[v_thing.clone()])? } else { self::_in_a_sentence(&[v_thing.clone()])? }), ("manner", if rt::truthy(&rt::method(&v_line, "startswith", &[rt::k(K + 42 /* {manner} */).clone()], &[])?) { self::_at_the_front(&[v_manner.clone()])? } else { v_manner.clone() })])?);
    }
l23 });
    return Ok(crate::compose::fallback_chain::_choose(&[v_options.clone(), { let o26 = v_memory.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, self::_clean(&[v_text.clone()])?, self::_clean(&[v_text.clone()])?])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G__A_PERSON, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G__A_SOMEONE, rt::pattern(rt::k(K + 44 /* \\b(?:her|him|them|his|hers|theirs)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_PERSON_DESCRIBED, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G__ABOUT_WORK, rt::pattern(rt::k(K + 46 /* \\bmy\\s+(?:job|work|shift|shifts|career|line\\s+of\\s+work)\\b */), &V::Int(2))?);
    rt::gset(n::G__ABOUT_ME, rt::pattern(rt::k(K + 47), &V::Int(2))?);
    rt::gset(n::G__A_SYMPTOM, rt::pattern(rt::k(K + 48), &V::Int(2))?);
    rt::gset(n::G__A_ASK, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G__A_DEED, rt::pattern(rt::k(K + 50 /* ^(?:when|that|it\\s+when|the\\s+way|how)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_SECOND_CLAUSE, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G__LEAD_SUBJECT, rt::k(K + 52).clone());
    rt::gset(n::G__LEAD, rt::k(K + 53).clone());
    rt::gset(n::G__A_STANCE, rt::pattern(&rt::add(&rt::add(rt::k(K + 54 /* ^ */), &rt::g_checked(n::G__LEAD_SUBJECT, "_LEAD_SUBJECT")?)?, rt::k(K + 55))?, &V::Int(2))?);
    rt::gset(n::G__A_STANCE_NO_SUBJECT, rt::pattern(rt::k(K + 56), &V::Int(2))?);
    rt::gset(n::G__A_DREAD, rt::pattern(&rt::add(&rt::add(rt::k(K + 54 /* ^ */), &rt::g_checked(n::G__LEAD, "_LEAD")?)?, rt::k(K + 57 /* (?:am\\s+)?(?:dreading|dread)\\s+(?P<thing>.+)$ */))?, &V::Int(2))?);
    rt::gset(n::G__A_WAIT, rt::pattern(&rt::add(&rt::add(rt::k(K + 54 /* ^ */), &rt::g_checked(n::G__LEAD, "_LEAD")?)?, rt::k(K + 58))?, &V::Int(2))?);
    rt::gset(n::G__TWO_STANCES, rt::pattern(rt::k(K + 59), &V::Int(2))?);
    rt::gset(n::G__DISLIKE_VERBS, rt::b(B::frozenset, &[rt::k(K + 60).clone()], &[])?);
    rt::gset(n::G__LIKE_VERBS, rt::b(B::frozenset, &[rt::k(K + 61).clone()], &[])?);
    rt::gset(n::G_A_DISLIKE, rt::k(K + 62).clone());
    rt::gset(n::G_A_LIKE, rt::k(K + 63).clone());
    rt::gset(n::G_A_LIKE_OWN, rt::k(K + 64).clone());
    rt::gset(n::G_A_LIKE_PET, rt::k(K + 65).clone());
    rt::gset(n::G_A_LIKE_DOING, rt::k(K + 66).clone());
    rt::gset(n::G_A_DISLIKE_DOING, rt::k(K + 67).clone());
    rt::gset(n::G_A_DISLIKE_PET, rt::k(K + 68).clone());
    rt::gset(n::G_A_DREAD, rt::k(K + 69).clone());
    rt::gset(n::G_A_LIKE_MANNER, rt::k(K + 70).clone());
    rt::gset(n::G_A_DISLIKE_MANNER, rt::k(K + 71).clone());
    rt::gset(n::G_A_THE_BOT_LIKED, rt::k(K + 72).clone());
    rt::gset(n::G_A_THE_BOT_DISLIKED, rt::k(K + 73).clone());
    rt::gset(n::G_A_WAIT, rt::k(K + 74).clone());
    rt::gset(n::G__BY_KIND, { let mut d27 = rt::Dict::default();
rt::dict_put(&mut d27, rt::k(K + 8 /* dislike */).clone(), rt::g_checked(n::G_A_DISLIKE, "A_DISLIKE")?)?;
rt::dict_put(&mut d27, rt::k(K + 5 /* like */).clone(), rt::g_checked(n::G_A_LIKE, "A_LIKE")?)?;
rt::dict_put(&mut d27, rt::k(K + 7 /* like_own */).clone(), rt::g_checked(n::G_A_LIKE_OWN, "A_LIKE_OWN")?)?;
rt::dict_put(&mut d27, rt::k(K + 21 /* like_pet */).clone(), rt::g_checked(n::G_A_LIKE_PET, "A_LIKE_PET")?)?;
rt::dict_put(&mut d27, rt::k(K + 22 /* dislike_pet */).clone(), rt::g_checked(n::G_A_DISLIKE_PET, "A_DISLIKE_PET")?)?;
rt::dict_put(&mut d27, rt::k(K + 18 /* like_doing */).clone(), rt::g_checked(n::G_A_LIKE_DOING, "A_LIKE_DOING")?)?;
rt::dict_put(&mut d27, rt::k(K + 19 /* dislike_doing */).clone(), rt::g_checked(n::G_A_DISLIKE_DOING, "A_DISLIKE_DOING")?)?;
rt::dict_put(&mut d27, rt::k(K + 6 /* like_manner */).clone(), rt::g_checked(n::G_A_LIKE_MANNER, "A_LIKE_MANNER")?)?;
rt::dict_put(&mut d27, rt::k(K + 9 /* dislike_manner */).clone(), rt::g_checked(n::G_A_DISLIKE_MANNER, "A_DISLIKE_MANNER")?)?;
rt::dict_put(&mut d27, rt::k(K + 31 /* the_bot_liked */).clone(), rt::g_checked(n::G_A_THE_BOT_LIKED, "A_THE_BOT_LIKED")?)?;
rt::dict_put(&mut d27, rt::k(K + 32 /* the_bot_disliked */).clone(), rt::g_checked(n::G_A_THE_BOT_DISLIKED, "A_THE_BOT_DISLIKED")?)?;
rt::dict_put(&mut d27, rt::k(K + 28 /* dread */).clone(), rt::g_checked(n::G_A_DREAD, "A_DREAD")?)?;
rt::dict_put(&mut d27, rt::k(K + 29 /* wait */).clone(), rt::g_checked(n::G_A_WAIT, "A_WAIT")?)?;
V::dict(d27) });
    rt::gset(n::G__THE_BOTS, rt::pattern(rt::k(K + 75 /* ^(?:your|you|ur|yours|yourself)\\b */), &V::Int(2))?);
    rt::gset(n::G__MANNER_WORDS, rt::b(B::frozenset, &[rt::k(K + 76).clone()], &[])?);
    rt::gset(n::G__A_MANNER_PHRASE, rt::pattern(rt::k(K + 77 /* \\b(?:well done|well-done|medium rare|over easy)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_LINKING_WORD, rt::b(B::frozenset, &[rt::k(K + 78).clone()], &[])?);
    rt::gset(n::G__split_manner, rt::def(&SIG__split_manner, vec![], self::_split_manner));
    rt::gset(n::G__a_manner_kind, rt::def(&SIG__a_manner_kind, vec![], self::_a_manner_kind));
    rt::gset(n::G__THEIR_OWN, rt::pattern(rt::k(K + 79 /* ^(?:my|our)\\b */), &V::Int(2))?);
    rt::gset(n::G__AN_ANIMAL, rt::b(B::frozenset, &[rt::k(K + 80).clone()], &[])?);
    rt::gset(n::G__AN_INFINITIVE, rt::pattern(rt::k(K + 81 /* ^to\\s+(?P<verb>[a-z']+)(?:\\s+(?P<rest>[a-z' ]+))?$ */), &V::Int(2))?);
    rt::gset(n::G__A_CLAUSE_WORD, rt::b(B::frozenset, &[rt::k(K + 82).clone()], &[])?);
    rt::gset(n::G__NOT_A_DOING, rt::b(B::frozenset, &[rt::k(K + 83).clone()], &[])?);
    rt::gset(n::G__DOUBLING, rt::b(B::frozenset, &[rt::k(K + 84).clone()], &[])?);
    rt::gset(n::G__IRREGULAR_DOING, rt::k(K + 85).clone());
    rt::gset(n::G__a_doing, rt::def(&SIG__a_doing, vec![], self::_a_doing));
    rt::gset(n::G__the_doing, rt::def(&SIG__the_doing, vec![], self::_the_doing));
    rt::gset(n::G__is_an_animal, rt::def(&SIG__is_an_animal, vec![], self::_is_an_animal));
    rt::gset(n::G__the_stance, rt::def(&SIG__the_stance, vec![], self::_the_stance));
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G__A_PRONOUN, rt::b(B::frozenset, &[rt::k(K + 86).clone()], &[])?);
    rt::gset(n::G__NOT_A_THING, rt::pattern(rt::k(K + 87), &V::Int(2))?);
    rt::gset(n::G__TAIL_FILLER, rt::pattern(rt::k(K + 88), &V::Int(2))?);
    rt::gset(n::G__DEMONSTRATIVE, rt::b(B::frozenset, &[rt::k(K + 89).clone()], &[])?);
    rt::gset(n::G__a_pointed_at_thing, rt::def(&SIG__a_pointed_at_thing, vec![], self::_a_pointed_at_thing));
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G__the_manner, rt::def(&SIG__the_manner, vec![], self::_the_manner));
    rt::gset(n::G_reads_as_a_taste, rt::def(&SIG_reads_as_a_taste, vec![], self::reads_as_a_taste));
    rt::gset(n::G__read, rt::def(&SIG__read, vec![], self::_read));
    rt::gset(n::G__PROPER, rt::b(B::frozenset, &[rt::k(K + 90).clone()], &[])?);
    rt::gset(n::G__as_a_name, rt::def(&SIG__as_a_name, vec![], self::_as_a_name));
    rt::gset(n::G__in_a_sentence, rt::def(&SIG__in_a_sentence, vec![], self::_in_a_sentence));
    rt::gset(n::G__as_yours, rt::def(&SIG__as_yours, vec![], self::_as_yours));
    rt::gset(n::G__at_the_front, rt::def(&SIG__at_the_front, vec![], self::_at_the_front));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
