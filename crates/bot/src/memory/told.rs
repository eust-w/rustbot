//! Generated from `bot/memory/told.py` by tools/py2rs.py.
//!
//! Whether they already told the bot about a thing, answered from the chat.
//!
//! "have I told you about my sister?" is a question about the conversation, not about the world,
//! and the store is the only part of the bot that can answer it. The shape was reaching the search
//! hedge ("That's beyond what I know well, sorry"), which is wrong twice over: the thing is in the
//! chat, and the person is asking the bot to remember rather than to look anything up.
//!
//! What the store holds is said back in the order that reads best:
//!
//! 1. the fact against the person it is about - "my sister lives in Cork" is their sister's line,
//!    and the store keeps what it knows of her;
//! 2. a pet by its kind - "have I told you about the cat?" is the cat called Milo;
//! 3. the line itself, quoted, when no fact was kept: their own words still answer the question,
//!    and "you haven't told me about your sister yet" to someone who just did is the worst answer
//!    available;
//! 4. the fact of the kind they asked about ("the trip", "my job") when the ask names a kind
//!    rather than a thing, because the plan's words never appear in the ask.
//!
//! Anything else is left alone (`None`), including an ask about a thing the store has never heard
//! of: that is the honest "nothing yet", which is a memory answer too, so it is said here rather
//! than pushed onto a module that knows nothing about the person.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 390;
const K: u32 = 64362;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 30811;
    pub const G_pick: u32 = 30812;
    pub const G_breed_words: u32 = 30813;
    pub const G_history: u32 = 30814;
    pub const G_others: u32 = 30815;
    pub const G_user: u32 = 30816;
    pub const G_say_it_back: u32 = 30817;
    pub const G_extract: u32 = 30818;
    pub const G_recall: u32 = 30819;
    pub const G_TOLD_ABOUT: u32 = 30820;
    pub const G_KNOW_ABOUT: u32 = 30821;
    pub const G_A_STATEMENT: u32 = 30822;
    pub const G_NOTHING_NAMED: u32 = 30823;
    pub const G_POINTING: u32 = 30824;
    pub const G_IN_QUESTION: u32 = 30825;
    pub const G_A_KIND: u32 = 30826;
    pub const G_RELATION_WORDS: u32 = 30827;
    pub const G_CHECK_OF_SOMEONE: u32 = 30828;
    pub const G_CORRECTION_WORDS: u32 = 30829;
    pub const G_CORRECTING: u32 = 30830;
    pub const G_SAID_OF_SOMEONE: u32 = 30831;
    pub const G_SAID_OF_PRONOUN: u32 = 30832;
    pub const G_BARE_DENIAL: u32 = 30833;
    pub const G_BARE_DENIAL_PRONOUN: u32 = 30834;
    pub const G_A_NUMBER: u32 = 30835;
    pub const G_A_NAME: u32 = 30836;
    pub const G_WITH_AN_ARTICLE: u32 = 30837;
    pub const G__the_shape: u32 = 30838;
    pub const G__the_verb: u32 = 30839;
    pub const G__the_same_thing: u32 = 30840;
    pub const G_CLAIM_FILLER: u32 = 30841;
    pub const G_CHECKED_ELSEWHERE: u32 = 30842;
    pub const G_ANIMAL: u32 = 30843;
    pub const G_WHERE_I_LIVE: u32 = 30844;
    pub const G_NOT_MINE: u32 = 30845;
    pub const G_ALREADY: u32 = 30846;
    pub const G_ASKS: u32 = 30847;
    pub const G_REMEMBERED: u32 = 30848;
    pub const G_CALLBACK_MISSED: u32 = 30849;
    pub const G_A_DENIAL: u32 = 30850;
    pub const G_CLAIMED_ABOUT: u32 = 30851;
    pub const G_A_CLAIM_WITHOUT_YOU: u32 = 30852;
    pub const G_A_TIME_AGO: u32 = 30853;
    pub const G_A_TRAILING_TIME: u32 = 30854;
    pub const G_REMEMBER_TELLING: u32 = 30855;
    pub const G_A_CLAUSE: u32 = 30856;
    pub const G__THE_STOP: u32 = 30857;
    pub const G_A_BOUNDARY: u32 = 30858;
    pub const G_A_CLAIM_BEFORE: u32 = 30859;
    pub const G_LEFT_THERE: u32 = 30860;
    pub const G_A_LEADING_TIME: u32 = 30861;
    pub const G_A_TIME_ONLY: u32 = 30862;
    pub const G_A_BARE_CLAIM: u32 = 30863;
    pub const G__tells_nothing: u32 = 30864;
    pub const G__handed_back: u32 = 30865;
    pub const G_is_a_boundary: u32 = 30866;
    pub const G_at_a_boundary: u32 = 30867;
    pub const G__a_boundary_in_a_claim: u32 = 30868;
    pub const G_SOMETHING_ABOUT: u32 = 30869;
    pub const G__the_ask: u32 = 30870;
    pub const G_ABOUT_THE_CHAT: u32 = 30871;
    pub const G_answer: u32 = 30872;
    pub const G_a_denial: u32 = 30873;
    pub const G_SAID_AS_IT_IS: u32 = 30874;
    pub const G_LOWERABLE: u32 = 30875;
    pub const G__lower_first: u32 = 30876;
    pub const G_A_QUOTE: u32 = 30877;
    pub const G__with_the_yes: u32 = 30878;
    pub const G__the_remembered: u32 = 30879;
    pub const G_A_CALLBACK: u32 = 30880;
    pub const G_a_callback_the_chat_has: u32 = 30881;
    pub const G__a_claim_about_the_chat: u32 = 30882;
    pub const G__an_earlier_line: u32 = 30883;
    pub const G_callback: u32 = 30884;
    pub const G__the_answer: u32 = 30885;
    pub const G_A_DATE_PROPERTY: u32 = 30886;
    pub const G_A_PLACE_PROPERTY: u32 = 30887;
    pub const G__the_property_of_the_thing: u32 = 30888;
    pub const G__a_clause_is_named: u32 = 30889;
    pub const G__the_thing_the_chat_is_on: u32 = 30890;
    pub const G__no_note: u32 = 30891;
    pub const G_A_CLAUSE_OPENING: u32 = 30892;
    pub const G__the_thing_is_a_clause: u32 = 30893;
    pub const G_REPORTED: u32 = 30894;
    pub const G_TELLING_ALREADY: u32 = 30895;
    pub const G__quote: u32 = 30896;
    pub const G__the_words_of_the_kind: u32 = 30897;
    pub const G_MINE: u32 = 30898;
    pub const G_YOURS: u32 = 30899;
    pub const G_A_VERB_IN_A_CLAUSE: u32 = 30900;
    pub const G__yours: u32 = 30901;
    pub const G__the_person_a_pronoun_points_at: u32 = 30902;
    pub const G__words_of: u32 = 30903;
    pub const G_check: u32 = 30904;
    pub const G_A_CLAUSE_OF_MINE: u32 = 30905;
    pub const G__your_own_clause: u32 = 30906;
    pub const G_CONTRACTIONS: u32 = 30907;
    pub const G__plain_contractions: u32 = 30908;
    pub const G_CALLED_NAME: u32 = 30909;
    pub const G__names_in_capitals: u32 = 30910;
    pub const G__claim_is_a_denial: u32 = 30911;
    pub const G__their_lines: u32 = 30912;
    pub const G__about_a_person: u32 = 30913;
    pub const G__their_fact: u32 = 30914;
    pub const G__about_a_pet: u32 = 30915;
    pub const G__the_pets: u32 = 30916;
    pub const G__the_pets_here: u32 = 30917;
    pub const G_COUNT_WORDS: u32 = 30918;
    pub const G__a: u32 = 30919;
    pub const G__many: u32 = 30920;
    pub const G_ONLY_A_POINTING_TIME: u32 = 30921;
    pub const G_POINTING_TAIL: u32 = 30922;
    pub const G_POINTING_SAID: u32 = 30923;
    pub const G__the_newest_stated_line: u32 = 30924;
    pub const G__a_claim_that_points: u32 = 30925;
    pub const G__the_proof_they_asked_for: u32 = 30926;
    pub const G__line_about: u32 = 30927;
    pub const G_A_TRIP: u32 = 30928;
    pub const G__a_trip_line: u32 = 30929;
    pub const G_CLAIMS_TOLD: u32 = 30930;
    pub const G__flat: u32 = 30931;
    pub const G__the_denial: u32 = 30932;
    pub const G__a_pronoun_for: u32 = 30933;
    pub const G__trim: u32 = 30934;
    pub const G_NOTHING_SAID: u32 = 30935;
    pub const G_THE_KINDS_KEPT: u32 = 30936;
    pub const G__stem: u32 = 30937;
    pub const G__kept_words: u32 = 30938;
    pub const G__the_fact_that_names: u32 = 30939;
    pub const G__the_kind_of: u32 = 30940;
    pub const G__names_only_a_kind: u32 = 30941;
    pub const G__the_fact_of_that_kind: u32 = 30942;
}


/// What a fact is about, in the coarsest words that tell one fact from another.
///
/// (the verb, the sort of thing said of them): ("is", "number") for "my son is 7", ("is",
/// "called") for "my son is called tom", ("is", "a") for "my dad is a teacher". A fact with the
/// same shape as the claim is the newest word on the same thing, and no older line may overrule
/// it.
pub fn _the_shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_verb = a[0].clone();
    let mut v_pred = a[1].clone();
    let mut v_kind = V::Undef;
    v_kind = rt::k(K + 0 /* said */).clone();
    if rt::truthy(&rt::method(&rt::g(n::G_A_NUMBER), "match", &[rt::strip(&v_pred)?], &[])?) {
        v_kind = rt::k(K + 1 /* number */).clone();
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G_A_NAME), "match", &[rt::strip(&v_pred)?], &[])?) {
            v_kind = rt::k(K + 2 /* called */).clone();
        } else {
            if rt::truthy(&rt::method(&rt::g(n::G_WITH_AN_ARTICLE), "match", &[rt::strip(&v_pred)?], &[])?) {
                v_kind = rt::k(K + 3 /* a */).clone();
            }
        }
    }
    return Ok(V::tuple(vec![v_verb.clone(), v_kind.clone()]));
}
static SIG__the_shape: rt::Sig = rt::Sig { name: "_the_shape", params: &["verb", "pred"], positional: 2, vararg: false, kwarg: false };

/// A fact's verb, with a denial read as the thing it denies: "isnt" is "is".
pub fn _the_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fact = a[0].clone();
    let mut v_verb = V::Undef;
    let mut v_said = V::Undef;
    let mut v_one = V::Undef;
    let mut v_plain = V::Undef;
    v_verb = rt::method(&v_fact, "group", &[rt::k(K + 4 /* verb */).clone()], &[])?;
    if rt::truthy(&v_verb) {
        return Ok(rt::lower(&v_verb)?);
    }
    v_said = rt::method(&rt::lower(&{ let o1 = rt::method(&v_fact, "group", &[rt::k(K + 6 /* not */).clone()], &[])?; if rt::truthy(&o1) { o1 } else { rt::k(K + 5 /*  */).clone() } })?, "replace", &[rt::k(K + 7 /*  n't */).clone(), rt::k(K + 8 /* nt */).clone()], &[])?;
    'l3: for x2 in rt::iter(rt::k(K + 9))? {
        let w4 = x2;
        let u4 = rt::unpack(&w4, 2)?;
        v_one = u4[0].clone();
        v_plain = u4[1].clone();
        if rt::truthy(&rt::method(&v_said, "startswith", &[v_one.clone()], &[])?) {
            return Ok(v_plain.clone());
        }
    }
    return Ok(v_said.clone());
}
static SIG__the_verb: rt::Sig = rt::Sig { name: "_the_verb", params: &["fact"], positional: 1, vararg: false, kwarg: false };

/// Whether a fact is about the same thing as the claim, said with a different value.
///
/// "is my son 7" against a line that now says "my son is 8": the same verb, both bare numbers,
/// so the 8 is the newest word on his age and the 7 is not confirmed by an older line.
pub fn _the_same_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fact = a[0].clone();
    let mut v_pred = a[1].clone();
    let mut v_claim = a[2].clone();
    return Ok(V::Bool(rt::eq(&self::_the_shape(&[self::_the_verb(&[v_fact.clone()])?, v_pred.clone()])?, &self::_the_shape(&[rt::k(K + 10 /* is */).clone(), v_claim.clone()])?)));
}
static SIG__the_same_thing: rt::Sig = rt::Sig { name: "_the_same_thing", params: &["fact", "pred", "claim"], positional: 3, vararg: false, kwarg: false };

/// True when the line claims the bot was told and names nothing that it was told.
pub fn _tells_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_what = V::Undef;
    v_line = rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 5 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_A_BARE_CLAIM), "match", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_match = { let o6 = rt::method(&rt::g(n::G_CLAIMED_ABOUT), "match", &[v_line.clone()], &[])?; if rt::truthy(&o6) { o6 } else { rt::method(&rt::g(n::G_A_CLAIM_WITHOUT_YOU), "match", &[v_line.clone()], &[])? } };
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_what = rt::method(&rt::g(n::G_A_TRAILING_TIME), "sub", &[rt::k(K + 5 /*  */).clone(), rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[rt::k(K + 12 /* what */).clone()], &[])?)?], &[])?], &[])?;
    v_what = rt::method(&rt::method(&rt::g(n::G_A_LEADING_TIME), "sub", &[rt::k(K + 5 /*  */).clone(), v_what.clone()], &[])?, "strip", &[rt::k(K + 13 /*  .,! */).clone()], &[])?;
    return Ok(V::Bool((!rt::truthy(&v_what) || rt::truthy(&rt::method(&rt::g(n::G_A_TIME_ONLY), "match", &[v_what.clone()], &[])?))));
}
static SIG__tells_nothing: rt::Sig = rt::Sig { name: "_tells_nothing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// "So you did - you said your knee hurts.", from the last thing they said, or None.
///
/// Their own last line is the thing the claim is about, and it goes back in the second person
/// the way every other store reply does. A chat with nothing in it has nothing to hand back, and
/// the claim is left to whichever module answers the news.
pub fn _handed_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_quoted = V::Undef;
    v_mine = rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 5 /*  */).clone() } }))?)?], &[])?;
    v_lines = V::list(vec![]);
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 14 /* turns */))? } else { V::None };
    'l9: for x8 in rt::iter(&if rt::isa(&v_turns, &[B::list]) { v_turns.clone() } else { V::list(vec![]) })? {
        v_turn = x8;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&rt::method(&v_turn, "get", &[rt::k(K + 15 /* user */).clone(), rt::k(K + 5 /*  */).clone()], &[])?))?)) {
            let _ = rt::method(&v_lines, "append", &[rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::str(&rt::index(&v_turn, rt::k(K + 15 /* user */))?))?], &[])?], &[])?;
        }
    }
    'l11: for x10 in rt::iter(&rt::b(B::reversed, &[v_lines.clone()], &[])?)? {
        v_said = x10;
        if rt::eq(&rt::lower(&v_said)?, &v_mine) {
            continue 'l11;
        }
        v_quoted = self::_quote(&[v_said.clone(), v_memory.clone()])?;
        if !rt::truthy(&v_quoted) {
            continue 'l11;
        }
        v_quoted = rt::add(&rt::lower(&rt::index(&v_quoted, &V::Int(0))?)?, &rt::slice(&v_quoted, &V::Int(1), &V::None, &V::None)?)?;
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(rt::k(K + 16 /* So you did -  */), &v_quoted)?, rt::add(rt::k(K + 17 /* You're right -  */), &v_quoted)?, rt::add(rt::k(K + 18 /* You did -  */), &v_quoted)?, rt::add(rt::k(K + 19 /* Fair enough -  */), &v_quoted)?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(V::None);
}
static SIG__handed_back: rt::Sig = rt::Sig { name: "_handed_back", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is the person closing a subject rather than asking about one.
pub fn is_a_boundary(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::str(&{ let o12 = v_text.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 5 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CLAIM_BEFORE), "match", &[v_line.clone()], &[])?) {
        v_line = rt::method(&rt::g(n::G_A_CLAIM_BEFORE), "sub", &[rt::k(K + 5 /*  */).clone(), v_line.clone()], &[("count", V::Int(1))])?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_BOUNDARY), "match", &[v_line.clone()], &[])?)));
}
static SIG_is_a_boundary: rt::Sig = rt::Sig { name: "is_a_boundary", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The short answer to a boundary, or None when the line is not one.
pub fn at_a_boundary(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&self::is_a_boundary(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_LEFT_THERE)], &[])?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG_at_a_boundary: rt::Sig = rt::Sig { name: "at_a_boundary", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the telling in front of the boundary tells nothing: it is a preamble.
pub fn _a_boundary_in_a_claim(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_CLAIM_BEFORE), "match", &[rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::str(&{ let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 5 /*  */).clone() } }))?], &[])?], &[])?)));
}
static SIG__a_boundary_in_a_claim: rt::Sig = rt::Sig { name: "_a_boundary_in_a_claim", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing they ask about ("my sister", "the trip"), or None when the line is not this ask.
pub fn _the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::str(&{ let o14 = v_text.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 5 /*  */).clone() } });
    if rt::truthy(&self::is_a_boundary(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_match = { let o18 = rt::method(&rt::g(n::G_TOLD_ABOUT), "match", &[v_line.clone()], &[])?; if rt::truthy(&o18) { o18 } else { { let o17 = rt::method(&rt::g(n::G_KNOW_ABOUT), "match", &[v_line.clone()], &[])?; if rt::truthy(&o17) { o17 } else { { let o16 = rt::method(&rt::g(n::G_CLAIMED_ABOUT), "match", &[v_line.clone()], &[])?; if rt::truthy(&o16) { o16 } else { { let o15 = rt::method(&rt::g(n::G_A_CLAIM_WITHOUT_YOU), "match", &[v_line.clone()], &[])?; if rt::truthy(&o15) { o15 } else { rt::method(&rt::g(n::G_REMEMBER_TELLING), "match", &[v_line.clone()], &[])? } } } } } } } };
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_said = rt::method(&rt::method(&rt::g(n::G_A_TRAILING_TIME), "sub", &[rt::k(K + 5 /*  */).clone(), rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[rt::k(K + 12 /* what */).clone()], &[])?)?], &[])?], &[])?, "strip", &[rt::k(K + 13 /*  .,! */).clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if (rt::contains(&V::tuple(vec![rt::g(n::G_CLAIMED_ABOUT), rt::g(n::G_A_CLAIM_WITHOUT_YOU), rt::g(n::G_REMEMBER_TELLING)]), &rt::getattr(&v_match, "re")?)? && rt::contains(&rt::g(n::G_POINTING), &rt::lower(&rt::index(&rt::split(&v_said)?, &V::Int(0))?)?)?) {
        return Ok(V::None);
    }
    if (rt::is(&rt::getattr(&v_match, "re")?, &rt::g(n::G_TOLD_ABOUT)) && !rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 20 /* about */).clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_STATEMENT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(v_said.clone());
}
static SIG__the_ask: rt::Sig = rt::Sig { name: "_the_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is this ask, whatever word in it another module would claim.
///
/// A specialist module proposes from one word: "have we talked about food" is handed to the
/// answers lane because of "food", and "did we talk about my mum" because of "mum", so the store
/// is never asked about a line that is about the chat itself. The store says which of its own
/// proposals this is (bot/modules/arbiter.py, TAKES_AS_IT_COMES).
pub fn ABOUT_THE_CHAT(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_what = V::Undef;
    if rt::truthy(&self::_tells_nothing(&[v_text.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::is_a_boundary(&[v_text.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_said = self::_the_ask(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_what = rt::method(&rt::b(B::re_sub, &[rt::k(K + 21 /* ^(?:the|my|our|a|an)\\s+ */).clone(), rt::k(K + 5 /*  */).clone(), v_said.clone()], &[])?, "strip", &[rt::k(K + 13 /*  .,! */).clone()], &[])?;
    v_what = rt::method(&rt::g(n::G_ALREADY), "sub", &[rt::k(K + 5 /*  */).clone(), v_what.clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_what) && !rt::contains(&rt::g(n::G_POINTING), &rt::lower(&v_what)?)?)));
}
static SIG_ABOUT_THE_CHAT: rt::Sig = rt::Sig { name: "ABOUT_THE_CHAT", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The thing they ask about, said back from the chat, or None when the line is not this ask.
///
/// `facts` is the store's own reader for each kind of fact (bot/modules/memory_store.py,
/// `_told_readers`), so an ask about their allergies is answered with the same sentence the
/// store says for "what am i allergic to": one set of sentences, and the two cannot drift apart.
/// `plain` is the store's answer to the same ask in its plain words ("do you know what i do" ->
/// "what i do"), which is how a fact the store keeps under a shape this module has no kind for
/// (the car they drive, the job they do) is answered rather than denied. `claims` says whether
/// the store reads the line as being about what it keeps, which is what makes a denial honest:
/// "do you know my age" may be told nothing is kept, "do you know where i can buy paint" may not.
pub fn answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_facts = a[2].clone();
    let mut v_plain = a[3].clone();
    let mut v_claims = a[4].clone();
    let mut v_handed = V::Undef;
    let mut v_checked = V::Undef;
    let mut v_pointed = V::Undef;
    let mut v_said = V::Undef;
    if rt::truthy(&self::is_a_boundary(&[v_text.clone()])?) {
        return Ok(self::at_a_boundary(&[v_text.clone(), v_memory.clone()])?);
    }
    if rt::truthy(&self::_tells_nothing(&[v_text.clone()])?) {
        v_handed = self::_handed_back(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_handed) {
            return Ok(v_handed.clone());
        }
    }
    if (rt::truthy(&self::_a_claim_about_the_chat(&[v_text.clone()])?) && !rt::truthy(&self::_an_earlier_line(&[v_memory.clone(), v_text.clone()])?)) {
        return Ok(V::None);
    }
    v_checked = self::check(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_checked) {
        return Ok(v_checked.clone());
    }
    v_pointed = self::_a_claim_that_points(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_pointed) {
        return Ok(v_pointed.clone());
    }
    v_said = self::_the_answer(&[v_text.clone(), v_memory.clone(), v_facts.clone(), v_plain.clone(), v_claims.clone()])?;
    if (rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G_A_DENIAL), "match", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_CLAUSE), "match", &[{ let o19 = self::_the_ask(&[v_text.clone()])?; if rt::truthy(&o19) { o19 } else { rt::k(K + 5 /*  */).clone() } }], &[])?)) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_CALLBACK_MISSED)], &[])?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_SAID_AS_IT_IS), "match", &[v_said.clone()], &[])?)) {
        return Ok(self::_with_the_yes(&[v_said.clone(), v_text.clone()])?);
    }
    return Ok(v_said.clone());
}
static SIG_answer: rt::Sig = rt::Sig { name: "answer", params: &["text", "memory", "facts", "plain", "claims"], positional: 5, vararg: false, kwarg: false };

/// True when the sentence says the chat does not hold the thing - a miss, not a recall.
pub fn a_denial(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = rt::str(&{ let o20 = v_said.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 5 /*  */).clone() } });
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_DENIAL), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_QUOTE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAID_AS_IT_IS), "match", &[v_said.clone()], &[])?))));
}
static SIG_a_denial: rt::Sig = rt::Sig { name: "a_denial", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The sentence with a common opener lowercased, ready to follow "Yes — ".
pub fn _lower_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_first = V::Undef;
    v_said = rt::str(&{ let o21 = v_said.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 5 /*  */).clone() } });
    if !rt::truthy(&v_said) {
        return Ok(v_said.clone());
    }
    v_first = rt::index(&rt::method(&rt::lower(&rt::method(&rt::index(&rt::method(&v_said, "split", &[rt::k(K + 11 /*   */).clone(), V::Int(1)], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 22 /* .,!?\"'—- */).clone()], &[])?)?, "split", &[rt::k(K + 23 /* ' */).clone()], &[])?, &V::Int(0))?;
    if rt::contains(&rt::g(n::G_LOWERABLE), &v_first)? {
        return Ok(rt::add(&rt::lower(&rt::index(&v_said, &V::Int(0))?)?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(v_said.clone());
}
static SIG__lower_first: rt::Sig = rt::Sig { name: "_lower_first", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// `said` with "Yes — " in front of it when the line is a yes/no question about the chat.
pub fn _with_the_yes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = a[1].clone();
    v_said = rt::str(&{ let o22 = v_said.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 5 /*  */).clone() } });
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_A_QUOTE), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_TOLD_ABOUT), "match", &[rt::str(&{ let o23 = v_text.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 5 /*  */).clone() } })], &[])?)) {
        return Ok(v_said.clone());
    }
    return Ok(rt::add(rt::k(K + 24 /* Yes —  */), &self::_lower_first(&[v_said.clone()])?)?);
}
static SIG__with_the_yes: rt::Sig = rt::Sig { name: "_with_the_yes", params: &["said", "text"], positional: 2, vararg: false, kwarg: false };

/// "my knee hurt" out of "remember when i said my knee hurt", or None when it is not this.
pub fn _the_remembered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    v_match = rt::method(&rt::g(n::G_REMEMBERED), "match", &[rt::str(&{ let o24 = v_text.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 5 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_said = rt::method(&rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[rt::k(K + 12 /* what */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 13 /*  .,! */).clone()], &[])?;
    v_said = rt::strip(&rt::method(&rt::g(n::G_ALREADY), "sub", &[rt::k(K + 5 /*  */).clone(), v_said.clone()], &[])?)?;
    if (!rt::truthy(&v_said) || rt::contains(&rt::g(n::G_POINTING), &rt::lower(&v_said)?)?) {
        return Ok(V::None);
    }
    return Ok(v_said.clone());
}
static SIG__the_remembered: rt::Sig = rt::Sig { name: "_the_remembered", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks the bot to remember a thing they said, whatever else it names.
///
/// A callback names something the chat already heard ("remember when i said my knee hurt"), so
/// the word in it is also a topic the knowledge base reads: `answers` took the line on "knee"
/// and resigned the advice. The store is the only part of the bot that can say what was said, so
/// it says so in front of its reply (bot/modules/arbiter.py, `TAKES_AS_IT_COMES`).
pub fn A_CALLBACK(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::_the_remembered(&[v_text.clone()])?)));
}
static SIG_A_CALLBACK: rt::Sig = rt::Sig { name: "A_CALLBACK", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a callback to something this chat already holds.
///
/// The store files each line as the subject of the conversation (bot/memory/topics.py, `note`),
/// and a callback names a subject the conversation is on already. Kept as a new subject, the
/// word "remember" went into the topic and the turn after it was read against remembering.
pub fn a_callback_the_chat_has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_what = V::Undef;
    v_said = self::_the_remembered(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_what = rt::method(&rt::b(B::re_sub, &[rt::k(K + 21 /* ^(?:the|my|our|a|an)\\s+ */).clone(), rt::k(K + 5 /*  */).clone(), v_said.clone()], &[])?, "strip", &[rt::k(K + 13 /*  .,! */).clone()], &[])?;
    return Ok(V::Bool(rt::truthy(&self::_line_about(&[v_memory.clone(), { let o25 = v_what.clone(); if rt::truthy(&o25) { o25 } else { v_said.clone() } }, V::Bool(false), v_text.clone()])?)));
}
static SIG_a_callback_the_chat_has: rt::Sig = rt::Sig { name: "a_callback_the_chat_has", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line claims something of the chat was already told or mentioned.
pub fn _a_claim_about_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o26 = v_text.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 5 /*  */).clone() } });
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_CLAIMED_ABOUT), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_CLAIM_WITHOUT_YOU), "match", &[v_said.clone()], &[])?))));
}
static SIG__a_claim_about_the_chat: rt::Sig = rt::Sig { name: "_a_claim_about_the_chat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the chat holds a line of theirs other than this one.
///
/// One check for the whole bot (bot/memory/history.py): a reader that counts turns for itself
/// here would disagree with the recall readers about what counts as an earlier turn.
pub fn _an_earlier_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    return Ok(crate::memory::history::an_earlier_turn(&[v_memory.clone(), v_text.clone()])?);
}
static SIG__an_earlier_line: rt::Sig = rt::Sig { name: "_an_earlier_line", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The thing they said, handed back to them, or None when the line is not this.
///
/// A callback is about the chat, not about the world: the answer is the thing itself in their
/// own words, or the fact the store keeps of it, and never the advice again. A callback naming
/// nothing the store has is answered as a missing note rather than as a correction of what they
/// remember, because the bot cannot see into the conversation the person is thinking of.
pub fn callback(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_facts = a[2].clone();
    let mut v_plain = a[3].clone();
    let mut v_claims = a[4].clone();
    let mut v_said = V::Undef;
    let mut v_recalled = V::Undef;
    v_said = self::_the_remembered(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if rt::truthy(&self::is_a_boundary(&[v_text.clone()])?) {
        return Ok(self::at_a_boundary(&[v_text.clone(), v_memory.clone()])?);
    }
    if (rt::truthy(&self::_a_claim_about_the_chat(&[v_text.clone()])?) && !rt::truthy(&self::_an_earlier_line(&[v_memory.clone(), v_text.clone()])?)) {
        return Ok(V::None);
    }
    v_recalled = self::answer(&[rt::add(rt::k(K + 25 /* have i told you about  */), &v_said)?, v_memory.clone(), v_facts.clone(), v_plain.clone(), v_claims.clone()])?;
    if (rt::truthy(&v_recalled) && !rt::truthy(&rt::method(&rt::g(n::G_A_DENIAL), "match", &[rt::str(&v_recalled)], &[])?)) {
        return Ok(v_recalled.clone());
    }
    return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_CALLBACK_MISSED)], &[])?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG_callback: rt::Sig = rt::Sig { name: "callback", params: &["text", "memory", "facts", "plain", "claims"], positional: 5, vararg: false, kwarg: false };

/// The readers that answer one thing they ask about, in the order that reads best.
pub fn _the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_facts = a[2].clone();
    let mut v_plain = a[3].clone();
    let mut v_claims = a[4].clone();
    let mut v_said = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_pointed = V::Undef;
    let mut v_noframe = V::Undef;
    let mut v_know = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_plain_ask = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_what = V::Undef;
    let mut v_known = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_someone = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_kind_words = V::Undef;
    let mut v_quoted = V::Undef;
    let mut v_named = V::Undef;
    let mut v_dated = V::Undef;
    v_said = self::_the_ask(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_bare = rt::strip(&rt::method(&rt::g(n::G_SOMETHING_ABOUT), "sub", &[rt::k(K + 5 /*  */).clone(), v_said.clone()], &[])?)?;
    v_pointed = self::_the_proof_they_asked_for(&[v_bare.clone(), v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_pointed) {
        return Ok(v_pointed.clone());
    }
    v_noframe = rt::str(&{ let o27 = v_text.clone(); if rt::truthy(&o27) { o27 } else { rt::k(K + 5 /*  */).clone() } });
    v_know = { let o28 = rt::method(&rt::g(n::G_KNOW_ABOUT), "match", &[v_noframe.clone()], &[])?; if !rt::truthy(&o28) { o28 } else { V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_NOTHING_NAMED), "match", &[v_bare.clone()], &[])?)) } };
    if rt::truthy(&rt::method(&rt::g(n::G_NOTHING_NAMED), "match", &[v_bare.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&v_know) {
        'l30: for x29 in rt::iter(&rt::g(n::G_IN_QUESTION))? {
            let w31 = x29;
            let u31 = rt::unpack(&w31, 2)?;
            v_pattern = u31[0].clone();
            v_plain_ask = u31[1].clone();
            if rt::truthy(&rt::b(B::re_match, &[v_pattern.clone(), v_bare.clone(), V::Int(2)], &[])?) {
                v_bare = v_plain_ask.clone();
                break 'l30;
            }
        }
    }
    if (rt::truthy(&v_plain) && rt::truthy(&v_know) && !rt::contains(&rt::g(n::G_POINTING), &rt::lower(&v_bare)?)?) {
        v_kept = rt::call(&v_plain.clone(), &[v_bare.clone()], &[])?;
        if rt::truthy(&v_kept) {
            return Ok(v_kept.clone());
        }
    }
    v_what = rt::method(&rt::b(B::re_sub, &[rt::k(K + 21 /* ^(?:the|my|our|a|an)\\s+ */).clone(), rt::k(K + 5 /*  */).clone(), v_bare.clone()], &[])?, "strip", &[rt::k(K + 13 /*  .,! */).clone()], &[])?;
    v_what = rt::strip(&rt::method(&rt::g(n::G_ALREADY), "sub", &[rt::k(K + 5 /*  */).clone(), v_what.clone()], &[])?)?;
    if (!rt::truthy(&v_what) || rt::contains(&rt::g(n::G_POINTING), &rt::lower(&v_what)?)?) {
        return Ok(V::None);
    }
    v_known = crate::memory::user(&[v_memory.clone()])?;
    v_theirs = self::_about_a_person(&[v_memory.clone(), v_what.clone()])?;
    if !rt::is_none(&v_theirs) {
        return Ok(v_theirs.clone());
    }
    v_someone = self::_the_person_a_pronoun_points_at(&[v_memory.clone(), v_what.clone()])?;
    if rt::truthy(&v_someone) {
        return Ok(self::_about_a_person(&[v_memory.clone(), v_someone.clone()])?);
    }
    v_pet = self::_about_a_pet(&[v_memory.clone(), v_what.clone(), v_known.clone(), v_facts.clone()])?;
    if rt::truthy(&v_pet) {
        return Ok(v_pet.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHERE_I_LIVE), "match", &[v_what.clone()], &[])?) {
        v_said = rt::call(&{ let o32 = rt::get(&{ let o34 = v_facts.clone(); if rt::truthy(&o34) { o34 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 26 /* places */))?; if rt::truthy(&o32) { o32 } else { { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_memory = a[0].clone();
        Ok(rt::k(K + 5 /*  */).clone())
}) } } }, &[v_memory.clone()], &[])?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    if rt::truthy(&self::_names_only_a_kind(&[v_what.clone()])?) {
        v_kept = self::_the_fact_of_that_kind(&[v_memory.clone(), v_what.clone(), v_known.clone(), v_facts.clone()])?;
        if rt::truthy(&v_kept) {
            return Ok(v_kept.clone());
        }
    }
    v_kind_words = self::_the_words_of_the_kind(&[v_what.clone()])?;
    if rt::truthy(&v_kind_words) {
        v_quoted = self::_line_about(&[v_memory.clone(), rt::method(rt::k(K + 11 /*   */), "join", &[rt::b(B::sorted, &[v_kind_words.clone()], &[])?], &[])?, V::Bool(true), v_text.clone()])?;
        if rt::truthy(&v_quoted) {
            return Ok(self::_quote(&[v_quoted.clone(), v_memory.clone()])?);
        }
    }
    v_kept = self::_the_fact_of_that_kind(&[v_memory.clone(), v_what.clone(), v_known.clone(), v_facts.clone()])?;
    if rt::truthy(&v_kept) {
        return Ok(v_kept.clone());
    }
    v_named = self::_the_fact_that_names(&[v_memory.clone(), v_what.clone(), v_known.clone(), v_facts.clone()])?;
    if rt::truthy(&v_named) {
        return Ok(v_named.clone());
    }
    v_quoted = self::_line_about(&[v_memory.clone(), v_what.clone(), V::Bool(false), v_text.clone()])?;
    if rt::truthy(&v_quoted) {
        return Ok(self::_quote(&[v_quoted.clone(), v_memory.clone()])?);
    }
    if (rt::truthy(&v_know) && !rt::is_none(&v_claims) && !rt::truthy(&rt::call(&v_claims.clone(), &[], &[])?)) {
        return Ok(V::None);
    }
    v_dated = self::_the_property_of_the_thing(&[v_memory.clone(), v_bare.clone(), v_facts.clone()])?;
    if rt::truthy(&v_dated) {
        return Ok(v_dated.clone());
    }
    return Ok(self::_no_note(&[self::_yours(&[v_bare.clone()])?, v_memory.clone()])?);
}
static SIG__the_answer: rt::Sig = rt::Sig { name: "_the_answer", params: &["text", "memory", "facts", "plain", "claims"], positional: 5, vararg: false, kwarg: false };

/// What the chat holds for the property the ask names, when it names the property only.
pub fn _the_property_of_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_what = a[1].clone();
    let mut v_facts = a[2].clone();
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    v_asked = rt::method(&rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o35 = v_what.clone(); if rt::truthy(&o35) { o35 } else { rt::k(K + 5 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 27 /*  .,!? */).clone()], &[])?;
    if rt::contains(&rt::g(n::G_A_DATE_PROPERTY), &v_asked)? {
        let _ = rt::import_from(crate::memory::when::ID, "when_answer")?;
        return Ok({ let o36 = crate::memory::when::when_answer(&[rt::k(K + 28 /* when is it */).clone(), v_memory.clone()])?; if rt::truthy(&o36) { o36 } else { V::None } });
    }
    if rt::contains(&rt::g(n::G_A_PLACE_PROPERTY), &v_asked)? {
        v_said = rt::call(&{ let o37 = rt::get(&{ let o39 = v_facts.clone(); if rt::truthy(&o39) { o39 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 26 /* places */))?; if rt::truthy(&o37) { o37 } else { { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_memory = a[0].clone();
        Ok(rt::k(K + 5 /*  */).clone())
}) } } }, &[v_memory.clone()], &[])?;
        return Ok({ let o40 = v_said.clone(); if rt::truthy(&o40) { o40 } else { V::None } });
    }
    return Ok(V::None);
}
static SIG__the_property_of_the_thing: rt::Sig = rt::Sig { name: "_the_property_of_the_thing", params: &["memory", "what", "facts"], positional: 3, vararg: false, kwarg: false };

/// True when a claim about the chat names a sentence as well as the telling.
pub fn _a_clause_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    v_found = { let o42 = rt::method(&rt::g(n::G_CLAIMED_ABOUT), "match", &[rt::str(&{ let o43 = v_line.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 5 /*  */).clone() } })], &[])?; if rt::truthy(&o42) { o42 } else { rt::method(&rt::g(n::G_A_CLAIM_WITHOUT_YOU), "match", &[rt::str(&{ let o41 = v_line.clone(); if rt::truthy(&o41) { o41 } else { rt::k(K + 5 /*  */).clone() } })], &[])? } };
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_CLAUSE), "match", &[rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::str(&{ let o44 = rt::method(&v_found, "group", &[rt::k(K + 12 /* what */).clone()], &[])?; if rt::truthy(&o44) { o44 } else { rt::k(K + 5 /*  */).clone() } }))?], &[])?], &[])?)));
}
static SIG__a_clause_is_named: rt::Sig = rt::Sig { name: "_a_clause_is_named", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The phrase the chat is on, from the store's own reader, or "" when it names nothing.
pub fn _the_thing_the_chat_is_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let _ = rt::import_from(crate::memory::store_replies::ID, "_the_thing_the_chat_is_on")?;
    return Ok({ let o45 = crate::memory::store_replies::_the_thing_the_chat_is_on(&[v_memory.clone()])?; if rt::truthy(&o45) { o45 } else { rt::k(K + 5 /*  */).clone() } });
}
static SIG__the_thing_the_chat_is_on: rt::Sig = rt::Sig { name: "_the_thing_the_chat_is_on", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The denial, said about the note rather than about the chat.
///
/// "im saving for a car" then "have i told you anything about money" was answered "You haven't
/// told me about money yet." - a claim about what the person said, and false: they had said
/// something about money, in words the store files as a plan. How people say money, or a
/// friend, is unbounded ("saving for a car", "best mate"), so no list of words closes it. What
/// the bot does know for certain is its own note, so that is what it speaks for: a note that
/// has nothing under that word is true however they said it.
pub fn _no_note(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_memory = a[1].clone();
    if rt::truthy(&self::_the_thing_is_a_clause(&[v_thing.clone()])?) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 29 /* Nothing in my notes says “ */), &v_thing)?, rt::k(K + 30 /* ” yet — tell me and I'll keep it. */))?, rt::add(&rt::add(rt::k(K + 31 /* I don't have “ */), &v_thing)?, rt::k(K + 32 /* ” in my notes — say it and I'll hold on to it. */))?, rt::add(&rt::add(rt::k(K + 33 /* “ */), &v_thing)?, rt::k(K + 34 /* ” isn't in what I keep yet — tell me and I'll remember it. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 35 /* I haven't kept a note of  */), &v_thing)?, rt::k(K + 36 /*  — tell me and I'll remember it. */))?, rt::add(&rt::add(rt::k(K + 37 /* There's nothing on  */), &v_thing)?, rt::k(K + 38 /*  in what I keep — say it and I'll hold on to it. */))?, rt::add(&rt::add(rt::k(K + 39 /* Nothing on  */), &v_thing)?, rt::k(K + 40 /*  in my notes yet — tell me and I'll keep it. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__no_note: rt::Sig = rt::Sig { name: "_no_note", params: &["thing", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when what they handed back is a sentence they said, not the name of a thing.
pub fn _the_thing_is_a_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::str(&{ let o46 = v_thing.clone(); if rt::truthy(&o46) { o46 } else { rt::k(K + 5 /*  */).clone() } }))?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(3))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_CLAUSE_OPENING), "search", &[rt::method(rt::k(K + 11 /*   */), "join", &[v_words.clone()], &[])?], &[])?)));
}
static SIG__the_thing_is_a_clause: rt::Sig = rt::Sig { name: "_the_thing_is_a_clause", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// Their own line, said back to them, when no fact of the store says it better.
///
/// The line is theirs, so it goes back in the second person and without the quote marks:
/// "You said your kids are 6 and 9" says what a friend would, where `You said: "my kids are 6
/// and 9"` hands the person a stranger's words - "my" is the bot talking about somebody else's
/// kids. Every other reply this store gives is in the second person, and a quote was the one
/// place it was not.
pub fn _quote(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reported = V::Undef;
    let mut v_opened = V::Undef;
    let mut v_said = V::Undef;
    v_reported = rt::method(&rt::g(n::G_REPORTED), "match", &[rt::str(&{ let o47 = v_line.clone(); if rt::truthy(&o47) { o47 } else { rt::k(K + 5 /*  */).clone() } })], &[])?;
    if rt::truthy(&v_reported) {
        v_line = rt::method(&v_reported, "group", &[rt::k(K + 41 /* clause */).clone()], &[])?;
    }
    v_opened = rt::b(B::re_sub, &[rt::k(K + 42 /* \\bi\\s*m\\b */).clone(), rt::k(K + 43 /* i'm */).clone(), rt::str(&{ let o48 = v_line.clone(); if rt::truthy(&o48) { o48 } else { rt::k(K + 5 /*  */).clone() } })], &[("flags", V::Int(2))])?;
    v_opened = rt::b(B::re_sub, &[rt::k(K + 44 /* \\bi\\s*ve\\b */).clone(), rt::k(K + 45 /* i've */).clone(), v_opened.clone()], &[("flags", V::Int(2))])?;
    v_said = rt::method(&rt::strip(&crate::memory::you(&[v_opened.clone()])?)?, "rstrip", &[rt::k(K + 46 /* . */).clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 47 /* You told me that already */).clone(), rt::k(K + 48 /* You did say that */).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_said = rt::add(&rt::lower(&rt::index(&v_said, &V::Int(0))?)?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    let z49 = rt::k(K + 46 /* . */).clone();
    rt::iadd(&mut v_said, &z49)?;
    if rt::truthy(&rt::method(&rt::g(n::G_TELLING_ALREADY), "match", &[v_said.clone()], &[])?) {
        return Ok(rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(crate::compose::pick(&[V::list(vec![rt::add(rt::k(K + 49 /* You said  */), &v_said)?, rt::add(rt::k(K + 50 /* You told me  */), &v_said)?, rt::add(rt::k(K + 51 /* You did say  */), &v_said)?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__quote: rt::Sig = rt::Sig { name: "_quote", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// Every word the store files under the kind they asked about, or an empty set.
///
/// "the job" is filed as `job`, and the lines people write about it say "work", so both words
/// have to find it. A kind is asked about one at a time; "my money and my job" is not this.
pub fn _the_words_of_the_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_what = a[0].clone();
    let mut v_kinds = V::Undef;
    let mut v_word = V::Undef;
    let mut v_kind = V::Undef;
    v_kinds = rt::b(B::set, &[], &[])?;
    'l52: for x50 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 52 /* [\\s,]+ */).clone(), rt::lower(&rt::str(&{ let o51 = v_what.clone(); if rt::truthy(&o51) { o51 } else { rt::k(K + 5 /*  */).clone() } }))?], &[])?)? {
        v_word = x50;
        v_kind = self::_the_kind_of(&[v_word.clone()])?;
        if !rt::truthy(&v_kind) {
            return Ok(rt::b(B::set, &[], &[])?);
        }
        let _ = rt::method(&v_kinds, "add", &[v_kind.clone()], &[])?;
    }
    if !rt::eq(&V::int(rt::len(&v_kinds)?), &V::Int(1)) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_kind = rt::method(&v_kinds, "pop", &[], &[])?;
    return Ok(V::set({ let mut t53 = rt::Set::default();
    for x54 in rt::iter(&rt::method(&rt::g(n::G_A_KIND), "items", &[], &[])?)? {
    let u55 = rt::unpack(&x54, 2)?;
    let v_word = u55[0].clone();
    let v_key = u55[1].clone();
    if !rt::eq(&v_key, &v_kind) { continue; }
    let y53 = v_word.clone();
    rt::set_put(&mut t53, y53)?;
    }
t53 }));
}
static SIG__the_words_of_the_kind: rt::Sig = rt::Sig { name: "_the_words_of_the_kind", params: &["what"], positional: 1, vararg: false, kwarg: false };

/// The thing asked about, said from the bot's side: "my back" -> "your back".
///
/// A thing is a name and takes the other person's possessive. A whole clause is not: "i was
/// quitting my job" handed back with only the "my" turned is neither their words nor the bot's
/// ("i was quitting your job"), so a clause is handed back as it was said and quoted.
pub fn _yours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o56 = v_phrase.clone(); if rt::truthy(&o56) { o56 } else { rt::k(K + 5 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_A_VERB_IN_A_CLAUSE), "search", &[v_said.clone()], &[])?) {
        return Ok(v_said.clone());
    }
    return Ok(rt::method(&rt::g(n::G_MINE), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["found"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    Ok(rt::method(&rt::g(n::G_YOURS), "get", &[rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?, rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?)
}) }, v_said.clone()], &[])?);
}
static SIG__yours: rt::Sig = rt::Sig { name: "_yours", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// Who "her", "him" or "them" is: the last person the chat named, or "".
///
/// "my sister lives in cork" then "have i told you about her" is a question about the sister, and
/// the store has their line about her. Answering "you haven't told me about her yet" says the
/// opposite of the truth to the person who has just said it.
pub fn _the_person_a_pronoun_points_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_what = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_other = V::Undef;
    v_word = rt::method(&rt::lower(&rt::strip(&rt::str(&{ let o57 = v_what.clone(); if rt::truthy(&o57) { o57 } else { rt::k(K + 5 /*  */).clone() } }))?)?, "rstrip", &[rt::k(K + 53 /* .,!? */).clone()], &[])?;
    if !rt::contains(rt::k(K + 54), &v_word)? {
        return Ok(rt::k(K + 5 /*  */).clone());
    }
    v_entry = V::None;
    'l59: for x58 in rt::iter(&rt::b(B::reversed, &[crate::memory::others(&[v_memory.clone()])?], &[])?)? {
        v_kept = x58;
        if (rt::isa(&v_kept, &[B::dict]) && rt::truthy(&rt::get(&v_kept, rt::k(K + 55 /* who */))?)) {
            v_entry = v_kept.clone();
            break 'l59;
        }
    }
    if rt::truthy(&v_entry) {
        return Ok(rt::method(&rt::lower(&rt::str(&rt::index(&v_entry, rt::k(K + 55 /* who */))?))?, "rstrip", &[rt::k(K + 56 /* s */).clone()], &[])?);
    }
    'l62: for x60 in rt::iter(&rt::b(B::reversed, &[{ let o61 = rt::get(&v_memory, rt::k(K + 14 /* turns */))?; if rt::truthy(&o61) { o61 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x60;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 15 /* user */))? } else { V::None };
        if !rt::isa(&v_said, &[B::str]) {
            continue 'l62;
        }
        'l64: for x63 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 57 /* [a-z]+ */).clone(), rt::lower(&v_said)?], &[])?)? {
            v_other = x63;
            if rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &rt::method(&v_other, "rstrip", &[rt::k(K + 56 /* s */).clone()], &[])?)? {
                return Ok(rt::method(&v_other, "rstrip", &[rt::k(K + 56 /* s */).clone()], &[])?);
            }
        }
    }
    return Ok(rt::k(K + 5 /*  */).clone());
}
static SIG__the_person_a_pronoun_points_at: rt::Sig = rt::Sig { name: "_the_person_a_pronoun_points_at", params: &["memory", "what"], positional: 2, vararg: false, kwarg: false };

/// The words a claim or a fact is made of: no articles, no punctuation, no filler.
pub fn _words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::set({ let mut t65 = rt::Set::default();
    for x66 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 58 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o67 = v_said.clone(); if rt::truthy(&o67) { o67 } else { rt::k(K + 5 /*  */).clone() } }))?], &[])?)? {
    let v_word = x66;
    if !((!rt::contains(&rt::g(n::G_CLAIM_FILLER), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(1))?) || rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) { continue; }
    let y65 = v_word.clone();
    rt::set_put(&mut t65, y65)?;
    }
t65 }));
}
static SIG__words_of: rt::Sig = rt::Sig { name: "_words_of", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// A yes/no check of a fact the chat gave about someone else, answered from that line.
///
/// "my mum is coeliac" then "is my mum coeliac" was answered with the search hedge, while "what
/// do you know about my mum" said the fact back. The fact is in the chat either way, and a
/// question about it is a memory question.
///
/// Only a **yes** is said here, and a **no** only when the chat said the same thing the other
/// way round ("my mum isnt coeliac"), because the claim has to be in the line for the answer to
/// be sound: "is my mum ok" after "my mum is coeliac" is a different question, and the hedge is
/// a better answer to it than a confident "no". Anything that does not match is left to the
/// readers that already answer it (`None`).
pub fn check(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_claim = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_who = V::Undef;
    let mut v_newer = V::Undef;
    let mut v_newer_said = V::Undef;
    let mut v_taken_back = V::Undef;
    let mut v_said = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_by_pronoun = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_named = V::Undef;
    let mut v_pred = V::Undef;
    let mut v_denial = V::Undef;
    let mut v_said_back = V::Undef;
    let mut v_opening = V::Undef;
    v_found = rt::method(&rt::g(n::G_CHECK_OF_SOMEONE), "match", &[rt::str(&{ let o68 = v_text.clone(); if rt::truthy(&o68) { o68 } else { rt::k(K + 5 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_claim = rt::method(&v_found, "group", &[rt::k(K + 59 /* claim */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_CHECKED_ELSEWHERE), "search", &[v_claim.clone()], &[])?) {
        return Ok(V::None);
    }
    v_asked = self::_words_of(&[v_claim.clone()])?;
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    v_who = rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?;
    v_who = 'n69: {     for x70 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 57 /* [a-z]+ */).clone(), v_who.clone()], &[])?)? {
    let v_word = x70;
    if !rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_word)? { continue; }
    break 'n69 v_word.clone();
    }
rt::k(K + 5 /*  */).clone() };
    if !rt::truthy(&v_who) {
        return Ok(V::None);
    }
    v_newer = V::None;
    v_newer_said = rt::k(K + 5 /*  */).clone();
    v_taken_back = V::Bool(false);
    'l72: for x71 in rt::iter(&rt::b(B::reversed, &[self::_their_lines(&[v_memory.clone(), v_who.clone()])?], &[])?)? {
        v_said = x71;
        v_fact = rt::method(&rt::g(n::G_SAID_OF_SOMEONE), "match", &[v_said.clone()], &[])?;
        v_by_pronoun = V::Bool(false);
        if !rt::truthy(&v_fact) {
            v_bare = { let o73 = rt::method(&rt::g(n::G_BARE_DENIAL_PRONOUN), "match", &[v_said.clone()], &[])?; if rt::truthy(&o73) { o73 } else { rt::method(&rt::g(n::G_BARE_DENIAL), "match", &[v_said.clone()], &[])? } };
            if !rt::is_none(&v_bare) {
                v_named = rt::method(&rt::lower(&rt::strip(&{ let o74 = rt::get(&rt::method(&v_bare, "groupdict", &[], &[])?, rt::k(K + 55 /* who */))?; if rt::truthy(&o74) { o74 } else { rt::k(K + 5 /*  */).clone() } })?)?, "rstrip", &[rt::k(K + 56 /* s */).clone()], &[])?;
                if (!rt::truthy(&v_named) || rt::eq(&v_named, &v_who)) {
                    v_taken_back = V::Bool(true);
                }
                continue 'l72;
            }
            v_fact = rt::method(&rt::g(n::G_SAID_OF_PRONOUN), "match", &[v_said.clone()], &[])?;
            v_by_pronoun = V::Bool(rt::truthy(&v_fact));
        }
        if !rt::truthy(&v_fact) {
            continue 'l72;
        }
        v_pred = { let o76 = rt::method(&v_fact, "group", &[rt::k(K + 61 /* pred */).clone()], &[])?; if rt::truthy(&o76) { o76 } else { { let o75 = rt::method(&v_fact, "group", &[rt::k(K + 60 /* pred2 */).clone()], &[])?; if rt::truthy(&o75) { o75 } else { rt::k(K + 5 /*  */).clone() } } } };
        if !rt::le(&v_asked, &self::_words_of(&[v_pred.clone()])?)? {
            if (rt::is_none(&v_newer) && rt::truthy(&self::_the_same_thing(&[v_fact.clone(), v_pred.clone(), v_claim.clone()])?)) {
                v_newer = rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&v_pred)?], &[])?;
                v_newer_said = v_said.clone();
            }
            continue 'l72;
        }
        if (!rt::is_none(&v_newer) && !rt::eq(&v_newer, &rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&v_pred)?], &[])?)) {
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 62 /* You've told me your  */), &v_who)?, rt::k(K + 63 /*  is  */))?, &v_newer)?, rt::k(K + 64 /* , and before that  */))?, &rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&v_pred)?], &[])?)?, rt::k(K + 65 /* . Which is right? */))?);
        }
        v_denial = V::Bool(!rt::eq(&V::Bool(rt::truthy(&rt::method(&v_fact, "group", &[rt::k(K + 6 /* not */).clone()], &[])?)), &v_taken_back));
        if rt::truthy(&v_by_pronoun) {
            v_said_back = self::_names_in_capitals(&[rt::strip(&self::_plain_contractions(&[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 66 /* your  */), &v_who)?, rt::k(K + 11 /*   */))?, &{ let o78 = rt::method(&v_fact, "group", &[rt::k(K + 6 /* not */).clone()], &[])?; if rt::truthy(&o78) { o78 } else { { let o77 = rt::method(&v_fact, "group", &[rt::k(K + 4 /* verb */).clone()], &[])?; if rt::truthy(&o77) { o77 } else { rt::k(K + 5 /*  */).clone() } } } })?, rt::k(K + 11 /*   */))?, &v_pred)?])?)?])?;
        } else {
            if rt::truthy(&v_taken_back) {
                v_said_back = self::_the_denial(&[v_who.clone(), self::_the_verb(&[v_fact.clone()])?, v_pred.clone()])?;
            } else {
                v_said_back = self::_names_in_capitals(&[self::_plain_contractions(&[rt::method(&self::_your_own_clause(&[v_said.clone()])?, "strip", &[rt::k(K + 13 /*  .,! */).clone()], &[])?])?])?;
            }
        }
        if !rt::truthy(&v_said_back) {
            continue 'l72;
        }
        v_opening = if !rt::eq(&v_denial, &self::_claim_is_a_denial(&[v_claim.clone()])?) { rt::k(K + 67 /* No —  */).clone() } else { rt::k(K + 24 /* Yes —  */).clone() };
        return Ok(rt::add(&rt::add(&rt::add(&v_opening, &rt::lower(&rt::index(&v_said_back, &V::Int(0))?)?)?, &rt::slice(&v_said_back, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 46 /* . */))?);
    }
    if (rt::truthy(&v_newer) && rt::truthy(&v_newer_said) && !rt::eq_str(&rt::index(&self::_the_shape(&[rt::k(K + 10 /* is */).clone(), v_newer.clone()])?, &V::Int(1))?, "said")) {
        v_said_back = self::_names_in_capitals(&[self::_plain_contractions(&[rt::method(&self::_your_own_clause(&[v_newer_said.clone()])?, "strip", &[rt::k(K + 13 /*  .,! */).clone()], &[])?])?])?;
        if rt::truthy(&v_said_back) {
            return Ok(rt::add(&rt::add(&rt::method(&rt::index(&v_said_back, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said_back, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 46 /* . */))?);
        }
    }
    return Ok(V::None);
}
static SIG_check: rt::Sig = rt::Sig { name: "check", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Their line about their own person, said from the bot's side: "your mum is 71".
pub fn _your_own_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    v_line = rt::method(&rt::g(n::G_CORRECTING), "sub", &[rt::k(K + 5 /*  */).clone(), rt::strip(&rt::str(&{ let o79 = v_said.clone(); if rt::truthy(&o79) { o79 } else { rt::k(K + 5 /*  */).clone() } }))?], &[])?;
    v_found = rt::method(&rt::g(n::G_A_CLAUSE_OF_MINE), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(v_line.clone());
    }
    return Ok(rt::add(&rt::method(&rt::g(n::G_YOURS), "get", &[rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?, rt::k(K + 68 /* your */).clone()], &[])?, &rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?);
}
static SIG__your_own_clause: rt::Sig = rt::Sig { name: "_your_own_clause", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The line with the words a person writes as one word put back together.
pub fn _plain_contractions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_joined = V::Undef;
    'l81: for x80 in rt::iter(&rt::method(&rt::g(n::G_CONTRACTIONS), "items", &[], &[])?)? {
        let w82 = x80;
        let u82 = rt::unpack(&w82, 2)?;
        v_words = u82[0].clone();
        v_joined = u82[1].clone();
        v_said = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 69 /* \\b */), &rt::method(rt::k(K + 70 /* \\s+ */), "join", &[v_words.clone()], &[])?)?, rt::k(K + 69 /* \\b */))?, v_joined.clone(), v_said.clone()], &[("flags", V::Int(2))])?;
    }
    return Ok(v_said.clone());
}
static SIG__plain_contractions: rt::Sig = rt::Sig { name: "_plain_contractions", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn _names_in_capitals(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_CALLED_NAME), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["found"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    Ok(rt::add(&rt::add(rt::k(K + 71 /* called  */), &rt::method(&rt::slice(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?)?, &rt::slice(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, &V::Int(1), &V::None, &V::None)?)?)
}) }, v_said.clone()], &[])?);
}
static SIG__names_in_capitals: rt::Sig = rt::Sig { name: "_names_in_capitals", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn _claim_is_a_denial(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_claim = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_DENIAL), "match", &[rt::str(&{ let o83 = v_claim.clone(); if rt::truthy(&o83) { o83 } else { rt::k(K + 5 /*  */).clone() } })], &[])?)));
}
static SIG__claim_is_a_denial: rt::Sig = rt::Sig { name: "_claim_is_a_denial", params: &["claim"], positional: 1, vararg: false, kwarg: false };

/// Every line of theirs about that person, oldest first, and the ones said of her by pronoun.
///
/// "my mum is coeliac" then "sorry she isnt" is two lines about the mum, and the second one does
/// not say her name: the pronoun points at the person the chat last named, which is what makes
/// it the newest word on her fact.
pub fn _their_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    v_lines = V::list(vec![]);
    'l86: for x84 in rt::iter(&{ let o85 = rt::get(&v_memory, rt::k(K + 14 /* turns */))?; if rt::truthy(&o85) { o85 } else { V::list(vec![]) } })? {
        v_turn = x84;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 15 /* user */))? } else { V::None };
        if !rt::isa(&v_said, &[B::str]) {
            continue 'l86;
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 69 /* \\b */), &rt::b(B::re_escape, &[v_who.clone()], &[])?)?, rt::k(K + 72 /* s?\\b */))?, rt::lower(&v_said)?], &[])?) {
            let _ = rt::method(&v_lines, "append", &[self::_trim(&[v_said.clone(), V::Int(80)])?], &[])?;
        } else {
            if (rt::truthy(&v_lines) && rt::truthy(&rt::method(&self::_a_pronoun_for(&[v_who.clone()])?, "search", &[v_said.clone()], &[])?)) {
                let _ = rt::method(&v_lines, "append", &[self::_trim(&[v_said.clone(), V::Int(80)])?], &[])?;
            }
        }
    }
    v_kept = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 73 /* person */))?;
    if (rt::isa(&v_kept, &[B::dict]) && rt::isa(&rt::get(&v_kept, rt::k(K + 0 /* said */))?, &[B::str])) {
        let _ = rt::method(&v_lines, "append", &[self::_trim(&[rt::index(&v_kept, rt::k(K + 0 /* said */))?, V::Int(80)])?], &[])?;
    }
    return Ok(v_lines.clone());
}
static SIG__their_lines: rt::Sig = rt::Sig { name: "_their_lines", params: &["memory", "who"], positional: 2, vararg: false, kwarg: false };

/// What the store holds about a relation of theirs, or None when the ask names no one.
pub fn _about_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_what = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_who = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_quoted = V::Undef;
    v_words = V::list({ let mut l87: Vec<V> = Vec::new();
    for x88 in rt::iter(&rt::split(&v_what)?)? {
    let v_word = x88;
    l87.push(rt::method(&v_word, "strip", &[rt::k(K + 53 /* .,!? */).clone()], &[])?);
    }
l87 });
    'l90: for x89 in rt::iter(&v_words)? {
        v_word = x89;
        v_who = rt::method(&rt::lower(&v_word)?, "rstrip", &[rt::k(K + 56 /* s */).clone()], &[])?;
        if !rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_who)? {
            continue 'l90;
        }
        'l92: for x91 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
            v_entry = x91;
            if !rt::eq(&rt::method(&rt::lower(&rt::str(&{ let o93 = rt::get(&v_entry, rt::k(K + 55 /* who */))?; if rt::truthy(&o93) { o93 } else { rt::k(K + 5 /*  */).clone() } }))?, "rstrip", &[rt::k(K + 56 /* s */).clone()], &[])?, &v_who) {
                continue 'l92;
            }
            v_fact = self::_their_fact(&[v_who.clone(), v_entry.clone()])?;
            if rt::truthy(&v_fact) {
                return Ok(v_fact.clone());
            }
        }
        v_quoted = self::_line_about(&[v_memory.clone(), v_who.clone(), V::Bool(true), rt::default(n::G__line_about, 3)])?;
        if rt::truthy(&v_quoted) {
            return Ok(self::_quote(&[v_quoted.clone(), v_memory.clone()])?);
        }
        return Ok(self::_no_note(&[rt::add(rt::k(K + 66 /* your  */), &v_who)?, v_memory.clone()])?);
    }
    return Ok(V::None);
}
static SIG__about_a_person: rt::Sig = rt::Sig { name: "_about_a_person", params: &["memory", "what"], positional: 2, vararg: false, kwarg: false };

/// One fact about someone else, said with the relation in it.
pub fn _their_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_entry = a[1].clone();
    let mut v_allergies = V::Undef;
    let mut v_name = V::Undef;
    if rt::truthy(&rt::get(&v_entry, rt::k(K + 74 /* allergies */))?) {
        v_allergies = rt::index(&v_entry, rt::k(K + 74 /* allergies */))?;
        if !rt::isa(&v_allergies, &[B::list, B::tuple]) {
            v_allergies = V::list(vec![v_allergies.clone()]);
        }
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 75 /* You said your  */), &v_who)?, rt::k(K + 76 /*  is allergic to  */))?, &rt::join(rt::k(K + 77 /* ,  */), { let mut l94: Vec<V> = Vec::new();
        for x95 in rt::iter(&v_allergies)? {
        let v_item = x95;
        l94.push(rt::str(&v_item));
        }
l94 })?)?, rt::k(K + 46 /* . */))?);
    }
    if rt::truthy(&rt::get(&v_entry, rt::k(K + 78 /* diet */))?) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 75 /* You said your  */), &v_who)?, rt::k(K + 63 /*  is  */))?, &rt::str(&rt::index(&v_entry, rt::k(K + 78 /* diet */))?))?, rt::k(K + 46 /* . */))?);
    }
    if rt::truthy(&rt::get(&v_entry, rt::k(K + 79 /* no_meat */))?) {
        return Ok(rt::add(&rt::add(rt::k(K + 75 /* You said your  */), &v_who)?, rt::k(K + 80 /*  doesn't eat meat. */))?);
    }
    if rt::truthy(&rt::get(&v_entry, rt::k(K + 81 /* name */))?) {
        v_name = rt::join(rt::k(K + 11 /*   */), { let mut l96: Vec<V> = Vec::new();
        for x97 in rt::iter(&rt::split(&rt::str(&rt::index(&v_entry, rt::k(K + 81 /* name */))?))?)? {
        let v_word = x97;
        l96.push(rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?);
        }
l96 })?;
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 82 /* Your  */), &v_who)?, rt::k(K + 83 /*  is called  */))?, &v_name)?, rt::k(K + 46 /* . */))?);
    }
    if rt::truthy(&rt::get(&v_entry, rt::k(K + 84 /* condition */))?) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 75 /* You said your  */), &v_who)?, rt::k(K + 85 /*  has  */))?, &rt::str(&rt::index(&v_entry, rt::k(K + 84 /* condition */))?))?, rt::k(K + 46 /* . */))?);
    }
    return Ok(rt::k(K + 5 /*  */).clone());
}
static SIG__their_fact: rt::Sig = rt::Sig { name: "_their_fact", params: &["who", "entry"], positional: 2, vararg: false, kwarg: false };

/// A pet they ask about by its kind: "have I told you about the dog?".
pub fn _about_a_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_what = a[1].clone();
    let mut v_known = a[2].clone();
    let mut v_facts = a[3].clone();
    let mut v_kind = V::Undef;
    let mut v_family = V::Undef;
    let mut v_name = V::Undef;
    let mut v_breed = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_animal = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_MINE), "search", &[rt::add(&v_what, rt::k(K + 11 /*   */))?], &[])?) {
        return Ok(V::None);
    }
    v_kind = rt::method(&rt::g(n::G_ANIMAL), "search", &[v_what.clone()], &[])?;
    v_family = { let o98 = rt::get(&{ let o100 = v_facts.clone(); if rt::truthy(&o100) { o100 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 86 /* family */))?; if rt::truthy(&o98) { o98 } else { { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["word"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    Ok(v_word.clone())
}) } } };
    if rt::truthy(&v_kind) {
        v_name = rt::call(&v_family.clone(), &[rt::method(&rt::lower(&rt::method(&v_kind, "group", &[V::Int(0)], &[])?)?, "rstrip", &[rt::k(K + 56 /* s */).clone()], &[])?], &[])?;
    } else {
        v_breed = rt::method(&rt::g(crate::understanding::breeds::n::G_BREED_RE), "search", &[v_what.clone()], &[])?;
        v_name = if rt::truthy(&v_breed) { rt::method(&rt::g(crate::understanding::breeds::n::G_BREED_KIND), "get", &[crate::understanding::breeds::the_breed_named(&[rt::method(&v_breed, "group", &[V::Int(0)], &[])?])?, rt::k(K + 5 /*  */).clone()], &[])? } else { rt::k(K + 5 /*  */).clone() };
        if !rt::truthy(&v_name) {
            return Ok(V::None);
        }
    }
    v_pets = V::list({ let mut l101: Vec<V> = Vec::new();
    for x102 in rt::iter(&{ let o103 = rt::get(&v_known, rt::k(K + 87 /* pets */))?; if rt::truthy(&o103) { o103 } else { V::list(vec![]) } })? {
    let v_pet = x102;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l101.push(v_pet.clone());
    }
l101 });
    if !rt::truthy(&v_pets) {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 88), &v_name)? {
        return Ok(self::_the_pets(&[v_memory.clone(), v_pets.clone(), v_facts.clone()])?);
    }
    v_mine = V::list({ let mut l104: Vec<V> = Vec::new();
    for x105 in rt::iter(&v_pets)? {
    let v_pet = x105;
    if !rt::eq(&rt::call(&v_family.clone(), &[rt::method(&rt::lower(&rt::str(&{ let o106 = rt::get(&v_pet, rt::k(K + 89 /* animal */))?; if rt::truthy(&o106) { o106 } else { rt::k(K + 5 /*  */).clone() } }))?, "rstrip", &[rt::k(K + 56 /* s */).clone()], &[])?], &[])?, &v_name) { continue; }
    l104.push(v_pet.clone());
    }
l104 });
    if !rt::truthy(&v_mine) {
        return Ok(self::_no_note(&[rt::add(rt::k(K + 90 /* a  */), &v_name)?, v_memory.clone()])?);
    }
    v_said = rt::call(&{ let o107 = rt::get(&{ let o109 = v_facts.clone(); if rt::truthy(&o109) { o109 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 87 /* pets */))?; if rt::truthy(&o107) { o107 } else { { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "animal"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_animal = a[1].clone();
    Ok(rt::k(K + 5 /*  */).clone())
}) } } }, &[v_memory.clone(), v_name.clone()], &[])?;
    if (rt::truthy(&v_said) && { let mut r110 = false;
    'g110: for x111 in rt::iter(&v_mine)? {
    let v_pet = x111;
    if rt::truthy(&rt::get(&v_pet, rt::k(K + 81 /* name */))?) { r110 = true; break 'g110; }
    }
r110 }) {
        return Ok(v_said.clone());
    }
    v_pet = rt::index(&v_mine, &V::Int(-1))?;
    v_animal = rt::str(&{ let o112 = rt::get(&v_pet, rt::k(K + 89 /* animal */))?; if rt::truthy(&o112) { o112 } else { v_name.clone() } });
    if rt::truthy(&rt::get(&v_pet, rt::k(K + 91 /* coming */))?) {
        return Ok(rt::add(&rt::add(rt::k(K + 92 /* You're getting  */), &self::_many(&[v_pet.clone()])?)?, rt::k(K + 46 /* . */))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 93 /* You've got  */), &self::_many(&[v_pet.clone()])?)?, rt::k(K + 46 /* . */))?);
}
static SIG__about_a_pet: rt::Sig = rt::Sig { name: "_about_a_pet", params: &["memory", "what", "known", "facts"], positional: 4, vararg: false, kwarg: false };

/// All the pets the store holds, in the store's own sentence when they are one kind.
pub fn _the_pets(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_pets = a[1].clone();
    let mut v_facts = a[2].clone();
    let mut v_here = V::Undef;
    let mut v_coming = V::Undef;
    let mut v_said = V::Undef;
    let mut v_owed = V::Undef;
    let mut v_parts = V::Undef;
    v_here = V::list({ let mut l113: Vec<V> = Vec::new();
    for x114 in rt::iter(&v_pets)? {
    let v_pet = x114;
    if !!rt::truthy(&rt::get(&v_pet, rt::k(K + 91 /* coming */))?) { continue; }
    l113.push(v_pet.clone());
    }
l113 });
    v_coming = V::list({ let mut l115: Vec<V> = Vec::new();
    for x116 in rt::iter(&v_pets)? {
    let v_pet = x116;
    if !rt::truthy(&rt::get(&v_pet, rt::k(K + 91 /* coming */))?) { continue; }
    l115.push(v_pet.clone());
    }
l115 });
    v_said = self::_the_pets_here(&[v_memory.clone(), v_here.clone(), v_facts.clone()])?;
    v_owed = self::_the_pets_here(&[v_memory.clone(), v_coming.clone(), v_facts.clone()])?;
    if rt::truthy(&v_owed) {
        v_owed = rt::method(&v_owed, "replace", &[rt::k(K + 93 /* You've got  */).clone(), rt::k(K + 92 /* You're getting  */).clone(), V::Int(1)], &[])?;
    }
    v_parts = V::list({ let mut l117: Vec<V> = Vec::new();
    for x118 in rt::iter(&V::tuple(vec![v_said.clone(), v_owed.clone()]))? {
    let v_one = x118;
    if !rt::truthy(&v_one) { continue; }
    l117.push(v_one.clone());
    }
l117 });
    return Ok({ let o119 = rt::method(rt::k(K + 11 /*   */), "join", &[v_parts.clone()], &[])?; if rt::truthy(&o119) { o119 } else { V::None } });
}
static SIG__the_pets: rt::Sig = rt::Sig { name: "_the_pets", params: &["memory", "pets", "facts"], positional: 3, vararg: false, kwarg: false };

pub fn _the_pets_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_pets = a[1].clone();
    let mut v_facts = a[2].clone();
    let mut v_family = V::Undef;
    let mut v_kinds = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_said = V::Undef;
    v_family = { let o120 = rt::get(&{ let o122 = v_facts.clone(); if rt::truthy(&o122) { o122 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 86 /* family */))?; if rt::truthy(&o120) { o120 } else { { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["word"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    Ok(v_word.clone())
}) } } };
    v_kinds = V::list(vec![]);
    'l124: for x123 in rt::iter(&v_pets)? {
        v_pet = x123;
        v_animal = rt::call(&v_family.clone(), &[rt::method(&rt::lower(&rt::str(&{ let o125 = rt::get(&v_pet, rt::k(K + 89 /* animal */))?; if rt::truthy(&o125) { o125 } else { rt::k(K + 5 /*  */).clone() } }))?, "rstrip", &[rt::k(K + 56 /* s */).clone()], &[])?], &[])?;
        if (rt::truthy(&v_animal) && !rt::contains(&v_kinds, &v_animal)?) {
            let _ = rt::method(&v_kinds, "append", &[v_animal.clone()], &[])?;
        }
    }
    if rt::eq(&V::int(rt::len(&v_kinds)?), &V::Int(1)) {
        v_said = rt::call(&{ let o126 = rt::get(&{ let o128 = v_facts.clone(); if rt::truthy(&o128) { o128 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 87 /* pets */))?; if rt::truthy(&o126) { o126 } else { { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "animal"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_memory = a[0].clone();
        let mut v_animal = a[1].clone();
        Ok(rt::k(K + 5 /*  */).clone())
}) } } }, &[v_memory.clone(), rt::index(&v_kinds, &V::Int(0))?], &[])?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    v_said = V::list({ let mut l129: Vec<V> = Vec::new();
    for x130 in rt::iter(&v_kinds)? {
    let v_kind = x130;
    l129.push(self::_many(&[rt::index(&V::list({ let mut l131: Vec<V> = Vec::new();
    for x132 in rt::iter(&v_pets)? {
    let v_pet = x132;
    if !rt::contains(&V::tuple(vec![v_kind.clone(), rt::add(&v_kind, rt::k(K + 56 /* s */))?]), &rt::method(&rt::lower(&rt::str(&{ let o133 = rt::get(&v_pet, rt::k(K + 89 /* animal */))?; if rt::truthy(&o133) { o133 } else { rt::k(K + 5 /*  */).clone() } }))?, "rstrip", &[rt::k(K + 56 /* s */).clone()], &[])?)? { continue; }
    l131.push(v_pet.clone());
    }
l131 }), &V::Int(-1))?])?);
    }
l129 });
    v_said = V::list({ let mut l134: Vec<V> = Vec::new();
    for x135 in rt::iter(&v_said)? {
    let v_one = x135;
    if !rt::truthy(&v_one) { continue; }
    l134.push(v_one.clone());
    }
l134 });
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if rt::eq(&V::int(rt::len(&v_said)?), &V::Int(1)) {
        return Ok(rt::add(&rt::add(rt::k(K + 93 /* You've got  */), &rt::index(&v_said, &V::Int(0))?)?, rt::k(K + 46 /* . */))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 93 /* You've got  */), &rt::method(rt::k(K + 77 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?)?, rt::k(K + 94 /*  and  */))?, &rt::index(&v_said, &V::Int(-1))?)?, rt::k(K + 46 /* . */))?);
}
static SIG__the_pets_here: rt::Sig = rt::Sig { name: "_the_pets_here", params: &["memory", "pets", "facts"], positional: 3, vararg: false, kwarg: false };

pub fn _a(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::add(&if rt::contains(rt::k(K + 95 /* aeiou */), &rt::lower(&rt::slice(&rt::str(&v_word), &V::None, &V::Int(1), &V::None)?)?)? { rt::k(K + 96 /* an  */).clone() } else { rt::k(K + 90 /* a  */).clone() }, &rt::str(&v_word))?);
}
static SIG__a: rt::Sig = rt::Sig { name: "_a", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// A pet said with its name or its count: "a cat called Milo", "two cats", "a dog".
pub fn _many(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pet = a[0].clone();
    let mut v_kind = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_many = V::Undef;
    let mut v_name = V::Undef;
    let mut v_count = V::Undef;
    v_kind = rt::str(&{ let o136 = rt::get(&v_pet, rt::k(K + 89 /* animal */))?; if rt::truthy(&o136) { o136 } else { rt::k(K + 97 /* pet */).clone() } });
    v_animal = if rt::truthy(&rt::get(&v_pet, rt::k(K + 98 /* breed_of_one */))?) { v_kind.clone() } else { rt::str(&{ let o137 = rt::get(&v_pet, rt::k(K + 99 /* breed */))?; if rt::truthy(&o137) { o137 } else { v_kind.clone() } }) };
    v_many = if rt::truthy(&rt::method(&v_kind, "endswith", &[rt::k(K + 100).clone()], &[])?) { v_kind.clone() } else { rt::add(&v_kind, rt::k(K + 56 /* s */))? };
    if rt::truthy(&rt::get(&v_pet, rt::k(K + 81 /* name */))?) {
        v_name = rt::str(&rt::index(&v_pet, rt::k(K + 81 /* name */))?);
        return Ok(rt::add(&rt::add(&rt::add(&self::_a(&[v_animal.clone()])?, rt::k(K + 101 /*  called  */))?, &rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?)?, &rt::slice(&v_name, &V::Int(1), &V::None, &V::None)?)?);
    }
    let r138: Result<(), rt::Exc> = 't138: {
        v_count = rt::tr!('t138, rt::b(B::int, &[{ let o139 = rt::tr!('t138, rt::get(&v_pet, rt::k(K + 102 /* count */))); if rt::truthy(&o139) { o139 } else { V::Int(1) } }], &[]));
        Ok(())
    };
    if let Err(e138) = r138 {
        if e138.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
            v_count = V::Int(1);
        } else
        {
        return Err(e138);
        }
    }
    if rt::gt(&v_count, &V::Int(1))? {
        return Ok(rt::add(&rt::add(&rt::method(&rt::g(n::G_COUNT_WORDS), "get", &[v_count.clone(), rt::str(&v_count)], &[])?, rt::k(K + 11 /*   */))?, &v_many)?);
    }
    return Ok(self::_a(&[v_animal.clone()])?);
}
static SIG__many: rt::Sig = rt::Sig { name: "_many", params: &["pet"], positional: 1, vararg: false, kwarg: false };

/// The last line of theirs that states something, or "" when the chat is all questions.
///
/// `a_question_ok` is the last resort for a chat that holds nothing but an ask: it is still what
/// they said, and it is said as the question it was rather than denied.
pub fn _the_newest_stated_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_skip = a[1].clone();
    let mut v_a_question_ok = a[2].clone();
    let mut v_asked = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_asked = self::_flat(&[v_skip.clone()])?;
    'l142: for x140 in rt::iter(&rt::b(B::reversed, &[{ let o141 = rt::get(&v_memory, rt::k(K + 14 /* turns */))?; if rt::truthy(&o141) { o141 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x140;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 15 /* user */))? } else { V::None };
        if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?)) {
            continue 'l142;
        }
        if rt::eq(&self::_flat(&[v_said.clone()])?, &v_asked) {
            continue 'l142;
        }
        if (!rt::truthy(&v_a_question_ok) && (rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 103 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKS), "match", &[v_said.clone()], &[])?))) {
            continue 'l142;
        }
        if rt::truthy(&self::_a_claim_about_the_chat(&[v_said.clone()])?) {
            continue 'l142;
        }
        return Ok(rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&v_said)?], &[])?);
    }
    return Ok(rt::k(K + 5 /*  */).clone());
}
static SIG__the_newest_stated_line: rt::Sig = rt::Sig { name: "_the_newest_stated_line", params: &["memory", "skip", "a_question_ok"], positional: 3, vararg: false, kwarg: false };

/// The proof for a claim that names the chat rather than a thing ("i said that already").
pub fn _a_claim_that_points(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::str(&{ let o143 = v_text.clone(); if rt::truthy(&o143) { o143 } else { rt::k(K + 5 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_POINTING_SAID), "match", &[v_line.clone()], &[])?) {
        return Ok(self::_the_proof_they_asked_for(&[rt::k(K + 5 /*  */).clone(), v_text.clone(), v_memory.clone()])?);
    }
    v_match = { let o144 = rt::method(&rt::g(n::G_CLAIMED_ABOUT), "match", &[v_line.clone()], &[])?; if rt::truthy(&o144) { o144 } else { rt::method(&rt::g(n::G_A_CLAIM_WITHOUT_YOU), "match", &[v_line.clone()], &[])? } };
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_said = rt::method(&rt::method(&rt::g(n::G_A_TRAILING_TIME), "sub", &[rt::k(K + 5 /*  */).clone(), rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[rt::k(K + 12 /* what */).clone()], &[])?)?], &[])?], &[])?, "strip", &[rt::k(K + 13 /*  .,! */).clone()], &[])?;
    if (rt::truthy(&v_said) && !rt::contains(&rt::g(n::G_POINTING), &rt::lower(&v_said)?)?) {
        return Ok(V::None);
    }
    return Ok(self::_the_proof_they_asked_for(&[v_said.clone(), v_text.clone(), v_memory.clone()])?);
}
static SIG__a_claim_that_points: rt::Sig = rt::Sig { name: "_a_claim_that_points", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line they are asking for, when the claim points at the chat instead of naming a thing.
///
/// "i told you already", "i mentioned it before" name no thing at all: they point at the thread
/// and ask whether it was kept. Read as the thing themselves, the store denied a note of the word
/// "already" ("I haven't kept a note of already - tell me and I'll remember it.") while it held
/// the boiler the whole time. What was told is the newest line of theirs about the thing the chat
/// is on, said back as the proof they are asking for.
pub fn _the_proof_they_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_told_about = V::Undef;
    let mut v_quoted = V::Undef;
    let mut v_asked_line = V::Undef;
    v_said = rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::str(&{ let o145 = v_named.clone(); if rt::truthy(&o145) { o145 } else { rt::k(K + 5 /*  */).clone() } }))?], &[])?;
    if (rt::truthy(&v_said) && !rt::truthy(&rt::method(&rt::g(n::G_ONLY_A_POINTING_TIME), "match", &[rt::strip(&rt::method(&rt::g(n::G_POINTING_TAIL), "sub", &[rt::k(K + 5 /*  */).clone(), v_said.clone()], &[])?)?], &[])?)) {
        return Ok(V::None);
    }
    v_told_about = self::_the_thing_the_chat_is_on(&[v_memory.clone()])?;
    v_quoted = if rt::truthy(&v_told_about) { self::_line_about(&[v_memory.clone(), v_told_about.clone(), V::Bool(false), v_text.clone()])? } else { rt::k(K + 5 /*  */).clone() };
    if !rt::truthy(&v_quoted) {
        v_quoted = self::_the_newest_stated_line(&[v_memory.clone(), v_text.clone(), V::Bool(false)])?;
    }
    if !rt::truthy(&v_quoted) {
        v_asked_line = self::_the_newest_stated_line(&[v_memory.clone(), v_text.clone(), V::Bool(true)])?;
        if !rt::truthy(&v_asked_line) {
            return Ok(V::None);
        }
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 104 /* All I have from you so far is \" */), &v_asked_line)?, rt::k(K + 105 /* \" — tell me the rest and I'll keep it. */))?, rt::add(&rt::add(rt::k(K + 106 /* What I have is \" */), &v_asked_line)?, rt::k(K + 107 /* \". Say it in your own words and it is in. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 108 /* You did — \" */), &v_quoted)?, rt::k(K + 109 /* \" is what I kept. */))?, rt::add(&rt::add(rt::k(K + 110 /* \" */), &v_quoted)?, rt::k(K + 111 /* \" — that one I have. */))?, rt::add(&rt::add(rt::k(K + 112 /* I have it: \" */), &v_quoted)?, rt::k(K + 113 /* \". */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__the_proof_they_asked_for: rt::Sig = rt::Sig { name: "_the_proof_they_asked_for", params: &["named", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// The last line of theirs about the thing, trimmed, or "" when they never said one.
///
/// `whole_words` matches the thing as a word ("son" is not in "song"), which a relation needs:
/// the word is short and sits inside other words all the time.
pub fn _line_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_what = a[1].clone();
    let mut v_whole_words = a[2].clone();
    let mut v_skip = a[3].clone();
    let mut v_words = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    v_words = V::list({ let mut l146: Vec<V> = Vec::new();
    for x147 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 52 /* [\\s,]+ */).clone(), rt::lower(&v_what)?], &[])?)? {
    let v_word = x147;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { continue; }
    l146.push(v_word.clone());
    }
l146 });
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 5 /*  */).clone());
    }
    v_asked = self::_flat(&[v_skip.clone()])?;
    'l150: for x148 in rt::iter(&rt::b(B::reversed, &[{ let o149 = rt::get(&v_memory, rt::k(K + 14 /* turns */))?; if rt::truthy(&o149) { o149 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x148;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 15 /* user */))? } else { V::None };
        if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?)) {
            continue 'l150;
        }
        if rt::eq(&self::_flat(&[v_said.clone()])?, &v_asked) {
            continue 'l150;
        }
        if (rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 103 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKS), "match", &[v_said.clone()], &[])?)) {
            continue 'l150;
        }
        if (rt::truthy(&self::_a_claim_about_the_chat(&[v_said.clone()])?) && !rt::truthy(&self::_a_clause_is_named(&[v_said.clone()])?)) {
            continue 'l150;
        }
        if rt::eq_str(&crate::memory::recall::ask(&[v_said.clone(), V::Bool(false)])?, "me") {
            continue 'l150;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_TOLD_ABOUT), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CLAIMS_TOLD), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_REMEMBERED), "match", &[v_said.clone()], &[])?)) {
            continue 'l150;
        }
        v_low = rt::lower(&v_said)?;
        if rt::truthy(&v_whole_words) {
            if { let mut r151 = false;
            'g151: for x152 in rt::iter(&v_words)? {
            let v_word = x152;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 69 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 72 /* s?\\b */))?, v_low.clone()], &[])?) { r151 = true; break 'g151; }
            }
r151 } {
                return Ok(self::_trim(&[v_said.clone(), V::Int(100)])?);
            }
        } else {
            if { let mut r153 = false;
            'g153: for x154 in rt::iter(&v_words)? {
            let v_word = x154;
            if rt::contains(&v_low, &v_word)? { r153 = true; break 'g153; }
            }
r153 } {
                return Ok(self::_trim(&[v_said.clone(), V::Int(100)])?);
            }
        }
    }
    return Ok(rt::k(K + 5 /*  */).clone());
}
static SIG__line_about: rt::Sig = rt::Sig { name: "_line_about", params: &["memory", "what", "whole_words", "skip"], positional: 4, vararg: false, kwarg: false };

/// The last line of theirs about going somewhere, trimmed, or "".
pub fn _a_trip_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    'l157: for x155 in rt::iter(&rt::b(B::reversed, &[{ let o156 = rt::get(&v_memory, rt::k(K + 14 /* turns */))?; if rt::truthy(&o156) { o156 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x155;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 15 /* user */))? } else { V::None };
        if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?) || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 103 /* ? */).clone()], &[])?)) {
            continue 'l157;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_TRIP), "search", &[v_said.clone()], &[])?) {
            return Ok(self::_trim(&[v_said.clone(), V::Int(100)])?);
        }
    }
    return Ok(rt::k(K + 5 /*  */).clone());
}
static SIG__a_trip_line: rt::Sig = rt::Sig { name: "_a_trip_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(rt::method(&rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o158 = v_line.clone(); if rt::truthy(&o158) { o158 } else { rt::k(K + 5 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 13 /*  .,! */).clone()], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// "your mum isn't coeliac": the fact said the other way round, with the relation named.
pub fn _the_denial(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_verb = a[1].clone();
    let mut v_pred = a[2].clone();
    let mut v_word = V::Undef;
    v_word = rt::method(&{ let mut d159 = rt::Dict::default();
rt::dict_put(&mut d159, rt::k(K + 10 /* is */).clone(), rt::k(K + 115 /* isn't */).clone())?;
rt::dict_put(&mut d159, rt::k(K + 116 /* was */).clone(), rt::k(K + 117 /* wasn't */).clone())?;
rt::dict_put(&mut d159, rt::k(K + 118 /* are */).clone(), rt::k(K + 119 /* aren't */).clone())?;
rt::dict_put(&mut d159, rt::k(K + 120 /* does */).clone(), rt::k(K + 121 /* doesn't */).clone())?;
rt::dict_put(&mut d159, rt::k(K + 122 /* did */).clone(), rt::k(K + 123 /* didn't */).clone())?;
rt::dict_put(&mut d159, rt::k(K + 124 /* has */).clone(), rt::k(K + 125 /* hasn't */).clone())?;
V::dict(d159) }, "get", &[v_verb.clone(), rt::k(K + 115 /* isn't */).clone()], &[])?;
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 66 /* your  */), &v_who)?, rt::k(K + 11 /*   */))?, &v_word)?, rt::k(K + 11 /*   */))?, &rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::str(&{ let o160 = v_pred.clone(); if rt::truthy(&o160) { o160 } else { rt::k(K + 5 /*  */).clone() } }))?], &[])?)?);
}
static SIG__the_denial: rt::Sig = rt::Sig { name: "_the_denial", params: &["who", "verb", "pred"], positional: 3, vararg: false, kwarg: false };

/// The pronouns that can point at that person: "she" for a mum, and "they" for anybody.
pub fn _a_pronoun_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_fits = V::Undef;
    v_word = rt::lower(&rt::strip(&rt::str(&{ let o161 = v_who.clone(); if rt::truthy(&o161) { o161 } else { rt::k(K + 5 /*  */).clone() } }))?)?;
    v_fits = V::list(vec![rt::k(K + 126 /* they */).clone()]);
    if rt::contains(&rt::g(crate::memory::facts::n::G_SHE), &v_word)? {
        let _ = rt::method(&v_fits, "append", &[rt::k(K + 127 /* she */).clone()], &[])?;
    }
    if rt::contains(&rt::g(crate::memory::facts::n::G_HE), &v_word)? {
        let _ = rt::method(&v_fits, "append", &[rt::k(K + 128 /* he */).clone()], &[])?;
    }
    return Ok(rt::b(B::re_compile, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 129 /* ^\\W*(?: */), &rt::g(n::G_CORRECTION_WORDS))?, rt::k(K + 130 /* \\b[,.!;:]?\\s*){0,2}(?: */))?, &rt::method(rt::k(K + 131 /* | */), "join", &[v_fits.clone()], &[])?)?, rt::k(K + 132 /* )(?:'s|s)?\\s+\\S */))?, V::Int(2)], &[])?);
}
static SIG__a_pronoun_for: rt::Sig = rt::Sig { name: "_a_pronoun_for", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// Their line as a quote: one line, short enough to read inside a reply.
pub fn _trim(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_limit = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_cut = V::Undef;
    v_text = rt::method(&rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::str(&{ let o162 = v_line.clone(); if rt::truthy(&o162) { o162 } else { rt::k(K + 5 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 13 /*  .,! */).clone()], &[])?;
    if rt::gt(&V::int(rt::len(&v_text)?), &v_limit)? {
        v_cut = rt::index(&rt::method(&rt::slice(&v_text, &V::None, &v_limit, &V::None)?, "rsplit", &[rt::k(K + 11 /*   */).clone(), V::Int(1)], &[])?, &V::Int(0))?;
        v_text = rt::add(&v_cut, rt::k(K + 133 /* … */))?;
    }
    return Ok(v_text.clone());
}
static SIG__trim: rt::Sig = rt::Sig { name: "_trim", params: &["line", "limit"], positional: 2, vararg: false, kwarg: false };

/// A word without its endings, so "savings", "saving" and "save" are one thing to match on.
///
/// The endings come off one after another, because English stacks them: "savings" is "save" with
/// "ing" and then "s" on it, and one pass left "saving" beside "save".
pub fn _stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v__ = V::Undef;
    let mut v_ending = V::Undef;
    v_word = rt::b(B::re_sub, &[rt::k(K + 134 /* [^a-z] */).clone(), rt::k(K + 5 /*  */).clone(), rt::lower(&rt::str(&{ let o163 = v_word.clone(); if rt::truthy(&o163) { o163 } else { rt::k(K + 5 /*  */).clone() } }))?], &[])?;
    'l165: for x164 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v__ = x164;
        let mut else167 = true;
        'l167: for x166 in rt::iter(rt::k(K + 135))? {
            v_ending = x166;
            if (rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_ending)?), &V::Int(2))?)? && rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?)) {
                v_word = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?;
                else167 = false;
                break 'l167;
            }
        }
        if else167 {
            break 'l165;
        }
    }
    return Ok(v_word.clone());
}
static SIG__stem: rt::Sig = rt::Sig { name: "_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Every word of a kept fact, so a plan or a list of allergies can be searched for one.
pub fn _kept_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_into = a[1].clone();
    let mut v_item = V::Undef;
    v_into = if rt::is_none(&v_into) { rt::b(B::set, &[], &[])? } else { v_into.clone() };
    if rt::isa(&v_value, &[B::str]) {
        let _ = rt::method(&v_into, "update", &[rt::generator({ let mut l168: Vec<V> = Vec::new();
        for x169 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 136 /* [^a-z]+ */).clone(), rt::lower(&v_value)?], &[])?)? {
        let v_word = x169;
        if !rt::truthy(&v_word) { continue; }
        l168.push(v_word.clone());
        }
l168 })], &[])?;
    } else {
        if rt::isa(&v_value, &[B::dict]) {
            'l171: for x170 in rt::iter(&rt::method(&v_value, "values", &[], &[])?)? {
                v_item = x170;
                let _ = self::_kept_words(&[v_item.clone(), v_into.clone()])?;
            }
        } else {
            if rt::isa(&v_value, &[B::list, B::tuple, B::set]) {
                'l173: for x172 in rt::iter(&v_value)? {
                    v_item = x172;
                    let _ = self::_kept_words(&[v_item.clone(), v_into.clone()])?;
                }
            }
        }
    }
    return Ok(v_into.clone());
}
static SIG__kept_words: rt::Sig = rt::Sig { name: "_kept_words", params: &["value", "into"], positional: 2, vararg: false, kwarg: false };

/// The fact the ask names by one of its words, said the store's way, or None.
pub fn _the_fact_that_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_what = a[1].clone();
    let mut v_known = a[2].clone();
    let mut v_facts = a[3].clone();
    let mut v_stems = V::Undef;
    let mut v_key = V::Undef;
    let mut v_reader = V::Undef;
    let mut v_value = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&v_facts) {
        return Ok(V::None);
    }
    v_stems = V::set({ let mut t174 = rt::Set::default();
    for x175 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 137 /* [^a-zA-Z]+ */).clone(), rt::str(&{ let o176 = v_what.clone(); if rt::truthy(&o176) { o176 } else { rt::k(K + 5 /*  */).clone() } })], &[])?)? {
    let v_word = x175;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { continue; }
    let y174 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t174, y174)?;
    }
t174 });
    let _ = rt::method(&v_stems, "discard", &[rt::k(K + 5 /*  */).clone()], &[])?;
    if !rt::truthy(&v_stems) {
        return Ok(V::None);
    }
    'l178: for x177 in rt::iter(&rt::g(n::G_THE_KINDS_KEPT))? {
        v_key = x177;
        v_reader = rt::get(&v_facts, &v_key)?;
        v_value = rt::get(&v_known, &v_key)?;
        if (!rt::truthy(&v_reader) || !rt::truthy(&v_value)) {
            continue 'l178;
        }
        v_kept = V::set({ let mut t179 = rt::Set::default();
        for x180 in rt::iter(&self::_kept_words(&[v_value.clone(), V::None])?)? {
        let v_word = x180;
        let y179 = self::_stem(&[v_word.clone()])?;
        rt::set_put(&mut t179, y179)?;
        }
t179 });
        if !rt::meets(&v_stems, &v_kept)? {
            continue 'l178;
        }
        v_said = rt::call(&v_reader.clone(), &[v_memory.clone()], &[])?;
        if (rt::truthy(&v_said) && !rt::truthy(&rt::method(&rt::g(n::G_NOTHING_SAID), "match", &[v_said.clone()], &[])?)) {
            return Ok(v_said.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_fact_that_names: rt::Sig = rt::Sig { name: "_the_fact_that_names", params: &["memory", "what", "known", "facts"], positional: 4, vararg: false, kwarg: false };

/// "plans" and "plan" are the same kind of fact, and so are "jobs" and "job".
pub fn _the_kind_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_candidate = V::Undef;
    let mut v_key = V::Undef;
    v_word = rt::lower(&rt::method(&rt::str(&{ let o181 = v_word.clone(); if rt::truthy(&o181) { o181 } else { rt::k(K + 5 /*  */).clone() } }), "strip", &[rt::k(K + 53 /* .,!? */).clone()], &[])?)?;
    'l183: for x182 in rt::iter(&V::tuple(vec![v_word.clone(), rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 138 /* es */).clone()], &[])?) { rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)? } else { v_word.clone() }]))? {
        v_candidate = x182;
        v_key = rt::get(&rt::g(n::G_A_KIND), &v_candidate)?;
        if rt::truthy(&v_key) {
            return Ok(v_key.clone());
        }
    }
    return Ok(rt::k(K + 5 /*  */).clone());
}
static SIG__the_kind_of: rt::Sig = rt::Sig { name: "_the_kind_of", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when every word of the thing asked about names a kind of fact ("my name", "the money").
pub fn _names_only_a_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_what = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l184: Vec<V> = Vec::new();
    for x185 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 52 /* [\\s,]+ */).clone(), rt::lower(&rt::str(&{ let o186 = v_what.clone(); if rt::truthy(&o186) { o186 } else { rt::k(K + 5 /*  */).clone() } }))?], &[])?)? {
    let v_word = x185;
    if !rt::truthy(&v_word) { continue; }
    l184.push(rt::method(&v_word, "strip", &[rt::k(K + 53 /* .,!? */).clone()], &[])?);
    }
l184 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r189 = true;
    'g189: for x190 in rt::iter(&v_words)? {
    let v_word = x190;
    if !rt::truthy(&self::_the_kind_of(&[v_word.clone()])?) { r189 = false; break 'g189; }
    }
r189 })));
}
static SIG__names_only_a_kind: rt::Sig = rt::Sig { name: "_names_only_a_kind", params: &["what"], positional: 1, vararg: false, kwarg: false };

/// The fact a kind-naming ask asks about: "have i told you about the trip" -> the plan.
///
/// The sentence is the store's own ("You're Sam." for the name, "You told me you're allergic to
/// peanuts." for the allergy), handed in as `facts`: a kind of ask should not be a second set of
/// sentences for the same fact, or the two answers drift apart and one of them reads like a form.
pub fn _the_fact_of_that_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_what = a[1].clone();
    let mut v_known = a[2].clone();
    let mut v_facts = a[3].clone();
    let mut v_word = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_place = V::Undef;
    let mut v_said = V::Undef;
    let mut v_values = V::Undef;
    'l192: for x191 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 52 /* [\\s,]+ */).clone(), rt::lower(&v_what)?], &[])?)? {
        v_word = x191;
        v_key = self::_the_kind_of(&[v_word.clone()])?;
        if !rt::truthy(&v_key) {
            continue 'l192;
        }
        v_value = rt::get(&v_known, &v_key)?;
        if !rt::truthy(&v_value) {
            if rt::eq_str(&v_key, "plan") {
                'l197: for x193 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l194: Vec<V> = Vec::new();
                for x195 in rt::iter(&{ let o196 = rt::get(&v_known, rt::k(K + 26 /* places */))?; if rt::truthy(&o196) { o196 } else { V::list(vec![]) } })? {
                let v_p = x195;
                if !rt::isa(&v_p, &[B::str]) { continue; }
                l194.push(v_p.clone());
                }
l194 })], &[])?)? {
                    v_place = x193;
                    v_said = self::_line_about(&[v_memory.clone(), v_place.clone(), V::Bool(false), rt::default(n::G__line_about, 3)])?;
                    if rt::truthy(&v_said) {
                        return Ok(self::_quote(&[v_said.clone(), v_memory.clone()])?);
                    }
                }
                v_said = self::_a_trip_line(&[v_memory.clone()])?;
                if rt::truthy(&v_said) {
                    return Ok(self::_quote(&[v_said.clone(), v_memory.clone()])?);
                }
            }
            return Ok(rt::k(K + 5 /*  */).clone());
        }
        v_said = rt::call(&{ let o198 = rt::get(&{ let o200 = v_facts.clone(); if rt::truthy(&o200) { o200 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o198) { o198 } else { { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_memory = a[0].clone();
        Ok(rt::k(K + 5 /*  */).clone())
}) } } }, &[v_memory.clone()], &[])?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
        if rt::eq_str(&v_key, "plan") {
            return Ok(rt::add(&rt::add(rt::k(K + 140 /* You said: \" */), &self::_trim(&[v_value.clone(), V::Int(100)])?)?, rt::k(K + 110 /* \" */))?);
        }
        v_values = if rt::isa(&v_value, &[B::list]) { v_value.clone() } else { V::list(vec![v_value.clone()]) };
        return Ok(rt::add(&rt::add(rt::k(K + 141 /* You told me:  */), &rt::join(rt::k(K + 77 /* ,  */), { let mut l201: Vec<V> = Vec::new();
        for x202 in rt::iter(&v_values)? {
        let v_v = x202;
        l201.push(rt::str(&v_v));
        }
l201 })?)?, rt::k(K + 46 /* . */))?);
    }
    return Ok(rt::k(K + 5 /*  */).clone());
}
static SIG__the_fact_of_that_kind: rt::Sig = rt::Sig { name: "_the_fact_of_that_kind", params: &["memory", "what", "known", "facts"], positional: 4, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_breed_words, rt::import_from(crate::understanding::ID, "breeds")?);
    rt::gset(n::G_history, rt::import_from(crate::memory::ID, "history")?);
    rt::gset(n::G_others, rt::import_from(crate::memory::ID, "others")?);
    rt::gset(n::G_user, rt::import_from(crate::memory::ID, "user")?);
    rt::gset(n::G_say_it_back, rt::import_from(crate::memory::ID, "you")?);
    rt::gset(n::G_extract, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_recall, rt::import_from(crate::memory::ID, "recall")?);
    rt::gset(n::G_TOLD_ABOUT, rt::pattern(rt::k(K + 142), &V::Int(2))?);
    rt::gset(n::G_KNOW_ABOUT, rt::pattern(rt::k(K + 143), &V::Int(2))?);
    rt::gset(n::G_A_STATEMENT, rt::pattern(rt::k(K + 144), &V::Int(2))?);
    rt::gset(n::G_NOTHING_NAMED, rt::pattern(rt::k(K + 145 /* ^what\\s+(?:i|we)\\s+(?:told|said)(?:\\s+(?:you|u|me))?\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_POINTING, rt::b(B::frozenset, &[rt::split(rt::k(K + 146 /* me it that this them us anything something everything */))?], &[])?);
    rt::gset(n::G_IN_QUESTION, rt::k(K + 147).clone());
    rt::gset(n::G_A_KIND, rt::k(K + 148).clone());
    rt::gset(n::G_RELATION_WORDS, rt::method(rt::k(K + 131 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(crate::memory::facts::n::G_RELATIONS, "RELATIONS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G_CHECK_OF_SOMEONE, rt::pattern(&rt::add(&rt::add(rt::k(K + 149 /* ^\\W*(?:is|are|was|were|does|do|did)\\s+(?:my|our|your)\\s+(?: */), &rt::g_checked(n::G_RELATION_WORDS, "RELATION_WORDS")?)?, rt::k(K + 150 /* )(?:'s|s)?\\s+(?P<claim>[^?.!]{1,44})\\s*[?.!]*$ */))?, &V::Int(2))?);
    rt::gset(n::G_CORRECTION_WORDS, rt::k(K + 151).clone());
    rt::gset(n::G_CORRECTING, rt::pattern(&rt::add(&rt::add(rt::k(K + 129 /* ^\\W*(?: */), &rt::g_checked(n::G_CORRECTION_WORDS, "CORRECTION_WORDS")?)?, rt::k(K + 152 /* \\b[,.!;:]?\\s*){1,2} */))?, &V::Int(2))?);
    rt::gset(n::G_SAID_OF_SOMEONE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 129 /* ^\\W*(?: */), &rt::g_checked(n::G_CORRECTION_WORDS, "CORRECTION_WORDS")?)?, rt::k(K + 153 /* \\b[,.!;:]?\\s*){0,2}(?:my|our)\\s+(?P<who> */))?, &rt::g_checked(n::G_RELATION_WORDS, "RELATION_WORDS")?)?, rt::k(K + 154))?, &V::Int(2))?);
    rt::gset(n::G_SAID_OF_PRONOUN, rt::pattern(&rt::add(&rt::add(rt::k(K + 129 /* ^\\W*(?: */), &rt::g_checked(n::G_CORRECTION_WORDS, "CORRECTION_WORDS")?)?, rt::k(K + 155))?, &V::Int(2))?);
    rt::gset(n::G_BARE_DENIAL, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 129 /* ^\\W*(?: */), &rt::g_checked(n::G_CORRECTION_WORDS, "CORRECTION_WORDS")?)?, rt::k(K + 153 /* \\b[,.!;:]?\\s*){0,2}(?:my|our)\\s+(?P<who> */))?, &rt::g_checked(n::G_RELATION_WORDS, "RELATION_WORDS")?)?, rt::k(K + 156))?, &V::Int(2))?);
    rt::gset(n::G_BARE_DENIAL_PRONOUN, rt::pattern(&rt::add(&rt::add(rt::k(K + 129 /* ^\\W*(?: */), &rt::g_checked(n::G_CORRECTION_WORDS, "CORRECTION_WORDS")?)?, rt::k(K + 157))?, &V::Int(2))?);
    rt::gset(n::G_A_NUMBER, rt::pattern(rt::k(K + 158 /* ^\\d+(?:\\s*(?:years?|months?)(?:\\s+old)?)?$ */), &V::Int(2))?);
    rt::gset(n::G_A_NAME, rt::pattern(rt::k(K + 159 /* ^(?:called|named)\\s+\\S+$ */), &V::Int(2))?);
    rt::gset(n::G_WITH_AN_ARTICLE, rt::pattern(rt::k(K + 160 /* ^(?:a|an)\\s+\\S+$ */), &V::Int(2))?);
    rt::gset(n::G__the_shape, rt::def(&SIG__the_shape, vec![], self::_the_shape));
    rt::gset(n::G__the_verb, rt::def(&SIG__the_verb, vec![], self::_the_verb));
    rt::gset(n::G__the_same_thing, rt::def(&SIG__the_same_thing, vec![], self::_the_same_thing));
    rt::gset(n::G_CLAIM_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 161))?], &[])?);
    rt::gset(n::G_CHECKED_ELSEWHERE, rt::pattern(rt::k(K + 162 /* allerg|\\beat|eats|eating|vegan|vegetarian|pescatarian|diet */), &V::Int(2))?);
    rt::gset(n::G_ANIMAL, rt::pattern(rt::k(K + 163), &V::Int(2))?);
    rt::gset(n::G_WHERE_I_LIVE, rt::pattern(rt::k(K + 164), &V::Int(2))?);
    rt::gset(n::G_NOT_MINE, rt::pattern(rt::k(K + 165), &V::Int(2))?);
    rt::gset(n::G_ALREADY, rt::pattern(rt::k(K + 166 /* \\s+(?:already|before|yet|so far|then|earlier)\\b.*$ */), &V::Int(2))?);
    rt::gset(n::G_ASKS, rt::pattern(rt::k(K + 167), &V::Int(2))?);
    rt::gset(n::G_REMEMBERED, rt::pattern(rt::k(K + 168), &V::Int(2))?);
    rt::gset(n::G_CALLBACK_MISSED, rt::k(K + 169).clone());
    rt::gset(n::G_A_DENIAL, rt::pattern(rt::k(K + 170 /* ^\\W*(?:i haven't kept a note|there's nothing on|nothing on) */), &V::Int(2))?);
    rt::gset(n::G_CLAIMED_ABOUT, rt::pattern(rt::k(K + 171), &V::Int(2))?);
    rt::gset(n::G_A_CLAIM_WITHOUT_YOU, rt::pattern(rt::k(K + 172), &V::Int(2))?);
    rt::gset(n::G_A_TIME_AGO, rt::pattern(rt::k(K + 173), &V::Int(2))?);
    rt::gset(n::G_A_TRAILING_TIME, rt::pattern(rt::k(K + 174), &V::Int(2))?);
    rt::gset(n::G_REMEMBER_TELLING, rt::pattern(rt::k(K + 175), &V::Int(2))?);
    rt::gset(n::G_A_CLAUSE, rt::pattern(rt::k(K + 176 /* ^(?:i|we|im|i'm|ive|i've|id|i'd|he|she|they|you|it)\\b\\s*\\w* */), &V::Int(2))?);
    rt::gset(n::G__THE_STOP, rt::k(K + 177 /* (?:talk|speak|discuss|go\\s+into|get\\s+into) */).clone());
    rt::gset(n::G_A_BOUNDARY, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 178), &rt::g_checked(n::G__THE_STOP, "_THE_STOP")?)?, rt::k(K + 179))?, &rt::g_checked(n::G__THE_STOP, "_THE_STOP")?)?, rt::k(K + 180))?, &rt::g_checked(n::G__THE_STOP, "_THE_STOP")?)?, rt::k(K + 181))?, &V::Int(2))?);
    rt::gset(n::G_A_CLAIM_BEFORE, rt::pattern(rt::k(K + 182), &V::Int(2))?);
    rt::gset(n::G_LEFT_THERE, rt::k(K + 183).clone());
    rt::gset(n::G_A_LEADING_TIME, rt::pattern(rt::k(K + 184 /* ^\\W*(?:already|before|earlier|just|then|so\\s+far)\\b[,;:]?\\s* */), &V::Int(2))?);
    rt::gset(n::G_A_TIME_ONLY, rt::pattern(rt::k(K + 185), &V::Int(2))?);
    rt::gset(n::G_A_BARE_CLAIM, rt::pattern(rt::k(K + 186), &V::Int(2))?);
    rt::gset(n::G__tells_nothing, rt::def(&SIG__tells_nothing, vec![], self::_tells_nothing));
    rt::gset(n::G__handed_back, rt::def(&SIG__handed_back, vec![], self::_handed_back));
    rt::gset(n::G_is_a_boundary, rt::def(&SIG_is_a_boundary, vec![], self::is_a_boundary));
    rt::gset(n::G_at_a_boundary, rt::def(&SIG_at_a_boundary, vec![V::Undef, V::None], self::at_a_boundary));
    rt::gset(n::G__a_boundary_in_a_claim, rt::def(&SIG__a_boundary_in_a_claim, vec![], self::_a_boundary_in_a_claim));
    rt::gset(n::G_SOMETHING_ABOUT, rt::pattern(rt::k(K + 187), &V::Int(2))?);
    rt::gset(n::G__the_ask, rt::def(&SIG__the_ask, vec![], self::_the_ask));
    rt::gset(n::G_ABOUT_THE_CHAT, rt::def(&SIG_ABOUT_THE_CHAT, vec![V::Undef, V::None], self::ABOUT_THE_CHAT));
    rt::gset(n::G_answer, rt::def(&SIG_answer, vec![V::Undef, V::Undef, V::None, V::None, V::None], self::answer));
    rt::gset(n::G_a_denial, rt::def(&SIG_a_denial, vec![], self::a_denial));
    rt::gset(n::G_SAID_AS_IT_IS, rt::pattern(rt::k(K + 188), &V::Int(2))?);
    rt::gset(n::G_LOWERABLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 189 /* you your it its they the there that this we he she i */))?], &[])?);
    rt::gset(n::G__lower_first, rt::def(&SIG__lower_first, vec![], self::_lower_first));
    rt::gset(n::G_A_QUOTE, rt::pattern(rt::k(K + 190 /* [\"“”] */), &V::Int(0))?);
    rt::gset(n::G__with_the_yes, rt::def(&SIG__with_the_yes, vec![], self::_with_the_yes));
    rt::gset(n::G__the_remembered, rt::def(&SIG__the_remembered, vec![], self::_the_remembered));
    rt::gset(n::G_A_CALLBACK, rt::def(&SIG_A_CALLBACK, vec![V::Undef, V::None], self::A_CALLBACK));
    rt::gset(n::G_a_callback_the_chat_has, rt::def(&SIG_a_callback_the_chat_has, vec![], self::a_callback_the_chat_has));
    rt::gset(n::G__a_claim_about_the_chat, rt::def(&SIG__a_claim_about_the_chat, vec![], self::_a_claim_about_the_chat));
    rt::gset(n::G__an_earlier_line, rt::def(&SIG__an_earlier_line, vec![], self::_an_earlier_line));
    rt::gset(n::G_callback, rt::def(&SIG_callback, vec![V::Undef, V::Undef, V::None, V::None, V::None], self::callback));
    rt::gset(n::G__the_answer, rt::def(&SIG__the_answer, vec![V::Undef, V::Undef, V::None, V::None, V::None], self::_the_answer));
    rt::gset(n::G_A_DATE_PROPERTY, rt::b(B::frozenset, &[rt::k(K + 191).clone()], &[])?);
    rt::gset(n::G_A_PLACE_PROPERTY, rt::b(B::frozenset, &[rt::k(K + 192).clone()], &[])?);
    rt::gset(n::G__the_property_of_the_thing, rt::def(&SIG__the_property_of_the_thing, vec![], self::_the_property_of_the_thing));
    rt::gset(n::G__a_clause_is_named, rt::def(&SIG__a_clause_is_named, vec![], self::_a_clause_is_named));
    rt::gset(n::G__the_thing_the_chat_is_on, rt::def(&SIG__the_thing_the_chat_is_on, vec![], self::_the_thing_the_chat_is_on));
    rt::gset(n::G__no_note, rt::def(&SIG__no_note, vec![], self::_no_note));
    rt::gset(n::G_A_CLAUSE_OPENING, rt::pattern(rt::k(K + 193), &V::Int(2))?);
    rt::gset(n::G__the_thing_is_a_clause, rt::def(&SIG__the_thing_is_a_clause, vec![], self::_the_thing_is_a_clause));
    rt::gset(n::G_REPORTED, rt::pattern(rt::k(K + 194), &V::Int(2))?);
    rt::gset(n::G_TELLING_ALREADY, rt::pattern(rt::k(K + 195 /* ^you (?:told me|said to me|mentioned to me)\\b */), &V::Int(0))?);
    rt::gset(n::G__quote, rt::def(&SIG__quote, vec![], self::_quote));
    rt::gset(n::G__the_words_of_the_kind, rt::def(&SIG__the_words_of_the_kind, vec![], self::_the_words_of_the_kind));
    rt::gset(n::G_MINE, rt::pattern(rt::k(K + 196 /* \\b(my|our|me|mine|ours)\\b */), &V::Int(2))?);
    rt::gset(n::G_YOURS, rt::k(K + 197).clone());
    rt::gset(n::G_A_VERB_IN_A_CLAUSE, rt::pattern(rt::k(K + 198), &V::Int(2))?);
    rt::gset(n::G__yours, rt::def(&SIG__yours, vec![], self::_yours));
    rt::gset(n::G__the_person_a_pronoun_points_at, rt::def(&SIG__the_person_a_pronoun_points_at, vec![], self::_the_person_a_pronoun_points_at));
    rt::gset(n::G__words_of, rt::def(&SIG__words_of, vec![], self::_words_of));
    rt::gset(n::G_check, rt::def(&SIG_check, vec![], self::check));
    rt::gset(n::G_A_CLAUSE_OF_MINE, rt::pattern(rt::k(K + 199 /* ^(my|our)\\b */), &V::Int(2))?);
    rt::gset(n::G__your_own_clause, rt::def(&SIG__your_own_clause, vec![], self::_your_own_clause));
    rt::gset(n::G_CONTRACTIONS, rt::k(K + 200).clone());
    rt::gset(n::G__plain_contractions, rt::def(&SIG__plain_contractions, vec![], self::_plain_contractions));
    rt::gset(n::G_CALLED_NAME, rt::pattern(rt::k(K + 201 /* \\b(?:called|named)\\s+([a-z][a-z'\\-]*) */), &V::Int(0))?);
    rt::gset(n::G__names_in_capitals, rt::def(&SIG__names_in_capitals, vec![], self::_names_in_capitals));
    rt::gset(n::G_A_DENIAL, rt::pattern(rt::k(K + 202 /* ^\\W*(?:not\\b|n't\\b) */), &V::Int(2))?);
    rt::gset(n::G__claim_is_a_denial, rt::def(&SIG__claim_is_a_denial, vec![], self::_claim_is_a_denial));
    rt::gset(n::G__their_lines, rt::def(&SIG__their_lines, vec![], self::_their_lines));
    rt::gset(n::G__about_a_person, rt::def(&SIG__about_a_person, vec![], self::_about_a_person));
    rt::gset(n::G__their_fact, rt::def(&SIG__their_fact, vec![], self::_their_fact));
    rt::gset(n::G__about_a_pet, rt::def(&SIG__about_a_pet, vec![V::Undef, V::Undef, V::Undef, V::None], self::_about_a_pet));
    rt::gset(n::G__the_pets, rt::def(&SIG__the_pets, vec![V::Undef, V::Undef, V::None], self::_the_pets));
    rt::gset(n::G__the_pets_here, rt::def(&SIG__the_pets_here, vec![V::Undef, V::Undef, V::None], self::_the_pets_here));
    rt::gset(n::G_COUNT_WORDS, rt::k(K + 203).clone());
    rt::gset(n::G__a, rt::def(&SIG__a, vec![], self::_a));
    rt::gset(n::G__many, rt::def(&SIG__many, vec![], self::_many));
    rt::gset(n::G_ONLY_A_POINTING_TIME, rt::pattern(rt::k(K + 204), &V::Int(2))?);
    rt::gset(n::G_POINTING_TAIL, rt::pattern(rt::k(K + 205), &V::Int(2))?);
    rt::gset(n::G_POINTING_SAID, rt::pattern(rt::k(K + 206), &V::Int(2))?);
    rt::gset(n::G__the_newest_stated_line, rt::def(&SIG__the_newest_stated_line, vec![V::Undef, rt::k(K + 5 /*  */).clone(), V::Bool(false)], self::_the_newest_stated_line));
    rt::gset(n::G__a_claim_that_points, rt::def(&SIG__a_claim_that_points, vec![], self::_a_claim_that_points));
    rt::gset(n::G__the_proof_they_asked_for, rt::def(&SIG__the_proof_they_asked_for, vec![], self::_the_proof_they_asked_for));
    rt::gset(n::G__line_about, rt::def(&SIG__line_about, vec![V::Undef, V::Undef, V::Bool(false), rt::k(K + 5 /*  */).clone()], self::_line_about));
    rt::gset(n::G_A_TRIP, rt::pattern(rt::k(K + 207), &V::Int(2))?);
    rt::gset(n::G__a_trip_line, rt::def(&SIG__a_trip_line, vec![], self::_a_trip_line));
    rt::gset(n::G_CLAIMS_TOLD, rt::pattern(rt::k(K + 208 /* \\b(?:told|mentioned|said|talked)\\s+(?:you|about|it)\\b */), &V::Int(2))?);
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G__the_denial, rt::def(&SIG__the_denial, vec![], self::_the_denial));
    rt::gset(n::G__a_pronoun_for, rt::def(&SIG__a_pronoun_for, vec![], self::_a_pronoun_for));
    rt::gset(n::G__trim, rt::def(&SIG__trim, vec![V::Undef, V::Int(100)], self::_trim));
    rt::gset(n::G_NOTHING_SAID, rt::pattern(rt::k(K + 209), &V::Int(2))?);
    rt::gset(n::G_THE_KINDS_KEPT, rt::k(K + 210).clone());
    rt::gset(n::G__stem, rt::def(&SIG__stem, vec![], self::_stem));
    rt::gset(n::G__kept_words, rt::def(&SIG__kept_words, vec![V::Undef, V::None], self::_kept_words));
    rt::gset(n::G__the_fact_that_names, rt::def(&SIG__the_fact_that_names, vec![], self::_the_fact_that_names));
    rt::gset(n::G__the_kind_of, rt::def(&SIG__the_kind_of, vec![], self::_the_kind_of));
    rt::gset(n::G__names_only_a_kind, rt::def(&SIG__names_only_a_kind, vec![], self::_names_only_a_kind));
    rt::gset(n::G__the_fact_of_that_kind, rt::def(&SIG__the_fact_of_that_kind, vec![V::Undef, V::Undef, V::Undef, V::None], self::_the_fact_of_that_kind));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
