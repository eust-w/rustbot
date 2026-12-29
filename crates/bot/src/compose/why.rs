//! Generated from `bot/compose/why.py` by tools/py2rs.py.
//!
//! The reason behind the answer just given: a bare "why" as a follow-up.
//!
//! "why", "why not" and "how come" carry no subject of their own, so nothing that matches words on
//! a line can take them: the knowledge base has no key to match, and the small-talk pools want a
//! mood, not a question. Main answered them with the search hedge - "I'd rather not guess, a quick
//! search online will get you a solid answer" - which throws away the turn just given and sends the
//! person off to look up something they already have half of.
//!
//! What a friend does with the nudge is say plainly that the reason is not something they can see
//! from here, and ask the one question that would narrow it. That is all this module says. It never
//! invents a cause: a confident wrong reason is worse than an honest short one (STYLE.md,
//! "Honest"), and the thing that would let the bot give a real reason is an entry
//! in the knowledge base, not a phrase put together here.
//!
//! Two things have to hold before it speaks. The line has to be the whole question, so a why with
//! words of its own ("why is my car overheating") goes to whatever can match those words. And the
//! turn above has to be an answer that made a claim: a condolence, an emergency line, a recall or
//! the bot's own shrug is not something to ask the reason for, so those keep whatever they would
//! have said. That is what the module's ANSWERED list is for.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 125;
const K: u32 = 9727;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10640;
    pub const G_pick: u32 = 10641;
    pub const G_again: u32 = 10642;
    pub const G_another: u32 = 10643;
    pub const G_BARE_WHY: u32 = 10644;
    pub const G_CAUSING_IT: u32 = 10645;
    pub const G_WRONG: u32 = 10646;
    pub const G_LIFE: u32 = 10647;
    pub const G__named_as_a_sentence: u32 = 10648;
    pub const G__reads_a_fault: u32 = 10649;
    pub const G_WHY_NOT: u32 = 10650;
    pub const G_THEIR_DECISION: u32 = 10651;
    pub const G_SAID_NO: u32 = 10652;
    pub const G__about_someone_elses_decision: u32 = 10653;
    pub const G_THEIR_SUGGESTION: u32 = 10654;
    pub const G_SUGGESTED_VERBS: u32 = 10655;
    pub const G__the_suggestion_was_theirs: u32 = 10656;
    pub const G_ANSWERED: u32 = 10657;
    pub const G_SUBSTANCE: u32 = 10658;
    pub const G_HEDGED: u32 = 10659;
    pub const G_WHY_ANSWERED: u32 = 10660;
    pub const G_WHY_BODY: u32 = 10661;
    pub const G_CAUSE: u32 = 10662;
    pub const G_STEP_VERBS: u32 = 10663;
    pub const G_SO_ADVICE: u32 = 10664;
    pub const G_DOSE: u32 = 10665;
    pub const G_AND_STEP: u32 = 10666;
    pub const G_AND_ADVICE: u32 = 10667;
    pub const G_NEGATIVE: u32 = 10668;
    pub const G_CONDITIONAL: u32 = 10669;
    pub const G_CONDITIONAL_SENTENCE: u32 = 10670;
    pub const G_INSTRUCTION: u32 = 10671;
    pub const G_PARTS: u32 = 10672;
    pub const G_SO_REASON: u32 = 10673;
    pub const G_LEADING_MARKER: u32 = 10674;
    pub const G_CLAIM_BEFORE_COLON: u32 = 10675;
    pub const G_CLAIM_SUBJECT: u32 = 10676;
    pub const G_IMPERATIVE: u32 = 10677;
    pub const G_THE_FIX: u32 = 10678;
    pub const G_NAMED_CAUSE: u32 = 10679;
    pub const G_EXPLAINS: u32 = 10680;
    pub const G_DANGLING: u32 = 10681;
    pub const G_RESULT_NUMBER: u32 = 10682;
    pub const G_CHANGE: u32 = 10683;
    pub const G_WHEN_CAUSE: u32 = 10684;
    pub const G_SO_FROM_HERE: u32 = 10685;
    pub const G_WHY_NAMED: u32 = 10686;
    pub const G_KEEP_CAPITAL: u32 = 10687;
    pub const G__in_frame: u32 = 10688;
    pub const G_WHY_NAMED_BECAUSE: u32 = 10689;
    pub const G_WHY_NAMED_SELF: u32 = 10690;
    pub const G_WHY_FRONT: u32 = 10691;
    pub const G_WHY_END: u32 = 10692;
    pub const G_is_a_reason_line: u32 = 10693;
    pub const G_WHY_AGAIN: u32 = 10694;
    pub const G_WRONG_ANSWERED: u32 = 10695;
    pub const G_WRONG_NOT_A_FAULT: u32 = 10696;
    pub const G_WHY_NOT_ANSWERED: u32 = 10697;
    pub const G_WHY_NOT_ITS_OWN: u32 = 10698;
    pub const G__said_the_reason_cannot_be_seen: u32 = 10699;
    pub const G_THINKS_BACK: u32 = 10700;
    pub const G__is_bare_why: u32 = 10701;
    pub const G__last_turn: u32 = 10702;
    pub const G_A_NOD_OPENS: u32 = 10703;
    pub const G_A_NOD_IS_SHORT: u32 = 10704;
    pub const G_THE_REASON_POINTS_AT_THE_ADVICE: u32 = 10705;
    pub const G__answered_nothing: u32 = 10706;
    pub const G_FIRST_SENTENCES: u32 = 10707;
    pub const G_WHY_METHOD: u32 = 10708;
    pub const G__gave_a_method: u32 = 10709;
    pub const G__a_cause_named_outright: u32 = 10710;
    pub const G__reason_in: u32 = 10711;
    pub const G_EXAMPLE_IN_QUOTES: u32 = 10712;
    pub const G__without_examples: u32 = 10713;
    pub const G__inside_a_quotation: u32 = 10714;
    pub const G__a_reason_in: u32 = 10715;
    pub const G_WHAT_IT_TAKES: u32 = 10716;
    pub const G_A_THING_NAMED_BEFORE_A_COLON: u32 = 10717;
    pub const G_A_LEAD_IN: u32 = 10718;
    pub const G_SHORT_OF_A_CAUSE: u32 = 10719;
    pub const G_AFTER_THE_MARK: u32 = 10720;
    pub const G__is_the_answer_itself: u32 = 10721;
    pub const G__words: u32 = 10722;
    pub const G__carries_the_fix: u32 = 10723;
    pub const G__trigger_in: u32 = 10724;
    pub const G__cause_clause: u32 = 10725;
    pub const G_A_GENERAL_CLAIM: u32 = 10726;
    pub const G_ENDS_THE_CLASS: u32 = 10727;
    pub const G_SAYS_WHAT_IT_DOES: u32 = 10728;
    pub const G_A_PLACEHOLDER: u32 = 10729;
    pub const G__the_class_it_belongs_to: u32 = 10730;
    pub const G__named_by_definition: u32 = 10731;
    pub const G__cut_long: u32 = 10732;
    pub const G_ANSWER_LONG: u32 = 10733;
    pub const G_ACT_NOW: u32 = 10734;
    pub const G_ACT_NOW_SOON: u32 = 10735;
    pub const G_SENTENCE: u32 = 10736;
    pub const G__an_answer_to_act_on: u32 = 10737;
    pub const G_SAID_AGAIN: u32 = 10738;
    pub const G_AGAIN_SHORTER: u32 = 10739;
    pub const G_REPEAT_LEADS: u32 = 10740;
    pub const G_CLAUSE_END: u32 = 10741;
    pub const G__A_SAVE_LEAST: u32 = 10742;
    pub const G__A_CLAUSE_LEAST: u32 = 10743;
    pub const G__A_LONG_SENTENCE: u32 = 10744;
    pub const G__A_STRIDE: u32 = 10745;
    pub const G_AGAIN_WORDS: u32 = 10746;
    pub const G_NO_CUT: u32 = 10747;
    pub const G_END_OF_SENTENCE: u32 = 10748;
    pub const G_OPENS_ON_CARE: u32 = 10749;
    pub const G__first_sentence: u32 = 10750;
    pub const G__a_shorter_way: u32 = 10751;
    pub const G__past_a_lead_in: u32 = 10752;
    pub const G__end_a_sentence: u32 = 10753;
    pub const G__a_clause_of: u32 = 10754;
    pub const G__the_doing_of: u32 = 10755;
    pub const G__A_DOING: u32 = 10756;
    pub const G__A_DOING_WINDOW: u32 = 10757;
    pub const G__A_FIGURE: u32 = 10758;
    pub const G__A_LEAD_IN: u32 = 10759;
    pub const G__opens_a_doing: u32 = 10760;
    pub const G__SAYS_HOW: u32 = 10761;
    pub const G__says_how_it_works: u32 = 10762;
    pub const G__ANNOUNCES: u32 = 10763;
    pub const G__announces_the_list: u32 = 10764;
    pub const G__NEEDS_A_SUBJECT: u32 = 10765;
    pub const G__A_PARTICIPLE: u32 = 10766;
    pub const G__needs_its_subject: u32 = 10767;
    pub const G__VERB_SHAPE: u32 = 10768;
    pub const G__A_VERB: u32 = 10769;
    pub const G__A_CAUSE_OPENS: u32 = 10770;
    pub const G__carries_a_verb: u32 = 10771;
    pub const G__LEANS_BACK: u32 = 10772;
    pub const G__LEANS_BACK_WINDOW: u32 = 10773;
    pub const G__leans_back: u32 = 10774;
    pub const G__EXPLAINS: u32 = 10775;
    pub const G__A_REASON_LEAST: u32 = 10776;
    pub const G__the_reason: u32 = 10777;
    pub const G__OPENS_ON_A_FIGURE: u32 = 10778;
    pub const G__opens_on_a_figure: u32 = 10779;
    pub const G__A_CATEGORY: u32 = 10780;
    pub const G__names_no_particular: u32 = 10781;
    pub const G__the_half_that_does_it: u32 = 10782;
    pub const G__POINTS_FORWARD: u32 = 10783;
    pub const G__POINTS_FORWARD_ANY: u32 = 10784;
    pub const G__POINTS_FORWARD_LEAST: u32 = 10785;
    pub const G__points_at_what_follows: u32 = 10786;
    pub const G__brackets_closed: u32 = 10787;
    pub const G__the_route_is_in_it: u32 = 10788;
    pub const G_said_again: u32 = 10789;
    pub const G_is_the_answer_shorter: u32 = 10790;
    pub const G__said_above: u32 = 10791;
    pub const G__unframed: u32 = 10792;
    pub const G__not_shortened: u32 = 10793;
    pub const G_takes_as_it_comes: u32 = 10794;
    pub const G_WHY_YOU_SAID_IT: u32 = 10795;
    pub const G_THE_BOT_DESCRIBED_ITSELF: u32 = 10796;
    pub const G_CARE_ANSWER: u32 = 10797;
    pub const G_WHY_CARE: u32 = 10798;
    pub const G_WHY_THE_BOT: u32 = 10799;
    pub const G_ABOUT_THE_BOT_LINE: u32 = 10800;
    pub const G_asks_about_the_last_answer: u32 = 10801;
    pub const G_respond_to_a_saying_ask: u32 = 10802;
    pub const G__the_turn_above: u32 = 10803;
    pub const G_respond: u32 = 10804;
}


/// True when the answer named this very clause as its cause, as "the cause is ...".
pub fn _named_as_a_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_last = a[0].clone();
    let mut v_reason = a[1].clone();
    let mut v_want = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_found = V::Undef;
    let mut v_clause = V::Undef;
    v_want = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_reason.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 2 /*  .,;: */).clone()], &[])?;
    if !rt::truthy(&v_want) {
        return Ok(V::Bool(false));
    }
    'l6: for x2 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 3 /* (?<=[.!?])\\s+ */).clone(), rt::str(&{ let o3 = rt::get(&{ let o5 = v_last.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* bot */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
        v_sentence = x2;
        v_found = rt::method(&rt::g(n::G_NAMED_CAUSE), "search", &[v_sentence.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l6;
        }
        v_clause = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)?], &[])?, "strip", &[rt::k(K + 2 /*  .,;: */).clone()], &[])?;
        if !rt::eq(&v_clause, &v_want) {
            continue 'l6;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__named_as_a_sentence: rt::Sig = rt::Sig { name: "_named_as_a_sentence", params: &["last", "reason"], positional: 2, vararg: false, kwarg: false };

/// True when the turn above was about a thing that can go wrong, not about the person's life.
///
/// The fault wording asks which part of the process goes wrong, so it needs a process: a loaf,
/// a boiler, a laptop, a washing machine. A line about a job, a row with a friend or a funeral
/// is not one, and the honest reply there is the shrug that asks what happened.
pub fn _reads_a_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_last = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_them = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o7 = rt::get(&{ let o9 = v_last.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* bot */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_them = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o10 = rt::get(&{ let o12 = v_last.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* user */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_LIFE), "search", &[v_them.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&v_said)));
}
static SIG__reads_a_fault: rt::Sig = rt::Sig { name: "_reads_a_fault", params: &["last"], positional: 1, vararg: false, kwarg: false };

/// True when the person's own last line was about somebody else deciding or refusing.
///
/// Read on their line rather than the bot's, because the bot's last line is the advice the "why
/// not" is asking about. Only their line can say whether there is another party in the question.
pub fn _about_someone_elses_decision(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 6 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l14: for x13 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_last = x13;
        if !rt::isa(&v_last, &[B::dict]) {
            continue 'l14;
        }
        v_said = rt::str(&{ let o15 = rt::get(&v_last, rt::k(K + 5 /* user */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } });
        if !rt::truthy(&v_said) {
            continue 'l14;
        }
        v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_said)?)?], &[])?;
        if (rt::truthy(&rt::method(&rt::g(n::G_THEIR_DECISION), "search", &[v_low.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_SAID_NO), "search", &[v_low.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__about_someone_elses_decision: rt::Sig = rt::Sig { name: "_about_someone_elses_decision", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the person's own line handed on the advice the "why not" is asking about.
pub fn _the_suggestion_was_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    let mut v_words = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 6 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l17: for x16 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_last = x16;
        if !rt::isa(&v_last, &[B::dict]) {
            continue 'l17;
        }
        v_said = rt::str(&{ let o18 = rt::get(&v_last, rt::k(K + 5 /* user */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 1 /*  */).clone() } });
        if !rt::truthy(&v_said) {
            continue 'l17;
        }
        v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_said)?)?], &[])?;
        if rt::truthy(&rt::method(&rt::g(n::G_THEIR_SUGGESTION), "search", &[v_low.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        v_words = rt::split(&rt::method(&v_low, "strip", &[rt::k(K + 7 /*  .,!?:; */).clone()], &[])?)?;
        if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G_SUGGESTED_VERBS), &rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 8 /* .,!?:; */).clone()], &[])?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_suggestion_was_theirs: rt::Sig = rt::Sig { name: "_the_suggestion_was_theirs", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The clause put into a frame, with its first letter following the frame's sentence.
pub fn _in_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_frame = a[0].clone();
    let mut v_clause = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_keep = V::Undef;
    v_word = rt::method(&rt::index(&rt::method(&v_clause, "split", &[rt::k(K + 0 /*   */).clone(), V::Int(1)], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 9 /* \"'(*[ */).clone()], &[])?;
    v_keep = { let o19 = V::Bool(rt::contains(&rt::g(n::G_KEEP_CAPITAL), &rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 8 /* .,!?:; */).clone()], &[])?)?); if rt::truthy(&o19) { o19 } else { rt::method(&rt::slice(&v_word, &V::Int(1), &V::Int(2), &V::None)?, "isupper", &[], &[])? } };
    if rt::truthy(&rt::method(&v_frame, "startswith", &[rt::k(K + 10 /* {c} */).clone()], &[])?) {
        return Ok(rt::method(&v_frame, "replace", &[rt::k(K + 10 /* {c} */).clone(), v_clause.clone()], &[])?);
    }
    if (rt::truthy(&v_keep) || !rt::truthy(&v_clause)) {
        return Ok(rt::method(&v_frame, "replace", &[rt::k(K + 10 /* {c} */).clone(), v_clause.clone()], &[])?);
    }
    return Ok(rt::method(&v_frame, "replace", &[rt::k(K + 10 /* {c} */).clone(), rt::add(&rt::lower(&rt::slice(&v_clause, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)?], &[])?);
}
static SIG__in_frame: rt::Sig = rt::Sig { name: "_in_frame", params: &["frame", "clause"], positional: 2, vararg: false, kwarg: false };

/// True when this is a cause this module handed back, not an answer of its own.
///
/// "my phone battery drains fast" / "why is that" is answered "It's the reason I gave: social and
/// video apps in the background are usually it", and the person then asks "is it dangerous". That
/// question is about the phone, so whoever answers it has to read past this line to the answer the
/// reason came out of: without this the verdict composer read the reason line as the answer and
/// sent a worried person to a search engine instead of saying the boiler's bang is ordinary.
pub fn is_a_reason_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(&rt::lower(&rt::strip(&rt::str(&{ let o20 = v_text.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 1 /*  */).clone() } }))?)?, "replace", &[rt::k(K + 11 /* ’ */).clone(), rt::k(K + 12 /* ' */).clone()], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::method(&v_line, "rstrip", &[rt::k(K + 13 /*  . */).clone()], &[])?, "endswith", &[rt::g(n::G_WHY_END)], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r21 = false;
    'g21: for x22 in rt::iter(&rt::g(n::G_WHY_FRONT))? {
    let v_front = x22;
    if rt::truthy(&rt::method(&v_line, "startswith", &[v_front.clone()], &[])?) { r21 = true; break 'g21; }
    }
r21 }));
}
static SIG_is_a_reason_line: rt::Sig = rt::Sig { name: "is_a_reason_line", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last line was this module's own answer to the same question.
///
/// "why" asked twice in a row, or a "why" after "what could be causing it", is the same question
/// unchanged, and a search hedge the second time reads as if the first answer had not happened.
/// Only this module's own pools count, matched whole: a framed line carries the answer's own
/// words, so it is not a shrug and a second "why" on it is not this case.
pub fn _said_the_reason_cannot_be_seen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 6 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    v_said = rt::str(&{ let o23 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 4 /* bot */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 1 /*  */).clone() } });
    return Ok(V::Bool((rt::contains(&rt::g(n::G_WHY_ANSWERED), &v_said)? || rt::contains(&rt::g(n::G_WHY_BODY), &v_said)? || rt::contains(&rt::g(n::G_WRONG_ANSWERED), &v_said)? || rt::contains(&rt::g(n::G_WHY_METHOD), &v_said)? || rt::contains(&rt::g(n::G_WRONG_NOT_A_FAULT), &v_said)?)));
}
static SIG__said_the_reason_cannot_be_seen: rt::Sig = rt::Sig { name: "_said_the_reason_cannot_be_seen", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line asks for the reason and nothing else.
pub fn _is_bare_why(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_BARE_WHY), "match", &[rt::strip(&{ let o24 = v_clean.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 1 /*  */).clone() } })?], &[])?)));
}
static SIG__is_bare_why: rt::Sig = rt::Sig { name: "_is_bare_why", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The turn above this one, or {} when there is nothing to explain.
///
/// Turns memory keeps {"user", "bot", "module"} for each line. Only an answer that made a claim
/// is worth asking the reason for: one of the ANSWERED modules, and long enough to be an answer.
pub fn _last_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_skipped_a_nod = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_reason = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 6 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::dict(rt::Dict::default()));
    }
    v_skipped_a_nod = V::Bool(false);
    'l27: for x26 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_last = x26;
        if !rt::isa(&v_last, &[B::dict]) {
            return Ok(V::dict(rt::Dict::default()));
        }
        v_said = rt::get(&v_last, rt::k(K + 4 /* bot */))?;
        if (rt::isa(&v_said, &[B::str]) && rt::truthy(&self::_answered_nothing(&[v_said.clone()])?)) {
            v_skipped_a_nod = V::Bool(true);
            continue 'l27;
        }
        if rt::contains(&rt::g(n::G_ANSWERED), &rt::get(&v_last, rt::k(K + 14 /* module */))?)? {
            if (!rt::isa(&v_said, &[B::str]) || rt::lt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_SUBSTANCE))?) {
                return Ok(V::dict(rt::Dict::default()));
            }
            if rt::truthy(&v_skipped_a_nod) {
                v_reason = self::_reason_in(&[v_last.clone(), V::Bool(false)])?;
                if (!rt::truthy(&v_reason) || rt::truthy(&rt::method(&rt::g(n::G_THE_REASON_POINTS_AT_THE_ADVICE), "match", &[v_reason.clone()], &[])?)) {
                    return Ok(V::dict(rt::Dict::default()));
                }
            }
            return Ok(v_last.clone());
        }
        if (rt::eq_str(&rt::get(&v_last, rt::k(K + 14 /* module */))?, "greeting") && rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::method(&rt::g(n::G_HEDGED), "search", &[v_said.clone()], &[])?)) {
            continue 'l27;
        }
        return Ok(V::dict(rt::Dict::default()));
    }
    return Ok(V::dict(rt::Dict::default()));
}
static SIG__last_turn: rt::Sig = rt::Sig { name: "_last_turn", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when a bot line is a nod rather than an answer: it gives no step and names no cause.
pub fn _answered_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = rt::strip(&{ let o33 = v_said.clone(); if rt::truthy(&o33) { o33 } else { rt::k(K + 1 /*  */).clone() } })?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_A_NOD_IS_SHORT))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_IMPERATIVE), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTION), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CAUSE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_EXPLAINS), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NAMED_CAUSE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_NOD_OPENS), "match", &[v_said.clone()], &[])?)));
}
static SIG__answered_nothing: rt::Sig = rt::Sig { name: "_answered_nothing", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the answer above was the how-to and said nothing about why it goes wrong.
pub fn _gave_a_method(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_last = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_steps = V::Undef;
    v_said = rt::str(&{ let o34 = rt::get(&v_last, rt::k(K + 4 /* bot */))?; if rt::truthy(&o34) { o34 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CAUSE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_EXPLAINS), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NAMED_CAUSE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_sentences = V::list({ let mut l35: Vec<V> = Vec::new();
    for x36 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 3 /* (?<=[.!?])\\s+ */).clone(), v_said.clone()], &[])?)? {
    let v_s = x36;
    if !rt::truthy(&rt::strip(&v_s)?) { continue; }
    l35.push(rt::strip(&v_s)?);
    }
l35 });
    v_steps = V::list({ let mut l37: Vec<V> = Vec::new();
    for x38 in rt::iter(&v_sentences)? {
    let v_s = x38;
    if !(rt::truthy(&rt::method(&rt::g(n::G_IMPERATIVE), "match", &[v_s.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTION), "search", &[v_s.clone()], &[])?)) { continue; }
    l37.push(v_s.clone());
    }
l37 });
    return Ok(V::Bool((rt::truthy(&v_steps) && rt::ge(&rt::mul(&V::int(rt::len(&v_steps)?), &V::Int(2))?, &V::int(rt::len(&v_sentences)?))?)));
}
static SIG__gave_a_method: rt::Sig = rt::Sig { name: "_gave_a_method", params: &["last"], positional: 1, vararg: false, kwarg: false };

/// The cause the answer above names as a cause, or "" when it only has a "because" clause.
///
/// For "why not", where the answer's positive reason said back as a reason not to is the
/// opposite of what it wrote. The two shapes that name a cause on their face are the thing in
/// front of a colon ("It is the caffeine: it peaks about half an hour after the cup ...") and
/// "the cause is ...".
pub fn _a_cause_named_outright(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_last = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    let mut v_cause = V::Undef;
    let mut v_thing = V::Undef;
    v_said = rt::str(&{ let o39 = rt::get(&v_last, rt::k(K + 4 /* bot */))?; if rt::truthy(&o39) { o39 } else { rt::k(K + 1 /*  */).clone() } });
    'l41: for x40 in rt::iter(&rt::slice(&rt::b(B::re_split, &[rt::k(K + 3 /* (?<=[.!?])\\s+ */).clone(), v_said.clone()], &[])?, &V::None, &rt::g(n::G_FIRST_SENTENCES), &V::None)?)? {
        v_sentence = x40;
        v_text = rt::strip(&v_sentence)?;
        if rt::truthy(&rt::method(&rt::g(n::G_IMPERATIVE), "match", &[v_text.clone()], &[])?) {
            continue 'l41;
        }
        v_named = rt::method(&rt::g(n::G_NAMED_CAUSE), "search", &[v_text.clone()], &[])?;
        if (rt::truthy(&v_named) && !rt::truthy(&rt::method(&rt::g(n::G_THE_FIX), "search", &[v_text.clone()], &[])?)) {
            v_cause = rt::method(&rt::strip(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?, "rstrip", &[rt::k(K + 16 /* .,;: */).clone()], &[])?;
            if rt::ge(&V::int(rt::len(&rt::split(&v_cause)?)?), &V::Int(2))? {
                return Ok(v_cause.clone());
            }
        }
        v_thing = rt::method(&rt::g(n::G_A_THING_NAMED_BEFORE_A_COLON), "match", &[v_text.clone()], &[])?;
        if rt::truthy(&v_thing) {
            return Ok(rt::add(rt::k(K + 17 /* the  */), &rt::strip(&rt::method(&v_thing, "group", &[rt::k(K + 18 /* thing */).clone()], &[])?)?)?);
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__a_cause_named_outright: rt::Sig = rt::Sig { name: "_a_cause_named_outright", params: &["last"], positional: 1, vararg: false, kwarg: false };

/// The cause the answer above already named, as one clause, or "" when it named none.
///
/// An answer sometimes carries an example in its own quotation marks, and the "because" in it is
/// the example's reason, not the answer's: "A thesis statement is one sentence that says the
/// claim your essay will prove, and why it matters: `Cheaper public transport would cut city
/// emissions more than electric cars, because most journeys are short.` Put it at the end of your
/// first paragraph" answered "and why does it matter" with "Because most journeys are short." Put
/// it at the end of your first paragraph - the reason out of somebody else's sample sentence, cut
/// where its own sentence ended. So a reason found inside a quotation is thrown away and the
/// answer is read again without its examples. What is left is the answer's own claim, and if it
/// names no reason the shrug is the honest reply.
pub fn _reason_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_last = a[0].clone();
    let mut v_strict = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_reason = V::Undef;
    v_said = rt::str(&{ let o42 = rt::get(&v_last, rt::k(K + 4 /* bot */))?; if rt::truthy(&o42) { o42 } else { rt::k(K + 1 /*  */).clone() } });
    v_reason = self::_a_reason_in(&[v_said.clone(), v_strict.clone()])?;
    if (rt::truthy(&v_reason) && rt::truthy(&self::_inside_a_quotation(&[v_said.clone(), v_reason.clone()])?)) {
        return Ok(self::_a_reason_in(&[self::_without_examples(&[v_said.clone()])?, v_strict.clone()])?);
    }
    return Ok(v_reason.clone());
}
static SIG__reason_in: rt::Sig = rt::Sig { name: "_reason_in", params: &["last", "strict"], positional: 2, vararg: false, kwarg: false };

/// The answer with its quoted examples taken out, so their words cannot be handed back.
pub fn _without_examples(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_EXAMPLE_IN_QUOTES), "sub", &[rt::k(K + 0 /*   */).clone(), rt::str(&{ let o43 = v_said.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 1 /*  */).clone() } })], &[])?);
}
static SIG__without_examples: rt::Sig = rt::Sig { name: "_without_examples", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the clause sits inside a quotation in the answer, so it is an example's words.
pub fn _inside_a_quotation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_clause = a[1].clone();
    let mut v_at = V::Undef;
    let mut v_before = V::Undef;
    let mut v_marks = V::Undef;
    v_said = rt::str(&{ let o44 = v_said.clone(); if rt::truthy(&o44) { o44 } else { rt::k(K + 1 /*  */).clone() } });
    v_at = rt::method(&v_said, "find", &[v_clause.clone()], &[])?;
    if rt::le(&v_at, &V::Int(0))? {
        return Ok(V::Bool(false));
    }
    v_before = rt::slice(&v_said, &V::None, &v_at, &V::None)?;
    v_marks = rt::add(&rt::add(&rt::method(&v_before, "count", &[rt::k(K + 19 /* \" */).clone()], &[])?, &rt::method(&v_before, "count", &[rt::k(K + 20 /* “ */).clone()], &[])?)?, &rt::method(&v_before, "count", &[rt::k(K + 21 /* ” */).clone()], &[])?)?;
    return Ok(V::Bool(rt::eq(&rt::rem(&v_marks, &V::Int(2))?, &V::Int(1))));
}
static SIG__inside_a_quotation: rt::Sig = rt::Sig { name: "_inside_a_quotation", params: &["said", "clause"], positional: 2, vararg: false, kwarg: false };

/// The cause the answer above already named, as one clause, or "" when it named none.
///
/// Quoting the bot's own answer invents nothing: the words were said on the turn before. It is
/// cut to the clause that carries the cause, because the rest of the answer is the advice the
/// person already has.
///
/// The sentences are read twice. The first reading only takes a part that is not an instruction,
/// because a part that starts with one is what to do, not why it happened: "take it off the heat,
/// because the smoky taste spreads" and "wipe the mould off, then stop it coming back" carry
/// cause words and would answer "why" with a to-do list. Only when the answer names its cause
/// nowhere else does the second reading take those parts too, which is what it did before the
/// line shapes here were widened - so a line that used to get a reason still gets one.
pub fn _a_reason_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_strict = a[1].clone();
    let mut v_whole = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    let mut v_short = V::Undef;
    let mut v_cause = V::Undef;
    let mut v_found = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_passes = V::Undef;
    let mut v_instruction_ok = V::Undef;
    let mut v_number = V::Undef;
    let mut v_trigger = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_mark = V::Undef;
    let mut v_part = V::Undef;
    let mut v_named_class = V::Undef;
    v_whole = rt::b(B::re_split, &[rt::k(K + 3 /* (?<=[.!?])\\s+ */).clone(), v_said.clone()], &[])?;
    v_sentences = rt::slice(&v_whole, &V::None, &rt::g(n::G_FIRST_SENTENCES), &V::None)?;
    'l46: for x45 in rt::iter(&v_sentences)? {
        v_sentence = x45;
        v_text = rt::strip(&v_sentence)?;
        if rt::truthy(&rt::method(&rt::g(n::G_IMPERATIVE), "match", &[v_text.clone()], &[])?) {
            continue 'l46;
        }
        v_named = { let o47 = rt::method(&rt::g(n::G_A_THING_NAMED_BEFORE_A_COLON), "match", &[v_text.clone()], &[])?; if rt::truthy(&o47) { o47 } else { rt::method(&rt::g(n::G_A_THING_NAMED_BEFORE_A_COLON), "match", &[rt::method(&rt::g(n::G_A_LEAD_IN), "sub", &[rt::k(K + 1 /*  */).clone(), v_text.clone()], &[])?], &[])? } };
        if rt::truthy(&v_named) {
            return Ok(rt::add(rt::k(K + 17 /* the  */), &rt::strip(&rt::method(&v_named, "group", &[rt::k(K + 18 /* thing */).clone()], &[])?)?)?);
        }
        v_short = rt::method(&rt::g(n::G_SHORT_OF_A_CAUSE), "match", &[v_text.clone()], &[])?;
        if rt::truthy(&v_short) {
            v_cause = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_short, "group", &[rt::k(K + 22 /* cause */).clone()], &[])?)?], &[])?, "rstrip", &[rt::k(K + 16 /* .,;: */).clone()], &[])?;
            if rt::ge(&V::int(rt::len(&rt::split(&v_cause)?)?), &V::Int(2))? {
                return Ok(v_cause.clone());
            }
        }
    }
    'l49: for x48 in rt::iter(&v_whole)? {
        v_sentence = x48;
        v_found = rt::method(&rt::g(n::G_NAMED_CAUSE), "search", &[v_sentence.clone()], &[])?;
        if (!rt::truthy(&v_found) || rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTION), "search", &[v_sentence.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_RESULT_NUMBER), "search", &[v_sentence.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THE_FIX), "search", &[v_sentence.clone()], &[])?)) {
            continue 'l49;
        }
        v_clause = rt::method(&rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?, "rstrip", &[rt::k(K + 16 /* .,;: */).clone()], &[])?;
        if rt::ge(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(2))? {
            return Ok(v_clause.clone());
        }
    }
    'l51: for x50 in rt::iter(&v_sentences)? {
        v_sentence = x50;
        v_named = rt::method(&rt::g(n::G_WHAT_IT_TAKES), "search", &[v_sentence.clone()], &[])?;
        if (rt::truthy(&v_named) && !rt::truthy(&rt::method(&rt::g(n::G_IMPERATIVE), "match", &[rt::strip(&v_sentence)?], &[])?)) {
            v_clause = rt::method(&rt::strip(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?, "rstrip", &[rt::k(K + 16 /* .,;: */).clone()], &[])?;
            if rt::ge(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(3))? {
                return Ok(v_clause.clone());
            }
        }
    }
    v_passes = if rt::truthy(&v_strict) { rt::k(K + 23).clone() } else { rt::k(K + 24).clone() };
    'l53: for x52 in rt::iter(&v_passes)? {
        v_instruction_ok = x52;
        'l55: for x54 in rt::iter(&rt::b(B::enumerate, &[v_sentences.clone()], &[])?)? {
            let w56 = x54;
            let u56 = rt::unpack(&w56, 2)?;
            v_number = u56[0].clone();
            v_sentence = u56[1].clone();
            if rt::truthy(&rt::method(&rt::g(n::G_RESULT_NUMBER), "search", &[v_sentence.clone()], &[])?) {
                continue 'l55;
            }
            if (rt::truthy(&v_number) && rt::truthy(&rt::method(&rt::g(n::G_DANGLING), "match", &[rt::strip(&v_sentence)?], &[])?)) {
                continue 'l55;
            }
            if (rt::truthy(&v_number) && !rt::truthy(&v_instruction_ok) && rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTION), "search", &[v_sentence.clone()], &[])?)) {
                continue 'l55;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL_SENTENCE), "match", &[rt::strip(&v_sentence)?], &[])?) {
                continue 'l55;
            }
            v_trigger = self::_trigger_in(&[v_sentence.clone()])?;
            if (rt::truthy(&v_trigger) && !rt::truthy(&rt::method(&rt::g(n::G_THE_FIX), "search", &[v_trigger.clone()], &[])?) && !(rt::truthy(&v_number) && rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTION), "search", &[v_sentence.clone()], &[])?))) {
                return Ok(v_trigger.clone());
            }
            if (!rt::truthy(&rt::method(&rt::g(n::G_CAUSE), "search", &[v_sentence.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_CLAIM_BEFORE_COLON), "match", &[rt::strip(&v_sentence)?], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_EXPLAINS), "search", &[v_sentence.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_IMPERATIVE), "match", &[v_sentence.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_THE_FIX), "search", &[v_sentence.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL_SENTENCE), "match", &[rt::strip(&v_sentence)?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_DOSE), "search", &[v_sentence.clone()], &[])?) && !rt::truthy(&self::_is_the_answer_itself(&[v_said.clone(), v_sentence.clone()])?)) {
                v_clause = rt::method(&rt::strip(&v_sentence)?, "rstrip", &[rt::k(K + 16 /* .,;: */).clone()], &[])?;
                if rt::ge(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(3))? {
                    return Ok(v_clause.clone());
                }
            }
            if rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL_SENTENCE), "match", &[rt::strip(&v_sentence)?], &[])?) {
                continue 'l55;
            }
            v_parts = V::list(vec![v_sentence.clone()]);
            'l58: for x57 in rt::iter(&rt::g(n::G_PARTS))? {
                v_mark = x57;
                v_parts = V::list({ let mut l59: Vec<V> = Vec::new();
                for x60 in rt::iter(&v_parts)? {
                let v_part = x60;
                for x61 in rt::iter(&rt::method(&v_part, "split", &[v_mark.clone()], &[])?)? {
                let v_piece = x61;
                l59.push(v_piece.clone());
                }
                }
l59 });
            }
            'l63: for x62 in rt::iter(&v_parts)? {
                v_part = x62;
                v_clause = self::_cause_clause(&[v_part.clone(), v_number.clone(), v_instruction_ok.clone()])?;
                if (rt::truthy(&v_clause) && !rt::truthy(&rt::method(&rt::g(n::G_THE_FIX), "search", &[v_clause.clone()], &[])?)) {
                    if (rt::truthy(&v_strict) && rt::truthy(&self::_carries_the_fix(&[v_sentence.clone(), v_clause.clone()])?)) {
                        return Ok(rt::method(&rt::strip(&v_sentence)?, "rstrip", &[rt::k(K + 16 /* .,;: */).clone()], &[])?);
                    }
                    return Ok(v_clause.clone());
                }
                v_trigger = self::_trigger_in(&[v_part.clone()])?;
                if (rt::truthy(&v_trigger) && !rt::truthy(&rt::method(&rt::g(n::G_THE_FIX), "search", &[v_trigger.clone()], &[])?) && !(rt::truthy(&v_number) && rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTION), "search", &[v_part.clone()], &[])?))) {
                    return Ok(v_trigger.clone());
                }
            }
        }
    }
    v_named_class = self::_named_by_definition(&[v_said.clone()])?;
    if rt::truthy(&v_named_class) {
        return Ok(v_named_class.clone());
    }
    return Ok(self::_the_class_it_belongs_to(&[v_said.clone()])?);
}
static SIG__a_reason_in: rt::Sig = rt::Sig { name: "_a_reason_in", params: &["said", "strict"], positional: 2, vararg: false, kwarg: false };

/// True when this sentence is the whole answer, so handing it back explains nothing.
///
/// A one-sentence answer has no paragraph for the sentence to be a part of. Handing it back to
/// "why" gives the person the line they have just read with a frame in front of it: "That's what
/// is behind it: Six to eight glasses a day, about 1.5 to 2 litres, is plenty, and more in heat
/// or after exercise..." is not one word of reason, and the advice in it reads as if it were the
/// reason. The reading goes on to the parts below, where a `so` clause inside the sentence can
/// still name the cause ("spit rather than rinse so the fluoride stays on"); when there is none
/// the honest shrug is the reply, which is more use than the answer again.
///
/// Only a sentence that carries nearly every word of the answer counts. A sentence of a longer
/// answer is a part of it, and one that is most of a two-sentence answer is still not the whole
/// thing.
pub fn _is_the_answer_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = a[1].clone();
    let mut v_whole = V::Undef;
    let mut v_part = V::Undef;
    v_whole = self::_words(&[v_said.clone()])?;
    v_part = self::_words(&[v_sentence.clone()])?;
    if (!rt::truthy(&v_whole) || !rt::truthy(&v_part)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&v_part)?), &rt::b(B::max, &[V::Int(3), rt::b(B::int, &[rt::mul(&V::int(rt::len(&v_whole)?), &V::Float(0.9))?], &[])?], &[])?)?));
}
static SIG__is_the_answer_itself: rt::Sig = rt::Sig { name: "_is_the_answer_itself", params: &["said", "sentence"], positional: 2, vararg: false, kwarg: false };

/// The words of a line, folded, so punctuation and case cannot hide a repeat.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l64: Vec<V> = Vec::new();
    for x65 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 25 /* [^a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o66 = v_text.clone(); if rt::truthy(&o66) { o66 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x65;
    if !rt::truthy(&v_word) { continue; }
    l64.push(v_word.clone());
    }
l64 }));
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the sentence says the cause and then the fix after its colon or dash.
pub fn _carries_the_fix(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_clause = a[1].clone();
    let mut v_rest = V::Undef;
    let mut v_found = V::Undef;
    v_rest = rt::strip(&v_sentence)?;
    if !rt::truthy(&rt::method(&v_rest, "startswith", &[v_clause.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_found = rt::method(&rt::g(n::G_AFTER_THE_MARK), "match", &[rt::slice(&v_rest, &V::int(rt::len(&v_clause)?), &V::None, &V::None)?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_found) && rt::truthy(&rt::method(&rt::g(n::G_IMPERATIVE), "match", &[rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 26 /* rest */).clone()], &[])?)?], &[])?))));
}
static SIG__carries_the_fix: rt::Sig = rt::Sig { name: "_carries_the_fix", params: &["sentence", "clause"], positional: 2, vararg: false, kwarg: false };

/// The reason when the answer explains a fault by its trigger, else "".
///
/// "A cake sinks when it's underbaked", "pastry cracks when it's too dry or too warm": the
/// change comes first and the condition that makes it happen comes after `when`, so the whole
/// clause, cut where the advice starts, is the reason. It invents nothing - the words were said
/// on the turn before - and it is the shape most keeping and cooking entries use to explain a
/// fault. An instruction ("replace them when the midsole feels flat") and a definition ("it's
/// done when a skewer comes out clean") are not causes, so they keep the honest shrug.
pub fn _trigger_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    let mut v_head = V::Undef;
    let mut v_clause = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o67 = v_part.clone(); if rt::truthy(&o67) { o67 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&rt::g(n::G_IMPERATIVE), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NEGATIVE), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    'l69: for x68 in rt::iter(&rt::method(&rt::g(n::G_WHEN_CAUSE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x68;
        v_head = rt::strip(&rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?;
        if (rt::lt(&V::int(rt::len(&rt::split(&v_head)?)?), &V::Int(2))? || !rt::truthy(&rt::method(&rt::g(n::G_CHANGE), "search", &[v_head.clone()], &[])?)) {
            continue 'l69;
        }
        v_clause = rt::index(&rt::method(&rt::g(n::G_SO_FROM_HERE), "split", &[rt::slice(&v_text, &rt::method(&v_match, "start", &[], &[])?, &V::None, &V::None)?], &[])?, &V::Int(0))?;
        v_clause = rt::index(&rt::method(&v_clause, "split", &[rt::k(K + 27 /* :  */).clone()], &[])?, &V::Int(0))?;
        v_clause = rt::strip(&rt::method(&rt::strip(&rt::add(&rt::add(&v_head, rt::k(K + 0 /*   */))?, &v_clause)?)?, "rstrip", &[rt::k(K + 16 /* .,;: */).clone()], &[])?)?;
        v_clause = self::_cut_long(&[v_clause.clone()])?;
        if rt::lt(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(4))? {
            continue 'l69;
        }
        return Ok(v_clause.clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__trigger_in: rt::Sig = rt::Sig { name: "_trigger_in", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// The cause in one part of a sentence, as a clause, or "" when it names none.
pub fn _cause_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_number = a[1].clone();
    let mut v_instruction_ok = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_prefix = V::Undef;
    let mut v_from_the_marker = V::Undef;
    let mut v_clause = V::Undef;
    v_found = rt::method(&rt::g(n::G_CAUSE), "search", &[v_part.clone()], &[])?;
    if !rt::truthy(&v_found) {
        v_found = rt::method(&rt::g(n::G_SO_REASON), "search", &[v_part.clone()], &[])?;
    }
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&v_number) && rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTION), "search", &[v_part.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (!rt::truthy(&v_instruction_ok) && rt::truthy(&rt::method(&rt::g(n::G_IMPERATIVE), "match", &[rt::strip(&v_part)?], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::contains(rt::k(K + 28), &rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?)? {
        v_prefix = rt::slice(&v_part, &V::None, &rt::method(&rt::lower(&v_part)?, "find", &[rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?], &[])?, &V::None)?;
        if (rt::truthy(&rt::method(&rt::g(n::G_NEGATIVE), "search", &[v_prefix.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL), "search", &[v_prefix.clone()], &[])?)) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    v_from_the_marker = V::Bool((rt::contains(rt::k(K + 28), &rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?)? || rt::is(&rt::getattr(&v_found, "re")?, &rt::g(n::G_SO_REASON))));
    v_clause = if rt::truthy(&v_from_the_marker) { rt::slice(&v_part, &rt::method(&rt::lower(&v_part)?, "find", &[rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?], &[])?, &V::None, &V::None)? } else { v_part.clone() };
    v_clause = rt::index(&rt::method(&rt::g(n::G_SO_ADVICE), "split", &[v_clause.clone()], &[])?, &V::Int(0))?;
    v_clause = rt::index(&rt::method(&rt::g(n::G_AND_STEP), "split", &[v_clause.clone()], &[])?, &V::Int(0))?;
    v_clause = rt::index(&rt::method(&rt::g(n::G_AND_ADVICE), "split", &[v_clause.clone()], &[])?, &V::Int(0))?;
    v_clause = rt::method(&rt::g(n::G_LEADING_MARKER), "sub", &[rt::k(K + 29 /* because  */).clone(), rt::strip(&v_clause)?], &[("count", V::Int(1))])?;
    v_clause = rt::strip(&rt::method(&rt::strip(&v_clause)?, "rstrip", &[rt::k(K + 16 /* .,;: */).clone()], &[])?)?;
    v_clause = self::_cut_long(&[v_clause.clone()])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(3))? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (!rt::truthy(&rt::method(&rt::lower(&v_clause)?, "startswith", &[rt::k(K + 30).clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_IMPERATIVE), "match", &[v_clause.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_clause.clone());
}
static SIG__cause_clause: rt::Sig = rt::Sig { name: "_cause_clause", params: &["part", "number", "instruction_ok"], positional: 3, vararg: false, kwarg: false };

/// The class the answer said the thing belongs to, as the reason for it, or "".
///
/// Read from the answer's own opening sentence, because that is where an entry puts what the thing
/// is: "Most back pain is muscular and settles in two to six weeks, and staying active is what
/// helps most". What comes back is the claim as it stands, not a rewrite of it, so the reply is the
/// bot's own words: quoting them invents nothing.
pub fn _the_class_it_belongs_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_first = V::Undef;
    let mut v_found = V::Undef;
    let mut v_claim = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_lead = V::Undef;
    v_first = rt::strip(&rt::index(&rt::b(B::re_split, &[rt::k(K + 3 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&rt::str(&{ let o70 = v_said.clone(); if rt::truthy(&o70) { o70 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, &V::Int(0))?)?;
    if (rt::truthy(&rt::method(&rt::g(n::G_IMPERATIVE), "match", &[v_first.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL_SENTENCE), "match", &[v_first.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_A_GENERAL_CLAIM), "match", &[v_first.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_claim = rt::method(&rt::strip(&rt::index(&rt::method(&rt::g(n::G_ENDS_THE_CLASS), "split", &[rt::method(&v_found, "group", &[rt::k(K + 31 /* what */).clone()], &[])?, V::Int(1)], &[])?, &V::Int(0))?)?, "rstrip", &[rt::k(K + 16 /* .,;: */).clone()], &[])?;
    if (rt::lt(&V::int(rt::len(&rt::split(&v_claim)?)?), &V::Int(1))? || rt::gt(&V::int(rt::len(&rt::split(&v_claim)?)?), &V::Int(14))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SAYS_WHAT_IT_DOES), "search", &[v_claim.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 32 /* \\d */).clone(), v_claim.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::contains(&rt::g(n::G_A_PLACEHOLDER), &rt::lower(&v_claim)?)? || rt::truthy(&rt::method(&rt::g(n::G_THE_FIX), "search", &[v_claim.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTION), "search", &[v_claim.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DOSE), "search", &[v_claim.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_subject = rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 33 /* subject */).clone()], &[])?)?;
    v_lead = rt::strip(&rt::slice(&v_first, &V::None, &rt::method(&v_found, "start", &[rt::k(K + 31 /* what */).clone()], &[])?, &V::None)?)?;
    return Ok(rt::method(rt::k(K + 34 /* {} {} */), "format", &[{ let o71 = v_lead.clone(); if rt::truthy(&o71) { o71 } else { rt::add(rt::k(K + 35 /* Most  */), &v_subject)? } }, v_claim.clone()], &[])?);
}
static SIG__the_class_it_belongs_to: rt::Sig = rt::Sig { name: "_the_class_it_belongs_to", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The reason when the answer gives it as a definition: "Most headaches are tension: ...".
///
/// Some answers say what the thing is and then say what that means, and the part after the colon
/// is the reason the person is asking for. It is only taken when the claim in front of the colon
/// is about the thing and not an announcement ("here is what to do"), and when what follows reads
/// as a clause rather than as instructions, so the reason handed back is never an order.
pub fn _named_by_definition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_found = V::Undef;
    let mut v_why = V::Undef;
    'l74: for x72 in rt::iter(&rt::slice(&rt::b(B::re_split, &[rt::k(K + 3 /* (?<=[.!?])\\s+ */).clone(), rt::str(&{ let o73 = v_said.clone(); if rt::truthy(&o73) { o73 } else { rt::k(K + 1 /*  */).clone() } })], &[])?, &V::None, &V::Int(1), &V::None)?)? {
        v_sentence = x72;
        v_found = rt::method(&rt::g(n::G_CLAIM_BEFORE_COLON), "match", &[rt::strip(&v_sentence)?], &[])?;
        if (!rt::truthy(&v_found) || rt::truthy(&rt::method(&rt::g(n::G_CLAIM_SUBJECT), "match", &[v_sentence.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_IMPERATIVE), "match", &[rt::strip(&v_sentence)?], &[])?)) {
            continue 'l74;
        }
        v_why = rt::method(&rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 36 /* why */).clone()], &[])?)?, "rstrip", &[rt::k(K + 16 /* .,;: */).clone()], &[])?;
        if (rt::contains(rt::k(K + 37 /* \"'‘“ */), &rt::slice(&v_why, &V::None, &V::Int(1), &V::None)?)? || rt::truthy(&rt::method(&rt::g(n::G_IMPERATIVE), "match", &[v_why.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTION), "match", &[v_why.clone()], &[])?)) {
            continue 'l74;
        }
        v_why = rt::method(&rt::strip(&rt::index(&rt::method(&rt::g(n::G_SO_ADVICE), "split", &[v_why.clone()], &[])?, &V::Int(0))?)?, "rstrip", &[rt::k(K + 16 /* .,;: */).clone()], &[])?;
        v_why = self::_cut_long(&[v_why.clone()])?;
        if rt::lt(&V::int(rt::len(&rt::split(&v_why)?)?), &V::Int(4))? {
            continue 'l74;
        }
        return Ok(rt::add(&rt::add(rt::k(K + 29 /* because  */), &rt::lower(&rt::index(&v_why, &V::Int(0))?)?)?, &rt::slice(&v_why, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__named_by_definition: rt::Sig = rt::Sig { name: "_named_by_definition", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The clause at its own comma, or "" when it only ends where the character limit is.
///
/// `"...and if that fails make..."` is a cut-off instruction handed back as a reason. A clause
/// that has to be chopped is not a reason this module can stand behind.
pub fn _cut_long(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_head = V::Undef;
    let mut v_at = V::Undef;
    v_words = rt::split(&v_clause)?;
    if rt::le(&V::int(rt::len(&v_words)?), &V::Int(24))? {
        return Ok(v_clause.clone());
    }
    v_head = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &V::None, &V::Int(24), &V::None)?], &[])?;
    v_at = rt::b(B::max, &[rt::method(&v_head, "rfind", &[rt::k(K + 38 /* ,  */).clone()], &[])?, rt::method(&v_head, "rfind", &[rt::k(K + 39 /*  -  */).clone()], &[])?], &[])?;
    if rt::lt(&v_at, &rt::floor_div(&V::int(rt::len(&v_head)?), &V::Int(3))?)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::slice(&v_head, &V::None, &v_at, &V::None)?);
}
static SIG__cut_long: rt::Sig = rt::Sig { name: "_cut_long", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when the answer above says to act now, so the reason is not read out of it.
pub fn _an_answer_to_act_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_last = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_sentence = V::Undef;
    v_said = rt::str(&{ let o75 = rt::get(&v_last, rt::k(K + 4 /* bot */))?; if rt::truthy(&o75) { o75 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ACT_NOW), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    'l77: for x76 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "findall", &[v_said.clone()], &[])?)? {
        v_sentence = x76;
        if (rt::truthy(&rt::method(&rt::g(n::G_ACT_NOW_SOON), "search", &[v_sentence.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL), "search", &[v_sentence.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__an_answer_to_act_on: rt::Sig = rt::Sig { name: "_an_answer_to_act_on", params: &["last"], positional: 1, vararg: false, kwarg: false };

/// The answer's own opening sentence, or "" when it has only one.
pub fn _first_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_parts = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o78 = v_said.clone(); if rt::truthy(&o78) { o78 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_parts = V::list({ let mut l79: Vec<V> = Vec::new();
    for x80 in rt::iter(&rt::method(&rt::g(n::G_END_OF_SENTENCE), "split", &[v_said.clone()], &[])?)? {
    let v_part = x80;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l79.push(rt::strip(&v_part)?);
    }
l79 });
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::method(&rt::index(&v_parts, &V::Int(0))?, "rstrip", &[rt::k(K + 40 /* ,;:-  */).clone()], &[])?);
}
static SIG__first_sentence: rt::Sig = rt::Sig { name: "_first_sentence", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The answer above said shorter, or "" when there is nothing in it to cut down to.
///
/// In order: the answer's opening sentence, cut at a colon or semicolon when that sentence is a
/// long one and the cut is a real clause; the opening sentence itself when it is one; and a clause
/// of the whole answer for an answer that is a single sentence.
///
/// The cut comes first only for a long sentence, because "In short:" in front of a sentence the
/// length of a paragraph is not a short form of anything: "Defrost it when the ice is more than
/// about 5mm thick: switch it off at the wall, move the food into a cool box, and leave bowls of
/// hot water inside with the door shut." was handed back whole behind the frame at 37 words, where
/// the answer two turns up says "I said: Defrost it when the ice is more than about 5mm thick."
/// A sentence short enough to be read again is kept whole even when it has a colon in it, because
/// its own opening is what a person who did not follow it needs ("A cold stays in the nose and
/// throat: a runny nose, sneezing, a sore throat" says more than "A cold stays in the nose and
/// throat."). A clause is only taken when it is a real one - "The things that work: same wake-up
/// time every day..." opens on a label, and handing back "In short: The things that work." is the
/// label and none of the answer.
///
/// Only the answer's own words, in their own order, so a shortened answer cannot be wrong in a
/// way the long one was not.
pub fn _a_shorter_way(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_lead = V::Undef;
    let mut v_first = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_clause = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o81 = v_said.clone(); if rt::truthy(&o81) { o81 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_lead = self::_past_a_lead_in(&[v_said.clone()])?;
    v_first = self::_first_sentence(&[v_lead.clone()])?;
    if rt::truthy(&v_first) {
        v_doing = self::_the_doing_of(&[v_first.clone()])?;
        if rt::truthy(&v_doing) {
            return Ok(v_doing.clone());
        }
        v_clause = self::_a_clause_of(&[v_first.clone()])?;
        if rt::gt(&V::int(rt::len(&rt::split(&v_first)?)?), &rt::g(n::G__A_LONG_SENTENCE))? {
            if (rt::truthy(&v_clause) && rt::le(&rt::mul(&V::int(rt::len(&rt::split(&v_clause)?)?), &rt::g(n::G__A_STRIDE))?, &V::int(rt::len(&rt::split(&v_first)?)?))?) {
                return Ok(v_clause.clone());
            }
            if !rt::eq(&v_lead, &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_said)?], &[])?) {
                return Ok(self::_end_a_sentence(&[v_first.clone()])?);
            }
            return Ok(rt::k(K + 1 /*  */).clone());
        } else {
            if (rt::truthy(&v_clause) && rt::ge(&rt::mul(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(2))?, &V::int(rt::len(&rt::split(&v_first)?)?))?) {
                return Ok(v_clause.clone());
            }
        }
        if rt::le(&V::int(rt::len(&rt::split(&v_first)?)?), &rt::g(n::G_AGAIN_WORDS))? {
            return Ok(self::_end_a_sentence(&[v_first.clone()])?);
        }
        return Ok(v_clause.clone());
    }
    return Ok(self::_a_clause_of(&[self::_past_a_lead_in(&[v_said.clone()])?])?);
}
static SIG__a_shorter_way: rt::Sig = rt::Sig { name: "_a_shorter_way", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The answer without a lead-in sentence in front of it, which is a label and not the answer.
///
/// "Take it in this order. First clear any credit card..." hands back "In short: Take it in this
/// order." when the lead-in is read as the opening: five words that say what the answer is about
/// to do and none of it. A short opening sentence with more after it is stepped over, so the
/// sentence under it is the one kept.
pub fn _past_a_lead_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = V::list({ let mut l82: Vec<V> = Vec::new();
    for x83 in rt::iter(&rt::method(&rt::g(n::G_END_OF_SENTENCE), "split", &[v_said.clone()], &[])?)? {
    let v_part = x83;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l82.push(rt::strip(&v_part)?);
    }
l82 });
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(v_said.clone());
    }
    if rt::ge(&V::int(rt::len(&rt::split(&rt::index(&v_parts, &V::Int(0))?)?)?), &rt::add(&rt::g(n::G__A_CLAUSE_LEAST), &V::Int(2))?)? {
        return Ok(v_said.clone());
    }
    return Ok(rt::strip(&rt::slice(&v_said, &V::int(rt::len(&rt::index(&v_parts, &V::Int(0))?)?), &V::None, &V::None)?)?);
}
static SIG__past_a_lead_in: rt::Sig = rt::Sig { name: "_past_a_lead_in", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The sentence with its full stop, so the frame in front of it reads as a sentence.
pub fn _end_a_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::method(&rt::strip(&{ let o84 = v_text.clone(); if rt::truthy(&o84) { o84 } else { rt::k(K + 1 /*  */).clone() } })?, "rstrip", &[rt::k(K + 40 /* ,;:-  */).clone()], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(if rt::contains(rt::k(K + 41 /* .!? */), &rt::index(&v_text, &V::Int(-1))?)? { v_text.clone() } else { rt::add(&v_text, rt::k(K + 42 /* . */))? });
}
static SIG__end_a_sentence: rt::Sig = rt::Sig { name: "_end_a_sentence", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The first real clause of one long sentence, or "" when it has none worth handing over.
pub fn _a_clause_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_cut = V::Undef;
    v_sentence = rt::strip(&{ let o85 = v_sentence.clone(); if rt::truthy(&o85) { o85 } else { rt::k(K + 1 /*  */).clone() } })?;
    'l87: for x86 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_END), "finditer", &[v_sentence.clone()], &[])?)? {
        v_match = x86;
        v_cut = rt::method(&rt::strip(&rt::slice(&v_sentence, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?, "rstrip", &[rt::k(K + 43 /* ,;:-—  */).clone()], &[])?;
        if rt::lt(&V::int(rt::len(&rt::split(&v_cut)?)?), &rt::add(&rt::g(n::G__A_CLAUSE_LEAST), &V::Int(2))?)? {
            continue 'l87;
        }
        if !rt::truthy(&self::_brackets_closed(&[v_cut.clone()])?) {
            continue 'l87;
        }
        if (!rt::truthy(&self::_carries_a_verb(&[v_cut.clone()])?) || rt::truthy(&self::_leans_back(&[v_cut.clone()])?)) {
            continue 'l87;
        }
        if rt::truthy(&self::_points_at_what_follows(&[v_cut.clone()])?) {
            continue 'l87;
        }
        return Ok(self::_end_a_sentence(&[v_cut.clone()])?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__a_clause_of: rt::Sig = rt::Sig { name: "_a_clause_of", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The half after the sentence's colon when that half is what to do, or "" otherwise.
///
/// Read before the opening cut, because the stride rule below asks whether the opening half is
/// enough of the sentence to stand for it - and the half that says what to do is the answer to
/// "what?" at any length, which is the opposite of the opening half.
pub fn _the_doing_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_cut = V::Undef;
    v_sentence = rt::strip(&{ let o88 = v_sentence.clone(); if rt::truthy(&o88) { o88 } else { rt::k(K + 1 /*  */).clone() } })?;
    'l90: for x89 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_END), "finditer", &[v_sentence.clone()], &[])?)? {
        v_match = x89;
        v_cut = rt::method(&rt::strip(&rt::slice(&v_sentence, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?, "rstrip", &[rt::k(K + 43 /* ,;:-—  */).clone()], &[])?;
        if rt::lt(&V::int(rt::len(&rt::split(&v_cut)?)?), &rt::add(&rt::g(n::G__A_CLAUSE_LEAST), &V::Int(2))?)? {
            continue 'l90;
        }
        if !rt::truthy(&self::_brackets_closed(&[v_cut.clone()])?) {
            continue 'l90;
        }
        if rt::truthy(&self::_points_at_what_follows(&[v_cut.clone()])?) {
            continue 'l90;
        }
        return Ok(self::_end_a_sentence(&[self::_the_half_that_does_it(&[v_cut.clone(), rt::slice(&v_sentence, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?])?])?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_doing_of: rt::Sig = rt::Sig { name: "_the_doing_of", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// True when the half opens on a thing to do rather than on a thing to know.
///
/// The first word is what is read, not any word in the first three: "warm tyres read a few psi
/// high" is a statement with the verb "read" in it, and handing it back as the step for "how do i
/// check my tyre pressure" is the reason rather than the answer.
pub fn _opens_a_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_half = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 44 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o91 = v_half.clone(); if rt::truthy(&o91) { o91 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_DOING), "fullmatch", &[rt::index(&v_words, &V::Int(0))?], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G__A_LEAD_IN), &rt::index(&v_words, &V::Int(0))?)? {
        return Ok(V::Bool({ let mut r92 = false;
        'g92: for x93 in rt::iter(&rt::slice(&v_words, &V::Int(1), &rt::add(&rt::g(n::G__A_DOING_WINDOW), &V::Int(2))?, &V::None)?)? {
        let v_word = x93;
        if rt::truthy(&rt::method(&rt::g(n::G__A_DOING), "fullmatch", &[v_word.clone()], &[])?) { r92 = true; break 'g92; }
        }
r92 }));
    }
    return Ok(V::Bool(false));
}
static SIG__opens_a_doing: rt::Sig = rt::Sig { name: "_opens_a_doing", params: &["half"], positional: 1, vararg: false, kwarg: false };

/// True when a colon half is a clause about the thing rather than a list of the things.
pub fn _says_how_it_works(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_half = a[0].clone();
    let mut v_first = V::Undef;
    v_first = rt::index(&rt::b(B::re_split, &[rt::k(K + 45 /* [,;] */).clone(), rt::str(&{ let o94 = v_half.clone(); if rt::truthy(&o94) { o94 } else { rt::k(K + 1 /*  */).clone() } })], &[])?, &V::Int(0))?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__SAYS_HOW), "search", &[v_first.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__VERB_SHAPE), "search", &[v_first.clone()], &[])?))));
}
static SIG__says_how_it_works: rt::Sig = rt::Sig { name: "_says_how_it_works", params: &["half"], positional: 1, vararg: false, kwarg: false };

/// True when a half is a heading for the list in the other half rather than the doing itself.
pub fn _announces_the_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_half = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ANNOUNCES), "search", &[{ let o95 = v_half.clone(); if rt::truthy(&o95) { o95 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)));
}
static SIG__announces_the_list: rt::Sig = rt::Sig { name: "_announces_the_list", params: &["half"], positional: 1, vararg: false, kwarg: false };

/// True when a half cannot stand alone as a short form: it opens on a pronoun or a participle.
pub fn _needs_its_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    v_words = rt::split(&rt::str(&{ let o96 = v_after.clone(); if rt::truthy(&o96) { o96 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NEEDS_A_SUBJECT), "match", &[rt::index(&v_words, &V::Int(0))?], &[])?) {
        return Ok(V::Bool(true));
    }
    v_first = rt::b(B::re_sub, &[rt::k(K + 46 /* [^a-z] */).clone(), rt::k(K + 1 /*  */).clone(), rt::lower(&rt::index(&v_words, &V::Int(0))?)?], &[])?;
    return Ok(V::Bool((rt::contains(&rt::g(n::G__A_PARTICIPLE), &v_first)? && !rt::contains(rt::k(K + 47), &v_first)?)));
}
static SIG__needs_its_subject: rt::Sig = rt::Sig { name: "_needs_its_subject", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// True when a half is a sentence rather than a list of places or things.
pub fn _carries_a_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_half = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o97 = v_half.clone(); if rt::truthy(&o97) { o97 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&rt::strip(&v_text)?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_DOING), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__VERB_SHAPE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if { let mut r98 = false;
    'g98: for x99 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 44 /* [a-z']+ */).clone(), rt::lower(&v_text)?], &[])?)? {
    let v_word = x99;
    if rt::contains(&rt::g(n::G__A_VERB), &v_word)? { r98 = true; break 'g98; }
    }
r98 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_CAUSE_OPENS), "match", &[v_text.clone()], &[])?)));
}
static SIG__carries_a_verb: rt::Sig = rt::Sig { name: "_carries_a_verb", params: &["half"], positional: 1, vararg: false, kwarg: false };

/// True when a half needs the half before it to mean anything.
///
/// Only in its first few words: "work through the examples with the book open, then close it and do
/// them again" carries its own "them" - the examples - while "Read them, and if half of them bore
/// you" opens on a word with nothing behind it.
pub fn _leans_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_half = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__LEANS_BACK), "search", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&rt::split(&rt::str(&{ let o100 = v_half.clone(); if rt::truthy(&o100) { o100 } else { rt::k(K + 1 /*  */).clone() } }))?, &V::None, &rt::g(n::G__LEANS_BACK_WINDOW), &V::None)?], &[])?], &[])?)));
}
static SIG__leans_back: rt::Sig = rt::Sig { name: "_leans_back", params: &["half"], positional: 1, vararg: false, kwarg: false };

/// True when the half after the colon justifies the half before it rather than completing it.
pub fn _the_reason(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    v_after = rt::str(&{ let o101 = v_after.clone(); if rt::truthy(&o101) { o101 } else { rt::k(K + 1 /*  */).clone() } });
    if (rt::gt(&V::int(rt::len(&rt::split(&v_after)?)?), &rt::g(n::G__A_REASON_LEAST))? || rt::contains(&v_after, rt::k(K + 48 /* , */))? || rt::contains(&v_after, rt::k(K + 49 /* ; */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_carries_a_verb(&[v_after.clone()])?);
}
static SIG__the_reason: rt::Sig = rt::Sig { name: "_the_reason", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// True when the half after the colon opens on an amount or a count.
pub fn _opens_on_a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__OPENS_ON_A_FIGURE), "match", &[rt::str(&{ let o102 = v_after.clone(); if rt::truthy(&o102) { o102 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)));
}
static SIG__opens_on_a_figure: rt::Sig = rt::Sig { name: "_opens_on_a_figure", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// True when the opening is general enough that only the colon half says what to do.
pub fn _names_no_particular(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_CATEGORY), "search", &[{ let o103 = v_before.clone(); if rt::truthy(&o103) { o103 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)));
}
static SIG__names_no_particular: rt::Sig = rt::Sig { name: "_names_no_particular", params: &["before"], positional: 1, vararg: false, kwarg: false };

/// The half of a colon sentence a person who did not follow it needs, or "" for the opening.
///
/// The opening half is kept when it is itself the doing ("Take away the food and the easy way in")
/// or when it carries the figure asked for ("A pound or two, or round it up"). The half after the
/// colon is handed over when the opening only says what is wrong or what a thing is and the doing
/// or the number is on the other side ("A dripping tap is nearly always a worn washer: turn the
/// water off at the valve under the sink").
pub fn _the_half_that_does_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_after = a[1].clone();
    v_before = rt::strip(&{ let o104 = v_before.clone(); if rt::truthy(&o104) { o104 } else { rt::k(K + 1 /*  */).clone() } })?;
    v_after = rt::method(&rt::strip(&{ let o105 = v_after.clone(); if rt::truthy(&o105) { o105 } else { rt::k(K + 1 /*  */).clone() } })?, "rstrip", &[rt::k(K + 40 /* ,;:-  */).clone()], &[])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_after)?)?), &rt::floor_div(&rt::g(n::G__A_CLAUSE_LEAST), &V::Int(2))?)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (!rt::truthy(&self::_carries_a_verb(&[v_after.clone()])?) || rt::truthy(&self::_leans_back(&[v_after.clone()])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&self::_needs_its_subject(&[v_after.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&self::_opens_a_doing(&[v_before.clone()])?) && !rt::truthy(&self::_announces_the_list(&[v_before.clone()])?)) {
        if rt::truthy(&self::_opens_a_doing(&[v_after.clone()])?) {
            if rt::ge(&V::int(rt::len(&rt::split(&v_after)?)?), &V::int(rt::len(&rt::split(&v_before)?)?))? {
                return Ok(rt::add(&rt::method(&rt::slice(&v_after, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_after, &V::Int(1), &V::None, &V::None)?)?);
            }
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        if (rt::truthy(&self::_the_reason(&[v_after.clone()])?) || rt::truthy(&self::_opens_on_a_figure(&[v_after.clone()])?)) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        if (rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE), "search", &[v_before.clone()], &[])?) && !rt::truthy(&self::_opens_on_a_figure(&[v_after.clone()])?)) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        if !rt::truthy(&self::_names_no_particular(&[v_before.clone()])?) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        if rt::truthy(&self::_says_how_it_works(&[v_after.clone()])?) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        return Ok(rt::add(&rt::method(&rt::slice(&v_after, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_after, &V::Int(1), &V::None, &V::None)?)?);
    }
    if rt::truthy(&self::_opens_a_doing(&[v_after.clone()])?) {
        if (rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE), "search", &[v_before.clone()], &[])?) && !rt::truthy(&self::_opens_on_a_figure(&[v_before.clone()])?) && !rt::truthy(&self::_names_no_particular(&[v_before.clone()])?)) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        return Ok(rt::add(&rt::method(&rt::slice(&v_after, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_after, &V::Int(1), &V::None, &V::None)?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__EXPLAINS), "match", &[v_after.clone()], &[])?) {
        if (rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE), "search", &[v_before.clone()], &[])?) && !rt::truthy(&self::_opens_on_a_figure(&[v_after.clone()])?)) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        if !rt::truthy(&self::_names_no_particular(&[v_before.clone()])?) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        if rt::truthy(&self::_the_reason(&[v_after.clone()])?) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        if rt::truthy(&self::_carries_a_verb(&[v_before.clone()])?) {
            return Ok(rt::add(&rt::method(&rt::slice(&v_after, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_after, &V::Int(1), &V::None, &V::None)?)?);
        }
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE), "search", &[v_before.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE), "search", &[v_after.clone()], &[])?)) {
        return Ok(rt::add(&rt::method(&rt::slice(&v_after, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_after, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_half_that_does_it: rt::Sig = rt::Sig { name: "_the_half_that_does_it", params: &["before", "after"], positional: 2, vararg: false, kwarg: false };

/// True when a cut is too short and too vague to be anything but a heading.
pub fn _points_at_what_follows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_cut = a[0].clone();
    v_cut = rt::strip(&{ let o106 = v_cut.clone(); if rt::truthy(&o106) { o106 } else { rt::k(K + 1 /*  */).clone() } })?;
    if rt::truthy(&rt::method(&rt::g(n::G__POINTS_FORWARD_ANY), "search", &[v_cut.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__POINTS_FORWARD), "search", &[v_cut.clone()], &[])?) && rt::lt(&V::int(rt::len(&rt::split(&v_cut)?)?), &rt::g(n::G__POINTS_FORWARD_LEAST))?)));
}
static SIG__points_at_what_follows: rt::Sig = rt::Sig { name: "_points_at_what_follows", params: &["cut"], positional: 1, vararg: false, kwarg: false };

/// True when every bracket in `text` is opened and closed in it.
pub fn _brackets_closed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = { let o107 = v_text.clone(); if rt::truthy(&o107) { o107 } else { rt::k(K + 1 /*  */).clone() } };
    return Ok(V::Bool((rt::eq(&rt::method(&v_text, "count", &[rt::k(K + 53 /* ( */).clone()], &[])?, &rt::method(&v_text, "count", &[rt::k(K + 52 /* ) */).clone()], &[])?) && rt::eq(&rt::method(&v_text, "count", &[rt::k(K + 51 /* [ */).clone()], &[])?, &rt::method(&v_text, "count", &[rt::k(K + 50 /* ] */).clone()], &[])?))));
}
static SIG__brackets_closed: rt::Sig = rt::Sig { name: "_brackets_closed", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the answer names the way out of it, so no part of it can be handed back alone.
pub fn _the_route_is_in_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NO_CUT), "search", &[rt::str(&{ let o108 = v_said.clone(); if rt::truthy(&o108) { o108 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)));
}
static SIG__the_route_is_in_it: rt::Sig = rt::Sig { name: "_the_route_is_in_it", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The reply to a bare "say that again", or None when the line is not one this reads.
///
/// Public because the composer's own repeat pool (`REACTION_REPEAT` in fallback.py) is reached
/// first for "what?" and "huh", and there is no reason for it to say a stock "which bit?" when
/// the answer above can simply be said shorter. When it cannot be said shorter the turn is left
/// to that pool: a stock "which part?" gives the person nothing where the answer's own opening
/// would, and the pool's "I said: <the opening>" is the answer's own words.
pub fn said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_short = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_SAID_AGAIN), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_an_answer_to_act_on(&[self::_last_turn(&[v_memory.clone()])?])?) {
        return Ok(V::None);
    }
    v_short = self::_not_shortened(&[self::_said_above(&[v_memory.clone()])?])?;
    if !rt::truthy(&v_short) {
        return Ok(V::None);
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_AGAIN_SHORTER), v_memory.clone(), v_clean.clone()])?, "replace", &[rt::k(K + 54 /* {short} */).clone(), v_short.clone()], &[])?);
}
static SIG_said_again: rt::Sig = rt::Sig { name: "said_again", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when `reply` is the last answer's own words, shorter, in this module's frame.
///
/// The arbiter's never-repeat rule needs one thing this module knows and it cannot see: whether a
/// candidate that would otherwise be passed over is a second telling of the answer or a cut of
/// it. Every real candidate on a bare repeat is the answer again ("Sure - <the paragraph>"), and
/// the reply this module wrote for the same line is a cut of the same words - so it is the only
/// thing on the table that says anything new, and the arbiter may take it where the whole
/// paragraph is all that is beside it. Only the module's own frame is recognised and only where
/// the words behind it are the answer's own, in their own order, so a stock line that happens to
/// share a phrase is never read as a short form of anything.
pub fn is_the_answer_shorter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_short = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_words = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_size = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o109 = v_reply.clone(); if rt::truthy(&o109) { o109 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_short = rt::k(K + 1 /*  */).clone();
    'l111: for x110 in rt::iter(&rt::g(n::G_REPEAT_LEADS))? {
        v_lead = x110;
        if rt::truthy(&rt::method(&v_text, "startswith", &[v_lead.clone()], &[])?) {
            v_short = rt::slice(&v_text, &V::int(rt::len(&v_lead)?), &V::None, &V::None)?;
            break 'l111;
        }
    }
    if !rt::truthy(&v_short) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 55 /* [a-z0-9']+ */).clone(), rt::lower(&v_short)?], &[])?;
    v_previous = rt::b(B::re_findall, &[rt::k(K + 55 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o112 = v_last.clone(); if rt::truthy(&o112) { o112 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(3))? || rt::lt(&V::int(rt::len(&v_previous)?), &rt::add(&V::int(rt::len(&v_words)?), &V::Int(4))?)?) {
        return Ok(V::Bool(false));
    }
    v_size = V::int(rt::len(&v_words)?);
    return Ok(V::Bool({ let mut r113 = false;
    'g113: for x114 in rt::iter(&rt::b(B::range, &[V::Int(0), rt::add(&rt::sub(&V::int(rt::len(&v_previous)?), &v_size)?, &V::Int(1))?], &[])?)? {
    let v_start = x114;
    if rt::eq(&rt::slice(&v_previous, &v_start, &rt::add(&v_start, &v_size)?, &V::None)?, &v_words) { r113 = true; break 'g113; }
    }
r113 }));
}
static SIG_is_the_answer_shorter: rt::Sig = rt::Sig { name: "is_the_answer_shorter", params: &["reply", "last"], positional: 2, vararg: false, kwarg: false };

/// The answer the person is asking about, or "" when there is not one.
///
/// An answer that is itself a repeat ("From just now: Titanic was built in Belfast...") is read
/// for what it says, not for the frame it came in: shortening the framed line stacked one frame
/// on another ("The gist of it: From just now: Titanic was built in Belfast").
pub fn _said_above(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_last = V::Undef;
    v_last = self::_last_turn(&[v_memory.clone()])?;
    return Ok(self::_unframed(&[rt::str(&{ let o115 = rt::get(&v_last, rt::k(K + 4 /* bot */))?; if rt::truthy(&o115) { o115 } else { rt::k(K + 1 /*  */).clone() } })])?);
}
static SIG__said_above: rt::Sig = rt::Sig { name: "_said_above", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer under a repeat's lead-in ("From just now: ...", "You've got it: ...").
///
/// Every module that hands an answer back puts a lead-in in front of it, and none of those leads
/// is part of the answer: shortening the framed line stacked one frame on another ("The gist of
/// it: From just now: Titanic was built in Belfast"). `bot/memory/another.FRAME` is the one place
/// that reads those leads, so this asks it rather than keeping a list of its own.
pub fn _unframed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_lead = V::Undef;
    let mut v_found = V::Undef;
    v_reply = rt::str(&{ let o116 = v_reply.clone(); if rt::truthy(&o116) { o116 } else { rt::k(K + 1 /*  */).clone() } });
    'l118: for x117 in rt::iter(&rt::g(n::G_REPEAT_LEADS))? {
        v_lead = x117;
        if (rt::truthy(&rt::method(&v_reply, "startswith", &[v_lead.clone()], &[])?) && rt::truthy(&rt::strip(&rt::slice(&v_reply, &V::int(rt::len(&v_lead)?), &V::None, &V::None)?)?)) {
            return Ok(rt::strip(&rt::slice(&v_reply, &V::int(rt::len(&v_lead)?), &V::None, &V::None)?)?);
        }
    }
    v_found = rt::method(&rt::g(crate::memory::another::n::G_FRAME), "match", &[v_reply.clone()], &[])?;
    if (rt::truthy(&v_found) && rt::truthy(&rt::strip(&rt::slice(&v_reply, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?)) {
        return Ok(rt::strip(&rt::slice(&v_reply, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?);
    }
    return Ok({ let o119 = crate::memory::again::unframed(&[v_reply.clone()])?; if rt::truthy(&o119) { o119 } else { v_reply.clone() } });
}
static SIG__unframed: rt::Sig = rt::Sig { name: "_unframed", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The answer said shorter, or "" when the answer is not this module's to shorten.
///
/// The four kinds left alone are the answer that says to act now (its own words are what the
/// person needs), the answer that opens by taking bad news in (a condolence said shorter reads as
/// a form letter), the answer that names the way out (the opening is the harmless half and the
/// route is the sentence that matters), and the answer with nothing in it to cut.
pub fn _not_shortened(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_short = V::Undef;
    let mut v_echo = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_saved = V::Undef;
    v_said = rt::str(&{ let o120 = v_said.clone(); if rt::truthy(&o120) { o120 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::lt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_ANSWER_LONG))? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CARE_ANSWER), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OPENS_ON_CARE), "match", &[{ let o121 = self::_first_sentence(&[v_said.clone()])?; if rt::truthy(&o121) { o121 } else { v_said.clone() } }], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&self::_the_route_is_in_it(&[v_said.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_short = self::_a_shorter_way(&[v_said.clone()])?;
    v_echo = { let o122 = self::_first_sentence(&[self::_past_a_lead_in(&[v_said.clone()])?])?; if rt::truthy(&o122) { o122 } else { v_said.clone() } };
    v_doing = self::_end_a_sentence(&[self::_the_doing_of(&[v_echo.clone()])?])?;
    if (rt::truthy(&v_doing) && rt::eq(&v_short, &v_doing)) {
        v_echo = v_said.clone();
    }
    v_saved = if rt::truthy(&v_short) { rt::sub(&V::int(rt::len(&rt::split(&v_echo)?)?), &V::int(rt::len(&rt::split(&v_short)?)?))? } else { V::Int(0) };
    if (rt::eq(&self::_past_a_lead_in(&[v_said.clone()])?, &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o123 = v_said.clone(); if rt::truthy(&o123) { o123 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?) && rt::lt(&v_saved, &rt::b(B::max, &[rt::g(n::G__A_SAVE_LEAST), rt::floor_div(&V::int(rt::len(&rt::split(&v_echo)?)?), &V::Int(4))?], &[])?)?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_short.clone());
}
static SIG__not_shortened: rt::Sig = rt::Sig { name: "_not_shortened", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Read by the arbiter: on a bare "why" after an answer, the reason is this module's turn.
///
/// The line has no words of its own, so the module that answered first owns it by default and its
/// follow-up path hands the answer above back - "Same as before: <the whole paragraph>". That
/// paragraph is what the person just read, so nothing in it answers the line they typed. This
/// module reads that turn and gives the cause out of it, or says it cannot see one and asks, so
/// the arbiter asks for this declaration before the never-repeat fallback (README.md,
/// "Interface"). It says no to every line that is not a bare why after a substantive answer.
///
/// A card that warns of harm in the next few minutes is not claimed either, so the module that
/// wrote it hands it back whole (see `respond`). A card that says "the same day" is claimed: it is
/// the ordinary GP-this-week answer, and stepping aside for it handed the paragraph back.
///
/// Everything else is claimed even when no reason can be read out of the answer above, because
/// the alternative is not silence: the module that answered first hands its own answer back as
/// "Same as before: <the whole paragraph>", which is the paragraph the person just read. That
/// echo is what this claim exists to stop (it is the one reply the repeat fallback cannot see).
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_last = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o124 = v_text.clone(); if rt::truthy(&o124) { o124 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_SAID_AGAIN), "match", &[v_clean.clone()], &[])?) {
        if rt::truthy(&self::_an_answer_to_act_on(&[self::_last_turn(&[v_memory.clone()])?])?) {
            return Ok(V::Bool(false));
        }
        if !rt::truthy(&self::_not_shortened(&[self::_said_above(&[v_memory.clone()])?])?) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&self::_is_bare_why(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_last = self::_last_turn(&[v_memory.clone()])?;
    if rt::truthy(&self::_an_answer_to_act_on(&[v_last.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_said_the_reason_cannot_be_seen(&[v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&rt::split(&rt::str(&{ let o125 = rt::get(&v_last, rt::k(K + 4 /* bot */))?; if rt::truthy(&o125) { o125 } else { rt::k(K + 1 /*  */).clone() } }))?)?), &rt::g(n::G_ANSWER_LONG))?));
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks about the words the bot just used ("why do you say that").
pub fn asks_about_the_last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_WHY_YOU_SAID_IT), "match", &[rt::strip(&{ let o126 = v_clean.clone(); if rt::truthy(&o126) { o126 } else { rt::k(K + 1 /*  */).clone() } })?], &[])?)));
}
static SIG_asks_about_the_last_answer: rt::Sig = rt::Sig { name: "asks_about_the_last_answer", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The reply to "why do you say that", or None when the line is not one of those.
///
/// It is the bare ask in more words, so the answer is the bare ask's answer: the reason read out
/// of the turn above. The one turn that gets its own reason is a saying ask about an answer that
/// described the bot itself: the reason asked for is the bot's own, and it is said from here
/// rather than left to a pool that no longer reads the line (see WHY_THE_BOT).
///
/// Two answers do not come out of the reason reading, and both are named here rather than handed
/// back to whatever is left, because what is left is the search hedge ("that's beyond what I know
/// well, sorry"): an answer that described the bot (WHY_THE_BOT) and an answer that was care
/// (WHY_CARE). Everything else is the reason, and when the answer above names no cause at all the
/// turn is left exactly as it was rather than turned into "which part of that do you want the why
/// for?" - a shove at a person who has just been told a fact they did not ask about.
///
/// Half of the composer's work is done before this function is reached: a line that says what it
/// is asking about ("why did you say that about my sister") is not this ask at all, and the pool
/// for a question about the bot answers the rest.
pub fn respond_to_a_saying_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_body = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_above = V::Undef;
    let mut v_last = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_THINKS_BACK), "match", &[rt::strip(&{ let o127 = v_clean.clone(); if rt::truthy(&o127) { o127 } else { rt::k(K + 1 /*  */).clone() } })?], &[])?) {
        if !rt::truthy(&rt::get(&self::_the_turn_above(&[v_memory.clone()])?, rt::k(K + 4 /* bot */))?) {
            return Ok(V::None);
        }
        return Ok(self::respond(&[v_clean.clone(), v_memory.clone(), v_understood.clone(), v_body.clone()])?);
    }
    if !rt::truthy(&self::asks_about_the_last_answer(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_said = rt::str(&{ let o128 = rt::get(&self::_the_turn_above(&[v_memory.clone()])?, rt::k(K + 5 /* user */))?; if rt::truthy(&o128) { o128 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_BOT_LINE), "match", &[v_said.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_WHY_THE_BOT), v_memory.clone(), v_clean.clone()])?);
    }
    v_above = rt::str(&{ let o129 = rt::get(&self::_the_turn_above(&[v_memory.clone()])?, rt::k(K + 4 /* bot */))?; if rt::truthy(&o129) { o129 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_CARE_ANSWER), "search", &[v_above.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_WHY_CARE), v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_THE_BOT_DESCRIBED_ITSELF), "search", &[v_above.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_WHY_THE_BOT), v_memory.clone(), v_clean.clone()])?);
    }
    v_last = self::_last_turn(&[v_memory.clone()])?;
    if !rt::truthy(&v_last) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_reason_in(&[v_last.clone(), V::Bool(false)])?) {
        let _ = rt::import_from(crate::memory::ID, "topics")?;
        return Ok(crate::memory::topics::said_again(&[rt::str(&{ let o130 = rt::get(&self::_the_turn_above(&[v_memory.clone()])?, rt::k(K + 4 /* bot */))?; if rt::truthy(&o130) { o130 } else { rt::k(K + 1 /*  */).clone() } }), v_memory.clone(), V::None])?);
    }
    return Ok(self::respond(&[rt::k(K + 36 /* why */).clone(), v_memory.clone(), v_understood.clone(), v_body.clone()])?);
}
static SIG_respond_to_a_saying_ask: rt::Sig = rt::Sig { name: "respond_to_a_saying_ask", params: &["clean", "memory", "understood", "body"], positional: 4, vararg: false, kwarg: false };

/// The last turn, whatever module answered it, or {} when there is none.
pub fn _the_turn_above(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 6 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::dict(rt::Dict::default()));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    return Ok(if rt::isa(&v_last, &[B::dict]) { v_last.clone() } else { V::dict(rt::Dict::default()) });
}
static SIG__the_turn_above: rt::Sig = rt::Sig { name: "_the_turn_above", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The reply to a bare "why" follow-up, or None when the line is not one.
///
/// `clean` is the tidied line, `memory` the conversation so far and `body` the caller's reading
/// of whether the last few lines were about their body. `understood` is unused here and kept so
/// every composer helper takes the same call shape.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_body = a[3].clone();
    let mut v_again = V::Undef;
    let mut v_thinks_back = V::Undef;
    let mut v_last = V::Undef;
    let mut v_act_now = V::Undef;
    let mut v_whole_thing = V::Undef;
    let mut v_reason = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_handed_back = V::Undef;
    v_again = self::said_again(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_again) {
        return Ok(v_again.clone());
    }
    v_thinks_back = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_THINKS_BACK), "match", &[rt::strip(&{ let o133 = v_clean.clone(); if rt::truthy(&o133) { o133 } else { rt::k(K + 1 /*  */).clone() } })?], &[])?));
    if !(rt::truthy(&self::_is_bare_why(&[v_clean.clone()])?) || rt::truthy(&v_thinks_back)) {
        return Ok(V::None);
    }
    v_last = self::_last_turn(&[v_memory.clone()])?;
    if !rt::truthy(&v_last) {
        if rt::truthy(&rt::method(&rt::g(n::G_THE_BOT_DESCRIBED_ITSELF), "search", &[rt::str(&{ let o134 = rt::get(&self::_the_turn_above(&[v_memory.clone()])?, rt::k(K + 4 /* bot */))?; if rt::truthy(&o134) { o134 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) {
            return Ok(crate::compose::pick(&[rt::g(n::G_WHY_THE_BOT), v_memory.clone(), v_clean.clone()])?);
        }
        if rt::truthy(&self::_said_the_reason_cannot_be_seen(&[v_memory.clone()])?) {
            return Ok(crate::compose::pick(&[rt::g(n::G_WHY_AGAIN), v_memory.clone(), v_clean.clone()])?);
        }
        return Ok(V::None);
    }
    v_act_now = self::_an_answer_to_act_on(&[v_last.clone()])?;
    v_whole_thing = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_WRONG), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CAUSING_IT), "search", &[v_clean.clone()], &[])?)));
    if rt::truthy(&rt::method(&rt::g(n::G_WHY_NOT), "search", &[v_clean.clone()], &[])?) {
        v_reason = if rt::truthy(&v_act_now) { rt::k(K + 1 /*  */).clone() } else { self::_a_cause_named_outright(&[v_last.clone()])? };
        if !rt::truthy(&v_reason) {
            if rt::truthy(&self::_about_someone_elses_decision(&[v_memory.clone()])?) {
                return Ok(crate::compose::pick(&[rt::g(n::G_WHY_NOT_ANSWERED), v_memory.clone(), v_clean.clone()])?);
            }
            if rt::truthy(&self::_the_suggestion_was_theirs(&[v_memory.clone()])?) {
                return Ok(crate::compose::pick(&[rt::g(n::G_WHY_NOT_ITS_OWN), v_memory.clone(), v_clean.clone()])?);
            }
            return Ok(crate::compose::pick(&[rt::g(n::G_WHY_NOT_ANSWERED), v_memory.clone(), v_clean.clone()])?);
        }
    } else {
        v_reason = if rt::truthy(&v_act_now) { rt::k(K + 1 /*  */).clone() } else { self::_reason_in(&[v_last.clone(), v_whole_thing.clone()])? };
    }
    if rt::truthy(&v_reason) {
        v_said = if rt::truthy(&rt::method(&rt::lower(&v_reason)?, "startswith", &[rt::k(K + 29 /* because  */).clone()], &[])?) { rt::slice(&v_reason, &V::int(rt::len(rt::k(K + 29 /* because  */))?), &V::None, &V::None)? } else { v_reason.clone() };
        if rt::truthy(&self::_named_as_a_sentence(&[v_last.clone(), v_said.clone()])?) {
            v_pool = rt::g(n::G_WHY_NAMED_SELF);
        } else {
            v_pool = if !rt::is(&v_said, &v_reason) { rt::g(n::G_WHY_NAMED_BECAUSE) } else { rt::g(n::G_WHY_NAMED) };
        }
        v_reply = self::_in_frame(&[crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?, v_said.clone()])?;
        v_reply = if rt::truthy(&rt::method(&v_reply, "endswith", &[rt::k(K + 56).clone()], &[])?) { v_reply.clone() } else { rt::add(&v_reply, rt::k(K + 42 /* . */))? };
        v_reply = rt::add(&rt::method(&rt::index(&v_reply, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_reply, &V::Int(1), &V::None, &V::None)?)?;
        return Ok(v_reply.clone());
    }
    if (rt::truthy(&v_thinks_back) && !rt::truthy(&v_act_now)) {
        let _ = rt::import_from(crate::memory::ID, "topics")?;
        v_handed_back = crate::memory::topics::said_again(&[rt::str(&{ let o135 = rt::get(&self::_the_turn_above(&[v_memory.clone()])?, rt::k(K + 4 /* bot */))?; if rt::truthy(&o135) { o135 } else { rt::k(K + 1 /*  */).clone() } }), v_memory.clone(), V::None])?;
        if rt::truthy(&v_handed_back) {
            return Ok(v_handed_back.clone());
        }
    }
    if rt::truthy(&v_body) {
        return Ok(crate::compose::pick(&[rt::g(n::G_WHY_BODY), v_memory.clone(), v_clean.clone()])?);
    }
    if (!rt::truthy(&v_act_now) && rt::truthy(&v_whole_thing) && rt::truthy(&self::_gave_a_method(&[v_last.clone()])?) && rt::truthy(&self::_reads_a_fault(&[v_last.clone()])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_WHY_METHOD), v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&v_whole_thing) {
        v_pool = if rt::truthy(&self::_reads_a_fault(&[v_last.clone()])?) { rt::g(n::G_WRONG_ANSWERED) } else { rt::g(n::G_WRONG_NOT_A_FAULT) };
        return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_WHY_ANSWERED), v_memory.clone(), v_clean.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["clean", "memory", "understood", "body"], positional: 4, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_again, rt::import_from(crate::memory::ID, "again")?);
    rt::gset(n::G_another, rt::import_from(crate::memory::ID, "another")?);
    rt::gset(n::G_BARE_WHY, rt::pattern(rt::k(K + 57), &V::Int(2))?);
    rt::gset(n::G_CAUSING_IT, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G_WRONG, rt::pattern(rt::k(K + 59), &V::Int(2))?);
    rt::gset(n::G_LIFE, rt::pattern(rt::k(K + 60), &V::Int(2))?);
    rt::gset(n::G__named_as_a_sentence, rt::def(&SIG__named_as_a_sentence, vec![], self::_named_as_a_sentence));
    rt::gset(n::G__reads_a_fault, rt::def(&SIG__reads_a_fault, vec![], self::_reads_a_fault));
    rt::gset(n::G_WHY_NOT, rt::pattern(rt::k(K + 61 /* \\bnot\\b */), &V::Int(2))?);
    rt::gset(n::G_THEIR_DECISION, rt::pattern(rt::k(K + 62), &V::Int(2))?);
    rt::gset(n::G_SAID_NO, rt::pattern(rt::k(K + 63), &V::Int(2))?);
    rt::gset(n::G__about_someone_elses_decision, rt::def(&SIG__about_someone_elses_decision, vec![], self::_about_someone_elses_decision));
    rt::gset(n::G_THEIR_SUGGESTION, rt::pattern(rt::k(K + 64), &V::Int(2))?);
    rt::gset(n::G_SUGGESTED_VERBS, rt::b(B::frozenset, &[rt::k(K + 65).clone()], &[])?);
    rt::gset(n::G__the_suggestion_was_theirs, rt::def(&SIG__the_suggestion_was_theirs, vec![], self::_the_suggestion_was_theirs));
    rt::gset(n::G_ANSWERED, rt::b(B::frozenset, &[rt::k(K + 66).clone()], &[])?);
    rt::gset(n::G_SUBSTANCE, V::Int(8));
    rt::gset(n::G_HEDGED, rt::pattern(rt::k(K + 67), &V::Int(2))?);
    rt::gset(n::G_WHY_ANSWERED, rt::k(K + 68).clone());
    rt::gset(n::G_WHY_BODY, rt::k(K + 69).clone());
    rt::gset(n::G_CAUSE, rt::pattern(rt::k(K + 70), &V::Int(2))?);
    rt::gset(n::G_STEP_VERBS, rt::k(K + 71).clone());
    rt::gset(n::G_SO_ADVICE, rt::pattern(&rt::add(&rt::add(rt::k(K + 72 /* ,? ?so (?= */), &rt::g_checked(n::G_STEP_VERBS, "STEP_VERBS")?)?, rt::k(K + 73 /* \\b) */))?, &V::Int(2))?);
    rt::gset(n::G_DOSE, rt::pattern(rt::k(K + 74), &V::Int(2))?);
    rt::gset(n::G_AND_STEP, rt::pattern(&rt::add(&rt::add(rt::k(K + 75 /* ,? ?and (?=(?!air\\b) */), &rt::g_checked(n::G_STEP_VERBS, "STEP_VERBS")?)?, rt::k(K + 73 /* \\b) */))?, &V::Int(2))?);
    rt::gset(n::G_AND_ADVICE, rt::pattern(rt::k(K + 76 /* ,? ?(?:and|but) (?:it|they|that|this|you|then|if)\\b */), &V::Int(2))?);
    rt::gset(n::G_NEGATIVE, rt::pattern(rt::k(K + 77), &V::Int(2))?);
    rt::gset(n::G_CONDITIONAL, rt::pattern(rt::k(K + 78 /* \\b(?:if|unless|once|when|before|after|until)\\b */), &V::Int(2))?);
    rt::gset(n::G_CONDITIONAL_SENTENCE, rt::pattern(rt::k(K + 79), &V::Int(2))?);
    rt::gset(n::G_INSTRUCTION, rt::pattern(rt::k(K + 80), &V::Int(2))?);
    rt::gset(n::G_PARTS, rt::k(K + 81).clone());
    rt::gset(n::G_SO_REASON, rt::pattern(rt::k(K + 82), &V::Int(2))?);
    rt::gset(n::G_LEADING_MARKER, rt::pattern(rt::k(K + 83 /* ^(?:since|as|so)\\s+(?=\\w) */), &V::Int(2))?);
    rt::gset(n::G_CLAIM_BEFORE_COLON, rt::pattern(rt::k(K + 84), &V::Int(2))?);
    rt::gset(n::G_CLAIM_SUBJECT, rt::pattern(rt::k(K + 85 /* ^\\s*(?:here|there|this|these|those|what|below|following)\\b */), &V::Int(2))?);
    rt::gset(n::G_IMPERATIVE, rt::pattern(rt::k(K + 86), &V::Int(2))?);
    rt::gset(n::G_THE_FIX, rt::pattern(rt::k(K + 87), &V::Int(2))?);
    rt::gset(n::G_NAMED_CAUSE, rt::pattern(rt::k(K + 88 /* \\b(?:the\\s+)?(?:cause|reason)\\s+(?:is|was)\\s+(.+) */), &V::Int(2))?);
    rt::gset(n::G_EXPLAINS, rt::pattern(rt::k(K + 89), &V::Int(2))?);
    rt::gset(n::G_DANGLING, rt::pattern(rt::k(K + 90), &V::Int(2))?);
    rt::gset(n::G_RESULT_NUMBER, rt::pattern(rt::k(K + 91 /* ,\\s*so\\b[^.!?]*\\d */), &V::Int(2))?);
    rt::gset(n::G_CHANGE, rt::pattern(rt::k(K + 92), &V::Int(2))?);
    rt::gset(n::G_WHEN_CAUSE, rt::pattern(rt::k(K + 93 /* \\b(?:when|whenever)\\b */), &V::Int(2))?);
    rt::gset(n::G_SO_FROM_HERE, rt::pattern(rt::k(K + 94 /* ,?\\s+so\\s+|;\\s* */), &V::Int(2))?);
    rt::gset(n::G_WHY_NAMED, rt::k(K + 95).clone());
    rt::gset(n::G_KEEP_CAPITAL, rt::b(B::frozenset, &[rt::k(K + 96).clone()], &[])?);
    rt::gset(n::G__in_frame, rt::def(&SIG__in_frame, vec![], self::_in_frame));
    rt::gset(n::G_WHY_NAMED_BECAUSE, rt::k(K + 97).clone());
    rt::gset(n::G_WHY_NAMED_SELF, rt::k(K + 98).clone());
    rt::gset(n::G_WHY_FRONT, rt::freeze({ let mut t136 = rt::Set::default();
    for x137 in { let mut l138: Vec<V> = Vec::new();
    for x139 in rt::iter(&rt::add(&rt::add(&rt::g_checked(n::G_WHY_NAMED, "WHY_NAMED")?, &rt::g_checked(n::G_WHY_NAMED_BECAUSE, "WHY_NAMED_BECAUSE")?)?, &rt::g_checked(n::G_WHY_NAMED_SELF, "WHY_NAMED_SELF")?)?)? {
    let v_frame = x139;
    l138.push(rt::lower(&rt::strip(&rt::method(&rt::strip(&rt::index(&rt::method(&v_frame, "split", &[rt::k(K + 99 /* { */).clone()], &[])?, &V::Int(0))?)?, "rstrip", &[rt::k(K + 100 /* : */).clone()], &[])?)?)?);
    }
l138 }.into_iter() {
    let v_front = x137;
    if !rt::truthy(&v_front) { continue; }
    let y136 = v_front.clone();
    rt::set_put(&mut t136, y136)?;
    }
t136 }));
    rt::gset(n::G_WHY_END, rt::k(K + 101 /* - that's the reason */).clone());
    rt::gset(n::G_is_a_reason_line, rt::def(&SIG_is_a_reason_line, vec![], self::is_a_reason_line));
    rt::gset(n::G_WHY_AGAIN, rt::k(K + 102).clone());
    rt::gset(n::G_WRONG_ANSWERED, rt::k(K + 103).clone());
    rt::gset(n::G_WRONG_NOT_A_FAULT, rt::k(K + 104).clone());
    rt::gset(n::G_WHY_NOT_ANSWERED, rt::k(K + 105).clone());
    rt::gset(n::G_WHY_NOT_ITS_OWN, rt::k(K + 106).clone());
    rt::gset(n::G__said_the_reason_cannot_be_seen, rt::def(&SIG__said_the_reason_cannot_be_seen, vec![], self::_said_the_reason_cannot_be_seen));
    rt::gset(n::G_THINKS_BACK, rt::pattern(rt::k(K + 107), &V::Int(2))?);
    rt::gset(n::G__is_bare_why, rt::def(&SIG__is_bare_why, vec![], self::_is_bare_why));
    rt::gset(n::G__last_turn, rt::def(&SIG__last_turn, vec![], self::_last_turn));
    rt::gset(n::G_A_NOD_OPENS, rt::pattern(rt::k(K + 108), &V::Int(2))?);
    rt::gset(n::G_A_NOD_IS_SHORT, V::Int(12));
    rt::gset(n::G_THE_REASON_POINTS_AT_THE_ADVICE, rt::pattern(rt::k(K + 109 /* ^(?:because\\s+|since\\s+)?(?:that|this)\\b */), &V::Int(2))?);
    rt::gset(n::G__answered_nothing, rt::def(&SIG__answered_nothing, vec![], self::_answered_nothing));
    rt::gset(n::G_FIRST_SENTENCES, V::Int(2));
    rt::gset(n::G_WHY_METHOD, rt::k(K + 110).clone());
    rt::gset(n::G__gave_a_method, rt::def(&SIG__gave_a_method, vec![], self::_gave_a_method));
    rt::gset(n::G__a_cause_named_outright, rt::def(&SIG__a_cause_named_outright, vec![], self::_a_cause_named_outright));
    rt::gset(n::G__reason_in, rt::def(&SIG__reason_in, vec![V::Undef, V::Bool(false)], self::_reason_in));
    rt::gset(n::G_EXAMPLE_IN_QUOTES, rt::pattern(rt::k(K + 111 /* \"[^\"]{4,}\"|“[^”]{4,}” */), &V::Int(0))?);
    rt::gset(n::G__without_examples, rt::def(&SIG__without_examples, vec![], self::_without_examples));
    rt::gset(n::G__inside_a_quotation, rt::def(&SIG__inside_a_quotation, vec![], self::_inside_a_quotation));
    rt::gset(n::G__a_reason_in, rt::def(&SIG__a_reason_in, vec![V::Undef, V::Bool(false)], self::_a_reason_in));
    rt::gset(n::G_WHAT_IT_TAKES, rt::pattern(rt::k(K + 112), &V::Int(2))?);
    rt::gset(n::G_A_THING_NAMED_BEFORE_A_COLON, rt::pattern(rt::k(K + 113), &V::Int(2))?);
    rt::gset(n::G_A_LEAD_IN, rt::pattern(rt::k(K + 114), &V::Int(2))?);
    rt::gset(n::G_SHORT_OF_A_CAUSE, rt::pattern(rt::k(K + 115), &V::Int(2))?);
    rt::gset(n::G_AFTER_THE_MARK, rt::pattern(rt::k(K + 116 /* ^\\s*(?::| - |; )\\s*(?P<rest>.+)$ */), &V::Int(0))?);
    rt::gset(n::G__is_the_answer_itself, rt::def(&SIG__is_the_answer_itself, vec![], self::_is_the_answer_itself));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__carries_the_fix, rt::def(&SIG__carries_the_fix, vec![], self::_carries_the_fix));
    rt::gset(n::G__trigger_in, rt::def(&SIG__trigger_in, vec![], self::_trigger_in));
    rt::gset(n::G__cause_clause, rt::def(&SIG__cause_clause, vec![], self::_cause_clause));
    rt::gset(n::G_A_GENERAL_CLAIM, rt::pattern(rt::k(K + 117), &V::Int(2))?);
    rt::gset(n::G_ENDS_THE_CLASS, rt::pattern(rt::k(K + 118 /* (?::|,| - | and | so | which | but | worse ) */), &V::Int(2))?);
    rt::gset(n::G_SAYS_WHAT_IT_DOES, rt::pattern(rt::k(K + 119), &V::Int(2))?);
    rt::gset(n::G_A_PLACEHOLDER, rt::b(B::frozenset, &[rt::k(K + 120).clone()], &[])?);
    rt::gset(n::G__the_class_it_belongs_to, rt::def(&SIG__the_class_it_belongs_to, vec![], self::_the_class_it_belongs_to));
    rt::gset(n::G__named_by_definition, rt::def(&SIG__named_by_definition, vec![], self::_named_by_definition));
    rt::gset(n::G__cut_long, rt::def(&SIG__cut_long, vec![], self::_cut_long));
    rt::gset(n::G_ANSWER_LONG, V::Int(18));
    rt::gset(n::G_ACT_NOW, rt::pattern(rt::k(K + 121), &V::Int(2))?);
    rt::gset(n::G_ACT_NOW_SOON, rt::pattern(rt::k(K + 122), &V::Int(2))?);
    rt::gset(n::G_CONDITIONAL, rt::pattern(rt::k(K + 123 /* \\b(?:if|unless|should|in case|any time)\\b */), &V::Int(2))?);
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 124 /* [^.?!;]+[.?!;]? */), &V::Int(0))?);
    rt::gset(n::G__an_answer_to_act_on, rt::def(&SIG__an_answer_to_act_on, vec![], self::_an_answer_to_act_on));
    rt::gset(n::G_SAID_AGAIN, rt::pattern(rt::k(K + 125), &V::Int(2))?);
    rt::gset(n::G_AGAIN_SHORTER, rt::k(K + 126).clone());
    rt::gset(n::G_REPEAT_LEADS, V::tuple({ let mut l140: Vec<V> = Vec::new();
    for x141 in rt::iter(&rt::g_checked(n::G_AGAIN_SHORTER, "AGAIN_SHORTER")?)? {
    let v_frame = x141;
    l140.push(rt::index(&rt::method(&rt::str(&v_frame), "split", &[rt::k(K + 54 /* {short} */).clone()], &[])?, &V::Int(0))?);
    }
l140 }));
    rt::gset(n::G_CLAUSE_END, rt::pattern(rt::k(K + 127 /* :\\s+|;\\s+ */), &V::Int(0))?);
    rt::gset(n::G__A_SAVE_LEAST, V::Int(5));
    rt::gset(n::G__A_CLAUSE_LEAST, V::Int(6));
    rt::gset(n::G__A_LONG_SENTENCE, V::Int(25));
    rt::gset(n::G__A_STRIDE, V::Int(3));
    rt::gset(n::G_AGAIN_WORDS, V::Int(40));
    rt::gset(n::G_NO_CUT, rt::pattern(rt::k(K + 128), &V::Int(2))?);
    rt::gset(n::G_END_OF_SENTENCE, rt::pattern(rt::k(K + 3 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_OPENS_ON_CARE, rt::pattern(rt::k(K + 129), &V::Int(2))?);
    rt::gset(n::G__first_sentence, rt::def(&SIG__first_sentence, vec![], self::_first_sentence));
    rt::gset(n::G__a_shorter_way, rt::def(&SIG__a_shorter_way, vec![], self::_a_shorter_way));
    rt::gset(n::G__past_a_lead_in, rt::def(&SIG__past_a_lead_in, vec![], self::_past_a_lead_in));
    rt::gset(n::G__end_a_sentence, rt::def(&SIG__end_a_sentence, vec![], self::_end_a_sentence));
    rt::gset(n::G__a_clause_of, rt::def(&SIG__a_clause_of, vec![], self::_a_clause_of));
    rt::gset(n::G__the_doing_of, rt::def(&SIG__the_doing_of, vec![], self::_the_doing_of));
    rt::gset(n::G__A_DOING, rt::pattern(rt::k(K + 130), &V::Int(2))?);
    rt::gset(n::G__A_DOING_WINDOW, V::Int(3));
    rt::gset(n::G__A_FIGURE, rt::pattern(rt::k(K + 131), &V::Int(2))?);
    rt::gset(n::G__A_LEAD_IN, rt::b(B::frozenset, &[rt::split(rt::k(K + 132))?], &[])?);
    rt::gset(n::G__opens_a_doing, rt::def(&SIG__opens_a_doing, vec![], self::_opens_a_doing));
    rt::gset(n::G__SAYS_HOW, rt::pattern(rt::k(K + 133), &V::Int(2))?);
    rt::gset(n::G__says_how_it_works, rt::def(&SIG__says_how_it_works, vec![], self::_says_how_it_works));
    rt::gset(n::G__ANNOUNCES, rt::pattern(rt::k(K + 134), &V::Int(2))?);
    rt::gset(n::G__announces_the_list, rt::def(&SIG__announces_the_list, vec![], self::_announces_the_list));
    rt::gset(n::G__NEEDS_A_SUBJECT, rt::pattern(rt::k(K + 135), &V::Int(2))?);
    rt::gset(n::G__A_PARTICIPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 136))?], &[])?);
    rt::gset(n::G__needs_its_subject, rt::def(&SIG__needs_its_subject, vec![], self::_needs_its_subject));
    rt::gset(n::G__VERB_SHAPE, rt::pattern(rt::k(K + 137 /* \\b\\w{4,}(?:ed|ing)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 138))?], &[])?);
    rt::gset(n::G__A_CAUSE_OPENS, rt::pattern(rt::k(K + 139), &V::Int(2))?);
    rt::gset(n::G__carries_a_verb, rt::def(&SIG__carries_a_verb, vec![], self::_carries_a_verb));
    rt::gset(n::G__LEANS_BACK, rt::pattern(rt::k(K + 140), &V::Int(2))?);
    rt::gset(n::G__LEANS_BACK_WINDOW, V::Int(6));
    rt::gset(n::G__leans_back, rt::def(&SIG__leans_back, vec![], self::_leans_back));
    rt::gset(n::G__EXPLAINS, rt::pattern(rt::k(K + 141), &V::Int(2))?);
    rt::gset(n::G__A_REASON_LEAST, V::Int(12));
    rt::gset(n::G__the_reason, rt::def(&SIG__the_reason, vec![], self::_the_reason));
    rt::gset(n::G__OPENS_ON_A_FIGURE, rt::pattern(rt::k(K + 142 /* ^\\s*(?:[£$\\u20ac]\\s*\\d|\\d) */), &V::Int(0))?);
    rt::gset(n::G__opens_on_a_figure, rt::def(&SIG__opens_on_a_figure, vec![], self::_opens_on_a_figure));
    rt::gset(n::G__A_CATEGORY, rt::pattern(rt::k(K + 143), &V::Int(2))?);
    rt::gset(n::G__names_no_particular, rt::def(&SIG__names_no_particular, vec![], self::_names_no_particular));
    rt::gset(n::G__the_half_that_does_it, rt::def(&SIG__the_half_that_does_it, vec![], self::_the_half_that_does_it));
    rt::gset(n::G__POINTS_FORWARD, rt::pattern(rt::k(K + 144 /* \\b(?:it|them|these|those)\\W*$ */), &V::Int(2))?);
    rt::gset(n::G__POINTS_FORWARD_ANY, rt::pattern(rt::k(K + 145 /* \\bthe (?:most|best|worst|biggest|main|first|last|rest)\\W*$ */), &V::Int(2))?);
    rt::gset(n::G__POINTS_FORWARD_LEAST, V::Int(10));
    rt::gset(n::G__points_at_what_follows, rt::def(&SIG__points_at_what_follows, vec![], self::_points_at_what_follows));
    rt::gset(n::G__brackets_closed, rt::def(&SIG__brackets_closed, vec![], self::_brackets_closed));
    rt::gset(n::G__the_route_is_in_it, rt::def(&SIG__the_route_is_in_it, vec![], self::_the_route_is_in_it));
    rt::gset(n::G_said_again, rt::def(&SIG_said_again, vec![], self::said_again));
    rt::gset(n::G_is_the_answer_shorter, rt::def(&SIG_is_the_answer_shorter, vec![], self::is_the_answer_shorter));
    rt::gset(n::G__said_above, rt::def(&SIG__said_above, vec![], self::_said_above));
    rt::gset(n::G__unframed, rt::def(&SIG__unframed, vec![], self::_unframed));
    rt::gset(n::G__not_shortened, rt::def(&SIG__not_shortened, vec![], self::_not_shortened));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_WHY_YOU_SAID_IT, rt::pattern(rt::k(K + 146), &V::Int(2))?);
    rt::gset(n::G_THE_BOT_DESCRIBED_ITSELF, rt::pattern(rt::k(K + 147), &V::Int(2))?);
    rt::gset(n::G_CARE_ANSWER, rt::pattern(rt::k(K + 148), &V::Int(2))?);
    rt::gset(n::G_WHY_CARE, rt::k(K + 149).clone());
    rt::gset(n::G_WHY_THE_BOT, rt::k(K + 150).clone());
    rt::gset(n::G_ABOUT_THE_BOT_LINE, rt::pattern(rt::k(K + 151), &V::Int(2))?);
    rt::gset(n::G_asks_about_the_last_answer, rt::def(&SIG_asks_about_the_last_answer, vec![], self::asks_about_the_last_answer));
    rt::gset(n::G_respond_to_a_saying_ask, rt::def(&SIG_respond_to_a_saying_ask, vec![V::Undef, V::Undef, V::None, V::Bool(false)], self::respond_to_a_saying_ask));
    rt::gset(n::G__the_turn_above, rt::def(&SIG__the_turn_above, vec![], self::_the_turn_above));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![V::Undef, V::Undef, V::None, V::Bool(false)], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
