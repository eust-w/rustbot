//! Generated from `bot/compose/finding_out.py` by tools/py2rs.py.
//!
//! The answer the bot does not hold, and the one place that has it.
//!
//! Nothing in the bot knew "whats the postcode for buckingham palace", "find me a plumber near me"
//! or "who plays in the beatles". The composer's honest pool answered all three with the same
//! sentence - "a quick search online will get you a solid answer" - which is true, and useless: it
//! names neither the thing that was asked about nor the place that holds it, so a person is told to
//! go and look without being told where. The decks are full of turns like these, and the bot has one
//! job in all of them: say in a few words what it cannot see (a branch's hours, who works near you,
//! a figure nobody has told it) and name the one thing that can, then stay for the part that is
//! still the bot's.
//!
//! So this reads the shape of the ask and the thing named in it, and answers with the route a
//! friend would give:
//!
//! * a place, an address, a postcode or a phone number -> a map app, which has all four at once;
//! * somebody to do a job -> a directory sorted by reviews, and two quotes before booking;
//! * something to do or stay in somewhere -> the reviews and the visitor site, in that order;
//! * a fact about a named thing, a band or a person -> the page that keeps it, with its sources;
//! * a figure about the world -> the same page, because a guessed number is the one thing worse
//!   than no number;
//! * a journey -> a map app or a journey planner, which knows the roads it has never seen;
//! * "how many do I need" for a material -> the two measurements, and the bot does the sum itself;
//! * where to buy a thing -> a map app search, and ring before setting off.
//!
//! Every reader returns None for what it cannot route better than the hedge, and the hedge is what
//! a line with no shape here keeps. Nothing is ever filled in with an invented fact: the whole point
//! of the route is that the bot says what it does not know and hands over the one place that does.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 30;
const K: u32 = 3524;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 5436;
    pub const G__has: u32 = 5437;
    pub const G__words: u32 = 5438;
    pub const G__names_one_of: u32 = 5439;
    pub const G_OWN_PERSON: u32 = 5440;
    pub const G_NOBODY_NAMED: u32 = 5441;
    pub const G_ABOUT_THE_BOT: u32 = 5442;
    pub const G_CONTACT_ASKS: u32 = 5443;
    pub const G_WHERE_ASKS: u32 = 5444;
    pub const G_PLACE_NOUNS: u32 = 5445;
    pub const G_NOT_A_PLACE: u32 = 5446;
    pub const G_NOT_A_LOOKUP: u32 = 5447;
    pub const G_PLACE_POOL: u32 = 5448;
    pub const G_TRAVEL_WORDS: u32 = 5449;
    pub const G_GET_TO_ASKS: u32 = 5450;
    pub const G_ROUTE_ASKS: u32 = 5451;
    pub const G_NOT_A_JOURNEY: u32 = 5452;
    pub const G_TAKE_TO_ASKS: u32 = 5453;
    pub const G_GOES_TO: u32 = 5454;
    pub const G_PLACE_ROUTE_POOL: u32 = 5455;
    pub const G_TRADES: u32 = 5456;
    pub const G_HIRING: u32 = 5457;
    pub const G_NOT_A_TRADE: u32 = 5458;
    pub const G_NOT_A_HIRE: u32 = 5459;
    pub const G_OWN_PROFESSIONAL: u32 = 5460;
    pub const G_QUOTING_TRADES: u32 = 5461;
    pub const G_TRADE_POOL: u32 = 5462;
    pub const G_PROFESSIONAL_POOL: u32 = 5463;
    pub const G_PICKED_IN_A_PLACE: u32 = 5464;
    pub const G_PICK_ASKS: u32 = 5465;
    pub const G_NOT_A_PICK: u32 = 5466;
    pub const G_IN_A_PLACE: u32 = 5467;
    pub const G_NEAR_ME: u32 = 5468;
    pub const G_PICK_POOL: u32 = 5469;
    pub const G_PICK_ANYWHERE_POOL: u32 = 5470;
    pub const G_WORTH_VISITING: u32 = 5471;
    pub const G_WHO_FACT: u32 = 5472;
    pub const G_WHO_POOL: u32 = 5473;
    pub const G_FIGURE_ASKS: u32 = 5474;
    pub const G_SETTING_ASKS: u32 = 5475;
    pub const G_METHOD_ASKS: u32 = 5476;
    pub const G_POLICY_WORDS: u32 = 5477;
    pub const G_FIGURE_POOL: u32 = 5478;
    pub const G_MATERIALS: u32 = 5479;
    pub const G_MATERIAL_ASK: u32 = 5480;
    pub const G_HOW_MANY_POOL: u32 = 5481;
    pub const G_BUY_ASK: u32 = 5482;
    pub const G_BUY_THING: u32 = 5483;
    pub const G_BUY_TAIL: u32 = 5484;
    pub const G_BUY_TAIL_PHRASES: u32 = 5485;
    pub const G_BUY_THING_STOPS: u32 = 5486;
    pub const G_BUY_NOT: u32 = 5487;
    pub const G_BUY_NOT_THINGS: u32 = 5488;
    pub const G_BUY_NOT_PEOPLE: u32 = 5489;
    pub const G_BUY_NOT_THE_THING: u32 = 5490;
    pub const G_SERVICE_WORK: u32 = 5491;
    pub const G_SERVICE_PHRASES: u32 = 5492;
    pub const G_SERVICE_NOUNS: u32 = 5493;
    pub const G_SERVICE_JOB_NAMES: u32 = 5494;
    pub const G_SERVICE_POOL: u32 = 5495;
    pub const G_SERVICE_ASK: u32 = 5496;
    pub const G_SERVICE_THING: u32 = 5497;
    pub const G_SERVICE_NOT_A_THING: u32 = 5498;
    pub const G_SERVICE_NOT_HEALTH: u32 = 5499;
    pub const G_SERVICE_STOPS: u32 = 5500;
    pub const G_BUY_POOL: u32 = 5501;
    pub const G__the_trade: u32 = 5502;
    pub const G__the_thing: u32 = 5503;
    pub const G__trade_route: u32 = 5504;
    pub const G__buy_route: u32 = 5505;
    pub const G__the_service: u32 = 5506;
    pub const G__service_route: u32 = 5507;
    pub const G__about_a_place: u32 = 5508;
    pub const G__the_picked_thing: u32 = 5509;
    pub const G__pick_route: u32 = 5510;
    pub const G__how_many_route: u32 = 5511;
    pub const G__place_route: u32 = 5512;
    pub const G__route_route: u32 = 5513;
    pub const G_OPEN_CHEMIST_HOURS: u32 = 5514;
    pub const G_CHEMISTS: u32 = 5515;
    pub const G_OPEN_CHEMIST_POOL: u32 = 5516;
    pub const G__open_chemist_route: u32 = 5517;
    pub const G__who_route: u32 = 5518;
    pub const G__tide_route: u32 = 5519;
    pub const G__figure_route: u32 = 5520;
    pub const G_RECORD_ASKS: u32 = 5521;
    pub const G_RECORD_ASKED: u32 = 5522;
    pub const G_RECORD_POOL: u32 = 5523;
    pub const G__record_route: u32 = 5524;
    pub const G_TRAVEL_TOPICS: u32 = 5525;
    pub const G__the_reading: u32 = 5526;
    pub const G_TIDE_ASK: u32 = 5527;
    pub const G_TIDE_WHY: u32 = 5528;
    pub const G_TIDE_POOL: u32 = 5529;
    pub const G_FILLING_IT_IN: u32 = 5530;
    pub const G_SAVING_FAILED: u32 = 5531;
    pub const G_LOST_THE_WORK: u32 = 5532;
    pub const G_ON_A_SCREEN: u32 = 5533;
    pub const G_THE_WORK_ITSELF: u32 = 5534;
    pub const G_BACK_TO_START: u32 = 5535;
    pub const G_THE_BARE_FORMS: u32 = 5536;
    pub const G_NOT_A_WRECKED_FORM: u32 = 5537;
    pub const G_WRECKED_POOL: u32 = 5538;
    pub const G_the_wrecked_form_reply: u32 = 5539;
    pub const G_READERS: u32 = 5540;
    pub const G_for_the_ask: u32 = 5541;
}


/// True when one of the phrases is in the line as a whole word or phrase.
///
/// Whole words, because "stop" holds "top" and "goodbye" holds "good": a request for help with a
/// cramp is not a request for the best of anything.
pub fn _has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_phrases = a[1].clone();
    let mut v_phrase = V::Undef;
    'l2: for x1 in rt::iter(&v_phrases)? {
        v_phrase = x1;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 0 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 1 /* (?![a-z0-9]) */))?, v_line.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__has: rt::Sig = rt::Sig { name: "_has", params: &["line", "phrases"], positional: 2, vararg: false, kwarg: false };

pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 2 /* [a-z0-9']+ */).clone(), v_line.clone()], &[])?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line names one of the things, as a whole word or a whole phrase.
///
/// Splitting every phrase into single words is how "things to do" matched the "thing" and the
/// "to" of "how do i make a good impression", and it is why this takes each phrase as it stands.
pub fn _names_one_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_phrases = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_parts = V::Undef;
    v_words = self::_words(&[v_line.clone()])?;
    'l4: for x3 in rt::iter(&v_phrases)? {
        v_phrase = x3;
        v_parts = rt::split(&v_phrase)?;
        if rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(1)) {
            if rt::contains(&v_words, &rt::index(&v_parts, &V::Int(0))?)? {
                return Ok(V::Bool(true));
            }
        } else {
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 0 /* (?<![a-z0-9]) */), &rt::join(rt::k(K + 3 /* \\s+ */), { let mut l5: Vec<V> = Vec::new();
            for x6 in rt::iter(&v_parts)? {
            let v_part = x6;
            l5.push(rt::b(B::re_escape, &[v_part.clone()], &[])?);
            }
l5 })?)?, rt::k(K + 1 /* (?![a-z0-9]) */))?, v_line.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_one_of: rt::Sig = rt::Sig { name: "_names_one_of", params: &["line", "phrases"], positional: 2, vararg: false, kwarg: false };

/// The trade named in the line, or "" when it names none.
pub fn _the_trade(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_trade = V::Undef;
    'l8: for x7 in rt::iter(&rt::g(n::G_TRADES))? {
        v_trade = x7;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 4 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_trade.clone()], &[])?)?, rt::k(K + 5 /* (?![a-z]) */))?, v_line.clone()], &[])?) {
            return Ok(v_trade.clone());
        }
    }
    return Ok(rt::k(K + 6 /*  */).clone());
}
static SIG__the_trade: rt::Sig = rt::Sig { name: "_the_trade", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The thing being bought, with its article, or "" when the line does not yield one.
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_text = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_words = V::Undef;
    let mut v_thing = V::Undef;
    v_found = rt::method(&rt::g(n::G_BUY_THING), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_text = rt::add(rt::k(K + 7 /*   */), &rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)?;
    'l10: for x9 in rt::iter(&rt::g(n::G_BUY_TAIL_PHRASES))? {
        v_phrase = x9;
        if rt::truthy(&rt::method(&v_text, "endswith", &[v_phrase.clone()], &[])?) {
            v_text = rt::slice(&v_text, &V::None, &rt::neg(&V::int(rt::len(&v_phrase)?))?, &V::None)?;
        }
    }
    v_cut = rt::method(&rt::g(n::G_BUY_THING_STOPS), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_cut) {
        v_text = rt::slice(&v_text, &V::None, &rt::method(&v_cut, "start", &[], &[])?, &V::None)?;
    }
    v_words = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&rt::split(&v_text)?)? {
    let v_w = x12;
    if !!rt::contains(&rt::g(n::G_BUY_TAIL), &v_w)? { continue; }
    l11.push(v_w.clone());
    }
l11 });
    'l13: loop {
        if !(rt::truthy(&v_words) && rt::contains(rt::k(K + 8), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l13; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    v_thing = rt::strip(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::slice(&v_words, &V::None, &V::Int(4), &V::None)?], &[])?)?;
    if (!rt::truthy(&v_thing) || rt::contains(rt::k(K + 9), &v_thing)?) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    return Ok(v_thing.clone());
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _trade_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_ctx = a[1].clone();
    let mut v_trade = V::Undef;
    let mut v_pool = V::Undef;
    v_trade = self::_the_trade(&[v_line.clone()])?;
    if (!rt::truthy(&v_trade) || rt::truthy(&self::_has(&[v_line.clone(), rt::g(n::G_NOT_A_TRADE)])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::g(n::G_NOT_A_HIRE)])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OWN_PROFESSIONAL), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_has(&[v_line.clone(), rt::g(n::G_HIRING)])?) {
        return Ok(V::None);
    }
    v_pool = if rt::contains(&rt::g(n::G_QUOTING_TRADES), &v_trade)? { rt::g(n::G_TRADE_POOL) } else { rt::g(n::G_PROFESSIONAL_POOL) };
    return Ok(V::tuple({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&v_pool)? {
    let v_line = x15;
    l14.push(rt::method(&v_line, "format", &[], &[("trade", v_trade.clone())])?);
    }
l14 }));
}
static SIG__trade_route: rt::Sig = rt::Sig { name: "_trade_route", params: &["line", "ctx"], positional: 2, vararg: false, kwarg: false };

pub fn _buy_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_ctx = a[1].clone();
    let mut v_thing = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G_BUY_ASK), "search", &[v_line.clone()], &[])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::g(n::G_BUY_NOT)])?)) {
        return Ok(V::None);
    }
    v_thing = self::_the_thing(&[v_line.clone()])?;
    if (!rt::truthy(&v_thing) || rt::contains(&rt::g(n::G_BUY_NOT_THINGS), &rt::index(&rt::split(&v_thing)?, &V::Int(-1))?)?) {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 10), &rt::strip(&rt::index(&rt::split(&v_thing)?, &V::Int(0))?)?)? {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_has(&[rt::add(&rt::add(rt::k(K + 7 /*   */), &v_thing)?, rt::k(K + 7 /*   */))?, rt::g(n::G_BUY_NOT_THE_THING)])?) || rt::truthy(&self::_has(&[rt::add(&rt::add(rt::k(K + 7 /*   */), &v_thing)?, rt::k(K + 7 /*   */))?, rt::g(n::G_BUY_NOT_PEOPLE)])?)) {
        return Ok(V::None);
    }
    return Ok(V::tuple({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&rt::g(n::G_BUY_POOL))? {
    let v_pool = x17;
    l16.push(rt::method(&v_pool, "format", &[], &[("thing", v_thing.clone())])?);
    }
l16 }));
}
static SIG__buy_route: rt::Sig = rt::Sig { name: "_buy_route", params: &["line", "ctx"], positional: 2, vararg: false, kwarg: false };

/// (the work, the thing) for a line that puts a thing in for work, or None.
///
/// `pointed` is what a pronoun in the line points at, which the understanding engine has already
/// worked out: after "the jeans dont fit", "can i get them taken in" is the jeans, and a reader
/// that only looked for a noun in the line itself would miss it.
pub fn _the_service(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_pointed = a[1].clone();
    let mut v_work = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_word = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_SERVICE_ASK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_work = rt::k(K + 6 /*  */).clone();
    'l19: for x18 in rt::iter(&rt::g(n::G_SERVICE_PHRASES))? {
        let w20 = x18;
        let u20 = rt::unpack(&w20, 2)?;
        v_phrase = u20[0].clone();
        v_word = u20[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 4 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 5 /* (?![a-z]) */))?, v_line.clone()], &[])?) {
            v_work = v_word.clone();
            break 'l19;
        }
    }
    if !rt::truthy(&v_work) {
        'l22: for x21 in rt::iter(&rt::b(B::sorted, &[rt::method(&rt::g(n::G_SERVICE_WORK), "items", &[], &[])?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pair"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_pair = a[0].clone();
        Ok(rt::neg(&V::int(rt::len(&rt::index(&v_pair, &V::Int(0))?)?))?)
}) })])?)? {
            let w23 = x21;
            let u23 = rt::unpack(&w23, 2)?;
            v_verb = u23[0].clone();
            v_word = u23[1].clone();
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 4 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_verb.clone()], &[])?)?, rt::k(K + 5 /* (?![a-z]) */))?, v_line.clone()], &[])?) {
                v_work = v_word.clone();
                break 'l22;
            }
        }
    }
    if !rt::truthy(&v_work) {
        'l25: for x24 in rt::iter(&rt::g(n::G_SERVICE_NOUNS))? {
            let w26 = x24;
            let u26 = rt::unpack(&w26, 2)?;
            v_noun = u26[0].clone();
            let w27 = u26[1].clone();
            let u27 = rt::unpack(&w27, 2)?;
            v_word = u27[0].clone();
            v_thing = u27[1].clone();
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 4 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_noun.clone()], &[])?)?, rt::k(K + 5 /* (?![a-z]) */))?, v_line.clone()], &[])?) {
                return Ok(V::tuple(vec![v_word.clone(), v_thing.clone()]));
            }
        }
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_SERVICE_THING), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_words = V::list(vec![]);
    'l29: for x28 in rt::iter(&rt::split(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)? {
        v_word = x28;
        if rt::contains(rt::k(K + 11), &v_word)? {
            continue 'l29;
        }
        if (rt::contains(&rt::g(n::G_BUY_TAIL), &v_word)? || rt::contains(&rt::g(n::G_SERVICE_WORK), &v_word)? || rt::contains(&rt::g(n::G_SERVICE_STOPS), &v_word)?) {
            break 'l29;
        }
        let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
    }
    if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G_SERVICE_NOT_A_THING), &rt::index(&v_words, &V::Int(0))?)?) {
        v_words = V::list({ let mut l30: Vec<V> = Vec::new();
        for x31 in rt::iter(&rt::split(&rt::lower(&rt::str(&{ let o32 = v_pointed.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 6 /*  */).clone() } }))?)?)? {
        let v_word = x31;
        if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 12 /* [a-z] */).clone(), v_word.clone()], &[])?) { continue; }
        l30.push(v_word.clone());
        }
l30 });
        if (!rt::truthy(&v_words) || rt::contains(&rt::g(n::G_SERVICE_NOT_A_THING), &rt::index(&v_words, &V::Int(0))?)?) {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    if { let mut r33 = false;
    'g33: for x34 in rt::iter(&v_words)? {
    let v_word = x34;
    if rt::contains(&rt::g(n::G_SERVICE_NOT_HEALTH), &v_word)? { r33 = true; break 'g33; }
    }
r33 } {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_work.clone(), rt::method(rt::k(K + 7 /*   */), "join", &[rt::slice(&v_words, &V::None, &V::Int(3), &V::None)?], &[])?]));
}
static SIG__the_service: rt::Sig = rt::Sig { name: "_the_service", params: &["line", "pointed"], positional: 2, vararg: false, kwarg: false };

pub fn _service_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_ctx = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_work = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_job = V::Undef;
    v_found = self::_the_service(&[v_line.clone(), if rt::isa(&v_ctx, &[B::dict]) { rt::get(&v_ctx, rt::k(K + 13 /* pointed */))? } else { rt::k(K + 6 /*  */).clone() }])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w35 = v_found.clone();
    let u35 = rt::unpack(&w35, 2)?;
    v_work = u35[0].clone();
    v_thing = u35[1].clone();
    v_job = { let o36 = rt::get(&rt::g(n::G_SERVICE_JOB_NAMES), &V::tuple(vec![v_thing.clone(), v_work.clone()]))?; if rt::truthy(&o36) { o36 } else { rt::strip(&rt::add(&rt::add(&v_thing, rt::k(K + 7 /*   */))?, &v_work)?)? } };
    return Ok(V::tuple({ let mut l37: Vec<V> = Vec::new();
    for x38 in rt::iter(&rt::g(n::G_SERVICE_POOL))? {
    let v_pool = x38;
    l37.push(rt::method(&v_pool, "format", &[], &[("job", v_job.clone())])?);
    }
l37 }));
}
static SIG__service_route: rt::Sig = rt::Sig { name: "_service_route", params: &["line", "ctx"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about somewhere out in the world, not "in food" or "in a new job".
///
/// A named place is the surest sign, and the understanding engine already says when a line
/// carries one; a travel line without a name ("the best beach near me") is the other way in, and
/// "near me" is the one phrase that makes a line local on its own.
pub fn _about_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_ctx = a[1].clone();
    if rt::truthy(&rt::get(&v_ctx, rt::k(K + 14 /* places */))?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::get(&v_ctx, rt::k(K + 15 /* travel */))?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WORTH_VISITING), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NEAR_ME), "search", &[v_line.clone()], &[])?)));
}
static SIG__about_a_place: rt::Sig = rt::Sig { name: "_about_a_place", params: &["line", "ctx"], positional: 2, vararg: false, kwarg: false };

/// The phrase the person picked out of the place: "beaches" from "the best beach in cornwall".
///
/// PICK_POOL names it back to them ("Reviews beat anything I could say about beaches"), so the
/// pool has a {thing} slot and every route that returns it has to fill that slot - a line said
/// with "{thing}" still in it is worse than the shrug it replaced.
pub fn _the_picked_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_phrase = V::Undef;
    v_found = rt::k(K + 6 /*  */).clone();
    'l40: for x39 in rt::iter(&rt::g(n::G_PICKED_IN_A_PLACE))? {
        v_phrase = x39;
        if rt::le(&V::int(rt::len(&v_phrase)?), &V::int(rt::len(&v_found)?))? {
            continue 'l40;
        }
        if rt::truthy(&self::_names_one_of(&[v_line.clone(), V::tuple(vec![v_phrase.clone()])])?) {
            v_found = v_phrase.clone();
        }
    }
    if (rt::eq_str(&v_found, "thing to do") || rt::eq_str(&v_found, "things to do")) {
        return Ok(rt::k(K + 17 /* things to do */).clone());
    }
    return Ok(v_found.clone());
}
static SIG__the_picked_thing: rt::Sig = rt::Sig { name: "_the_picked_thing", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Something to do, eat or stay in somewhere: the picks are the reviews' job, not the bot's.
pub fn _pick_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_ctx = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_where = V::Undef;
    if (!rt::truthy(&self::_has(&[v_line.clone(), rt::g(n::G_PICK_ASKS)])?) && !rt::truthy(&rt::method(&rt::g(n::G_WORTH_VISITING), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::g(n::G_NOT_A_PICK)])?) || !rt::truthy(&self::_about_a_place(&[v_line.clone(), v_ctx.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WORTH_VISITING), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_IN_A_PLACE), "search", &[v_line.clone()], &[])?)) {
        v_thing = self::_the_picked_thing(&[v_line.clone()])?;
        if !rt::truthy(&v_thing) {
            return Ok(rt::g(n::G_PICK_ANYWHERE_POOL));
        }
        return Ok(V::tuple({ let mut l41: Vec<V> = Vec::new();
        for x42 in rt::iter(&rt::g(n::G_PICK_POOL))? {
        let v_pool = x42;
        l41.push(rt::method(&v_pool, "format", &[], &[("thing", v_thing.clone())])?);
        }
l41 }));
    }
    v_where = rt::method(&rt::g(n::G_IN_A_PLACE), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_where) {
        return Ok(V::None);
    }
    v_thing = self::_the_picked_thing(&[rt::slice(&v_line, &V::None, &rt::method(&v_where, "start", &[], &[])?, &V::None)?])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    return Ok(V::tuple({ let mut l43: Vec<V> = Vec::new();
    for x44 in rt::iter(&rt::g(n::G_PICK_POOL))? {
    let v_pool = x44;
    l43.push(rt::method(&v_pool, "format", &[], &[("thing", v_thing.clone())])?);
    }
l43 }));
}
static SIG__pick_route: rt::Sig = rt::Sig { name: "_pick_route", params: &["line", "ctx"], positional: 2, vararg: false, kwarg: false };

pub fn _how_many_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_ctx = a[1].clone();
    if !(rt::truthy(&rt::method(&rt::g(n::G_MATERIAL_ASK), "search", &[v_line.clone()], &[])?) && rt::truthy(&self::_names_one_of(&[v_line.clone(), rt::g(n::G_MATERIALS)])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 18 /* (?<![a-z])how (?:many|much)(?![a-z]) */).clone(), v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_HOW_MANY_POOL));
}
static SIG__how_many_route: rt::Sig = rt::Sig { name: "_how_many_route", params: &["line", "ctx"], positional: 2, vararg: false, kwarg: false };

pub fn _place_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_ctx = a[1].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_PLACE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_LOOKUP), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_has(&[v_line.clone(), rt::g(n::G_CONTACT_ASKS)])?) {
        return Ok(rt::g(n::G_PLACE_POOL));
    }
    if !rt::truthy(&self::_has(&[v_line.clone(), rt::g(n::G_WHERE_ASKS)])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_names_one_of(&[v_line.clone(), rt::g(n::G_PLACE_NOUNS)])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_PLACE_POOL));
}
static SIG__place_route: rt::Sig = rt::Sig { name: "_place_route", params: &["line", "ctx"], positional: 2, vararg: false, kwarg: false };

/// How to get somewhere, and how far it is: the journey is the map app's to measure.
pub fn _route_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_ctx = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_travel = V::Undef;
    if rt::truthy(&self::_has(&[v_line.clone(), rt::g(n::G_NOT_A_JOURNEY)])?) {
        return Ok(V::None);
    }
    v_words = self::_words(&[v_line.clone()])?;
    v_travel = V::Bool(rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_TRAVEL_WORDS)], &[])?)?);
    if rt::truthy(&rt::method(&rt::g(n::G_ROUTE_ASKS), "search", &[v_line.clone()], &[])?) {
        if !(rt::truthy(&v_travel) || rt::truthy(&rt::get(&v_ctx, rt::k(K + 14 /* places */))?)) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_TAKE_TO_ASKS), "search", &[v_line.clone()], &[])?) && !(rt::truthy(&rt::get(&v_ctx, rt::k(K + 14 /* places */))?) || rt::truthy(&self::_names_one_of(&[v_line.clone(), rt::g(n::G_GOES_TO)])?))) {
            return Ok(V::None);
        }
        return Ok(rt::g(n::G_PLACE_ROUTE_POOL));
    }
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::g(n::G_GET_TO_ASKS)])?) && (rt::truthy(&v_travel) || rt::truthy(&rt::get(&v_ctx, rt::k(K + 14 /* places */))?))) {
        return Ok(rt::g(n::G_PLACE_ROUTE_POOL));
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 19 /* (?<![a-z])from\\b[^.!?]{1,40}\\bto(?![a-z]) */).clone(), v_line.clone()], &[])?) && rt::truthy(&v_travel) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 20 /* how (?:do|can|should|would) (?:i|you|we) */).clone(), v_line.clone()], &[])?)) {
        return Ok(rt::g(n::G_PLACE_ROUTE_POOL));
    }
    return Ok(V::None);
}
static SIG__route_route: rt::Sig = rt::Sig { name: "_route_route", params: &["line", "ctx"], positional: 2, vararg: false, kwarg: false };

/// A chemist that has to be open now, or near, or on a day the usual one shuts.
pub fn _open_chemist_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_ctx = a[1].clone();
    if (!rt::truthy(&self::_has(&[v_line.clone(), rt::g(n::G_CHEMISTS)])?) || !rt::truthy(&rt::method(&rt::g(n::G_OPEN_CHEMIST_HOURS), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 21).clone(), v_line.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 22 /* (?<![a-z])(?:open|closes|close|shut|late|tonight)(?![a-z]) */).clone(), v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_OPEN_CHEMIST_POOL));
}
static SIG__open_chemist_route: rt::Sig = rt::Sig { name: "_open_chemist_route", params: &["line", "ctx"], positional: 2, vararg: false, kwarg: false };

pub fn _who_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_ctx = a[1].clone();
    let mut v_words = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G_WHO_FACT), "search", &[v_line.clone()], &[])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::g(n::G_ABOUT_THE_BOT)])?)) {
        return Ok(V::None);
    }
    v_words = self::_words(&[v_line.clone()])?;
    if rt::meets(&v_words, &rt::g(n::G_OWN_PERSON))? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 23).clone(), v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_WHO_POOL));
}
static SIG__who_route: rt::Sig = rt::Sig { name: "_who_route", params: &["line", "ctx"], positional: 2, vararg: false, kwarg: false };

/// When the sea turns, which is a table for one beach and one day.
///
/// High and low water move by up to an hour a day and by minutes between two beaches a few miles
/// apart, so nothing here can hold the clock time, and a guess would send somebody onto a
/// causeway or off a slipway at the wrong moment. The route names the table that has it.
pub fn _tide_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_ctx = a[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_TIDE_ASK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TIDE_WHY), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_TIDE_POOL));
}
static SIG__tide_route: rt::Sig = rt::Sig { name: "_tide_route", params: &["line", "ctx"], positional: 2, vararg: false, kwarg: false };

pub fn _figure_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_ctx = a[1].clone();
    if (!rt::truthy(&rt::method(&rt::g(n::G_FIGURE_ASKS), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SETTING_ASKS), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_METHOD_ASKS), "search", &[v_line.clone()], &[])?) || rt::truthy(&self::_has(&[rt::add(&rt::add(rt::k(K + 7 /*   */), &v_line)?, rt::k(K + 7 /*   */))?, rt::g(n::G_POLICY_WORDS)])?)) {
        return Ok(V::None);
    }
    if rt::meets(&self::_words(&[v_line.clone()])?, &rt::g(n::G_OWN_PERSON))? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 24).clone(), v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_FIGURE_POOL));
}
static SIG__figure_route: rt::Sig = rt::Sig { name: "_figure_route", params: &["line", "ctx"], positional: 2, vararg: false, kwarg: false };

/// A record the bot does not hold: the page that keeps the list, not today's news.
pub fn _record_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_ctx = a[1].clone();
    if !rt::truthy(&rt::get(&v_ctx, rt::k(K + 25 /* settled */))?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_RECORD_ASKS), "search", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_RECORD_ASKED), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::meets(&self::_words(&[v_line.clone()])?, &rt::g(n::G_OWN_PERSON))? || rt::truthy(&rt::method(&rt::g(n::G_SETTING_ASKS), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_METHOD_ASKS), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 26).clone(), v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_has(&[rt::add(&rt::add(rt::k(K + 7 /*   */), &v_line)?, rt::k(K + 7 /*   */))?, rt::k(K + 27).clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_has(&[rt::add(&rt::add(rt::k(K + 7 /*   */), &v_line)?, rt::k(K + 7 /*   */))?, rt::k(K + 28).clone()])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_RECORD_POOL));
}
static SIG__record_route: rt::Sig = rt::Sig { name: "_record_route", params: &["line", "ctx"], positional: 2, vararg: false, kwarg: false };

/// The parts of the reading the readers use, from what the understanding engine says.
pub fn _the_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_places = V::Undef;
    let mut v_entity = V::Undef;
    let mut v_pointed = V::Undef;
    let mut v_ref = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_travel = V::Undef;
    let mut v_settled = V::Undef;
    if !rt::truthy(&v_understood) {
        return Ok({ let mut d45 = rt::Dict::default();
rt::dict_put(&mut d45, rt::k(K + 14 /* places */).clone(), rt::b(B::set, &[], &[])?)?;
rt::dict_put(&mut d45, rt::k(K + 15 /* travel */).clone(), V::Bool(false))?;
rt::dict_put(&mut d45, rt::k(K + 13 /* pointed */).clone(), rt::k(K + 6 /*  */).clone())?;
rt::dict_put(&mut d45, rt::k(K + 25 /* settled */).clone(), V::Bool(false))?;
V::dict(d45) });
    }
    v_places = rt::b(B::set, &[], &[])?;
    'l48: for x46 in rt::iter(&{ let o47 = rt::get(&v_understood, rt::k(K + 30 /* entities */))?; if rt::truthy(&o47) { o47 } else { rt::k(K + 29).clone() } })? {
        v_entity = x46;
        if (rt::isa(&v_entity, &[B::dict]) && rt::eq_str(&rt::get(&v_entity, rt::k(K + 32 /* type */))?, "place") && rt::truthy(&rt::get(&v_entity, rt::k(K + 33 /* text */))?)) {
            let _ = rt::method(&v_places, "add", &[rt::index(&v_entity, rt::k(K + 33 /* text */))?], &[])?;
        }
    }
    v_pointed = rt::k(K + 6 /*  */).clone();
    v_ref = rt::get(&v_understood, rt::k(K + 34 /* ref */))?;
    if rt::isa(&v_ref, &[B::dict]) {
        'l50: for x49 in rt::iter(rt::k(K + 35))? {
            v_key = x49;
            v_value = rt::get(&v_ref, &v_key)?;
            if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::strip(&v_value)?)) {
                v_pointed = rt::strip(&v_value)?;
                break 'l50;
            }
        }
    }
    v_topics = rt::b(B::set, &[{ let o51 = rt::get(&v_understood, rt::k(K + 36 /* topics */))?; if rt::truthy(&o51) { o51 } else { rt::k(K + 29).clone() } }], &[])?;
    if rt::truthy(&rt::get(&v_understood, rt::k(K + 37 /* topic */))?) {
        let _ = rt::method(&v_topics, "add", &[rt::index(&v_understood, rt::k(K + 37 /* topic */))?], &[])?;
    }
    v_travel = V::Bool(rt::meets(&v_topics, &rt::b(B::set, &[rt::g(n::G_TRAVEL_TOPICS)], &[])?)?);
    v_settled = V::Bool(rt::is(&rt::get(&v_understood, rt::k(K + 38 /* over_time */))?, &V::Bool(false)));
    return Ok({ let mut d52 = rt::Dict::default();
rt::dict_put(&mut d52, rt::k(K + 14 /* places */).clone(), v_places.clone())?;
rt::dict_put(&mut d52, rt::k(K + 15 /* travel */).clone(), v_travel.clone())?;
rt::dict_put(&mut d52, rt::k(K + 13 /* pointed */).clone(), v_pointed.clone())?;
rt::dict_put(&mut d52, rt::k(K + 25 /* settled */).clone(), v_settled.clone())?;
V::dict(d52) });
}
static SIG__the_reading: rt::Sig = rt::Sig { name: "_the_reading", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The pool for a form or a page that threw the person's work away, or None.
///
/// Public because a line like this is a *statement* - "my online application didnt save" has no
/// question in it - so it never reaches `for_the_ask`: the chain has already offered the lost-ask
/// and sympathy pools by then. The composer asks this one question first, and it answers for
/// every wording of a form that ate the work, not just this one.
pub fn the_wrecked_form_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if (!rt::truthy(&v_line) || rt::truthy(&self::_has(&[v_line.clone(), rt::g(n::G_NOT_A_WRECKED_FORM)])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_FILLING_IT_IN), "search", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_LOST_THE_WORK), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_THE_BARE_FORMS), "search", &[v_line.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_ON_A_SCREEN), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAVING_FAILED), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BACK_TO_START), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THE_WORK_ITSELF), "search", &[v_line.clone()], &[])?))) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_WRECKED_POOL));
}
static SIG_the_wrecked_form_reply: rt::Sig = rt::Sig { name: "the_wrecked_form_reply", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The pool of honest routes for this ask, or None when none of them beats the hedge.
///
/// `clean` is the line as typed and `repaired` the same line with its chat-speak put right, the
/// convention every reader in the composer follows: the typed line is read first, and the
/// repaired one only catches what a slip hid.
pub fn for_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_ctx = V::Undef;
    let mut v_line = V::Undef;
    let mut v_reader = V::Undef;
    let mut v_found = V::Undef;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    v_ctx = self::_the_reading(&[v_understood.clone()])?;
    'l55: for x53 in rt::iter(&V::tuple(vec![v_clean.clone(), { let o54 = v_repaired.clone(); if rt::truthy(&o54) { o54 } else { rt::k(K + 6 /*  */).clone() } }]))? {
        v_line = x53;
        if (!rt::truthy(&v_line) || !rt::truthy(&rt::strip(&v_line)?)) {
            continue 'l55;
        }
        'l57: for x56 in rt::iter(&rt::g(n::G_READERS))? {
            v_reader = x56;
            v_found = rt::call(&v_reader.clone(), &[v_line.clone(), v_ctx.clone()], &[])?;
            if rt::truthy(&v_found) {
                return Ok(v_found.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG_for_the_ask: rt::Sig = rt::Sig { name: "for_the_ask", params: &["clean", "repaired", "understood"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__has, rt::def(&SIG__has, vec![], self::_has));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__names_one_of, rt::def(&SIG__names_one_of, vec![], self::_names_one_of));
    rt::gset(n::G_OWN_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 39))?], &[])?);
    rt::gset(n::G_NOBODY_NAMED, rt::b(B::frozenset, &[rt::split(rt::k(K + 40))?], &[])?);
    rt::gset(n::G_ABOUT_THE_BOT, rt::k(K + 41).clone());
    rt::gset(n::G_CONTACT_ASKS, rt::k(K + 42).clone());
    rt::gset(n::G_WHERE_ASKS, rt::k(K + 43).clone());
    rt::gset(n::G_PLACE_NOUNS, rt::k(K + 44).clone());
    rt::gset(n::G_NOT_A_PLACE, rt::pattern(rt::k(K + 45), &V::Int(0))?);
    rt::gset(n::G_NOT_A_LOOKUP, rt::pattern(rt::k(K + 46), &V::Int(0))?);
    rt::gset(n::G_PLACE_POOL, rt::k(K + 47).clone());
    rt::gset(n::G_TRAVEL_WORDS, rt::k(K + 48).clone());
    rt::gset(n::G_GET_TO_ASKS, rt::k(K + 49).clone());
    rt::gset(n::G_ROUTE_ASKS, rt::pattern(rt::k(K + 50), &V::Int(0))?);
    rt::gset(n::G_NOT_A_JOURNEY, rt::k(K + 51).clone());
    rt::gset(n::G_TAKE_TO_ASKS, rt::pattern(rt::k(K + 52 /* (?<![a-z])how long does it take to(?![a-z]) */), &V::Int(0))?);
    rt::gset(n::G_GOES_TO, rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_PLACE_NOUNS, "PLACE_NOUNS")?], &[])?, rt::k(K + 53))?);
    rt::gset(n::G_PLACE_ROUTE_POOL, rt::k(K + 54).clone());
    rt::gset(n::G_TRADES, rt::k(K + 55).clone());
    rt::gset(n::G_HIRING, rt::k(K + 56).clone());
    rt::gset(n::G_NOT_A_TRADE, rt::k(K + 57).clone());
    rt::gset(n::G_NOT_A_HIRE, rt::k(K + 58).clone());
    rt::gset(n::G_OWN_PROFESSIONAL, rt::pattern(&rt::add(&rt::add(rt::k(K + 59 /* (?<![a-z])my\\s+(?:[a-z]+\\s+){0,2}(?: */), &rt::method(rt::k(K + 60 /* | */), "join", &[rt::g_checked(n::G_TRADES, "TRADES")?], &[])?)?, rt::k(K + 61 /* )(?![a-z]) */))?, &V::Int(0))?);
    rt::gset(n::G_QUOTING_TRADES, rt::k(K + 62).clone());
    rt::gset(n::G_TRADE_POOL, rt::k(K + 63).clone());
    rt::gset(n::G_PROFESSIONAL_POOL, rt::k(K + 64).clone());
    rt::gset(n::G_PICKED_IN_A_PLACE, rt::k(K + 65).clone());
    rt::gset(n::G_PICK_ASKS, rt::k(K + 66).clone());
    rt::gset(n::G_NOT_A_PICK, rt::k(K + 67).clone());
    rt::gset(n::G_IN_A_PLACE, rt::pattern(rt::k(K + 68), &V::Int(0))?);
    rt::gset(n::G_NEAR_ME, rt::pattern(rt::k(K + 69 /* (?<![a-z])(?:near|around|round|by) (?:me|us|here)(?![a-z]) */), &V::Int(0))?);
    rt::gset(n::G_PICK_POOL, rt::k(K + 70).clone());
    rt::gset(n::G_PICK_ANYWHERE_POOL, rt::k(K + 71).clone());
    rt::gset(n::G_WORTH_VISITING, rt::pattern(rt::k(K + 72), &V::Int(0))?);
    rt::gset(n::G_WHO_FACT, rt::pattern(rt::k(K + 73), &V::Int(0))?);
    rt::gset(n::G_WHO_POOL, rt::k(K + 74).clone());
    rt::gset(n::G_FIGURE_ASKS, rt::pattern(rt::k(K + 75), &V::Int(0))?);
    rt::gset(n::G_SETTING_ASKS, rt::pattern(rt::k(K + 76), &V::Int(0))?);
    rt::gset(n::G_METHOD_ASKS, rt::pattern(rt::k(K + 77), &V::Int(0))?);
    rt::gset(n::G_POLICY_WORDS, rt::k(K + 78).clone());
    rt::gset(n::G_FIGURE_POOL, rt::k(K + 79).clone());
    rt::gset(n::G_MATERIALS, rt::k(K + 80).clone());
    rt::gset(n::G_MATERIAL_ASK, rt::pattern(rt::k(K + 81), &V::Int(0))?);
    rt::gset(n::G_HOW_MANY_POOL, rt::k(K + 82).clone());
    rt::gset(n::G_BUY_ASK, rt::pattern(rt::k(K + 83), &V::Int(0))?);
    rt::gset(n::G_BUY_THING, rt::pattern(rt::k(K + 84), &V::Int(0))?);
    rt::gset(n::G_BUY_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 85))?], &[])?);
    rt::gset(n::G_BUY_TAIL_PHRASES, rt::k(K + 86).clone());
    rt::gset(n::G_BUY_THING_STOPS, rt::pattern(rt::k(K + 87), &V::Int(0))?);
    rt::gset(n::G_BUY_NOT, rt::k(K + 88).clone());
    rt::gset(n::G_BUY_NOT_THINGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 89))?], &[])?);
    rt::gset(n::G_BUY_NOT_PEOPLE, rt::k(K + 90).clone());
    rt::gset(n::G_BUY_NOT_THE_THING, rt::k(K + 91).clone());
    rt::gset(n::G_SERVICE_WORK, rt::k(K + 92).clone());
    rt::gset(n::G_SERVICE_PHRASES, rt::k(K + 93).clone());
    rt::gset(n::G_SERVICE_NOUNS, rt::k(K + 94).clone());
    rt::gset(n::G_SERVICE_JOB_NAMES, rt::k(K + 95).clone());
    rt::gset(n::G_SERVICE_POOL, rt::k(K + 96).clone());
    rt::gset(n::G_SERVICE_ASK, rt::pattern(rt::k(K + 97), &V::Int(0))?);
    rt::gset(n::G_SERVICE_THING, rt::pattern(rt::k(K + 98), &V::Int(0))?);
    rt::gset(n::G_SERVICE_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 99))?], &[])?);
    rt::gset(n::G_SERVICE_NOT_HEALTH, rt::b(B::frozenset, &[rt::split(rt::k(K + 100))?], &[])?);
    rt::gset(n::G_SERVICE_STOPS, rt::b(B::frozenset, &[rt::split(rt::k(K + 101))?], &[])?);
    rt::gset(n::G_BUY_POOL, rt::k(K + 102).clone());
    rt::gset(n::G__the_trade, rt::def(&SIG__the_trade, vec![], self::_the_trade));
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G__trade_route, rt::def(&SIG__trade_route, vec![], self::_trade_route));
    rt::gset(n::G__buy_route, rt::def(&SIG__buy_route, vec![], self::_buy_route));
    rt::gset(n::G__the_service, rt::def(&SIG__the_service, vec![V::Undef, rt::k(K + 6 /*  */).clone()], self::_the_service));
    rt::gset(n::G__service_route, rt::def(&SIG__service_route, vec![], self::_service_route));
    rt::gset(n::G__about_a_place, rt::def(&SIG__about_a_place, vec![], self::_about_a_place));
    rt::gset(n::G__the_picked_thing, rt::def(&SIG__the_picked_thing, vec![], self::_the_picked_thing));
    rt::gset(n::G__pick_route, rt::def(&SIG__pick_route, vec![], self::_pick_route));
    rt::gset(n::G__how_many_route, rt::def(&SIG__how_many_route, vec![], self::_how_many_route));
    rt::gset(n::G__place_route, rt::def(&SIG__place_route, vec![], self::_place_route));
    rt::gset(n::G__route_route, rt::def(&SIG__route_route, vec![], self::_route_route));
    rt::gset(n::G_OPEN_CHEMIST_HOURS, rt::pattern(rt::k(K + 103), &V::Int(0))?);
    rt::gset(n::G_CHEMISTS, rt::k(K + 104).clone());
    rt::gset(n::G_OPEN_CHEMIST_POOL, rt::k(K + 105).clone());
    rt::gset(n::G__open_chemist_route, rt::def(&SIG__open_chemist_route, vec![], self::_open_chemist_route));
    rt::gset(n::G__who_route, rt::def(&SIG__who_route, vec![], self::_who_route));
    rt::gset(n::G__tide_route, rt::def(&SIG__tide_route, vec![], self::_tide_route));
    rt::gset(n::G__figure_route, rt::def(&SIG__figure_route, vec![], self::_figure_route));
    rt::gset(n::G_RECORD_ASKS, rt::pattern(rt::k(K + 106), &V::Int(0))?);
    rt::gset(n::G_RECORD_ASKED, rt::pattern(rt::k(K + 107), &V::Int(0))?);
    rt::gset(n::G_RECORD_POOL, rt::k(K + 108).clone());
    rt::gset(n::G__record_route, rt::def(&SIG__record_route, vec![], self::_record_route));
    rt::gset(n::G_TRAVEL_TOPICS, rt::k(K + 109).clone());
    rt::gset(n::G__the_reading, rt::def(&SIG__the_reading, vec![], self::_the_reading));
    rt::gset(n::G_TIDE_ASK, rt::pattern(rt::k(K + 110), &V::Int(0))?);
    rt::gset(n::G_TIDE_WHY, rt::pattern(rt::k(K + 111), &V::Int(0))?);
    rt::gset(n::G_TIDE_POOL, rt::k(K + 112).clone());
    rt::gset(n::G_FILLING_IT_IN, rt::pattern(rt::k(K + 113), &V::Int(0))?);
    rt::gset(n::G_SAVING_FAILED, rt::pattern(rt::k(K + 114), &V::Int(0))?);
    rt::gset(n::G_LOST_THE_WORK, rt::pattern(rt::k(K + 115), &V::Int(0))?);
    rt::gset(n::G_ON_A_SCREEN, rt::pattern(rt::k(K + 116), &V::Int(0))?);
    rt::gset(n::G_THE_WORK_ITSELF, rt::pattern(rt::k(K + 117), &V::Int(0))?);
    rt::gset(n::G_BACK_TO_START, rt::pattern(rt::k(K + 118), &V::Int(0))?);
    rt::gset(n::G_THE_BARE_FORMS, rt::pattern(rt::k(K + 119), &V::Int(0))?);
    rt::gset(n::G_NOT_A_WRECKED_FORM, rt::k(K + 120).clone());
    rt::gset(n::G_WRECKED_POOL, rt::k(K + 121).clone());
    rt::gset(n::G_the_wrecked_form_reply, rt::def(&SIG_the_wrecked_form_reply, vec![], self::the_wrecked_form_reply));
    rt::gset(n::G_READERS, V::tuple(vec![rt::g(n::G__trade_route), rt::g(n::G__service_route), rt::g(n::G__buy_route), rt::g(n::G__pick_route), rt::g(n::G__how_many_route), rt::g(n::G__place_route), rt::g(n::G__route_route), rt::g(n::G__who_route), rt::g(n::G__tide_route), rt::g(n::G__figure_route), rt::g(n::G__record_route), rt::g(n::G__open_chemist_route)]));
    rt::gset(n::G_for_the_ask, rt::def(&SIG_for_the_ask, vec![V::Undef, rt::k(K + 6 /*  */).clone(), V::None], self::for_the_ask));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
