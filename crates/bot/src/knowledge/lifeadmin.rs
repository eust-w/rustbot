//! Generated from `bot/knowledge/lifeadmin.py` by tools/py2rs.py.
//!
//! Everyday life admin: the paperwork and the small emergencies nobody has told you about.
//!
//! The answers lane owns this domain. These are not facts about the world but moves: who to tell
//! when you move, what to do first when the bank card has gone, how to get a passport that is
//! late, what to say when a takeaway arrives cold. Entries are keyed by the situation, not by
//! wording, so "who do i tell when i move" and "i need to change my address" reach the same
//! advice.
//!
//! This file deliberately holds only what the other domains leave out. Refunds, faulty goods,
//! missing parcels and complaint letters are the consumer domain (consumer.py); the landlord,
//! the deposit and the neighbour are home.py; a bill that has gone up and a subscription are
//! money.py. Every one of those lines would otherwise have two tables answering it and one of
//! them losing, so here the entries stop where those files start.
//!
//! Advice that depends on a country's law is written as the move plus where the rule lives, never
//! as one country's rule stated as fact: the bot says to check your own country's guidance and
//! names who can act (the council, the passport office, your bank), because a confidently wrong
//! legal answer is worse than a pass.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 214;
const K: u32 = 34703;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 17702;
    pub const G_NO_DRUGS: u32 = 17703;
    pub const G_A_HOURS_ASK: u32 = 17704;
    pub const G_IMPROVE: u32 = 17705;
    pub const G_a_price_not_a_loan: u32 = 17706;
    pub const G_entry: u32 = 17707;
    pub const G_APP_ACCOUNT_WORDS: u32 = 17708;
    pub const G_ANSWERS: u32 = 17709;
    pub const G__NAME_DIVORCE: u32 = 17710;
    pub const G__NAME_CHILD: u32 = 17711;
    pub const G__A_STREET_PLACE: u32 = 17712;
    pub const G__THE_DRAIN: u32 = 17713;
    pub const G__ASKS_WHO: u32 = 17714;
    pub const G__council_owns_the_drain: u32 = 17715;
    pub const G__ONLY_THE_ASK: u32 = 17716;
    pub const G__a_complaint_with_no_subject: u32 = 17717;
    pub const G__change_name: u32 = 17718;
    pub const G__CANCEL_SENT: u32 = 17719;
    pub const G__CANCEL_RETURN: u32 = 17720;
    pub const G__CANCEL_AT_WAREHOUSE: u32 = 17721;
    pub const G__CANCEL_WINDOW: u32 = 17722;
    pub const G__CANCEL_REFUSE: u32 = 17723;
    pub const G__CANCEL_REFUND: u32 = 17724;
    pub const G__cancel_order_reply: u32 = 17725;
    pub const G__TIP_TAXI: u32 = 17726;
    pub const G__TIP_ROUND: u32 = 17727;
    pub const G__TIP_DELIVERY: u32 = 17728;
    pub const G__TIP_RESTAURANT: u32 = 17729;
    pub const G__TIP_PUB: u32 = 17730;
    pub const G__TIP_HAIR: u32 = 17731;
    pub const G__TIP_TRADES: u32 = 17732;
    pub const G__TIP_TATTOO: u32 = 17733;
    pub const G__TIP_MOVERS: u32 = 17734;
    pub const G__TIP_GUIDE: u32 = 17735;
    pub const G__TIP_HOTEL: u32 = 17736;
    pub const G__TIP_CLEANER: u32 = 17737;
    pub const G__TIP_CAFE: u32 = 17738;
    pub const G__TIP_LEASEHOLD: u32 = 17739;
    pub const G__TIP_THE_PLACE: u32 = 17740;
    pub const G__TIP_ABROAD: u32 = 17741;
    pub const G_STOLEN_BAG: u32 = 17742;
    pub const G_AWAY: u32 = 17743;
    pub const G_STOLEN_BAG_AWAY: u32 = 17744;
    pub const G__stolen_bag: u32 = 17745;
    pub const G_STOLEN_THING_BIKE: u32 = 17746;
    pub const G_STOLEN_THING_TOOLS: u32 = 17747;
    pub const G_STOLEN_THING_PARCEL: u32 = 17748;
    pub const G_STOLEN_THING_GEAR: u32 = 17749;
    pub const G__STOLEN_THINGS: u32 = 17750;
    pub const G__the_stolen_thing: u32 = 17751;
    pub const G__THE_SUM_IN_A_TIP_LINE: u32 = 17752;
    pub const G__a_sum: u32 = 17753;
    pub const G__whole_pounds: u32 = 17754;
    pub const G__the_bill_amount: u32 = 17755;
    pub const G__tipping: u32 = 17756;
    pub const G__POSTED_THING: u32 = 17757;
    pub const G__NOT_POSTED: u32 = 17758;
    pub const G__a_posted_thing: u32 = 17759;
    pub const G__PASSPORT_CLAIM: u32 = 17760;
    pub const G__PARCEL_CLAIM: u32 = 17761;
    pub const G__claim_reply: u32 = 17762;
    pub const G__PASSPORT_PHOTO_RULES: u32 = 17763;
    pub const G__PASSPORT_PHOTO_PLACES: u32 = 17764;
    pub const G__PASSPORT_PHOTO_AT_HOME: u32 = 17765;
    pub const G__PASSPORT_PHOTO_PRICE: u32 = 17766;
    pub const G__PHOTO_WHERE: u32 = 17767;
    pub const G__PHOTO_PRICE: u32 = 17768;
    pub const G__PHOTO_CHEAP: u32 = 17769;
    pub const G__PHOTO_AT_HOME: u32 = 17770;
    pub const G__the_photo_answer: u32 = 17771;
    pub const G__passport_queue: u32 = 17772;
    pub const G__TENANCY_DEFINITION: u32 = 17773;
    pub const G__tenancy_copy: u32 = 17774;
    pub const G__FINE_AS_A_MOOD: u32 = 17775;
    pub const G__FINE_IS_THE_NOUN: u32 = 17776;
    pub const G__FINE_ADJECTIVE_AFTER: u32 = 17777;
    pub const G__a_fine_is_a_paper: u32 = 17778;
    pub const G__A_FEELING_ABOUT_IT: u32 = 17779;
    pub const G__AN_ASK_ABOUT_A_PLACE: u32 = 17780;
    pub const G__the_line: u32 = 17781;
    pub const G__an_ask_about_a_place: u32 = 17782;
    pub const G__the_fine_is_the_noun: u32 = 17783;
    pub const G__EXCESS: u32 = 17784;
    pub const G__EXCESS_PRICE_ASK: u32 = 17785;
    pub const G__A_CLAIM_OR_LOSS: u32 = 17786;
    pub const G__the_excess_is_a_price_question: u32 = 17787;
    pub const G__EXCESS_DICTIONARY_PHRASE: u32 = 17788;
    pub const G__EXCESS_DEFINITION_WORDS: u32 = 17789;
    pub const G__the_excess_is_what_it_means: u32 = 17790;
    pub const G_ENTRIES: u32 = 17791;
    pub const G_time_entries: u32 = 17792;
    pub const G_TRADE_NAMES: u32 = 17793;
    pub const G__KEEP_PAPER: u32 = 17794;
    pub const G__KEEP_TIME: u32 = 17795;
    pub const G__CON_IS_ANOTHER_WORD: u32 = 17796;
    pub const G__con_is_the_question: u32 = 17797;
    pub const G__SOMEONE_ELSE_WAS_SCAMMED: u32 = 17798;
    pub const G__scammed_already: u32 = 17799;
    pub const G_POSTED_TO: u32 = 17800;
    pub const G__LEGAL_WORDS: u32 = 17801;
    pub const G_LEGAL_DEFINITION_ASKS: u32 = 17802;
    pub const G__legal_word: u32 = 17803;
    pub const G_VIEWING_FLAT: u32 = 17804;
    pub const G_A_VIEWING: u32 = 17805;
    pub const G_NOT_A_VIEWING: u32 = 17806;
    pub const G__LIBRARY_RENEW: u32 = 17807;
    pub const G__LIBRARY_COUNT: u32 = 17808;
    pub const G__LIBRARY_RESERVE: u32 = 17809;
    pub const G__LIBRARY_LOST: u32 = 17810;
    pub const G__LIBRARY_LATE: u32 = 17811;
    pub const G__LIBRARY_RETURN: u32 = 17812;
    pub const G__LIBRARY_HOW_LONG: u32 = 17813;
    pub const G__the_library_loan: u32 = 17814;
    pub const G__ASKED_ABOUT_A_PROCESS: u32 = 17815;
}


pub fn _council_owns_the_drain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__THE_DRAIN), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_STREET_PLACE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ASKS_WHO), "search", &[v_line.clone()], &[])?)));
}
static SIG__council_owns_the_drain: rt::Sig = rt::Sig { name: "_council_owns_the_drain", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True only for a complaint that names nothing to complain about: "who do i complain to".
///
/// The row is the shape of a complaint - write it down, say what you want, then the ombudsman
/// for whoever it turns out to be - so it is only right when the line names nobody. Every word
/// that could be a subject is left out of `_ONLY_THE_ASK`, and a line with one word left over
/// is stood down here and answered by the row that word belongs to, which is what keeps "who
/// do i complain to about noise" on the noise answer and "about a parcel" on the consumer one.
pub fn _a_complaint_with_no_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o10 = rt::get(&{ let o12 = v_understood.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o10) { o10 } else { { let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 4 /* \\bcomplain */).clone(), v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::strip(&rt::method(&rt::g(n::G__ONLY_THE_ASK), "sub", &[rt::k(K + 0 /*   */).clone(), v_line.clone()], &[])?)?)));
}
static SIG__a_complaint_with_no_subject: rt::Sig = rt::Sig { name: "_a_complaint_with_no_subject", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A marriage, a divorce and a child are three different routes to a new surname, and one
/// answer that starts with the marriage certificate is wrong for the other two.
pub fn _change_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = { let o14 = rt::get(&v_understood, rt::k(K + 5 /* norm_text */))?; if rt::truthy(&o14) { o14 } else { { let o13 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } } } };
    if { let mut r15 = false;
    'g15: for x16 in rt::iter(&rt::g(n::G__NAME_CHILD))? {
    let v_word = x16;
    if rt::contains(&v_said, &v_word)? { r15 = true; break 'g15; }
    }
r15 } {
        return Ok(rt::k(K + 6).clone());
    }
    if { let mut r17 = false;
    'g17: for x18 in rt::iter(&rt::g(n::G__NAME_DIVORCE))? {
    let v_word = x18;
    if rt::contains(&v_said, &v_word)? { r17 = true; break 'g17; }
    }
r17 } {
        return Ok(rt::k(K + 7).clone());
    }
    return Ok(rt::k(K + 8).clone());
}
static SIG__change_name: rt::Sig = rt::Sig { name: "_change_name", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Lead with the half the line is about: the return window once it is out, the cancellation
/// while it is not, and the refund only as the last sentence.
pub fn _cancel_order_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = { let o20 = rt::get(&v_understood, rt::k(K + 5 /* norm_text */))?; if rt::truthy(&o20) { o20 } else { { let o19 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } } } };
    if { let mut r21 = false;
    'g21: for x22 in rt::iter(&rt::g(n::G__CANCEL_SENT))? {
    let v_word = x22;
    if rt::contains(&v_said, &v_word)? { r21 = true; break 'g21; }
    }
r21 } {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![rt::g(n::G__CANCEL_WINDOW), rt::g(n::G__CANCEL_REFUSE), rt::g(n::G__CANCEL_REFUND)])], &[])?);
    }
    if { let mut r23 = false;
    'g23: for x24 in rt::iter(&rt::g(n::G__CANCEL_RETURN))? {
    let v_word = x24;
    if rt::contains(&v_said, &v_word)? { r23 = true; break 'g23; }
    }
r23 } {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![rt::g(n::G__CANCEL_WINDOW), rt::g(n::G__CANCEL_REFUND)])], &[])?);
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![rt::g(n::G__CANCEL_AT_WAREHOUSE), rt::g(n::G__CANCEL_REFUSE), rt::g(n::G__CANCEL_REFUND)])], &[])?);
}
static SIG__cancel_order_reply: rt::Sig = rt::Sig { name: "_cancel_order_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The same theft, but a bag taken abroad is reported to a different police force.
pub fn _stolen_bag(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o28 = rt::get(&{ let o30 = v_understood.clone(); if rt::truthy(&o30) { o30 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o28) { o28 } else { { let o25 = rt::get(&{ let o27 = v_understood.clone(); if rt::truthy(&o27) { o27 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o25) { o25 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    return Ok(if { let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::g(n::G_AWAY))? {
    let v_word = x32;
    if rt::contains(&v_said, &v_word)? { r31 = true; break 'g31; }
    }
r31 } { rt::g(n::G_STOLEN_BAG_AWAY) } else { rt::g(n::G_STOLEN_BAG) });
}
static SIG__stolen_bag: rt::Sig = rt::Sig { name: "_stolen_bag", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What was taken decides the reply: a bike, a tool, a parcel, or the general one.
pub fn _the_stolen_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o36 = rt::get(&{ let o38 = v_understood.clone(); if rt::truthy(&o38) { o38 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o36) { o36 } else { { let o33 = rt::get(&{ let o35 = v_understood.clone(); if rt::truthy(&o35) { o35 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o33) { o33 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    'l40: for x39 in rt::iter(&rt::g(n::G__STOLEN_THINGS))? {
        let w41 = x39;
        let u41 = rt::unpack(&w41, 2)?;
        v_names = u41[0].clone();
        v_reply = u41[1].clone();
        if { let mut r42 = false;
        'g42: for x43 in rt::iter(&v_names)? {
        let v_name = x43;
        if (rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_name)?, rt::k(K + 0 /*   */))?)? || rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_name)?, rt::k(K + 9 /* s  */))?)?) { r42 = true; break 'g42; }
        }
r42 } {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::g(n::G_STOLEN_THING_GEAR));
}
static SIG__the_stolen_thing: rt::Sig = rt::Sig { name: "_the_stolen_thing", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A pound figure said the way a person would write it: 84, 8.40, 1,020.
pub fn _a_sum(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if (rt::ge(&v_value, &V::Int(100))? || rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &rt::b(B::round, &[v_value.clone()], &[])?)?], &[])?, &V::Float(0.005))?) {
        return Ok(rt::rem(rt::k(K + 10 /* £%d */), &rt::b(B::round, &[v_value.clone()], &[])?)?);
    }
    return Ok(rt::rem(rt::k(K + 11 /* £%.2f */), &v_value)?);
}
static SIG__a_sum: rt::Sig = rt::Sig { name: "_a_sum", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The whole pounds inside a range, said the way a person would: "9 or 10", "10".
pub fn _whole_pounds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_high = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_last = V::Undef;
    let p44_0 = rt::add(&rt::b(B::int, &[v_low.clone()], &[])?, &if rt::gt(&v_low, &rt::b(B::int, &[v_low.clone()], &[])?)? { V::Int(1) } else { V::Int(0) })?;
    let p44_1 = rt::b(B::int, &[v_high.clone()], &[])?;
    v_first = p44_0;
    v_last = p44_1;
    if rt::gt(&v_first, &v_last)? {
        return Ok(rt::rem(rt::k(K + 12 /* about %s */), &self::_a_sum(&[rt::b(B::round, &[rt::div(&rt::add(&v_low, &v_high)?, &V::Float(2.0))?], &[])?])?)?);
    }
    if rt::eq(&v_first, &v_last) {
        return Ok(self::_a_sum(&[v_first.clone()])?);
    }
    return Ok(rt::rem(rt::k(K + 13 /* %s or %s */), &V::tuple(vec![self::_a_sum(&[v_first.clone()])?, self::_a_sum(&[v_last.clone()])?]))?);
}
static SIG__whole_pounds: rt::Sig = rt::Sig { name: "_whole_pounds", params: &["low", "high"], positional: 2, vararg: false, kwarg: false };

/// The sum a tip line is worked out on, or None when it names none.
///
/// A number in the line is usually the bill, but it is a percentage in "how much is a 15 percent
/// tip", a count in "tip for 4 people" and an hour in "a tip at 8", and none of those is a sum.
pub fn _the_bill_amount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_value = V::Undef;
    let mut v_after = V::Undef;
    'l46: for x45 in rt::iter(&rt::method(&rt::g(n::G__THE_SUM_IN_A_TIP_LINE), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x45;
        let r47: Result<(), rt::Exc> = 't47: {
            v_value = rt::tr!('t47, rt::b(B::float, &[rt::tr!('t47, rt::method(&v_match, "group", &[V::Int(1)], &[]))], &[]));
            Ok(())
        };
        if let Err(e47) = r47 {
            if e47.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                continue 'l46;
            } else
            {
            return Err(e47);
            }
        }
        v_after = rt::strip(&rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(12))?, &V::None)?)?;
        if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 14).clone(), v_after.clone()], &[])?) {
            continue 'l46;
        }
        if rt::lt(&v_value, &V::Int(5))? {
            continue 'l46;
        }
        return Ok(v_value.clone());
    }
    return Ok(V::None);
}
static SIG__the_bill_amount: rt::Sig = rt::Sig { name: "_the_bill_amount", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The tip for the thing the line names, in the first sentence.
pub fn _tipping(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_has = V::Undef;
    let mut v_bill = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_answer = V::Undef;
    v_said = rt::lower(&{ let o51 = rt::get(&{ let o53 = v_understood.clone(); if rt::truthy(&o53) { o53 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* norm_text */))?; if rt::truthy(&o51) { o51 } else { { let o48 = rt::get(&{ let o50 = v_understood.clone(); if rt::truthy(&o50) { o50 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o48) { o48 } else { rt::k(K + 1 /*  */).clone() } } } })?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 15 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?;
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &["group"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone(); let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_group = a[0].clone();
    let mut v_phrase = V::Undef;
    'l55: for x54 in rt::iter(&v_group)? {
        v_phrase = x54;
        if rt::contains(&v_phrase, rt::k(K + 0 /*   */))? {
            if rt::contains(&v_said, &v_phrase)? {
                return Ok(V::Bool(true));
            }
        } else {
            if rt::contains(&v_words, &v_phrase)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}) };
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_LEASEHOLD)], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_ABROAD)], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 16 /* service charge */))? && !rt::truthy(&rt::call(&v_has.clone(), &[rt::add(&rt::add(&rt::g(n::G__TIP_HAIR), &rt::g(n::G__TIP_TAXI))?, &rt::g(n::G__TIP_DELIVERY))?], &[])?)) {
        return Ok(rt::k(K + 17).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_HAIR)], &[])?) {
        return Ok(rt::k(K + 18).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_TAXI)], &[])?) {
        return Ok(rt::k(K + 19).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_ROUND)], &[])?) {
        return Ok(rt::k(K + 20).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_DELIVERY)], &[])?) {
        return Ok(rt::k(K + 21).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_TRADES)], &[])?) {
        return Ok(rt::k(K + 22).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_TATTOO)], &[])?) {
        return Ok(rt::k(K + 23).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_MOVERS)], &[])?) {
        return Ok(rt::k(K + 24).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_GUIDE)], &[])?) {
        return Ok(rt::k(K + 25).clone());
    }
    if { let mut r56 = false;
    'g56: for x57 in rt::iter(rt::k(K + 26))? {
    let v_word = x57;
    if rt::contains(&v_said, &v_word)? { r56 = true; break 'g56; }
    }
r56 } {
        return Ok(rt::k(K + 27).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_RESTAURANT)], &[])?) {
        return Ok(rt::k(K + 28).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_PUB)], &[])?) {
        return Ok(rt::k(K + 29).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_CAFE)], &[])?) {
        return Ok(rt::k(K + 30).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_HOTEL)], &[])?) {
        return Ok(rt::k(K + 31).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__TIP_CLEANER)], &[])?) {
        return Ok(rt::k(K + 32).clone());
    }
    v_bill = self::_the_bill_amount(&[v_said.clone()])?;
    if !rt::is_none(&v_bill) {
        let p58_0 = rt::mul(&v_bill, &V::Float(0.1))?;
        let p58_1 = rt::mul(&v_bill, &V::Float(0.125))?;
        v_low = p58_0;
        v_high = p58_1;
        v_answer = rt::rem(rt::k(K + 33), &V::tuple(vec![self::_a_sum(&[v_bill.clone()])?, self::_a_sum(&[v_low.clone()])?, self::_a_sum(&[v_high.clone()])?, self::_a_sum(&[v_low.clone()])?, self::_a_sum(&[v_high.clone()])?]))?;
        if rt::ge(&rt::sub(&v_high, &v_low)?, &V::Int(2))? {
            let z59 = rt::rem(rt::k(K + 34 /* , and %s is what people leave */), &self::_whole_pounds(&[v_low.clone(), v_high.clone()])?)?;
            rt::iadd(&mut v_answer, &z59)?;
        }
        return Ok(rt::add(&v_answer, rt::k(K + 35))?);
    }
    return Ok(rt::k(K + 36).clone());
}
static SIG__tipping: rt::Sig = rt::Sig { name: "_tipping", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless the thing sent is a medium that is never posted.
///
/// The fence is the medium, not a list of postal objects: "i sent it on monday and it still
/// hasnt arrived yet" is a parcel more often than anything else and has no object at all, so
/// requiring one lost it, while an email, a text and a message always name themselves.
pub fn _a_posted_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l60: Vec<V> = Vec::new();
    for x61 in rt::iter(rt::k(K + 37))? {
    let v_key = x61;
    l60.push(rt::str(&{ let o62 = rt::get(&{ let o64 = v_understood.clone(); if rt::truthy(&o64) { o64 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o62) { o62 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l60 })?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r65 = false;
    'g65: for x66 in rt::iter(&rt::g(n::G__NOT_POSTED))? {
    let v_word = x66;
    if rt::contains(&v_said, &v_word)? { r65 = true; break 'g65; }
    }
r65 }));
}
static SIG__a_posted_thing: rt::Sig = rt::Sig { name: "_a_posted_thing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The claim, or the document route when the thing that went missing is a passport.
pub fn _claim_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l67: Vec<V> = Vec::new();
    for x68 in rt::iter(rt::k(K + 37))? {
    let v_key = x68;
    l67.push(rt::str(&{ let o69 = rt::get(&{ let o71 = v_understood.clone(); if rt::truthy(&o71) { o71 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o69) { o69 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l67 })?)?;
    if (rt::contains(&v_said, rt::k(K + 38 /* passport */))? || rt::contains(&v_said, rt::k(K + 39 /* passport office */))? || rt::contains(&v_said, rt::k(K + 40 /* travel document */))?) {
        return Ok(rt::g(n::G__PASSPORT_CLAIM));
    }
    return Ok(rt::g(n::G__PARCEL_CLAIM));
}
static SIG__claim_reply: rt::Sig = rt::Sig { name: "_claim_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The passport photo line answered in the form it was asked: where, how much, or the rules.
///
/// Every photo line came back with the rules, because the branch below read the word "photo" and
/// nothing else. "Where can i get a passport photo" and "how much does a passport photo cost"
/// are their own questions, and the person typing them already knows a photo is needed: they
/// want the place or the price. Each answer still closes with the rule that decides whether the
/// photo is used, because that is what saves a second trip.
pub fn _the_photo_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__PHOTO_PRICE), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G__PASSPORT_PHOTO_PRICE));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__PHOTO_WHERE), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G__PASSPORT_PHOTO_PLACES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__PHOTO_AT_HOME), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G__PASSPORT_PHOTO_AT_HOME));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__PHOTO_CHEAP), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G__PASSPORT_PHOTO_PRICE));
    }
    return Ok(rt::g(n::G__PASSPORT_PHOTO_RULES));
}
static SIG__the_photo_answer: rt::Sig = rt::Sig { name: "_the_photo_answer", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Applying for, renewing or photographing a passport: what it takes and how long to allow.
pub fn _passport_queue(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = { let o72 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o72) { o72 } else { rt::k(K + 1 /*  */).clone() } };
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 41 /* \\bphotos?\\b|\\bphoto rules\\b|\\bpictures?\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(self::_the_photo_answer(&[v_text.clone()])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 42).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 43).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 44).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 45).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 46).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 47).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 48).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 49).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 50).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 51).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 52 /* \\bhow long\\b|\\bwait(?:ing)?\\b|\\bsoon\\b|\\bprocessing\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 53).clone());
    }
    return Ok(rt::k(K + 54).clone());
}
static SIG__passport_queue: rt::Sig = rt::Sig { name: "_passport_queue", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _tenancy_copy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::join(rt::k(K + 0 /*   */), { let mut l73: Vec<V> = Vec::new();
    for x74 in rt::iter(rt::k(K + 55))? {
    let v_key = x74;
    l73.push(rt::lower(&rt::str(&{ let o75 = rt::get(&{ let o77 = v_understood.clone(); if rt::truthy(&o77) { o77 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o75) { o75 } else { rt::k(K + 1 /*  */).clone() } }))?);
    }
l73 })?)?, rt::k(K + 0 /*   */))?;
    if { let mut r78 = false;
    'g78: for x79 in rt::iter(rt::k(K + 56))? {
    let v_mark = x79;
    if rt::contains(&v_said, &v_mark)? { r78 = true; break 'g78; }
    }
r78 } {
        return Ok(rt::g(n::G__TENANCY_DEFINITION));
    }
    return Ok(rt::k(K + 57).clone());
}
static SIG__tenancy_copy: rt::Sig = rt::Sig { name: "_tenancy_copy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when at least one "fine" in the line is the noun, not a known adjective.
pub fn _a_fine_is_a_paper(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    'l81: for x80 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 58 /* \\bfine\\b(?:\\s+([a-z0-9']+))? */).clone(), v_line.clone()], &[])?)? {
        v_match = x80;
        v_word = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        if (rt::is_none(&v_word) || !rt::contains(&rt::g(n::G__FINE_ADJECTIVE_AFTER), &v_word)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_fine_is_a_paper: rt::Sig = rt::Sig { name: "_a_fine_is_a_paper", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The line the user typed, from whichever field the reading carries it in.
pub fn _the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    v_reading = { let o83 = v_understood.clone(); if rt::truthy(&o83) { o83 } else { V::dict(rt::Dict::default()) } };
    return Ok({ let o87 = rt::str(&{ let o89 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o89) { o89 } else { { let o88 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o88) { o88 } else { rt::k(K + 1 /*  */).clone() } } } }); if rt::truthy(&o87) { o87 } else { rt::join(rt::k(K + 0 /*   */), { let mut l84: Vec<V> = Vec::new();
    for x85 in rt::iter(&{ let o86 = rt::get(&v_reading, rt::k(K + 60 /* words */))?; if rt::truthy(&o86) { o86 } else { rt::k(K + 59).clone() } })? {
    let v_one = x85;
    l84.push(rt::str(&v_one));
    }
l84 })? } });
}
static SIG__the_line: rt::Sig = rt::Sig { name: "_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks about a place rather than saying something about a school.
pub fn _an_ask_about_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = self::_the_line(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_FEELING_ABOUT_IT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__AN_ASK_ABOUT_A_PLACE), "search", &[v_text.clone()], &[])?)));
}
static SIG__an_ask_about_a_place: rt::Sig = rt::Sig { name: "_an_ask_about_a_place", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is using "fine" as an adjective with nothing about a court in it.
pub fn _the_fine_is_the_noun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 61 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o91 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o91) { o91 } else { { let o90 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o90) { o90 } else { rt::k(K + 1 /*  */).clone() } } } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 62 /* \\bfined\\b|\\bfines\\b */).clone(), v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__FINE_AS_A_MOOD), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool({ let mut r92 = false;
        'g92: for x93 in rt::iter(&rt::g(n::G__FINE_IS_THE_NOUN))? {
        let v_word = x93;
        if rt::contains(&v_line, &v_word)? { r92 = true; break 'g92; }
        }
r92 }));
    }
    return Ok({ let o96 = self::_a_fine_is_a_paper(&[v_line.clone()])?; if rt::truthy(&o96) { o96 } else { V::Bool({ let mut r94 = false;
    'g94: for x95 in rt::iter(&rt::g(n::G__FINE_IS_THE_NOUN))? {
    let v_word = x95;
    if rt::contains(&v_line, &v_word)? { r94 = true; break 'g94; }
    }
r94 }) } });
}
static SIG__the_fine_is_the_noun: rt::Sig = rt::Sig { name: "_the_fine_is_the_noun", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _the_excess_is_a_price_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o98 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o98) { o98 } else { { let o97 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o97) { o97 } else { rt::k(K + 1 /*  */).clone() } } } };
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__EXCESS), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__EXCESS_PRICE_ASK), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_CLAIM_OR_LOSS), "search", &[v_text.clone()], &[])?))));
}
static SIG__the_excess_is_a_price_question: rt::Sig = rt::Sig { name: "_the_excess_is_a_price_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what a voluntary or compulsory excess is, and not the dictionary row's.
///
/// The dictionary row answers a line that says "an excess", "insurance excess" or "policy excess",
/// so this one stands down for it rather than shadowing the same answer. It also stands down for
/// a price question ("does a bigger voluntary excess save much"), a claim or loss, and "my"/"our"
/// (the figure in their own policy is read off the schedule). A word outside the definition's own
/// vocabulary means the subject is something else ("what is excess baggage"), so only a line that
/// says nothing but the ask and the policy words gets the answer.
pub fn _the_excess_is_what_it_means(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = { let o100 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o100) { o100 } else { { let o99 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o99) { o99 } else { rt::k(K + 1 /*  */).clone() } } } };
    if rt::truthy(&rt::method(&rt::g(n::G__EXCESS_DICTIONARY_PHRASE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__EXCESS_PRICE_ASK), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_CLAIM_OR_LOSS), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 63 /* [a-z0-9']+ */).clone(), rt::lower(&v_text)?], &[])?;
    if (!rt::truthy(&v_words) || { let mut r101 = false;
    'g101: for x102 in rt::iter(&v_words)? {
    let v_word = x102;
    if rt::contains(rt::k(K + 64), &v_word)? { r101 = true; break 'g101; }
    }
r101 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r103 = true;
    'g103: for x104 in rt::iter(&v_words)? {
    let v_word = x104;
    if !rt::contains(&rt::g(n::G__EXCESS_DEFINITION_WORDS), &v_word)? { r103 = false; break 'g103; }
    }
r103 }));
}
static SIG__the_excess_is_what_it_means: rt::Sig = rt::Sig { name: "_the_excess_is_what_it_means", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when "con" in the line belongs to air con, con carne or a list of pros and cons.
pub fn _con_is_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o105 = rt::get(&{ let o107 = v_understood.clone(); if rt::truthy(&o107) { o107 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o105) { o105 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 65 /* \\bcons?\\b|\\bconned\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 66 /* \\bconned\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__CON_IS_ANOTHER_WORD), "search", &[v_text.clone()], &[])?)));
}
static SIG__con_is_the_question: rt::Sig = rt::Sig { name: "_con_is_the_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whoever was caught out is the one who rings the bank, and the card says whose phone call
/// it is: "i got scammed" is the person's own bank, "my mum got scammed" is hers.
pub fn _scammed_already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::str(&{ let o108 = rt::get(&{ let o110 = v_understood.clone(); if rt::truthy(&o110) { o110 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o108) { o108 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSE_WAS_SCAMMED), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 67).clone());
    }
    return Ok(rt::k(K + 68).clone());
}
static SIG__scammed_already: rt::Sig = rt::Sig { name: "_scammed_already", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The word the line asks about, defined in the first sentence.
///
/// The reply is called with the reading and sometimes only with the memory, so whichever of the
/// two carries the reading is the one read: a row that raises on the calling convention is a row
/// that is never reached.
pub fn _legal_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_first = a[0].clone();
    let mut v_second = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_key = V::Undef;
    v_understood = V::None;
    'l112: for x111 in rt::iter(&V::tuple(vec![v_first.clone(), v_second.clone()]))? {
        v_candidate = x111;
        if (rt::isa(&v_candidate, &[B::dict]) && rt::contains(&v_candidate, rt::k(K + 60 /* words */))?) {
            v_understood = v_candidate.clone();
        } else {
            if (rt::isa(&v_candidate, &[B::dict]) && rt::isa(&rt::get(&v_candidate, rt::k(K + 69 /* understood */))?, &[B::dict])) {
                v_understood = rt::index(&v_candidate, rt::k(K + 69 /* understood */))?;
            }
        }
    }
    v_words = V::list({ let mut l113: Vec<V> = Vec::new();
    for x114 in rt::iter(&{ let o115 = rt::get(&{ let o117 = v_understood.clone(); if rt::truthy(&o117) { o117 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 60 /* words */))?; if rt::truthy(&o115) { o115 } else { rt::k(K + 59).clone() } })? {
    let v_word = x114;
    l113.push(rt::lower(&rt::str(&v_word))?);
    }
l113 });
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?;
    'l119: for x118 in rt::iter(&rt::g(n::G__LEGAL_WORDS))? {
        let w120 = x118;
        let u120 = rt::unpack(&w120, 2)?;
        v_keys = u120[0].clone();
        v_reply = u120[1].clone();
        'l122: for x121 in rt::iter(&v_keys)? {
            v_key = x121;
            if ((rt::contains(&v_key, rt::k(K + 0 /*   */))? && rt::contains(&v_text, &v_key)?) || rt::contains(&v_words, &v_key)?) {
                return Ok(v_reply.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__legal_word: rt::Sig = rt::Sig { name: "_legal_word", params: &["first", "second"], positional: 2, vararg: false, kwarg: false };

/// The library's answer to the question the line asked about its loan.
///
/// Six questions share one subject, and answering the wrong one is what this row did before:
/// "how many books can i borrow from the library" got the loan length, and "can i reserve a
/// book at the library" got the fines. The reading is the ask, in the order a person means it:
/// renewing, then how many, then reserving, then a lost or damaged copy, then a late one, then
/// returning it, and only then the length of the loan itself.
pub fn _the_library_loan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::rem(rt::k(K + 70 /*  %s  */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o126 = rt::get(&{ let o128 = v_reading.clone(); if rt::truthy(&o128) { o128 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o126) { o126 } else { { let o123 = rt::get(&{ let o125 = v_reading.clone(); if rt::truthy(&o125) { o125 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o123) { o123 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__LIBRARY_RENEW), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 71).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__LIBRARY_COUNT), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 72).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__LIBRARY_RESERVE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 73).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__LIBRARY_LOST), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 74).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__LIBRARY_LATE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 75).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__LIBRARY_RETURN), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 76).clone());
    }
    return Ok(rt::k(K + 77).clone());
}
static SIG__the_library_loan: rt::Sig = rt::Sig { name: "_the_library_loan", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_NO_DRUGS, rt::import_from(crate::knowledge::health::ID, "NO_DRUGS")?);
    rt::gset(n::G_A_HOURS_ASK, rt::import_from(crate::knowledge::lookup::ID, "A_HOURS_ASK")?);
    rt::gset(n::G_IMPROVE, rt::import_from(crate::knowledge::lookup::ID, "IMPROVE")?);
    rt::gset(n::G_a_price_not_a_loan, rt::import_from(crate::knowledge::lookup::ID, "a_price_not_a_loan")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_APP_ACCOUNT_WORDS, rt::import_from(crate::knowledge::technology::ID, "APP_ACCOUNT_WORDS")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 78).clone());
    rt::gset(n::G__NAME_DIVORCE, rt::k(K + 79).clone());
    rt::gset(n::G__NAME_CHILD, rt::k(K + 80).clone());
    rt::gset(n::G__A_STREET_PLACE, rt::pattern(rt::k(K + 81), &V::Int(0))?);
    rt::gset(n::G__THE_DRAIN, rt::pattern(rt::k(K + 82 /* \\b(?:drain|drains|drainage|gully|gullies)\\b */), &V::Int(0))?);
    rt::gset(n::G__ASKS_WHO, rt::pattern(rt::k(K + 83), &V::Int(0))?);
    rt::gset(n::G__council_owns_the_drain, rt::def(&SIG__council_owns_the_drain, vec![], self::_council_owns_the_drain));
    rt::gset(n::G__ONLY_THE_ASK, rt::pattern(rt::k(K + 84), &V::Int(0))?);
    rt::gset(n::G__a_complaint_with_no_subject, rt::def(&SIG__a_complaint_with_no_subject, vec![], self::_a_complaint_with_no_subject));
    rt::gset(n::G__change_name, rt::def(&SIG__change_name, vec![], self::_change_name));
    rt::gset(n::G__CANCEL_SENT, rt::k(K + 85).clone());
    rt::gset(n::G__CANCEL_RETURN, rt::k(K + 86).clone());
    rt::gset(n::G__CANCEL_AT_WAREHOUSE, rt::k(K + 87).clone());
    rt::gset(n::G__CANCEL_WINDOW, rt::k(K + 88).clone());
    rt::gset(n::G__CANCEL_REFUSE, rt::k(K + 89).clone());
    rt::gset(n::G__CANCEL_REFUND, rt::k(K + 90).clone());
    rt::gset(n::G__cancel_order_reply, rt::def(&SIG__cancel_order_reply, vec![], self::_cancel_order_reply));
    rt::gset(n::G__TIP_TAXI, rt::k(K + 91).clone());
    rt::gset(n::G__TIP_ROUND, rt::k(K + 92).clone());
    rt::gset(n::G__TIP_DELIVERY, rt::k(K + 93).clone());
    rt::gset(n::G__TIP_RESTAURANT, rt::k(K + 94).clone());
    rt::gset(n::G__TIP_PUB, rt::k(K + 95).clone());
    rt::gset(n::G__TIP_HAIR, rt::k(K + 96).clone());
    rt::gset(n::G__TIP_TRADES, rt::k(K + 97).clone());
    rt::gset(n::G__TIP_TATTOO, rt::k(K + 98).clone());
    rt::gset(n::G__TIP_MOVERS, rt::k(K + 99).clone());
    rt::gset(n::G__TIP_GUIDE, rt::k(K + 100).clone());
    rt::gset(n::G__TIP_HOTEL, rt::k(K + 101).clone());
    rt::gset(n::G__TIP_CLEANER, rt::k(K + 102).clone());
    rt::gset(n::G__TIP_CAFE, rt::k(K + 103).clone());
    rt::gset(n::G__TIP_LEASEHOLD, rt::k(K + 104).clone());
    rt::gset(n::G__TIP_THE_PLACE, rt::k(K + 105).clone());
    rt::gset(n::G__TIP_ABROAD, rt::k(K + 106).clone());
    rt::gset(n::G_STOLEN_BAG, rt::k(K + 107).clone());
    rt::gset(n::G_AWAY, rt::k(K + 108).clone());
    rt::gset(n::G_STOLEN_BAG_AWAY, rt::k(K + 109).clone());
    rt::gset(n::G__stolen_bag, rt::def(&SIG__stolen_bag, vec![], self::_stolen_bag));
    rt::gset(n::G_STOLEN_THING_BIKE, rt::k(K + 110).clone());
    rt::gset(n::G_STOLEN_THING_TOOLS, rt::k(K + 111).clone());
    rt::gset(n::G_STOLEN_THING_PARCEL, rt::k(K + 112).clone());
    rt::gset(n::G_STOLEN_THING_GEAR, rt::k(K + 113).clone());
    rt::gset(n::G__STOLEN_THINGS, V::tuple(vec![V::tuple(vec![rt::k(K + 114).clone(), rt::g_checked(n::G_STOLEN_THING_BIKE, "STOLEN_THING_BIKE")?]), V::tuple(vec![rt::k(K + 115).clone(), rt::g_checked(n::G_STOLEN_THING_TOOLS, "STOLEN_THING_TOOLS")?]), V::tuple(vec![rt::k(K + 116).clone(), rt::g_checked(n::G_STOLEN_THING_PARCEL, "STOLEN_THING_PARCEL")?])]));
    rt::gset(n::G__the_stolen_thing, rt::def(&SIG__the_stolen_thing, vec![], self::_the_stolen_thing));
    rt::gset(n::G__THE_SUM_IN_A_TIP_LINE, rt::pattern(rt::k(K + 117 /* (?:£|\\$|\\u20ac)?\\s*(\\d+(?:\\.\\d+)?) */), &V::Int(2))?);
    rt::gset(n::G__a_sum, rt::def(&SIG__a_sum, vec![], self::_a_sum));
    rt::gset(n::G__whole_pounds, rt::def(&SIG__whole_pounds, vec![], self::_whole_pounds));
    rt::gset(n::G__the_bill_amount, rt::def(&SIG__the_bill_amount, vec![], self::_the_bill_amount));
    rt::gset(n::G__tipping, rt::def(&SIG__tipping, vec![], self::_tipping));
    rt::gset(n::G__POSTED_THING, rt::k(K + 118).clone());
    rt::gset(n::G__NOT_POSTED, rt::split(rt::k(K + 119))?);
    rt::gset(n::G__a_posted_thing, rt::def(&SIG__a_posted_thing, vec![], self::_a_posted_thing));
    rt::gset(n::G__PASSPORT_CLAIM, rt::k(K + 120).clone());
    rt::gset(n::G__PARCEL_CLAIM, rt::k(K + 121).clone());
    rt::gset(n::G__claim_reply, rt::def(&SIG__claim_reply, vec![], self::_claim_reply));
    rt::gset(n::G__PASSPORT_PHOTO_RULES, rt::k(K + 122).clone());
    rt::gset(n::G__PASSPORT_PHOTO_PLACES, rt::k(K + 123).clone());
    rt::gset(n::G__PASSPORT_PHOTO_AT_HOME, rt::k(K + 124).clone());
    rt::gset(n::G__PASSPORT_PHOTO_PRICE, rt::k(K + 125).clone());
    rt::gset(n::G__PHOTO_WHERE, rt::pattern(rt::k(K + 126), &V::Int(0))?);
    rt::gset(n::G__PHOTO_PRICE, rt::pattern(rt::k(K + 127), &V::Int(0))?);
    rt::gset(n::G__PHOTO_CHEAP, rt::pattern(rt::k(K + 128 /* \\bcheap(?:est)?\\b|\\bexpensive\\b|\\bafford\\b */), &V::Int(0))?);
    rt::gset(n::G__PHOTO_AT_HOME, rt::pattern(rt::k(K + 129), &V::Int(0))?);
    rt::gset(n::G__the_photo_answer, rt::def(&SIG__the_photo_answer, vec![], self::_the_photo_answer));
    rt::gset(n::G__passport_queue, rt::def(&SIG__passport_queue, vec![], self::_passport_queue));
    rt::gset(n::G__TENANCY_DEFINITION, rt::k(K + 130).clone());
    rt::gset(n::G__tenancy_copy, rt::def(&SIG__tenancy_copy, vec![], self::_tenancy_copy));
    rt::gset(n::G__FINE_AS_A_MOOD, rt::pattern(rt::k(K + 131), &V::Int(0))?);
    rt::gset(n::G__FINE_IS_THE_NOUN, rt::k(K + 132).clone());
    rt::gset(n::G__FINE_ADJECTIVE_AFTER, rt::b(B::frozenset, &[rt::k(K + 133).clone()], &[])?);
    rt::gset(n::G__a_fine_is_a_paper, rt::def(&SIG__a_fine_is_a_paper, vec![], self::_a_fine_is_a_paper));
    rt::gset(n::G__A_FEELING_ABOUT_IT, rt::pattern(rt::k(K + 134), &V::Int(2))?);
    rt::gset(n::G__AN_ASK_ABOUT_A_PLACE, rt::pattern(rt::k(K + 135), &V::Int(2))?);
    rt::gset(n::G__the_line, rt::def(&SIG__the_line, vec![], self::_the_line));
    rt::gset(n::G__an_ask_about_a_place, rt::def(&SIG__an_ask_about_a_place, vec![], self::_an_ask_about_a_place));
    rt::gset(n::G__the_fine_is_the_noun, rt::def(&SIG__the_fine_is_the_noun, vec![], self::_the_fine_is_the_noun));
    rt::gset(n::G__EXCESS, rt::pattern(rt::k(K + 136 /* \\bexcess(?:es)?\\b|\\bpremium\\b */), &V::Int(2))?);
    rt::gset(n::G__EXCESS_PRICE_ASK, rt::pattern(rt::k(K + 137), &V::Int(2))?);
    rt::gset(n::G__A_CLAIM_OR_LOSS, rt::pattern(rt::k(K + 138), &V::Int(2))?);
    rt::gset(n::G__the_excess_is_a_price_question, rt::def(&SIG__the_excess_is_a_price_question, vec![], self::_the_excess_is_a_price_question));
    rt::gset(n::G__EXCESS_DICTIONARY_PHRASE, rt::pattern(rt::k(K + 139), &V::Int(2))?);
    rt::gset(n::G__EXCESS_DEFINITION_WORDS, rt::b(B::frozenset, &[rt::k(K + 140).clone()], &[])?);
    rt::gset(n::G__the_excess_is_what_it_means, rt::def(&SIG__the_excess_is_what_it_means, vec![], self::_the_excess_is_what_it_means));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i129: Vec<V> = Vec::new();
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 141 /* moving-address */).clone(), rt::k(K + 142).clone(), rt::k(K + 143).clone(), rt::k(K + 144).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 145 /* wrong-or-cold-food */).clone(), rt::k(K + 146).clone(), rt::k(K + 147).clone(), rt::k(K + 148).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 149 /* card-lost */).clone(), rt::k(K + 150).clone(), rt::k(K + 151).clone(), rt::k(K + 152).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 153 /* bag-stolen */).clone(), rt::k(K + 154).clone(), rt::g(n::G__stolen_bag), rt::k(K + 155).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 156 /* a-thing-was-stolen */).clone(), rt::k(K + 157).clone(), rt::g(n::G__the_stolen_thing), rt::k(K + 158).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 159 /* tipping */).clone(), rt::k(K + 160).clone(), rt::g(n::G__tipping), rt::add(&rt::add(&rt::g_checked(n::G__TIP_ABROAD, "_TIP_ABROAD")?, rt::k(K + 161))?, &rt::g_checked(n::G__TIP_THE_PLACE, "_TIP_THE_PLACE")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 162 /* home-alone-kids */).clone(), rt::k(K + 163).clone(), rt::k(K + 164).clone(), rt::k(K + 165).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 166 /* passport-how-long */).clone(), rt::k(K + 167).clone(), rt::g(n::G__passport_queue), rt::k(K + 168).clone(), V::Int(1), rt::k(K + 169).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 170 /* pothole-report */).clone(), rt::k(K + 171).clone(), rt::k(K + 172).clone(), rt::k(K + 173).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 174 /* passport-arrived-late */).clone(), rt::k(K + 175).clone(), rt::k(K + 176).clone(), rt::k(K + 177).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 178 /* passport-child */).clone(), rt::k(K + 179).clone(), rt::k(K + 180).clone(), rt::k(K + 181).clone(), V::Int(1), rt::k(K + 182).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 183 /* birth-certificate-copy */).clone(), rt::k(K + 184).clone(), rt::k(K + 185).clone(), rt::k(K + 186).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 187 /* licence-renewal */).clone(), rt::k(K + 188).clone(), rt::k(K + 189).clone(), rt::k(K + 190).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 191 /* licence-lost */).clone(), rt::k(K + 192).clone(), rt::k(K + 193).clone(), rt::k(K + 194).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 195 /* tyre-flat */).clone(), rt::k(K + 196).clone(), rt::k(K + 197).clone(), rt::k(K + 198).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 199 /* tyre-blowout-moving */).clone(), rt::k(K + 200).clone(), rt::k(K + 201).clone(), rt::k(K + 202).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 203 /* hard-shoulder-stuck */).clone(), rt::k(K + 204).clone(), rt::k(K + 205).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 206 /* energy-switch */).clone(), rt::k(K + 207).clone(), rt::k(K + 208).clone(), rt::k(K + 209).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 210 /* ring-about-a-price */).clone(), rt::k(K + 211).clone(), rt::k(K + 212).clone(), rt::k(K + 213).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 214 /* ask-a-discount */).clone(), rt::k(K + 215).clone(), rt::k(K + 216).clone(), rt::k(K + 217).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_a_price_not_a_loan), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 218 /* haggle-a-car */).clone(), rt::k(K + 219).clone(), rt::k(K + 220).clone(), rt::k(K + 221).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_a_price_not_a_loan), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 222 /* sale-refund */).clone(), rt::k(K + 223).clone(), rt::k(K + 224).clone(), rt::k(K + 225).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 226 /* return-window */).clone(), rt::k(K + 227).clone(), rt::k(K + 228).clone(), rt::k(K + 229).clone(), V::Int(0), rt::k(K + 230).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 231 /* cooling-off */).clone(), rt::k(K + 232).clone(), rt::k(K + 233).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 234 /* cancel-order */).clone(), rt::k(K + 235).clone(), rt::g(n::G__cancel_order_reply), rt::k(K + 236).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 237 /* stuck-in-a-contract */).clone(), rt::k(K + 238).clone(), rt::k(K + 239).clone(), rt::k(K + 240).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 241 /* cancel-utility */).clone(), rt::k(K + 242).clone(), rt::k(K + 243).clone(), rt::add(rt::k(K + 244), &rt::g_checked(n::G_APP_ACCOUNT_WORDS, "APP_ACCOUNT_WORDS")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 245 /* out-of-contract */).clone(), rt::k(K + 246).clone(), rt::k(K + 247).clone(), rt::k(K + 248).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 249 /* cancel-gym */).clone(), rt::k(K + 250).clone(), rt::k(K + 251).clone(), rt::k(K + 252).clone(), V::Int(0), rt::k(K + 253).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 254 /* post-times */).clone(), rt::k(K + 255).clone(), rt::k(K + 256).clone(), rt::k(K + 257).clone(), V::Int(0), rt::k(K + 258).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 259 /* track-a-parcel-i-sent */).clone(), rt::k(K + 260).clone(), rt::k(K + 261).clone(), rt::k(K + 262).clone(), V::Int(0), rt::k(K + 263).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 264 /* parcel-i-sent-went-missing */).clone(), rt::k(K + 265).clone(), rt::g(n::G__claim_reply), rt::k(K + 266).clone(), V::Int(2), rt::k(K + 267).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_posted_thing), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 268 /* postage-cost */).clone(), rt::k(K + 269).clone(), rt::k(K + 270).clone(), rt::k(K + 271).clone(), V::Int(2), rt::k(K + 272).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 273 /* send-parcel */).clone(), rt::k(K + 274).clone(), rt::k(K + 275).clone(), rt::k(K + 276).clone(), V::Int(0), rt::k(K + 277).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 278 /* switch-bank-account */).clone(), rt::k(K + 279).clone(), rt::k(K + 280).clone(), rt::k(K + 281).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 282 /* open-bank-account */).clone(), rt::k(K + 283).clone(), rt::k(K + 284).clone(), rt::add(rt::k(K + 285), &rt::g_checked(n::G_A_HOURS_ASK, "A_HOURS_ASK")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 286 /* tv-licence */).clone(), rt::k(K + 287).clone(), rt::k(K + 288).clone(), rt::k(K + 289).clone(), V::Int(0), rt::k(K + 290).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 291 /* voting-age */).clone(), rt::k(K + 292).clone(), rt::k(K + 293).clone(), rt::k(K + 294).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 295 /* register-to-vote */).clone(), rt::k(K + 296).clone(), rt::k(K + 297).clone(), rt::k(K + 298).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 299 /* rent-a-flat */).clone(), rt::k(K + 300).clone(), rt::k(K + 301).clone(), rt::k(K + 302).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 303 /* landlord-reference */).clone(), rt::k(K + 304).clone(), rt::k(K + 305).clone(), rt::k(K + 306).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 307 /* tenancy-copy */).clone(), rt::k(K + 308).clone(), rt::g(n::G__tenancy_copy), rt::k(K + 309).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 310 /* gas-safety-certificate */).clone(), rt::k(K + 311).clone(), rt::k(K + 312).clone(), rt::k(K + 313).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 314 /* bus-lane-fine */).clone(), rt::k(K + 315).clone(), rt::k(K + 316).clone(), rt::k(K + 317).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 318 /* speeding-notice */).clone(), rt::k(K + 319).clone(), rt::k(K + 320).clone(), rt::k(K + 321).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 322 /* court-witness */).clone(), rt::k(K + 323).clone(), rt::k(K + 324).clone(), rt::k(K + 325).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 326 /* jury-service */).clone(), rt::k(K + 327).clone(), rt::k(K + 328).clone(), rt::k(K + 329).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 330 /* unpaid-fine-court */).clone(), rt::k(K + 331).clone(), rt::k(K + 332).clone(), rt::k(K + 333).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_fine_is_the_noun), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 334 /* energy-complaint */).clone(), rt::k(K + 335).clone(), rt::k(K + 336).clone(), rt::k(K + 337).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 338 /* energy-credit-refund */).clone(), rt::k(K + 339).clone(), rt::k(K + 340).clone(), rt::k(K + 341).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 342 /* energy-supplier-bust */).clone(), rt::k(K + 343).clone(), rt::k(K + 344).clone(), rt::k(K + 345).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 346 /* work-from-home-council */).clone(), rt::k(K + 347).clone(), rt::k(K + 348).clone(), rt::k(K + 349).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 350 /* split-bill-fairly */).clone(), rt::k(K + 351).clone(), rt::k(K + 352).clone(), rt::k(K + 353).clone(), V::Int(1), rt::k(K + 354).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 355 /* gym-worth-it */).clone(), rt::k(K + 356).clone(), rt::k(K + 357).clone(), rt::k(K + 358).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 359 /* budget-how */).clone(), rt::k(K + 360).clone(), rt::k(K + 361).clone(), rt::k(K + 362).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 363 /* christmas-budget */).clone(), rt::k(K + 364).clone(), rt::k(K + 365).clone(), rt::k(K + 366).clone(), V::Int(1), rt::k(K + 367).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 368 /* probate-how-long */).clone(), rt::k(K + 369).clone(), rt::k(K + 370).clone(), rt::k(K + 371).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 372 /* register-death */).clone(), rt::k(K + 373).clone(), rt::k(K + 374).clone(), rt::k(K + 375).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 376 /* who-pays-for-the-funeral */).clone(), rt::k(K + 377).clone(), rt::k(K + 378).clone(), rt::k(K + 379).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 380 /* funeral-without-a-director */).clone(), rt::k(K + 381).clone(), rt::k(K + 382).clone(), rt::k(K + 383).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 384 /* change-name */).clone(), rt::k(K + 385).clone(), rt::g(n::G__change_name), rt::k(K + 386).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 387 /* parking-ticket */).clone(), rt::k(K + 388).clone(), rt::k(K + 389).clone(), rt::k(K + 390).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 391 /* bank-scam-call */).clone(), rt::k(K + 392).clone(), rt::k(K + 393).clone(), rt::k(K + 394).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 395 /* new-bin */).clone(), rt::k(K + 396).clone(), rt::k(K + 397).clone(), rt::k(K + 398).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 399 /* missed-collection */).clone(), rt::k(K + 400).clone(), rt::k(K + 401).clone(), rt::k(K + 402).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 403 /* council-tax-letter */).clone(), rt::k(K + 404).clone(), rt::k(K + 405).clone(), rt::k(K + 406).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 407 /* a-letter-i-cannot-follow */).clone(), rt::k(K + 408).clone(), rt::k(K + 409).clone(), rt::k(K + 410).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 411 /* council-tax-arrears */).clone(), rt::k(K + 412).clone(), rt::k(K + 413).clone(), rt::k(K + 414).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 415 /* council-tax-in-one-go */).clone(), rt::k(K + 416).clone(), rt::k(K + 417).clone(), rt::k(K + 418).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 419 /* council-tax-band */).clone(), rt::k(K + 420).clone(), rt::k(K + 421).clone(), rt::k(K + 422).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 423 /* charity-fundraising */).clone(), rt::k(K + 424).clone(), rt::k(K + 425).clone(), rt::k(K + 426).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 427 /* council-tax-rise */).clone(), rt::k(K + 428).clone(), rt::k(K + 429).clone(), rt::k(K + 430).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 431 /* council-tax-amount */).clone(), rt::k(K + 432).clone(), rt::k(K + 433).clone(), rt::k(K + 434).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 435 /* house-worth-buying */).clone(), rt::k(K + 436).clone(), rt::k(K + 437).clone(), rt::k(K + 438).clone(), V::Int(0), rt::k(K + 439).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 440 /* parcel-redelivery */).clone(), rt::k(K + 441).clone(), rt::k(K + 442).clone(), rt::k(K + 443).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 444 /* car-insurance-renewal */).clone(), rt::k(K + 445).clone(), rt::k(K + 446).clone(), rt::k(K + 447).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 448 /* stop-junk-mail */).clone(), rt::k(K + 449).clone(), rt::k(K + 450).clone(), rt::k(K + 451).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 452 /* end-tenancy-early */).clone(), rt::k(K + 453).clone(), rt::k(K + 454).clone(), rt::k(K + 455).clone(), V::Int(0), rt::k(K + 456).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 457 /* tell-the-landlord-im-leaving */).clone(), rt::k(K + 458).clone(), rt::k(K + 459).clone(), rt::k(K + 460).clone(), V::Int(0), rt::k(K + 461).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 462 /* child-bank-account */).clone(), rt::k(K + 463).clone(), rt::k(K + 464).clone(), rt::k(K + 465).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 466 /* register-with-a-dentist */).clone(), rt::k(K + 467).clone(), rt::k(K + 468).clone(), rt::k(K + 469).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 470 /* cancel-an-appointment */).clone(), rt::k(K + 471).clone(), rt::k(K + 472).clone(), rt::k(K + 473).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 474 /* repeat-prescription */).clone(), rt::k(K + 475).clone(), rt::k(K + 476).clone(), rt::add(rt::k(K + 477), &rt::g_checked(n::G_NO_DRUGS, "NO_DRUGS")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 478 /* sick-note */).clone(), rt::k(K + 479).clone(), rt::k(K + 480).clone(), rt::k(K + 481).clone(), V::Int(0), rt::k(K + 482).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 483 /* register-a-birth */).clone(), rt::k(K + 484).clone(), rt::k(K + 485).clone(), rt::k(K + 486).clone(), V::Int(0), rt::k(K + 487).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 488 /* child-benefit */).clone(), rt::k(K + 489).clone(), rt::k(K + 490).clone(), rt::k(K + 491).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 492 /* child-benefit-stopped */).clone(), rt::k(K + 493).clone(), rt::k(K + 494).clone(), rt::k(K + 495).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 496 /* marriage-certificate */).clone(), rt::k(K + 497).clone(), rt::k(K + 498).clone(), rt::k(K + 499).clone(), V::Int(0), rt::k(K + 500).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 501 /* blue-badge */).clone(), rt::k(K + 502).clone(), rt::k(K + 503).clone(), rt::k(K + 504).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 505 /* disabled-bus-pass */).clone(), rt::k(K + 506).clone(), rt::k(K + 507).clone(), rt::k(K + 508).clone(), V::Int(1), rt::k(K + 509).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 510 /* bus-pass */).clone(), rt::k(K + 511).clone(), rt::k(K + 512).clone(), rt::k(K + 513).clone(), V::Int(0), rt::k(K + 514).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 515 /* school-place */).clone(), rt::k(K + 516).clone(), rt::k(K + 517).clone(), rt::k(K + 518).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_ask_about_a_place), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 519 /* voluntary-excess */).clone(), rt::k(K + 520).clone(), rt::k(K + 521).clone(), rt::k(K + 522).clone(), V::Int(1), rt::k(K + 523).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 524 /* insurance-claim */).clone(), rt::k(K + 525).clone(), rt::k(K + 526).clone(), rt::k(K + 527).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_excess_is_a_price_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 528 /* a-complaint-with-no-subject */).clone(), rt::k(K + 529).clone(), rt::k(K + 530).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_complaint_with_no_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 531 /* the-excess-is-what-you-pay */).clone(), rt::k(K + 532).clone(), rt::k(K + 533).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_excess_is_what_it_means), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 534 /* escalate-complaint */).clone(), rt::k(K + 535).clone(), rt::k(K + 536).clone(), rt::k(K + 537).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 538 /* report-a-problem-to-the-council */).clone(), rt::k(K + 539).clone(), rt::k(K + 540).clone(), rt::k(K + 541).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__council_owns_the_drain), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 542 /* find-your-mp-or-councillor */).clone(), rt::k(K + 543).clone(), rt::k(K + 544).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 545 /* proof-of-address-phrased */).clone(), rt::k(K + 546).clone(), rt::k(K + 547).clone(), rt::k(K + 548).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 549 /* proof-of-address */).clone(), rt::k(K + 550).clone(), rt::k(K + 551).clone(), rt::k(K + 552).clone(), V::Int(0), rt::k(K + 553).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 554 /* write-to-the-council */).clone(), rt::k(K + 555).clone(), rt::k(K + 556).clone(), rt::k(K + 557).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 558 /* write-to-your-mp */).clone(), rt::k(K + 559).clone(), rt::k(K + 560).clone(), rt::k(K + 561).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 562 /* find-your-mp */).clone(), rt::k(K + 563).clone(), rt::k(K + 564).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 565 /* self-assessment-tax */).clone(), V::tuple(vec![rt::k(K + 566).clone(), rt::add(rt::k(K + 567), &rt::g_checked(n::G_IMPROVE, "IMPROVE")?)?]), rt::k(K + 568).clone(), rt::k(K + 569).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 570 /* what-tax-pays-for */).clone(), rt::k(K + 571).clone(), rt::k(K + 572).clone(), rt::k(K + 573).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 574 /* standing-order */).clone(), rt::k(K + 575).clone(), rt::k(K + 576).clone(), rt::k(K + 577).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 578 /* house-sale-time */).clone(), rt::k(K + 579).clone(), rt::k(K + 580).clone(), rt::k(K + 581).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 582 /* house-sale-binding */).clone(), rt::k(K + 583).clone(), rt::k(K + 584).clone(), rt::k(K + 585).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 586 /* pendant-alarm-cost */).clone(), rt::k(K + 587).clone(), rt::k(K + 588).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 589 /* pendant-alarm-worth-it */).clone(), rt::k(K + 590).clone(), rt::k(K + 591).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 592 /* card-wont-pay */).clone(), rt::k(K + 593).clone(), rt::k(K + 594).clone(), rt::k(K + 595).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 596 /* passport-fast-track */).clone(), rt::k(K + 597).clone(), rt::k(K + 598).clone(), rt::k(K + 599).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 600 /* register-self-employed */).clone(), rt::k(K + 601).clone(), rt::k(K + 602).clone(), rt::k(K + 603).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 604 /* benefit-decision-appeal */).clone(), rt::k(K + 605).clone(), rt::k(K + 606).clone(), rt::k(K + 607).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 608 /* benefit-award-wrong */).clone(), rt::k(K + 609).clone(), rt::k(K + 606).clone(), rt::k(K + 610).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 611 /* tax-return-late */).clone(), rt::k(K + 612).clone(), rt::k(K + 613).clone(), rt::k(K + 614).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i129.push(crate::knowledge::lookup::entry(&[rt::k(K + 615 /* tax-decision-appeal */).clone(), rt::k(K + 616).clone(), rt::k(K + 617).clone(), rt::k(K + 618).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i129 }));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_time_entries, rt::import_from(crate::knowledge::costs::ID, "time_entries")?);
    let mut y130 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z130 = crate::knowledge::costs::time_entries(&[V::tuple(vec![rt::k(K + 619 /* haircut */).clone()])])?;
    rt::iadd(&mut y130, &z130)?;
    rt::gset(n::G_ENTRIES, y130);
    rt::gset(n::G_TRADE_NAMES, rt::k(K + 620).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 621 /* tradesperson-complaint */).clone(), V::tuple(vec![rt::g_checked(n::G_TRADE_NAMES, "TRADE_NAMES")?, rt::k(K + 622).clone()]), rt::k(K + 623).clone(), rt::k(K + 624).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__KEEP_PAPER, rt::k(K + 625).clone());
    rt::gset(n::G__KEEP_TIME, rt::k(K + 626).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 627 /* record-keeping */).clone(), V::tuple(vec![rt::g_checked(n::G__KEEP_PAPER, "_KEEP_PAPER")?, rt::g_checked(n::G__KEEP_TIME, "_KEEP_TIME")?]), rt::k(K + 628).clone(), rt::k(K + 629).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 630 /* what-probate-is */).clone(), rt::k(K + 631).clone(), rt::k(K + 632).clone(), rt::k(K + 633).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 634 /* power-of-attorney */).clone(), rt::k(K + 635).clone(), rt::k(K + 636).clone(), rt::k(K + 637).clone(), V::Int(0), rt::k(K + 638).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 639 /* what-is-a-trust */).clone(), rt::k(K + 640).clone(), rt::k(K + 641).clone(), rt::k(K + 642).clone(), V::Int(0), rt::k(K + 643).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 644 /* council-house */).clone(), rt::k(K + 645).clone(), rt::k(K + 646).clone(), rt::k(K + 647).clone(), V::Int(0), rt::k(K + 648).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 649 /* divorce-procedure */).clone(), rt::k(K + 650).clone(), rt::k(K + 651).clone(), rt::k(K + 652).clone(), V::Int(1), rt::k(K + 653).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__CON_IS_ANOTHER_WORD, rt::pattern(rt::k(K + 654), &V::Int(2))?);
    rt::gset(n::G__con_is_the_question, rt::def(&SIG__con_is_the_question, vec![], self::_con_is_the_question));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 655 /* check-a-scam */).clone(), rt::k(K + 656).clone(), rt::k(K + 657).clone(), rt::k(K + 658).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__con_is_the_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__SOMEONE_ELSE_WAS_SCAMMED, rt::pattern(rt::k(K + 659), &V::Int(2))?);
    rt::gset(n::G__scammed_already, rt::def(&SIG__scammed_already, vec![], self::_scammed_already));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 660 /* scammed-already */).clone(), rt::k(K + 661).clone(), rt::g(n::G__scammed_already), rt::k(K + 662).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_POSTED_TO, rt::k(K + 663).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 664 /* parcel-abroad */).clone(), V::tuple(vec![rt::k(K + 665).clone(), rt::add(rt::k(K + 666), &rt::g_checked(n::G_POSTED_TO, "POSTED_TO")?)?]), rt::k(K + 667).clone(), rt::k(K + 668).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__LEGAL_WORDS, rt::k(K + 669).clone());
    rt::gset(n::G_LEGAL_DEFINITION_ASKS, rt::k(K + 670).clone());
    rt::gset(n::G__legal_word, rt::def(&SIG__legal_word, vec![V::None, V::None], self::_legal_word));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 671 /* legal-word */).clone(), V::tuple(vec![V::tuple({ let mut l131: Vec<V> = Vec::new();
    for x132 in rt::iter(&rt::g_checked(n::G__LEGAL_WORDS, "_LEGAL_WORDS")?)? {
    let u133 = rt::unpack(&x132, 2)?;
    let v_keys = u133[0].clone();
    let v__ = u133[1].clone();
    for x134 in rt::iter(&v_keys)? {
    let v_key = x134;
    l131.push(v_key.clone());
    }
    }
l131 }), rt::g_checked(n::G_LEGAL_DEFINITION_ASKS, "LEGAL_DEFINITION_ASKS")?]), rt::g(n::G__legal_word), rt::k(K + 672).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_VIEWING_FLAT, rt::k(K + 673).clone());
    rt::gset(n::G_A_VIEWING, rt::k(K + 674).clone());
    rt::gset(n::G_NOT_A_VIEWING, rt::k(K + 675).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 676 /* viewing-a-flat */).clone(), V::tuple(vec![rt::g_checked(n::G_A_VIEWING, "A_VIEWING")?, rt::k(K + 677).clone()]), rt::g_checked(n::G_VIEWING_FLAT, "VIEWING_FLAT")?, rt::g_checked(n::G_NOT_A_VIEWING, "NOT_A_VIEWING")?, V::Int(2), rt::k(K + 678).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_3() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 679 /* sorting-the-paperwork */).clone(), rt::k(K + 680).clone(), rt::k(K + 681).clone(), rt::k(K + 682).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 683 /* library-card */).clone(), rt::k(K + 684).clone(), rt::k(K + 685).clone(), rt::k(K + 686).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__LIBRARY_RENEW, rt::pattern(rt::k(K + 687), &V::Int(2))?);
    rt::gset(n::G__LIBRARY_COUNT, rt::pattern(rt::k(K + 688), &V::Int(2))?);
    rt::gset(n::G__LIBRARY_RESERVE, rt::pattern(rt::k(K + 689), &V::Int(2))?);
    rt::gset(n::G__LIBRARY_LOST, rt::pattern(rt::k(K + 690), &V::Int(2))?);
    rt::gset(n::G__LIBRARY_LATE, rt::pattern(rt::k(K + 691), &V::Int(2))?);
    rt::gset(n::G__LIBRARY_RETURN, rt::pattern(rt::k(K + 692), &V::Int(2))?);
    rt::gset(n::G__LIBRARY_HOW_LONG, rt::pattern(rt::k(K + 693), &V::Int(2))?);
    rt::gset(n::G__the_library_loan, rt::def(&SIG__the_library_loan, vec![], self::_the_library_loan));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 694 /* library-loan */).clone(), rt::k(K + 695).clone(), rt::g(n::G__the_library_loan), rt::k(K + 696).clone(), V::Int(0), rt::k(K + 697).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 698 /* benefit-sanction */).clone(), rt::k(K + 699).clone(), rt::k(K + 700).clone(), rt::k(K + 701).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 702 /* benefit-payment-not-arrived */).clone(), rt::k(K + 703).clone(), rt::k(K + 704).clone(), rt::k(K + 705).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__ASKED_ABOUT_A_PROCESS, rt::k(K + 706).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 707 /* benefit-reconsideration */).clone(), V::tuple(vec![rt::k(K + 708).clone(), rt::g_checked(n::G__ASKED_ABOUT_A_PROCESS, "_ASKED_ABOUT_A_PROCESS")?]), rt::k(K + 709).clone(), rt::k(K + 710).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 711 /* hardship-payment */).clone(), V::tuple(vec![rt::k(K + 712).clone(), rt::g_checked(n::G__ASKED_ABOUT_A_PROCESS, "_ASKED_ABOUT_A_PROCESS")?]), rt::k(K + 713).clone(), rt::k(K + 714).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
