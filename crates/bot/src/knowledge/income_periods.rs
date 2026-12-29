//! Generated from `bot/knowledge/income_periods.py` by tools/py2rs.py.
//!
//! Sums about pay and time: what a month leaves you, and what a figure is in another period.
//!
//! The arithmetic half of the money domain, in its own table because the two rules are one: a sum
//! the person typed, with a period on it, is a question about that sum. `bot/knowledge/money.py`
//! owns the ordinary advice; this file owns the rows that do the sum - one adult's month against
//! what the person has, and a figure said in one period asked in another.
//!
//! Both rows read the figure and the period from the line and answer with the number. Both use a
//! `guard`, never a `return None` inside the reply, because a row that wins the words and then says
//! nothing leaves the line with no answer at all.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 198;
const K: u32 = 33126;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 17199;
    pub const G_entry: u32 = 17200;
    pub const G__MONEY: u32 = 17201;
    pub const G__clause_about: u32 = 17202;
    pub const G__income_tax_and_ni: u32 = 17203;
    pub const G__per_month: u32 = 17204;
    pub const G__salary_in: u32 = 17205;
    pub const G__living_not_a_bill: u32 = 17206;
    pub const G_ANSWERS: u32 = 17207;
    pub const G__LIVING: u32 = 17208;
    pub const G__COPING: u32 = 17209;
    pub const G__ENOUGH_TO_LIVE: u32 = 17210;
    pub const G__A_MONTH_OF_IT: u32 = 17211;
    pub const G__ASKS_WHAT_IS_NEEDED: u32 = 17212;
    pub const G__A_SUM_A_MONTH: u32 = 17213;
    pub const G__EARN_ENOUGH: u32 = 17214;
    pub const G__LONDON: u32 = 17215;
    pub const G__the_gross_for: u32 = 17216;
    pub const G__a_months_costs: u32 = 17217;
    pub const G__A_FIGURE: u32 = 17218;
    pub const G__a_month_of_life: u32 = 17219;
    pub const G__earn_asked: u32 = 17220;
    pub const G__enough_to_live_on: u32 = 17221;
    pub const G_ENTRIES: u32 = 17222;
    pub const G__A_PERIOD_IN_A_SUM: u32 = 17223;
    pub const G__PERIODS_IN_A_YEAR: u32 = 17224;
    pub const G__ANOTHER_PERIOD: u32 = 17225;
    pub const G__EVERYDAY_PERIOD: u32 = 17226;
    pub const G__SAID_AGAIN: u32 = 17227;
    pub const G__per_period: u32 = 17228;
    pub const G__ASKS_FOR_THE_FIGURE: u32 = 17229;
    pub const G__two_periods_named: u32 = 17230;
    pub const G__a_sum_in_another_period: u32 = 17231;
}


/// "the cost of living" and "living costs" name the thing asked about, not money going out.
///
/// `_per_month` reads a bill out of the line, and reading these as one made "would 1200 a month
/// cover living costs" lose its figure and get the costs with an ask for a figure it already had.
pub fn _living_not_a_bill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_name = V::Undef;
    'l2: for x1 in rt::iter(rt::k(K + 0))? {
        v_name = x1;
        v_text = rt::method(&v_text, "replace", &[v_name.clone(), rt::k(K + 1 /* living */).clone()], &[])?;
    }
    return Ok(v_text.clone());
}
static SIG__living_not_a_bill: rt::Sig = rt::Sig { name: "_living_not_a_bill", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The salary that leaves about this much in the bank, rounded up to the next £100.
pub fn _the_gross_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_net_a_month = a[0].clone();
    let mut v_gross = V::Undef;
    let mut v__ = V::Undef;
    let mut v_tax = V::Undef;
    let mut v_ni = V::Undef;
    v_gross = rt::b(B::int, &[rt::mul(&v_net_a_month, &V::Int(12))?], &[])?;
    'l4: for x3 in rt::iter(&rt::b(B::range, &[V::Int(40)], &[])?)? {
        v__ = x3;
        let w5 = crate::knowledge::money::_income_tax_and_ni(&[v_gross.clone()])?;
        let u5 = rt::unpack(&w5, 2)?;
        v_tax = u5[0].clone();
        v_ni = u5[1].clone();
        if rt::ge(&rt::div(&rt::sub(&rt::sub(&v_gross, &v_tax)?, &v_ni)?, &V::Float(12.0))?, &v_net_a_month)? {
            return Ok(rt::b(B::int, &[rt::mul(&rt::neg(&rt::floor_div(&rt::neg(&v_gross)?, &V::Int(100))?)?, &V::Int(100))?], &[])?);
        }
        let z6 = V::Int(100);
        rt::iadd(&mut v_gross, &z6)?;
    }
    return Ok(v_gross.clone());
}
static SIG__the_gross_for: rt::Sig = rt::Sig { name: "_the_gross_for", params: &["net_a_month"], positional: 1, vararg: false, kwarg: false };

/// What one adult's month costs, in the few numbers a friend would say.
pub fn _a_months_costs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_london = a[0].clone();
    if rt::truthy(&v_london) {
        return Ok(rt::k(K + 2).clone());
    }
    return Ok(rt::k(K + 3).clone());
}
static SIG__a_months_costs: rt::Sig = rt::Sig { name: "_a_months_costs", params: &["london"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about a month of ordinary life and not about one purchase.
///
/// A figure in the line is what the row is about. With one, a living phrase answers on its own. A bare coping word does not: with only "enough", "afford" or "cover" in
/// it, the line could be a holiday ("is 1,200 enough for a week in spain"), a mortgage ("can we
/// afford a house on one salary") or something that is not money at all ("how much exercise a
/// week is enough"). Those need a figure in the line and a reading that names no other subject -
/// the understood topic is money or nothing - which is the difference between "is 60k a year
/// enough" and a week in Spain. A guard, not a `return None` in the reply: a row that has won
/// the words and then says nothing leaves the line with "I'm listening".
pub fn _a_month_of_life(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    let mut v_topic = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o9 = rt::get(&v_reading, rt::k(K + 7 /* clean */))?; if rt::truthy(&o9) { o9 } else { { let o8 = rt::get(&v_reading, rt::k(K + 6 /* text */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 5 /*  */).clone() } } } }))?)?, rt::k(K + 4 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE), "search", &[v_text.clone()], &[])?) {
        if { let mut r10 = false;
        'g10: for x11 in rt::iter(&rt::g(n::G__LIVING))? {
        let v_phrase = x11;
        if rt::contains(&v_text, &v_phrase)? { r10 = true; break 'g10; }
        }
r10 } {
            return Ok(V::Bool(true));
        }
        v_topic = rt::str(&{ let o12 = rt::get(&v_reading, rt::k(K + 8 /* topic */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 5 /*  */).clone() } });
        return Ok(V::Bool(({ let mut r13 = false;
        'g13: for x14 in rt::iter(&rt::g(n::G__COPING))? {
        let v_word = x14;
        if rt::contains(&v_text, &v_word)? { r13 = true; break 'g13; }
        }
r13 } && rt::contains(rt::k(K + 9), &v_topic)?)));
    }
    if ({ let mut r15 = false;
    'g15: for x16 in rt::iter(&rt::g(n::G__ASKS_WHAT_IS_NEEDED))? {
    let v_ask = x16;
    if rt::contains(&v_text, &v_ask)? { r15 = true; break 'g15; }
    }
r15 } || rt::truthy(&self::_earn_asked(&[v_text.clone()])?)) {
        return Ok(V::Bool(({ let mut r19 = false;
        'g19: for x20 in rt::iter(&rt::g(n::G__LIVING))? {
        let v_phrase = x20;
        if rt::contains(&v_text, &v_phrase)? { r19 = true; break 'g19; }
        }
r19 } || { let mut r21 = false;
        'g21: for x22 in rt::iter(&rt::g(n::G__COPING))? {
        let v_word = x22;
        if rt::contains(&v_text, &v_word)? { r21 = true; break 'g21; }
        }
r21 })));
    }
    return Ok(V::Bool(false));
}
static SIG__a_month_of_life: rt::Sig = rt::Sig { name: "_a_month_of_life", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what to earn rather than what a sum you have will cover.
pub fn _earn_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(({ let mut r23 = false;
    'g23: for x24 in rt::iter(&rt::g(n::G__EARN_ENOUGH))? {
    let v_phrase = x24;
    if rt::contains(&v_text, &v_phrase)? { r23 = true; break 'g23; }
    }
r23 } || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 10 /* \\b(salary|wage)\\b.{0,20}\\b(need|needed|require[sd]?)\\b */).clone(), v_text.clone()], &[])?))));
}
static SIG__earn_asked: rt::Sig = rt::Sig { name: "_earn_asked", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A sum beside "enough to live on" is a subtraction, not a lesson in budgeting.
pub fn _enough_to_live_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    let mut v_london = V::Undef;
    let mut v_monthly = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_salary = V::Undef;
    let mut v_tax = V::Undef;
    let mut v_ni = V::Undef;
    let mut v_tight = V::Undef;
    let mut v_enough = V::Undef;
    let mut v_where = V::Undef;
    let mut v_verdict = V::Undef;
    v_reading = { let o26 = v_understood.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o28 = rt::get(&v_reading, rt::k(K + 7 /* clean */))?; if rt::truthy(&o28) { o28 } else { { let o27 = rt::get(&v_reading, rt::k(K + 6 /* text */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 5 /*  */).clone() } } } }))?)?, rt::k(K + 4 /*   */))?;
    v_london = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__LONDON), "search", &[v_text.clone()], &[])?));
    let p29_0 = V::Int(0);
    let p29_1 = rt::k(K + 5 /*  */).clone();
    v_monthly = p29_0;
    v_lead = p29_1;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* a year|per year|each year|yearly|annual */).clone(), v_text.clone()], &[])?) {
        v_salary = crate::knowledge::money::_salary_in(&[v_text.clone()])?;
        if (rt::truthy(&v_salary) && rt::ge(&v_salary, &V::Int(5000))?) {
            let w30 = crate::knowledge::money::_income_tax_and_ni(&[v_salary.clone()])?;
            let u30 = rt::unpack(&w30, 2)?;
            v_tax = u30[0].clone();
            v_ni = u30[1].clone();
            v_monthly = rt::b(B::int, &[rt::b(B::round, &[rt::div(&rt::sub(&rt::sub(&v_salary, &v_tax)?, &v_ni)?, &V::Float(12.0))?], &[])?], &[])?;
            v_lead = rt::method(rt::k(K + 12 /* On £{:,} a year you take home about £{:,} a month.  */), "format", &[v_salary.clone(), v_monthly.clone()], &[])?;
        }
    }
    if !rt::truthy(&v_monthly) {
        v_monthly = crate::knowledge::money::_per_month(&[self::_living_not_a_bill(&[v_text.clone()])?])?;
    }
    let w31 = if rt::truthy(&v_london) { rt::k(K + 13).clone() } else { rt::k(K + 14).clone() };
    let u31 = rt::unpack(&w31, 2)?;
    v_tight = u31[0].clone();
    v_enough = u31[1].clone();
    v_where = if rt::truthy(&v_london) { rt::k(K + 15 /* in London */).clone() } else { rt::k(K + 16 /* outside London */).clone() };
    if rt::truthy(&self::_earn_asked(&[v_text.clone()])?) {
        return Ok(rt::add(&rt::add(&rt::rem(rt::k(K + 17), &V::tuple(vec![rt::b(B::format, &[self::_the_gross_for(&[v_enough.clone()])?, rt::k(K + 18 /* , */).clone()], &[])?, v_where.clone(), rt::b(B::format, &[v_enough.clone(), rt::k(K + 18 /* , */).clone()], &[])?]))?, &self::_a_months_costs(&[v_london.clone()])?)?, rt::k(K + 19 /*  Both move, so check this year's band and the price cap. */))?);
    }
    if !rt::truthy(&v_monthly) {
        return Ok(rt::add(&self::_a_months_costs(&[v_london.clone()])?, rt::k(K + 20))?);
    }
    if rt::ge(&v_monthly, &v_enough)? {
        v_verdict = rt::rem(rt::k(K + 21 /* £%s a month is enough %s, with room to save. */), &V::tuple(vec![rt::b(B::format, &[v_monthly.clone(), rt::k(K + 18 /* , */).clone()], &[])?, v_where.clone()]))?;
    } else {
        if rt::ge(&v_monthly, &v_tight)? {
            v_verdict = rt::rem(rt::k(K + 22), &V::tuple(vec![rt::b(B::format, &[v_monthly.clone(), rt::k(K + 18 /* , */).clone()], &[])?, v_where.clone()]))?;
        } else {
            v_verdict = rt::rem(rt::k(K + 23), &V::tuple(vec![rt::b(B::format, &[v_monthly.clone(), rt::k(K + 18 /* , */).clone()], &[])?, rt::b(B::format, &[rt::sub(&v_enough, &v_monthly)?, rt::k(K + 18 /* , */).clone()], &[])?, v_where.clone()]))?;
        }
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&v_lead, &v_verdict)?, rt::k(K + 4 /*   */))?, &self::_a_months_costs(&[v_london.clone()])?)?, rt::k(K + 19 /*  Both move, so check this year's band and the price cap. */))?);
}
static SIG__enough_to_live_on: rt::Sig = rt::Sig { name: "_enough_to_live_on", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// (sum, its period, the other period asked for) from a line that names both, or None.
pub fn _per_period(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_own = V::Undef;
    let mut v_other = V::Undef;
    let mut v_wanted = V::Undef;
    v_match = rt::method(&rt::g(n::G__A_PERIOD_IN_A_SUM), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_amount = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 18 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
    if rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) {
        let mut y32 = v_amount.clone();
        let z32 = V::Int(1000);
        y32 = rt::mul(&y32, &z32)?;
        v_amount = y32;
    }
    v_own = rt::lower(&rt::method(&v_match, "group", &[V::Int(3)], &[])?)?;
    v_own = rt::method(&rt::g(n::G__EVERYDAY_PERIOD), "get", &[v_own.clone(), v_own.clone()], &[])?;
    'l34: for x33 in rt::iter(&rt::method(&rt::g(n::G__ANOTHER_PERIOD), "finditer", &[v_text.clone()], &[])?)? {
        v_other = x33;
        if (rt::lt(&rt::method(&v_other, "start", &[], &[])?, &rt::method(&v_match, "end", &[], &[])?)? && rt::gt(&rt::method(&v_other, "end", &[], &[])?, &rt::method(&v_match, "start", &[], &[])?)?) {
            continue 'l34;
        }
        v_wanted = rt::lower(&{ let o36 = rt::method(&v_other, "group", &[V::Int(1)], &[])?; if rt::truthy(&o36) { o36 } else { { let o35 = rt::method(&v_other, "group", &[V::Int(2)], &[])?; if rt::truthy(&o35) { o35 } else { rt::k(K + 5 /*  */).clone() } } } })?;
        v_wanted = rt::method(&rt::g(n::G__EVERYDAY_PERIOD), "get", &[v_wanted.clone(), v_wanted.clone()], &[])?;
        if (rt::contains(rt::k(K + 24), &v_wanted)? && !rt::eq(&v_wanted, &v_own)) {
            return Ok(V::tuple(vec![v_amount.clone(), v_own.clone(), v_wanted.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__per_period: rt::Sig = rt::Sig { name: "_per_period", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a sum in one period and asks for another.
///
/// A guard rather than a `return None` in the reply: a row that has won the words and then says
/// nothing leaves the line with no answer at all, which is how "30k a year is how much a month"
/// became "I'm listening".
pub fn _two_periods_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o40 = rt::get(&{ let o42 = v_understood.clone(); if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* clean */))?; if rt::truthy(&o40) { o40 } else { { let o37 = rt::get(&{ let o39 = v_understood.clone(); if rt::truthy(&o39) { o39 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o37) { o37 } else { rt::k(K + 5 /*  */).clone() } } } }))?;
    return Ok(V::Bool(rt::truthy(&self::_per_period(&[v_text.clone()])?)));
}
static SIG__two_periods_named: rt::Sig = rt::Sig { name: "_two_periods_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// One period's sum worked into another period, with the tax where the sum is pay.
pub fn _a_sum_in_another_period(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_own = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_annual = V::Undef;
    let mut v_value = V::Undef;
    let mut v_said = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_tax = V::Undef;
    let mut v_ni = V::Undef;
    let mut v_left = V::Undef;
    v_reading = { let o44 = v_understood.clone(); if rt::truthy(&o44) { o44 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::lower(&rt::str(&{ let o46 = rt::get(&v_reading, rt::k(K + 7 /* clean */))?; if rt::truthy(&o46) { o46 } else { { let o45 = rt::get(&v_reading, rt::k(K + 6 /* text */))?; if rt::truthy(&o45) { o45 } else { rt::k(K + 5 /*  */).clone() } } } }))?;
    if { let mut r47 = false;
    'g47: for x48 in rt::iter(rt::k(K + 25))? {
    let v_word = x48;
    if rt::contains(&v_text, &v_word)? { r47 = true; break 'g47; }
    }
r47 } {
        return Ok(V::None);
    }
    v_found = self::_per_period(&[v_text.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if !{ let mut r49 = false;
    'g49: for x50 in rt::iter(&rt::g(n::G__ASKS_FOR_THE_FIGURE))? {
    let v_ask = x50;
    if rt::contains(&v_text, &v_ask)? { r49 = true; break 'g49; }
    }
r49 } {
        return Ok(V::None);
    }
    let w51 = v_found.clone();
    let u51 = rt::unpack(&w51, 3)?;
    v_amount = u51[0].clone();
    v_own = u51[1].clone();
    v_wanted = u51[2].clone();
    v_annual = rt::mul(&v_amount, &rt::index(&rt::g(n::G__PERIODS_IN_A_YEAR), &v_own)?)?;
    v_value = rt::div(&v_annual, &rt::index(&rt::g(n::G__PERIODS_IN_A_YEAR), &v_wanted)?)?;
    v_said = rt::method(rt::k(K + 26 /* £{:,} {} is £{:,} {}. */), "format", &[rt::b(B::int, &[rt::b(B::round, &[v_amount.clone()], &[])?], &[])?, rt::index(&rt::g(n::G__SAID_AGAIN), &v_own)?, rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])?, rt::index(&rt::g(n::G__SAID_AGAIN), &v_wanted)?], &[])?;
    v_clause = crate::knowledge::money::_clause_about(&[v_text.clone(), V::Int(0), V::int(rt::len(&v_text)?)])?;
    if { let mut r52 = false;
    'g52: for x53 in rt::iter(rt::k(K + 27))? {
    let v_word = x53;
    if rt::contains(&v_clause, &v_word)? { r52 = true; break 'g52; }
    }
r52 } {
        let w54 = crate::knowledge::money::_income_tax_and_ni(&[rt::b(B::int, &[rt::b(B::round, &[v_annual.clone()], &[])?], &[])?])?;
        let u54 = rt::unpack(&w54, 2)?;
        v_tax = u54[0].clone();
        v_ni = u54[1].clone();
        v_left = rt::sub(&rt::sub(&v_annual, &v_tax)?, &v_ni)?;
        let z55 = rt::method(rt::k(K + 28), "format", &[rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_left, &V::Int(12))?], &[])?], &[])?, rt::b(B::int, &[rt::b(B::round, &[v_left.clone()], &[])?], &[])?], &[])?;
        rt::iadd(&mut v_said, &z55)?;
    }
    return Ok(v_said.clone());
}
static SIG__a_sum_in_another_period: rt::Sig = rt::Sig { name: "_a_sum_in_another_period", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G__MONEY, rt::import_from(crate::knowledge::money::ID, "_MONEY")?);
    rt::gset(n::G__clause_about, rt::import_from(crate::knowledge::money::ID, "_clause_about")?);
    rt::gset(n::G__income_tax_and_ni, rt::import_from(crate::knowledge::money::ID, "_income_tax_and_ni")?);
    rt::gset(n::G__per_month, rt::import_from(crate::knowledge::money::ID, "_per_month")?);
    rt::gset(n::G__salary_in, rt::import_from(crate::knowledge::money::ID, "_salary_in")?);
    rt::gset(n::G__living_not_a_bill, rt::def(&SIG__living_not_a_bill, vec![], self::_living_not_a_bill));
    rt::gset(n::G_ANSWERS, rt::k(K + 29).clone());
    rt::gset(n::G__LIVING, rt::k(K + 30).clone());
    rt::gset(n::G__COPING, rt::k(K + 31).clone());
    rt::gset(n::G__ENOUGH_TO_LIVE, rt::add(&rt::g_checked(n::G__LIVING, "_LIVING")?, &rt::g_checked(n::G__COPING, "_COPING")?)?);
    rt::gset(n::G__A_MONTH_OF_IT, rt::k(K + 32).clone());
    rt::gset(n::G__ASKS_WHAT_IS_NEEDED, rt::k(K + 33).clone());
    rt::gset(n::G__A_SUM_A_MONTH, rt::add(&rt::g_checked(n::G__A_MONTH_OF_IT, "_A_MONTH_OF_IT")?, &rt::g_checked(n::G__ASKS_WHAT_IS_NEEDED, "_ASKS_WHAT_IS_NEEDED")?)?);
    rt::gset(n::G__EARN_ENOUGH, rt::k(K + 34).clone());
    rt::gset(n::G__LONDON, rt::pattern(rt::k(K + 35 /* \\blondon\\b|zone [12]|inner city */), &V::Int(2))?);
    rt::gset(n::G__the_gross_for, rt::def(&SIG__the_gross_for, vec![], self::_the_gross_for));
    rt::gset(n::G__a_months_costs, rt::def(&SIG__a_months_costs, vec![], self::_a_months_costs));
    rt::gset(n::G__A_FIGURE, rt::pattern(&rt::g_checked(n::G__MONEY, "_MONEY")?, &V::Int(2))?);
    rt::gset(n::G__a_month_of_life, rt::def(&SIG__a_month_of_life, vec![], self::_a_month_of_life));
    rt::gset(n::G__earn_asked, rt::def(&SIG__earn_asked, vec![], self::_earn_asked));
    rt::gset(n::G__enough_to_live_on, rt::def(&SIG__enough_to_live_on, vec![], self::_enough_to_live_on));
    rt::gset(n::G_ENTRIES, V::list(vec![]));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 36 /* enough-to-live-on */).clone(), V::tuple(vec![rt::g_checked(n::G__ENOUGH_TO_LIVE, "_ENOUGH_TO_LIVE")?, rt::g_checked(n::G__A_SUM_A_MONTH, "_A_SUM_A_MONTH")?]), rt::g(n::G__enough_to_live_on), rt::k(K + 37).clone(), V::Int(2), rt::k(K + 38).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_month_of_life), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__A_PERIOD_IN_A_SUM, rt::pattern(&rt::add(&rt::g_checked(n::G__MONEY, "_MONEY")?, rt::k(K + 39))?, &V::Int(2))?);
    rt::gset(n::G__PERIODS_IN_A_YEAR, rt::k(K + 40).clone());
    rt::gset(n::G__ANOTHER_PERIOD, rt::pattern(rt::k(K + 41), &V::Int(2))?);
    rt::gset(n::G__EVERYDAY_PERIOD, rt::k(K + 42).clone());
    rt::gset(n::G__SAID_AGAIN, rt::k(K + 43).clone());
    rt::gset(n::G__per_period, rt::def(&SIG__per_period, vec![], self::_per_period));
    rt::gset(n::G__ASKS_FOR_THE_FIGURE, rt::k(K + 44).clone());
    rt::gset(n::G__two_periods_named, rt::def(&SIG__two_periods_named, vec![], self::_two_periods_named));
    rt::gset(n::G__a_sum_in_another_period, rt::def(&SIG__a_sum_in_another_period, vec![], self::_a_sum_in_another_period));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 45 /* a-sum-in-another-period */).clone(), rt::k(K + 46).clone(), rt::g(n::G__a_sum_in_another_period), rt::k(K + 47).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__two_periods_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
