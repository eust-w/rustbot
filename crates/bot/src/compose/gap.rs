//! Generated from `bot/compose/gap.py` by tools/py2rs.py.
//!
//! What the bot knows about the kind of question, when it does not know the answer.
//!
//! `findout.py` reads the asks whose answer lives in one named place - today's hours, the queue, a
//! status, a form, something near the person - and says the place. It reads them from the thing in
//! the line ("the tip", "my council", "near me"), so it can only answer where a thing is named.
//!
//! The everyday asks that carry no such thing got the plain hedge instead:
//!
//!     **User:** What does a structural engineer cost?
//!     **Bot:** I'm not sure about that one, sorry - I'd rather not guess. A quick search online
//!     will get you a solid answer.
//!
//!     **User:** How many people live in Sheffield?
//!     **Bot:** No number for that here, sorry, and I'd rather not invent one. The Wikipedia page
//!     or the official site will have it.
//!
//! A pointer is not a reply (STYLE.md, "Not knowing, honestly"): the bot does know what that kind
//! of question turns on - a job is quoted rather than priced off a list, a population figure moves
//! with the year and the boundary drawn round it - and that half is worth saying before the place
//! that settles the rest. So this module reads the kind of ask from its shape and answers with the
//! two halves in order: what decides it, then where the rest is.
//!
//! Nothing here is a fact about the world. Not one line holds a price, a date, a figure or a name,
//! so nothing can be invented and nothing goes stale. A line that is not one of these kinds gets
//! None and keeps whatever the composer had, and a kind is skipped when the shape is not the
//! question ("how much paracetamol can i take" is a dose, not a price).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 34;
const K: u32 = 4433;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6279;
    pub const G_A_MOVING: u32 = 6280;
    pub const G_MOVING_LINES: u32 = 6281;
    pub const G_A_PRICE: u32 = 6282;
    pub const G_NAME_ONLY_ASK: u32 = 6283;
    pub const G_NOT_A_PRICE: u32 = 6284;
    pub const G_A_REPEATED_SPEND: u32 = 6285;
    pub const G_A_LONGER_SPAN: u32 = 6286;
    pub const G_ASKS_A_COST: u32 = 6287;
    pub const G_AN_AMOUNT_ALREADY: u32 = 6288;
    pub const G_A_COUNT_IN_A_SPAN: u32 = 6289;
    pub const G_A_EVERY_SPAN: u32 = 6290;
    pub const G_COUNT_WORDS: u32 = 6291;
    pub const G_A_YEAR: u32 = 6292;
    pub const G_EXAMPLE: u32 = 6293;
    pub const G_times_a_year: u32 = 6294;
    pub const G_sum_lines: u32 = 6295;
    pub const G_a_sum_through_the_year: u32 = 6296;
    pub const G_PRICE_LINES: u32 = 6297;
    pub const G_A_RATE: u32 = 6298;
    pub const G_RATE_LINES: u32 = 6299;
    pub const G_A_WORTH: u32 = 6300;
    pub const G_A_REPAIR_OR_BUY: u32 = 6301;
    pub const G_A_BROKEN_THING: u32 = 6302;
    pub const G_not_about_one_owned_thing: u32 = 6303;
    pub const G_WORTH_LINES: u32 = 6304;
    pub const G_A_CHOICE: u32 = 6305;
    pub const G_CHOICE_LINES: u32 = 6306;
    pub const G_A_DISTANCE: u32 = 6307;
    pub const G_DISTANCE_LINES: u32 = 6308;
    pub const G_A_DURATION: u32 = 6309;
    pub const G_BARE_DURATION: u32 = 6310;
    pub const G_A_QUEUE: u32 = 6311;
    pub const G_NOT_A_QUEUE: u32 = 6312;
    pub const G_DURATION_LINES: u32 = 6313;
    pub const G_A_LOAD: u32 = 6314;
    pub const G_LOAD_LINES: u32 = 6315;
    pub const G_A_FIT: u32 = 6316;
    pub const G_FIT_LINES: u32 = 6317;
    pub const G_A_RULE: u32 = 6318;
    pub const G_NOT_A_RULE: u32 = 6319;
    pub const G_A_DO_I_NEED: u32 = 6320;
    pub const G_A_RULE_SUBJECT: u32 = 6321;
    pub const G_not_a_bare_procedure: u32 = 6322;
    pub const G_not_a_rule: u32 = 6323;
    pub const G_RULE_LINES: u32 = 6324;
    pub const G_A_STAT: u32 = 6325;
    pub const G_STAT_LINES: u32 = 6326;
    pub const G_A_HOWTO: u32 = 6327;
    pub const G_A_TROUBLE: u32 = 6328;
    pub const G_A_PROCESS: u32 = 6329;
    pub const G_A_HOWTO_HAS_A_SHAPE: u32 = 6330;
    pub const G_NOT_A_HOWTO: u32 = 6331;
    pub const G_NOT_A_HOW_TO: u32 = 6332;
    pub const G_HOWTO_LINES: u32 = 6333;
    pub const G_A_RECORD: u32 = 6334;
    pub const G_NOT_A_RECORD: u32 = 6335;
    pub const G_A_LOOSE_KIND_WORD: u32 = 6336;
    pub const G_THEIR_OWN_PAPER: u32 = 6337;
    pub const G_A_NAMED_DOCUMENT: u32 = 6338;
    pub const G__not_a_record: u32 = 6339;
    pub const G_RECORD_LINES: u32 = 6340;
    pub const G_NOT_HERE: u32 = 6341;
    pub const G_ASKS_SOMETHING: u32 = 6342;
    pub const G_KINDS: u32 = 6343;
    pub const G_A_POINTER: u32 = 6344;
    pub const G_names_only_a_page: u32 = 6345;
    pub const G_THE_PAPER_ITSELF: u32 = 6346;
    pub const G_names_the_paper: u32 = 6347;
    pub const G_reads: u32 = 6348;
    pub const G_pool: u32 = 6349;
    pub const G_A_NEED_TO: u32 = 6350;
    pub const G_NEED_TO_LINES: u32 = 6351;
    pub const G_PROCEDURE_SHAPES: u32 = 6352;
    pub const G_A_WORRY_ASK: u32 = 6353;
    pub const G_WORRY_LINES: u32 = 6354;
    pub const G_WORRY_SHAPES: u32 = 6355;
}


/// The count of a repeated spend in a year, and the span it was said in, or (None, None).
pub fn times_a_year(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_said = V::Undef;
    let mut v_span = V::Undef;
    let mut v_count = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_COST), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 0).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AN_AMOUNT_ALREADY), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 0).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_LONGER_SPAN), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 0).clone());
    }
    v_found = rt::method(&rt::g(n::G_A_COUNT_IN_A_SPAN), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        v_plain = rt::method(&rt::g(n::G_A_EVERY_SPAN), "search", &[v_clean.clone()], &[])?;
        if !rt::truthy(&v_plain) {
            return Ok(rt::k(K + 0).clone());
        }
        return Ok(V::tuple(vec![rt::index(&rt::g(n::G_A_YEAR), &rt::lower(&rt::method(&v_plain, "group", &[V::Int(1)], &[])?)?)?, rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&v_plain, "group", &[V::Int(0)], &[])?)?], &[])?]));
    }
    let p1_0 = rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?;
    let p1_1 = rt::lower(&rt::method(&v_found, "group", &[V::Int(2)], &[])?)?;
    v_said = p1_0;
    v_span = p1_1;
    v_count = if rt::truthy(&rt::method(&v_said, "isdigit", &[], &[])?) { rt::b(B::int, &[v_said.clone()], &[])? } else { rt::get(&rt::g(n::G_COUNT_WORDS), &v_said)? };
    if !rt::truthy(&v_count) {
        return Ok(rt::k(K + 0).clone());
    }
    return Ok(V::tuple(vec![rt::mul(&v_count, &rt::index(&rt::g(n::G_A_YEAR), &v_span)?)?, rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?], &[])?]));
}
static SIG_times_a_year: rt::Sig = rt::Sig { name: "times_a_year", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The lines for a repeated spend asked for by the year, or None.
pub fn sum_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_times = V::Undef;
    let mut v_said = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_written = V::Undef;
    let w2 = self::times_a_year(&[v_clean.clone()])?;
    let u2 = rt::unpack(&w2, 2)?;
    v_times = u2[0].clone();
    v_said = u2[1].clone();
    if !rt::truthy(&v_times) {
        return Ok(V::None);
    }
    v_figure = rt::mul(&v_times, &rt::g(n::G_EXAMPLE))?;
    v_written = rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    return Ok(V::tuple(vec![rt::method(rt::k(K + 2), "format", &[], &[("w", v_written.clone()), ("n", v_times.clone()), ("fig", v_figure.clone())])?, rt::method(rt::k(K + 3), "format", &[], &[("w", v_written.clone()), ("n", v_times.clone()), ("fig", v_figure.clone())])?]));
}
static SIG_sum_lines: rt::Sig = rt::Sig { name: "sum_lines", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line adds up a repeated spend over a longer span, which is not a quote.
pub fn a_sum_through_the_year(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::index(&self::times_a_year(&[v_clean.clone()])?, &V::Int(0))?)));
}
static SIG_a_sum_through_the_year: rt::Sig = rt::Sig { name: "a_sum_through_the_year", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when a "worth it" line is not about a thing that is repaired or replaced.
///
/// The shape is the guard the other kinds take. It reads the line, not the conversation: a line
/// that names neither the repair nor the thing going wrong is a question about a work, a place,
/// a course or a person, and the precept about the cost of putting it right does not fit it.
pub fn not_about_one_owned_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G_A_REPAIR_OR_BUY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_BROKEN_THING), "search", &[v_clean.clone()], &[])?))));
}
static SIG_not_about_one_owned_thing: rt::Sig = rt::Sig { name: "not_about_one_owned_thing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the wait is not somebody else's queue: a bare follow-up, a body, a pan.
pub fn NOT_A_QUEUE(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_BARE_DURATION), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 4).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_QUEUE), "search", &[v_text.clone()], &[])?)));
}
static SIG_NOT_A_QUEUE: rt::Sig = rt::Sig { name: "NOT_A_QUEUE", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a "do i need to" line names nothing a rule is about.
///
/// The rest of `A_RULE` stands on its own: "am i allowed", "is it legal" and "what are my
/// rights" are about rules whichever thing follows them. Only the "do i need" / "do i have to"
/// shapes are the everyday yes-or-no about a procedure, and they need the subject of a rule in
/// the same line before the precept about the wording in force is the right thing to say.
pub fn not_a_bare_procedure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_DO_I_NEED), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_RULE_SUBJECT), "search", &[v_clean.clone()], &[])?))));
}
static SIG_not_a_bare_procedure: rt::Sig = rt::Sig { name: "not_a_bare_procedure", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Both guards for the rule kind: the board game, and the bare procedure.
pub fn not_a_rule(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok({ let o3 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NOT_A_RULE), "search", &[v_clean.clone()], &[])?)); if rt::truthy(&o3) { o3 } else { self::not_a_bare_procedure(&[v_clean.clone()])? } });
}
static SIG_not_a_rule: rt::Sig = rt::Sig { name: "not_a_rule", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the steps above do not fit the ask: a feeling, a person, or no trouble in it.
pub fn NOT_A_HOW_TO(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_NOT_A_HOWTO), "search", &[v_text.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_A_HOWTO_HAS_A_SHAPE), "search", &[v_text.clone()], &[])?))));
}
static SIG_NOT_A_HOW_TO: rt::Sig = rt::Sig { name: "NOT_A_HOW_TO", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when this line is not about the entry itself, so the record kind stands down.
///
/// The kinds' guards answer the same way: true means "not mine", and the next kind is read.
pub fn _not_a_record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_RECORD), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_NAMED_DOCUMENT), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN_PAPER), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_LOOSE_KIND_WORD), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_record: rt::Sig = rt::Sig { name: "_not_a_record", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when a reply is a shrug with a search box or a page named as where to look.
///
/// Not the same test as `fallback.is_a_hedge`: the live notes ("Prices move too fast for me to
/// know. A quick look at the seller's own site") are the composer's own answer to a price ask
/// rather than a hedge, and they are the same pointer to the person reading them. The greeting
/// module asks both, so a line that already answers keeps its turn.
pub fn names_only_a_page(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o4 = v_reply.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 5 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G_A_POINTER), "search", &[v_said.clone()], &[])?))));
}
static SIG_names_only_a_page: rt::Sig = rt::Sig { name: "names_only_a_page", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the reply already says the person's own paper is where the answer is.
pub fn names_the_paper(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o5 = v_reply.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 5 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G_THE_PAPER_ITSELF), "search", &[v_said.clone()], &[])?))));
}
static SIG_names_the_paper: rt::Sig = rt::Sig { name: "names_the_paper", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The kind of question this is, and the lines for it, or (None, None).
///
/// Kept public so a test reads the same shapes the reply is built from: a test that re-wrote
/// them would only be testing itself.
pub fn reads(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_guard = V::Undef;
    let mut v_guards = V::Undef;
    v_clean = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 5 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::truthy(&rt::method(&rt::g(n::G_NOT_HERE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 0).clone());
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_ASKS_SOMETHING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NAME_ONLY_ASK), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 0).clone());
    }
    'l8: for x7 in rt::iter(&rt::add(&rt::add(&rt::g(n::G_WORRY_SHAPES), &rt::g(n::G_KINDS))?, &rt::g(n::G_PROCEDURE_SHAPES))?)? {
        let w9 = x7;
        let u9 = rt::unpack(&w9, 4)?;
        v_kind = u9[0].clone();
        v_pattern = u9[1].clone();
        v_lines = u9[2].clone();
        v_guard = u9[3].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) {
            if rt::truthy(&v_guard) {
                v_guards = if rt::isa(&v_guard, &[B::tuple]) { v_guard.clone() } else { V::tuple(vec![v_guard.clone()]) };
                if { let mut r10 = false;
                'g10: for x11 in rt::iter(&v_guards)? {
                let v_g = x11;
                if rt::truthy(&if rt::truthy(&rt::b(B::callable, &[v_g.clone()], &[])?) { rt::call(&v_g.clone(), &[v_clean.clone()], &[])? } else { rt::method(&v_g, "search", &[v_clean.clone()], &[])? }) { r10 = true; break 'g10; }
                }
r10 } {
                    continue 'l8;
                }
            }
            return Ok(V::tuple(vec![v_kind.clone(), v_lines.clone()]));
        }
    }
    return Ok(rt::k(K + 0).clone());
}
static SIG_reads: rt::Sig = rt::Sig { name: "reads", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The lines for a gap the bot can still say something useful about, or None.
///
/// The shape is the one `findout.pool` returns, so the caller picks among them the usual way and
/// the last line the bot said is not said again.
pub fn pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_summed = V::Undef;
    v_summed = self::sum_lines(&[v_clean.clone()])?;
    if rt::truthy(&v_summed) {
        return Ok(v_summed.clone());
    }
    return Ok(rt::index(&self::reads(&[v_clean.clone()])?, &V::Int(1))?);
}
static SIG_pool: rt::Sig = rt::Sig { name: "pool", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_MOVING, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_MOVING_LINES, rt::k(K + 7).clone());
    rt::gset(n::G_A_PRICE, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_NAME_ONLY_ASK, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_NOT_A_PRICE, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G_A_REPEATED_SPEND, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_A_LONGER_SPAN, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_ASKS_A_COST, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_AN_AMOUNT_ALREADY, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_A_COUNT_IN_A_SPAN, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_A_EVERY_SPAN, rt::pattern(rt::k(K + 16 /* \\b(?:every|each)\\s+(day|week|month)\\b */), &V::Int(2))?);
    rt::gset(n::G_COUNT_WORDS, rt::k(K + 17).clone());
    rt::gset(n::G_A_YEAR, rt::k(K + 18).clone());
    rt::gset(n::G_EXAMPLE, V::Int(5));
    rt::gset(n::G_times_a_year, rt::def(&SIG_times_a_year, vec![], self::times_a_year));
    rt::gset(n::G_sum_lines, rt::def(&SIG_sum_lines, vec![], self::sum_lines));
    rt::gset(n::G_a_sum_through_the_year, rt::def(&SIG_a_sum_through_the_year, vec![], self::a_sum_through_the_year));
    rt::gset(n::G_PRICE_LINES, rt::k(K + 19).clone());
    rt::gset(n::G_A_RATE, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G_RATE_LINES, rt::k(K + 21).clone());
    rt::gset(n::G_A_WORTH, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G_A_REPAIR_OR_BUY, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G_A_BROKEN_THING, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G_not_about_one_owned_thing, rt::def(&SIG_not_about_one_owned_thing, vec![], self::not_about_one_owned_thing));
    rt::gset(n::G_WORTH_LINES, rt::k(K + 25).clone());
    rt::gset(n::G_A_CHOICE, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G_CHOICE_LINES, rt::k(K + 27).clone());
    rt::gset(n::G_A_DISTANCE, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G_DISTANCE_LINES, rt::k(K + 29).clone());
    rt::gset(n::G_A_DURATION, rt::pattern(rt::k(K + 30), &V::Int(2))?);
    rt::gset(n::G_BARE_DURATION, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_A_QUEUE, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_NOT_A_QUEUE, rt::def(&SIG_NOT_A_QUEUE, vec![], self::NOT_A_QUEUE));
    rt::gset(n::G_DURATION_LINES, rt::k(K + 33).clone());
    rt::gset(n::G_A_LOAD, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_LOAD_LINES, rt::k(K + 35).clone());
    rt::gset(n::G_A_FIT, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_FIT_LINES, rt::k(K + 37).clone());
    rt::gset(n::G_A_RULE, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G_NOT_A_RULE, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_A_DO_I_NEED, rt::pattern(rt::k(K + 40), &V::Int(2))?);
    rt::gset(n::G_A_RULE_SUBJECT, rt::pattern(rt::k(K + 41), &V::Int(2))?);
    rt::gset(n::G_not_a_bare_procedure, rt::def(&SIG_not_a_bare_procedure, vec![], self::not_a_bare_procedure));
    rt::gset(n::G_not_a_rule, rt::def(&SIG_not_a_rule, vec![], self::not_a_rule));
    rt::gset(n::G_RULE_LINES, rt::k(K + 42).clone());
    rt::gset(n::G_A_STAT, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G_STAT_LINES, rt::k(K + 44).clone());
    rt::gset(n::G_A_HOWTO, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G_A_TROUBLE, rt::pattern(rt::k(K + 46), &V::Int(2))?);
    rt::gset(n::G_A_PROCESS, rt::pattern(rt::k(K + 47), &V::Int(2))?);
    rt::gset(n::G_A_HOWTO_HAS_A_SHAPE, rt::pattern(&rt::add(&rt::add(&rt::getattr(&rt::g_checked(n::G_A_TROUBLE, "A_TROUBLE")?, "pattern")?, rt::k(K + 48 /* | */))?, &rt::getattr(&rt::g_checked(n::G_A_PROCESS, "A_PROCESS")?, "pattern")?)?, &V::Int(2))?);
    rt::gset(n::G_NOT_A_HOWTO, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G_NOT_A_HOW_TO, rt::def(&SIG_NOT_A_HOW_TO, vec![], self::NOT_A_HOW_TO));
    rt::gset(n::G_HOWTO_LINES, rt::k(K + 50).clone());
    rt::gset(n::G_A_RECORD, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G_NOT_A_RECORD, rt::pattern(rt::k(K + 52), &V::Int(2))?);
    rt::gset(n::G_A_LOOSE_KIND_WORD, rt::pattern(rt::k(K + 53), &V::Int(2))?);
    rt::gset(n::G_THEIR_OWN_PAPER, rt::pattern(rt::k(K + 54 /* \\b(?:my|our|his|her|their|your|yours|ours|theirs)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_NAMED_DOCUMENT, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G__not_a_record, rt::def(&SIG__not_a_record, vec![], self::_not_a_record));
    rt::gset(n::G_RECORD_LINES, rt::k(K + 56).clone());
    rt::gset(n::G_NOT_HERE, rt::pattern(rt::k(K + 57), &V::Int(2))?);
    rt::gset(n::G_ASKS_SOMETHING, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G_KINDS, V::tuple(vec![V::tuple(vec![rt::k(K + 59 /* choice */).clone(), rt::g_checked(n::G_A_CHOICE, "A_CHOICE")?, rt::g_checked(n::G_CHOICE_LINES, "CHOICE_LINES")?, V::None]), V::tuple(vec![rt::k(K + 60 /* howto */).clone(), rt::g_checked(n::G_A_HOWTO, "A_HOWTO")?, rt::g_checked(n::G_HOWTO_LINES, "HOWTO_LINES")?, rt::g(n::G_NOT_A_HOW_TO)]), V::tuple(vec![rt::k(K + 61 /* worth */).clone(), rt::g_checked(n::G_A_WORTH, "A_WORTH")?, rt::g_checked(n::G_WORTH_LINES, "WORTH_LINES")?, rt::g(n::G_not_about_one_owned_thing)]), V::tuple(vec![rt::k(K + 62 /* distance */).clone(), rt::g_checked(n::G_A_DISTANCE, "A_DISTANCE")?, rt::g_checked(n::G_DISTANCE_LINES, "DISTANCE_LINES")?, V::None]), V::tuple(vec![rt::k(K + 63 /* load */).clone(), rt::g_checked(n::G_A_LOAD, "A_LOAD")?, rt::g_checked(n::G_LOAD_LINES, "LOAD_LINES")?, V::None]), V::tuple(vec![rt::k(K + 64 /* fit */).clone(), rt::g_checked(n::G_A_FIT, "A_FIT")?, rt::g_checked(n::G_FIT_LINES, "FIT_LINES")?, V::None]), V::tuple(vec![rt::k(K + 65 /* rule */).clone(), rt::g_checked(n::G_A_RULE, "A_RULE")?, rt::g_checked(n::G_RULE_LINES, "RULE_LINES")?, rt::g(n::G_not_a_rule)]), V::tuple(vec![rt::k(K + 66 /* figure */).clone(), rt::g_checked(n::G_A_STAT, "A_STAT")?, rt::g_checked(n::G_STAT_LINES, "STAT_LINES")?, V::None]), V::tuple(vec![rt::k(K + 67 /* moving */).clone(), rt::g_checked(n::G_A_MOVING, "A_MOVING")?, rt::g_checked(n::G_MOVING_LINES, "MOVING_LINES")?, V::None]), V::tuple(vec![rt::k(K + 68 /* rate */).clone(), rt::g_checked(n::G_A_RATE, "A_RATE")?, rt::g_checked(n::G_RATE_LINES, "RATE_LINES")?, V::None]), V::tuple(vec![rt::k(K + 69 /* price */).clone(), rt::g_checked(n::G_A_PRICE, "A_PRICE")?, rt::g_checked(n::G_PRICE_LINES, "PRICE_LINES")?, V::tuple(vec![rt::g_checked(n::G_NOT_A_PRICE, "NOT_A_PRICE")?, rt::g(n::G_a_sum_through_the_year)])]), V::tuple(vec![rt::k(K + 70 /* duration */).clone(), rt::g_checked(n::G_A_DURATION, "A_DURATION")?, rt::g_checked(n::G_DURATION_LINES, "DURATION_LINES")?, rt::g(n::G_NOT_A_QUEUE)]), V::tuple(vec![rt::k(K + 71 /* record */).clone(), rt::g_checked(n::G_A_RECORD, "A_RECORD")?, rt::g_checked(n::G_RECORD_LINES, "RECORD_LINES")?, rt::g(n::G__not_a_record)])]));
    rt::gset(n::G_A_POINTER, rt::pattern(rt::k(K + 72), &V::Int(2))?);
    rt::gset(n::G_names_only_a_page, rt::def(&SIG_names_only_a_page, vec![], self::names_only_a_page));
    rt::gset(n::G_THE_PAPER_ITSELF, rt::pattern(rt::k(K + 73), &V::Int(2))?);
    rt::gset(n::G_names_the_paper, rt::def(&SIG_names_the_paper, vec![], self::names_the_paper));
    rt::gset(n::G_reads, rt::def(&SIG_reads, vec![], self::reads));
    rt::gset(n::G_pool, rt::def(&SIG_pool, vec![V::Undef, V::None], self::pool));
    rt::gset(n::G_A_NEED_TO, rt::pattern(rt::k(K + 74 /* \\bdo (?:i|we) need (?:to |a |an )\\b */), &V::Int(2))?);
    rt::gset(n::G_NEED_TO_LINES, rt::k(K + 75).clone());
    rt::gset(n::G_PROCEDURE_SHAPES, V::tuple(vec![V::tuple(vec![rt::k(K + 76 /* needto */).clone(), rt::g_checked(n::G_A_NEED_TO, "A_NEED_TO")?, rt::g_checked(n::G_NEED_TO_LINES, "NEED_TO_LINES")?, V::None])]));
    rt::gset(n::G_A_WORRY_ASK, rt::pattern(rt::k(K + 77), &V::Int(2))?);
    rt::gset(n::G_WORRY_LINES, rt::k(K + 78).clone());
    rt::gset(n::G_WORRY_SHAPES, V::tuple(vec![V::tuple(vec![rt::k(K + 79 /* worried */).clone(), rt::g_checked(n::G_A_WORRY_ASK, "A_WORRY_ASK")?, rt::g_checked(n::G_WORRY_LINES, "WORRY_LINES")?, V::None])]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
