//! Generated from `bot/modules/a_shock_at_a_bill.py` by tools/py2rs.py.
//!
//! A body ending said at a bill is a figure of speech, and the bill is the question.
//!
//! Thirteen lines typed on `6f5447f3b`, and every one of them got an answer about the wrong subject:
//!
//!     i nearly died when i saw the bill           -> the bereavement team card: "say the account
//!                                                    holder has died and they close the account"
//!     i nearly fell over when i saw the bill      -> the falls review
//!     i nearly had a heart attack at the bill      -> the dizzy-spell card
//!     my heart stopped when i saw the bill        -> "That's something only they can see"
//!     i couldnt breathe when i saw the bill      -> "Got it. Is there anything you'd like a hand with?"
//!     i opened the statement and nearly cried     -> "How did that go, overall?"
//!     i read the invoice and nearly died         -> "Annoying. Is it every time, or only now and then?"
//!     i saw the bill                              -> "Nice one. How did the rest of it go?"
//!     i opened the bill                           -> "Good to hear. What was the best bit?"
//!
//! The knowledge base has no card for "a bill shocked me", so each of those lines reached whichever
//! card owned the *ending* - a death, a fall, a faint, a choking - or a greeting pool that cheered at
//! it. The person is asking about the bill.
//!
//! So the module answers one subject and nothing else: a body ending and a **bill, statement or
//! invoice** said of each other. Three orders count, and each has its own reason:
//!
//! * the ending, then the page - "i nearly died when i saw the bill". The page has to come after the
//!   ending, so `i nearly died` on its own stays with loss and grief, and `the bill nearly killed me`
//!   stays with the cards below.
//! * the page, then the ending - "i read the invoice and nearly died", "the bill took my breath away".
//!   A page verb has to sit in front of the document, so `i paid the bill and nearly died on the
//!   motorway` is left to the safety module: there the person was not reading.
//! * the page in hand and nothing else - "i saw the bill", "i opened the bill". A line that is only
//!   somebody holding a bill is asking about the bill.
//!
//! A bill that has not come is answered for what it is (confirm the address, note the date and who
//! you spoke to, and what to look for when it lands); a bill that came with a figure is not asked
//! "how much?" back. The answer is the page-check a friend gives: what it says you are charged for,
//! the dates it covers, the reference, ask for the breakdown in writing, keep a copy. A card that
//! knows the bill itself keeps its turn, and the module stands down for it: when the line names a kind
//! of bill (council tax, energy, water, gas) and the knowledge base's own reply names that kind in its
//! opening sentence, the card read the bill - the band and the discounts, the tariff and the standing
//! charge - and the general page-check is the lesser answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 423;
const K: u32 = 66245;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32371;
    pub const G_PRIORITY: u32 = 32372;
    pub const G_A_BODY_ENDING: u32 = 32373;
    pub const G_A_SHOCK_AT_A_PAGE: u32 = 32374;
    pub const G_A_DOCUMENT: u32 = 32375;
    pub const G__NOT_YET: u32 = 32376;
    pub const G_A_PAGE_VERB: u32 = 32377;
    pub const G__ONLY_THE_PAGE: u32 = 32378;
    pub const G__a_complaint_added_after_the_ending: u32 = 32379;
    pub const G__ALSO_A_COMPLAINT: u32 = 32380;
    pub const G__A_WENT_OUT_COLD: u32 = 32381;
    pub const G__A_STATE_OF_A_BODY: u32 = 32382;
    pub const G__A_BODY_WORD: u32 = 32383;
    pub const G__A_SYMPTOM: u32 = 32384;
    pub const G__the_page_in_hand: u32 = 32385;
    pub const G__the_ending_and_the_page: u32 = 32386;
    pub const G__BILL_LINES: u32 = 32387;
    pub const G__WITHOUT_A_FIGURE: u32 = 32388;
    pub const G__BEFORE_IT_COMES: u32 = 32389;
    pub const G__A_FIGURE: u32 = 32390;
    pub const G__pick: u32 = 32391;
    pub const G__A_ACCOUNT_WORD: u32 = 32392;
    pub const G__A_WORD_ABOUT_ANY_BILL: u32 = 32393;
    pub const G_A_BILL_WITH_ITS_OWN_CARD: u32 = 32394;
    pub const G__A_WORD_BEFORE_A_KIND: u32 = 32395;
    pub const G__A_SOMEBODY_ELSE: u32 = 32396;
    pub const G__the_ending_is_somebody_elses: u32 = 32397;
    pub const G__a_kind_word_in_front_of_the_page: u32 = 32398;
    pub const G__a_bill_of_another_kind: u32 = 32399;
    pub const G_A_MONEY_PROBLEM: u32 = 32400;
    pub const G_TAKES_AS_IT_COMES: u32 = 32401;
    pub const G__ask_for_what_is_missing: u32 = 32402;
    pub const G_A_MONEY_IN_THE_ANSWER: u32 = 32403;
    pub const G__a_money_problem_in_the_line: u32 = 32404;
    pub const G_respond: u32 = 32405;
}


/// True when a real complaint is said after the figure of speech, which is the answer needed.
///
/// "i nearly died when i saw the bill" is about the bill, but "i nearly fainted when i saw the bill
/// and now i feel sick" and "... and my knee hurts" have two subjects, and the person's own body
/// is the one to answer: those lines belong to the faint card and the sore-knee card. The words
/// are the shared symptom list the composer already keeps (`bot/compose/fallback_data.py`), read
/// only after the ending, so the ending's own words ("my heart sank", "couldnt breathe") are not
/// the complaint.
pub fn _a_complaint_added_after_the_ending(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_after = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } })?)?], &[])?;
    v_said = rt::method(&rt::g(n::G_A_BODY_ENDING), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_tail = rt::slice(&v_line, &rt::method(&v_said, "end", &[], &[])?, &V::None, &V::None)?;
    v_after = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 2 /* [a-z']+ */).clone(), v_tail.clone()], &[])?], &[])?;
    if rt::meets(&v_after, &rt::bit_or(&rt::g(n::G__A_SYMPTOM), &rt::g(n::G__ALSO_A_COMPLAINT))?)? {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_WENT_OUT_COLD), "search", &[v_tail.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::meets(&v_after, &rt::g(n::G__A_BODY_WORD))? && rt::truthy(&rt::method(&rt::g(n::G__A_STATE_OF_A_BODY), "search", &[v_tail.clone()], &[])?))));
}
static SIG__a_complaint_added_after_the_ending: rt::Sig = rt::Sig { name: "_a_complaint_added_after_the_ending", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is only somebody holding or looking at a bill, statement or invoice.
pub fn _the_page_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__ONLY_THE_PAGE), "match", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__NOT_YET), "search", &[v_line.clone()], &[])?))));
}
static SIG__the_page_in_hand: rt::Sig = rt::Sig { name: "_the_page_in_hand", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when a body ending and a document are said of each other.
///
/// Two orders count, and each one has its own reason:
/// * the ending, then the page - "i nearly died when i saw the bill". This is the shape that
///   reached a bereavement card, a falls review and a dizzy spell.
/// * the page, then the ending - "i read the invoice and nearly died", "the bill took my breath
///   away". A page verb has to sit in front of the document, so "i paid the bill and nearly died
///   on the motorway" is left to the loss and safety modules: there the person was not reading.
pub fn _the_ending_and_the_page(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_page = V::Undef;
    let mut v_said = V::Undef;
    let mut v_after = V::Undef;
    let mut v_document = V::Undef;
    let mut v_before = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } })?], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_the_page_in_hand(&[v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__NOT_YET), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_DOCUMENT), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_BODY_ENDING), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_page = rt::method(&rt::g(n::G_A_SHOCK_AT_A_PAGE), "search", &[v_line.clone()], &[])?;
    if rt::truthy(&v_page) {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_DOCUMENT), "search", &[v_line.clone()], &[])?)));
    }
    v_said = rt::method(&rt::g(n::G_A_BODY_ENDING), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_after = rt::method(&rt::g(n::G_A_DOCUMENT), "search", &[v_line.clone(), rt::method(&v_said, "end", &[], &[])?], &[])?;
    if rt::truthy(&v_after) {
        return Ok(V::Bool(true));
    }
    v_document = rt::method(&rt::g(n::G_A_DOCUMENT), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_document) {
        return Ok(V::Bool(false));
    }
    v_before = rt::slice(&v_line, &V::None, &rt::method(&v_document, "start", &[], &[])?, &V::None)?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_PAGE_VERB), "search", &[rt::slice(&v_before, &V::Int(-24), &V::None, &V::None)?], &[])?)));
}
static SIG__the_ending_and_the_page: rt::Sig = rt::Sig { name: "_the_ending_and_the_page", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Two wordings, so a second bill ask does not repeat the first reply word for word.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_line = V::Undef;
    let r3: Result<(), rt::Exc> = 't3: {
        v_last = rt::str(&{ let o4 = rt::tr!('t3, rt::get(&rt::tr!('t3, rt::index(&{ let o6 = rt::tr!('t3, rt::get(&{ let o8 = v_memory.clone(); if rt::truthy(&o8) { o8 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* turns */))); if rt::truthy(&o6) { o6 } else { V::list(vec![V::dict(rt::Dict::default())]) } }, &V::Int(-1))), rt::k(K + 4 /* bot */))); if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } });
        Ok(())
    };
    if let Err(e3) = r3 {
        if e3.is(&[rt::Kind::AttributeError, rt::Kind::IndexError, rt::Kind::TypeError]) {
            v_last = rt::k(K + 1 /*  */).clone();
        } else
        {
        return Err(e3);
        }
    }
    'l10: for x9 in rt::iter(&v_lines)? {
        v_line = x9;
        if !rt::eq(&v_line, &v_last) {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::index(&v_lines, &V::Int(0))?);
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["lines", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the body ending is said of another person, whose news is the thing to answer.
pub fn _the_ending_is_somebody_elses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } })?)?], &[])?;
    v_said = rt::method(&rt::g(n::G_A_BODY_ENDING), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_SOMEBODY_ELSE), "search", &[rt::slice(&v_line, &V::None, &rt::method(&v_said, "start", &[], &[])?, &V::None)?], &[])?)));
}
static SIG__the_ending_is_somebody_elses: rt::Sig = rt::Sig { name: "_the_ending_is_somebody_elses", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The kind word the person put in front of a bill/statement/invoice, or "".
pub fn _a_kind_word_in_front_of_the_page(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_document = V::Undef;
    let mut v_before = V::Undef;
    let mut v_word = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&{ let o12 = v_text.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } })?)?], &[])?;
    'l14: for x13 in rt::iter(&rt::method(&rt::g(n::G_A_DOCUMENT), "finditer", &[v_line.clone()], &[])?)? {
        v_document = x13;
        v_before = rt::b(B::re_findall, &[rt::k(K + 2 /* [a-z']+ */).clone(), rt::slice(&v_line, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_document, "start", &[], &[])?, &V::Int(40))?], &[])?, &rt::method(&v_document, "start", &[], &[])?, &V::None)?], &[])?;
        'l16: for x15 in rt::iter(&rt::b(B::reversed, &[v_before.clone()], &[])?)? {
            v_word = x15;
            if rt::contains(&rt::g(n::G__A_WORD_ABOUT_ANY_BILL), &v_word)? {
                continue 'l16;
            }
            if (rt::contains(&rt::g(n::G__A_WORD_BEFORE_A_KIND), &v_word)? || rt::contains(&rt::g(n::G__A_ACCOUNT_WORD), &v_word)?) {
                return Ok(rt::k(K + 1 /*  */).clone());
            }
            return Ok(v_word.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__a_kind_word_in_front_of_the_page: rt::Sig = rt::Sig { name: "_a_kind_word_in_front_of_the_page", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a kind of bill whose own card keeps the turn.
pub fn _a_bill_of_another_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&{ let o17 = v_text.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 1 /*  */).clone() } })?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&self::_a_kind_word_in_front_of_the_page(&[v_text.clone()])?) || { let mut r20 = false;
    'g20: for x21 in rt::iter(&rt::g(n::G_A_BILL_WITH_ITS_OWN_CARD))? {
    let v_kind = x21;
    if rt::contains(&v_low, &v_kind)? { r20 = true; break 'g20; }
    }
r20 })));
}
static SIG__a_bill_of_another_kind: rt::Sig = rt::Sig { name: "_a_bill_of_another_kind", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// This line, because the module read it whole: a body ending and a document after it.
///
/// Without this the knowledge base answers first on most of these lines, and its card is about
/// the *ending* - a bereavement team, a falls review, a dizzy spell. The claim is not a band: the
/// module proposes on many lines it has no business taking (any bill at all), so it says which of
/// its own proposals is this one, on the line in front of it.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&self::_the_ending_and_the_page(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_complaint_added_after_the_ending(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_the_ending_is_somebody_elses(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_money_problem_in_the_line(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_a_bill_of_another_kind(&[v_text.clone()])?)));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The page-check, asking for the thing the line has not already said.
pub fn _ask_for_what_is_missing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said_the_figure = V::Undef;
    let mut v_lines = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&{ let o22 = v_text.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 1 /*  */).clone() } })?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_YET), "search", &[v_line.clone()], &[])?) {
        return Ok(self::_pick(&[rt::g(n::G__BEFORE_IT_COMES), v_memory.clone()])?);
    }
    v_said_the_figure = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE), "search", &[v_line.clone()], &[])?));
    v_lines = if rt::truthy(&v_said_the_figure) { rt::g(n::G__WITHOUT_A_FIGURE) } else { rt::g(n::G__BILL_LINES) };
    return Ok(self::_pick(&[v_lines.clone(), v_memory.clone()])?);
}
static SIG__ask_for_what_is_missing: rt::Sig = rt::Sig { name: "_ask_for_what_is_missing", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a money trouble *and* the knowledge base answers about the money.
///
/// Both halves are needed. The line alone is not enough: "i nearly fell over when i saw the bill,
/// its been overcharged" names a money trouble, and the only card behind it is the falls review
/// (the knowledge base read the ending), where the page-check is the better answer. The knowledge
/// base's own answer alone is not enough either: for "i nearly died when i saw the bill" it is the
/// bereavement team, which is the misreading this module exists to fix.
pub fn _a_money_problem_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_MONEY_PROBLEM), "search", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o23 = v_text.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    let r24: Result<(), rt::Exc> = 't24: {
        let _ = rt::tr!('t24, rt::import_from(crate::modules::ID, "answers"));
        v_reply = rt::tr!('t24, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_text.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }], &[]));
        Ok(())
    };
    if let Err(e24) = r24 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool((rt::truthy(&v_reply) && rt::truthy(&rt::method(&rt::g(n::G_A_MONEY_IN_THE_ANSWER), "search", &[v_reply.clone()], &[])?))));
}
static SIG__a_money_problem_in_the_line: rt::Sig = rt::Sig { name: "_a_money_problem_in_the_line", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The bill's answer to a line that says a shock at a bill, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&self::_the_ending_and_the_page(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_complaint_added_after_the_ending(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_ending_is_somebody_elses(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_money_problem_in_the_line(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_bill_of_another_kind(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    let r26: Result<(), rt::Exc> = 't26: {
        return Ok(rt::tr!('t26, self::_ask_for_what_is_missing(&[{ let o28 = v_memory.clone(); if rt::truthy(&o28) { o28 } else { V::dict(rt::Dict::default()) } }, v_text.clone()])));
        Ok(())
    };
    if let Err(e26) = r26 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRIORITY, V::Int(1000));
    rt::gset(n::G_A_BODY_ENDING, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_A_SHOCK_AT_A_PAGE, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_A_DOCUMENT, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G__NOT_YET, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_A_PAGE_VERB, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G__ONLY_THE_PAGE, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G__a_complaint_added_after_the_ending, rt::def(&SIG__a_complaint_added_after_the_ending, vec![], self::_a_complaint_added_after_the_ending));
    rt::gset(n::G__ALSO_A_COMPLAINT, rt::b(B::frozenset, &[rt::k(K + 11).clone()], &[])?);
    rt::gset(n::G__A_WENT_OUT_COLD, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G__A_STATE_OF_A_BODY, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    let r29: Result<(), rt::Exc> = 't29: {
        rt::gset(n::G__A_BODY_WORD, rt::tr!('t29, rt::import_from(crate::compose::fallback_data::ID, "BODY_PARTS")));
        rt::gset(n::G__A_SYMPTOM, rt::tr!('t29, rt::import_from(crate::compose::fallback_data::ID, "SYMPTOM_WORDS")));
        Ok(())
    };
    if let Err(e29) = r29 {
        {
            rt::gset(n::G__A_BODY_WORD, rt::b(B::frozenset, &[rt::k(K + 14).clone()], &[])?);
            rt::gset(n::G__A_SYMPTOM, rt::b(B::frozenset, &[rt::k(K + 15).clone()], &[])?);
        }
    }
    rt::gset(n::G__the_page_in_hand, rt::def(&SIG__the_page_in_hand, vec![], self::_the_page_in_hand));
    rt::gset(n::G__the_ending_and_the_page, rt::def(&SIG__the_ending_and_the_page, vec![], self::_the_ending_and_the_page));
    rt::gset(n::G__BILL_LINES, rt::k(K + 16).clone());
    rt::gset(n::G__WITHOUT_A_FIGURE, rt::k(K + 17).clone());
    rt::gset(n::G__BEFORE_IT_COMES, rt::k(K + 18).clone());
    rt::gset(n::G__A_FIGURE, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![], self::_pick));
    rt::gset(n::G__A_ACCOUNT_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 20))?], &[])?);
    rt::gset(n::G__A_WORD_ABOUT_ANY_BILL, rt::b(B::frozenset, &[rt::split(rt::k(K + 21))?], &[])?);
    rt::gset(n::G_A_BILL_WITH_ITS_OWN_CARD, rt::k(K + 22).clone());
    rt::gset(n::G__A_WORD_BEFORE_A_KIND, rt::b(B::frozenset, &[rt::split(rt::k(K + 23))?], &[])?);
    rt::gset(n::G__A_SOMEBODY_ELSE, rt::pattern(rt::k(K + 24), &V::Int(0))?);
    rt::gset(n::G__the_ending_is_somebody_elses, rt::def(&SIG__the_ending_is_somebody_elses, vec![], self::_the_ending_is_somebody_elses));
    rt::gset(n::G__a_kind_word_in_front_of_the_page, rt::def(&SIG__a_kind_word_in_front_of_the_page, vec![], self::_a_kind_word_in_front_of_the_page));
    rt::gset(n::G__a_bill_of_another_kind, rt::def(&SIG__a_bill_of_another_kind, vec![], self::_a_bill_of_another_kind));
    rt::gset(n::G_A_MONEY_PROBLEM, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![V::Undef, V::None], self::TAKES_AS_IT_COMES));
    rt::gset(n::G__ask_for_what_is_missing, rt::def(&SIG__ask_for_what_is_missing, vec![], self::_ask_for_what_is_missing));
    rt::gset(n::G_A_MONEY_IN_THE_ANSWER, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G__a_money_problem_in_the_line, rt::def(&SIG__a_money_problem_in_the_line, vec![V::Undef, V::None], self::_a_money_problem_in_the_line));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![V::Undef, V::None], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
