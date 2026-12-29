//! Generated from `bot/knowledge/opinions.py` by tools/py2rs.py.
//!
//! Opinions and small choices: the bot's own taste, given briefly and with a reason.
//!
//! People ask the bot what it thinks more often than they ask it for a fact: "cats or dogs?",
//! "what do you think is the best season", "is it worth learning an instrument at 45". STYLE.md
//! allows the bot to have tastes, so this domain keeps them as data, one Entry per subject, and
//! answers only when the line really is a question or a choice: a statement that merely mentions
//! the subject ("my favourite season is autumn", "we split the bill") is left to the modules that
//! can help with it.
//!
//! Two shapes of entry:
//! * a plain subject ("season", "pizza topping") answers an opinion question about it;
//! * `_either` pairs two everyday things and answers only when the line is a choice between them,
//!   in either order ("tea or coffee", "which is better, paper or an e-reader").

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 234;
const K: u32 = 40214;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 19597;
    pub const G_the_book_is_a_reservation: u32 = 19598;
    pub const G_asks_where_a_shop_answers: u32 = 19599;
    pub const G_entry: u32 = 19600;
    pub const G_ANSWERS: u32 = 19601;
    pub const G_ASK_MARKERS: u32 = 19602;
    pub const G_OWN_OPINION: u32 = 19603;
    pub const G_FIRST_PERSON: u32 = 19604;
    pub const G_INTENT: u32 = 19605;
    pub const G_EXPLAINS: u32 = 19606;
    pub const G__A_PART: u32 = 19607;
    pub const G__A_JOB: u32 = 19608;
    pub const G__BUYING: u32 = 19609;
    pub const G__worth_an_appliance: u32 = 19610;
    pub const G__GADGET_TIPS: u32 = 19611;
    pub const G__VERDICT_ASK: u32 = 19612;
    pub const G__THE_VERDICT: u32 = 19613;
    pub const G__gadget_view: u32 = 19614;
    pub const G__asked: u32 = 19615;
    pub const G_CHOICE: u32 = 19616;
    pub const G_TASTE: u32 = 19617;
    pub const G_CHOICE_ASKS: u32 = 19618;
    pub const G_CHOICE_IN_WORDS: u32 = 19619;
    pub const G_CHOICE_ASK_WORDS: u32 = 19620;
    pub const G__is_a_choice: u32 = 19621;
    pub const G__names: u32 = 19622;
    pub const G_OWN_BUYING_ANSWER: u32 = 19623;
    pub const G_NOT_A_BUYING_ASK: u32 = 19624;
    pub const G_DISPOSAL: u32 = 19625;
    pub const G_A_JOB_ON_IT: u32 = 19626;
    pub const G_TRADES: u32 = 19627;
    pub const G_FAULT: u32 = 19628;
    pub const G__either: u32 = 19629;
    pub const G__already_on_instruments: u32 = 19630;
    pub const G_TOO_LATE: u32 = 19631;
    pub const G_DRUMS: u32 = 19632;
    pub const G_OTHER_INSTRUMENTS: u32 = 19633;
    pub const G__on_drums: u32 = 19634;
    pub const G_HEALTH_ASK: u32 = 19635;
    pub const G__tea_or_coffee: u32 = 19636;
    pub const G_INSTRUMENTS: u32 = 19637;
    pub const G_INSTRUMENT_GENERIC: u32 = 19638;
    pub const G__named_instrument: u32 = 19639;
    pub const G__instrument_table: u32 = 19640;
    pub const G_INSTRUMENT_WORDS: u32 = 19641;
    pub const G_INSTRUMENT_LOOKBACK: u32 = 19642;
    pub const G__an_instrument_is_in_play: u32 = 19643;
    pub const G__practise_first: u32 = 19644;
    pub const G__drums_start: u32 = 19645;
    pub const G__start_instrument: u32 = 19646;
    pub const G__how_long_song: u32 = 19647;
    pub const G__how_often_at_it: u32 = 19648;
    pub const G_CANT_DECIDE: u32 = 19649;
    pub const G__best_season: u32 = 19650;
    pub const G_OUT_ALL_DAY: u32 = 19651;
    pub const G_CAT_WINS: u32 = 19652;
    pub const G_DOG_WINS: u32 = 19653;
    pub const G_TRAIN_WORDS: u32 = 19654;
    pub const G_TRAIN_COMPARE: u32 = 19655;
    pub const G_CAT_ON_A_DIMENSION: u32 = 19656;
    pub const G_DOG_ON_A_DIMENSION: u32 = 19657;
    pub const G__cats_or_dogs: u32 = 19658;
    pub const G_DOG_TRADE: u32 = 19659;
    pub const G_RABBIT_TRADE: u32 = 19660;
    pub const G_GUINEA_PIG_TRADE: u32 = 19661;
    pub const G_HAMSTER_TRADE: u32 = 19662;
    pub const G_CAT_TRADE: u32 = 19663;
    pub const G_CAT_WORDS: u32 = 19664;
    pub const G_CAT_EQUIPMENT: u32 = 19665;
    pub const G_MOVE_TRADE: u32 = 19666;
    pub const G_CAR_TRADE: u32 = 19667;
    pub const G_COURSE_TRADE: u32 = 19668;
    pub const G_QUALIFIED: u32 = 19669;
    pub const G_TWO_WAYS: u32 = 19670;
    pub const G_DECISION_SUBJECTS: u32 = 19671;
    pub const G_STUCK_SHAPES: u32 = 19672;
    pub const G_DECIDE_WORDS: u32 = 19673;
    pub const G_MADE_UP: u32 = 19674;
    pub const G__says_one_of: u32 = 19675;
    pub const G_A_NEW_ONE: u32 = 19676;
    pub const G__WHAT_TO_BUY: u32 = 19677;
    pub const G__TWO_OF_THEM: u32 = 19678;
    pub const G_CAT_VERDICT_SHAPES: u32 = 19679;
    pub const G__ANOTHER_CATS_QUESTION: u32 = 19680;
    pub const G__not_another_cats_question: u32 = 19681;
    pub const G__deciding: u32 = 19682;
    pub const G__NORMAL_ASK: u32 = 19683;
    pub const G__NORMAL_SUBJECTS: u32 = 19684;
    pub const G__NORMAL_WORDS: u32 = 19685;
    pub const G__the_normal_answer: u32 = 19686;
    pub const G__a_table_bills_line: u32 = 19687;
    pub const G__A_MANNERS_WORD: u32 = 19688;
    pub const G__A_TABLE_BILL: u32 = 19689;
    pub const G__A_SHARED_HOME: u32 = 19690;
    pub const G_ENTRIES: u32 = 19691;
    pub const G__rule_of_thumb: u32 = 19692;
}


/// The buy-it-or-not rule for a machine the table has no row for, worded about its name.
///
/// The generic sentence was the answer to "is a dishwasher worth it", and a rule of thumb that
/// opens "Worth it if you would use it three times a week" never says which machine it is
/// talking about, so the reader has to check it is their question. The name in their line is
/// the cheapest way to say yes, this one.
pub fn _worth_an_appliance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_names = V::Undef;
    let mut v_said = V::Undef;
    let mut v_other = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_article = V::Undef;
    let mut v_subject = V::Undef;
    v_names = rt::k(K + 0).clone();
    v_said = rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if ({ let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::g(n::G__A_PART))? {
    let v_part = x8;
    if rt::contains(&v_said, &v_part)? { r7 = true; break 'g7; }
    }
r7 } && { let mut r9 = false;
    'g9: for x10 in rt::iter(&rt::g(n::G__A_JOB))? {
    let v_job = x10;
    if rt::contains(&v_said, &v_job)? { r9 = true; break 'g9; }
    }
r9 } && !{ let mut r11 = false;
    'g11: for x12 in rt::iter(&rt::g(n::G__BUYING))? {
    let v_buy = x12;
    if rt::contains(&v_said, &v_buy)? { r11 = true; break 'g11; }
    }
r11 }) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 4 /* heat pump */))? && (rt::contains(&v_said, rt::k(K + 5 /* dryer */))? || rt::contains(&v_said, rt::k(K + 6 /* drier */))?) && { let mut r13 = false;
    'g13: for x14 in rt::iter(&rt::add(&rt::g(n::G__BUYING), rt::k(K + 7))?)? {
    let v_buy = x14;
    if rt::contains(&v_said, &v_buy)? { r13 = true; break 'g13; }
    }
r13 }) {
        return Ok(V::None);
    }
    'l16: for x15 in rt::iter(rt::k(K + 8))? {
        v_other = x15;
        v_said = rt::method(&v_said, "replace", &[v_other.clone(), rt::k(K + 9 /*   */).clone()], &[])?;
    }
    v_thing = V::None;
    'l18: for x17 in rt::iter(&v_names)? {
        v_forms = x17;
        if { let mut r19 = false;
        'g19: for x20 in rt::iter(&v_forms)? {
        let v_form = x20;
        if rt::contains(&v_said, &v_form)? { r19 = true; break 'g19; }
        }
r19 } {
            v_thing = rt::index(&v_forms, &V::Int(0))?;
            if rt::contains(rt::k(K + 10), &rt::index(&v_forms, &V::Int(0))?)? {
                v_thing = if rt::contains(&v_said, rt::k(K + 11 /* vacuum */))? { rt::k(K + 12 /* vacuum cleaner */).clone() } else { rt::k(K + 13 /* hoover */).clone() };
            }
            break 'l18;
        }
    }
    v_article = if (rt::truthy(&v_thing) && rt::contains(rt::k(K + 14 /* aeiou */), &rt::index(&v_thing, &V::Int(0))?)?) { rt::k(K + 15 /* an */).clone() } else { rt::k(K + 16 /* a */).clone() };
    v_subject = if rt::truthy(&v_thing) { { let mut s21 = String::new(); rt::push_str(&mut s21, &v_article); s21.push_str(" "); rt::push_str(&mut s21, &v_thing); V::from(s21) } } else { rt::k(K + 17 /* it */).clone() };
    return Ok({ let mut s22 = String::new(); rt::push_str(&mut s22, &if rt::truthy(&v_thing) { rt::method(&v_subject, "capitalize", &[], &[])? } else { rt::k(K + 18 /* It */).clone() }); s22.push_str(" is worth it if you would use it three times a week or more and it saves a job you dislike; skip it otherwise, because it takes up a cupboard. Buy the cheap one first, because most of these are replaced by a better model you only learn you wanted after a year of using the first."); V::from(s22) });
}
static SIG__worth_an_appliance: rt::Sig = rt::Sig { name: "_worth_an_appliance", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A tip for the machine they already have, or a verdict when it is the machine being judged.
///
/// "what do you think of my new blender" asks for a view, so it keeps the counter-space test.
/// "i've got an air fryer" asks nothing and is asking what to do with it, so it gets the one tip
/// that machine needs. A machine the table does not name gets the verdict, which is still true
/// of anything.
pub fn _gadget_view(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_tip = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 9 /*   */), { let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&{ let o25 = rt::get(&{ let o27 = v_understood.clone(); if rt::truthy(&o27) { o27 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* words */))?; if rt::truthy(&o25) { o25 } else { rt::k(K + 19).clone() } })? {
    let v_word = x24;
    l23.push(rt::str(&v_word));
    }
l23 })?)?;
    if !rt::truthy(&v_said) {
        v_said = rt::lower(&rt::str(&{ let o28 = rt::get(&{ let o30 = v_understood.clone(); if rt::truthy(&o30) { o30 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 1 /*  */).clone() } }))?;
    }
    if { let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::g(n::G__VERDICT_ASK))? {
    let v_ask = x32;
    if rt::contains(&v_said, &v_ask)? { r31 = true; break 'g31; }
    }
r31 } {
        return Ok(rt::g(n::G__THE_VERDICT));
    }
    'l34: for x33 in rt::iter(&rt::g(n::G__GADGET_TIPS))? {
        let w35 = x33;
        let u35 = rt::unpack(&w35, 2)?;
        v_forms = u35[0].clone();
        v_tip = u35[1].clone();
        if { let mut r36 = false;
        'g36: for x37 in rt::iter(&v_forms)? {
        let v_form = x37;
        if rt::contains(&v_said, &v_form)? { r36 = true; break 'g36; }
        }
r36 } {
            return Ok(v_tip.clone());
        }
    }
    return Ok(rt::g(n::G__THE_VERDICT));
}
static SIG__gadget_view: rt::Sig = rt::Sig { name: "_gadget_view", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A reply, but only to a line that asks: a statement about the same subject passes.
pub fn _asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_answer = V::Undef;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_reply = v_reply.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_full = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[{ let o38 = rt::get(&v_understood, rt::k(K + 20 /* words */))?; if rt::truthy(&o38) { o38 } else { rt::k(K + 19).clone() } }], &[])?;
    v_text = rt::lower(&rt::str(&{ let o39 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o39) { o39 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G_EXPLAINS), "match", &[v_text.clone()], &[])?) && !rt::meets(&v_words, &rt::const_set(rt::k(K + 21), true))?) {
        return Ok(V::None);
    }
    v_said = { static SIG: rt::Sig = rt::Sig { name: "said", params: &[], positional: 0, vararg: false, kwarg: false }; let defaults = vec![]; let v_memory = v_memory.clone(); let v_reply = v_reply.clone(); let v_understood = v_understood.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    return Ok(if rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?) { rt::call(&v_reply.clone(), &[v_memory.clone(), v_understood.clone()], &[])? } else { v_reply.clone() });
}) };
    if rt::eq_str(&rt::get(&v_understood, rt::k(K + 23 /* kind */))?, "question") {
        return Ok(rt::call(&v_said.clone(), &[], &[])?);
    }
    v_words = { let o40 = rt::get(&v_understood, rt::k(K + 20 /* words */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 19).clone() } };
    v_line = rt::method(rt::k(K + 9 /*   */), "join", &[{ let o41 = rt::get(&v_understood, rt::k(K + 20 /* words */))?; if rt::truthy(&o41) { o41 } else { rt::k(K + 19).clone() } }], &[])?;
    v_full = rt::lower(&rt::str(&{ let o42 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o42) { o42 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if ({ let mut r43 = false;
    'g43: for x44 in rt::iter(&rt::g(n::G_INTENT))? {
    let v_marker = x44;
    if rt::contains(&v_line, &v_marker)? { r43 = true; break 'g43; }
    }
r43 } || { let mut r45 = false;
    'g45: for x46 in rt::iter(&rt::g(n::G_INTENT))? {
    let v_marker = x46;
    if rt::contains(&v_full, &v_marker)? { r45 = true; break 'g45; }
    }
r45 }) {
        return Ok(rt::call(&v_said.clone(), &[], &[])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_OWN_OPINION), "search", &[v_full.clone()], &[])?) && !rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::const_set(rt::k(K + 24), true))?) {
        return Ok(V::None);
    }
    if rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_ASK_MARKERS))? {
        return Ok(rt::call(&v_said.clone(), &[], &[])?);
    }
    if (rt::le(&V::int(rt::len(&v_words)?), &V::Int(6))? && !rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_FIRST_PERSON))?) {
        return Ok(rt::call(&v_said.clone(), &[], &[])?);
    }
    return Ok(V::None);
}) };
    return Ok(v_answer.clone());
}
static SIG__asked: rt::Sig = rt::Sig { name: "_asked", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the line compares two things: a choice word, or a question that picks one.
///
/// "im 34 and still renting, should i be buying" names both halves and asks which, without any
/// "or" in it.
pub fn _is_a_choice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if rt::meets(&rt::b(B::set, &[{ let o47 = rt::get(&v_understood, rt::k(K + 20 /* words */))?; if rt::truthy(&o47) { o47 } else { rt::k(K + 19).clone() } }], &[])?, &rt::g(n::G_CHOICE))? {
        return Ok(V::Bool(true));
    }
    v_text = rt::add(&rt::add(rt::k(K + 9 /*   */), &rt::lower(&rt::method(rt::k(K + 9 /*   */), "join", &[{ let o48 = rt::get(&v_understood, rt::k(K + 20 /* words */))?; if rt::truthy(&o48) { o48 } else { rt::k(K + 19).clone() } }], &[])?)?)?, rt::k(K + 9 /*   */))?;
    return Ok(V::Bool({ let mut r49 = false;
    'g49: for x50 in rt::iter(&rt::g(n::G_CHOICE_ASKS))? {
    let v_phrase = x50;
    if rt::contains(&v_text, &v_phrase)? { r49 = true; break 'g49; }
    }
r49 }));
}
static SIG__is_a_choice: rt::Sig = rt::Sig { name: "_is_a_choice", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names one of these things, in any of the ways people write it.
pub fn _names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_options = a[1].clone();
    let mut v_text = V::Undef;
    v_text = { let o52 = rt::method(rt::k(K + 9 /*   */), "join", &[{ let o53 = rt::get(&v_understood, rt::k(K + 20 /* words */))?; if rt::truthy(&o53) { o53 } else { rt::k(K + 19).clone() } }], &[])?; if rt::truthy(&o52) { o52 } else { rt::str(&{ let o51 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o51) { o51 } else { rt::k(K + 1 /*  */).clone() } }) } };
    v_text = rt::add(&rt::add(rt::k(K + 9 /*   */), &rt::lower(&v_text)?)?, rt::k(K + 9 /*   */))?;
    return Ok(V::Bool({ let mut r54 = false;
    'g54: for x55 in rt::iter(&v_options)? {
    let v_option = x55;
    if rt::contains(&v_text, &v_option)? { r54 = true; break 'g54; }
    }
r54 }));
}
static SIG__names: rt::Sig = rt::Sig { name: "_names", params: &["understood", "options"], positional: 2, vararg: false, kwarg: false };

/// A pick between two everyday things, in either order, only when the line is a choice.
///
/// Both things have to be named and a word that makes it a comparison has to be there too
/// ("tea or coffee", "coffee vs tea", "which is better"), so a line that merely mentions both
/// ("my cat keeps chasing the dog", "hotter in summer than in winter") is not a question.
///
/// A choice outranks a plain entry that only noticed one half of it ("should i get a cat or a
/// dog" beats the kitten shopping list) through one point of bias, not by putting the choice
/// words in the key: "or" and "which" are in half the language, and an entry that matches them
/// is a match the answers lane then has to pass on.
pub fn _either(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_id = a[0].clone();
    let mut v_a = a[1].clone();
    let mut v_b = a[2].clone();
    let mut v_reply = a[3].clone();
    let mut v_avoid = a[4].clone();
    let mut v_bias = a[5].clone();
    let mut v_answer = V::Undef;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_a = v_a.clone(); let v_b = v_b.clone(); let v_reply = v_reply.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_is_a_choice(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&self::_names(&[v_understood.clone(), v_a.clone()])?) && rt::truthy(&self::_names(&[v_understood.clone(), v_b.clone()])?)) {
        return Ok(V::None);
    }
    v_said = rt::call(&self::_asked(&[v_reply.clone()])?, &[v_memory.clone(), v_understood.clone()], &[])?;
    if !rt::is_none(&v_said) {
        return Ok(v_said.clone());
    }
    v_words = rt::b(B::set, &[{ let o56 = rt::get(&v_understood, rt::k(K + 20 /* words */))?; if rt::truthy(&o56) { o56 } else { rt::k(K + 19).clone() } }], &[])?;
    v_text = rt::lower(&rt::str(&{ let o57 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_CHOICE_IN_WORDS), v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_FIRST_PERSON))? && !rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_CHOICE_ASK_WORDS))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_OWN_OPINION), "search", &[v_text.clone()], &[])?) && !rt::meets(&v_words, &rt::const_set(rt::k(K + 24), true))?) {
        return Ok(V::None);
    }
    return Ok(if rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?) { rt::call(&v_reply.clone(), &[v_memory.clone(), v_understood.clone()], &[])? } else { v_reply.clone() });
}) };
    return Ok(crate::knowledge::lookup::entry(&[v_id.clone(), V::tuple(vec![v_a.clone(), v_b.clone()]), v_answer.clone(), v_avoid.clone(), rt::add(&v_bias, &V::Int(1))?, rt::add(&rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g(n::G_CHOICE)], &[])?], &[])?, &rt::g(n::G_CHOICE_ASKS))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
}
static SIG__either: rt::Sig = rt::Sig { name: "_either", params: &["id", "a", "b", "reply", "avoid", "bias"], positional: 6, vararg: false, kwarg: false };

/// True when the bot's last turn was already about learning an instrument.
pub fn _already_on_instruments(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 25 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_last = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::str(&{ let o59 = rt::get(&v_last, rt::k(K + 26 /* bot */))?; if rt::truthy(&o59) { o59 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::Bool((rt::contains(&v_said, rt::k(K + 28 /* 15–20 minutes */))? || rt::contains(&v_said, rt::k(K + 29 /* learning an instrument */))? || rt::contains(&v_said, rt::k(K + 27 /* four chords */))?)));
}
static SIG__already_on_instruments: rt::Sig = rt::Sig { name: "_already_on_instruments", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when this line, or a line or two back, is about drums rather than a guitar.
pub fn _on_drums(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if rt::truthy(&self::_names(&[v_understood.clone(), rt::g(n::G_DRUMS)])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_names(&[v_understood.clone(), rt::g(n::G_OTHER_INSTRUMENTS)])?) {
        return Ok(V::Bool(false));
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 25 /* turns */))? } else { V::None };
    'l61: for x60 in rt::iter(&rt::b(B::reversed, &[if rt::isa(&v_turns, &[B::list]) { rt::slice(&v_turns, &rt::neg(&rt::g(n::G_INSTRUMENT_LOOKBACK))?, &V::None, &V::None)? } else { V::list(vec![]) }], &[])?)? {
        v_turn = x60;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l61;
        }
        if rt::contains(&rt::lower(&rt::str(&{ let o62 = rt::get(&v_turn, rt::k(K + 26 /* bot */))?; if rt::truthy(&o62) { o62 } else { rt::k(K + 1 /*  */).clone() } }))?, rt::k(K + 30 /* practice pad */))? {
            return Ok(V::Bool(true));
        }
        v_said = rt::lower(&rt::str(&{ let o63 = rt::get(&v_turn, rt::k(K + 26 /* bot */))?; if rt::truthy(&o63) { o63 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if rt::contains(&v_said, rt::k(K + 31 /* basic beat */))? {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&self::_names(&[{ let mut d64 = rt::Dict::default();
rt::dict_put(&mut d64, rt::k(K + 3 /* text */).clone(), rt::str(&{ let o65 = rt::get(&v_turn, rt::k(K + 32 /* user */))?; if rt::truthy(&o65) { o65 } else { rt::k(K + 1 /*  */).clone() } }))?;
V::dict(d64) }, rt::g(n::G_DRUMS)])?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&self::_names(&[{ let mut d66 = rt::Dict::default();
rt::dict_put(&mut d66, rt::k(K + 3 /* text */).clone(), rt::str(&{ let o67 = rt::get(&v_turn, rt::k(K + 32 /* user */))?; if rt::truthy(&o67) { o67 } else { rt::k(K + 1 /*  */).clone() } }))?;
V::dict(d66) }, rt::g(n::G_OTHER_INSTRUMENTS)])?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__on_drums: rt::Sig = rt::Sig { name: "_on_drums", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Tea or coffee: a taste, unless the line asks which one is better for you.
pub fn _tea_or_coffee(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&self::_names(&[v_understood.clone(), rt::g(n::G_HEALTH_ASK)])?)) {
        return Ok(rt::k(K + 33).clone());
    }
    return Ok(rt::k(K + 34).clone());
}
static SIG__tea_or_coffee: rt::Sig = rt::Sig { name: "_tea_or_coffee", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Which of the instrument answers this line is about, or None for one we do not cover.
pub fn _named_instrument(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_table = V::Undef;
    'l69: for x68 in rt::iter(&rt::method(&rt::g(n::G_INSTRUMENTS), "items", &[], &[])?)? {
        let w70 = x68;
        let u70 = rt::unpack(&w70, 2)?;
        v_key = u70[0].clone();
        v_table = u70[1].clone();
        if rt::truthy(&self::_names(&[v_understood.clone(), rt::index(&v_table, rt::k(K + 35 /* names */))?])?) {
            return Ok(v_table.clone());
        }
    }
    return Ok(V::None);
}
static SIG__named_instrument: rt::Sig = rt::Sig { name: "_named_instrument", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The instrument this conversation is about, the named one first, then the last answer's.
pub fn _instrument_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_table = V::Undef;
    let mut v_asked = V::Undef;
    v_named = self::_named_instrument(&[v_understood.clone()])?;
    if !rt::is_none(&v_named) {
        return Ok(v_named.clone());
    }
    if rt::truthy(&self::_names(&[v_understood.clone(), rt::g(n::G_OTHER_INSTRUMENTS)])?) {
        return Ok(rt::g(n::G_INSTRUMENT_GENERIC));
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 25 /* turns */))? } else { V::None };
    'l72: for x71 in rt::iter(&rt::b(B::reversed, &[if rt::isa(&v_turns, &[B::list]) { rt::slice(&v_turns, &rt::neg(&rt::g(n::G_INSTRUMENT_LOOKBACK))?, &V::None, &V::None)? } else { V::list(vec![]) }], &[])?)? {
        v_turn = x71;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l72;
        }
        v_said = rt::lower(&rt::str(&{ let o73 = rt::get(&v_turn, rt::k(K + 26 /* bot */))?; if rt::truthy(&o73) { o73 } else { rt::k(K + 1 /*  */).clone() } }))?;
        'l75: for x74 in rt::iter(&rt::method(&rt::g(n::G_INSTRUMENTS), "values", &[], &[])?)? {
            v_table = x74;
            if rt::contains(&v_said, &rt::index(&v_table, rt::k(K + 36 /* hint */))?)? {
                return Ok(v_table.clone());
            }
        }
        v_asked = rt::str(&{ let o76 = rt::get(&v_turn, rt::k(K + 32 /* user */))?; if rt::truthy(&o76) { o76 } else { rt::k(K + 1 /*  */).clone() } });
        if rt::truthy(&v_asked) {
            'l78: for x77 in rt::iter(&rt::method(&rt::g(n::G_INSTRUMENTS), "values", &[], &[])?)? {
                v_table = x77;
                if rt::truthy(&self::_names(&[{ let mut d79 = rt::Dict::default();
rt::dict_put(&mut d79, rt::k(K + 3 /* text */).clone(), v_asked.clone())?;
V::dict(d79) }, rt::index(&v_table, rt::k(K + 35 /* names */))?])?) {
                    return Ok(v_table.clone());
                }
            }
        }
    }
    return Ok(rt::g(n::G_INSTRUMENT_GENERIC));
}
static SIG__instrument_table: rt::Sig = rt::Sig { name: "_instrument_table", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when this line, or something said a line or two back, names an instrument.
///
/// "practice" and "practise" are ordinary words, and the practise answer is about an
/// instrument — the embouchure, the bow, the hand position. Without this the answer went to
/// "what can i cook to practice" and to "what should i practice first" with no subject at
/// all, in a conversation about nothing musical. Three ways the instrument can be in play:
/// named here ("what should i practise first on the violin"), named in the answer just given
/// (the guitar answer says "four chords"), or named in a line just before it ("im learning
/// the violin", then "what should i practice first").
pub fn _an_instrument_is_in_play(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    if rt::truthy(&self::_names(&[v_understood.clone(), rt::g(n::G_INSTRUMENT_WORDS)])?) {
        return Ok(V::Bool(true));
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 25 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    v_said = rt::k(K + 9 /*   */).clone();
    'l81: for x80 in rt::iter(&rt::slice(&v_turns, &rt::neg(&rt::g(n::G_INSTRUMENT_LOOKBACK))?, &V::None, &V::None)?)? {
        v_turn = x80;
        if rt::isa(&v_turn, &[B::dict]) {
            let z82 = rt::add(&rt::add(&rt::add(&rt::str(&{ let o83 = rt::get(&v_turn, rt::k(K + 32 /* user */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 1 /*  */).clone() } }), rt::k(K + 9 /*   */))?, &rt::str(&{ let o84 = rt::get(&v_turn, rt::k(K + 26 /* bot */))?; if rt::truthy(&o84) { o84 } else { rt::k(K + 1 /*  */).clone() } }))?, rt::k(K + 9 /*   */))?;
            rt::iadd(&mut v_said, &z82)?;
        }
    }
    v_said = rt::lower(&v_said)?;
    return Ok(V::Bool({ let mut r85 = false;
    'g85: for x86 in rt::iter(&rt::g(n::G_INSTRUMENT_WORDS))? {
    let v_word = x86;
    if rt::contains(&v_said, &v_word)? { r85 = true; break 'g85; }
    }
r85 }));
}
static SIG__an_instrument_is_in_play: rt::Sig = rt::Sig { name: "_an_instrument_is_in_play", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What to practise in the first week, for the instrument this line (or the last one) named.
pub fn _practise_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_table = V::Undef;
    if rt::truthy(&self::_on_drums(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(rt::k(K + 37).clone());
    }
    v_table = self::_instrument_table(&[v_memory.clone(), v_understood.clone()])?;
    if (rt::is(&v_table, &rt::g(n::G_INSTRUMENT_GENERIC)) && !rt::truthy(&self::_an_instrument_is_in_play(&[v_memory.clone(), v_understood.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(rt::index(&v_table, rt::k(K + 38 /* practise */))?);
}
static SIG__practise_first: rt::Sig = rt::Sig { name: "_practise_first", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The drums version of the adult-beginner take: a beat in weeks, no kit to start.
pub fn _drums_start(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_too_late = a[0].clone();
    let mut v_first = V::Undef;
    v_first = if rt::truthy(&v_too_late) { rt::k(K + 39 /* Not too late at all.  */).clone() } else { rt::k(K + 1 /*  */).clone() };
    return Ok(rt::add(&v_first, rt::k(K + 40))?);
}
static SIG__drums_start: rt::Sig = rt::Sig { name: "_drums_start", params: &["too_late"], positional: 1, vararg: false, kwarg: false };

/// An adult who always wanted to learn: the first month, and the reassurance when it is asked.
pub fn _start_instrument(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_table = V::Undef;
    let mut v_start = V::Undef;
    if rt::truthy(&self::_on_drums(&[v_memory.clone(), v_understood.clone()])?) {
        if rt::truthy(&self::_already_on_instruments(&[v_memory.clone()])?) {
            return Ok(rt::k(K + 41).clone());
        }
        return Ok(self::_drums_start(&[self::_names(&[v_understood.clone(), rt::g(n::G_TOO_LATE)])?])?);
    }
    v_table = self::_instrument_table(&[v_memory.clone(), v_understood.clone()])?;
    v_start = rt::index(&v_table, rt::k(K + 42 /* start */))?;
    if (rt::truthy(&self::_already_on_instruments(&[v_memory.clone()])?) || !rt::truthy(&self::_names(&[v_understood.clone(), rt::g(n::G_TOO_LATE)])?)) {
        return Ok(rt::add(&rt::method(&rt::index(&v_start, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_start, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 43), &rt::method(&rt::index(&v_start, &V::Int(0))?, "upper", &[], &[])?)?, &rt::slice(&v_start, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__start_instrument: rt::Sig = rt::Sig { name: "_start_instrument", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The follow-up after the instrument: how long until something recognisable.
pub fn _how_long_song(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_on_drums(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(rt::k(K + 44).clone());
    }
    return Ok(rt::index(&self::_instrument_table(&[v_memory.clone(), v_understood.clone()])?, rt::k(K + 45 /* how_long */))?);
}
static SIG__how_long_song: rt::Sig = rt::Sig { name: "_how_long_song", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How often to practise, for the instrument this line (or the last one) named.
///
/// A frequency question is not the practice-first question and not the how-long-until-a-song
/// question: it wants a rate, and the answer that carries the rate is the one thing the
/// instrument tables did not hold. "how often should i practise the piano" was the shrug and
/// "how often should i practise guitar" was the buy-a-guitar row, because "guitar" plus an ask
/// word was all that row needed.
pub fn _how_often_at_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_table = V::Undef;
    if rt::truthy(&self::_on_drums(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(rt::k(K + 46).clone());
    }
    v_table = self::_instrument_table(&[v_memory.clone(), v_understood.clone()])?;
    if (rt::is(&v_table, &rt::g(n::G_INSTRUMENT_GENERIC)) && !rt::truthy(&self::_an_instrument_is_in_play(&[v_memory.clone(), v_understood.clone()])?)) {
        return Ok(rt::index(&rt::g(n::G_INSTRUMENT_GENERIC), rt::k(K + 47 /* how_often */))?);
    }
    return Ok(rt::index(&v_table, rt::k(K + 47 /* how_often */))?);
}
static SIG__how_often_at_it: rt::Sig = rt::Sig { name: "_how_often_at_it", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A taste on the seasons, plus the way through it when the line says it cannot decide.
pub fn _best_season(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_taste = V::Undef;
    v_taste = rt::k(K + 48).clone();
    if rt::truthy(&self::_names(&[v_understood.clone(), rt::g(n::G_CANT_DECIDE)])?) {
        return Ok(rt::add(&v_taste, rt::k(K + 49))?);
    }
    return Ok(v_taste.clone());
}
static SIG__best_season: rt::Sig = rt::Sig { name: "_best_season", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _cats_or_dogs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_names(&[v_understood.clone(), rt::g(n::G_OUT_ALL_DAY)])?) {
        return Ok(rt::k(K + 50).clone());
    }
    if rt::truthy(&self::_names(&[v_understood.clone(), rt::g(n::G_TRAIN_WORDS)])?) {
        return Ok(rt::g(n::G_TRAIN_COMPARE));
    }
    if rt::truthy(&self::_names(&[v_understood.clone(), rt::g(n::G_CAT_WINS)])?) {
        return Ok(rt::g(n::G_CAT_ON_A_DIMENSION));
    }
    if rt::truthy(&self::_names(&[v_understood.clone(), rt::g(n::G_DOG_WINS)])?) {
        return Ok(rt::g(n::G_DOG_ON_A_DIMENSION));
    }
    return Ok(rt::k(K + 51).clone());
}
static SIG__cats_or_dogs: rt::Sig = rt::Sig { name: "_cats_or_dogs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line holds one of these as a whole word.
///
/// `_names` matches a substring, which is right for a phrase like "out all day" and wrong for a
/// table of short words: "apprenticeship" holds "rent", so a line about an apprenticeship read
/// as a line about paying a landlord and got the move trade.
pub fn _says_one_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_options = a[1].clone();
    return Ok(V::Bool({ let mut r87 = false;
    'g87: for x88 in rt::iter(&v_options)? {
    let v_option = x88;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 52 /* \\b */), &rt::b(B::re_escape, &[v_option.clone()], &[])?)?, rt::k(K + 52 /* \\b */))?, v_text.clone()], &[])?) { r87 = true; break 'g87; }
    }
r87 }));
}
static SIG__says_one_of: rt::Sig = rt::Sig { name: "_says_one_of", params: &["text", "options"], positional: 2, vararg: false, kwarg: false };

/// True when the line does not name another row's cat question.
pub fn _not_another_cats_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = { let o90 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o90) { o90 } else { { let o89 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o89) { o89 } else { rt::k(K + 1 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 9 /*   */), "join", &[{ let o91 = rt::get(&v_understood, rt::k(K + 20 /* words */))?; if rt::truthy(&o91) { o91 } else { rt::k(K + 19).clone() } }], &[])?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ANOTHER_CATS_QUESTION), "search", &[rt::str(&v_said)], &[])?)));
}
static SIG__not_another_cats_question: rt::Sig = rt::Sig { name: "_not_another_cats_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The trade that settles the choice the line names, or the general frame if it names none.
pub fn _deciding(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_options = V::Undef;
    let mut v_trade = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_text = { let o93 = rt::method(rt::k(K + 9 /*   */), "join", &[{ let o94 = rt::get(&v_understood, rt::k(K + 20 /* words */))?; if rt::truthy(&o94) { o94 } else { rt::k(K + 19).clone() } }], &[])?; if rt::truthy(&o93) { o93 } else { rt::str(&{ let o92 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o92) { o92 } else { rt::k(K + 1 /*  */).clone() } }) } };
    v_text = rt::add(&rt::add(rt::k(K + 9 /*   */), &rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_text))?)?], &[])?)?, rt::k(K + 9 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G_A_NEW_ONE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__WHAT_TO_BUY), "search", &[v_text.clone()], &[])?) && rt::truthy(&self::_says_one_of(&[v_text.clone(), rt::g(n::G_CAT_WORDS)])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__TWO_OF_THEM), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 53 /* \\bbetween\\b */).clone(), v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MADE_UP), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 54 /* \\b(cant|can't|cannot|whether|which|torn|unsure)\\b */).clone(), v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_says_one_of(&[v_text.clone(), rt::k(K + 55).clone()])?) && rt::truthy(&self::_says_one_of(&[v_text.clone(), rt::k(K + 56).clone()])?)) {
        return Ok(self::_cats_or_dogs(&[v_memory.clone(), v_understood.clone()])?);
    }
    if (rt::truthy(&self::_says_one_of(&[v_text.clone(), rt::index(&rt::g(n::G_TWO_WAYS), &V::Int(0))?])?) && rt::truthy(&self::_says_one_of(&[v_text.clone(), rt::index(&rt::g(n::G_TWO_WAYS), &V::Int(1))?])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_says_one_of(&[v_text.clone(), rt::g(n::G_CAT_WORDS)])?) {
        if rt::truthy(&self::_says_one_of(&[v_text.clone(), rt::g(n::G_CAT_EQUIPMENT)])?) {
            return Ok(V::None);
        }
        return Ok(rt::g(n::G_CAT_TRADE));
    }
    if rt::truthy(&self::_says_one_of(&[v_text.clone(), rt::g(n::G_QUALIFIED)])?) {
        return Ok(V::None);
    }
    'l96: for x95 in rt::iter(&rt::g(n::G_DECISION_SUBJECTS))? {
        let w97 = x95;
        let u97 = rt::unpack(&w97, 2)?;
        v_options = u97[0].clone();
        v_trade = u97[1].clone();
        if rt::truthy(&self::_says_one_of(&[v_text.clone(), v_options.clone()])?) {
            return Ok(v_trade.clone());
        }
    }
    return Ok(V::None);
}
static SIG__deciding: rt::Sig = rt::Sig { name: "_deciding", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The sentence for the thing the line asked about, and nothing when it names no subject.
pub fn _the_normal_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_reply = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 9 /*   */), &rt::lower(&rt::str(&{ let o101 = rt::get(&{ let o103 = v_understood.clone(); if rt::truthy(&o103) { o103 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o101) { o101 } else { { let o98 = rt::get(&{ let o100 = v_understood.clone(); if rt::truthy(&o100) { o100 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o98) { o98 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 9 /*   */))?;
    'l105: for x104 in rt::iter(&rt::g(n::G__NORMAL_SUBJECTS))? {
        let w106 = x104;
        let u106 = rt::unpack(&w106, 2)?;
        v_words = u106[0].clone();
        v_reply = u106[1].clone();
        if { let mut r107 = false;
        'g107: for x108 in rt::iter(&v_words)? {
        let v_word = x108;
        if rt::contains(&v_text, &v_word)? { r107 = true; break 'g107; }
        }
r107 } {
            return Ok(v_reply.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_normal_answer: rt::Sig = rt::Sig { name: "_the_normal_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the split in the line is a bill at a table, or asks whether it is rude.
///
/// A dinner's bill and a household's bills are the same words: "split bills" is one and
/// "how do we split the bills" is the other, and the plural is what people type for both. The
/// row this guards is the manners answer - even split, ask for separate bills - and it holds a
/// table's bill however the person asks it, including the how-to wording with no judgement word
/// in it ("should i split the bill", "how do i split the bill").
///
/// What it must not hold is every other thing that gets split. Its key is a split phrase and a
/// how or should, so once the phrase list grew to "split bills" and "split the cost" it
/// answered "how do i split bills with my partner", "how should we split the cost of a villa"
/// and "how do i split the cost of a present" with the even-split rule for a dinner, over the
/// couple's answer and the chip-in answer those lines have. A home word, or a person the money
/// is shared with, keeps those rows' own answers.
pub fn _a_table_bills_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 9 /*   */), { let mut l109: Vec<V> = Vec::new();
    for x110 in rt::iter(&{ let o111 = rt::get(&{ let o113 = v_understood.clone(); if rt::truthy(&o113) { o113 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* words */))?; if rt::truthy(&o111) { o111 } else { rt::k(K + 19).clone() } })? {
    let v_one = x110;
    l109.push(rt::str(&v_one));
    }
l109 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o117 = rt::get(&{ let o119 = v_understood.clone(); if rt::truthy(&o119) { o119 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o117) { o117 } else { { let o114 = rt::get(&{ let o116 = v_understood.clone(); if rt::truthy(&o116) { o116 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o114) { o114 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_SHARED_HOME), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_MANNERS_WORD), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_TABLE_BILL), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_table_bills_line: rt::Sig = rt::Sig { name: "_a_table_bills_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_the_book_is_a_reservation, rt::import_from(crate::knowledge::entertainment::ID, "the_book_is_a_reservation")?);
    rt::gset(n::G_asks_where_a_shop_answers, rt::import_from(crate::knowledge::lookup::ID, "asks_where_a_shop_answers")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 57).clone());
    rt::gset(n::G_ASK_MARKERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 58))?], &[])?);
    rt::gset(n::G_OWN_OPINION, rt::pattern(rt::k(K + 59), &V::Int(0))?);
    rt::gset(n::G_FIRST_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 60 /* i i'm im me my mine we we're were our ours us myself */))?], &[])?);
    rt::gset(n::G_INTENT, rt::k(K + 61).clone());
    rt::gset(n::G_EXPLAINS, rt::pattern(rt::k(K + 62), &V::Int(0))?);
    rt::gset(n::G__A_PART, rt::k(K + 63).clone());
    rt::gset(n::G__A_JOB, rt::k(K + 64).clone());
    rt::gset(n::G__BUYING, rt::k(K + 65).clone());
    rt::gset(n::G__worth_an_appliance, rt::def(&SIG__worth_an_appliance, vec![], self::_worth_an_appliance));
    rt::gset(n::G__GADGET_TIPS, rt::k(K + 66).clone());
    rt::gset(n::G__VERDICT_ASK, rt::k(K + 67).clone());
    rt::gset(n::G__THE_VERDICT, rt::k(K + 68).clone());
    rt::gset(n::G__gadget_view, rt::def(&SIG__gadget_view, vec![], self::_gadget_view));
    rt::gset(n::G__asked, rt::def(&SIG__asked, vec![], self::_asked));
    rt::gset(n::G_CHOICE, rt::b(B::frozenset, &[rt::split(rt::k(K + 69))?], &[])?);
    rt::gset(n::G_TASTE, rt::k(K + 70).clone());
    rt::gset(n::G_CHOICE_ASKS, rt::k(K + 71).clone());
    rt::gset(n::G_CHOICE_IN_WORDS, rt::pattern(rt::k(K + 72), &V::Int(0))?);
    rt::gset(n::G_CHOICE_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 73))?], &[])?);
    rt::gset(n::G__is_a_choice, rt::def(&SIG__is_a_choice, vec![], self::_is_a_choice));
    rt::gset(n::G__names, rt::def(&SIG__names, vec![], self::_names));
    rt::gset(n::G_OWN_BUYING_ANSWER, rt::k(K + 74).clone());
    rt::gset(n::G_NOT_A_BUYING_ASK, rt::k(K + 75).clone());
    rt::gset(n::G_DISPOSAL, rt::k(K + 76).clone());
    rt::gset(n::G_A_JOB_ON_IT, rt::k(K + 77).clone());
    rt::gset(n::G_TRADES, rt::k(K + 78).clone());
    rt::gset(n::G_FAULT, rt::k(K + 79).clone());
    rt::gset(n::G__either, rt::def(&SIG__either, vec![V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 19).clone(), V::Int(0)], self::_either));
    rt::gset(n::G__already_on_instruments, rt::def(&SIG__already_on_instruments, vec![], self::_already_on_instruments));
    rt::gset(n::G_TOO_LATE, rt::k(K + 80).clone());
    rt::gset(n::G_DRUMS, rt::k(K + 81).clone());
    rt::gset(n::G_OTHER_INSTRUMENTS, rt::k(K + 82).clone());
    rt::gset(n::G__on_drums, rt::def(&SIG__on_drums, vec![], self::_on_drums));
    rt::gset(n::G_HEALTH_ASK, rt::k(K + 83).clone());
    rt::gset(n::G__tea_or_coffee, rt::def(&SIG__tea_or_coffee, vec![], self::_tea_or_coffee));
    rt::gset(n::G_INSTRUMENTS, rt::k(K + 84).clone());
    rt::gset(n::G_INSTRUMENT_GENERIC, rt::k(K + 85).clone());
    rt::gset(n::G__named_instrument, rt::def(&SIG__named_instrument, vec![], self::_named_instrument));
    rt::gset(n::G__instrument_table, rt::def(&SIG__instrument_table, vec![], self::_instrument_table));
    rt::gset(n::G_INSTRUMENT_WORDS, rt::add(&rt::add(&rt::g_checked(n::G_DRUMS, "DRUMS")?, &rt::g_checked(n::G_OTHER_INSTRUMENTS, "OTHER_INSTRUMENTS")?)?, &V::tuple({ let mut l120: Vec<V> = Vec::new();
    for x121 in rt::iter(&rt::method(&rt::g_checked(n::G_INSTRUMENTS, "INSTRUMENTS")?, "values", &[], &[])?)? {
    let v_table = x121;
    for x122 in rt::iter(&rt::index(&v_table, rt::k(K + 35 /* names */))?)? {
    let v_name = x122;
    l120.push(v_name.clone());
    }
    }
l120 }))?);
    rt::gset(n::G_INSTRUMENT_LOOKBACK, V::Int(6));
    rt::gset(n::G__an_instrument_is_in_play, rt::def(&SIG__an_instrument_is_in_play, vec![], self::_an_instrument_is_in_play));
    rt::gset(n::G__practise_first, rt::def(&SIG__practise_first, vec![], self::_practise_first));
    rt::gset(n::G__drums_start, rt::def(&SIG__drums_start, vec![], self::_drums_start));
    rt::gset(n::G__start_instrument, rt::def(&SIG__start_instrument, vec![], self::_start_instrument));
    rt::gset(n::G__how_long_song, rt::def(&SIG__how_long_song, vec![], self::_how_long_song));
    rt::gset(n::G__how_often_at_it, rt::def(&SIG__how_often_at_it, vec![], self::_how_often_at_it));
    rt::gset(n::G_CANT_DECIDE, rt::k(K + 86).clone());
    rt::gset(n::G__best_season, rt::def(&SIG__best_season, vec![], self::_best_season));
    rt::gset(n::G_OUT_ALL_DAY, rt::k(K + 87).clone());
    rt::gset(n::G_CAT_WINS, rt::k(K + 88).clone());
    rt::gset(n::G_DOG_WINS, rt::k(K + 89).clone());
    rt::gset(n::G_TRAIN_WORDS, rt::k(K + 90).clone());
    rt::gset(n::G_TRAIN_COMPARE, rt::k(K + 91).clone());
    rt::gset(n::G_CAT_ON_A_DIMENSION, rt::k(K + 92).clone());
    rt::gset(n::G_DOG_ON_A_DIMENSION, rt::k(K + 93).clone());
    rt::gset(n::G__cats_or_dogs, rt::def(&SIG__cats_or_dogs, vec![], self::_cats_or_dogs));
    rt::gset(n::G_DOG_TRADE, rt::k(K + 94).clone());
    rt::gset(n::G_RABBIT_TRADE, rt::k(K + 95).clone());
    rt::gset(n::G_GUINEA_PIG_TRADE, rt::k(K + 96).clone());
    rt::gset(n::G_HAMSTER_TRADE, rt::k(K + 97).clone());
    rt::gset(n::G_CAT_TRADE, rt::k(K + 98).clone());
    rt::gset(n::G_CAT_WORDS, rt::k(K + 55).clone());
    rt::gset(n::G_CAT_EQUIPMENT, rt::k(K + 99).clone());
    rt::gset(n::G_MOVE_TRADE, rt::k(K + 100).clone());
    rt::gset(n::G_CAR_TRADE, rt::k(K + 101).clone());
    rt::gset(n::G_COURSE_TRADE, rt::k(K + 102).clone());
    rt::gset(n::G_QUALIFIED, rt::k(K + 103).clone());
    rt::gset(n::G_TWO_WAYS, rt::k(K + 104).clone());
    rt::gset(n::G_DECISION_SUBJECTS, V::tuple(vec![V::tuple(vec![rt::k(K + 105).clone(), rt::g_checked(n::G_DOG_TRADE, "DOG_TRADE")?]), V::tuple(vec![rt::k(K + 106).clone(), rt::g_checked(n::G_RABBIT_TRADE, "RABBIT_TRADE")?]), V::tuple(vec![rt::k(K + 107).clone(), rt::g_checked(n::G_GUINEA_PIG_TRADE, "GUINEA_PIG_TRADE")?]), V::tuple(vec![rt::k(K + 108).clone(), rt::g_checked(n::G_HAMSTER_TRADE, "HAMSTER_TRADE")?]), V::tuple(vec![rt::k(K + 109).clone(), rt::g_checked(n::G_MOVE_TRADE, "MOVE_TRADE")?]), V::tuple(vec![rt::k(K + 110).clone(), rt::g_checked(n::G_CAR_TRADE, "CAR_TRADE")?]), V::tuple(vec![rt::k(K + 111).clone(), rt::g_checked(n::G_COURSE_TRADE, "COURSE_TRADE")?])]));
    rt::gset(n::G_STUCK_SHAPES, rt::k(K + 112).clone());
    rt::gset(n::G_DECIDE_WORDS, rt::k(K + 113).clone());
    rt::gset(n::G_MADE_UP, rt::pattern(rt::k(K + 114), &V::Int(0))?);
    rt::gset(n::G__says_one_of, rt::def(&SIG__says_one_of, vec![], self::_says_one_of));
    rt::gset(n::G_A_NEW_ONE, rt::pattern(rt::k(K + 115), &V::Int(2))?);
    rt::gset(n::G__WHAT_TO_BUY, rt::pattern(rt::k(K + 116), &V::Int(2))?);
    rt::gset(n::G__TWO_OF_THEM, rt::pattern(rt::k(K + 117), &V::Int(2))?);
    rt::gset(n::G_CAT_VERDICT_SHAPES, rt::k(K + 118).clone());
    rt::gset(n::G__ANOTHER_CATS_QUESTION, rt::pattern(rt::k(K + 119), &V::Int(2))?);
    rt::gset(n::G__not_another_cats_question, rt::def(&SIG__not_another_cats_question, vec![], self::_not_another_cats_question));
    rt::gset(n::G__deciding, rt::def(&SIG__deciding, vec![], self::_deciding));
    rt::gset(n::G__NORMAL_ASK, rt::k(K + 120).clone());
    rt::gset(n::G__NORMAL_SUBJECTS, rt::k(K + 121).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__NORMAL_WORDS, V::tuple({ let mut l123: Vec<V> = Vec::new();
    for x124 in rt::iter(&rt::g_checked(n::G__NORMAL_SUBJECTS, "_NORMAL_SUBJECTS")?)? {
    let u125 = rt::unpack(&x124, 2)?;
    let v_words = u125[0].clone();
    let v__ = u125[1].clone();
    for x126 in rt::iter(&v_words)? {
    let v_word = x126;
    l123.push(v_word.clone());
    }
    }
l123 }));
    rt::gset(n::G__the_normal_answer, rt::def(&SIG__the_normal_answer, vec![], self::_the_normal_answer));
    rt::gset(n::G__a_table_bills_line, rt::def(&SIG__a_table_bills_line, vec![], self::_a_table_bills_line));
    rt::gset(n::G__A_MANNERS_WORD, rt::pattern(rt::k(K + 122), &V::Int(0))?);
    rt::gset(n::G__A_TABLE_BILL, rt::pattern(rt::k(K + 123), &V::Int(0))?);
    rt::gset(n::G__A_SHARED_HOME, rt::pattern(rt::k(K + 124), &V::Int(0))?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i127: Vec<V> = Vec::new();
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 125 /* best-season */).clone(), rt::k(K + 126).clone(), self::_asked(&[rt::g(n::G__best_season)])?, rt::k(K + 127).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(self::_either(&[rt::k(K + 128 /* air-fryer-or-oven */).clone(), rt::k(K + 129).clone(), rt::k(K + 130).clone(), self::_asked(&[rt::k(K + 131).clone()])?, rt::default(n::G__either, 4), V::Int(0)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 132 /* pizza-topping */).clone(), rt::k(K + 133).clone(), self::_asked(&[rt::k(K + 134).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 135 /* pineapple-pizza */).clone(), rt::k(K + 136).clone(), self::_asked(&[rt::k(K + 137).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 138 /* rainy-sunday */).clone(), rt::k(K + 139).clone(), self::_asked(&[rt::k(K + 140).clone()])?, rt::k(K + 141).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 142 /* cereal-soup */).clone(), rt::k(K + 143).clone(), self::_asked(&[rt::k(K + 144).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 145 /* air-fryer */).clone(), V::tuple(vec![rt::k(K + 129).clone(), rt::g_checked(n::G_TASTE, "TASTE")?]), self::_asked(&[rt::k(K + 146).clone()])?, rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_BUYING_ASK, "NOT_A_BUYING_ASK")?, &rt::g_checked(n::G_DISPOSAL, "DISPOSAL")?)?, &rt::g_checked(n::G_FAULT, "FAULT")?)?, &rt::g_checked(n::G_TRADES, "TRADES")?)?, rt::k(K + 147))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 148 /* opinion-on-my-gadget */).clone(), rt::k(K + 149).clone(), self::_asked(&[rt::g(n::G__gadget_view)])?, rt::add(&rt::add(&rt::g_checked(n::G_FAULT, "FAULT")?, &rt::g_checked(n::G_TRADES, "TRADES")?)?, rt::k(K + 150))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 151 /* worth-an-appliance */).clone(), V::tuple(vec![rt::k(K + 152).clone(), rt::g_checked(n::G_TASTE, "TASTE")?]), rt::g(n::G__worth_an_appliance), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_BUYING_ASK, "NOT_A_BUYING_ASK")?, &rt::g_checked(n::G_DISPOSAL, "DISPOSAL")?)?, &rt::g_checked(n::G_FAULT, "FAULT")?)?, &rt::g_checked(n::G_TRADES, "TRADES")?)?, &rt::g_checked(n::G_OWN_BUYING_ANSWER, "OWN_BUYING_ANSWER")?)?, &rt::g_checked(n::G_A_JOB_ON_IT, "A_JOB_ON_IT")?)?, rt::k(K + 153))?, rt::k(K + 154))?, rt::k(K + 155))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::asks_where_a_shop_answers(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 156 /* worth-solar */).clone(), rt::k(K + 157).clone(), rt::k(K + 158).clone(), rt::k(K + 159).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 160 /* is-that-normal */).clone(), V::tuple(vec![rt::g_checked(n::G__NORMAL_WORDS, "_NORMAL_WORDS")?, rt::g_checked(n::G__NORMAL_ASK, "_NORMAL_ASK")?]), rt::g(n::G__the_normal_answer), rt::k(K + 161).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 162 /* eat-alone */).clone(), rt::k(K + 163).clone(), self::_asked(&[rt::k(K + 164).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 165 /* out-on-your-own */).clone(), rt::k(K + 166).clone(), self::_asked(&[rt::k(K + 167).clone()])?, rt::k(K + 168).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 169 /* phone-at-dinner */).clone(), rt::k(K + 170).clone(), self::_asked(&[rt::k(K + 171).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 172 /* read-book-first */).clone(), rt::k(K + 173).clone(), self::_asked(&[rt::k(K + 174).clone()])?, rt::k(K + 175).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::knowledge::entertainment::the_book_is_a_reservation(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 176 /* split-bill-etiquette */).clone(), rt::k(K + 177).clone(), self::_asked(&[rt::k(K + 178).clone()])?, rt::k(K + 179).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_table_bills_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 180 /* regift */).clone(), rt::k(K + 181).clone(), self::_asked(&[rt::k(K + 182).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 183 /* learn-to-drive */).clone(), rt::k(K + 184).clone(), self::_asked(&[rt::k(K + 185).clone()])?, rt::k(K + 186).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 187 /* keep-a-diary */).clone(), rt::k(K + 188).clone(), self::_asked(&[rt::k(K + 189).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 190 /* instrument-adult */).clone(), rt::k(K + 191).clone(), self::_asked(&[rt::g(n::G__start_instrument)])?, rt::k(K + 192).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 193 /* instrument-how-long */).clone(), rt::k(K + 194).clone(), rt::g(n::G__how_long_song), rt::k(K + 195).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 196 /* instrument-practise */).clone(), rt::k(K + 197).clone(), rt::g(n::G__practise_first), rt::k(K + 198).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 199 /* instrument-how-often */).clone(), rt::k(K + 200).clone(), rt::g(n::G__how_often_at_it), rt::k(K + 201).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(self::_either(&[rt::k(K + 202 /* cats-dogs */).clone(), rt::k(K + 203).clone(), rt::k(K + 204).clone(), rt::g(n::G__cats_or_dogs), rt::k(K + 205).clone(), V::Int(0)])?);
i127.push(self::_either(&[rt::k(K + 206 /* tea-coffee */).clone(), rt::k(K + 207).clone(), rt::k(K + 208).clone(), rt::g(n::G__tea_or_coffee), rt::default(n::G__either, 4), V::Int(0)])?);
i127.push(self::_either(&[rt::k(K + 209 /* paper-ebook */).clone(), rt::k(K + 210).clone(), rt::k(K + 211).clone(), rt::k(K + 212).clone(), rt::default(n::G__either, 4), V::Int(0)])?);
i127.push(self::_either(&[rt::k(K + 213 /* tabs-spaces */).clone(), rt::k(K + 214).clone(), rt::k(K + 215).clone(), rt::k(K + 216).clone(), rt::default(n::G__either, 4), V::Int(0)])?);
i127.push(self::_either(&[rt::k(K + 217 /* android-iphone */).clone(), rt::k(K + 218).clone(), rt::k(K + 219).clone(), rt::k(K + 220).clone(), rt::k(K + 221).clone(), V::Int(0)])?);
i127.push(self::_either(&[rt::k(K + 222 /* city-country */).clone(), rt::k(K + 223).clone(), rt::k(K + 224).clone(), rt::k(K + 225).clone(), rt::default(n::G__either, 4), V::Int(0)])?);
i127.push(self::_either(&[rt::k(K + 226 /* beach-mountains */).clone(), rt::k(K + 227).clone(), rt::k(K + 228).clone(), rt::k(K + 229).clone(), rt::default(n::G__either, 4), V::Int(0)])?);
i127.push(self::_either(&[rt::k(K + 230 /* sweet-savoury */).clone(), rt::k(K + 231).clone(), rt::k(K + 232).clone(), rt::k(K + 233).clone(), rt::default(n::G__either, 4), V::Int(0)])?);
i127.push(self::_either(&[rt::k(K + 234 /* hot-cold-weather */).clone(), rt::k(K + 235).clone(), rt::k(K + 236).clone(), rt::k(K + 237).clone(), rt::k(K + 238).clone(), V::Int(0)])?);
i127.push(self::_either(&[rt::k(K + 239 /* cinema-home */).clone(), rt::k(K + 240).clone(), rt::k(K + 241).clone(), rt::k(K + 242).clone(), rt::default(n::G__either, 4), V::Int(0)])?);
i127.push(self::_either(&[rt::k(K + 243 /* rent-buy */).clone(), rt::k(K + 244).clone(), rt::k(K + 245).clone(), rt::k(K + 246).clone(), rt::k(K + 247).clone(), V::Int(1)])?);
i127.push(self::_either(&[rt::k(K + 248 /* run-walk */).clone(), rt::k(K + 249).clone(), rt::k(K + 250).clone(), rt::k(K + 251).clone(), rt::default(n::G__either, 4), V::Int(0)])?);
i127.push(self::_either(&[rt::k(K + 252 /* walk-cycle */).clone(), rt::k(K + 253).clone(), rt::k(K + 254).clone(), rt::k(K + 255).clone(), rt::default(n::G__either, 4), V::Int(0)])?);
i127.push(self::_either(&[rt::k(K + 256 /* electric-petrol */).clone(), rt::k(K + 257).clone(), rt::k(K + 258).clone(), rt::k(K + 259).clone(), rt::k(K + 260).clone(), V::Int(0)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 261 /* remote-work */).clone(), rt::k(K + 262).clone(), self::_asked(&[rt::k(K + 263).clone()])?, rt::k(K + 264).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 265 /* decide-a-choice */).clone(), V::tuple(vec![rt::add(&V::tuple({ let mut l128: Vec<V> = Vec::new();
    for x129 in rt::iter(&rt::g_checked(n::G_DECISION_SUBJECTS, "DECISION_SUBJECTS")?)? {
    let u130 = rt::unpack(&x129, 2)?;
    let v_options = u130[0].clone();
    let v__ = u130[1].clone();
    for x131 in rt::iter(&v_options)? {
    let v_word = x131;
    l128.push(v_word.clone());
    }
    }
l128 }), &rt::g_checked(n::G_CAT_WORDS, "CAT_WORDS")?)?, rt::g_checked(n::G_STUCK_SHAPES, "STUCK_SHAPES")?, rt::g_checked(n::G_DECIDE_WORDS, "DECIDE_WORDS")?]), rt::g(n::G__deciding), rt::k(K + 266).clone(), V::Int(0), rt::add(&rt::g_checked(n::G_STUCK_SHAPES, "STUCK_SHAPES")?, rt::k(K + 267))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i127.push(crate::knowledge::lookup::entry(&[rt::k(K + 268 /* cat-decide */).clone(), V::tuple(vec![rt::g_checked(n::G_CAT_WORDS, "CAT_WORDS")?, rt::g_checked(n::G_CAT_VERDICT_SHAPES, "CAT_VERDICT_SHAPES")?]), rt::g(n::G__deciding), rt::k(K + 269).clone(), V::Int(1), rt::g_checked(n::G_CAT_VERDICT_SHAPES, "CAT_VERDICT_SHAPES")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_another_cats_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i127 }));
    Ok(())
}

fn init_3() -> R<()> {
    'l133: for x132 in rt::iter(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?)? {
        rt::gset(n::G__rule_of_thumb, x132);
        if rt::eq_str(&rt::getattr(&rt::g_checked(n::G__rule_of_thumb, "_rule_of_thumb")?, "id")?, "worth-an-appliance") {
            let w134 = rt::add(&rt::getattr(&rt::g_checked(n::G__rule_of_thumb, "_rule_of_thumb")?, "avoid")?, rt::k(K + 270))?;
            rt::setattr(&rt::g_checked(n::G__rule_of_thumb, "_rule_of_thumb")?, "avoid", w134)?;
        }
    }
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    Ok(())
}
