//! Generated from `bot/memory/portions.py` by tools/py2rs.py.
//!
//! A follow-up asking how many the answer in hand feeds is answered by that answer's own count.
//!
//!     how much pasta for 4 people
//!       "About 100 g of dry pasta each, so 400 g for four."
//!     how many does that serve
//!       "I'm not sure about that one, sorry — I'd rather not guess. A quick search online..."
//!
//!     how much potato salad for a party
//!       "About 250 g of potatoes each."
//!     how many does that feed
//!       "Cheap party food people actually eat: a big pot of chilli or a pasta bake, garlic bread..."
//!
//! Both lines are about the answer on the screen: the first answer already says who it is for ("for
//! four") and the second only says what it is for per person. Nothing read either, so the first fell
//! to a search hedge and the second to the party-food card, which is a different question.
//!
//! What this reads is only the counting half of a portion answer, and it says one of two things:
//!
//! * the answer named the number it works out to ("so 400 g for four", "feeds 6", "serves four"), and
//!   that number is the answer to the line;
//! * the answer gives an amount per person and no total ("250 g of potatoes each"), so the line has
//!   no answer yet: the total depends on how many are coming, and the reply asks for that - and the
//!   count they answer with is worked out from the figure the answer gave ("about 5 kg for twenty"),
//!   because a promise to do the sums has to be kept on the next line or it is worse than no promise.
//!
//! It is narrow on purpose, and returns None for everything else:
//!
//! * the line has to ask how many the thing in hand feeds or serves, in the words people use for it
//!   ("how many does that feed", "how many people does that serve") - "how many do i need" is a
//!   shopping question and belongs to the modules that weigh a shop;
//! * the answer in hand has to be a portion answer: an amount in grams, kilos, millilitres or cups,
//!   or a per-person figure. An answer about the number of days a thing keeps, or the number of
//!   people at a party, is not a portion, and neither is a line about a recipe nobody has asked
//!   about yet;
//! * a count the answer gives for something else is not read as the portion: "for 4 minutes" is a
//!   time, so a figure followed by a unit of time is not the count the answer works out.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 355;
const K: u32 = 60280;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27598;
    pub const G_history: u32 = 27599;
    pub const G__COUNT: u32 = 27600;
    pub const G_A_PORTION_ASK: u32 = 27601;
    pub const G_FEEDS_A_COUNT: u32 = 27602;
    pub const G_FOR_A_COUNT: u32 = 27603;
    pub const G_PER_PERSON: u32 = 27604;
    pub const G_AN_AMOUNT: u32 = 27605;
    pub const G_A_TIME_AFTER_A_COUNT: u32 = 27606;
    pub const G__a_time_not_a_portion: u32 = 27607;
    pub const G__NUMBER_WORD: u32 = 27608;
    pub const G_A_COUNT_OF_PEOPLE: u32 = 27609;
    pub const G_A_BARE_COUNT: u32 = 27610;
    pub const G_A_FIGURE_AND_UNIT: u32 = 27611;
    pub const G_CLAUSE_EDGE: u32 = 27612;
    pub const G__the_last_answer: u32 = 27613;
    pub const G__the_clause_with_the_count: u32 = 27614;
    pub const G__the_number: u32 = 27615;
    pub const G__WORDS_FOR_NUMBERS: u32 = 27616;
    pub const G__as_a_count: u32 = 27617;
    pub const G__in_grams: u32 = 27618;
    pub const G__counts_people: u32 = 27619;
    pub const G__the_per_head_figure: u32 = 27620;
    pub const G__a_total: u32 = 27621;
    pub const G_the_portion_answer: u32 = 27622;
    pub const G_an_ask: u32 = 27623;
    pub const G_reply_for: u32 = 27624;
    pub const G__A_NEW_COUNTS: u32 = 27625;
    pub const G__A_NUMBER_ANYWHERE: u32 = 27626;
    pub const G__A_UNIT_AFTER: u32 = 27627;
    pub const G__is_an_amount_not_a_count: u32 = 27628;
    pub const G__says_two_counts: u32 = 27629;
    pub const G__the_new_count: u32 = 27630;
    pub const G_A_CONFIRMATION: u32 = 27631;
    pub const G__is_a_digit: u32 = 27632;
    pub const G__the_count_they_gave: u32 = 27633;
    pub const G__the_said_total: u32 = 27634;
    pub const G__a_total_for_a_bare_count: u32 = 27635;
    pub const G_a_bare_count_to_fill: u32 = 27636;
    pub const G_a_count_to_fill: u32 = 27637;
    pub const G_the_total_for: u32 = 27638;
}


/// True when the count the answer gives is a length of time, not a number of people.
pub fn _a_time_not_a_portion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = a[1].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_TIME_AFTER_A_COUNT), "match", &[{ let o1 = v_said.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }, rt::method(&v_found, "end", &[rt::k(K + 1 /* n */).clone()], &[])?], &[])?)));
}
static SIG__a_time_not_a_portion: rt::Sig = rt::Sig { name: "_a_time_not_a_portion", params: &["said", "found"], positional: 2, vararg: false, kwarg: false };

/// The bot's last line, which is the answer the person is looking at.
///
/// The reach back into the conversation is `bot/memory/history.py`'s one check, not a window
/// spelled out here: a module that reads a follow-up out of an earlier turn has to step back over
/// the same turns as every other one, and "" is what a chat with no earlier turn gives.
pub fn _the_last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(crate::memory::history::the_last_answer(&[v_memory.clone()])?);
}
static SIG__the_last_answer: rt::Sig = rt::Sig { name: "_the_last_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The sentence or clause of the answer around the count, so the reply can quote the figure.
pub fn _the_clause_with_the_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_end = a[2].clone();
    let mut v_left = V::Undef;
    let mut v_edge = V::Undef;
    v_left = V::Int(0);
    'l3: for x2 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_EDGE), "finditer", &[v_said.clone()], &[])?)? {
        v_edge = x2;
        if rt::le(&rt::method(&v_edge, "end", &[], &[])?, &v_start)? {
            v_left = rt::method(&v_edge, "end", &[], &[])?;
        } else {
            if rt::ge(&rt::method(&v_edge, "start", &[], &[])?, &v_end)? {
                return Ok(rt::method(&rt::slice(&v_said, &v_left, &rt::method(&v_edge, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 2 /*  . */).clone()], &[])?);
            }
        }
    }
    return Ok(rt::method(&rt::slice(&v_said, &v_left, &V::None, &V::None)?, "strip", &[rt::k(K + 2 /*  . */).clone()], &[])?);
}
static SIG__the_clause_with_the_count: rt::Sig = rt::Sig { name: "_the_clause_with_the_count", params: &["said", "start", "end"], positional: 3, vararg: false, kwarg: false };

pub fn _the_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o4 = v_word.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?);
}
static SIG__the_number: rt::Sig = rt::Sig { name: "_the_number", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The number a count was said with, or 0 when it is not one this reads.
pub fn _as_a_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = self::_the_number(&[v_word.clone()])?;
    if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_word.clone()], &[])?);
    }
    return Ok(rt::method(&rt::g(n::G__WORDS_FOR_NUMBERS), "get", &[v_word.clone(), V::Int(0)], &[])?);
}
static SIG__as_a_count: rt::Sig = rt::Sig { name: "_as_a_count", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// A per-head figure as grams, so the sums stay in one unit; 0 for a unit this cannot weigh.
pub fn _in_grams(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_figure = a[0].clone();
    let mut v_unit = a[1].clone();
    v_unit = rt::lower(&v_unit)?;
    if rt::contains(rt::k(K + 4), &v_unit)? {
        return Ok(rt::mul(&v_figure, &V::Float(1000.0))?);
    }
    if rt::contains(rt::k(K + 5), &v_unit)? {
        return Ok(v_figure.clone());
    }
    if rt::contains(rt::k(K + 6), &v_unit)? {
        return Ok(rt::mul(&v_figure, &V::Float(28.35))?);
    }
    if rt::contains(rt::k(K + 7), &v_unit)? {
        return Ok(rt::mul(&v_figure, &V::Float(453.6))?);
    }
    if rt::contains(rt::k(K + 8), &v_unit)? {
        return Ok(rt::mul(&v_figure, &if rt::contains(rt::k(K + 9), &v_unit)? { V::Float(1000.0) } else { V::Float(1.0) })?);
    }
    return Ok(V::Float(0.0));
}
static SIG__in_grams: rt::Sig = rt::Sig { name: "_in_grams", params: &["figure", "unit"], positional: 2, vararg: false, kwarg: false };

/// True when a per-person word counts people rather than the parts of a recipe.
///
/// "About 250 g of potatoes each" weighs one person. "about 175g of each for three medium eggs"
/// weighs the butter, the sugar and the flour, and answering "for 8" out of it would say a person
/// eats 1.4 kg of cake mix. The word is the same, so the little word in front of it decides.
pub fn _counts_people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_before = V::Undef;
    if !rt::eq_str(&rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?, "each") {
        return Ok(V::Bool(true));
    }
    v_before = rt::lower(&rt::method(&rt::slice(&{ let o5 = v_said.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, "rstrip", &[], &[])?)?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&v_before, "endswith", &[rt::k(K + 11).clone()], &[])?)));
}
static SIG__counts_people: rt::Sig = rt::Sig { name: "_counts_people", params: &["said", "found"], positional: 2, vararg: false, kwarg: false };

/// The grams one person gets, as the answer says it, or 0 when it does not weigh one person.
///
/// The figure is read from the clause the per-person word is in, not from the answer as a whole:
/// "About 75 g of dry rice each, so 300 g for four" weighs one person at 75 g, and taking the
/// first figure of the answer only happens to agree with that.
pub fn _the_per_head_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_head = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_grams = V::Undef;
    v_said = { let o6 = v_said.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } };
    'l8: for x7 in rt::iter(&rt::method(&rt::g(n::G_PER_PERSON), "finditer", &[v_said.clone()], &[])?)? {
        v_found = x7;
        if !rt::truthy(&self::_counts_people(&[v_said.clone(), v_found.clone()])?) {
            continue 'l8;
        }
        v_head = rt::slice(&v_said, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?;
        v_clause = rt::slice(&v_head, &rt::add(&rt::b(B::max, &[rt::method(&v_head, "rfind", &[rt::k(K + 12 /* . */).clone()], &[])?, rt::method(&v_head, "rfind", &[rt::k(K + 13 /* , */).clone()], &[])?, rt::method(&v_head, "rfind", &[rt::k(K + 14 /* ; */).clone()], &[])?], &[])?, &V::Int(1))?, &V::None, &V::None)?;
        'l10: for x9 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[rt::method(&rt::g(n::G_A_FIGURE_AND_UNIT), "finditer", &[v_clause.clone()], &[])?], &[])?], &[])?)? {
            v_figure = x9;
            v_grams = self::_in_grams(&[rt::b(B::float, &[rt::method(&v_figure, "group", &[rt::k(K + 1 /* n */).clone()], &[])?], &[])?, rt::method(&v_figure, "group", &[rt::k(K + 15 /* u */).clone()], &[])?])?;
            if rt::truthy(&v_grams) {
                return Ok(v_grams.clone());
            }
        }
        'l12: for x11 in rt::iter(&rt::method(&rt::g(n::G_A_FIGURE_AND_UNIT), "finditer", &[v_said.clone()], &[])?)? {
            v_figure = x11;
            v_grams = self::_in_grams(&[rt::b(B::float, &[rt::method(&v_figure, "group", &[rt::k(K + 1 /* n */).clone()], &[])?], &[])?, rt::method(&v_figure, "group", &[rt::k(K + 15 /* u */).clone()], &[])?])?;
            if rt::truthy(&v_grams) {
                return Ok(v_grams.clone());
            }
        }
    }
    return Ok(V::Float(0.0));
}
static SIG__the_per_head_figure: rt::Sig = rt::Sig { name: "_the_per_head_figure", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// A total weight said the way a person says one: whole kilos above a kilo, grams below.
pub fn _a_total(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_grams = a[0].clone();
    let mut v_kilos = V::Undef;
    let mut v_text = V::Undef;
    if rt::ge(&v_grams, &V::Int(1000))? {
        v_kilos = rt::b(B::round, &[rt::div(&v_grams, &V::Float(1000.0))?, V::Int(1)], &[])?;
        v_text = rt::rem(rt::k(K + 16 /* %g */), &v_kilos)?;
        return Ok(rt::add(&v_text, rt::k(K + 17 /*  kg */))?);
    }
    return Ok(rt::rem(rt::k(K + 18 /* %g g */), &rt::b(B::round, &[v_grams.clone()], &[])?)?);
}
static SIG__a_total: rt::Sig = rt::Sig { name: "_a_total", params: &["grams"], positional: 1, vararg: false, kwarg: false };

/// The answer in hand when it is a portion answer, or "" when it is about something else.
pub fn the_portion_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_last_answer(&[v_memory.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_AN_AMOUNT), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PER_PERSON), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FEEDS_A_COUNT), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_said.clone());
}
static SIG_the_portion_answer: rt::Sig = rt::Sig { name: "the_portion_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when this line asks how many the portion answer in hand feeds.
///
/// This is the reading the arbiter asks for before the knowledge entries propose anything: the
/// party-food card is a good card and an answer to a different question, so the line that asks
/// what the answer in hand feeds is this module's, whatever else proposed. Kept side-effect free
/// so the claim and the reply cannot disagree.
pub fn an_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_counted = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_PORTION_ASK), "search", &[{ let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    v_said = self::the_portion_answer(&[v_memory.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_counted = { let o14 = rt::method(&rt::g(n::G_FEEDS_A_COUNT), "search", &[v_said.clone()], &[])?; if rt::truthy(&o14) { o14 } else { rt::method(&rt::g(n::G_FOR_A_COUNT), "search", &[v_said.clone()], &[])? } };
    if (rt::truthy(&v_counted) && !rt::truthy(&self::_a_time_not_a_portion(&[v_said.clone(), v_counted.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_PER_PERSON), "search", &[v_said.clone()], &[])?) && rt::truthy(&self::_the_per_head_figure(&[v_said.clone()])?))));
}
static SIG_an_ask: rt::Sig = rt::Sig { name: "an_ask", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line asking how many the answer in hand feeds, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_number = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_grams = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_PORTION_ASK), "search", &[{ let o15 = v_text.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::None);
    }
    v_said = self::the_portion_answer(&[v_memory.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_counted = { let o16 = rt::method(&rt::g(n::G_FEEDS_A_COUNT), "search", &[v_said.clone()], &[])?; if rt::truthy(&o16) { o16 } else { rt::method(&rt::g(n::G_FOR_A_COUNT), "search", &[v_said.clone()], &[])? } };
    if (rt::truthy(&v_counted) && !rt::truthy(&self::_a_time_not_a_portion(&[v_said.clone(), v_counted.clone()])?)) {
        v_number = self::_the_number(&[rt::method(&v_counted, "group", &[rt::k(K + 1 /* n */).clone()], &[])?])?;
        v_clause = self::_the_clause_with_the_count(&[v_said.clone(), rt::method(&v_counted, "start", &[], &[])?, rt::method(&v_counted, "end", &[], &[])?])?;
        v_amount = rt::method(&rt::g(n::G_AN_AMOUNT), "search", &[v_clause.clone()], &[])?;
        if rt::truthy(&v_amount) {
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 19 /* That is for  */), &v_number)?, rt::k(K + 20 /*  - the answer puts it at  */))?, &rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&v_amount, "group", &[V::Int(0)], &[])?)?], &[])?)?, rt::k(K + 21 /*  in total. */))?);
        }
        return Ok(rt::add(&rt::add(rt::k(K + 19 /* That is for  */), &v_number)?, rt::k(K + 12 /* . */))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PER_PERSON), "search", &[v_said.clone()], &[])?) {
        v_grams = self::_the_per_head_figure(&[v_said.clone()])?;
        if !rt::truthy(&v_grams) {
            return Ok(rt::k(K + 22).clone());
        }
        let w18 = { let mut d17 = rt::Dict::default();
rt::dict_put(&mut d17, rt::k(K + 23 /* grams */).clone(), v_grams.clone())?;
rt::dict_put(&mut d17, rt::k(K + 24 /* turn */).clone(), V::int(rt::len(&crate::memory::history::turns_before(&[v_memory.clone()])?)?))?;
V::dict(d17) };
        rt::set_index(&v_memory, rt::k(K + 25 /* portion */), w18)?;
        return Ok(rt::k(K + 26).clone());
    }
    return Ok(V::None);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the figure is an amount they want rather than a number of people.
///
/// "how much rice for 8 people" / "make it 500g instead" is a person changing the amount and not
/// the company: reading 500 as a count gave "about 37.5 kg in total for 500".
pub fn _is_an_amount_not_a_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_tail = V::Undef;
    v_tail = rt::slice(&{ let o19 = v_text.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }, &rt::method(&v_found, "end", &[rt::k(K + 1 /* n */).clone()], &[])?, &V::None, &V::None)?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_UNIT_AFTER), "match", &[v_tail.clone()], &[])?)));
}
static SIG__is_an_amount_not_a_count: rt::Sig = rt::Sig { name: "_is_an_amount_not_a_count", params: &["text", "found"], positional: 2, vararg: false, kwarg: false };

/// True when the line works out a count of its own - "3 kids and 2 adults" - and not this one.
///
/// A sum of two groups is answered by the module that adds them up (375 g for five), and reading
/// the first number alone answers a question nobody asked.
pub fn _says_two_counts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = a[1].clone();
    if rt::truthy(&rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 27 /* old */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::gt(&V::int(rt::len(&rt::method(&rt::g(n::G__A_NUMBER_ANYWHERE), "findall", &[{ let o20 = v_text.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)?), &V::Int(1))?));
}
static SIG__says_two_counts: rt::Sig = rt::Sig { name: "_says_two_counts", params: &["text", "found"], positional: 2, vararg: false, kwarg: false };

/// The count a correction names, as the line says it, or None.
pub fn _the_new_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    'l22: for x21 in rt::iter(&rt::g(n::G__A_NEW_COUNTS))? {
        v_pattern = x21;
        v_found = rt::method(&v_pattern, "search", &[{ let o23 = v_text.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
        if (rt::truthy(&v_found) && rt::truthy(&self::_as_a_count(&[rt::method(&v_found, "group", &[rt::k(K + 1 /* n */).clone()], &[])?])?)) {
            if (rt::truthy(&self::_is_an_amount_not_a_count(&[v_text.clone(), v_found.clone()])?) || rt::truthy(&self::_says_two_counts(&[v_text.clone(), v_found.clone()])?)) {
                return Ok(V::None);
            }
            return Ok(v_found.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_new_count: rt::Sig = rt::Sig { name: "_the_new_count", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _is_a_digit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::method(&rt::strip(&rt::str(&{ let o24 = v_word.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 0 /*  */).clone() } }))?, "isdigit", &[], &[])?);
}
static SIG__is_a_digit: rt::Sig = rt::Sig { name: "_is_a_digit", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The count the person answered the ask with, as (count, the word they used), or (0, "").
///
/// The reply before it asked how many are coming, so a number on this line is the answer - and a
/// person answers in their own words: "so thats twenty confirmed" and "yep twenty" name nobody at
/// all, and the who-word the first reading needs is not there. A figure in digits with nothing
/// confirming it is left alone, because "i have 2000 on a credit card" is not a party.
pub fn _the_count_they_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_count = V::Undef;
    v_text = { let o25 = v_text.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 0 /*  */).clone() } };
    v_found = rt::method(&rt::g(n::G_A_COUNT_OF_PEOPLE), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_word = { let o26 = rt::method(&v_found, "group", &[rt::k(K + 1 /* n */).clone()], &[])?; if rt::truthy(&o26) { o26 } else { rt::method(&v_found, "group", &[rt::k(K + 28 /* m */).clone()], &[])? } };
        v_count = self::_as_a_count(&[v_word.clone()])?;
        if (rt::truthy(&v_count) && rt::le(&v_count, &V::Int(500))?) {
            return Ok(V::tuple(vec![v_count.clone(), v_word.clone()]));
        }
    }
    'l28: for x27 in rt::iter(&rt::method(&rt::g(n::G__A_NUMBER_ANYWHERE), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x27;
        v_word = rt::method(&v_found, "group", &[V::Int(0)], &[])?;
        v_count = self::_as_a_count(&[v_word.clone()])?;
        if (!rt::truthy(&v_count) || rt::gt(&v_count, &V::Int(500))?) {
            continue 'l28;
        }
        if (rt::truthy(&self::_is_a_digit(&[v_word.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_CONFIRMATION), "search", &[v_text.clone()], &[])?)) {
            continue 'l28;
        }
        return Ok(V::tuple(vec![v_count.clone(), v_word.clone()]));
    }
    return Ok(rt::k(K + 29).clone());
}
static SIG__the_count_they_gave: rt::Sig = rt::Sig { name: "_the_count_they_gave", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The total and the per-head figure, with the number corrected said back.
///
/// A correction that is not read back is not answered: "make it twenty not ten" after the ask got
/// a total for twenty and no sign that the ten was dropped.
pub fn _the_said_total(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_grams = a[0].clone();
    let mut v_count = a[1].clone();
    let mut v_count_word = a[2].clone();
    let mut v_old_word = a[3].clone();
    if rt::truthy(&v_old_word) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 30 /* Not  */), &self::_the_number(&[v_old_word.clone()])?)?, rt::k(K + 31 /*  -  */))?, &self::_the_number(&[v_count_word.clone()])?)?, rt::k(K + 32 /* : about  */))?, &self::_a_total(&[rt::mul(&v_grams, &v_count)?])?)?, rt::k(K + 33 /*  in total, at  */))?, &self::_a_total(&[v_grams.clone()])?)?, rt::k(K + 34 /*  a head. */))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 35 /* About  */), &self::_a_total(&[rt::mul(&v_grams, &v_count)?])?)?, rt::k(K + 36 /*  in total for  */))?, &self::_the_number(&[v_count_word.clone()])?)?, rt::k(K + 37 /*  - that is  */))?, &self::_a_total(&[v_grams.clone()])?)?, rt::k(K + 34 /*  a head. */))?);
}
static SIG__the_said_total: rt::Sig = rt::Sig { name: "_the_said_total", params: &["grams", "count", "count_word", "old_word"], positional: 4, vararg: false, kwarg: false };

/// The same sum, when the line gives the number and the answer in hand gave the rest.
///
/// "how much rice for 4 people" is answered "About 75 g of dry rice each, so 300 g for four", and
/// the next line is "so how much for 8". The person has not named rice again, but the answer on the
/// screen has: it weighed one person and scaled to a count, so a bare number is the new count and
/// the figure is its own per-head one. The reply works the sum out for the number asked, because
/// saying the old total back is the one answer that is certainly wrong.
pub fn _a_total_for_a_bare_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    let mut v_grams = V::Undef;
    let mut v_count = V::Undef;
    let mut v_old_word = V::Undef;
    v_found = { let o29 = rt::method(&rt::g(n::G_A_BARE_COUNT), "search", &[{ let o30 = v_text.clone(); if rt::truthy(&o30) { o30 } else { rt::k(K + 0 /*  */).clone() } }], &[])?; if rt::truthy(&o29) { o29 } else { self::_the_new_count(&[v_text.clone()])? } };
    if (!rt::truthy(&v_found) || rt::truthy(&self::_is_an_amount_not_a_count(&[v_text.clone(), v_found.clone()])?) || rt::truthy(&self::_says_two_counts(&[v_text.clone(), v_found.clone()])?)) {
        return Ok(V::None);
    }
    v_said = self::_the_last_answer(&[v_memory.clone()])?;
    if (!rt::truthy(&v_said) || !{ let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::method(&rt::g(n::G_PER_PERSON), "finditer", &[v_said.clone()], &[])?)? {
    let v_found = x32;
    if rt::truthy(&self::_counts_people(&[v_said.clone(), v_found.clone()])?) { r31 = true; break 'g31; }
    }
r31 }) {
        return Ok(V::None);
    }
    v_grams = self::_the_per_head_figure(&[v_said.clone()])?;
    if !rt::truthy(&v_grams) {
        return Ok(V::None);
    }
    v_count = self::_as_a_count(&[rt::method(&v_found, "group", &[rt::k(K + 1 /* n */).clone()], &[])?])?;
    if (!rt::truthy(&v_count) || rt::gt(&v_count, &V::Int(500))?) {
        return Ok(V::None);
    }
    v_old_word = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 27 /* old */))?;
    return Ok(self::_the_said_total(&[v_grams.clone(), v_count.clone(), rt::method(&v_found, "group", &[rt::k(K + 1 /* n */).clone()], &[])?, v_old_word.clone()])?);
}
static SIG__a_total_for_a_bare_count: rt::Sig = rt::Sig { name: "_a_total_for_a_bare_count", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a bare count answering the per-head figure the answer in hand gave.
pub fn a_bare_count_to_fill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    let mut v_count = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_found = { let o33 = rt::method(&rt::g(n::G_A_BARE_COUNT), "search", &[{ let o34 = v_text.clone(); if rt::truthy(&o34) { o34 } else { rt::k(K + 0 /*  */).clone() } }], &[])?; if rt::truthy(&o33) { o33 } else { self::_the_new_count(&[v_text.clone()])? } };
    if (!rt::truthy(&v_found) || rt::truthy(&self::_is_an_amount_not_a_count(&[v_text.clone(), v_found.clone()])?) || rt::truthy(&self::_says_two_counts(&[v_text.clone(), v_found.clone()])?)) {
        return Ok(V::Bool(false));
    }
    v_said = self::_the_last_answer(&[v_memory.clone()])?;
    if (!rt::truthy(&v_said) || !{ let mut r35 = false;
    'g35: for x36 in rt::iter(&rt::method(&rt::g(n::G_PER_PERSON), "finditer", &[v_said.clone()], &[])?)? {
    let v_found = x36;
    if rt::truthy(&self::_counts_people(&[v_said.clone(), v_found.clone()])?) { r35 = true; break 'g35; }
    }
r35 }) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_the_per_head_figure(&[v_said.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_count = self::_as_a_count(&[rt::method(&v_found, "group", &[rt::k(K + 1 /* n */).clone()], &[])?])?;
    return Ok(V::Bool((rt::truthy(&v_count) && rt::le(&v_count, &V::Int(500))?)));
}
static SIG_a_bare_count_to_fill: rt::Sig = rt::Sig { name: "a_bare_count_to_fill", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when this line answers the question the reply before it asked about a portion.
pub fn a_count_to_fill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_portion = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_portion = rt::get(&v_memory, rt::k(K + 25 /* portion */))?;
    if (!rt::isa(&v_portion, &[B::dict]) || !rt::truthy(&rt::get(&v_portion, rt::k(K + 23 /* grams */))?)) {
        return Ok(V::Bool(false));
    }
    if rt::gt(&rt::sub(&V::int(rt::len(&crate::memory::history::turns_before(&[v_memory.clone()])?)?), &rt::b(B::int, &[{ let o37 = rt::get(&v_portion, rt::k(K + 24 /* turn */))?; if rt::truthy(&o37) { o37 } else { V::Int(0) } }], &[])?)?, &V::Int(1))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::index(&self::_the_count_they_gave(&[v_text.clone()])?, &V::Int(0))?)));
}
static SIG_a_count_to_fill: rt::Sig = rt::Sig { name: "a_count_to_fill", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The total a count of people makes of the figure the answer gave, or None.
///
/// A line that names how many are coming, said on the turn after the reply asked for it, is the
/// other half of the same question: "how much potato salad for a party" (250 g a head) / "how many
/// does that feed" / "theres about twenty coming" is a person finishing the sum the bot said it
/// would do. Nothing else reads it - the count has to name who is coming, and the ask has to be
/// the turn before - so a figure on a line of its own stays whatever it was about.
pub fn the_total_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_portion = V::Undef;
    let mut v_count = V::Undef;
    let mut v_said = V::Undef;
    let mut v_corrected = V::Undef;
    let mut v_old_word = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_portion = rt::get(&v_memory, rt::k(K + 25 /* portion */))?;
    if (!rt::isa(&v_portion, &[B::dict]) || !rt::truthy(&rt::get(&v_portion, rt::k(K + 23 /* grams */))?)) {
        return Ok(self::_a_total_for_a_bare_count(&[v_text.clone(), v_memory.clone()])?);
    }
    if rt::gt(&rt::sub(&V::int(rt::len(&crate::memory::history::turns_before(&[v_memory.clone()])?)?), &rt::b(B::int, &[{ let o38 = rt::get(&v_portion, rt::k(K + 24 /* turn */))?; if rt::truthy(&o38) { o38 } else { V::Int(0) } }], &[])?)?, &V::Int(1))? {
        let _ = rt::method(&v_memory, "pop", &[rt::k(K + 25 /* portion */).clone(), V::None], &[])?;
        return Ok(V::None);
    }
    let w39 = self::_the_count_they_gave(&[v_text.clone()])?;
    let u39 = rt::unpack(&w39, 2)?;
    v_count = u39[0].clone();
    v_said = u39[1].clone();
    if !rt::truthy(&v_count) {
        return Ok(V::None);
    }
    let _ = rt::method(&v_memory, "pop", &[rt::k(K + 25 /* portion */).clone(), V::None], &[])?;
    v_corrected = self::_the_new_count(&[{ let o40 = v_text.clone(); if rt::truthy(&o40) { o40 } else { rt::k(K + 0 /*  */).clone() } }])?;
    v_old_word = if !rt::is_none(&v_corrected) { rt::get(&rt::method(&v_corrected, "groupdict", &[], &[])?, rt::k(K + 27 /* old */))? } else { V::None };
    return Ok(self::_the_said_total(&[rt::b(B::float, &[rt::index(&v_portion, rt::k(K + 23 /* grams */))?], &[])?, v_count.clone(), v_said.clone(), v_old_word.clone()])?);
}
static SIG_the_total_for: rt::Sig = rt::Sig { name: "the_total_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_history, rt::import_from(crate::memory::ID, "history")?);
    rt::gset(n::G__COUNT, rt::k(K + 38).clone());
    rt::gset(n::G_A_PORTION_ASK, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_FEEDS_A_COUNT, rt::pattern(&rt::add(&rt::add(rt::k(K + 40 /* \\b(?:feeds|serves|makes)\\s+(?P<n> */), &rt::g_checked(n::G__COUNT, "_COUNT")?)?, rt::k(K + 41 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_FOR_A_COUNT, rt::pattern(&rt::add(&rt::add(rt::k(K + 42 /* \\bfor\\s+(?P<n> */), &rt::g_checked(n::G__COUNT, "_COUNT")?)?, rt::k(K + 41 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_PER_PERSON, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G_AN_AMOUNT, rt::pattern(rt::k(K + 44), &V::Int(2))?);
    rt::gset(n::G_A_TIME_AFTER_A_COUNT, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G__a_time_not_a_portion, rt::def(&SIG__a_time_not_a_portion, vec![], self::_a_time_not_a_portion));
    rt::gset(n::G__NUMBER_WORD, rt::k(K + 46).clone());
    rt::gset(n::G_A_COUNT_OF_PEOPLE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 47 /* \\b(?:about\\s+|around\\s+|just\\s+|only\\s+|all\\s+)?(?P<n> */), &rt::g_checked(n::G__NUMBER_WORD, "_NUMBER_WORD")?)?, rt::k(K + 48))?, &rt::g_checked(n::G__NUMBER_WORD, "_NUMBER_WORD")?)?, rt::k(K + 41 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_BARE_COUNT, rt::pattern(&rt::add(&rt::add(rt::k(K + 49), &rt::g_checked(n::G__NUMBER_WORD, "_NUMBER_WORD")?)?, rt::k(K + 50 /* )\\b[\\s.?!]*$ */))?, &V::Int(2))?);
    rt::gset(n::G_A_FIGURE_AND_UNIT, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G_CLAUSE_EDGE, rt::pattern(rt::k(K + 52 /* ,\\s*so\\s+|;\\s+|,\\s*(?:which|and that)\\s+|\\.\\s+ */), &V::Int(2))?);
    rt::gset(n::G__the_last_answer, rt::def(&SIG__the_last_answer, vec![], self::_the_last_answer));
    rt::gset(n::G__the_clause_with_the_count, rt::def(&SIG__the_clause_with_the_count, vec![], self::_the_clause_with_the_count));
    rt::gset(n::G__the_number, rt::def(&SIG__the_number, vec![], self::_the_number));
    rt::gset(n::G__WORDS_FOR_NUMBERS, rt::k(K + 53).clone());
    rt::gset(n::G__as_a_count, rt::def(&SIG__as_a_count, vec![], self::_as_a_count));
    rt::gset(n::G__in_grams, rt::def(&SIG__in_grams, vec![], self::_in_grams));
    rt::gset(n::G__counts_people, rt::def(&SIG__counts_people, vec![], self::_counts_people));
    rt::gset(n::G__the_per_head_figure, rt::def(&SIG__the_per_head_figure, vec![], self::_the_per_head_figure));
    rt::gset(n::G__a_total, rt::def(&SIG__a_total, vec![], self::_a_total));
    rt::gset(n::G_the_portion_answer, rt::def(&SIG_the_portion_answer, vec![], self::the_portion_answer));
    rt::gset(n::G_an_ask, rt::def(&SIG_an_ask, vec![], self::an_ask));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G__A_NEW_COUNTS, V::tuple(vec![rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 54), &rt::g_checked(n::G__NUMBER_WORD, "_NUMBER_WORD")?)?, rt::k(K + 55 /* )(?:\\s+not\\s+(?P<old> */))?, &rt::g_checked(n::G__NUMBER_WORD, "_NUMBER_WORD")?)?, rt::k(K + 56 /* ))? */))?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 57 /* \\b(?P<n> */), &rt::g_checked(n::G__NUMBER_WORD, "_NUMBER_WORD")?)?, rt::k(K + 58 /* )\\s+not\\s+(?P<old> */))?, &rt::g_checked(n::G__NUMBER_WORD, "_NUMBER_WORD")?)?, rt::k(K + 41 /* )\\b */))?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(rt::k(K + 59 /* \\b(?:actually|no|sorry|oh|hang on)\\s+(?P<n> */), &rt::g_checked(n::G__NUMBER_WORD, "_NUMBER_WORD")?)?, rt::k(K + 41 /* )\\b */))?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(rt::k(K + 60 /* ^\\W*(?:and\\s+|so\\s+)?(?P<n> */), &rt::g_checked(n::G__NUMBER_WORD, "_NUMBER_WORD")?)?, rt::k(K + 61 /* )\\s+(?:people|of us|guests|adults)\\b */))?, &V::Int(2))?]));
    rt::gset(n::G__A_NUMBER_ANYWHERE, rt::pattern(&rt::add(&rt::add(rt::k(K + 62 /* \\b(?: */), &rt::g_checked(n::G__NUMBER_WORD, "_NUMBER_WORD")?)?, rt::k(K + 41 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__A_UNIT_AFTER, rt::pattern(rt::k(K + 63), &V::Int(2))?);
    rt::gset(n::G__is_an_amount_not_a_count, rt::def(&SIG__is_an_amount_not_a_count, vec![], self::_is_an_amount_not_a_count));
    rt::gset(n::G__says_two_counts, rt::def(&SIG__says_two_counts, vec![], self::_says_two_counts));
    rt::gset(n::G__the_new_count, rt::def(&SIG__the_new_count, vec![], self::_the_new_count));
    rt::gset(n::G_A_CONFIRMATION, rt::pattern(rt::k(K + 64), &V::Int(2))?);
    rt::gset(n::G__is_a_digit, rt::def(&SIG__is_a_digit, vec![], self::_is_a_digit));
    rt::gset(n::G__the_count_they_gave, rt::def(&SIG__the_count_they_gave, vec![], self::_the_count_they_gave));
    rt::gset(n::G__the_said_total, rt::def(&SIG__the_said_total, vec![V::Undef, V::Undef, V::Undef, V::None], self::_the_said_total));
    rt::gset(n::G__a_total_for_a_bare_count, rt::def(&SIG__a_total_for_a_bare_count, vec![], self::_a_total_for_a_bare_count));
    rt::gset(n::G_a_bare_count_to_fill, rt::def(&SIG_a_bare_count_to_fill, vec![], self::a_bare_count_to_fill));
    rt::gset(n::G_a_count_to_fill, rt::def(&SIG_a_count_to_fill, vec![], self::a_count_to_fill));
    rt::gset(n::G_the_total_for, rt::def(&SIG_the_total_for, vec![], self::the_total_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
