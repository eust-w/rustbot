//! Generated from `bot/knowledge/costs.py` by tools/py2rs.py.
//!
//! What everyday jobs and things cost: a typical range, what moves it, and what to ask.
//!
//! Prices are the one thing a bot with no network must never state as fact, so this domain does the
//! next best thing a friend can do: it says what people usually pay in the UK, names the two or three
//! things that swing the figure, and ends with the question that turns the guess into a quote. Every
//! answer is a range, said as a range ("usually", "in most of the country"), and the number that
//! matters - the one on the quote - is always the firm's to give.
//!
//! The knowledge is one table, JOBS: a name, the words people use for it, and three sentences. The
//! entries are built from it, so a new job or a new thing is one line of data and no new code, and a
//! thousand ways of asking ("how much does a plumber charge", "what does a plumber cost", "is 200
//! about right for a plumber") all reach the same row.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 160;
const K: u32 = 20098;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 13895;
    pub const G_entry: u32 = 13896;
    pub const G_the_appliance_swallows_the_name: u32 = 13897;
    pub const G__COST: u32 = 13898;
    pub const G__A_VISIT_FEE: u32 = 13899;
    pub const G__VISIT_FEE_JOBS: u32 = 13900;
    pub const G__PRICE: u32 = 13901;
    pub const G__DIY: u32 = 13902;
    pub const G__HOW_TO: u32 = 13903;
    pub const G__not_a_steps_ask: u32 = 13904;
    pub const G__STEPS_ASK: u32 = 13905;
    pub const G__PRICE_ASK: u32 = 13906;
    pub const G__a_steps_ask_with_no_price: u32 = 13907;
    pub const G_APPLIANCES: u32 = 13908;
    pub const G__repair_phrases: u32 = 13909;
    pub const G_APPLIANCE_REPAIRS: u32 = 13910;
    pub const G__SMALL_THING: u32 = 13911;
    pub const G__PAINT_ROOMS: u32 = 13912;
    pub const G__BIGGER_JOB: u32 = 13913;
    pub const G__boiler_service_answer: u32 = 13914;
    pub const G_JOBS: u32 = 13915;
    pub const G_ENTRIES: u32 = 13916;
    pub const G__PRICE_SHAPE: u32 = 13917;
    pub const G__AMOUNT_SHAPE: u32 = 13918;
    pub const G__a_price_for_the_shop: u32 = 13919;
    pub const G_GROCERIES: u32 = 13920;
    pub const G__TIME: u32 = 13921;
    pub const G__A_WAIT: u32 = 13922;
    pub const G_A_AGE_OWNED: u32 = 13923;
    pub const G__A_CAREER: u32 = 13924;
    pub const G__NOT_A_CAR: u32 = 13925;
    pub const G_JOB_TIMES: u32 = 13926;
    pub const G_time_entries: u32 = 13927;
    pub const G_ANSWERS: u32 = 13928;
    pub const G_SUBSCRIPTIONS: u32 = 13929;
    pub const G__PERIODS: u32 = 13930;
    pub const G__SUM: u32 = 13931;
    pub const G__TOO_MUCH: u32 = 13932;
    pub const G__WORTH_IT: u32 = 13933;
    pub const G__ABOUT_RIGHT: u32 = 13934;
    pub const G__FIXED_FEE: u32 = 13935;
    pub const G__JUST_A_PAYMENT: u32 = 13936;
    pub const G__NOT_POUNDS: u32 = 13937;
    pub const G__SHORT_PERIOD: u32 = 13938;
    pub const G__ONE_OCCASION: u32 = 13939;
    pub const G__NOT_A_BILL: u32 = 13940;
    pub const G__COUNT: u32 = 13941;
    pub const G__USES_IT: u32 = 13942;
    pub const G__NOT_GOING: u32 = 13943;
    pub const G__visits_a_month: u32 = 13944;
    pub const G__sum_and_per_month: u32 = 13945;
    pub const G__pounds: u32 = 13946;
    pub const G__verdict: u32 = 13947;
    pub const G__sum_a_month_reply: u32 = 13948;
    pub const G__a_sum_a_month: u32 = 13949;
    pub const G__SUM_A_MONTH_KEY: u32 = 13950;
    pub const G_SUM_A_MONTH_ID: u32 = 13951;
    pub const G_SUM_A_MONTH_SAMPLE: u32 = 13952;
}


/// False when the line asks for the steps themselves ("how to unblock a drain").
pub fn _not_a_steps_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o2 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } };
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__HOW_TO), "search", &[rt::lower(&rt::str(&v_text))?], &[])?)));
}
static SIG__not_a_steps_ask: rt::Sig = rt::Sig { name: "_not_a_steps_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how, or what is needed, and never asks what it costs.
pub fn _a_steps_ask_with_no_price(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o4 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o3 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__STEPS_ASK), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__PRICE_ASK), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_steps_ask_with_no_price: rt::Sig = rt::Sig { name: "_a_steps_ask_with_no_price", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _repair_phrases(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_article = V::Undef;
    v_article = if rt::contains(rt::k(K + 3 /* aeiou */), &rt::index(&v_name, &V::Int(0))?)? { rt::k(K + 4 /* an */).clone() } else { rt::k(K + 5 /* a */).clone() };
    return Ok(rt::add(&V::tuple({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(rt::k(K + 6))? {
    let v_verb = x6;
    l5.push({ let mut s7 = String::new(); rt::push_str(&mut s7, &v_verb); s7.push_str(" "); rt::push_str(&mut s7, &v_article); s7.push_str(" "); rt::push_str(&mut s7, &v_name); V::from(s7) });
    }
l5 }), &V::tuple({ let mut i8: Vec<V> = Vec::new();
i8.push({ let mut s9 = String::new(); s9.push_str("fix the "); rt::push_str(&mut s9, &v_name); V::from(s9) });
i8.push({ let mut s10 = String::new(); s10.push_str("repair the "); rt::push_str(&mut s10, &v_name); V::from(s10) });
i8.push({ let mut s11 = String::new(); s11.push_str("fix my "); rt::push_str(&mut s11, &v_name); V::from(s11) });
i8.push({ let mut s12 = String::new(); s12.push_str("repair my "); rt::push_str(&mut s12, &v_name); V::from(s12) });
i8.push({ let mut s13 = String::new(); s13.push_str("repair on the "); rt::push_str(&mut s13, &v_name); V::from(s13) });
i8.push({ let mut s14 = String::new(); s14.push_str("fix on the "); rt::push_str(&mut s14, &v_name); V::from(s14) });
i8.push({ let mut s15 = String::new(); s15.push_str("repair on a "); rt::push_str(&mut s15, &v_name); V::from(s15) });
i8.push({ let mut s16 = String::new(); rt::push_str(&mut s16, &v_name); s16.push_str(" repair"); V::from(s16) });
i8.push({ let mut s17 = String::new(); rt::push_str(&mut s17, &v_name); s17.push_str(" repairs"); V::from(s17) });
i8.push({ let mut s18 = String::new(); rt::push_str(&mut s18, &v_name); s18.push_str(" fix"); V::from(s18) });
i8.push({ let mut s19 = String::new(); s19.push_str("get the "); rt::push_str(&mut s19, &v_name); s19.push_str(" fixed"); V::from(s19) });
i8.push({ let mut s20 = String::new(); s20.push_str("get my "); rt::push_str(&mut s20, &v_name); s20.push_str(" fixed"); V::from(s20) });
i8.push({ let mut s21 = String::new(); s21.push_str("get "); rt::push_str(&mut s21, &v_article); s21.push_str(" "); rt::push_str(&mut s21, &v_name); s21.push_str(" fixed"); V::from(s21) });
i8.push({ let mut s22 = String::new(); s22.push_str("get the "); rt::push_str(&mut s22, &v_name); s22.push_str(" repaired"); V::from(s22) });
i8.push({ let mut s23 = String::new(); s23.push_str("get my "); rt::push_str(&mut s23, &v_name); s23.push_str(" repaired"); V::from(s23) });
i8.push({ let mut s24 = String::new(); s24.push_str("have the "); rt::push_str(&mut s24, &v_name); s24.push_str(" fixed"); V::from(s24) });
i8.push({ let mut s25 = String::new(); s25.push_str("have my "); rt::push_str(&mut s25, &v_name); s25.push_str(" fixed"); V::from(s25) });
i8.push({ let mut s26 = String::new(); s26.push_str("have "); rt::push_str(&mut s26, &v_article); s26.push_str(" "); rt::push_str(&mut s26, &v_name); s26.push_str(" fixed"); V::from(s26) });
i8.push({ let mut s27 = String::new(); s27.push_str("have the "); rt::push_str(&mut s27, &v_name); s27.push_str(" repaired"); V::from(s27) });
i8.push({ let mut s28 = String::new(); s28.push_str("have my "); rt::push_str(&mut s28, &v_name); s28.push_str(" repaired"); V::from(s28) });
i8.push({ let mut s29 = String::new(); s29.push_str("have "); rt::push_str(&mut s29, &v_article); s29.push_str(" "); rt::push_str(&mut s29, &v_name); s29.push_str(" repaired"); V::from(s29) });
i8.push({ let mut s30 = String::new(); rt::push_str(&mut s30, &v_name); s30.push_str(" fixed"); V::from(s30) });
i8.push({ let mut s31 = String::new(); rt::push_str(&mut s31, &v_name); s31.push_str(" repaired"); V::from(s31) });
i8.push({ let mut s32 = String::new(); rt::push_str(&mut s32, &v_name); s32.push_str(" looked at"); V::from(s32) });
i8.push({ let mut s33 = String::new(); s33.push_str("look at the "); rt::push_str(&mut s33, &v_name); V::from(s33) });
i8.push({ let mut s34 = String::new(); s34.push_str("look at my "); rt::push_str(&mut s34, &v_name); V::from(s34) }); i8 }))?);
}
static SIG__repair_phrases: rt::Sig = rt::Sig { name: "_repair_phrases", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// The verdict for "is it worth servicing the boiler", the price otherwise.
pub fn _boiler_service_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_asks = V::Undef;
    v_asks = rt::b(B::set, &[{ let o35 = rt::get(&v_reading, rt::k(K + 8 /* asks */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 7).clone() } }], &[])?;
    if (!rt::contains(&v_asks, rt::k(K + 9 /* how_often */))? && rt::meets(&v_asks, &rt::const_set(rt::k(K + 10), false))?) {
        return Ok(rt::k(K + 11).clone());
    }
    return Ok(rt::k(K + 12).clone());
}
static SIG__boiler_service_answer: rt::Sig = rt::Sig { name: "_boiler_service_answer", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks what a grocery costs, and not how much of it to use.
pub fn _a_price_for_the_shop(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_line = rt::lower(&{ let o37 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o37) { o37 } else { { let o36 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G__AMOUNT_SHAPE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__PRICE_SHAPE), "search", &[v_line.clone()], &[])?)));
}
static SIG__a_price_for_the_shop: rt::Sig = rt::Sig { name: "_a_price_for_the_shop", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The how-long rows for the jobs named, to be appended to a domain's ENTRIES.
pub fn time_entries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_keys = a[0].clone();
    let mut v_rows = V::Undef;
    let mut v_key = V::Undef;
    let mut v_data = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_names = V::Undef;
    v_rows = V::list(vec![]);
    'l39: for x38 in rt::iter(&v_keys)? {
        v_key = x38;
        v_data = rt::index(&rt::g(n::G_JOB_TIMES), &v_key)?;
        v_bare = rt::method(&v_data, "get", &[rt::k(K + 13 /* bare */).clone(), rt::k(K + 7).clone()], &[])?;
        v_names = rt::add(&rt::index(&v_data, rt::k(K + 14 /* names */))?, &if rt::isa(&v_bare, &[B::str]) { V::tuple(vec![v_bare.clone()]) } else { rt::b(B::tuple, &[v_bare.clone()], &[])? })?;
        let _ = rt::method(&v_rows, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 15 /* time- */), &v_key)?, V::tuple(vec![v_names.clone(), rt::g(n::G__TIME)]), rt::index(&v_data, rt::k(K + 16 /* reply */))?, rt::add(&rt::add(&rt::add(&rt::add(&rt::g(n::G__A_WAIT), &rt::g(n::G__A_CAREER))?, &rt::g(n::G_A_AGE_OWNED))?, &rt::g(n::G__DIY))?, &rt::method(&v_data, "get", &[rt::k(K + 17 /* avoid */).clone(), rt::k(K + 7).clone()], &[])?)?, rt::b(B::max, &[rt::method(&v_data, "get", &[rt::k(K + 18 /* bias */).clone(), V::Int(0)], &[])?, V::Int(3)], &[])?, rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    return Ok(v_rows.clone());
}
static SIG_time_entries: rt::Sig = rt::Sig { name: "time_entries", params: &[], positional: 0, vararg: true, kwarg: false };

/// How often they say they go, as visits a month.
///
/// 0 is a line that says nothing about how often. -1 is a line that says it without a period
/// ("i go twice"), which is not a rate: twice a week and twice a year are the same words, so the
/// row that shows both figures at once keeps that line.
pub fn _visits_a_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    let mut v_count = V::Undef;
    let mut v_digits = V::Undef;
    let mut v_period = V::Undef;
    v_match = rt::method(&rt::g(n::G__USES_IT), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Int(0));
    }
    v_said = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    v_count = rt::get(&rt::g(n::G__COUNT), &v_said)?;
    if rt::is_none(&v_count) {
        v_digits = rt::b(B::re_match, &[rt::k(K + 19 /* (\\d+) */).clone(), v_said.clone()], &[])?;
        v_count = if rt::truthy(&v_digits) { rt::b(B::int, &[rt::method(&v_digits, "group", &[V::Int(1)], &[])?], &[])? } else { V::Int(0) };
    }
    if !rt::truthy(&v_count) {
        return Ok(V::Int(0));
    }
    v_period = rt::lower(&{ let o40 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o40) { o40 } else { rt::k(K + 0 /*  */).clone() } })?;
    if !rt::truthy(&v_period) {
        return Ok(V::Int(-1));
    }
    if rt::contains(rt::k(K + 20), &v_period)? {
        return Ok(v_count.clone());
    }
    if rt::contains(rt::k(K + 21), &v_period)? {
        return Ok(rt::mul(&v_count, &V::Int(30))?);
    }
    if rt::contains(rt::k(K + 22), &v_period)? {
        return Ok(rt::mul(&v_count, &V::Int(2))?);
    }
    return Ok(rt::div(&rt::mul(&v_count, &V::Float(52.0))?, &V::Float(12.0))?);
}
static SIG__visits_a_month: rt::Sig = rt::Sig { name: "_visits_a_month", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The first sum in the line and what it comes to per month, or (0, 0).
pub fn _sum_and_per_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_a_year = V::Undef;
    'l42: for x41 in rt::iter(&rt::method(&rt::g(n::G__SUM), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x41;
        v_amount = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 23 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?;
        if rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) {
            let mut y43 = v_amount.clone();
            let z43 = V::Int(1000);
            y43 = rt::mul(&y43, &z43)?;
            v_amount = y43;
        }
        if rt::lt(&v_amount, &V::Int(1))? {
            continue 'l42;
        }
        'l45: for x44 in rt::iter(&rt::g(n::G__PERIODS))? {
            let w46 = x44;
            let u46 = rt::unpack(&w46, 2)?;
            v_pattern = u46[0].clone();
            v_a_year = u46[1].clone();
            if rt::truthy(&rt::method(&v_pattern, "search", &[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(22))?, &V::None)?], &[])?) {
                return Ok(V::tuple(vec![v_amount.clone(), rt::div(&rt::mul(&v_amount, &v_a_year)?, &V::Float(12.0))?]));
            }
        }
    }
    return Ok(rt::k(K + 24).clone());
}
static SIG__sum_and_per_month: rt::Sig = rt::Sig { name: "_sum_and_per_month", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _pounds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_figure = a[0].clone();
    return Ok(rt::rem(rt::k(K + 25 /* £%s */), &rt::b(B::format, &[rt::b(B::int, &[rt::b(B::round, &[v_figure.clone()], &[])?], &[])?, rt::k(K + 23 /* , */).clone()], &[])?)?);
}
static SIG__pounds: rt::Sig = rt::Sig { name: "_pounds", params: &["figure"], positional: 1, vararg: false, kwarg: false };

/// Yes or no in the words the line asked with: too much, worth it, or about right.
pub fn _verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_monthly = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_high = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_thing = a[4].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__WORTH_IT), "search", &[v_text.clone()], &[])?) {
        if rt::lt(&v_monthly, &rt::div(&rt::add(&v_low, &v_high)?, &V::Float(2.0))?)? {
            return Ok(rt::rem(rt::k(K + 26 /* Yes, that is good value for %s */), &v_thing)?);
        }
        if rt::le(&v_monthly, &v_high)? {
            return Ok(rt::rem(rt::k(K + 27 /* Yes, that is about the going rate for %s */), &v_thing)?);
        }
        return Ok(rt::rem(rt::k(K + 28 /* No, that is dear for %s */), &v_thing)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ABOUT_RIGHT), "search", &[v_text.clone()], &[])?) {
        if rt::le(&v_monthly, &v_high)? {
            return Ok(rt::rem(rt::k(K + 29 /* Yes, that is about right for %s */), &v_thing)?);
        }
        return Ok(rt::rem(rt::k(K + 30 /* No, it is above the usual range for %s */), &v_thing)?);
    }
    if rt::lt(&v_monthly, &v_low)? {
        return Ok(rt::rem(rt::k(K + 31 /* No, that is below the usual range for %s */), &v_thing)?);
    }
    if rt::le(&v_monthly, &v_high)? {
        return Ok(rt::rem(rt::k(K + 32 /* No, that is normal for %s */), &v_thing)?);
    }
    if rt::le(&v_monthly, &rt::mul(&v_high, &V::Float(1.6))?)? {
        return Ok(rt::rem(rt::k(K + 33 /* No, though it is at the top of the range for %s */), &v_thing)?);
    }
    return Ok(rt::rem(rt::k(K + 34 /* Yes, that is well above the range for %s */), &v_thing)?);
}
static SIG__verdict: rt::Sig = rt::Sig { name: "_verdict", params: &["monthly", "low", "high", "text", "thing"], positional: 5, vararg: false, kwarg: false };

pub fn _sum_a_month_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_text = V::Undef;
    let mut v_uses = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_monthly = V::Undef;
    let mut v_where = V::Undef;
    let mut v_named = V::Undef;
    let mut v_data = V::Undef;
    let mut v_matched = V::Undef;
    let mut v_thing_named = V::Undef;
    let mut v__ = V::Undef;
    let mut v___ = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_visit_low = V::Undef;
    let mut v_visit_high = V::Undef;
    let mut v_per_visit = V::Undef;
    let mut v_verdict = V::Undef;
    let mut v_count = V::Undef;
    v_read = { let o48 = v_understood.clone(); if rt::truthy(&o48) { o48 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::str(&{ let o50 = rt::get(&v_read, rt::k(K + 2 /* clean */))?; if rt::truthy(&o50) { o50 } else { { let o49 = rt::get(&v_read, rt::k(K + 1 /* text */))?; if rt::truthy(&o49) { o49 } else { rt::k(K + 0 /*  */).clone() } } } });
    if !(rt::truthy(&rt::method(&rt::g(n::G__TOO_MUCH), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__WORTH_IT), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ABOUT_RIGHT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__FIXED_FEE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__NOT_A_BILL), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__NOT_POUNDS), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_uses = self::_visits_a_month(&[v_text.clone()])?;
    let w51 = self::_sum_and_per_month(&[v_text.clone()])?;
    let u51 = rt::unpack(&w51, 2)?;
    v_amount = u51[0].clone();
    v_monthly = u51[1].clone();
    if !rt::truthy(&v_monthly) {
        return Ok(V::None);
    }
    v_where = { let o52 = rt::lower(&rt::join(rt::k(K + 35 /*   */), { let mut l53: Vec<V> = Vec::new();
    for x54 in rt::iter(&{ let o55 = rt::get(&v_read, rt::k(K + 36 /* words */))?; if rt::truthy(&o55) { o55 } else { rt::k(K + 7).clone() } })? {
    let v_word = x54;
    l53.push(rt::str(&v_word));
    }
l53 })?)?; if rt::truthy(&o52) { o52 } else { rt::lower(&v_text)? } };
    v_named = V::list(vec![]);
    'l57: for x56 in rt::iter(&rt::method(&rt::g(n::G_SUBSCRIPTIONS), "values", &[], &[])?)? {
        v_data = x56;
        v_matched = V::list({ let mut l58: Vec<V> = Vec::new();
        for x59 in rt::iter(&rt::index(&v_data, rt::k(K + 14 /* names */))?)? {
        let v_name = x59;
        if !rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 37 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, v_where.clone()], &[])?) { continue; }
        l58.push(v_name.clone());
        }
l58 });
        v_thing_named = V::list({ let mut l60: Vec<V> = Vec::new();
        for x61 in rt::iter(&v_matched)? {
        let v_name = x61;
        if !!rt::contains(&rt::g(n::G__JUST_A_PAYMENT), &v_name)? { continue; }
        l60.push(v_name.clone());
        }
l60 });
        if rt::truthy(&v_thing_named) {
            let _ = rt::method(&v_named, "append", &[V::tuple(vec![V::Int(1), rt::b(B::max, &[rt::generator({ let mut l62: Vec<V> = Vec::new();
            for x63 in rt::iter(&v_thing_named)? {
            let v_name = x63;
            l62.push(V::int(rt::len(&v_name)?));
            }
l62 })], &[])?, v_data.clone()])], &[])?;
        } else {
            if rt::truthy(&v_matched) {
                let _ = rt::method(&v_named, "append", &[V::tuple(vec![V::Int(0), rt::b(B::max, &[rt::generator({ let mut l64: Vec<V> = Vec::new();
                for x65 in rt::iter(&v_matched)? {
                let v_name = x65;
                l64.push(V::int(rt::len(&v_name)?));
                }
l64 })], &[])?, v_data.clone()])], &[])?;
            }
        }
    }
    'l67: for x66 in rt::iter(&rt::b(B::sorted, &[v_named.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["row"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    Ok(V::tuple(vec![rt::neg(&rt::index(&v_row, &V::Int(0))?)?, rt::neg(&rt::index(&v_row, &V::Int(1))?)?]))
}) })])?)? {
        let w68 = x66;
        let u68 = rt::unpack(&w68, 3)?;
        v__ = u68[0].clone();
        v___ = u68[1].clone();
        v_data = u68[2].clone();
        let w69 = rt::index(&v_data, rt::k(K + 38 /* span */))?;
        let u69 = rt::unpack(&w69, 2)?;
        v_low = u69[0].clone();
        v_high = u69[1].clone();
        if (rt::truthy(&rt::method(&rt::g(n::G__NOT_GOING), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::get(&v_data, rt::k(K + 39 /* visit */))?)) {
            let w70 = rt::index(&v_data, rt::k(K + 39 /* visit */))?;
            let u70 = rt::unpack(&w70, 2)?;
            v_visit_low = u70[0].clone();
            v_visit_high = u70[1].clone();
            return Ok(rt::rem(rt::k(K + 40), &V::tuple(vec![self::_pounds(&[v_monthly.clone()])?, self::_pounds(&[rt::mul(&v_monthly, &V::Int(12))?])?, self::_pounds(&[v_visit_low.clone()])?, self::_pounds(&[v_visit_high.clone()])?]))?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G__NOT_GOING), "search", &[v_text.clone()], &[])?) {
            return Ok(V::None);
        }
        if (rt::ge(&v_uses, &V::Int(1))? && rt::truthy(&rt::get(&v_data, rt::k(K + 39 /* visit */))?)) {
            v_per_visit = rt::div(&v_monthly, &v_uses)?;
            let w71 = rt::index(&v_data, rt::k(K + 39 /* visit */))?;
            let u71 = rt::unpack(&w71, 2)?;
            v_visit_low = u71[0].clone();
            v_visit_high = u71[1].clone();
            if rt::le(&v_per_visit, &v_visit_high)? {
                v_verdict = rt::k(K + 41 /* No, that works out at a fair price a visit */).clone();
            } else {
                if rt::le(&v_per_visit, &rt::mul(&v_visit_high, &V::Float(1.6))?)? {
                    v_verdict = rt::k(K + 42 /* No, though it is dear per visit at the rate you go */).clone();
                } else {
                    v_verdict = rt::k(K + 43 /* Yes, that is too much for how often you go */).clone();
                }
            }
            v_count = rt::b(B::int, &[rt::b(B::round, &[v_uses.clone()], &[])?], &[])?;
            return Ok(rt::rem(rt::k(K + 44), &V::tuple(vec![v_verdict.clone(), v_count.clone(), if rt::eq(&v_count, &V::Int(1)) { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 45 /* s */).clone() }, self::_pounds(&[v_monthly.clone()])?, self::_pounds(&[v_per_visit.clone()])?, self::_pounds(&[v_visit_low.clone()])?, self::_pounds(&[v_visit_high.clone()])?, rt::index(&v_data, rt::k(K + 46 /* advice */))?]))?);
        }
        if !rt::eq(&v_uses, &V::Int(0)) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::get(&v_data, rt::k(K + 39 /* visit */))?) && rt::truthy(&rt::method(&rt::g(n::G__SHORT_PERIOD), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__ONE_OCCASION), "search", &[v_text.clone()], &[])?)) {
            return Ok(V::None);
        }
        return Ok(rt::rem(rt::k(K + 47), &V::tuple(vec![self::_verdict(&[v_monthly.clone(), v_low.clone(), v_high.clone(), v_text.clone(), rt::index(&v_data, rt::k(K + 48 /* thing */))?])?, self::_pounds(&[v_monthly.clone()])?, self::_pounds(&[rt::mul(&v_monthly, &V::Int(12))?])?, rt::index(&v_data, rt::k(K + 48 /* thing */))?, self::_pounds(&[v_low.clone()])?, self::_pounds(&[v_high.clone()])?, rt::method(&rt::index(&v_data, rt::k(K + 49 /* uses */))?, "format", &[], &[("quarter", self::_pounds(&[rt::div(&v_monthly, &V::Int(4))?])?), ("eighth", self::_pounds(&[rt::div(&v_monthly, &V::Int(8))?])?), ("day", self::_pounds(&[rt::div(&v_monthly, &V::Int(22))?])?), ("week", self::_pounds(&[rt::div(&rt::mul(&v_monthly, &V::Int(12))?, &V::Int(52))?])?)])?, rt::index(&v_data, rt::k(K + 46 /* advice */))?]))?);
    }
    return Ok(V::None);
}
static SIG__sum_a_month_reply: rt::Sig = rt::Sig { name: "_sum_a_month_reply", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A sum per period with an opinion of it: the verdict first, then what makes it one.
///
/// The reply is built from the line, so read with no line at all - which is how the check that
/// holds every row here to a range and a question to ask reads it - the row says what it says
/// about its own sample line, and the check has an answer to read instead of a function.
pub fn _a_sum_a_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok({ let o73 = self::_sum_a_month_reply(&[v_understood.clone()])?; if rt::truthy(&o73) { o73 } else { self::_sum_a_month_reply(&[{ let mut d72 = rt::Dict::default();
rt::dict_put(&mut d72, rt::k(K + 2 /* clean */).clone(), rt::g(n::G_SUM_A_MONTH_SAMPLE))?;
V::dict(d72) }])? } });
}
static SIG__a_sum_a_month: rt::Sig = rt::Sig { name: "_a_sum_a_month", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_the_appliance_swallows_the_name, rt::import_from(crate::knowledge::lookup::ID, "the_appliance_swallows_the_name")?);
    rt::gset(n::G__COST, rt::k(K + 50).clone());
    rt::gset(n::G__A_VISIT_FEE, rt::k(K + 51).clone());
    rt::gset(n::G__VISIT_FEE_JOBS, rt::b(B::frozenset, &[rt::k(K + 52).clone()], &[])?);
    rt::gset(n::G__PRICE, rt::k(K + 53).clone());
    rt::gset(n::G__DIY, rt::k(K + 54).clone());
    rt::gset(n::G__HOW_TO, rt::pattern(rt::k(K + 55 /* \\bhow\\s+to\\b|\\bhow\\s+2\\b */), &V::Int(0))?);
    rt::gset(n::G__not_a_steps_ask, rt::def(&SIG__not_a_steps_ask, vec![], self::_not_a_steps_ask));
    rt::gset(n::G__STEPS_ASK, rt::pattern(rt::k(K + 56), &V::Int(0))?);
    rt::gset(n::G__PRICE_ASK, rt::pattern(rt::k(K + 57), &V::Int(0))?);
    rt::gset(n::G__a_steps_ask_with_no_price, rt::def(&SIG__a_steps_ask_with_no_price, vec![], self::_a_steps_ask_with_no_price));
    rt::gset(n::G_APPLIANCES, rt::k(K + 58).clone());
    rt::gset(n::G__repair_phrases, rt::def(&SIG__repair_phrases, vec![], self::_repair_phrases));
    rt::gset(n::G_APPLIANCE_REPAIRS, V::tuple({ let mut l74: Vec<V> = Vec::new();
    for x75 in rt::iter(&rt::g_checked(n::G_APPLIANCES, "APPLIANCES")?)? {
    let v_name = x75;
    for x76 in rt::iter(&self::_repair_phrases(&[v_name.clone()])?)? {
    let v_phrase = x76;
    l74.push(v_phrase.clone());
    }
    }
l74 }));
    rt::gset(n::G__SMALL_THING, rt::k(K + 59).clone());
    rt::gset(n::G__PAINT_ROOMS, rt::k(K + 60).clone());
    rt::gset(n::G__BIGGER_JOB, rt::k(K + 61).clone());
    rt::gset(n::G__boiler_service_answer, rt::def(&SIG__boiler_service_answer, vec![], self::_boiler_service_answer));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_JOBS, { let mut d77 = rt::Dict::default();
rt::dict_put(&mut d77, rt::k(K + 62 /* plumber */).clone(), rt::k(K + 63).clone())?;
rt::dict_put(&mut d77, rt::k(K + 64 /* electrician */).clone(), rt::k(K + 65).clone())?;
rt::dict_put(&mut d77, rt::k(K + 66 /* boiler */).clone(), rt::k(K + 67).clone())?;
rt::dict_put(&mut d77, rt::k(K + 68 /* heat-pump */).clone(), rt::k(K + 69).clone())?;
rt::dict_put(&mut d77, rt::k(K + 70 /* heat-pump-running */).clone(), rt::k(K + 71).clone())?;
rt::dict_put(&mut d77, rt::k(K + 72 /* wood-burner */).clone(), rt::k(K + 73).clone())?;
rt::dict_put(&mut d77, rt::k(K + 74 /* boiler-service */).clone(), { let mut d78 = rt::Dict::default();
rt::dict_put(&mut d78, rt::k(K + 14 /* names */).clone(), rt::k(K + 75).clone())?;
rt::dict_put(&mut d78, rt::k(K + 48 /* thing */).clone(), rt::k(K + 76 /* a boiler service */).clone())?;
rt::dict_put(&mut d78, rt::k(K + 18 /* bias */).clone(), V::Int(2))?;
rt::dict_put(&mut d78, rt::k(K + 16 /* reply */).clone(), rt::g(n::G__boiler_service_answer))?;
V::dict(d78) })?;
rt::dict_put(&mut d77, rt::k(K + 77 /* skip */).clone(), rt::k(K + 78).clone())?;
rt::dict_put(&mut d77, rt::k(K + 79 /* removals */).clone(), rt::k(K + 80).clone())?;
rt::dict_put(&mut d77, rt::k(K + 81 /* van-hire */).clone(), rt::k(K + 82).clone())?;
rt::dict_put(&mut d77, rt::k(K + 83 /* cleaner */).clone(), rt::k(K + 84).clone())?;
rt::dict_put(&mut d77, rt::k(K + 85 /* decorator */).clone(), { let mut d79 = rt::Dict::default();
rt::dict_put(&mut d79, rt::k(K + 14 /* names */).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 86), &V::tuple({ let mut l80: Vec<V> = Vec::new();
    for x81 in rt::iter(&rt::g_checked(n::G__PAINT_ROOMS, "_PAINT_ROOMS")?)? {
    let v_room = x81;
    l80.push(rt::add(rt::k(K + 87 /* paint a  */), &v_room)?);
    }
l80 }))?, &V::tuple({ let mut l82: Vec<V> = Vec::new();
    for x83 in rt::iter(&rt::g_checked(n::G__PAINT_ROOMS, "_PAINT_ROOMS")?)? {
    let v_room = x83;
    l82.push(rt::add(rt::k(K + 88 /* paint the  */), &v_room)?);
    }
l82 }))?, &V::tuple({ let mut l84: Vec<V> = Vec::new();
    for x85 in rt::iter(&rt::g_checked(n::G__PAINT_ROOMS, "_PAINT_ROOMS")?)? {
    let v_room = x85;
    l84.push(rt::add(rt::k(K + 89 /* decorate a  */), &v_room)?);
    }
l84 }))?, &V::tuple({ let mut l86: Vec<V> = Vec::new();
    for x87 in rt::iter(&rt::g_checked(n::G__PAINT_ROOMS, "_PAINT_ROOMS")?)? {
    let v_room = x87;
    l86.push(rt::add(rt::k(K + 90 /* decorate the  */), &v_room)?);
    }
l86 }))?, &V::tuple({ let mut l88: Vec<V> = Vec::new();
    for x89 in rt::iter(&rt::g_checked(n::G__PAINT_ROOMS, "_PAINT_ROOMS")?)? {
    let v_room = x89;
    l88.push(rt::add(rt::k(K + 91 /* wallpaper a  */), &v_room)?);
    }
l88 }))?, &V::tuple({ let mut l90: Vec<V> = Vec::new();
    for x91 in rt::iter(&rt::g_checked(n::G__PAINT_ROOMS, "_PAINT_ROOMS")?)? {
    let v_room = x91;
    l90.push(rt::add(&rt::add(rt::k(K + 92 /* get a  */), &v_room)?, rt::k(K + 93 /*  painted */))?);
    }
l90 }))?, &V::tuple({ let mut l92: Vec<V> = Vec::new();
    for x93 in rt::iter(&rt::g_checked(n::G__PAINT_ROOMS, "_PAINT_ROOMS")?)? {
    let v_room = x93;
    l92.push(rt::add(&rt::add(rt::k(K + 94 /* get the  */), &v_room)?, rt::k(K + 93 /*  painted */))?);
    }
l92 }))?, &V::tuple({ let mut l94: Vec<V> = Vec::new();
    for x95 in rt::iter(&rt::g_checked(n::G__PAINT_ROOMS, "_PAINT_ROOMS")?)? {
    let v_room = x95;
    l94.push(rt::add(&rt::add(rt::k(K + 92 /* get a  */), &v_room)?, rt::k(K + 95 /*  decorated */))?);
    }
l94 }))?)?;
rt::dict_put(&mut d79, rt::k(K + 17 /* avoid */).clone(), rt::k(K + 96).clone())?;
rt::dict_put(&mut d79, rt::k(K + 48 /* thing */).clone(), rt::k(K + 97 /* a decorator */).clone())?;
rt::dict_put(&mut d79, rt::k(K + 16 /* reply */).clone(), rt::k(K + 98).clone())?;
V::dict(d79) })?;
rt::dict_put(&mut d77, rt::k(K + 99 /* handyman */).clone(), rt::k(K + 100).clone())?;
rt::dict_put(&mut d77, rt::k(K + 101 /* carpenter */).clone(), rt::k(K + 102).clone())?;
rt::dict_put(&mut d77, rt::k(K + 103 /* plasterer */).clone(), rt::k(K + 104).clone())?;
rt::dict_put(&mut d77, rt::k(K + 105 /* tiler */).clone(), rt::k(K + 106).clone())?;
rt::dict_put(&mut d77, rt::k(K + 107 /* gas-engineer */).clone(), rt::k(K + 108).clone())?;
rt::dict_put(&mut d77, rt::k(K + 109 /* glazier */).clone(), rt::k(K + 110).clone())?;
rt::dict_put(&mut d77, rt::k(K + 111 /* window-cleaner */).clone(), rt::k(K + 112).clone())?;
rt::dict_put(&mut d77, rt::k(K + 113 /* chimney-sweep */).clone(), rt::k(K + 114).clone())?;
rt::dict_put(&mut d77, rt::k(K + 115 /* surveyor */).clone(), rt::k(K + 116).clone())?;
rt::dict_put(&mut d77, rt::k(K + 117 /* pest-control */).clone(), rt::k(K + 118).clone())?;
rt::dict_put(&mut d77, rt::k(K + 119 /* architect */).clone(), rt::k(K + 120).clone())?;
rt::dict_put(&mut d77, rt::k(K + 121 /* gardener */).clone(), rt::k(K + 122).clone())?;
rt::dict_put(&mut d77, rt::k(K + 123 /* washing-machine-repair */).clone(), { let mut d96 = rt::Dict::default();
rt::dict_put(&mut d96, rt::k(K + 14 /* names */).clone(), rt::add(rt::k(K + 124), &rt::g_checked(n::G_APPLIANCE_REPAIRS, "APPLIANCE_REPAIRS")?)?)?;
rt::dict_put(&mut d96, rt::k(K + 48 /* thing */).clone(), rt::k(K + 125 /* repairing an appliance */).clone())?;
rt::dict_put(&mut d96, rt::k(K + 126 /* ask */).clone(), rt::g_checked(n::G__PRICE, "_PRICE")?)?;
rt::dict_put(&mut d96, rt::k(K + 16 /* reply */).clone(), rt::k(K + 127).clone())?;
V::dict(d96) })?;
rt::dict_put(&mut d77, rt::k(K + 128 /* drains */).clone(), rt::k(K + 129).clone())?;
rt::dict_put(&mut d77, rt::k(K + 130 /* locksmith */).clone(), rt::k(K + 131).clone())?;
rt::dict_put(&mut d77, rt::k(K + 132 /* storage */).clone(), rt::k(K + 133).clone())?;
rt::dict_put(&mut d77, rt::k(K + 134 /* sofa */).clone(), rt::k(K + 135).clone())?;
rt::dict_put(&mut d77, rt::k(K + 136 /* mattress */).clone(), rt::k(K + 137).clone())?;
rt::dict_put(&mut d77, rt::k(K + 138 /* driving-lessons */).clone(), rt::k(K + 139).clone())?;
rt::dict_put(&mut d77, rt::k(K + 140 /* vet */).clone(), rt::k(K + 141).clone())?;
rt::dict_put(&mut d77, rt::k(K + 142 /* dentist */).clone(), rt::k(K + 143).clone())?;
rt::dict_put(&mut d77, rt::k(K + 144 /* glasses */).clone(), rt::k(K + 145).clone())?;
rt::dict_put(&mut d77, rt::k(K + 146 /* eye-test */).clone(), rt::k(K + 147).clone())?;
rt::dict_put(&mut d77, rt::k(K + 148 /* contact-lenses */).clone(), rt::k(K + 149).clone())?;
rt::dict_put(&mut d77, rt::k(K + 150 /* oven-clean */).clone(), rt::k(K + 151).clone())?;
rt::dict_put(&mut d77, rt::k(K + 152 /* carpet-clean */).clone(), rt::k(K + 153).clone())?;
rt::dict_put(&mut d77, rt::k(K + 154 /* kitchen */).clone(), { let mut d97 = rt::Dict::default();
rt::dict_put(&mut d97, rt::k(K + 14 /* names */).clone(), rt::k(K + 155).clone())?;
rt::dict_put(&mut d97, rt::k(K + 48 /* thing */).clone(), rt::k(K + 156 /* a new kitchen */).clone())?;
rt::dict_put(&mut d97, rt::k(K + 17 /* avoid */).clone(), rt::add(&rt::g_checked(n::G__SMALL_THING, "_SMALL_THING")?, &rt::g_checked(n::G__BIGGER_JOB, "_BIGGER_JOB")?)?)?;
rt::dict_put(&mut d97, rt::k(K + 16 /* reply */).clone(), rt::k(K + 157).clone())?;
V::dict(d97) })?;
rt::dict_put(&mut d77, rt::k(K + 158 /* worktop */).clone(), rt::k(K + 159).clone())?;
rt::dict_put(&mut d77, rt::k(K + 160 /* smoke-alarm */).clone(), rt::k(K + 161).clone())?;
rt::dict_put(&mut d77, rt::k(K + 162 /* bathroom */).clone(), { let mut d98 = rt::Dict::default();
rt::dict_put(&mut d98, rt::k(K + 14 /* names */).clone(), rt::k(K + 163).clone())?;
rt::dict_put(&mut d98, rt::k(K + 48 /* thing */).clone(), rt::k(K + 164 /* a new bathroom */).clone())?;
rt::dict_put(&mut d98, rt::k(K + 17 /* avoid */).clone(), rt::add(&rt::g_checked(n::G__SMALL_THING, "_SMALL_THING")?, &rt::g_checked(n::G__BIGGER_JOB, "_BIGGER_JOB")?)?)?;
rt::dict_put(&mut d98, rt::k(K + 16 /* reply */).clone(), rt::k(K + 165).clone())?;
V::dict(d98) })?;
rt::dict_put(&mut d77, rt::k(K + 166 /* gutter-clean */).clone(), rt::k(K + 167).clone())?;
rt::dict_put(&mut d77, rt::k(K + 168 /* haircut */).clone(), rt::k(K + 169).clone())?;
rt::dict_put(&mut d77, rt::k(K + 170 /* dog-groomer */).clone(), rt::k(K + 171).clone())?;
rt::dict_put(&mut d77, rt::k(K + 172 /* neutering */).clone(), rt::k(K + 173).clone())?;
rt::dict_put(&mut d77, rt::k(K + 174 /* dog-walker */).clone(), rt::k(K + 175).clone())?;
rt::dict_put(&mut d77, rt::k(K + 176 /* builder */).clone(), rt::k(K + 177).clone())?;
rt::dict_put(&mut d77, rt::k(K + 178 /* fence */).clone(), rt::k(K + 179).clone())?;
rt::dict_put(&mut d77, rt::k(K + 180 /* patio */).clone(), rt::k(K + 181).clone())?;
rt::dict_put(&mut d77, rt::k(K + 182 /* conservatory */).clone(), rt::k(K + 183).clone())?;
rt::dict_put(&mut d77, rt::k(K + 184 /* loft-conversion */).clone(), rt::k(K + 185).clone())?;
rt::dict_put(&mut d77, rt::k(K + 186 /* roof */).clone(), rt::k(K + 187).clone())?;
rt::dict_put(&mut d77, rt::k(K + 188 /* shed */).clone(), rt::k(K + 189).clone())?;
rt::dict_put(&mut d77, rt::k(K + 190 /* passport */).clone(), rt::k(K + 191).clone())?;
rt::dict_put(&mut d77, rt::k(K + 192 /* driving-licence */).clone(), rt::k(K + 193).clone())?;
rt::dict_put(&mut d77, rt::k(K + 194 /* prescription */).clone(), rt::k(K + 195).clone())?;
rt::dict_put(&mut d77, rt::k(K + 196 /* speeding-fine */).clone(), rt::k(K + 197).clone())?;
rt::dict_put(&mut d77, rt::k(K + 198 /* tool-hire */).clone(), rt::k(K + 199).clone())?;
rt::dict_put(&mut d77, rt::k(K + 200 /* photographer */).clone(), rt::k(K + 201).clone())?;
V::dict(d77) });
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut l99: Vec<V> = Vec::new();
    for x100 in rt::iter(&rt::method(&rt::g_checked(n::G_JOBS, "JOBS")?, "items", &[], &[])?)? {
    let u101 = rt::unpack(&x100, 2)?;
    let v_key = u101[0].clone();
    let v_data = u101[1].clone();
    l99.push(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 202 /* cost- */), &v_key)?, rt::add(&V::tuple(vec![rt::index(&v_data, rt::k(K + 14 /* names */))?, rt::add(&rt::g_checked(n::G__COST, "_COST")?, &if rt::contains(&rt::g_checked(n::G__VISIT_FEE_JOBS, "_VISIT_FEE_JOBS")?, &v_key)? { rt::g_checked(n::G__A_VISIT_FEE, "_A_VISIT_FEE")? } else { rt::k(K + 7).clone() })?]), &if rt::truthy(&rt::get(&v_data, rt::k(K + 203 /* shapes */))?) { V::tuple(vec![rt::index(&v_data, rt::k(K + 203 /* shapes */))?]) } else { rt::k(K + 7).clone() })?, rt::index(&v_data, rt::k(K + 16 /* reply */))?, rt::add(&rt::add(&if rt::truthy(&rt::method(&v_data, "get", &[rt::k(K + 204 /* diy */).clone(), V::Bool(true)], &[])?) { rt::g_checked(n::G__DIY, "_DIY")? } else { rt::k(K + 7).clone() }, rt::k(K + 205))?, &rt::method(&v_data, "get", &[rt::k(K + 17 /* avoid */).clone(), rt::k(K + 7).clone()], &[])?)?, rt::method(&v_data, "get", &[rt::k(K + 18 /* bias */).clone(), V::Int(1)], &[])?, rt::method(&v_data, "get", &[rt::k(K + 126 /* ask */).clone(), rt::k(K + 7).clone()], &[])?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood", "names", "fence"], positional: 3, vararg: false, kwarg: false }; let defaults = vec![V::Undef, rt::index(&v_data, rt::k(K + 14 /* names */))?, rt::method(&v_data, "get", &[rt::k(K + 206 /* fence_how_to */).clone(), V::Bool(false)], &[])?]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_fence = a[2].clone();
    Ok({ let o103 = self::_not_a_steps_ask(&[v_understood.clone()])?; if !rt::truthy(&o103) { o103 } else { { let o102 = V::Bool(!(rt::truthy(&v_fence) && rt::truthy(&self::_a_steps_ask_with_no_price(&[v_understood.clone()])?))); if !rt::truthy(&o102) { o102 } else { V::Bool(!rt::truthy(&crate::knowledge::lookup::the_appliance_swallows_the_name(&[v_understood.clone(), v_names.clone()])?)) } } } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l99 }));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 207 /* cost-plumber-sink */).clone(), V::tuple(vec![rt::k(K + 208).clone(), rt::add(&rt::g_checked(n::G__COST, "_COST")?, rt::k(K + 209))?]), rt::index(&rt::index(&rt::g_checked(n::G_JOBS, "JOBS")?, rt::k(K + 62 /* plumber */))?, rt::k(K + 16 /* reply */))?, rt::add(&rt::g_checked(n::G__DIY, "_DIY")?, rt::k(K + 210))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__PRICE_SHAPE, rt::pattern(rt::k(K + 211), &V::Int(2))?);
    rt::gset(n::G__AMOUNT_SHAPE, rt::pattern(rt::k(K + 212), &V::Int(2))?);
    rt::gset(n::G__a_price_for_the_shop, rt::def(&SIG__a_price_for_the_shop, vec![], self::_a_price_for_the_shop));
    rt::gset(n::G_GROCERIES, rt::k(K + 213).clone());
    let mut y104 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z104 = V::list({ let mut l105: Vec<V> = Vec::new();
    for x106 in rt::iter(&rt::method(&rt::g_checked(n::G_GROCERIES, "GROCERIES")?, "items", &[], &[])?)? {
    let u107 = rt::unpack(&x106, 2)?;
    let v_key = u107[0].clone();
    let v_data = u107[1].clone();
    l105.push(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 214 /* shop- */), &v_key)?, V::tuple(vec![rt::index(&v_data, rt::k(K + 14 /* names */))?, rt::g_checked(n::G__PRICE, "_PRICE")?]), rt::index(&v_data, rt::k(K + 16 /* reply */))?, rt::k(K + 215).clone(), V::Int(2), rt::k(K + 216).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_price_for_the_shop), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l105 });
    rt::iadd(&mut y104, &z104)?;
    rt::gset(n::G_ENTRIES, y104);
    rt::gset(n::G__TIME, rt::k(K + 217).clone());
    rt::gset(n::G__A_WAIT, rt::k(K + 218).clone());
    rt::gset(n::G_A_AGE_OWNED, rt::k(K + 219).clone());
    rt::gset(n::G__A_CAREER, rt::k(K + 220).clone());
    rt::gset(n::G__NOT_A_CAR, rt::k(K + 221).clone());
    rt::gset(n::G_JOB_TIMES, { let mut d108 = rt::Dict::default();
rt::dict_put(&mut d108, rt::k(K + 142 /* dentist */).clone(), rt::k(K + 222).clone())?;
rt::dict_put(&mut d108, rt::k(K + 146 /* eye-test */).clone(), rt::k(K + 223).clone())?;
rt::dict_put(&mut d108, rt::k(K + 224 /* gp-appointment */).clone(), rt::k(K + 225).clone())?;
rt::dict_put(&mut d108, rt::k(K + 226 /* physio */).clone(), rt::k(K + 227).clone())?;
rt::dict_put(&mut d108, rt::k(K + 168 /* haircut */).clone(), rt::k(K + 228).clone())?;
rt::dict_put(&mut d108, rt::k(K + 229 /* house-survey */).clone(), rt::k(K + 230).clone())?;
rt::dict_put(&mut d108, rt::k(K + 140 /* vet */).clone(), rt::k(K + 231).clone())?;
rt::dict_put(&mut d108, rt::k(K + 232 /* tyres */).clone(), { let mut d109 = rt::Dict::default();
rt::dict_put(&mut d109, rt::k(K + 14 /* names */).clone(), rt::k(K + 233).clone())?;
rt::dict_put(&mut d109, rt::k(K + 13 /* bare */).clone(), rt::k(K + 234).clone())?;
rt::dict_put(&mut d109, rt::k(K + 16 /* reply */).clone(), rt::k(K + 235).clone())?;
rt::dict_put(&mut d109, rt::k(K + 17 /* avoid */).clone(), rt::add(rt::k(K + 236), &rt::g_checked(n::G__NOT_A_CAR, "_NOT_A_CAR")?)?)?;
V::dict(d109) })?;
rt::dict_put(&mut d108, rt::k(K + 237 /* car-service */).clone(), { let mut d110 = rt::Dict::default();
rt::dict_put(&mut d110, rt::k(K + 14 /* names */).clone(), rt::k(K + 238).clone())?;
rt::dict_put(&mut d110, rt::k(K + 13 /* bare */).clone(), rt::k(K + 239 /* car service */).clone())?;
rt::dict_put(&mut d110, rt::k(K + 16 /* reply */).clone(), rt::k(K + 240).clone())?;
rt::dict_put(&mut d110, rt::k(K + 17 /* avoid */).clone(), rt::add(rt::k(K + 241), &rt::g_checked(n::G__NOT_A_CAR, "_NOT_A_CAR")?)?)?;
V::dict(d110) })?;
V::dict(d108) });
    rt::gset(n::G_time_entries, rt::def(&SIG_time_entries, vec![], self::time_entries));
    rt::gset(n::G_ANSWERS, rt::k(K + 242).clone());
    rt::gset(n::G_SUBSCRIPTIONS, rt::k(K + 243).clone());
    rt::gset(n::G__PERIODS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 244), &V::Int(2))?, V::Float(12.0)]), V::tuple(vec![rt::pattern(rt::k(K + 245 /* \\b(?:a|per|each|every)\\s*(?:week|wk)\\b|\\bweekly\\b */), &V::Int(2))?, V::Float(52.0)]), V::tuple(vec![rt::pattern(rt::k(K + 246), &V::Int(2))?, V::Float(1.0)]), V::tuple(vec![rt::pattern(rt::k(K + 247 /* \\b(?:a|per|each|every)\\s*(?:day|night)\\b|\\bdaily\\b */), &V::Int(2))?, V::Float(365.0)])]));
    rt::gset(n::G__SUM, rt::pattern(rt::k(K + 248 /* (\\d[\\d,]*(?:\\.\\d+)?)\\s*(k\\b)? */), &V::Int(2))?);
    rt::gset(n::G__TOO_MUCH, rt::pattern(rt::k(K + 249), &V::Int(2))?);
    rt::gset(n::G__WORTH_IT, rt::pattern(rt::k(K + 250 /* \\b(?:worth it|worth paying|good value|value for money)\\b */), &V::Int(2))?);
    rt::gset(n::G__ABOUT_RIGHT, rt::pattern(rt::k(K + 251), &V::Int(2))?);
    rt::gset(n::G__FIXED_FEE, rt::pattern(rt::k(K + 252), &V::Int(2))?);
    rt::gset(n::G__JUST_A_PAYMENT, rt::b(B::frozenset, &[rt::k(K + 253).clone()], &[])?);
    rt::gset(n::G__NOT_POUNDS, rt::pattern(rt::k(K + 254 /* [$]|\\bdollars?\\b|\\bbucks\\b|\\beuros?\\b|\\u20ac */), &V::Int(2))?);
    rt::gset(n::G__SHORT_PERIOD, rt::pattern(rt::k(K + 255), &V::Int(2))?);
    rt::gset(n::G__ONE_OCCASION, rt::pattern(rt::k(K + 256), &V::Int(2))?);
    rt::gset(n::G__NOT_A_BILL, rt::pattern(rt::k(K + 257), &V::Int(2))?);
    rt::gset(n::G__COUNT, rt::k(K + 258).clone());
    rt::gset(n::G__USES_IT, rt::pattern(rt::k(K + 259), &V::Int(2))?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G__NOT_GOING, rt::pattern(rt::k(K + 260), &V::Int(2))?);
    rt::gset(n::G__visits_a_month, rt::def(&SIG__visits_a_month, vec![], self::_visits_a_month));
    rt::gset(n::G__sum_and_per_month, rt::def(&SIG__sum_and_per_month, vec![], self::_sum_and_per_month));
    rt::gset(n::G__pounds, rt::def(&SIG__pounds, vec![], self::_pounds));
    rt::gset(n::G__verdict, rt::def(&SIG__verdict, vec![], self::_verdict));
    rt::gset(n::G__sum_a_month_reply, rt::def(&SIG__sum_a_month_reply, vec![], self::_sum_a_month_reply));
    rt::gset(n::G__a_sum_a_month, rt::def(&SIG__a_sum_a_month, vec![], self::_a_sum_a_month));
    rt::gset(n::G__SUM_A_MONTH_KEY, V::tuple(vec![rt::k(K + 261).clone(), V::tuple({ let mut l111: Vec<V> = Vec::new();
    for x112 in rt::iter(&rt::method(&rt::g_checked(n::G_SUBSCRIPTIONS, "SUBSCRIPTIONS")?, "values", &[], &[])?)? {
    let v_data = x112;
    for x113 in rt::iter(&rt::index(&v_data, rt::k(K + 14 /* names */))?)? {
    let v_name = x113;
    l111.push(v_name.clone());
    }
    }
l111 })]));
    rt::gset(n::G_SUM_A_MONTH_ID, rt::k(K + 262 /* cost-a-sum-a-month */).clone());
    rt::gset(n::G_SUM_A_MONTH_SAMPLE, rt::k(K + 263 /* is 40 a month for a gym too much */).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::g_checked(n::G_SUM_A_MONTH_ID, "SUM_A_MONTH_ID")?, rt::g_checked(n::G__SUM_A_MONTH_KEY, "_SUM_A_MONTH_KEY")?, rt::g(n::G__a_sum_a_month), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(rt::truthy(&self::_sum_a_month_reply(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
