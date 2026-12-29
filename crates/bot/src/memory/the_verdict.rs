//! Generated from `bot/memory/the_verdict.py` by tools/py2rs.py.
//!
//! Somebody with authority gave them a verdict, and the turn is the decision that follows it.
//!
//! "the plumber said the whole lot needs replacing" was answered "Got it - the plumber said the whole
//! lot needs replacing", "the doctor said to come back in a week" with "Got it. Is there anything
//! you'd like a hand with?", and the roofer's six weeks with the card for botched work. The line is
//! never the trouble: the person already knows the words, and what a friend adds is what to do with
//! them - a quote in writing, a second price, what to ask before agreeing, when to ring back.
//!
//! Four kinds, because the decision differs:
//!
//! * a trade who has priced or condemned a thing ("the plumber", "the garage", "the roofer") - the
//!   money and the second opinion, and the bot can say whether a figure is in the usual range;
//! * a clinician with a plan ("the doctor said to come back in a week", "the physio") - the wait and
//!   what to do inside it, and that ringing back sooner is allowed;
//! * an office with a rule ("the council", "the bank", "the school") - the reason in writing and the
//!   step their own process has next;
//! * a date or a visit ("it would take six weeks", "he will be here between 8 and 12") - the wait
//!   itself and the call to make when the day goes by, whoever said it.
//!
//! Everything here is a guard against taking a turn that is not this:
//!
//! * never a question. "the garage says it needs new discs, is 350 about right" names a trade and a
//!   verdict, and the card behind it answers the figure; asked with a question mark the turn is the
//!   question, so this passes;
//! * never an emergency. "the doctor said to go to A&E now" and "she said to ring 999" belong to the
//!   safety module, whatever else is in the line;
//! * never a clinician's verdict about somebody else ("my mum", "she", "his bloods"): a body that is
//!   not the person's own is safety's turn;
//! * never a no that names nobody ("they said no"): the pools that answer a refusal already do it
//!   better than a stock line about a trade;
//! * never the person's own words ("i said that", "my sister said i should go"): a verdict here is
//!   somebody with authority, not anybody who spoke.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 385;
const K: u32 = 64025;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 30535;
    pub const G_OTHERS: u32 = 30536;
    pub const G_SAID: u32 = 30537;
    pub const G_SELF_SAID: u32 = 30538;
    pub const G_YOU_SAID: u32 = 30539;
    pub const G_CARE: u32 = 30540;
    pub const G_TRADE: u32 = 30541;
    pub const G_OFFICE: u32 = 30542;
    pub const G_EMERGENCY: u32 = 30543;
    pub const G_ASKED: u32 = 30544;
    pub const G_A_TIME: u32 = 30545;
    pub const G_A_PLAN: u32 = 30546;
    pub const G_A_TREATMENT: u32 = 30547;
    pub const G_A_CHANGE: u32 = 30548;
    pub const G_ALL_CLEAR: u32 = 30549;
    pub const G_DONE: u32 = 30550;
    pub const G_PRAISE: u32 = 30551;
    pub const G_GOOD_NEWS: u32 = 30552;
    pub const G_MY_MAN: u32 = 30553;
    pub const G_TRADE_REPLIES: u32 = 30554;
    pub const G_CARE_REPLIES: u32 = 30555;
    pub const G_CARE_PLAN_REPLIES: u32 = 30556;
    pub const G_CARE_TREATMENT_REPLIES: u32 = 30557;
    pub const G_OFFICE_REPLIES: u32 = 30558;
    pub const G_WAITING_REPLIES: u32 = 30559;
    pub const G_A_SPAN: u32 = 30560;
    pub const G_A_WINDOW: u32 = 30561;
    pub const G_SPAN_REPLIES: u32 = 30562;
    pub const G_POOLS: u32 = 30563;
    pub const G__words: u32 = 30564;
    pub const G__the_subject: u32 = 30565;
    pub const G__the_pool: u32 = 30566;
    pub const G_PRONOUN: u32 = 30567;
    pub const G__last_party: u32 = 30568;
    pub const G__recent_bot_lines: u32 = 30569;
    pub const G__choose: u32 = 30570;
    pub const G_ABOUT_SOMEONE_ELSE: u32 = 30571;
    pub const G_CARER_REPLIES: u32 = 30572;
    pub const G_CARER_ON_THE_DAY_REPLIES: u32 = 30573;
    pub const G__CLEAR_WORDS: u32 = 30574;
    pub const G_CLEARED: u32 = 30575;
    pub const G_A_GOOD_SAID: u32 = 30576;
    pub const G_answer_for: u32 = 30577;
}


pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z0-9'&]+ */).clone(), rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words before the saying verb: the party is the one who spoke.
///
/// "the garage said it needs new discs" puts the party before the verb, and so does "my dentist
/// told me". The words after it are what was said, and a party word there is somebody else in
/// their words, not the speaker: "he says nobody at school likes him" is a boy talking about a
/// school, and reading `school` as the party gave it "Ask for it in writing, and ask what the next
/// step in their own process is" - office advice for a child who is being unkind to himself
/// (good-shelf on #9097).
pub fn _the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_head = V::Undef;
    v_head = rt::index(&rt::method(&rt::g(n::G_SAID), "split", &[v_clean.clone(), V::Int(1)], &[])?, &V::Int(0))?;
    return Ok(self::_words(&[v_head.clone()])?);
}
static SIG__the_subject: rt::Sig = rt::Sig { name: "_the_subject", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The pool for the party in the line, or None.
pub fn _the_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_named = V::Undef;
    let mut v_parties = V::Undef;
    let mut v_pool = V::Undef;
    v_named = rt::b(B::set, &[v_words.clone()], &[])?;
    'l3: for x2 in rt::iter(&rt::g(n::G_POOLS))? {
        let w4 = x2;
        let u4 = rt::unpack(&w4, 2)?;
        v_parties = u4[0].clone();
        v_pool = u4[1].clone();
        if rt::meets(&v_named, &v_parties)? {
            return Ok(v_pool.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_pool: rt::Sig = rt::Sig { name: "_the_pool", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The pool for the party named in the last turn or two, or None.
///
/// `game` is the memory dict: the turns are the person's and the bot's, and either can carry the
/// party ("my boiler keeps losing pressure" then "he said its two days").
pub fn _last_party(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_game = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    let mut v_pool = V::Undef;
    if !rt::isa(&v_game, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = V::list(vec![]);
    'l7: for x5 in rt::iter(&rt::slice(&{ let o6 = rt::get(&v_game, rt::k(K + 2 /* turns */))?; if rt::truthy(&o6) { o6 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x5;
        if rt::isa(&v_turn, &[B::dict]) {
            if rt::truthy(&rt::get(&v_turn, rt::k(K + 3 /* user */))?) {
                let _ = rt::method(&v_said, "append", &[rt::str(&rt::index(&v_turn, rt::k(K + 3 /* user */))?)], &[])?;
            }
        }
    }
    'l9: for x8 in rt::iter(&rt::b(B::reversed, &[v_said.clone()], &[])?)? {
        v_text = x8;
        v_pool = self::_the_pool(&[self::_words(&[v_text.clone()])?])?;
        if rt::is(&v_pool, &rt::g(n::G_TRADE_REPLIES)) {
            return Ok(v_pool.clone());
        }
    }
    return Ok(V::None);
}
static SIG__last_party: rt::Sig = rt::Sig { name: "_last_party", params: &["game"], positional: 1, vararg: false, kwarg: false };

/// The bot's last few replies, one lower-case string each.
pub fn _recent_bot_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_said = V::list(vec![]);
    if rt::isa(&v_memory, &[B::dict]) {
        'l12: for x10 in rt::iter(&rt::slice(&{ let o11 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o11) { o11 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
            v_turn = x10;
            if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 4 /* bot */))?)) {
                let _ = rt::method(&v_said, "append", &[rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&rt::index(&v_turn, rt::k(K + 4 /* bot */))?))?)?], &[])?], &[])?;
            }
        }
        if rt::truthy(&rt::get(&v_memory, rt::k(K + 4 /* bot */))?) {
            let _ = rt::method(&v_said, "append", &[rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&rt::index(&v_memory, rt::k(K + 4 /* bot */))?))?)?], &[])?], &[])?;
        }
    }
    return Ok(V::list({ let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&v_said)? {
    let v_line = x14;
    if !rt::truthy(&v_line) { continue; }
    l13.push(v_line.clone());
    }
l13 }));
}
static SIG__recent_bot_lines: rt::Sig = rt::Sig { name: "_recent_bot_lines", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The pool's line, avoiding the ones already said in this conversation.
pub fn _choose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_recent = V::Undef;
    let mut v_line = V::Undef;
    let mut v_head = V::Undef;
    v_recent = self::_recent_bot_lines(&[v_memory.clone()])?;
    'l16: for x15 in rt::iter(&v_pool)? {
        v_line = x15;
        v_head = rt::slice(&rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&v_line)?)?], &[])?, &V::None, &V::Int(40), &V::None)?;
        if !{ let mut r17 = false;
        'g17: for x18 in rt::iter(&v_recent)? {
        let v_said = x18;
        if rt::contains(&v_said, &v_head)? { r17 = true; break 'g17; }
        }
r17 } {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::index(&v_pool, &V::Int(0))?);
}
static SIG__choose: rt::Sig = rt::Sig { name: "_choose", params: &["pool", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply for a verdict reported back to the bot, or None.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_pool = V::Undef;
    v_clean = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o19 = v_text.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_clean) || !rt::truthy(&rt::method(&rt::g(n::G_SAID), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_EMERGENCY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SELF_SAID), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_YOU_SAID), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_DONE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ALL_CLEAR), "search", &[v_clean.clone()], &[])?)) && !rt::truthy(&rt::method(&rt::g(n::G_A_TIME), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PRAISE), "search", &[v_clean.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_A_TIME), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PLAN), "search", &[v_clean.clone()], &[])?))) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MY_MAN), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GOOD_NEWS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CLEARED), "search", &[v_clean.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_A_TIME), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PLAN), "search", &[v_clean.clone()], &[])?))) {
        return Ok(V::None);
    }
    v_words = self::_words(&[v_clean.clone()])?;
    v_pool = self::_the_pool(&[self::_the_subject(&[v_clean.clone()])?])?;
    if !rt::truthy(&v_pool) {
        if !rt::truthy(&rt::method(&rt::g(n::G_PRONOUN), "search", &[v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        v_pool = self::_last_party(&[v_memory.clone()])?;
        if !rt::truthy(&v_pool) {
            return Ok(V::None);
        }
    }
    if (rt::contains(&V::tuple(vec![rt::g(n::G_CARE_REPLIES), rt::g(n::G_OFFICE_REPLIES)]), &v_pool)? && rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_OTHERS))?) {
        if (rt::truthy(&rt::method(&rt::g(n::G_ABOUT_SOMEONE_ELSE), "search", &[v_clean.clone()], &[])?) && rt::is(&v_pool, &rt::g(n::G_OFFICE_REPLIES)) && !rt::truthy(&rt::method(&rt::g(n::G_A_GOOD_SAID), "search", &[v_clean.clone()], &[])?)) {
            if rt::truthy(&rt::method(&rt::g(n::G_A_TIME), "search", &[v_clean.clone()], &[])?) {
                return Ok(self::_choose(&[rt::g(n::G_CARER_ON_THE_DAY_REPLIES), v_memory.clone()])?);
            }
            return Ok(self::_choose(&[rt::g(n::G_CARER_REPLIES), v_memory.clone()])?);
        }
        return Ok(V::None);
    }
    if rt::is(&v_pool, &rt::g(n::G_CARE_REPLIES)) {
        if rt::truthy(&rt::method(&rt::g(n::G_A_TIME), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_choose(&[rt::g(n::G_CARE_REPLIES), v_memory.clone()])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_PLAN), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_choose(&[rt::g(n::G_CARE_PLAN_REPLIES), v_memory.clone()])?);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_TREATMENT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_CHANGE), "search", &[v_clean.clone()], &[])?)) {
            return Ok(self::_choose(&[rt::g(n::G_CARE_TREATMENT_REPLIES), v_memory.clone()])?);
        }
        return Ok(V::None);
    }
    if (!rt::is(&v_pool, &rt::g(n::G_CARE_REPLIES)) && rt::truthy(&rt::method(&rt::g(n::G_A_SPAN), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_WINDOW), "search", &[v_clean.clone()], &[])?)) {
        return Ok(self::_choose(&[rt::g(n::G_SPAN_REPLIES), v_memory.clone()])?);
    }
    if (!rt::is(&v_pool, &rt::g(n::G_CARE_REPLIES)) && rt::truthy(&rt::method(&rt::g(n::G_A_TIME), "search", &[v_clean.clone()], &[])?)) {
        return Ok(self::_choose(&[rt::g(n::G_WAITING_REPLIES), v_memory.clone()])?);
    }
    return Ok(self::_choose(&[v_pool.clone(), v_memory.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_OTHERS, rt::b(B::frozenset, &[rt::k(K + 6).clone()], &[])?);
    rt::gset(n::G_SAID, rt::pattern(rt::k(K + 7 /* \\b(?:said|says|say|told\\s+me|reckons|quoted|quotes)\\b */), &V::Int(0))?);
    rt::gset(n::G_SELF_SAID, rt::pattern(rt::k(K + 8 /* \\bi\\s+(?:said|say|says|told)\\b */), &V::Int(0))?);
    rt::gset(n::G_YOU_SAID, rt::pattern(rt::k(K + 9 /* \\byou\\s+(?:said|says|say|told\\s+me)\\b */), &V::Int(0))?);
    rt::gset(n::G_CARE, rt::b(B::frozenset, &[rt::k(K + 10).clone()], &[])?);
    rt::gset(n::G_TRADE, rt::b(B::frozenset, &[rt::k(K + 11).clone()], &[])?);
    rt::gset(n::G_OFFICE, rt::b(B::frozenset, &[rt::k(K + 12).clone()], &[])?);
    rt::gset(n::G_EMERGENCY, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_ASKED, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G_A_TIME, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G_A_PLAN, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G_A_TREATMENT, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G_A_CHANGE, rt::pattern(rt::k(K + 18), &V::Int(0))?);
    rt::gset(n::G_ALL_CLEAR, rt::pattern(rt::k(K + 19), &V::Int(0))?);
    rt::gset(n::G_DONE, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G_PRAISE, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G_GOOD_NEWS, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_MY_MAN, rt::pattern(rt::k(K + 23 /* \\b(?:my|our|her|his|their)\\s+(?:man|bloke|guy|fella|chap)\\b */), &V::Int(0))?);
    rt::gset(n::G_TRADE_REPLIES, rt::k(K + 24).clone());
    rt::gset(n::G_CARE_REPLIES, rt::k(K + 25).clone());
    rt::gset(n::G_CARE_PLAN_REPLIES, rt::k(K + 26).clone());
    rt::gset(n::G_CARE_TREATMENT_REPLIES, rt::k(K + 27).clone());
    rt::gset(n::G_OFFICE_REPLIES, rt::k(K + 28).clone());
    rt::gset(n::G_WAITING_REPLIES, rt::k(K + 29).clone());
    rt::gset(n::G_A_SPAN, rt::pattern(rt::k(K + 30), &V::Int(0))?);
    rt::gset(n::G_A_WINDOW, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_SPAN_REPLIES, rt::k(K + 32).clone());
    rt::gset(n::G_POOLS, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_CARE, "CARE")?, rt::g_checked(n::G_CARE_REPLIES, "CARE_REPLIES")?]), V::tuple(vec![rt::g_checked(n::G_TRADE, "TRADE")?, rt::g_checked(n::G_TRADE_REPLIES, "TRADE_REPLIES")?]), V::tuple(vec![rt::g_checked(n::G_OFFICE, "OFFICE")?, rt::g_checked(n::G_OFFICE_REPLIES, "OFFICE_REPLIES")?])]));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__the_subject, rt::def(&SIG__the_subject, vec![], self::_the_subject));
    rt::gset(n::G__the_pool, rt::def(&SIG__the_pool, vec![], self::_the_pool));
    rt::gset(n::G_PRONOUN, rt::pattern(rt::k(K + 33 /* \\b(?:he|she|him|her|they|them|his|their)\\b */), &V::Int(0))?);
    rt::gset(n::G__last_party, rt::def(&SIG__last_party, vec![], self::_last_party));
    rt::gset(n::G__recent_bot_lines, rt::def(&SIG__recent_bot_lines, vec![], self::_recent_bot_lines));
    rt::gset(n::G__choose, rt::def(&SIG__choose, vec![], self::_choose));
    rt::gset(n::G_ABOUT_SOMEONE_ELSE, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G_CARER_REPLIES, rt::k(K + 35).clone());
    rt::gset(n::G_CARER_ON_THE_DAY_REPLIES, rt::k(K + 36).clone());
    rt::gset(n::G__CLEAR_WORDS, rt::k(K + 37).clone());
    rt::gset(n::G_CLEARED, rt::pattern(&rt::add(&rt::add(rt::k(K + 38 /* \\b(?: */), &rt::g_checked(n::G__CLEAR_WORDS, "_CLEAR_WORDS")?)?, rt::k(K + 39 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_A_GOOD_SAID, rt::pattern(&rt::add(&rt::add(rt::k(K + 38 /* \\b(?: */), &rt::g_checked(n::G__CLEAR_WORDS, "_CLEAR_WORDS")?)?, rt::k(K + 40))?, &V::Int(0))?);
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
