//! Generated from `bot/compose/trouble.py` by tools/py2rs.py.
//!
//! Something has gone wrong and they are telling you about it.
//!
//! A person who says "my washing machine is leaking" or "my knee has been aching for a week" is not
//! making conversation: they are handing you a problem, and the friendliest thing you can do is ask
//! the one question that gets it moving. On main every one of those lines got a line that fits
//! anything - "Noted! What would be most useful to talk about?", "Got it. Is there anything you'd
//! like a hand with?" - which reads as if nobody was listening.
//!
//! So this answers the trouble itself, from a short pool: what is it doing, when did it start, what
//! have you tried. Two shapes, because a broken thing and an aching body want different questions:
//!
//! * a thing that is not behaving - "my laptop wont turn on", "my boiler keeps cutting out"
//! * their own body - "my back pain keeps coming back", "I've had a cough for three weeks now"
//! * a setback they have not explained - "my cake was a disaster", "everything went wrong today"
//!   (the reading and the wording are bot/memory/setback.py: the question is what happened)
//!
//! Every rule here is a guard against taking a turn that is not that:
//!
//! * never a question (bot/understanding's kind is checked by the caller, and a question mark in the
//!   line is enough to stand aside): a line that asks something has its own reply;
//! * never a line asking for tips or advice - "my kid wont eet vegtables, any tips" is a plea, not
//!   a report, and "what's it doing exactly" would answer the wrong thing;
//! * **never a line about another person.** "my husband wont wake up", "my mum is having a sezure",
//!   "my baby has a temperature of 39 and is floppy" all name a body or a thing failing, and all of
//!   them are emergencies about someone else. Asking "when did it start?" there is far worse than a
//!   stock line, and the emergency read belongs to bot/modules/safety.py, not here. One word from
//!   OTHERS and this passes, whatever else the line says;
//! * a body reply needs the person themselves to be the one hurting ("i", "my <part>"), never a
//!   temperature or a symptom handed to a child;
//! * a thing reply needs something named to belong to them ("my", "our", "the", "it"), so "dead
//!   easy, mate" and "this heat is killing me" are small talk, not faults.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 113;
const K: u32 = 8793;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9829;
    pub const G_string: u32 = 9830;
    pub const G_reads_as_someones_death: u32 = 9831;
    pub const G__setback_pool: u32 = 9832;
    pub const G__setback: u32 = 9833;
    pub const G_OTHERS: u32 = 9834;
    pub const G_THE_END_OF_A_THING: u32 = 9835;
    pub const G_A_THING_PACKED_UP: u32 = 9836;
    pub const G_THING_STATE: u32 = 9837;
    pub const G_GROWING: u32 = 9838;
    pub const G_THING_STATE_ONLY: u32 = 9839;
    pub const G_THING: u32 = 9840;
    pub const G_CANT_GET: u32 = 9841;
    pub const G_BODY: u32 = 9842;
    pub const G_FIGURATIVE: u32 = 9843;
    pub const G_NUISANCE: u32 = 9844;
    pub const G_BODY_PART: u32 = 9845;
    pub const G_ACUTE: u32 = 9846;
    pub const G_FRACTURE: u32 = 9847;
    pub const G_BREAKS: u32 = 9848;
    pub const G_BONE: u32 = 9849;
    pub const G_NOT_A_THING: u32 = 9850;
    pub const G_KEEPS_AT_IT: u32 = 9851;
    pub const G_KEEPS_FINE: u32 = 9852;
    pub const G_KEEPS_NOT_A_THING: u32 = 9853;
    pub const G_KEEPS_NOT_THEIR_THING: u32 = 9854;
    pub const G_KEEPS_THEIRS: u32 = 9855;
    pub const G_KEEPS_POSSESSIVE: u32 = 9856;
    pub const G_KEEPS_OF_A_HOUSE: u32 = 9857;
    pub const G_NOT_THE_THING: u32 = 9858;
    pub const G_ASKS_TO_CHOOSE: u32 = 9859;
    pub const G_FLAT: u32 = 9860;
    pub const G_FLAT_SUBJECT: u32 = 9861;
    pub const G_JOINING: u32 = 9862;
    pub const G_NOT_OWNED: u32 = 9863;
    pub const G_DEATHWISH: u32 = 9864;
    pub const G_ODD_MARK: u32 = 9865;
    pub const G_DEAD_AS_VERY_AFTER: u32 = 9866;
    pub const G_PLEA: u32 = 9867;
    pub const G_MINE: u32 = 9868;
    pub const G_OWNER_END: u32 = 9869;
    pub const G_someone_elses: u32 = 9870;
    pub const G_OWNS: u32 = 9871;
    pub const G_FAULT_FILLERS: u32 = 9872;
    pub const G__the_fault_hangs_on: u32 = 9873;
    pub const G_DURATION: u32 = 9874;
    pub const G_BROKEN: u32 = 9875;
    pub const G_BROKEN_TIME: u32 = 9876;
    pub const G_A_DECLINE: u32 = 9877;
    pub const G_DECLINE: u32 = 9878;
    pub const G_STILL_FAILING: u32 = 9879;
    pub const G_DECLINE_TIME: u32 = 9880;
    pub const G__only_the_decline: u32 = 9881;
    pub const G_SORE: u32 = 9882;
    pub const G_SORE_TIME: u32 = 9883;
    pub const G_STRAIN: u32 = 9884;
    pub const G_STRAIN_TIME: u32 = 9885;
    pub const G_SORE_NEXT: u32 = 9886;
    pub const G_BROKEN_NEXT: u32 = 9887;
    pub const G_STRAIN_NEXT: u32 = 9888;
    pub const G_DETAIL: u32 = 9889;
    pub const G_TRIGGER: u32 = 9890;
    pub const G__NOT_A_STRAIN_DETAIL: u32 = 9891;
    pub const G_answers_a_strain_question: u32 = 9892;
    pub const G__A_SENTENCE: u32 = 9893;
    pub const G__A_HEDGE: u32 = 9894;
    pub const G__answers_a_strain_question: u32 = 9895;
    pub const G__A_LENGTH_OF_TIME: u32 = 9896;
    pub const G__a_length_of_time: u32 = 9897;
    pub const G__a_card_answers: u32 = 9898;
    pub const G__flat: u32 = 9899;
    pub const G__said_already: u32 = 9900;
    pub const G_ALREADY_TRIED: u32 = 9901;
    pub const G_pool: u32 = 9902;
    pub const G__shape_on_the_table: u32 = 9903;
    pub const G_IT: u32 = 9904;
    pub const G_MINE_AGAIN: u32 = 9905;
    pub const G__points_at_it: u32 = 9906;
    pub const G__shape_answered: u32 = 9907;
    pub const G_WHAT_IT_DOES: u32 = 9908;
    pub const G_carried_on: u32 = 9909;
    pub const G_reads_as_trouble: u32 = 9910;
    pub const G_WANTING_OR_PRAISE: u32 = 9911;
    pub const G__without_wanting_or_praise: u32 = 9912;
    pub const G__without_a_dead_that_only_means_very: u32 = 9913;
    pub const G_ANIMAL_MODIFIERS: u32 = 9914;
    pub const G_NOT_A_MODIFIER: u32 = 9915;
    pub const G__someone_is_the_subject: u32 = 9916;
    pub const G__the_noun_before: u32 = 9917;
    pub const G__a_fault_of_a_thing: u32 = 9918;
    pub const G__names_a_body_part: u32 = 9919;
    pub const G__figurative_passes: u32 = 9920;
    pub const G__shape: u32 = 9921;
    pub const G__keeps_doing_it: u32 = 9922;
    pub const G__the_thing_it_hangs_on: u32 = 9923;
}


/// True when the line names someone else's body as the thing that hurts.
///
/// A word that is in OTHERS, or one of them with a possessive on the end ("mum's", "mums",
/// "dogs"). Nothing else is stripped, so "ribs" is not "rib" and "legs" is not "leg".
pub fn someone_elses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_ending = V::Undef;
    'l2: for x1 in rt::iter(&v_words)? {
        v_word = x1;
        v_word = rt::str(&v_word);
        if rt::contains(&rt::g(n::G_OTHERS), &v_word)? {
            return Ok(V::Bool(true));
        }
        'l4: for x3 in rt::iter(&rt::g(n::G_OWNER_END))? {
            v_ending = x3;
            if (rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_ending)?), &V::Int(2))?)?) {
                if rt::contains(&rt::g(n::G_OTHERS), &rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?)? {
                    return Ok(V::Bool(true));
                }
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG_someone_elses: rt::Sig = rt::Sig { name: "someone_elses", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The word each fault in the line hangs on: "flap" in "the cat flap is broken".
pub fn _the_fault_hangs_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_heads = V::Undef;
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    let mut v_word = V::Undef;
    v_heads = rt::b(B::set, &[], &[])?;
    'l6: for x5 in rt::iter(&rt::add(&rt::add(&rt::b(B::list, &[rt::method(&rt::g(n::G_THING), "finditer", &[v_text.clone()], &[])?], &[])?, &rt::b(B::list, &[rt::method(&rt::g(n::G_CANT_GET), "finditer", &[v_text.clone()], &[])?], &[])?)?, &rt::b(B::list, &[rt::method(&rt::g(n::G_FLAT), "finditer", &[v_text.clone()], &[])?], &[])?)?)? {
        v_match = x5;
        v_before = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?;
        'l8: for x7 in rt::iter(&rt::b(B::reversed, &[v_before.clone()], &[])?)? {
            v_word = x7;
            if rt::contains(&rt::g(n::G_FAULT_FILLERS), &v_word)? {
                continue 'l8;
            }
            let _ = rt::method(&v_heads, "add", &[v_word.clone()], &[])?;
            break 'l8;
        }
    }
    return Ok(rt::b(B::frozenset, &[v_heads.clone()], &[])?);
}
static SIG__the_fault_hangs_on: rt::Sig = rt::Sig { name: "_the_fault_hangs_on", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line says a thing of theirs is failing and nothing more about it.
///
/// "my phone is on its way out" is the whole of it, so the question is what it is doing.
/// "my freezer has packed up and the food has thawed" names a second thing and its own
/// consequence, and "the washing machine is old and on its way out" says why, so both keep the
/// wider pool. The decline phrase is taken out of the line first, and any fault left in what
/// remains - a symptom, an inability, a part of life gone flat - means the line is not only
/// the decline.
pub fn _only_the_decline(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_match = rt::method(&rt::g(n::G_A_DECLINE), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::add(&rt::add(&rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, rt::k(K + 1 /*   */))?, &rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G_THING), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CANT_GET), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BODY), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FLAT), "search", &[v_rest.clone()], &[])?))));
}
static SIG__only_the_decline: rt::Sig = rt::Sig { name: "_only_the_decline", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether this line is the answer to the strain question this module has just asked.
///
/// The arbiter asks this before a card that matches a word in the line: "since the baby" after
/// "what's it like at the moment?" is that thread's next turn, not the new-baby card, and "we
/// have two kids and no time" is not an ack that asks how old the children are.
pub fn answers_a_strain_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::eq_str(&self::_shape_on_the_table(&[v_memory.clone()])?, "strain") {
        return Ok(V::Bool(false));
    }
    return Ok(self::_answers_a_strain_question(&[self::_flat(&[v_clean.clone()])?, v_memory.clone()])?);
}
static SIG_answers_a_strain_question: rt::Sig = rt::Sig { name: "answers_a_strain_question", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether a short line is the answer to "what's gone wrong, do you think?".
///
/// A cause is what a friend asked for, and a cause has no vocabulary of its own: "since the baby",
/// "money", "work has been mad", "we never see each other". So the line is judged by what it is
/// not - a question, a fault to repair, somebody else's news, or long enough to be a new subject -
/// rather than by words it must have.
pub fn _answers_a_strain_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&v_text)?;
    if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(9))? || rt::contains(&v_text, rt::k(K + 3 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__NOT_A_STRAIN_DETAIL), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_SENTENCE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if { let mut r9 = true;
    'g9: for x10 in rt::iter(&v_words)? {
    let v_word = x10;
    if !rt::contains(&rt::g(n::G__A_HEDGE), &rt::method(&v_word, "strip", &[rt::k(K + 4 /* ,. */).clone()], &[])?)? { r9 = false; break 'g9; }
    }
r9 } {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_a_card_answers(&[v_text.clone()])?) || rt::truthy(&self::_a_length_of_time(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::reads_as_trouble(&[v_text.clone(), V::None, rt::default(n::G_reads_as_trouble, 2)])?)));
}
static SIG__answers_a_strain_question: rt::Sig = rt::Sig { name: "_answers_a_strain_question", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line says how long it has been going on, and chat answers it as a length.
///
/// The length reply is chat's (`STANDING_REPLIES` / `STANDING_FEELING_REPLIES`), reached through
/// `_standing`, but `_standing` is not the first thing chat tries: a follow-up or a row can answer
/// the same line with an echo ("Got it. Is there anything you'd like a hand with?"), and standing
/// down for that would be worse than the thread's next question. So the module is asked for its
/// reply on a copy of the memory - it writes notes while it reads, and a copy keeps those notes
/// out of the real turn - and this stands aside only when the reply it would give is one of the
/// length pools.
pub fn _a_length_of_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_pools = V::Undef;
    let mut v_name = V::Undef;
    let mut v_buckets = V::Undef;
    let mut v_lines = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_LENGTH_OF_TIME), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    let r11: Result<(), rt::Exc> = 't11: {
        let _ = rt::tr!('t11, rt::import_from(crate::modules::ID, "chat"));
        v_said = rt::tr!('t11, rt::call(&rt::g(crate::modules::chat::n::G_respond), &[v_text.clone(), if rt::isa(&v_memory, &[B::dict]) { rt::tr!('t11, rt::b(B::copy_deepcopy, &[v_memory.clone()], &[])) } else { V::dict(rt::Dict::default()) }], &[]));
        Ok(())
    };
    if let Err(e11) = r11 {
        {
            return Ok(V::Bool(false));
        }
    }
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_said = rt::lower(&rt::str(&v_said))?;
    v_pools = V::list(vec![]);
    'l14: for x13 in rt::iter(rt::k(K + 5))? {
        v_name = x13;
        v_buckets = rt::b(B::getattr_, &[V::Module(crate::modules::chat::ID), v_name.clone(), V::None], &[])?;
        if rt::isa(&v_buckets, &[B::dict]) {
            'l16: for x15 in rt::iter(&rt::method(&v_buckets, "values", &[], &[])?)? {
                v_lines = x15;
                let _ = rt::method(&v_pools, "extend", &[rt::generator({ let mut l17: Vec<V> = Vec::new();
                for x18 in rt::iter(&v_lines)? {
                let v_line = x18;
                l17.push(rt::str(&v_line));
                }
l17 })], &[])?;
            }
        }
    }
    return Ok(V::Bool({ let mut r19 = false;
    'g19: for x20 in rt::iter(&v_pools)? {
    let v_line = x20;
    if !rt::truthy(&v_line) { continue; }
    if rt::contains(&v_said, &rt::slice(&rt::lower(&v_line)?, &V::None, &V::Int(60), &V::None)?)? { r19 = true; break 'g19; }
    }
r19 }));
}
static SIG__a_length_of_time: rt::Sig = rt::Sig { name: "_a_length_of_time", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the knowledge base has an answer for this line on its own words.
pub fn _a_card_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let r21: Result<(), rt::Exc> = 't21: {
        let _ = rt::tr!('t21, rt::import_from(crate::knowledge::ID, "lookup"));
        Ok(())
    };
    if let Err(e21) = r21 {
        {
            return Ok(V::Bool(false));
        }
    }
    let r22: Result<(), rt::Exc> = 't22: {
        v_found = rt::tr!('t22, crate::knowledge::lookup::find(&[{ let mut d23 = rt::Dict::default();
rt::tr!('t22, rt::dict_put(&mut d23, rt::k(K + 6 /* clean */).clone(), v_text.clone()));
rt::tr!('t22, rt::dict_put(&mut d23, rt::k(K + 7 /* words */).clone(), rt::tr!('t22, rt::split(&v_text))));
V::dict(d23) }, V::None, V::None, V::Bool(false)]));
        Ok(())
    };
    if let Err(e22) = r22 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(!rt::is_none(&v_found)));
}
static SIG__a_card_answers: rt::Sig = rt::Sig { name: "_a_card_answers", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o24 = v_line.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 8 /*  */).clone() } }))?)?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The lines the bot has not said yet in this conversation.
///
/// A pool the conversation has used up is still never empty: the last line of a shape is worth
/// saying again before the bot says nothing, because a shape with no reply left is not an
/// answer and the turn falls through to whatever else the composer has - and on a long chat
/// that is the neutral nod, or with nothing at all, "Hello!". So the whole pool is said once,
/// and after that the rule is the one the pools already keep: everything but the reply just
/// given ("a bot that says the same sentence twice in a row reads as if it stopped listening").
pub fn _said_already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_last = V::Undef;
    v_said = V::list(vec![]);
    'l27: for x25 in rt::iter(&{ let o26 = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 10 /* turns */))? } else { V::None }; if rt::truthy(&o26) { o26 } else { rt::k(K + 9).clone() } })? {
        v_turn = x25;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[self::_flat(&[rt::get(&v_turn, rt::k(K + 11 /* bot */))?])?], &[])?;
        }
    }
    v_said = V::list({ let mut l28: Vec<V> = Vec::new();
    for x29 in rt::iter(&v_said)? {
    let v_line = x29;
    if !rt::truthy(&v_line) { continue; }
    l28.push(v_line.clone());
    }
l28 });
    if !rt::truthy(&v_said) {
        return Ok(rt::b(B::tuple, &[v_lines.clone()], &[])?);
    }
    v_fresh = V::tuple({ let mut l30: Vec<V> = Vec::new();
    for x31 in rt::iter(&v_lines)? {
    let v_line = x31;
    if !!rt::contains(&v_said, &self::_flat(&[v_line.clone()])?)? { continue; }
    l30.push(v_line.clone());
    }
l30 });
    if rt::truthy(&v_fresh) {
        return Ok(v_fresh.clone());
    }
    v_last = rt::index(&v_said, &V::Int(-1))?;
    return Ok({ let o32 = V::tuple({ let mut l33: Vec<V> = Vec::new();
    for x34 in rt::iter(&v_lines)? {
    let v_line = x34;
    if !!rt::eq(&self::_flat(&[v_line.clone()])?, &v_last) { continue; }
    l33.push(v_line.clone());
    }
l33 }); if rt::truthy(&o32) { o32 } else { rt::b(B::tuple, &[v_lines.clone()], &[])? } });
}
static SIG__said_already: rt::Sig = rt::Sig { name: "_said_already", params: &["lines", "memory"], positional: 2, vararg: false, kwarg: false };

/// The replies for a shape, without the ones that would ask what the line just told us.
///
/// With `memory`, the questions this conversation has already asked are dropped too: a person
/// who answers "how long has it been like that?" and then says more must not be asked it again.
pub fn pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_shape = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_text = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_lines = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 1 /*   */), &rt::lower(&rt::str(&{ let o35 = v_clean.clone(); if rt::truthy(&o35) { o35 } else { rt::k(K + 8 /*  */).clone() } }))?)?, rt::k(K + 1 /*   */))?;
    if rt::eq_str(&v_shape, "vague") {
        return Ok(self::_said_already(&[crate::memory::setback::pool(&[v_clean.clone()])?, v_memory.clone()])?);
    }
    v_stated = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_DURATION), "search", &[v_text.clone()], &[])?));
    if rt::eq_str(&v_shape, "sore") {
        v_lines = if rt::truthy(&v_stated) { rt::g(n::G_SORE_TIME) } else { rt::g(n::G_SORE) };
    } else {
        if rt::eq_str(&v_shape, "strain") {
            v_lines = if rt::truthy(&v_stated) { rt::g(n::G_STRAIN_TIME) } else { rt::g(n::G_STRAIN) };
        } else {
            if rt::truthy(&self::_only_the_decline(&[v_text.clone()])?) {
                v_lines = if rt::truthy(&v_stated) { rt::g(n::G_DECLINE_TIME) } else { rt::g(n::G_DECLINE) };
                if !rt::truthy(&rt::method(&rt::g(n::G_STILL_FAILING), "search", &[v_text.clone()], &[])?) {
                    v_lines = V::tuple({ let mut l36: Vec<V> = Vec::new();
                    for x37 in rt::iter(&v_lines)? {
                    let v_line = x37;
                    if !!rt::contains(&v_line, rt::k(K + 14 /* on the way out */))? { continue; }
                    l36.push(v_line.clone());
                    }
l36 });
                }
            } else {
                v_lines = if rt::truthy(&v_stated) { rt::g(n::G_BROKEN_TIME) } else { rt::g(n::G_BROKEN) };
            }
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ALREADY_TRIED), "search", &[v_text.clone()], &[])?) {
        v_lines = V::tuple({ let mut l38: Vec<V> = Vec::new();
        for x39 in rt::iter(&v_lines)? {
        let v_line = x39;
        if !!rt::contains(&v_line, rt::k(K + 15 /* tried so far */))? { continue; }
        l38.push(v_line.clone());
        }
l38 });
    }
    return Ok(self::_said_already(&[v_lines.clone(), v_memory.clone()])?);
}
static SIG_pool: rt::Sig = rt::Sig { name: "pool", params: &["shape", "clean", "memory"], positional: 3, vararg: false, kwarg: false };

/// 'sore' or 'thing' when our last reply was one of this module's questions, else None.
pub fn _shape_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_line = V::Undef;
    v_turns = { let o40 = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 10 /* turns */))? } else { V::None }; if rt::truthy(&o40) { o40 } else { rt::k(K + 9).clone() } };
    if (!rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::None);
    }
    v_last = self::_flat(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 11 /* bot */))?])?;
    if !rt::truthy(&v_last) {
        return Ok(V::None);
    }
    'l42: for x41 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 13 /* sore */).clone(), rt::add(&rt::g(n::G_SORE), &rt::g(n::G_SORE_TIME))?]), V::tuple(vec![rt::k(K + 16 /* thing */).clone(), rt::add(&rt::g(n::G_BROKEN), &rt::g(n::G_BROKEN_TIME))?]), V::tuple(vec![rt::k(K + 2 /* strain */).clone(), rt::add(&rt::g(n::G_STRAIN), &rt::g(n::G_STRAIN_TIME))?]), V::tuple(vec![rt::k(K + 13 /* sore */).clone(), rt::g(n::G_SORE_NEXT)]), V::tuple(vec![rt::k(K + 16 /* thing */).clone(), rt::g(n::G_BROKEN_NEXT)]), V::tuple(vec![rt::k(K + 2 /* strain */).clone(), rt::g(n::G_STRAIN_NEXT)])]))? {
        let w43 = x41;
        let u43 = rt::unpack(&w43, 2)?;
        v_shape = u43[0].clone();
        v_lines = u43[1].clone();
        'l45: for x44 in rt::iter(&v_lines)? {
            v_line = x44;
            if rt::contains(&v_last, &self::_flat(&[v_line.clone()])?)? {
                return Ok(v_shape.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__shape_on_the_table: rt::Sig = rt::Sig { name: "_shape_on_the_table", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether a detail is about what we were already talking about.
///
/// A detail carries on a thread by pointing back at it: "its worse in the morning", "only when
/// it spins", "my back is worse". A line that names a new thing of its own ("the weather is
/// better today", "my laptop is better now") only shares a word with the detail vocabulary, so
/// it is left to the rest of the composer.
pub fn _points_at_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_noun = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_IT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_turns = { let o46 = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 10 /* turns */))? } else { V::None }; if rt::truthy(&o46) { o46 } else { rt::k(K + 9).clone() } };
    v_said = if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) { self::_flat(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 17 /* user */))?])? } else { rt::k(K + 8 /*  */).clone() };
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    'l48: for x47 in rt::iter(&rt::method(&rt::g(n::G_MINE_AGAIN), "findall", &[v_text.clone()], &[])?)? {
        v_noun = x47;
        if rt::truthy(&rt::b(B::re_search, &[{ let mut s49 = String::new(); s49.push_str("\\b"); rt::push_str(&mut s49, &rt::b(B::re_escape, &[v_noun.clone()], &[])?); s49.push_str("\\b"); V::from(s49) }, v_said.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__points_at_it: rt::Sig = rt::Sig { name: "_points_at_it", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The shape of a fault we have just given a whole answer to, or None.
///
/// Most faults are answered by the knowledge base rather than by this module ("my washing
/// machine is leaking" gets the valve, "my back aches" gets the two-weeks talk), so the thread
/// is on the table without this module having said anything. The detail that follows - "only
/// when it spins", "it started yesterday", "its worse in the morning" - is still the next line
/// of the same fault, and it was being said back as a fact about nothing.
///
/// Only the previous turn counts, and only when our answer did not ask anything: if the reply
/// ended in a question, the detail is the answer to that question and the ack already has it.
pub fn _shape_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = { let o50 = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 10 /* turns */))? } else { V::None }; if rt::truthy(&o50) { o50 } else { rt::k(K + 9).clone() } };
    if (rt::lt(&V::int(rt::len(&v_turns)?), &V::Int(1))? || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::None);
    }
    v_last = self::_flat(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 11 /* bot */))?])?;
    if (!rt::truthy(&v_last) || rt::truthy(&rt::method(&rt::method(&v_last, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 3 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    v_said = self::_flat(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 17 /* user */))?])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    return Ok(self::_shape(&[v_said.clone(), V::None])?);
}
static SIG__shape_answered: rt::Sig = rt::Sig { name: "_shape_answered", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The replies for a detail added to the complaint we are already on, or None.
///
/// The first line of a complaint names what hurts ("my tailbone hurts") and the next line is
/// usually the detail kind of answer - when it is worse, what brings it on. With nothing to
/// carry it on, the composer answers that detail with a stock line that could have come before
/// any message at all ("Thanks for telling me"), which throws away the thread the pool had just
/// started. So this needs both halves: one of our own questions as the last reply, and a line
/// that is a detail about it rather than a new subject.
pub fn carried_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_shape = V::Undef;
    let mut v_fuzzy = V::Undef;
    let mut v_text = V::Undef;
    let mut v_answers_the_strain = V::Undef;
    let mut v_padded = V::Undef;
    let mut v_says_what = V::Undef;
    let mut v_nexts = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_line = V::Undef;
    v_shape = self::_shape_on_the_table(&[v_memory.clone()])?;
    v_fuzzy = V::Bool(false);
    if !rt::truthy(&v_shape) {
        v_shape = self::_shape_answered(&[v_memory.clone()])?;
        v_fuzzy = V::Bool(rt::truthy(&v_shape));
    }
    if !rt::truthy(&v_shape) {
        return Ok(V::None);
    }
    v_text = self::_flat(&[v_clean.clone()])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 3 /* ? */))?) {
        return Ok(V::None);
    }
    if rt::is_none(&v_words) {
        v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    }
    v_words = rt::b(B::set, &[v_words.clone()], &[])?;
    v_answers_the_strain = { let o52 = V::Bool(rt::eq_str(&v_shape, "strain")); if !rt::truthy(&o52) { o52 } else { { let o51 = V::Bool(!rt::truthy(&v_fuzzy)); if !rt::truthy(&o51) { o51 } else { self::_answers_a_strain_question(&[v_text.clone(), v_memory.clone()])? } } } };
    if (rt::truthy(&self::someone_elses(&[v_words.clone()])?) && !rt::truthy(&self::_a_fault_of_a_thing(&[v_text.clone()])?) && !rt::truthy(&v_answers_the_strain)) {
        return Ok(V::None);
    }
    v_padded = rt::add(&rt::add(rt::k(K + 1 /*   */), &v_text)?, rt::k(K + 1 /*   */))?;
    v_says_what = { let o53 = v_answers_the_strain.clone(); if rt::truthy(&o53) { o53 } else { V::Bool((rt::truthy(&rt::method(&rt::g(n::G_DETAIL), "search", &[v_padded.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TRIGGER), "search", &[v_padded.clone()], &[])?))) } };
    if !(rt::truthy(&v_says_what) || rt::truthy(&rt::method(&rt::g(n::G_DURATION), "search", &[v_padded.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_fuzzy) && !rt::truthy(&self::_points_at_it(&[v_padded.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_nexts = rt::method(&{ let mut d54 = rt::Dict::default();
rt::dict_put(&mut d54, rt::k(K + 13 /* sore */).clone(), rt::g(n::G_SORE_NEXT))?;
rt::dict_put(&mut d54, rt::k(K + 2 /* strain */).clone(), rt::g(n::G_STRAIN_NEXT))?;
V::dict(d54) }, "get", &[v_shape.clone(), rt::g(n::G_BROKEN_NEXT)], &[])?;
    v_lines = rt::b(B::list, &[self::_said_already(&[v_nexts.clone(), v_memory.clone()])?], &[])?;
    'l56: for x55 in rt::iter(&self::pool(&[v_shape.clone(), v_clean.clone(), v_memory.clone()])?)? {
        v_line = x55;
        if (rt::contains(&rt::g(n::G_STRAIN), &v_line)? || rt::contains(&v_lines, &v_line)?) {
            continue 'l56;
        }
        let _ = rt::method(&v_lines, "append", &[v_line.clone()], &[])?;
    }
    v_lines = V::list({ let mut l57: Vec<V> = Vec::new();
    for x58 in rt::iter(&v_lines)? {
    let v_line = x58;
    if !!rt::truthy(&rt::method(&rt::g(n::G_WHAT_IT_DOES), "search", &[v_line.clone()], &[])?) { continue; }
    l57.push(v_line.clone());
    }
l57 });
    return Ok({ let o59 = rt::b(B::tuple, &[v_lines.clone()], &[])?; if rt::truthy(&o59) { o59 } else { V::None } });
}
static SIG_carried_on: rt::Sig = rt::Sig { name: "carried_on", params: &["clean", "words", "memory"], positional: 3, vararg: false, kwarg: false };

/// 'thing' for a broken thing, 'sore' for their own body, None for anything else.
///
/// `repaired` is the same line with its wrong words put right (the reading's `plain`), and it
/// is only consulted when the line as typed is not trouble: the owner is the opening word, so
/// "me knee is killing me" is the same complaint as "my knee is killing me" and only the
/// repair knows it.
pub fn reads_as_trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_repaired = a[2].clone();
    let mut v_text = V::Undef;
    let mut v_shape = V::Undef;
    v_text = self::_without_a_dead_that_only_means_very(&[self::_without_wanting_or_praise(&[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o60 = v_clean.clone(); if rt::truthy(&o60) { o60 } else { rt::k(K + 8 /*  */).clone() } }))?)?], &[])?])?])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 3 /* ? */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::badnews::reads_as_someones_death(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_shape = self::_shape(&[v_text.clone(), v_words.clone()])?;
    if (rt::is_none(&v_shape) && rt::truthy(&v_repaired) && !rt::eq(&v_repaired, &v_text)) {
        v_shape = self::_shape(&[self::_without_a_dead_that_only_means_very(&[self::_without_wanting_or_praise(&[v_repaired.clone()])?])?, V::None])?;
    }
    return Ok(v_shape.clone());
}
static SIG_reads_as_trouble: rt::Sig = rt::Sig { name: "reads_as_trouble", params: &["clean", "words", "repaired"], positional: 3, vararg: false, kwarg: false };

/// The line with a "to die for" / "I'd die for" taken out of it.
///
/// Nothing else goes, and the words around it stay where they were, so a line that carries both
/// the praise and a fault is still read for the fault: "this soup is to die for but the oven is
/// broken" is the oven.
pub fn _without_wanting_or_praise(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_WANTING_OR_PRAISE), "sub", &[rt::k(K + 1 /*   */).clone(), rt::str(&{ let o61 = v_text.clone(); if rt::truthy(&o61) { o61 } else { rt::k(K + 8 /*  */).clone() } })], &[])?);
}
static SIG__without_wanting_or_praise: rt::Sig = rt::Sig { name: "_without_wanting_or_praise", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with a "dead" that describes the next word taken out (see DEAD_AS_VERY_AFTER).
///
/// Only that word goes, so the rest of the line is read as it was: "the boiler is dead and it
/// keeps cutting out" is still the boiler.
pub fn _without_a_dead_that_only_means_very(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_following = V::Undef;
    v_words = rt::split(&rt::str(&{ let o62 = v_text.clone(); if rt::truthy(&o62) { o62 } else { rt::k(K + 8 /*  */).clone() } }))?;
    if !rt::contains(&v_words, rt::k(K + 18 /* dead */))? {
        return Ok(v_text.clone());
    }
    v_kept = V::list(vec![]);
    'l64: for x63 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w65 = x63;
        let u65 = rt::unpack(&w65, 2)?;
        v_index = u65[0].clone();
        v_word = u65[1].clone();
        v_following = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)? } else { rt::k(K + 8 /*  */).clone() };
        if (rt::eq_str(&v_word, "dead") && rt::contains(&rt::g(n::G_DEAD_AS_VERY_AFTER), &rt::method(&v_following, "strip", &[rt::g(n::G_ODD_MARK)], &[])?)?) {
            continue 'l64;
        }
        let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_kept.clone()], &[])?);
}
static SIG__without_a_dead_that_only_means_very: rt::Sig = rt::Sig { name: "_without_a_dead_that_only_means_very", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a person or an animal in the line is what it is about.
///
/// A name is the subject unless it is the front half of a thing's name: "the cat flap is
/// broken" is a flap, while "my cat is ill" and "my son took all my pills" are theirs, and an
/// emergency about somebody else is not a fault to talk through.
pub fn _someone_is_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_following = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_text.clone()], &[])?;
    'l67: for x66 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w68 = x66;
        let u68 = rt::unpack(&w68, 2)?;
        v_index = u68[0].clone();
        v_word = u68[1].clone();
        if !rt::truthy(&self::someone_elses(&[V::tuple(vec![v_word.clone()])])?) {
            continue 'l67;
        }
        v_following = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)? } else { rt::k(K + 8 /*  */).clone() };
        if (rt::contains(&rt::g(n::G_ANIMAL_MODIFIERS), &v_word)? && rt::truthy(&v_following) && !rt::contains(&rt::g(n::G_NOT_A_MODIFIER), &v_following)?) {
            continue 'l67;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__someone_is_the_subject: rt::Sig = rt::Sig { name: "_someone_is_the_subject", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The noun just before a match, whoever owns it: "the leaves" is leaves, "my slabs" is slabs.
///
/// _the_thing_it_hangs_on answers a different question - whether the fault is a thing of theirs
/// rather than the world's, so it says nothing when the owner is "the". This one only wants the
/// word, for readings about what kind of thing it is.
pub fn _the_noun_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::add(rt::k(K + 1 /*   */), &rt::slice(&rt::str(&{ let o69 = v_text.clone(); if rt::truthy(&o69) { o69 } else { rt::k(K + 8 /*  */).clone() } }), &V::None, &v_at, &V::None)?)?], &[])?;
    'l70: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_JOINING), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l70; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    return Ok(if rt::truthy(&v_words) { rt::index(&v_words, &V::Int(-1))? } else { rt::k(K + 8 /*  */).clone() });
}
static SIG__the_noun_before: rt::Sig = rt::Sig { name: "_the_noun_before", params: &["text", "at"], positional: 2, vararg: false, kwarg: false };

/// True when the fault in the line hangs on a thing, not on a person or an animal.
pub fn _a_fault_of_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_padded = V::Undef;
    v_padded = rt::add(&rt::add(rt::k(K + 1 /*   */), &v_text)?, rt::k(K + 1 /*   */))?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_THING), "search", &[v_padded.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_OWNS), "search", &[v_padded.clone()], &[])?) && !rt::truthy(&self::_someone_is_the_subject(&[v_text.clone()])?))));
}
static SIG__a_fault_of_a_thing: rt::Sig = rt::Sig { name: "_a_fault_of_a_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a part of a body, which is what a bodily pain needs.
pub fn _names_a_body_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?, &rt::g(n::G_BODY_PART))?));
}
static SIG__names_a_body_part: rt::Sig = rt::Sig { name: "_names_a_body_part", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a line whose only ache word can also mean "a nuisance" is about the body.
///
/// A named body part settles it. Without one, "my job is a pain" and "my phone is painful to
/// use" stand aside, while "i am in pain" and "i have a pain in my side" stay: the nuisance
/// reading needs a thing of theirs to be the nuisance.
pub fn _figurative_passes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::truthy(&self::_names_a_body_part(&[v_text.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_NUISANCE), "search", &[v_text.clone()], &[])?)));
}
static SIG__figurative_passes: rt::Sig = rt::Sig { name: "_figurative_passes", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The shape of the trouble in this one text, or None.
pub fn _shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_a_state = V::Undef;
    let mut v_growing_state = V::Undef;
    let mut v_hung_on = V::Undef;
    let mut v_own = V::Undef;
    let mut v_body_word = V::Undef;
    let mut v_ache = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_hangs_on = V::Undef;
    v_text = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o71 = v_clean.clone(); if rt::truthy(&o71) { o71 } else { rt::k(K + 8 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 3 /* ? */))?) {
        return Ok(V::None);
    }
    v_words = if rt::truthy(&v_words) { rt::b(B::set, &[v_words.clone()], &[])? } else { rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])? };
    v_mine = rt::add(&rt::add(rt::k(K + 1 /*   */), &v_text)?, rt::k(K + 1 /*   */))?;
    v_a_state = rt::method(&rt::g(n::G_THING_STATE_ONLY), "search", &[v_mine.clone()], &[])?;
    v_growing_state = V::Bool((rt::truthy(&v_a_state) && rt::contains(&rt::g(n::G_GROWING), &self::_the_noun_before(&[v_mine.clone(), rt::method(&v_a_state, "start", &[], &[])?])?)?));
    if (rt::truthy(&self::someone_elses(&[v_words.clone()])?) && !rt::truthy(&self::_a_fault_of_a_thing(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PLEA), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DEATHWISH), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ACUTE), "search", &[v_text.clone()], &[])?) && !(rt::truthy(&v_a_state) && !rt::truthy(&v_growing_state) && !rt::meets(&v_words, &rt::g(n::G_BODY_PART))?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_FRACTURE), "search", &[v_text.clone()], &[])?) && rt::meets(&v_words, &rt::bit_or(&rt::g(n::G_BODY_PART), &rt::g(n::G_BONE))?)?) {
        return Ok(V::None);
    }
    v_hung_on = self::_the_fault_hangs_on(&[v_text.clone()])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_BREAKS), "search", &[v_text.clone()], &[])?) && (rt::meets(&v_words, &rt::g(n::G_NOT_A_THING))? || rt::meets(&v_hung_on, &rt::g(n::G_NOT_A_THING))?)) {
        return Ok(V::None);
    }
    v_own = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_MINE), "match", &[v_text.clone()], &[])?));
    v_body_word = rt::method(&rt::g(n::G_BODY), "search", &[v_mine.clone()], &[])?;
    if (rt::truthy(&v_a_state) && !rt::truthy(&v_growing_state) && !rt::meets(&v_words, &rt::g(n::G_BODY_PART))?) {
        v_body_word = V::None;
    }
    v_ache = { let o73 = v_body_word.clone(); if rt::truthy(&o73) { o73 } else { { let o72 = rt::bit_and(&v_words, &rt::g(n::G_BODY_PART))?; if !rt::truthy(&o72) { o72 } else { rt::b(B::re_search, &[rt::k(K + 19).clone(), v_mine.clone()], &[])? } } } };
    if (rt::truthy(&v_own) && rt::truthy(&v_ache)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_FIGURATIVE), "search", &[v_mine.clone()], &[])?) && !rt::truthy(&self::_figurative_passes(&[v_text.clone()])?)) {
            return Ok(V::None);
        }
        return Ok(rt::k(K + 13 /* sore */).clone());
    }
    v_flat = rt::method(&rt::g(n::G_FLAT), "search", &[v_mine.clone()], &[])?;
    if (rt::truthy(&v_flat) && rt::meets(&self::_the_fault_hangs_on(&[v_mine.clone()])?, &rt::g(n::G_FLAT_SUBJECT))?) {
        return Ok(rt::k(K + 2 /* strain */).clone());
    }
    if (rt::truthy(&crate::memory::setback::reading(&[v_text.clone()])?) && !rt::meets(&v_words, &rt::g(n::G_BODY_PART))?) {
        return Ok(rt::k(K + 12 /* vague */).clone());
    }
    v_thing = rt::method(&rt::g(n::G_THING), "search", &[v_mine.clone()], &[])?;
    if (rt::truthy(&v_thing) && rt::truthy(&rt::method(&rt::g(n::G_OWNS), "search", &[v_mine.clone()], &[])?)) {
        v_hangs_on = self::_the_thing_it_hangs_on(&[v_mine.clone(), rt::method(&v_thing, "start", &[], &[])?])?;
        if rt::contains(&rt::g(n::G_NOT_A_THING), &v_hangs_on)? {
            return Ok(rt::k(K + 2 /* strain */).clone());
        }
        if (rt::contains(&rt::g(n::G_BODY_PART), &v_hangs_on)? && rt::truthy(&v_a_state) && rt::eq(&rt::method(&v_a_state, "start", &[], &[])?, &rt::method(&v_thing, "start", &[], &[])?)) {
            return Ok(rt::k(K + 13 /* sore */).clone());
        }
        if (rt::truthy(&v_growing_state) && rt::eq(&rt::method(&v_a_state, "start", &[], &[])?, &rt::method(&v_thing, "start", &[], &[])?)) {
            return Ok(V::None);
        }
        if (rt::contains(&rt::g(n::G_BODY_PART), &v_hangs_on)? && rt::truthy(&rt::method(&rt::g(n::G_A_DECLINE), "search", &[rt::slice(&v_mine, &rt::method(&v_thing, "start", &[], &[])?, &V::None, &V::None)?], &[])?)) {
            return Ok(V::None);
        }
        return Ok(rt::k(K + 16 /* thing */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CANT_GET), "search", &[v_mine.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_OWNS), "search", &[v_mine.clone()], &[])?) && !rt::meets(&v_words, &rt::g(n::G_BODY_PART))?) {
        return Ok(rt::k(K + 16 /* thing */).clone());
    }
    if (rt::truthy(&self::_keeps_doing_it(&[v_mine.clone()])?) && !rt::meets(&v_words, &rt::g(n::G_BODY_PART))?) {
        return Ok(rt::k(K + 16 /* thing */).clone());
    }
    return Ok(V::None);
}
static SIG__shape: rt::Sig = rt::Sig { name: "_shape", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// True when something of theirs keeps doing the wrong thing: "my razor keeps pulling".
///
/// The thing the fault hangs on has to be a thing. In "i keep waking up at four" the subject is
/// the person, in "my knee keeps clicking" it is their body, and in "my confidence keeps going"
/// it is a part of their life; those are not a machine to talk through. A word that names a way
/// the thing is supposed to work (KEEPS_FINE) is not a fault either - "the fridge keeps running"
/// is a fridge, not a problem - so only a verb outside that set makes the line this one.
pub fn _keeps_doing_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_before = V::Undef;
    let mut v_head = V::Undef;
    let mut v_word = V::Undef;
    let mut v_phrase = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_TO_CHOOSE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    'l75: for x74 in rt::iter(&rt::method(&rt::g(n::G_KEEPS_AT_IT), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x74;
        v_doing = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        if rt::contains(&rt::g(n::G_KEEPS_FINE), &v_doing)? {
            continue 'l75;
        }
        v_before = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?;
        if !rt::meets(&rt::g(n::G_KEEPS_THEIRS), &rt::b(B::set, &[rt::slice(&v_before, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
            continue 'l75;
        }
        v_head = rt::k(K + 8 /*  */).clone();
        'l77: for x76 in rt::iter(&rt::b(B::reversed, &[v_before.clone()], &[])?)? {
            v_word = x76;
            if (rt::contains(&rt::g(n::G_FAULT_FILLERS), &v_word)? || rt::contains(&rt::g(n::G_NOT_THE_THING), &v_word)?) {
                continue 'l77;
            }
            v_head = v_word.clone();
            break 'l77;
        }
        if (!rt::truthy(&v_head) || rt::contains(&rt::g(n::G_OTHERS), &v_head)? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_head)? || rt::contains(&rt::g(n::G_BODY_PART), &v_head)?) {
            continue 'l75;
        }
        if (rt::contains(&rt::g(n::G_NOT_THE_THING), &v_head)? || rt::contains(&rt::g(n::G_KEEPS_NOT_A_THING), &v_head)?) {
            continue 'l75;
        }
        if rt::contains(&rt::g(n::G_KEEPS_NOT_THEIR_THING), &v_head)? {
            continue 'l75;
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_OWNS), "search", &[v_text.clone()], &[])?) {
            continue 'l75;
        }
        v_phrase = V::set({ let mut t78 = rt::Set::default();
        for x79 in rt::iter(&v_before)? {
        let v_word = x79;
        if !(!rt::contains(&rt::g(n::G_FAULT_FILLERS), &v_word)? && !rt::contains(&rt::g(n::G_NOT_THE_THING), &v_word)?) { continue; }
        let y78 = v_word.clone();
        rt::set_put(&mut t78, y78)?;
        }
t78 });
        if (!rt::meets(&v_phrase, &rt::g(n::G_KEEPS_POSSESSIVE))? && !rt::meets(&v_phrase, &rt::g(n::G_KEEPS_OF_A_HOUSE))?) {
            continue 'l75;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__keeps_doing_it: rt::Sig = rt::Sig { name: "_keeps_doing_it", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The word a fault hangs on: the noun just before it, past the words that only join them.
///
/// "my career is stuck" is a career, "my washing machine has stopped working" is the machine,
/// and "my home wifi keeps dropping" is the wifi - which is what keeps a line about a part of
/// their life apart from a line about a machine that is in it.
pub fn _the_thing_it_hangs_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_back = V::Undef;
    let mut v__ = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::slice(&v_text, &V::None, &v_at, &V::None)?], &[])?;
    'l80: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_JOINING), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l80; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 8 /*  */).clone());
    }
    v_noun = rt::index(&v_words, &V::Int(-1))?;
    v_back = rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?;
    'l82: for x81 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v__ = x81;
        if !rt::truthy(&v_back) {
            break 'l82;
        }
        if rt::contains(rt::k(K + 20), &rt::index(&v_back, &V::Int(-1))?)? {
            return Ok(v_noun.clone());
        }
        if rt::contains(&rt::g(n::G_NOT_OWNED), &rt::index(&v_back, &V::Int(-1))?)? {
            return Ok(rt::k(K + 8 /*  */).clone());
        }
        let _ = rt::method(&v_back, "pop", &[], &[])?;
    }
    return Ok(rt::k(K + 8 /*  */).clone());
}
static SIG__the_thing_it_hangs_on: rt::Sig = rt::Sig { name: "_the_thing_it_hangs_on", params: &["text", "at"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_reads_as_someones_death, rt::import_from(crate::compose::badnews::ID, "reads_as_someones_death")?);
    rt::gset(n::G__setback_pool, rt::import_from(crate::memory::setback::ID, "pool")?);
    rt::gset(n::G__setback, rt::import_from(crate::memory::setback::ID, "reading")?);
    rt::gset(n::G_OTHERS, rt::b(B::frozenset, &[rt::k(K + 21).clone()], &[])?);
    rt::gset(n::G_THE_END_OF_A_THING, rt::k(K + 22).clone());
    rt::gset(n::G_A_THING_PACKED_UP, rt::k(K + 23).clone());
    rt::gset(n::G_THING_STATE, rt::k(K + 24).clone());
    rt::gset(n::G_GROWING, rt::b(B::frozenset, &[rt::split(rt::k(K + 25))?], &[])?);
    rt::gset(n::G_THING_STATE_ONLY, rt::pattern(&rt::add(&rt::add(rt::k(K + 26 /* \\b(?: */), &rt::g_checked(n::G_THING_STATE, "THING_STATE")?)?, rt::k(K + 27 /* )\\b */))?, &V::Int(64))?);
    rt::gset(n::G_THING, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 28), &rt::g_checked(n::G_THE_END_OF_A_THING, "THE_END_OF_A_THING")?)?, &rt::g_checked(n::G_A_THING_PACKED_UP, "A_THING_PACKED_UP")?)?, rt::k(K + 29 /* \n      |  */))?, &rt::g_checked(n::G_THING_STATE, "THING_STATE")?)?, rt::k(K + 30 /* \n    )\\b\n */))?, &V::Int(64))?);
    rt::gset(n::G_CANT_GET, rt::pattern(rt::k(K + 31), &V::Int(64))?);
    rt::gset(n::G_BODY, rt::pattern(rt::k(K + 32), &V::Int(64))?);
    rt::gset(n::G_FIGURATIVE, rt::pattern(rt::k(K + 33 /* \\b(?:pain(?:s|ful)?|sore(?:ness)?|stiff(?:ness)?)\\b */), &V::Int(0))?);
    rt::gset(n::G_NUISANCE, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G_BODY_PART, rt::b(B::frozenset, &[rt::k(K + 35).clone()], &[])?);
    rt::gset(n::G_ACUTE, rt::pattern(rt::k(K + 36), &V::Int(64))?);
    rt::gset(n::G_FRACTURE, rt::pattern(rt::k(K + 37 /* \\b(?:broken|fractures?|fractured)\\b */), &V::Int(0))?);
    rt::gset(n::G_BREAKS, rt::pattern(rt::k(K + 38), &V::Int(0))?);
    rt::gset(n::G_BONE, rt::b(B::frozenset, &[rt::k(K + 39).clone()], &[])?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::k(K + 40).clone()], &[])?);
    rt::gset(n::G_KEEPS_AT_IT, rt::pattern(rt::k(K + 41 /* \\b(?:keeps?|kept)\\s+([a-z]{3,}ing)\\b */), &V::Int(0))?);
    rt::gset(n::G_KEEPS_FINE, rt::b(B::frozenset, &[rt::k(K + 42).clone()], &[])?);
    rt::gset(n::G_KEEPS_NOT_A_THING, rt::b(B::frozenset, &[rt::k(K + 43).clone()], &[])?);
    rt::gset(n::G_KEEPS_NOT_THEIR_THING, rt::b(B::frozenset, &[rt::k(K + 44).clone()], &[])?);
    rt::gset(n::G_KEEPS_THEIRS, rt::b(B::frozenset, &[rt::k(K + 45).clone()], &[])?);
    rt::gset(n::G_KEEPS_POSSESSIVE, rt::b(B::frozenset, &[rt::k(K + 20).clone()], &[])?);
    rt::gset(n::G_KEEPS_OF_A_HOUSE, rt::b(B::frozenset, &[rt::k(K + 46).clone()], &[])?);
    rt::gset(n::G_NOT_THE_THING, rt::b(B::frozenset, &[rt::k(K + 47).clone()], &[])?);
    rt::gset(n::G_ASKS_TO_CHOOSE, rt::pattern(rt::k(K + 48), &V::Int(64))?);
    rt::gset(n::G_FLAT, rt::pattern(rt::k(K + 49), &V::Int(0))?);
    rt::gset(n::G_FLAT_SUBJECT, rt::b(B::frozenset, &[rt::k(K + 50).clone()], &[])?);
    rt::gset(n::G_JOINING, rt::b(B::frozenset, &[rt::k(K + 51).clone()], &[])?);
    rt::gset(n::G_NOT_OWNED, rt::b(B::frozenset, &[rt::k(K + 52).clone()], &[])?);
    rt::gset(n::G_DEATHWISH, rt::pattern(rt::k(K + 53), &V::Int(0))?);
    rt::gset(n::G_ODD_MARK, rt::add(&rt::k(K + 54 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone(), rt::k(K + 55 /* ’ */))?);
    rt::gset(n::G_DEAD_AS_VERY_AFTER, rt::b(B::frozenset, &[rt::k(K + 56).clone()], &[])?);
    rt::gset(n::G_PLEA, rt::pattern(rt::k(K + 57), &V::Int(0))?);
    rt::gset(n::G_MINE, rt::pattern(rt::k(K + 58 /* ^(?:i\\b|i'm\\b|im\\b|i've\\b|ive\\b|my\\b|our\\b) */), &V::Int(0))?);
    rt::gset(n::G_OWNER_END, rt::k(K + 59).clone());
    rt::gset(n::G_someone_elses, rt::def(&SIG_someone_elses, vec![], self::someone_elses));
    rt::gset(n::G_OWNS, rt::pattern(rt::k(K + 60 /* \\b(?:my|our|mine|ours|the|this|that|it|its|it's)\\b */), &V::Int(0))?);
    rt::gset(n::G_FAULT_FILLERS, rt::b(B::frozenset, &[rt::k(K + 61).clone()], &[])?);
    rt::gset(n::G__the_fault_hangs_on, rt::def(&SIG__the_fault_hangs_on, vec![], self::_the_fault_hangs_on));
    rt::gset(n::G_DURATION, rt::pattern(rt::k(K + 62), &V::Int(64))?);
    rt::gset(n::G_BROKEN, rt::k(K + 63).clone());
    rt::gset(n::G_BROKEN_TIME, V::tuple({ let mut l83: Vec<V> = Vec::new();
    for x84 in rt::iter(&rt::g_checked(n::G_BROKEN, "BROKEN")?)? {
    let v_line = x84;
    if !!rt::contains(&v_line, rt::k(K + 64 /* How long */))? { continue; }
    l83.push(v_line.clone());
    }
l83 }));
    rt::gset(n::G_A_DECLINE, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 65), &rt::g_checked(n::G_THE_END_OF_A_THING, "THE_END_OF_A_THING")?)?, &rt::g_checked(n::G_A_THING_PACKED_UP, "A_THING_PACKED_UP")?)?, rt::k(K + 66 /* \n)\\b */))?, &V::Int(64))?);
    rt::gset(n::G_DECLINE, rt::k(K + 67).clone());
    rt::gset(n::G_STILL_FAILING, rt::pattern(rt::k(K + 68), &V::Int(0))?);
    rt::gset(n::G_DECLINE_TIME, rt::k(K + 69).clone());
    rt::gset(n::G__only_the_decline, rt::def(&SIG__only_the_decline, vec![], self::_only_the_decline));
    rt::gset(n::G_SORE, rt::k(K + 70).clone());
    rt::gset(n::G_SORE_TIME, rt::add(rt::k(K + 71), &V::tuple({ let mut l85: Vec<V> = Vec::new();
    for x86 in rt::iter(&rt::g_checked(n::G_SORE, "SORE")?)? {
    let v_line = x86;
    if !!rt::contains(&v_line, rt::k(K + 64 /* How long */))? { continue; }
    l85.push(v_line.clone());
    }
l85 }))?);
    rt::gset(n::G_STRAIN, rt::k(K + 72).clone());
    rt::gset(n::G_STRAIN_TIME, V::tuple({ let mut l87: Vec<V> = Vec::new();
    for x88 in rt::iter(&rt::g_checked(n::G_STRAIN, "STRAIN")?)? {
    let v_line = x88;
    if !!rt::contains(&v_line, rt::k(K + 64 /* How long */))? { continue; }
    l87.push(v_line.clone());
    }
l87 }));
    rt::gset(n::G_SORE_NEXT, rt::k(K + 73).clone());
    rt::gset(n::G_BROKEN_NEXT, rt::k(K + 74).clone());
    rt::gset(n::G_STRAIN_NEXT, rt::k(K + 75).clone());
    rt::gset(n::G_DETAIL, rt::pattern(rt::k(K + 76), &V::Int(64))?);
    rt::gset(n::G_TRIGGER, rt::pattern(rt::k(K + 77), &V::Int(64))?);
    rt::gset(n::G__NOT_A_STRAIN_DETAIL, rt::pattern(rt::k(K + 78), &V::Int(0))?);
    rt::gset(n::G_answers_a_strain_question, rt::def(&SIG_answers_a_strain_question, vec![V::Undef, V::None], self::answers_a_strain_question));
    rt::gset(n::G__A_SENTENCE, rt::pattern(rt::k(K + 79), &V::Int(0))?);
    rt::gset(n::G__A_HEDGE, rt::b(B::frozenset, &[rt::k(K + 80).clone()], &[])?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__answers_a_strain_question, rt::def(&SIG__answers_a_strain_question, vec![V::Undef, V::None], self::_answers_a_strain_question));
    rt::gset(n::G__A_LENGTH_OF_TIME, rt::pattern(rt::k(K + 81), &V::Int(0))?);
    rt::gset(n::G__a_length_of_time, rt::def(&SIG__a_length_of_time, vec![V::Undef, V::None], self::_a_length_of_time));
    rt::gset(n::G__a_card_answers, rt::def(&SIG__a_card_answers, vec![], self::_a_card_answers));
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G__said_already, rt::def(&SIG__said_already, vec![], self::_said_already));
    rt::gset(n::G_ALREADY_TRIED, rt::pattern(rt::k(K + 82), &V::Int(0))?);
    rt::gset(n::G_pool, rt::def(&SIG_pool, vec![V::Undef, V::Undef, V::None], self::pool));
    rt::gset(n::G__shape_on_the_table, rt::def(&SIG__shape_on_the_table, vec![], self::_shape_on_the_table));
    rt::gset(n::G_IT, rt::pattern(rt::k(K + 83 /* \\b(?:it|its|it's|this|that|these|those)\\b */), &V::Int(0))?);
    rt::gset(n::G_MINE_AGAIN, rt::pattern(rt::k(K + 84 /* \\bmy\\s+([a-z']+) */), &V::Int(0))?);
    rt::gset(n::G__points_at_it, rt::def(&SIG__points_at_it, vec![], self::_points_at_it));
    rt::gset(n::G__shape_answered, rt::def(&SIG__shape_answered, vec![], self::_shape_answered));
    rt::gset(n::G_WHAT_IT_DOES, rt::pattern(rt::k(K + 85 /* what\\s+it\\s+does|what's\\s+it\\s+doing|what\\s+is\\s+it\\s+doing */), &V::Int(2))?);
    rt::gset(n::G_carried_on, rt::def(&SIG_carried_on, vec![V::Undef, V::None, V::None], self::carried_on));
    rt::gset(n::G_reads_as_trouble, rt::def(&SIG_reads_as_trouble, vec![V::Undef, V::None, rt::k(K + 8 /*  */).clone()], self::reads_as_trouble));
    rt::gset(n::G_WANTING_OR_PRAISE, rt::pattern(rt::k(K + 86), &V::Int(64))?);
    rt::gset(n::G__without_wanting_or_praise, rt::def(&SIG__without_wanting_or_praise, vec![], self::_without_wanting_or_praise));
    rt::gset(n::G__without_a_dead_that_only_means_very, rt::def(&SIG__without_a_dead_that_only_means_very, vec![], self::_without_a_dead_that_only_means_very));
    rt::gset(n::G_ANIMAL_MODIFIERS, rt::b(B::frozenset, &[rt::k(K + 87).clone()], &[])?);
    rt::gset(n::G_NOT_A_MODIFIER, rt::b(B::frozenset, &[rt::k(K + 88).clone()], &[])?);
    rt::gset(n::G__someone_is_the_subject, rt::def(&SIG__someone_is_the_subject, vec![], self::_someone_is_the_subject));
    rt::gset(n::G__the_noun_before, rt::def(&SIG__the_noun_before, vec![], self::_the_noun_before));
    rt::gset(n::G__a_fault_of_a_thing, rt::def(&SIG__a_fault_of_a_thing, vec![], self::_a_fault_of_a_thing));
    rt::gset(n::G__names_a_body_part, rt::def(&SIG__names_a_body_part, vec![], self::_names_a_body_part));
    rt::gset(n::G__figurative_passes, rt::def(&SIG__figurative_passes, vec![], self::_figurative_passes));
    rt::gset(n::G__shape, rt::def(&SIG__shape, vec![V::Undef, V::None], self::_shape));
    rt::gset(n::G__keeps_doing_it, rt::def(&SIG__keeps_doing_it, vec![], self::_keeps_doing_it));
    rt::gset(n::G__the_thing_it_hangs_on, rt::def(&SIG__the_thing_it_hangs_on, vec![], self::_the_thing_it_hangs_on));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
