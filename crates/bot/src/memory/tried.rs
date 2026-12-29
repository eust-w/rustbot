//! Generated from `bot/memory/tried.py` by tools/py2rs.py.
//!
//! A follow-up that says the last answer did not work.
//!
//! "i tried that and it didn't work", "still blocked", "no luck" is about the answer the bot has
//! just given, the way "how long will it take" is. Nothing read it as one, in both directions: the
//! line fell to "Noted! What would be most useful to talk about?" at one end, and at the other the
//! answer modules handed over the same instructions again, word for word - the one thing a friend
//! never does with a problem that has not moved.
//!
//! So this module reads the line as what it is and says the next thing: when the home fix has done
//! all it can, who does it for a living. It only fires on the turn after an answer, and only for a
//! short line, so an ordinary sentence that happens to contain "no luck" ("no luck finding a
//! plumber") is not read as a report on the answer.
//!
//! The trade is looked up from the words of the answer that did not work, not from the new line:
//! "still blocked" after the sink entry has no word of its own to say what is blocked.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 393;
const K: u32 = 65067;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 31511;
    pub const G_you: u32 = 31512;
    pub const G_PEOPLE_AGED: u32 = 31513;
    pub const G_A_PERSON: u32 = 31514;
    pub const G_ANSWER_MODULES: u32 = 31515;
    pub const G_NOT_WORKED: u32 = 31516;
    pub const G_STILL_ONLY: u32 = 31517;
    pub const G_POINTS_AT_IT: u32 = 31518;
    pub const G_TOO_COMMON: u32 = 31519;
    pub const G_TRIED: u32 = 31520;
    pub const G_MADE_IT_WORSE: u32 = 31521;
    pub const G_POINTS_AT_THE_THING: u32 = 31522;
    pub const G_ELSEWHERE: u32 = 31523;
    pub const G_YET: u32 = 31524;
    pub const G_IMPROVED: u32 = 31525;
    pub const G_WORSE: u32 = 31526;
    pub const G_WORD: u32 = 31527;
    pub const G_TRADES: u32 = 31528;
    pub const G_ASK_WHAT_TRIED: u32 = 31529;
    pub const G_STILL_GOING_ON: u32 = 31530;
    pub const G_SAME_STILL: u32 = 31531;
    pub const G_ASK_NEXT: u32 = 31532;
    pub const G_STILL_ASK: u32 = 31533;
    pub const G_END: u32 = 31534;
    pub const G_LEADS: u32 = 31535;
    pub const G_DOING: u32 = 31536;
    pub const G_LEAD_IN: u32 = 31537;
    pub const G_STEP_ALREADY: u32 = 31538;
    pub const G_STEP_TRIED: u32 = 31539;
    pub const G_STEP_LAST: u32 = 31540;
    pub const G_PARTICIPLE: u32 = 31541;
    pub const G_STEP_DONE: u32 = 31542;
    pub const G_STEP_DID: u32 = 31543;
    pub const G_STEP_VAGUE: u32 = 31544;
    pub const G_STEP_EMPTY: u32 = 31545;
    pub const G_STEP_LEADS: u32 = 31546;
    pub const G_ALREADY_LEADS: u32 = 31547;
    pub const G_PAST_WORD: u32 = 31548;
    pub const G_SHORT_PAST: u32 = 31549;
    pub const G_PAST_STEP_ED: u32 = 31550;
    pub const G_PAST_IRREGULAR: u32 = 31551;
    pub const G_DONE_LEADS: u32 = 31552;
    pub const G_PRESENT_LEADS: u32 = 31553;
    pub const G_DOING_WORD: u32 = 31554;
    pub const G_TAIL_WORD: u32 = 31555;
    pub const G_PRONOUN_TAIL: u32 = 31556;
    pub const G_MORE_STEP_VERBS: u32 = 31557;
    pub const G_STEP_WORDS: u32 = 31558;
    pub const G_CLAUSE: u32 = 31559;
    pub const G_words_of: u32 = 31560;
    pub const G_reads_as_not_worked: u32 = 31561;
    pub const G_STILL_STATE: u32 = 31562;
    pub const G_NOT_A_STATE: u32 = 31563;
    pub const G_STILL_ASKS: u32 = 31564;
    pub const G_the_still_state: u32 = 31565;
    pub const G_still_the_state: u32 = 31566;
    pub const G_might_be_a_report: u32 = 31567;
    pub const G_names_a_trade: u32 = 31568;
    pub const G_after_an_answer: u32 = 31569;
    pub const G_last_answer_words: u32 = 31570;
    pub const G_PROBLEM_OR_FIX: u32 = 31571;
    pub const G_asks_for_a_fix: u32 = 31572;
    pub const G_FAULT: u32 = 31573;
    pub const G_HEALTH: u32 = 31574;
    pub const G_MARK: u32 = 31575;
    pub const G_EVIDENCE: u32 = 31576;
    pub const G_BUYING: u32 = 31577;
    pub const G_buying: u32 = 31578;
    pub const G_person_said: u32 = 31579;
    pub const G__the_lines: u32 = 31580;
    pub const G__names: u32 = 31581;
    pub const G_STILL_SPECIFIC: u32 = 31582;
    pub const G_NAMED_TRY: u32 = 31583;
    pub const G_names_a_thing: u32 = 31584;
    pub const G_has_evidence: u32 = 31585;
    pub const G_asked_what_its_doing: u32 = 31586;
    pub const G_already_named: u32 = 31587;
    pub const G__the_answered_line: u32 = 31588;
    pub const G_trade_for: u32 = 31589;
    pub const G_ACTED_SAID: u32 = 31590;
    pub const G_SAY_ADVICE: u32 = 31591;
    pub const G_TOLD_THE_BOT: u32 = 31592;
    pub const G_ACTED_REPLIES: u32 = 31593;
    pub const G_acted_pool: u32 = 31594;
    pub const G_STEP_TAIL_NOUN: u32 = 31595;
    pub const G__up_to_the_contrast: u32 = 31596;
    pub const G__read_step_tried: u32 = 31597;
    pub const G_the_step_tried: u32 = 31598;
    pub const G_PAST_STEP: u32 = 31599;
    pub const G__the_past_step: u32 = 31600;
    pub const G__the_last_answer: u32 = 31601;
    pub const G__stem: u32 = 31602;
    pub const G__step_stems: u32 = 31603;
    pub const G_SAME_STEP: u32 = 31604;
    pub const G__names_it: u32 = 31605;
    pub const G_MOVES: u32 = 31606;
    pub const G__the_move_after: u32 = 31607;
    pub const G__the_move_pieces: u32 = 31608;
    pub const G__clauses: u32 = 31609;
    pub const G__a_step: u32 = 31610;
    pub const G_A_CONDITION: u32 = 31611;
    pub const G__opens_a_step: u32 = 31612;
    pub const G__the_step_after: u32 = 31613;
    pub const G__the_steps_of: u32 = 31614;
    pub const G__list_heads: u32 = 31615;
    pub const G_STEP_TIMING: u32 = 31616;
    pub const G__object_stems: u32 = 31617;
    pub const G_in_the_answer: u32 = 31618;
    pub const G_KEEPS_IT_RIGHT: u32 = 31619;
    pub const G__flat: u32 = 31620;
    pub const G__the_first_step_left: u32 = 31621;
    pub const G__with_its_tail: u32 = 31622;
    pub const G__the_advice_after: u32 = 31623;
    pub const G__walk_answer: u32 = 31624;
    pub const G_reads_as_a_step_done: u32 = 31625;
    pub const G__as_a_lead: u32 = 31626;
    pub const G_next_step_pool: u32 = 31627;
    pub const G_NEXT_LEADS: u32 = 31628;
    pub const G_NEXT_ASK_WORDS: u32 = 31629;
    pub const G__asks_for_the_next_part: u32 = 31630;
    pub const G_next_step_ask_pool: u32 = 31631;
    pub const G__somebody_is_the_subject: u32 = 31632;
    pub const G_still_tail: u32 = 31633;
    pub const G_a_card_is_not_the_answer: u32 = 31634;
    pub const G_still_going_on: u32 = 31635;
    pub const G_reply_for: u32 = 31636;
    pub const G_pool_for: u32 = 31637;
    pub const G_IN_CARE: u32 = 31638;
    pub const G_SHE: u32 = 31639;
    pub const G_HE: u32 = 31640;
    pub const G_STILL_ABOUT_A_PERSON: u32 = 31641;
    pub const G_POINTING: u32 = 31642;
    pub const G_IN_CARE_ASK: u32 = 31643;
    pub const G_IN_CARE_ASK_UNNAMED: u32 = 31644;
    pub const G_IN_CARE_SELF: u32 = 31645;
    pub const G__the_person_word: u32 = 31646;
    pub const G__a_report_on_a_person: u32 = 31647;
    pub const G__in_care: u32 = 31648;
    pub const G_in_care_pool: u32 = 31649;
}


pub fn words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_WORD), "findall", &[rt::method(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 1 /* ’ */).clone(), rt::k(K + 2 /* ' */).clone()], &[])?], &[])?);
}
static SIG_words_of: rt::Sig = rt::Sig { name: "words_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a report that the last answer did not do the job.
pub fn reads_as_not_worked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(14))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ELSEWHERE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_IMPROVED), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WORSE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_YET), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_WORKED), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MADE_IT_WORSE), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_POINTS_AT_THE_THING), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_TRIED), "search", &[v_line.clone()], &[])?)));
}
static SIG_reads_as_not_worked: rt::Sig = rt::Sig { name: "reads_as_not_worked", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The state a "still ..." line reports on the thing, or "" when it is not that report.
///
/// "my shower is cold" then "still cold": the word after "still" belongs to the thing, so the
/// line says the answer has not moved it. The state has to be one the chat has already named - in
/// the person's own line or in the words their line was answered by - which is what keeps the
/// bot's own prose out of it: an answer about films says "sofa", and "still sofa" is nobody's
/// line.
pub fn the_still_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_state = V::Undef;
    let mut v_named = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(7))? || rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 4 /* ? */).clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_STILL_ASKS), "match", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_STILL_STATE), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_state = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&self::words_of(&[rt::method(&v_found, "group", &[rt::k(K + 5 /* state */).clone()], &[])?])?)? {
    let v_word = x3;
    if !!rt::contains(&rt::g(n::G_STEP_EMPTY), &v_word)? { continue; }
    l2.push(v_word.clone());
    }
l2 });
    if (!rt::truthy(&v_state) || { let mut r4 = false;
    'g4: for x5 in rt::iter(&v_state)? {
    let v_word = x5;
    if rt::contains(&rt::g(n::G_NOT_A_STATE), &v_word)? { r4 = true; break 'g4; }
    }
r4 }) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_named = V::set({ let mut t6 = rt::Set::default();
    for x7 in rt::iter(&self::words_of(&[self::person_said(&[v_memory.clone()])?])?)? {
    let v_word = x7;
    let y6 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t6, y6)?;
    }
t6 });
    let z8 = V::set({ let mut t9 = rt::Set::default();
    for x10 in rt::iter(&self::last_answer_words(&[v_memory.clone()])?)? {
    let v_word = x10;
    let y9 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t9, y9)?;
    }
t9 });
    rt::ior(&mut v_named, &z8)?;
    if !{ let mut r11 = false;
    'g11: for x12 in rt::iter(&v_state)? {
    let v_word = x12;
    if rt::contains(&v_named, &self::_stem(&[v_word.clone()])?)? { r11 = true; break 'g11; }
    }
r11 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HEALTH), "search", &[rt::method(rt::k(K + 3 /*   */), "join", &[v_state.clone()], &[])?], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 3 /*   */), "join", &[v_state.clone()], &[])?);
}
static SIG_the_still_state: rt::Sig = rt::Sig { name: "the_still_state", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a short "still ..." line names a state the chat has already named.
pub fn still_the_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::the_still_state(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_still_the_state: rt::Sig = rt::Sig { name: "still_the_state", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn might_be_a_report(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(20))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_NOT_WORKED), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MADE_IT_WORSE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TRIED), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STILL_STATE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STEP_DONE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STEP_DID), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_YET), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NAMED_TRY), "search", &[v_said.clone()], &[])?))));
}
static SIG_might_be_a_report: rt::Sig = rt::Sig { name: "might_be_a_report", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line already hands the thing over to a trade.
pub fn names_a_trade(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v__entry_words = V::Undef;
    let mut v_trade = V::Undef;
    let mut v__needs = V::Undef;
    let mut v_name = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?;
    'l14: for x13 in rt::iter(&rt::g(n::G_TRADES))? {
        let w15 = x13;
        let u15 = rt::unpack(&w15, 3)?;
        v__entry_words = u15[0].clone();
        v_trade = u15[1].clone();
        v__needs = u15[2].clone();
        v_name = rt::lower(&rt::strip(&rt::index(&rt::method(&rt::str(&{ let o16 = v_trade.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 0 /*  */).clone() } }), "split", &[rt::k(K + 6 /* , */).clone()], &[])?, &V::Int(0))?)?)?;
        if (rt::truthy(&v_name) && rt::contains(&v_said, &v_name)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_names_a_trade: rt::Sig = rt::Sig { name: "names_a_trade", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last turn was an answer, so "still blocked" is about that answer.
///
/// A turn where the reply already named a trade counts too: "i tried that" then "it didnt work"
/// is the person reporting twice on the same thing, and the second report is still about an
/// answer. A shrug never counts, so nothing is escalated out of nothing.
pub fn after_an_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_module = V::Undef;
    v_turns = V::list({ let mut l17: Vec<V> = Vec::new();
    for x18 in rt::iter(&{ let o19 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o19) { o19 } else { V::list(vec![]) } })? {
    let v_t = x18;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l17.push(v_t.clone());
    }
l17 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_module = rt::str(&{ let o20 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 8 /* module */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::contains(&rt::g(n::G_ANSWER_MODULES), &v_module)? {
        return Ok(V::Bool(true));
    }
    if !rt::eq_str(&v_module, "chat") {
        return Ok(V::Bool(false));
    }
    if rt::eq(&rt::get(&v_memory, rt::k(K + 10 /* handed_back_step */))?, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o21 = self::names_a_trade(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 11 /* bot */))?])?; if rt::truthy(&o21) { o21 } else { self::asked_what_its_doing(&[v_memory.clone()])? } });
}
static SIG_after_an_answer: rt::Sig = rt::Sig { name: "after_an_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The words the person used for the thing, so the trade can be found from them.
///
/// Only the person's own words: the question that was answered and the words the entry was
/// reached by. The bot's prose is deliberately not read, because it is full of everyday nouns -
/// an answer about films says "a sofa with no planning", and "sofa" would have sent a person
/// whose film did not help off to a dry cleaner.
pub fn last_answer_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_last = V::Undef;
    let mut v_keys = V::Undef;
    v_said = V::list({ let mut l22: Vec<V> = Vec::new();
    for x23 in rt::iter(&self::_the_lines(&[v_memory.clone()])?)? {
    let v_line = x23;
    l22.push(rt::str(&{ let o24 = v_line.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l22 });
    v_last = rt::get(&v_memory, rt::k(K + 12 /* last_answer */))?;
    if rt::isa(&v_last, &[B::dict]) {
        v_keys = rt::get(&v_last, rt::k(K + 13 /* keys */))?;
        if rt::isa(&v_keys, &[B::list, B::tuple, B::set, B::frozenset]) {
            let _ = rt::method(&v_said, "extend", &[rt::generator({ let mut l25: Vec<V> = Vec::new();
            for x26 in rt::iter(&v_keys)? {
            let v_key = x26;
            l25.push(rt::str(&v_key));
            }
l25 })], &[])?;
        }
    }
    return Ok(rt::b(B::set, &[self::words_of(&[rt::method(rt::k(K + 3 /*   */), "join", &[v_said.clone()], &[])?])?], &[])?);
}
static SIG_last_answer_words: rt::Sig = rt::Sig { name: "last_answer_words", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the turn that was answered was a problem or a how-to, not a recommendation.
pub fn asks_for_a_fix(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_before = V::Undef;
    v_turns = V::list({ let mut l27: Vec<V> = Vec::new();
    for x28 in rt::iter(&{ let o29 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o29) { o29 } else { V::list(vec![]) } })? {
    let v_t = x28;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l27.push(v_t.clone());
    }
l27 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_asked = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 14 /* user */))?])?], &[])?;
    if !rt::truthy(&v_asked) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PROBLEM_OR_FIX), "search", &[v_asked.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::gt(&V::int(rt::len(&v_turns)?), &V::Int(1))? {
        v_before = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[rt::get(&rt::index(&v_turns, &V::Int(-2))?, rt::k(K + 14 /* user */))?])?], &[])?;
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PROBLEM_OR_FIX), "search", &[v_before.clone()], &[])?)));
    }
    return Ok(V::Bool(false));
}
static SIG_asks_for_a_fix: rt::Sig = rt::Sig { name: "asks_for_a_fix", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the turn that was answered was about choosing or buying, not about a fault.
pub fn buying(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l30: Vec<V> = Vec::new();
    for x31 in rt::iter(&{ let o32 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o32) { o32 } else { V::list(vec![]) } })? {
    let v_t = x31;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l30.push(v_t.clone());
    }
l30 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_BUYING), "search", &[rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 14 /* user */))?])?], &[])?], &[])?)));
}
static SIG_buying: rt::Sig = rt::Sig { name: "buying", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The person's own last two lines, which are the only evidence for a fault.
///
/// Not the words the answer was reached by: an oven-cleaning entry is reached by "smoke" and
/// "grease", and reading those as a fault sends a person who is cleaning an oven to a repair
/// line. The person's sentence is the one that says whether something has stopped working.
pub fn person_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(rt::join(rt::k(K + 3 /*   */), { let mut l33: Vec<V> = Vec::new();
    for x34 in rt::iter(&self::_the_lines(&[v_memory.clone()])?)? {
    let v_line = x34;
    if !rt::truthy(&v_line) { continue; }
    l33.push(rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_line.clone()])?], &[])?);
    }
l33 })?);
}
static SIG_person_said: rt::Sig = rt::Sig { name: "person_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The person's own lines that can name the thing, newest first.
///
/// The answered line always counts. The line before it counts only when the answered line is
/// itself a report that a fix did not work ("it didnt work", "the reset did nothing"), because
/// that is when the thing was named a turn earlier. When the answered line asks about something
/// of its own the chat has moved on, and a thing from before it is the wrong subject: after "my
/// boiler is broken" / "my kids wont sleep", the report "tried everything" was handed "Then it's
/// past a home fix: a Gas Safe engineer" - an answer about a boiler to a parent asking about a
/// child's sleep.
pub fn _the_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = V::list({ let mut l35: Vec<V> = Vec::new();
    for x36 in rt::iter(&{ let o37 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o37) { o37 } else { V::list(vec![]) } })? {
    let v_t = x36;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l35.push(v_t.clone());
    }
l35 });
    if !rt::truthy(&v_turns) {
        return Ok(V::list(vec![]));
    }
    v_said = V::list(vec![rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 14 /* user */))?]);
    if (rt::gt(&V::int(rt::len(&v_turns)?), &V::Int(1))? && rt::truthy(&self::reads_as_not_worked(&[rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 14 /* user */))?])?], &[])?])?)) {
        let _ = rt::method(&v_said, "append", &[rt::get(&rt::index(&v_turns, &V::Int(-2))?, rt::k(K + 14 /* user */))?], &[])?;
    }
    return Ok(v_said.clone());
}
static SIG__the_lines: rt::Sig = rt::Sig { name: "_the_lines", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the words name the thing: the word itself, its plural or -ing, or a phrase.
///
/// "the washing machine isnt draining" names a washing machine and a drain; the word list holds
/// both "washing machine" (two words, so a whole-token set will never match it) and "drain"
/// (which the line has as "draining").
pub fn _names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_blob = a[1].clone();
    let mut v_entry_words = a[2].clone();
    let mut v_word = V::Undef;
    if rt::truthy(&rt::method(&v_said, "intersection", &[v_entry_words.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    'l39: for x38 in rt::iter(&v_entry_words)? {
        v_word = x38;
        if rt::contains(&v_word, rt::k(K + 3 /*   */))? {
            if rt::contains(&v_blob, &v_word)? {
                return Ok(V::Bool(true));
            }
        } else {
            if (rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))? && { let mut r40 = false;
            'g40: for x41 in rt::iter(&v_said)? {
            let v_token = x41;
            if rt::truthy(&rt::method(&v_token, "startswith", &[v_word.clone()], &[])?) { r40 = true; break 'g40; }
            }
r40 }) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names: rt::Sig = rt::Sig { name: "_names", params: &["said", "blob", "entry_words"], positional: 3, vararg: false, kwarg: false };

/// True when the person's own words name something a home fix could be about.
///
/// "my kids wont eat vegetables" / "ive tried everything" was handed the boiler's next line -
/// "Tell me what it's doing now - still the same, different, or worse" - because "wont" is a
/// fault word and the turn before was an answer. But a child's dinner is not a thing that is
/// doing anything, and the question is the one asked of a machine. The things that can be
/// waiting on a trade are the ones TRADES is made of, so a line that names none of them has
/// nothing for "what is it doing now" to be about and gets no next step from here.
///
/// Only the person's own words count: an answer reached by "grease" or "smoke" is about an
/// oven, and that is not a person saying their oven is broken.
pub fn names_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_blob = V::Undef;
    v_said = rt::b(B::set, &[self::words_of(&[self::person_said(&[v_memory.clone()])?])?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_blob = rt::method(rt::k(K + 3 /*   */), "join", &[rt::b(B::sorted, &[v_said.clone()], &[])?], &[])?;
    return Ok(V::Bool({ let mut r42 = false;
    'g42: for x43 in rt::iter(&rt::g(n::G_TRADES))? {
    let u44 = rt::unpack(&x43, 3)?;
    let v_entry_words = u44[0].clone();
    let v__ = u44[1].clone();
    let v__ = u44[2].clone();
    if rt::truthy(&self::_names(&[v_said.clone(), v_blob.clone(), v_entry_words.clone()])?) { r42 = true; break 'g42; }
    }
r42 }));
}
static SIG_names_a_thing: rt::Sig = rt::Sig { name: "names_a_thing", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when there is something for "what is it doing now" to be about.
///
/// A vague "no luck" after advice about starting to run, cleaning an oven or getting rid of a
/// cold leaves nothing broken to ask about, and "Tell me what it's doing now" then reads as a
/// machine talking about an object. So the question is only asked when the turn that was
/// answered names a fault, or the report says what is still wrong, or names what was tried.
pub fn has_evidence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_report = V::Undef;
    v_turns = V::list({ let mut l45: Vec<V> = Vec::new();
    for x46 in rt::iter(&{ let o47 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o47) { o47 } else { V::list(vec![]) } })? {
    let v_t = x46;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l45.push(v_t.clone());
    }
l45 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_asked = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 14 /* user */))?])?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_FAULT), "search", &[v_asked.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MARK), "search", &[v_asked.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NAMED_TRY), "search", &[v_asked.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_report = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_STILL_SPECIFIC), "search", &[v_report.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NAMED_TRY), "search", &[v_report.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_MADE_IT_WORSE), "search", &[v_report.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_POINTS_AT_THE_THING), "search", &[v_report.clone()], &[])?))));
}
static SIG_has_evidence: rt::Sig = rt::Sig { name: "has_evidence", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the bot's last turn asked what the thing is doing now.
pub fn asked_what_its_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = V::list({ let mut l48: Vec<V> = Vec::new();
    for x49 in rt::iter(&{ let o50 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o50) { o50 } else { V::list(vec![]) } })? {
    let v_t = x49;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l48.push(v_t.clone());
    }
l48 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 11 /* bot */))?])?], &[])?;
    return Ok(V::Bool((rt::contains(&v_said, rt::k(K + 16 /* doing now */))? || rt::contains(&v_said, rt::k(K + 15 /* happens now when you try */))?)));
}
static SIG_asked_what_its_doing: rt::Sig = rt::Sig { name: "asked_what_its_doing", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the last turn already said this trade, so saying it again is a loop.
///
/// "i tried that" then "it didnt work" is a person reporting twice on the same fix; naming the
/// plumber twice reads as not listening. The second report asks what the thing is doing instead.
pub fn already_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_trade = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_name = V::Undef;
    let mut v_said = V::Undef;
    v_turns = V::list({ let mut l51: Vec<V> = Vec::new();
    for x52 in rt::iter(&{ let o53 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o53) { o53 } else { V::list(vec![]) } })? {
    let v_t = x52;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l51.push(v_t.clone());
    }
l51 });
    v_name = rt::lower(&rt::strip(&rt::index(&rt::method(&rt::str(&{ let o54 = v_trade.clone(); if rt::truthy(&o54) { o54 } else { rt::k(K + 0 /*  */).clone() } }), "split", &[rt::k(K + 6 /* , */).clone()], &[])?, &V::Int(0))?)?)?;
    if !rt::truthy(&v_name) {
        return Ok(V::Bool(false));
    }
    v_said = rt::join(rt::k(K + 3 /*   */), { let mut l55: Vec<V> = Vec::new();
    for x56 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
    let v_t = x56;
    if !rt::eq_str(&rt::str(&{ let o57 = rt::get(&v_t, rt::k(K + 8 /* module */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 0 /*  */).clone() } }), "chat") { continue; }
    l55.push(rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[rt::get(&v_t, rt::k(K + 11 /* bot */))?])?], &[])?);
    }
l55 })?;
    return Ok(V::Bool((rt::truthy(&v_name) && rt::contains(&v_said, &v_name)?)));
}
static SIG_already_named: rt::Sig = rt::Sig { name: "already_named", params: &["trade", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line the last answer answered, which says what the turn was about.
pub fn _the_answered_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l58: Vec<V> = Vec::new();
    for x59 in rt::iter(&{ let o60 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o60) { o60 } else { V::list(vec![]) } })? {
    let v_t = x59;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l58.push(v_t.clone());
    }
l58 });
    return Ok(if rt::truthy(&v_turns) { rt::str(&{ let o61 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 14 /* user */))?; if rt::truthy(&o61) { o61 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_answered_line: rt::Sig = rt::Sig { name: "_the_answered_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The trade that takes this over, as a phrase, or None when none fits.
pub fn trade_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_blob = V::Undef;
    let mut v_worse = V::Undef;
    let mut v_about_a_fault = V::Undef;
    let mut v_entry_words = V::Undef;
    let mut v_trade = V::Undef;
    let mut v_needs = V::Undef;
    let mut v_pattern = V::Undef;
    v_said = self::last_answer_words(&[v_memory.clone()])?;
    v_words = self::person_said(&[v_memory.clone()])?;
    v_blob = rt::add(&rt::add(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::b(B::sorted, &[v_said.clone()], &[])?], &[])?, rt::k(K + 3 /*   */))?, &v_words)?;
    v_worse = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_MADE_IT_WORSE), "search", &[v_words.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_POINTS_AT_THE_THING), "search", &[v_words.clone()], &[])?)));
    v_about_a_fault = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_FAULT), "search", &[rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[self::_the_answered_line(&[v_memory.clone()])?])?], &[])?], &[])?));
    'l63: for x62 in rt::iter(&rt::g(n::G_TRADES))? {
        let w64 = x62;
        let u64 = rt::unpack(&w64, 3)?;
        v_entry_words = u64[0].clone();
        v_trade = u64[1].clone();
        v_needs = u64[2].clone();
        if !rt::truthy(&self::_names(&[v_said.clone(), v_blob.clone(), v_entry_words.clone()])?) {
            continue 'l63;
        }
        if rt::is_none(&v_needs) {
            return Ok(v_trade.clone());
        }
        v_pattern = rt::get(&rt::g(n::G_EVIDENCE), &v_needs)?;
        if rt::is_none(&v_pattern) {
            continue 'l63;
        }
        if (rt::truthy(&rt::method(&v_pattern, "search", &[v_words.clone()], &[])?) || (rt::eq_str(&v_needs, "fault") && rt::truthy(&v_worse) && rt::truthy(&v_about_a_fault))) {
            return Ok(v_trade.clone());
        }
    }
    return Ok(V::None);
}
static SIG_trade_for: rt::Sig = rt::Sig { name: "trade_for", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line after advice that was acted on: ask how it went, not what the advice was.
///
/// "what should i say to her" / "i already told her that" was answered with
/// "Got it. Is there anything you'd like a hand with?", which drops the thread. The person has
/// done the thing the bot suggested; the next useful thing a friend says is a question about
/// what happened, and the store already knows the last turn was advice.
pub fn acted_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_asked = V::Undef;
    v_line = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_ACTED_SAID), "match", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TOLD_THE_BOT), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l65: Vec<V> = Vec::new();
    for x66 in rt::iter(&{ let o67 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o67) { o67 } else { V::list(vec![]) } })? {
    let v_t = x66;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l65.push(v_t.clone());
    }
l65 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if rt::eq_str(&rt::str(&{ let o68 = rt::get(&v_last, rt::k(K + 8 /* module */))?; if rt::truthy(&o68) { o68 } else { rt::k(K + 0 /*  */).clone() } }), "safety") {
        return Ok(V::None);
    }
    v_asked = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[rt::get(&v_last, rt::k(K + 14 /* user */))?])?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_SAY_ADVICE), "search", &[v_asked.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_ACTED_REPLIES));
}
static SIG_acted_pool: rt::Sig = rt::Sig { name: "acted_pool", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The step the line names, with a second object kept and a change of subject dropped.
pub fn _up_to_the_contrast(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_what = a[0].clone();
    let mut v_pieces = V::Undef;
    let mut v_head = V::Undef;
    let mut v_joint = V::Undef;
    let mut v_tail = V::Undef;
    v_pieces = rt::b(B::re_split, &[rt::k(K + 19 /* \\s+(but|and|though|although|yet)\\s+ */).clone(), v_what.clone()], &[("maxsplit", V::Int(1)), ("flags", V::Int(2))])?;
    if rt::lt(&V::int(rt::len(&v_pieces)?), &V::Int(3))? {
        return Ok(v_what.clone());
    }
    let w69 = v_pieces.clone();
    let u69 = rt::unpack(&w69, 3)?;
    v_head = u69[0].clone();
    v_joint = u69[1].clone();
    v_tail = u69[2].clone();
    if (rt::eq_str(&rt::lower(&v_joint)?, "and") && rt::truthy(&rt::method(&rt::g(n::G_STEP_TAIL_NOUN), "match", &[rt::strip(&v_tail)?], &[])?)) {
        return Ok(v_what.clone());
    }
    return Ok(v_head.clone());
}
static SIG__up_to_the_contrast: rt::Sig = rt::Sig { name: "_up_to_the_contrast", params: &["what"], positional: 1, vararg: false, kwarg: false };

/// (the step the person says they have done, the shape it was said in) or (None, None).
///
/// "ive tried the plunger" -> "the plunger", "i already restarted the router" -> "restarted the
/// router", "cleaned the filter already" -> "cleaned the filter". None when the line names no
/// step ("tried that" is the report above, not a step of the answer).
pub fn _read_step_tried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_what = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::method(&rt::strip(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o70 = v_text.clone(); if rt::truthy(&o70) { o70 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?, "strip", &[rt::k(K + 21 /* .,! */).clone()], &[])?;
    if (!rt::truthy(&v_line) || rt::contains(&v_line, rt::k(K + 4 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(14))?) {
        return Ok(rt::k(K + 22).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_WORKED), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_IMPROVED), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WORSE), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 22).clone());
    }
    'l72: for x71 in rt::iter(&V::tuple(vec![rt::g(n::G_STEP_ALREADY), rt::g(n::G_STEP_TRIED), rt::g(n::G_STEP_LAST), rt::g(n::G_STEP_DONE), rt::g(n::G_STEP_DID)]))? {
        v_pattern = x71;
        v_found = rt::method(&v_pattern, "match", &[v_line.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l72;
        }
        v_what = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[rt::k(K + 23 /* what */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 24 /*  .,!' */).clone()], &[])?;
        v_what = rt::b(B::re_sub, &[rt::k(K + 25 /* \\s+already$ */).clone(), rt::k(K + 0 /*  */).clone(), v_what.clone()], &[])?;
        v_what = rt::b(B::re_sub, &[rt::k(K + 26 /* ^(?:tried|used)\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), v_what.clone()], &[])?;
        v_what = rt::method(&self::_up_to_the_contrast(&[v_what.clone()])?, "strip", &[rt::k(K + 24 /*  .,!' */).clone()], &[])?;
        v_words = V::list({ let mut l73: Vec<V> = Vec::new();
        for x74 in rt::iter(&self::words_of(&[v_what.clone()])?)? {
        let v_w = x74;
        if !!rt::contains(&rt::g(n::G_STEP_EMPTY), &v_w)? { continue; }
        l73.push(v_w.clone());
        }
l73 });
        if (!rt::truthy(&v_words) || rt::le(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_STEP_VAGUE))?) {
            continue 'l72;
        }
        return Ok(V::tuple(vec![v_what.clone(), v_pattern.clone()]));
    }
    return Ok(rt::k(K + 22).clone());
}
static SIG__read_step_tried: rt::Sig = rt::Sig { name: "_read_step_tried", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The step the person says they have done, as they put it, or None.
pub fn the_step_tried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::index(&self::_read_step_tried(&[v_text.clone()])?, &V::Int(0))?);
}
static SIG_the_step_tried: rt::Sig = rt::Sig { name: "the_step_tried", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The step the line reports in the plain past tense, when it is one of the answer's own.
pub fn _the_past_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_what = V::Undef;
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    v_line = rt::method(&rt::strip(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o75 = v_text.clone(); if rt::truthy(&o75) { o75 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?, "strip", &[rt::k(K + 21 /* .,! */).clone()], &[])?;
    if (!rt::truthy(&v_line) || !rt::truthy(&v_said) || rt::contains(&v_line, rt::k(K + 4 /* ? */))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_WORKED), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_IMPROVED), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WORSE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_PAST_STEP), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_what = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[rt::k(K + 23 /* what */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 24 /*  .,!' */).clone()], &[])?;
    v_what = rt::b(B::re_sub, &[rt::k(K + 25 /* \\s+already$ */).clone(), rt::k(K + 0 /*  */).clone(), v_what.clone()], &[])?;
    v_what = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 27 /* \\s+(?:but|and|though|although|yet)\\s+ */).clone(), v_what.clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 24 /*  .,!' */).clone()], &[])?;
    v_words = V::list({ let mut l76: Vec<V> = Vec::new();
    for x77 in rt::iter(&self::words_of(&[v_what.clone()])?)? {
    let v_w = x77;
    if !!rt::contains(&rt::g(n::G_STEP_EMPTY), &v_w)? { continue; }
    l76.push(v_w.clone());
    }
l76 });
    if rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_first = rt::index(&v_words, &V::Int(0))?;
    if (!rt::contains(&rt::g(n::G_PAST_IRREGULAR), &v_first)? && !(rt::truthy(&rt::method(&rt::g(n::G_PAST_STEP_ED), "match", &[v_first.clone()], &[])?) || rt::contains(&rt::g(n::G_SHORT_PAST), &v_first)?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::in_the_answer(&[v_what.clone(), v_said.clone()])?) {
        return Ok(V::None);
    }
    return Ok(v_what.clone());
}
static SIG__the_past_step: rt::Sig = rt::Sig { name: "_the_past_step", params: &["text", "said"], positional: 2, vararg: false, kwarg: false };

/// The knowledge base's last reply, or "" - the answer a report on it is about.
pub fn _the_last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = V::list({ let mut l78: Vec<V> = Vec::new();
    for x79 in rt::iter(&{ let o80 = rt::get(&{ let o82 = v_memory.clone(); if rt::truthy(&o82) { o82 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* turns */))?; if rt::truthy(&o80) { o80 } else { V::list(vec![]) } })? {
    let v_t = x79;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l78.push(v_t.clone());
    }
l78 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::eq_str(&rt::str(&{ let o83 = rt::get(&v_last, rt::k(K + 8 /* module */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 0 /*  */).clone() } }), "answers") {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::str(&{ let o84 = rt::get(&v_last, rt::k(K + 11 /* bot */))?; if rt::truthy(&o84) { o84 } else { rt::k(K + 0 /*  */).clone() } }));
}
static SIG__the_last_answer: rt::Sig = rt::Sig { name: "_the_last_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The word without its ending, so "topping", "topped" and "top" are the same step.
pub fn _stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_ending = V::Undef;
    'l86: for x85 in rt::iter(rt::k(K + 29))? {
        v_ending = x85;
        if (rt::ge(&rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_ending)?))?, &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?)) {
            v_word = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?;
            if (rt::contains(rt::k(K + 30), &v_ending)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::eq(&rt::index(&v_word, &V::Int(-1))?, &rt::index(&v_word, &V::Int(-2))?)) {
                v_word = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
            }
            break 'l86;
        }
    }
    return Ok(v_word.clone());
}
static SIG__stem: rt::Sig = rt::Sig { name: "_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

pub fn _step_stems(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t87 = rt::Set::default();
    for x88 in rt::iter(&self::words_of(&[v_text.clone()])?)? {
    let v_w = x88;
    if !(!rt::contains(&rt::g(n::G_STEP_EMPTY), &v_w)? && !rt::contains(&rt::g(n::G_STEP_VAGUE), &v_w)?) { continue; }
    let y87 = self::_stem(&[v_w.clone()])?;
    rt::set_put(&mut t87, y87)?;
    }
t87 }));
}
static SIG__step_stems: rt::Sig = rt::Sig { name: "_step_stems", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when this piece of the answer is the step the person has already done.
pub fn _names_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_stems = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_got = V::Undef;
    let mut v_tried = V::Undef;
    'l90: for x89 in rt::iter(&self::words_of(&[v_part.clone()])?)? {
        v_word = x89;
        v_got = self::_stem(&[v_word.clone()])?;
        'l92: for x91 in rt::iter(&v_stems)? {
            v_tried = x91;
            if rt::eq(&v_got, &v_tried) {
                return Ok(V::Bool(true));
            }
            if (rt::ge(&V::int(rt::len(&v_got)?), &V::Int(5))? && rt::truthy(&rt::method(&v_tried, "startswith", &[v_got.clone()], &[])?) && rt::contains(&rt::g(n::G_SAME_STEP), &rt::slice(&v_tried, &V::int(rt::len(&v_got)?), &V::None, &V::None)?)?) {
                return Ok(V::Bool(true));
            }
            if (rt::ge(&V::int(rt::len(&v_tried)?), &V::Int(5))? && rt::truthy(&rt::method(&v_got, "startswith", &[v_tried.clone()], &[])?) && rt::contains(&rt::g(n::G_SAME_STEP), &rt::slice(&v_got, &V::int(rt::len(&v_tried)?), &V::None, &V::None)?)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_it: rt::Sig = rt::Sig { name: "_names_it", params: &["part", "stems"], positional: 2, vararg: false, kwarg: false };

/// The move left in this part once the step the person has done is taken out of it.
pub fn _the_move_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_stems = a[1].clone();
    return Ok(rt::index(&self::_the_move_pieces(&[v_part.clone(), v_stems.clone()])?, &V::Int(1))?);
}
static SIG__the_move_after: rt::Sig = rt::Sig { name: "_the_move_after", params: &["part", "stems"], positional: 2, vararg: false, kwarg: false };

/// The piece that names the step they did, and the moves left after it in the same part.
pub fn _the_move_pieces(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_stems = a[1].clone();
    let mut v_pieces = V::Undef;
    let mut v_best = V::Undef;
    let mut v_last = V::Undef;
    let mut v_i = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_words = V::Undef;
    let mut v_hits = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_left = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_A_CONDITION), "match", &[rt::strip(&rt::str(&{ let o93 = v_part.clone(); if rt::truthy(&o93) { o93 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?) {
        return Ok(rt::k(K + 31).clone());
    }
    v_pieces = V::list({ let mut l94: Vec<V> = Vec::new();
    for x95 in rt::iter(&rt::method(&rt::g(n::G_MOVES), "split", &[rt::str(&{ let o96 = v_part.clone(); if rt::truthy(&o96) { o96 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
    let v_p = x95;
    if !rt::truthy(&rt::method(&v_p, "strip", &[rt::k(K + 32 /*  .,;: */).clone()], &[])?) { continue; }
    l94.push(rt::method(&v_p, "strip", &[rt::k(K + 32 /*  .,;: */).clone()], &[])?);
    }
l94 });
    let p97_0 = V::Int(0);
    let p97_1 = V::None;
    v_best = p97_0;
    v_last = p97_1;
    'l99: for x98 in rt::iter(&rt::b(B::enumerate, &[v_pieces.clone()], &[])?)? {
        let w100 = x98;
        let u100 = rt::unpack(&w100, 2)?;
        v_i = u100[0].clone();
        v_piece = u100[1].clone();
        v_words = rt::b(B::set, &[self::words_of(&[v_piece.clone()])?], &[])?;
        v_hits = rt::b(B::sum, &[rt::generator({ let mut l101: Vec<V> = Vec::new();
        for x102 in rt::iter(&v_stems)? {
        let v_tried = x102;
        if !{ let mut r103 = false;
        'g103: for x104 in rt::iter(&v_words)? {
        let v_w = x104;
        if (rt::eq(&v_w, &v_tried) || (rt::ge(&V::int(rt::len(&v_w)?), &V::Int(5))? && rt::truthy(&rt::method(&v_tried, "startswith", &[v_w.clone()], &[])?) && rt::contains(&rt::g(n::G_SAME_STEP), &rt::slice(&v_tried, &V::int(rt::len(&v_w)?), &V::None, &V::None)?)?) || (rt::ge(&V::int(rt::len(&v_tried)?), &V::Int(5))? && rt::truthy(&rt::method(&v_w, "startswith", &[v_tried.clone()], &[])?) && rt::contains(&rt::g(n::G_SAME_STEP), &rt::slice(&v_w, &V::int(rt::len(&v_tried)?), &V::None, &V::None)?)?)) { r103 = true; break 'g103; }
        }
r103 } { continue; }
        l101.push(V::Int(1));
        }
l101 })], &[])?;
        if (rt::truthy(&v_hits) && rt::ge(&v_hits, &v_best)?) {
            let p105_0 = v_hits.clone();
            let p105_1 = v_i.clone();
            v_best = p105_0;
            v_last = p105_1;
        }
    }
    if rt::is_none(&v_last) {
        return Ok(rt::k(K + 31).clone());
    }
    v_rest = rt::slice(&v_pieces, &rt::add(&v_last, &V::Int(1))?, &V::None, &V::None)?;
    if !rt::truthy(&v_rest) {
        return Ok(V::tuple(vec![rt::index(&v_pieces, &v_last)?, rt::k(K + 0 /*  */).clone()]));
    }
    v_left = rt::method(rt::k(K + 33 /*  and  */), "join", &[v_rest.clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_PRONOUN_TAIL), "match", &[v_left.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_TAIL_WORD), "match", &[v_left.clone()], &[])?) && !rt::truthy(&self::_opens_a_step(&[v_left.clone()])?))) {
        return Ok(V::tuple(vec![rt::index(&v_pieces, &v_last)?, rt::k(K + 0 /*  */).clone()]));
    }
    return Ok(V::tuple(vec![rt::index(&v_pieces, &v_last)?, if rt::truthy(&self::_opens_a_step(&[v_left.clone()])?) { v_left.clone() } else { rt::k(K + 0 /*  */).clone() }]));
}
static SIG__the_move_pieces: rt::Sig = rt::Sig { name: "_the_move_pieces", params: &["part", "stems"], positional: 2, vararg: false, kwarg: false };

/// The move cut where one thing to do ends and the next begins.
pub fn _clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_depth = V::Undef;
    let mut v_chunk = V::Undef;
    let p106_0 = V::list(vec![]);
    let p106_1 = V::list(vec![]);
    let p106_2 = V::Int(0);
    v_out = p106_0;
    v_piece = p106_1;
    v_depth = p106_2;
    'l109: for x107 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE), "split", &[rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o108 = v_text.clone(); if rt::truthy(&o108) { o108 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?)? {
        v_chunk = x107;
        let z110 = rt::sub(&rt::method(&v_chunk, "count", &[rt::k(K + 34 /* ( */).clone()], &[])?, &rt::method(&v_chunk, "count", &[rt::k(K + 35 /* ) */).clone()], &[])?)?;
        rt::iadd(&mut v_depth, &z110)?;
        if (rt::truthy(&v_piece) && rt::gt(&v_depth, &V::Int(0))?) {
            let _ = rt::method(&v_piece, "append", &[v_chunk.clone()], &[])?;
            continue 'l109;
        }
        if rt::truthy(&v_piece) {
            let _ = rt::method(&v_out, "append", &[rt::method(rt::k(K + 36 /* ,  */), "join", &[v_piece.clone()], &[])?], &[])?;
        }
        v_piece = V::list(vec![v_chunk.clone()]);
    }
    if rt::truthy(&v_piece) {
        let _ = rt::method(&v_out, "append", &[rt::method(rt::k(K + 36 /* ,  */), "join", &[v_piece.clone()], &[])?], &[])?;
    }
    return Ok(V::list({ let mut l111: Vec<V> = Vec::new();
    for x112 in rt::iter(&v_out)? {
    let v_p = x112;
    if !rt::truthy(&rt::method(&v_p, "strip", &[rt::k(K + 32 /*  .,;: */).clone()], &[])?) { continue; }
    l111.push(rt::method(&v_p, "strip", &[rt::k(K + 32 /*  .,;: */).clone()], &[])?);
    }
l111 }));
}
static SIG__clauses: rt::Sig = rt::Sig { name: "_clauses", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// One clause as a step: the next thing to do, not the paragraph it came out of.
pub fn _a_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_piece = a[0].clone();
    let mut v_head = V::Undef;
    let mut v_comma = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_step = V::Undef;
    v_piece = rt::method(&v_piece, "strip", &[rt::k(K + 32 /*  .,;: */).clone()], &[])?;
    if rt::gt(&V::int(rt::len(&rt::split(&v_piece)?)?), &rt::g(n::G_STEP_WORDS))? {
        v_head = rt::method(&rt::index(&rt::method(&v_piece, "split", &[rt::k(K + 37 /* :  */).clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 32 /*  .,;: */).clone()], &[])?;
        if (rt::truthy(&v_head) && !rt::eq(&v_head, &v_piece)) {
            v_piece = v_head.clone();
        }
    }
    if (rt::truthy(&v_piece) && rt::gt(&V::int(rt::len(&rt::split(&v_piece)?)?), &rt::g(n::G_STEP_WORDS))?) {
        let w113 = rt::method(&v_piece, "partition", &[rt::k(K + 36 /* ,  */).clone()], &[])?;
        let u113 = rt::unpack(&w113, 3)?;
        v_head = u113[0].clone();
        v_comma = u113[1].clone();
        v_tail = u113[2].clone();
        if (rt::truthy(&v_comma) && rt::truthy(&rt::method(&rt::g(n::G_A_CONDITION), "match", &[v_head.clone()], &[])?)) {
            v_step = rt::method(&rt::index(&rt::method(&v_tail, "split", &[rt::k(K + 36 /* ,  */).clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 32 /*  .,;: */).clone()], &[])?;
            if (rt::truthy(&v_step) && rt::truthy(&self::_opens_a_step(&[v_step.clone()])?)) {
                v_piece = rt::add(&rt::add(&v_head, rt::k(K + 36 /* ,  */))?, &v_step)?;
            }
        }
    }
    if (!rt::truthy(&v_piece) || rt::gt(&V::int(rt::len(&rt::split(&v_piece)?)?), &rt::g(n::G_STEP_WORDS))? || rt::gt(&V::int(rt::len(&v_piece)?), &V::Int(180))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_piece.clone());
}
static SIG__a_step: rt::Sig = rt::Sig { name: "_a_step", params: &["piece"], positional: 1, vararg: false, kwarg: false };

/// True when the piece opens on a doing word, which is what a step looks like.
pub fn _opens_a_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    let mut v_head = V::Undef;
    let mut v_comma = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_rest = V::Undef;
    let _ = rt::import_from(crate::compose::verdict::ID, "IMPERATIVES")?;
    v_words = self::words_of(&[v_part.clone()])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_first = rt::index(&v_words, &V::Int(0))?;
    if (rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &v_first)? || rt::contains(&rt::g(n::G_MORE_STEP_VERBS), &v_first)?) {
        return Ok(V::Bool(true));
    }
    let w115 = rt::method(&rt::strip(&rt::str(&{ let o114 = v_part.clone(); if rt::truthy(&o114) { o114 } else { rt::k(K + 0 /*  */).clone() } }))?, "partition", &[rt::k(K + 36 /* ,  */).clone()], &[])?;
    let u115 = rt::unpack(&w115, 3)?;
    v_head = u115[0].clone();
    v_comma = u115[1].clone();
    v_tail = u115[2].clone();
    if (rt::truthy(&v_comma) && rt::truthy(&rt::method(&rt::g(n::G_A_CONDITION), "match", &[v_head.clone()], &[])?)) {
        v_rest = self::words_of(&[v_tail.clone()])?;
        if (rt::truthy(&v_rest) && (rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &rt::index(&v_rest, &V::Int(0))?)? || rt::contains(&rt::g(n::G_MORE_STEP_VERBS), &rt::index(&v_rest, &V::Int(0))?)?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__opens_a_step: rt::Sig = rt::Sig { name: "_opens_a_step", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// The next step of the answer just given, in its own words, or "".
///
/// Only an answer from the knowledge base is walked: the reply before this line has to hold the
/// steps, and a chat or a safety answer does not. The step named has to be in that answer, so a
/// line about something else entirely is left to the modules that can answer it.
pub fn _the_step_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = V::list({ let mut l116: Vec<V> = Vec::new();
    for x117 in rt::iter(&{ let o118 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o118) { o118 } else { V::list(vec![]) } })? {
    let v_t = x117;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l116.push(v_t.clone());
    }
l116 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::eq_str(&rt::str(&{ let o119 = rt::get(&v_last, rt::k(K + 8 /* module */))?; if rt::truthy(&o119) { o119 } else { rt::k(K + 0 /*  */).clone() } }), "answers") {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(self::_walk_answer(&[rt::str(&{ let o120 = rt::get(&v_last, rt::k(K + 11 /* bot */))?; if rt::truthy(&o120) { o120 } else { rt::k(K + 0 /*  */).clone() } }), v_thing.clone(), V::Bool(true)])?);
}
static SIG__the_step_after: rt::Sig = rt::Sig { name: "_the_step_after", params: &["thing", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer cut into the pieces that could be a step, in the order it was written.
pub fn _the_steps_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_piece = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "repeat")?;
    if !rt::truthy(&v_said) {
        return Ok(V::list(vec![]));
    }
    v_parts = V::list(vec![]);
    'l122: for x121 in rt::iter(&rt::method(&rt::g(crate::memory::repeat::n::G_SENTENCE), "split", &[rt::strip(&rt::str(&v_said))?], &[])?)? {
        v_sentence = x121;
        'l124: for x123 in rt::iter(&self::_clauses(&[v_sentence.clone()])?)? {
            v_clause = x123;
            v_piece = self::_a_step(&[v_clause.clone()])?;
            if (rt::truthy(&v_piece) && !rt::contains(&v_parts, &v_piece)?) {
                let _ = rt::method(&v_parts, "append", &[v_piece.clone()], &[])?;
            }
        }
    }
    return Ok(v_parts.clone());
}
static SIG__the_steps_of: rt::Sig = rt::Sig { name: "_the_steps_of", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The pieces that only introduce the list that follows them.
///
/// "Change a few things you can keep doing rather than going on a diet: fill half the plate with
/// vegetables, ..." opens on a doing word, so the walk read the heading as a step of its own and
/// handed it back as the next thing to do - a sentence with nothing in it to act on, given to a
/// person who had just said the walking was already part of their day. A sentence that ends at a
/// colon is a heading, not a step (`_the_steps_of` cuts the items of the list into parts of their
/// own, which are the steps).
pub fn _list_heads(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_heads = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_head = V::Undef;
    let mut v_colon = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_piece = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "repeat")?;
    v_heads = rt::b(B::set, &[], &[])?;
    'l127: for x125 in rt::iter(&rt::method(&rt::g(crate::memory::repeat::n::G_SENTENCE), "split", &[rt::strip(&rt::str(&{ let o126 = v_said.clone(); if rt::truthy(&o126) { o126 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
        v_sentence = x125;
        let w128 = rt::method(&v_sentence, "partition", &[rt::k(K + 38 /* : */).clone()], &[])?;
        let u128 = rt::unpack(&w128, 3)?;
        v_head = u128[0].clone();
        v_colon = u128[1].clone();
        v_rest = u128[2].clone();
        if (!rt::truthy(&v_colon) || !rt::truthy(&rt::strip(&v_rest)?)) {
            continue 'l127;
        }
        'l130: for x129 in rt::iter(&self::_clauses(&[v_head.clone()])?)? {
            v_clause = x129;
            v_piece = self::_a_step(&[v_clause.clone()])?;
            if rt::truthy(&v_piece) {
                let _ = rt::method(&v_heads, "add", &[self::_flat(&[v_piece.clone()])?], &[])?;
            }
        }
    }
    return Ok(v_heads.clone());
}
static SIG__list_heads: rt::Sig = rt::Sig { name: "_list_heads", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The words of a step that name the thing it is done to, leaving out the doing word.
pub fn _object_stems(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_w = V::Undef;
    v_out = rt::b(B::set, &[], &[])?;
    'l132: for x131 in rt::iter(&self::words_of(&[v_text.clone()])?)? {
        v_w = x131;
        if (rt::contains(&rt::g(n::G_STEP_EMPTY), &v_w)? || rt::contains(&rt::g(n::G_STEP_VAGUE), &v_w)? || rt::contains(&rt::g(n::G_STEP_TIMING), &v_w)?) {
            continue 'l132;
        }
        if (rt::contains(&rt::g(n::G_PAST_IRREGULAR), &v_w)? || rt::contains(&rt::g(n::G_SHORT_PAST), &v_w)? || rt::truthy(&rt::method(&rt::g(n::G_PAST_STEP_ED), "match", &[v_w.clone()], &[])?)) {
            continue 'l132;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_DOING_WORD), "match", &[v_w.clone()], &[])?) {
            continue 'l132;
        }
        let _ = rt::method(&v_out, "add", &[self::_stem(&[v_w.clone()])?], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__object_stems: rt::Sig = rt::Sig { name: "_object_stems", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when one of these pieces names what the person says they have done.
pub fn in_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_stems = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_objects = V::Undef;
    v_stems = self::_step_stems(&[v_thing.clone()])?;
    if !rt::truthy(&v_stems) {
        return Ok(V::Bool(false));
    }
    v_parts = self::_the_steps_of(&[v_said.clone()])?;
    if !{ let mut r133 = false;
    'g133: for x134 in rt::iter(&v_parts)? {
    let v_part = x134;
    if rt::truthy(&self::_names_it(&[v_part.clone(), v_stems.clone()])?) { r133 = true; break 'g133; }
    }
r133 } {
        return Ok(V::Bool(false));
    }
    v_objects = self::_object_stems(&[v_thing.clone()])?;
    if rt::truthy(&v_objects) {
        return Ok(V::Bool({ let mut r135 = false;
        'g135: for x136 in rt::iter(&v_parts)? {
        let v_part = x136;
        if rt::truthy(&self::_names_it(&[v_part.clone(), v_objects.clone()])?) { r135 = true; break 'g135; }
        }
r135 }));
    }
    return Ok(V::Bool(true));
}
static SIG_in_the_answer: rt::Sig = rt::Sig { name: "in_the_answer", params: &["thing", "said"], positional: 2, vararg: false, kwarg: false };

pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o137 = v_text.clone(); if rt::truthy(&o137) { o137 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 32 /*  .,;: */).clone()], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The answer's first step that has not been handed back yet, or "".
///
/// `after` is the step the bot has just given: asked what comes next, only the parts after it
/// are the answer. Without it the walk wraps back to the top of the answer and hands over the
/// part they have already been given - "then what" after "pull the gunk out" got "Start with a
/// plunger over the plughole" again instead of the kettle of hot water that comes after it.
/// Asked for the next part twice on an answer with no step after the ones given, the walk has
/// nothing left to hand over and the line fell to a pool that repeated the whole first sentence
/// of the answer with a lead on it. The answer's own step one is what a person who asks again is
/// owed, said once, without the step they have done inside it.
pub fn _the_first_step_left(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_seen = a[1].clone();
    let mut v_after = a[2].clone();
    let mut v_heads = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_where = V::Undef;
    let mut v_i = V::Undef;
    let mut v_part = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_joined = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "repeat")?;
    v_heads = self::_list_heads(&[v_said.clone()])?;
    v_parts = self::_the_steps_of(&[v_said.clone()])?;
    if rt::truthy(&v_after) {
        v_where = self::_flat(&[v_after.clone()])?;
        'l139: for x138 in rt::iter(&rt::b(B::enumerate, &[v_parts.clone()], &[])?)? {
            let w140 = x138;
            let u140 = rt::unpack(&w140, 2)?;
            v_i = u140[0].clone();
            v_part = u140[1].clone();
            v_flat = self::_flat(&[v_part.clone()])?;
            if (rt::truthy(&v_where) && (rt::eq(&v_flat, &v_where) || rt::contains(&v_flat, &v_where)? || rt::contains(&v_where, &v_flat)?)) {
                v_parts = rt::slice(&v_parts, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?;
                break 'l139;
            }
        }
    }
    'l142: for x141 in rt::iter(&v_parts)? {
        v_part = x141;
        v_flat = self::_flat(&[v_part.clone()])?;
        if rt::contains(&v_heads, &v_flat)? {
            continue 'l142;
        }
        if { let mut r143 = false;
        'g143: for x144 in rt::iter(&v_seen)? {
        let v_was = x144;
        if (rt::eq(&v_flat, &v_was) || rt::contains(&v_flat, &v_was)?) { r143 = true; break 'g143; }
        }
r143 } {
            continue 'l142;
        }
        if (rt::truthy(&self::_opens_a_step(&[v_part.clone()])?) && rt::truthy(&crate::memory::repeat::_says_what_to_do(&[v_part.clone()])?)) {
            return Ok(v_part.clone());
        }
        v_joined = rt::b(B::re_sub, &[rt::k(K + 39 /* ^(?:and|but|or)\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), v_flat.clone()], &[("flags", V::Int(2))])?;
        if (rt::truthy(&rt::method(&rt::g(n::G_A_CONDITION), "match", &[v_joined.clone()], &[])?) && rt::truthy(&crate::memory::repeat::_says_what_to_do(&[v_joined.clone()])?)) {
            if !rt::eq(&v_joined, &v_flat) {
                v_joined = rt::add(&rt::method(&rt::slice(&v_joined, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_joined, &V::Int(1), &V::None, &V::None)?)?;
            }
            return Ok(v_joined.clone());
        }
    }
    if rt::truthy(&v_after) {
        'l146: for x145 in rt::iter(&v_parts)? {
            v_part = x145;
            v_flat = self::_flat(&[v_part.clone()])?;
            if (rt::contains(&v_heads, &v_flat)? || { let mut r147 = false;
            'g147: for x148 in rt::iter(&v_seen)? {
            let v_was = x148;
            if (rt::eq(&v_flat, &v_was) || rt::contains(&v_flat, &v_was)?) { r147 = true; break 'g147; }
            }
r147 }) {
                continue 'l146;
            }
            if rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_ASKING_THEM), "search", &[v_part.clone()], &[])?) {
                continue 'l146;
            }
            if rt::truthy(&crate::memory::repeat::_says_what_to_do(&[v_part.clone()])?) {
                return Ok(v_part.clone());
            }
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_first_step_left: rt::Sig = rt::Sig { name: "_the_first_step_left", params: &["said", "seen", "after"], positional: 3, vararg: false, kwarg: false };

/// The step and the part after it, when the answer wrote them as one instruction.
///
/// "Skip the chemical cleaner until last, and fill the trap with a hair collector so it does not
/// come back" is one sentence of the answer, and the walk handed over the first half alone. The
/// person who had tried the plunger was told to skip the cleaner and lost the hair collector.
/// Only a part that itself says what to do is joined, and only into one sentence.
pub fn _with_its_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_parts = a[1].clone();
    let mut v_i = a[2].clone();
    let mut v_nxt = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "repeat")?;
    if !rt::eq(&rt::add(&v_i, &V::Int(2))?, &V::int(rt::len(&v_parts)?)) {
        return Ok(v_part.clone());
    }
    v_nxt = rt::index(&v_parts, &rt::add(&v_i, &V::Int(1))?)?;
    if (!rt::truthy(&crate::memory::repeat::_says_what_to_do(&[v_nxt.clone()])?) || rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_ASKING_THEM), "search", &[v_nxt.clone()], &[])?)) {
        return Ok(v_part.clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_CONDITION), "match", &[v_nxt.clone()], &[])?) || rt::contains(&self::_list_heads(&[v_nxt.clone()])?, &self::_flat(&[v_nxt.clone()])?)?) {
        return Ok(v_part.clone());
    }
    if rt::gt(&rt::add(&V::int(rt::len(&self::words_of(&[v_part.clone()])?)?), &V::int(rt::len(&self::words_of(&[v_nxt.clone()])?)?))?, &V::Int(40))? {
        return Ok(v_part.clone());
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::method(&v_part, "rstrip", &[rt::k(K + 32 /*  .,;: */).clone()], &[])?, rt::k(K + 40 /* , and  */))?, &rt::lower(&rt::slice(&v_nxt, &V::None, &V::Int(1), &V::None)?)?)?, &rt::slice(&v_nxt, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__with_its_tail: rt::Sig = rt::Sig { name: "_with_its_tail", params: &["part", "parts", "i"], positional: 3, vararg: false, kwarg: false };

/// The answer's own line on keeping the thing right, among the parts still to be used.
pub fn _the_advice_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_parts = a[0].clone();
    let mut v_part = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "repeat")?;
    let _ = rt::import_from(crate::memory::ID, "topics")?;
    'l150: for x149 in rt::iter(&rt::b(B::reversed, &[v_parts.clone()], &[])?)? {
        v_part = x149;
        if rt::lt(&V::int(rt::len(&self::words_of(&[v_part.clone()])?)?), &V::Int(5))? {
            continue 'l150;
        }
        if rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_ASKING_THEM), "search", &[v_part.clone()], &[])?) {
            continue 'l150;
        }
        if rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_part.clone()], &[])?) {
            continue 'l150;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_PRONOUN_TAIL), "match", &[v_part.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_TAIL_WORD), "match", &[v_part.clone()], &[])?) && !rt::truthy(&self::_opens_a_step(&[v_part.clone()])?))) {
            continue 'l150;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_KEEPS_IT_RIGHT), "search", &[v_part.clone()], &[])?) {
            return Ok(v_part.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_advice_after: rt::Sig = rt::Sig { name: "_the_advice_after", params: &["parts"], positional: 1, vararg: false, kwarg: false };

/// The first step of this answer after the part that names what they have done, or "".
///
/// `wrap` is off for the ask after a step the bot has already handed over: two steps on, the
/// answer's first step is one the person has had or has done ("what else can i try" after the
/// plunger was handed back is the kettle, not the plunger again).
pub fn _walk_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_wrap = a[2].clone();
    let mut v_parts = V::Undef;
    let mut v_stems = V::Undef;
    let mut v_heads = V::Undef;
    let mut v_start = V::Undef;
    let mut v_theirs_is_a_step = V::Undef;
    let mut v_i = V::Undef;
    let mut v_part = V::Undef;
    let mut v_named = V::Undef;
    let mut v_move = V::Undef;
    let mut v_advice = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "repeat")?;
    let _ = rt::import_from(crate::memory::ID, "topics")?;
    v_parts = self::_the_steps_of(&[v_said.clone()])?;
    v_stems = self::_step_stems(&[v_thing.clone()])?;
    if (!rt::truthy(&v_parts) || !rt::truthy(&v_stems)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_heads = self::_list_heads(&[v_said.clone()])?;
    if !{ let mut r151 = false;
    'g151: for x152 in rt::iter(&v_parts)? {
    let v_part = x152;
    if rt::truthy(&self::_names_it(&[v_part.clone(), v_stems.clone()])?) { r151 = true; break 'g151; }
    }
r151 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_start = V::Int(0);
    v_theirs_is_a_step = V::Bool(false);
    'l154: for x153 in rt::iter(&rt::b(B::enumerate, &[v_parts.clone()], &[])?)? {
        let w155 = x153;
        let u155 = rt::unpack(&w155, 2)?;
        v_i = u155[0].clone();
        v_part = u155[1].clone();
        if rt::truthy(&self::_names_it(&[v_part.clone(), v_stems.clone()])?) {
            let w156 = self::_the_move_pieces(&[v_part.clone(), v_stems.clone()])?;
            let u156 = rt::unpack(&w156, 2)?;
            v_named = u156[0].clone();
            v_move = u156[1].clone();
            if (rt::truthy(&v_move) && rt::truthy(&crate::memory::repeat::_says_what_to_do(&[v_move.clone()])?)) {
                return Ok(v_move.clone());
            }
            v_theirs_is_a_step = { let o157 = self::_opens_a_step(&[v_part.clone()])?; if rt::truthy(&o157) { o157 } else { self::_opens_a_step(&[v_named.clone()])? } };
            v_start = rt::add(&v_i, &V::Int(1))?;
            break 'l154;
        }
    }
    if !rt::truthy(&v_theirs_is_a_step) {
        return Ok(if !rt::truthy(&v_wrap) { self::_the_advice_after(&[rt::slice(&v_parts, &v_start, &V::None, &V::None)?])? } else { rt::k(K + 0 /*  */).clone() });
    }
    'l159: for x158 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_parts, &v_start, &V::None, &V::None)?, v_start.clone()], &[])?)? {
        let w160 = x158;
        let u160 = rt::unpack(&w160, 2)?;
        v_i = u160[0].clone();
        v_part = u160[1].clone();
        if rt::truthy(&self::_names_it(&[v_part.clone(), v_stems.clone()])?) {
            v_move = self::_the_move_after(&[v_part.clone(), v_stems.clone()])?;
            if (rt::truthy(&v_move) && rt::truthy(&crate::memory::repeat::_says_what_to_do(&[v_move.clone()])?)) {
                return Ok(v_move.clone());
            }
            continue 'l159;
        }
        if rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_ASKING_THEM), "search", &[v_part.clone()], &[])?) {
            continue 'l159;
        }
        if rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_part.clone()], &[])?) {
            continue 'l159;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_PRONOUN_TAIL), "match", &[v_part.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_TAIL_WORD), "match", &[v_part.clone()], &[])?) && !rt::truthy(&self::_opens_a_step(&[v_part.clone()])?))) {
            continue 'l159;
        }
        if rt::contains(&v_heads, &self::_flat(&[v_part.clone()])?)? {
            continue 'l159;
        }
        if rt::truthy(&self::_opens_a_step(&[v_part.clone()])?) {
            return Ok(self::_with_its_tail(&[v_part.clone(), v_parts.clone(), v_i.clone()])?);
        }
    }
    if !rt::truthy(&v_wrap) {
        v_advice = self::_the_advice_after(&[rt::slice(&v_parts, &v_start, &V::None, &V::None)?])?;
        if rt::truthy(&v_advice) {
            return Ok(v_advice.clone());
        }
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l162: for x161 in rt::iter(&rt::slice(&v_parts, &V::None, &rt::b(B::max, &[rt::sub(&v_start, &V::Int(1))?, V::Int(0)], &[])?, &V::None)?)? {
        v_part = x161;
        if (rt::truthy(&rt::method(&rt::g(n::G_PRONOUN_TAIL), "match", &[v_part.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_TAIL_WORD), "match", &[v_part.clone()], &[])?) && !rt::truthy(&self::_opens_a_step(&[v_part.clone()])?))) {
            continue 'l162;
        }
        if rt::contains(&v_heads, &self::_flat(&[v_part.clone()])?)? {
            continue 'l162;
        }
        if (rt::truthy(&self::_opens_a_step(&[v_part.clone()])?) && rt::truthy(&crate::memory::repeat::_says_what_to_do(&[v_part.clone()])?)) {
            return Ok(v_part.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__walk_answer: rt::Sig = rt::Sig { name: "_walk_answer", params: &["said", "thing", "wrap"], positional: 3, vararg: false, kwarg: false };

/// True when the line says a step of the answer just given is done, whatever comes next.
///
/// `next_step_pool` hands over the step after it; this says only that the line is a report on
/// the answer, so a fact entry about a different thing cannot take the turn. Both are needed:
/// an answer whose last step is the one they did has no step after it to hand over, and the line
/// still is not a question about the world.
pub fn reads_as_a_step_done(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v__shape = V::Undef;
    let mut v_said = V::Undef;
    let mut v_walk = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&v_memory)) {
        return Ok(V::Bool(false));
    }
    let w163 = self::_read_step_tried(&[v_text.clone()])?;
    let u163 = rt::unpack(&w163, 2)?;
    v_thing = u163[0].clone();
    v__shape = u163[1].clone();
    v_said = self::_the_last_answer(&[v_memory.clone()])?;
    if !rt::truthy(&v_thing) {
        v_thing = self::_the_past_step(&[v_text.clone(), v_said.clone()])?;
        if !rt::truthy(&v_thing) {
            return Ok(V::Bool(false));
        }
    } else {
        if (rt::truthy(&v_said) && !rt::truthy(&self::in_the_answer(&[v_thing.clone(), v_said.clone()])?)) {
            return Ok(V::Bool(false));
        }
    }
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_walk = self::_walk_answer(&[v_said.clone(), v_thing.clone(), V::Bool(true)])?;
    if rt::truthy(&v_walk) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::le(&V::int(rt::len(&self::_the_steps_of(&[v_said.clone()])?)?), &V::Int(1))?));
}
static SIG_reads_as_a_step_done: rt::Sig = rt::Sig { name: "reads_as_a_step_done", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The lead filled in: the step opens lower down when it follows a comma.
pub fn _as_a_lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lead = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_step = a[2].clone();
    let mut v_first = V::Undef;
    let mut v_reply = V::Undef;
    v_thing = crate::memory::you(&[v_thing.clone()])?;
    v_step = rt::method(&v_step, "strip", &[rt::k(K + 32 /*  .,;: */).clone()], &[])?;
    v_step = rt::method(&rt::b(B::re_sub, &[rt::k(K + 41 /* ,?\\s*\\bthen$ */).clone(), rt::k(K + 0 /*  */).clone(), v_step.clone()], &[])?, "rstrip", &[rt::k(K + 42 /*  ,;: */).clone()], &[])?;
    v_first = if rt::truthy(&rt::split(&v_step)?) { rt::index(&rt::split(&v_step)?, &V::Int(0))? } else { rt::k(K + 0 /*  */).clone() };
    if !(rt::contains(rt::k(K + 43), &v_first)? || (rt::truthy(&rt::method(&v_first, "isupper", &[], &[])?) && rt::gt(&V::int(rt::len(&v_first)?), &V::Int(1))?)) {
        v_step = rt::add(&rt::lower(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?;
    }
    v_reply = rt::method(&v_lead, "format", &[], &[("thing", v_thing.clone()), ("Thing", rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?), ("step", v_step.clone()), ("Step", rt::add(&rt::method(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?)])?;
    return Ok(rt::add(&rt::method(&v_reply, "rstrip", &[rt::k(K + 44 /*  . */).clone()], &[])?, rt::k(K + 45 /* . */))?);
}
static SIG__as_a_lead: rt::Sig = rt::Sig { name: "_as_a_lead", params: &["lead", "thing", "step"], positional: 3, vararg: false, kwarg: false };

/// The step after the one the person has tried, or None.
///
/// A pool of one, so the caller picks it with the pickers it already uses and nothing is said
/// twice. None leaves the line to the report below, which hands over the trade.
pub fn next_step_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_said_as_the_past = V::Undef;
    let mut v_step = V::Undef;
    let mut v_says_the_doing = V::Undef;
    let mut v_first_word = V::Undef;
    let mut v_as_a_habit = V::Undef;
    let mut v_leads = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_turns = V::Undef;
    if !rt::truthy(&v_memory) {
        return Ok(V::None);
    }
    let w164 = self::_read_step_tried(&[v_text.clone()])?;
    let u164 = rt::unpack(&w164, 2)?;
    v_thing = u164[0].clone();
    v_shape = u164[1].clone();
    v_said_as_the_past = V::Bool(false);
    if !rt::truthy(&v_thing) {
        v_thing = self::_the_past_step(&[v_text.clone(), self::_the_last_answer(&[v_memory.clone()])?])?;
        if !rt::truthy(&v_thing) {
            return Ok(V::None);
        }
        v_said_as_the_past = V::Bool(true);
    } else {
        if (rt::truthy(&self::_the_last_answer(&[v_memory.clone()])?) && !rt::truthy(&self::in_the_answer(&[v_thing.clone(), self::_the_last_answer(&[v_memory.clone()])?])?)) {
            return Ok(V::None);
        }
    }
    if rt::truthy(&self::buying(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_step = self::_the_step_after(&[v_thing.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_step) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::ID, "pick")?;
    v_says_the_doing = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_DOING_WORD), "match", &[v_thing.clone()], &[])?) && !rt::is(&v_shape, &rt::g(n::G_STEP_TRIED))));
    v_first_word = rt::lower(&rt::index(&{ let o165 = rt::split(&v_thing)?; if rt::truthy(&o165) { o165 } else { V::list(vec![rt::k(K + 0 /*  */).clone()]) } }, &V::Int(0))?)?;
    v_as_a_habit = { let o166 = v_says_the_doing.clone(); if !rt::truthy(&o166) { o166 } else { V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G_PAST_WORD), "match", &[v_first_word.clone()], &[])?) || rt::contains(&rt::g(n::G_PAST_IRREGULAR), &v_first_word)?)) } };
    if rt::truthy(&v_said_as_the_past) {
        v_leads = rt::g(n::G_DONE_LEADS);
    } else {
        if rt::truthy(&v_as_a_habit) {
            v_leads = rt::g(n::G_PRESENT_LEADS);
        } else {
            v_leads = if rt::truthy(&v_says_the_doing) { rt::g(n::G_ALREADY_LEADS) } else { rt::g(n::G_STEP_LEADS) };
        }
    }
    v_reply = self::_as_a_lead(&[crate::compose::pick(&[v_leads.clone(), v_memory.clone(), v_text.clone()])?, v_thing.clone(), v_step.clone()])?;
    v_turns = V::list({ let mut l167: Vec<V> = Vec::new();
    for x168 in rt::iter(&{ let o169 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o169) { o169 } else { V::list(vec![]) } })? {
    let v_t = x168;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l167.push(v_t.clone());
    }
l167 });
    let w170 = V::int(rt::len(&v_turns)?);
    rt::set_index(&v_memory, rt::k(K + 10 /* handed_back_step */), w170)?;
    let w171 = v_step.clone();
    rt::set_index(&v_memory, rt::k(K + 46 /* handed_back_text */), w171)?;
    let w173 = rt::add(&rt::b(B::list, &[{ let o172 = rt::get(&v_memory, rt::k(K + 47 /* handed_back_seen */))?; if rt::truthy(&o172) { o172 } else { V::list(vec![]) } }], &[])?, &V::list(vec![self::_flat(&[v_step.clone()])?]))?;
    rt::set_index(&v_memory, rt::k(K + 47 /* handed_back_seen */), w173)?;
    if rt::truthy(&v_turns) {
        let w175 = rt::str(&{ let o174 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 11 /* bot */))?; if rt::truthy(&o174) { o174 } else { rt::k(K + 0 /*  */).clone() } });
        rt::set_index(&v_memory, rt::k(K + 48 /* handed_back_answer */), w175)?;
    }
    return Ok(V::list(vec![v_reply.clone()]));
}
static SIG_next_step_pool: rt::Sig = rt::Sig { name: "next_step_pool", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True for "and then what" / "what else can i try", and not for a line naming a thing.
pub fn _asks_for_the_next_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "repeat")?;
    v_line = rt::method(&rt::strip(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o176 = v_text.clone(); if rt::truthy(&o176) { o176 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?, "strip", &[rt::k(K + 21 /* .,! */).clone()], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(7))?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_NEXT_ASK), "match", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r177 = true;
    'g177: for x178 in rt::iter(&self::words_of(&[v_line.clone()])?)? {
    let v_word = x178;
    if !rt::contains(&rt::g(n::G_NEXT_ASK_WORDS), &v_word)? { r177 = false; break 'g177; }
    }
r177 }));
}
static SIG__asks_for_the_next_part: rt::Sig = rt::Sig { name: "_asks_for_the_next_part", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The part of the answer after the step the bot just handed back, or None.
pub fn next_step_ask_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_step = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_more = V::Undef;
    let mut v_reply = V::Undef;
    if (!rt::truthy(&v_memory) || !rt::truthy(&self::_asks_for_the_next_part(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    v_step = rt::strip(&rt::str(&{ let o179 = rt::get(&v_memory, rt::k(K + 46 /* handed_back_text */))?; if rt::truthy(&o179) { o179 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_said = rt::str(&{ let o180 = rt::get(&v_memory, rt::k(K + 48 /* handed_back_answer */))?; if rt::truthy(&o180) { o180 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&v_step) || !rt::truthy(&v_said)) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l181: Vec<V> = Vec::new();
    for x182 in rt::iter(&{ let o183 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o183) { o183 } else { V::list(vec![]) } })? {
    let v_t = x182;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l181.push(v_t.clone());
    }
l181 });
    if !rt::eq(&rt::get(&v_memory, rt::k(K + 10 /* handed_back_step */))?, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?) {
        return Ok(V::None);
    }
    v_seen = rt::b(B::set, &[{ let o184 = rt::get(&v_memory, rt::k(K + 47 /* handed_back_seen */))?; if rt::truthy(&o184) { o184 } else { V::list(vec![]) } }], &[])?;
    v_more = self::_walk_answer(&[v_said.clone(), v_step.clone(), V::Bool(false)])?;
    if !rt::truthy(&v_more) {
        v_more = self::_the_first_step_left(&[v_said.clone(), v_seen.clone(), v_step.clone()])?;
    }
    if (!rt::truthy(&v_more) || rt::eq(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&v_more)?)?], &[])?, &rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&v_step)?)?], &[])?)) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::ID, "pick")?;
    v_reply = self::_as_a_lead(&[crate::compose::pick(&[rt::g(n::G_NEXT_LEADS), v_memory.clone(), v_text.clone()])?, rt::k(K + 0 /*  */).clone(), v_more.clone()])?;
    let w185 = V::int(rt::len(&v_turns)?);
    rt::set_index(&v_memory, rt::k(K + 10 /* handed_back_step */), w185)?;
    let w186 = v_more.clone();
    rt::set_index(&v_memory, rt::k(K + 46 /* handed_back_text */), w186)?;
    let w187 = rt::b(B::list, &[rt::bit_or(&v_seen, &rt::set(vec![self::_flat(&[v_more.clone()])?])?)?], &[])?;
    rt::set_index(&v_memory, rt::k(K + 47 /* handed_back_seen */), w187)?;
    let w188 = v_said.clone();
    rt::set_index(&v_memory, rt::k(K + 48 /* handed_back_answer */), w188)?;
    return Ok(V::list(vec![v_reply.clone()]));
}
static SIG_next_step_ask_pool: rt::Sig = rt::Sig { name: "next_step_ask_pool", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the chat is about a person or an animal rather than the person's own thing.
pub fn _somebody_is_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_topic = V::Undef;
    let mut v_words = V::Undef;
    let mut v_user = V::Undef;
    let mut v_names = V::Undef;
    let mut v_entry = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "facts")?;
    let _ = rt::import_from(crate::memory::ID, "named")?;
    v_topic = rt::get(&{ let o190 = v_memory.clone(); if rt::truthy(&o190) { o190 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 49 /* topic */))?;
    if !rt::isa(&v_topic, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[self::words_of(&[{ let o191 = rt::get(&v_topic, rt::k(K + 50 /* text */))?; if rt::truthy(&o191) { o191 } else { rt::k(K + 0 /*  */).clone() } }])?], &[])?;
    let z192 = V::set({ let mut t193 = rt::Set::default();
    for x194 in rt::iter(&{ let o195 = rt::get(&v_topic, rt::k(K + 52 /* words */))?; if rt::truthy(&o195) { o195 } else { rt::k(K + 51).clone() } })? {
    let v_word = x194;
    if !rt::truthy(&v_word) { continue; }
    let y193 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t193, y193)?;
    }
t193 });
    rt::ior(&mut v_words, &z192)?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if (rt::meets(&v_words, &rt::b(B::set, &[rt::g(crate::memory::facts::n::G_KIN)], &[])?)? || rt::meets(&v_words, &rt::b(B::set, &[rt::g(crate::memory::named::n::G_PEOPLE_WORDS)], &[])?)? || rt::meets(&v_words, &rt::b(B::set, &[rt::g(crate::memory::facts::n::G_PET_ANIMALS)], &[])?)?) {
        return Ok(V::Bool(true));
    }
    v_user = { let o197 = rt::get(&{ let o199 = v_memory.clone(); if rt::truthy(&o199) { o199 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* user */))?; if rt::truthy(&o197) { o197 } else { V::dict(rt::Dict::default()) } };
    v_names = rt::b(B::set, &[], &[])?;
    'l202: for x200 in rt::iter(&{ let o201 = rt::get(&v_user, rt::k(K + 53 /* pets */))?; if rt::truthy(&o201) { o201 } else { rt::k(K + 51).clone() } })? {
        v_entry = x200;
        if (rt::isa(&v_entry, &[B::dict]) && rt::truthy(&rt::get(&v_entry, rt::k(K + 54 /* name */))?)) {
            let _ = rt::method(&v_names, "add", &[rt::lower(&rt::str(&rt::index(&v_entry, rt::k(K + 54 /* name */))?))?], &[])?;
        }
    }
    'l205: for x203 in rt::iter(&{ let o204 = rt::get(&v_user, rt::k(K + 55 /* others */))?; if rt::truthy(&o204) { o204 } else { rt::k(K + 51).clone() } })? {
        v_entry = x203;
        if (rt::isa(&v_entry, &[B::dict]) && rt::truthy(&rt::get(&v_entry, rt::k(K + 54 /* name */))?)) {
            let _ = rt::method(&v_names, "add", &[rt::lower(&rt::str(&rt::index(&v_entry, rt::k(K + 54 /* name */))?))?], &[])?;
        } else {
            if rt::isa(&v_entry, &[B::str]) {
                let _ = rt::method(&v_names, "add", &[rt::lower(&v_entry)?], &[])?;
            }
        }
    }
    return Ok(V::Bool(rt::meets(&v_words, &v_names)?));
}
static SIG__somebody_is_the_subject: rt::Sig = rt::Sig { name: "_somebody_is_the_subject", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The thing said again with "still" on it, or "".
///
/// Two readings, both of them the chat's rather than the line's:
///
/// * a state the chat has already named, which `the_still_state` reads - "still cold" after "my
///   shower is cold", "it still clicks" after "the car cranks but will not start";
/// * the thing said whole, with a word that only points at it: "still there" after a headache is
///   the headache, and on its own it is the bot being asked whether it is there, which is why
///   `still_going_on` wants an answer behind it.
///
/// `the_still_state` drops a body and a feeling on purpose, and it drops the point-at-it words,
/// so both are read here. What comes back is only used to keep a card for one word of the line
/// from taking the turn away from the thing the chat is on.
pub fn still_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_state = V::Undef;
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_tail = V::Undef;
    v_state = self::the_still_state(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_state) {
        return Ok(v_state.clone());
    }
    v_line = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(6))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_match = rt::method(&rt::g(n::G_STILL_ONLY), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_tail = rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 56 /* tail */).clone()], &[])?)?;
    if !rt::contains(&rt::g(n::G_POINTS_AT_IT), &v_tail)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&self::_somebody_is_the_subject(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_tail.clone());
}
static SIG_still_tail: rt::Sig = rt::Sig { name: "still_tail", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the card one word of this line belongs to must not answer it.
///
/// `bot/modules/answers.py` asks this before it reads anything, because a card is opened by a
/// single word and a line that is only the thing again carries that one word: "still cold" after
/// "my shower is cold" found the common cold, "still freezing" after "my laptop keeps freezing"
/// found the freezer. The thing the chat is on keeps the turn instead.
///
/// A body and a feeling are the exception: "still tired" after the tiredness answer wants that
/// answer's own advice, and the card for it is not a different subject. So a card is stepped back
/// from only where the tail points at the thing, or where the chat is holding a thing at all.
pub fn a_card_is_not_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_tail = V::Undef;
    v_tail = self::still_tail(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_tail) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_POINTS_AT_IT), &v_tail)? {
        return Ok(self::after_an_answer(&[v_memory.clone()])?);
    }
    return Ok({ let o206 = self::names_a_thing(&[v_memory.clone()])?; if rt::truthy(&o206) { o206 } else { self::after_an_answer(&[v_memory.clone()])? } });
}
static SIG_a_card_is_not_the_answer: rt::Sig = rt::Sig { name: "a_card_is_not_the_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pool for a line that is only the thing again with "still" on it, or None.
///
/// `pool_for` already reads these lines, but only the modules that ask it do: a line of one
/// word opened whatever card that word belongs to first ("still cold" the common cold, "still
/// freezing" the freezer), and the reading never reached the person. The store answers it before
/// any card is looked at, so the thing the chat is on keeps the turn.
pub fn still_going_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_tail = V::Undef;
    let mut v_pool = V::Undef;
    v_tail = self::still_tail(&[v_text.clone(), v_memory.clone()])?;
    if (!rt::truthy(&v_tail) || rt::truthy(&self::buying(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_POINTS_AT_IT), &v_tail)? {
        if !rt::truthy(&self::after_an_answer(&[v_memory.clone()])?) {
            return Ok(V::None);
        }
        if !rt::truthy(&self::names_a_thing(&[v_memory.clone()])?) {
            return Ok(rt::g(n::G_STILL_GOING_ON));
        }
    } else {
        if !rt::truthy(&self::names_a_thing(&[v_memory.clone()])?) {
            return Ok(V::None);
        }
    }
    v_pool = self::pool_for(&[v_text.clone(), v_memory.clone()])?;
    if (!rt::is_none(&v_pool) && !rt::is(&v_pool, &rt::g(n::G_ASK_WHAT_TRIED)) && !rt::is(&v_pool, &rt::g(n::G_SAME_STILL))) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_SAME_STILL));
}
static SIG_still_going_on: rt::Sig = rt::Sig { name: "still_going_on", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line that is only the thing again with "still" on it, or None.
///
/// Called from `bot.memory.not_this`, which is the reader the store already asks before any card
/// is looked at: the thing the chat is on keeps the turn, and no card for the one word the line
/// carries gets it. It lives here rather than in the store because the store is over the size the
/// tools take, so this reading adds nothing to it.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_pool = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "pick")?;
    v_pool = self::still_going_on(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), rt::str(&{ let o207 = v_text.clone(); if rt::truthy(&o207) { o207 } else { rt::k(K + 0 /*  */).clone() } })])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pool the next step comes from, or None when the line is not a report on the answer.
///
/// The caller picks from it, so nothing is said twice: the picker remembers what it has used,
/// which matters here because these lines come in runs ("tried that" ... "and that").
pub fn pool_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_care = V::Undef;
    let mut v_step = V::Undef;
    let mut v_more = V::Undef;
    let mut v_report = V::Undef;
    let mut v_made_it_worse = V::Undef;
    let mut v_trade = V::Undef;
    let mut v_state = V::Undef;
    v_care = self::in_care_pool(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_care) {
        return Ok(v_care.clone());
    }
    if (!(rt::truthy(&self::reads_as_not_worked(&[v_text.clone()])?) || rt::truthy(&self::still_the_state(&[v_text.clone(), v_memory.clone()])?) || rt::truthy(&self::still_tail(&[v_text.clone(), v_memory.clone()])?)) || !rt::truthy(&self::after_an_answer(&[v_memory.clone()])?)) {
        v_step = self::next_step_pool(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_step) {
            return Ok(v_step.clone());
        }
        v_more = self::next_step_ask_pool(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_more) {
            return Ok(v_more.clone());
        }
        return Ok(V::None);
    }
    v_report = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?;
    v_made_it_worse = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_MADE_IT_WORSE), "search", &[v_report.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_POINTS_AT_THE_THING), "search", &[v_report.clone()], &[])?)));
    if (rt::truthy(&v_made_it_worse) && !rt::truthy(&self::asks_for_a_fix(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::buying(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::asked_what_its_doing(&[v_memory.clone()])?) {
        return Ok(rt::g(n::G_END));
    }
    v_trade = self::trade_for(&[v_memory.clone()])?;
    if rt::truthy(&v_trade) {
        if rt::truthy(&self::already_named(&[v_trade.clone(), v_memory.clone()])?) {
            return Ok(rt::g(n::G_ASK_NEXT));
        }
        return Ok(V::list({ let mut l208: Vec<V> = Vec::new();
        for x209 in rt::iter(&rt::g(n::G_LEADS))? {
        let v_lead = x209;
        l208.push(rt::method(&v_lead, "format", &[], &[("trade", v_trade.clone())])?);
        }
l208 }));
    }
    v_state = self::the_still_state(&[v_text.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_state) && !(rt::truthy(&self::asks_for_a_fix(&[v_memory.clone()])?) && rt::truthy(&self::has_evidence(&[v_text.clone(), v_memory.clone()])?))) {
        return Ok(V::list({ let mut l210: Vec<V> = Vec::new();
        for x211 in rt::iter(&rt::g(n::G_STILL_ASK))? {
        let v_line = x211;
        l210.push(rt::method(&v_line, "format", &[], &[("state", v_state.clone())])?);
        }
l210 }));
    }
    if (!rt::truthy(&self::asks_for_a_fix(&[v_memory.clone()])?) || !rt::truthy(&self::has_evidence(&[v_text.clone(), v_memory.clone()])?)) {
        if (rt::truthy(&self::still_tail(&[v_text.clone(), v_memory.clone()])?) && (rt::contains(&rt::g(n::G_POINTS_AT_IT), &self::still_tail(&[v_text.clone(), v_memory.clone()])?)? || rt::truthy(&self::names_a_thing(&[v_memory.clone()])?))) {
            return Ok(rt::g(n::G_SAME_STILL));
        }
        return Ok(V::None);
    }
    if (rt::truthy(&v_made_it_worse) && !(rt::truthy(&rt::method(&rt::g(n::G_NOT_WORKED), "search", &[v_report.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TRIED), "search", &[v_report.clone()], &[])?))) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::names_a_thing(&[v_memory.clone()])?) {
        return Ok(rt::g(n::G_ASK_WHAT_TRIED));
    }
    return Ok(rt::g(n::G_ASK_NEXT));
}
static SIG_pool_for: rt::Sig = rt::Sig { name: "pool_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The person the word names ("mum", "dad"), or "" for a word that names nobody.
pub fn _the_person_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_word = V::Undef;
    v_word = if rt::truthy(&rt::method(&v_token, "endswith", &[rt::k(K + 57 /* 's */).clone()], &[])?) { rt::slice(&v_token, &V::None, &V::Int(-2), &V::None)? } else { v_token.clone() };
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 58 /* s */).clone()], &[])?) && rt::contains(&rt::bit_or(&rt::g(n::G_SHE), &rt::g(n::G_HE))?, &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) {
        v_word = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    }
    return Ok(if (rt::contains(&rt::g(n::G_SHE), &v_word)? || rt::contains(&rt::g(n::G_HE), &v_word)?) { v_word.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_person_word: rt::Sig = rt::Sig { name: "_the_person_word", params: &["token"], positional: 1, vararg: false, kwarg: false };

/// True when the line is only "still" and pointing words: "still there", "still the same",
/// "still in hospital", "she's still in". A line with a word of its own is a new subject and is
/// left to the readers that know it.
pub fn _a_report_on_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_tokens = V::Undef;
    let mut v_at = V::Undef;
    let mut v_after = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?;
    v_tokens = rt::split(&v_said)?;
    if (!rt::truthy(&v_tokens) || rt::gt(&V::int(rt::len(&v_tokens)?), &V::Int(6))? || rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 4 /* ? */).clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::contains(&v_tokens, rt::k(K + 59 /* still */))? {
        return Ok(V::Bool(false));
    }
    v_at = rt::method(&v_tokens, "index", &[rt::k(K + 59 /* still */).clone()], &[])?;
    v_after = rt::slice(&v_tokens, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?;
    return Ok(V::Bool((rt::truthy(&v_after) && { let mut r214 = true;
    'g214: for x215 in rt::iter(&v_after)? {
    let v_word = x215;
    if !rt::contains(&rt::g(n::G_STILL_ABOUT_A_PERSON), &v_word)? { r214 = false; break 'g214; }
    }
r214 } && { let mut r216 = true;
    'g216: for x217 in rt::iter(&rt::slice(&v_tokens, &V::None, &v_at, &V::None)?)? {
    let v_word = x217;
    if !rt::contains(&rt::g(n::G_POINTING), &v_word)? { r216 = false; break 'g216; }
    }
r216 })));
}
static SIG__a_report_on_a_person: rt::Sig = rt::Sig { name: "_a_report_on_a_person", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// (the person as "your mum" wants it, subject, object) for the person in a place of care, or
/// None.
///
/// The person's own lines only, newest first, and not the line being answered: the place of care
/// is something they said, not something an answer said, because a card about a broken wrist can
/// say "hospital" and send "still there" to a stranger's stay.
pub fn _in_care(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_with_someone = V::Undef;
    let mut v_person_with = V::Undef;
    let mut v_word_with = V::Undef;
    let mut v_word = V::Undef;
    let mut v_person = V::Undef;
    let mut v_subj = V::Undef;
    let mut v_obj = V::Undef;
    v_turns = V::list({ let mut l218: Vec<V> = Vec::new();
    for x219 in rt::iter(&{ let o220 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o220) { o220 } else { V::list(vec![]) } })? {
    let v_t = x219;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l218.push(v_t.clone());
    }
l218 });
    v_lines = rt::slice(&V::list({ let mut l221: Vec<V> = Vec::new();
    for x222 in rt::iter(&v_turns)? {
    let v_t = x222;
    l221.push(rt::get(&v_t, rt::k(K + 14 /* user */))?);
    }
l221 }), &V::Int(-6), &V::None, &V::None)?;
    'l226: for x223 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l224: Vec<V> = Vec::new();
    for x225 in rt::iter(&v_lines)? {
    let v_l = x225;
    if !rt::truthy(&v_l) { continue; }
    l224.push(v_l.clone());
    }
l224 })], &[])?)? {
        v_line = x223;
        v_said = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_line.clone()])?], &[])?;
        if { let mut r227 = false;
        'g227: for x228 in rt::iter(&rt::g(n::G_TRADES))? {
        let u229 = rt::unpack(&x228, 3)?;
        let v_entry_words = u229[0].clone();
        let v__ = u229[1].clone();
        let v__ = u229[2].clone();
        if rt::truthy(&self::_names(&[rt::b(B::set, &[rt::split(&v_said)?], &[])?, v_said.clone(), v_entry_words.clone()])?) { r227 = true; break 'g227; }
        }
r227 } {
            return Ok(V::None);
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_IN_CARE), "search", &[v_said.clone()], &[])?) {
            continue 'l226;
        }
        v_with_someone = rt::b(B::re_search, &[rt::k(K + 60 /* \\bwith\\s+(?:my\\s+|our\\s+|the\\s+)?([a-z']+) */).clone(), v_said.clone()], &[])?;
        v_person_with = if rt::truthy(&v_with_someone) { self::_the_person_word(&[rt::method(&v_with_someone, "group", &[V::Int(1)], &[])?])? } else { rt::k(K + 0 /*  */).clone() };
        if (!rt::truthy(&v_person_with) && rt::truthy(&v_with_someone)) {
            v_word_with = rt::method(&rt::method(&v_with_someone, "group", &[V::Int(1)], &[])?, "rstrip", &[rt::k(K + 57 /* 's */).clone()], &[])?;
            if (rt::contains(&rt::g(n::G_A_PERSON), &v_word_with)? || rt::contains(&rt::g(n::G_A_PERSON), &rt::method(&v_word_with, "rstrip", &[rt::k(K + 58 /* s */).clone()], &[])?)? || rt::contains(&rt::g(n::G_PEOPLE_AGED), &v_word_with)?) {
                return Ok(rt::k(K + 61).clone());
            }
        }
        if rt::truthy(&v_person_with) {
            return Ok(V::tuple(vec![v_person_with.clone(), if rt::contains(&rt::g(n::G_SHE), &v_person_with)? { rt::k(K + 62 /* she */).clone() } else { if rt::contains(&rt::g(n::G_HE), &v_person_with)? { rt::k(K + 63 /* he */).clone() } else { rt::k(K + 64 /* they */).clone() } }, if rt::contains(&rt::g(n::G_SHE), &v_person_with)? { rt::k(K + 65 /* her */).clone() } else { if rt::contains(&rt::g(n::G_HE), &v_person_with)? { rt::k(K + 66 /* him */).clone() } else { rt::k(K + 67 /* them */).clone() } }]));
        }
        if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 68 /* \\bi(?:'?m| am)\\b.*\\bin\\b */).clone(), v_said.clone()], &[])?) || rt::truthy(&rt::b(B::re_match, &[rt::k(K + 69 /* ^im\\b */).clone(), v_said.clone()], &[])?)) {
            return Ok(rt::k(K + 70).clone());
        }
        'l231: for x230 in rt::iter(&rt::split(&v_said)?)? {
            v_word = x230;
            v_person = self::_the_person_word(&[v_word.clone()])?;
            if rt::truthy(&v_person) {
                v_subj = if rt::contains(&rt::g(n::G_SHE), &v_person)? { rt::k(K + 62 /* she */).clone() } else { if rt::contains(&rt::g(n::G_HE), &v_person)? { rt::k(K + 63 /* he */).clone() } else { rt::k(K + 64 /* they */).clone() } };
                v_obj = if rt::eq_str(&v_subj, "she") { rt::k(K + 65 /* her */).clone() } else { if rt::eq_str(&v_subj, "he") { rt::k(K + 66 /* him */).clone() } else { rt::k(K + 67 /* them */).clone() } };
                return Ok(V::tuple(vec![v_person.clone(), v_subj.clone(), v_obj.clone()]));
            }
        }
        return Ok(rt::k(K + 61).clone());
    }
    return Ok(V::None);
}
static SIG__in_care: rt::Sig = rt::Sig { name: "_in_care", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The lines that answer a bare "still ..." about a person of theirs who is in a place of
/// care, or None for every other line.
pub fn in_care_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_subj = V::Undef;
    let mut v_obj = V::Undef;
    let mut v_filled = V::Undef;
    if (!rt::truthy(&v_memory) || !rt::truthy(&self::_a_report_on_a_person(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    v_found = self::_in_care(&[v_memory.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w232 = v_found.clone();
    let u232 = rt::unpack(&w232, 3)?;
    v_word = u232[0].clone();
    v_subj = u232[1].clone();
    v_obj = u232[2].clone();
    if !rt::truthy(&v_word) {
        if rt::eq_str(&v_subj, "you") {
            return Ok(rt::g(n::G_IN_CARE_SELF));
        }
        return Ok(rt::g(n::G_IN_CARE_ASK_UNNAMED));
    }
    v_filled = V::tuple({ let mut l233: Vec<V> = Vec::new();
    for x234 in rt::iter(&rt::g(n::G_IN_CARE_ASK))? {
    let v_line = x234;
    l233.push(rt::method(&v_line, "format", &[], &[("subj", v_subj.clone()), ("obj", v_obj.clone()), ("word", v_word.clone())])?);
    }
l233 });
    return Ok({ let o235 = V::tuple({ let mut l236: Vec<V> = Vec::new();
    for x237 in rt::iter(&v_filled)? {
    let v_line = x237;
    if !(!rt::contains(&v_line, rt::k(K + 72 /* { */))? && !rt::contains(&v_line, rt::k(K + 73 /* } */))?) { continue; }
    l236.push(v_line.clone());
    }
l236 }); if rt::truthy(&o235) { o235 } else { rt::g(n::G_IN_CARE_ASK_UNNAMED) } });
}
static SIG_in_care_pool: rt::Sig = rt::Sig { name: "in_care_pool", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_you, rt::import_from(crate::memory::ID, "you")?);
    rt::gset(n::G_PEOPLE_AGED, rt::import_from(crate::memory::facts::ID, "PEOPLE_AGED")?);
    rt::gset(n::G_A_PERSON, rt::import_from(crate::memory::facts::ID, "RELATIONS")?);
    rt::gset(n::G_ANSWER_MODULES, rt::k(K + 74).clone());
    rt::gset(n::G_NOT_WORKED, rt::pattern(rt::k(K + 75), &V::Int(0))?);
    rt::gset(n::G_STILL_ONLY, rt::pattern(rt::k(K + 76), &V::Int(0))?);
    rt::gset(n::G_POINTS_AT_IT, rt::b(B::frozenset, &[rt::k(K + 77).clone()], &[])?);
    rt::gset(n::G_TOO_COMMON, rt::b(B::frozenset, &[rt::split(rt::k(K + 78))?], &[])?);
    rt::gset(n::G_TRIED, rt::pattern(rt::k(K + 79), &V::Int(0))?);
    rt::gset(n::G_MADE_IT_WORSE, rt::pattern(rt::k(K + 80), &V::Int(0))?);
    rt::gset(n::G_POINTS_AT_THE_THING, rt::pattern(rt::k(K + 81 /* \\b(?:it|its|it's|them|they|that|those)\\b */), &V::Int(0))?);
    rt::gset(n::G_ELSEWHERE, rt::pattern(rt::k(K + 82), &V::Int(0))?);
    rt::gset(n::G_YET, rt::pattern(rt::k(K + 83 /* \\byet\\b\\W*$ */), &V::Int(0))?);
    rt::gset(n::G_IMPROVED, rt::pattern(rt::k(K + 84), &V::Int(0))?);
    rt::gset(n::G_WORSE, rt::pattern(rt::k(K + 85), &V::Int(0))?);
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 86 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G_TRADES, rt::k(K + 87).clone());
    rt::gset(n::G_ASK_WHAT_TRIED, rt::k(K + 88).clone());
    rt::gset(n::G_STILL_GOING_ON, rt::k(K + 89).clone());
    rt::gset(n::G_SAME_STILL, rt::k(K + 90).clone());
    rt::gset(n::G_ASK_NEXT, rt::k(K + 91).clone());
    rt::gset(n::G_STILL_ASK, rt::k(K + 92).clone());
    rt::gset(n::G_END, rt::k(K + 93).clone());
    rt::gset(n::G_LEADS, rt::k(K + 94).clone());
    rt::gset(n::G_DOING, rt::k(K + 95).clone());
    rt::gset(n::G_LEAD_IN, rt::k(K + 96).clone());
    rt::gset(n::G_STEP_ALREADY, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_LEAD_IN, "LEAD_IN")?, rt::k(K + 97 /* (?:i\\s*(?:'ve|ve|have)\\s+|i\\s+|ive\\s+)?already\\s+(?P<what> */))?, &rt::g_checked(n::G_DOING, "DOING")?)?, rt::k(K + 98 /* \\b(?:[a-z0-9' -]|(?<=\\d)\\.(?=\\d)){0,40})$ */))?, &V::Int(2))?);
    rt::gset(n::G_STEP_TRIED, rt::pattern(&rt::add(&rt::g_checked(n::G_LEAD_IN, "LEAD_IN")?, rt::k(K + 99))?, &V::Int(2))?);
    rt::gset(n::G_STEP_LAST, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_LEAD_IN, "LEAD_IN")?, rt::k(K + 100 /* (?:i\\s*(?:'ve|ve|have)\\s+|i\\s+|ive\\s+)?(?P<what> */))?, &rt::g_checked(n::G_DOING, "DOING")?)?, rt::k(K + 101 /* \\b(?:[a-z0-9' -]|(?<=\\d)\\.(?=\\d)){0,40})\\s+already\\W*$ */))?, &V::Int(2))?);
    rt::gset(n::G_PARTICIPLE, rt::add(&rt::add(rt::k(K + 102 /* (?: */), &rt::g_checked(n::G_DOING, "DOING")?)?, rt::k(K + 103))?);
    rt::gset(n::G_STEP_DONE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_LEAD_IN, "LEAD_IN")?, rt::k(K + 104 /* (?:(?:i|we)\\s*(?:'ve|ve|have)|ive|weve)\\s+(?P<what> */))?, &rt::g_checked(n::G_PARTICIPLE, "PARTICIPLE")?)?, rt::k(K + 105 /* \\b(?:[a-z0-9' -]|(?<=\\d)\\.(?=\\d)){0,40}) */))?, &V::Int(2))?);
    rt::gset(n::G_STEP_DID, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_LEAD_IN, "LEAD_IN")?, rt::k(K + 106 /* (?:i|we)\\s+(?P<what> */))?, &rt::g_checked(n::G_DOING, "DOING")?)?, rt::k(K + 105 /* \\b(?:[a-z0-9' -]|(?<=\\d)\\.(?=\\d)){0,40}) */))?, &V::Int(2))?);
    rt::gset(n::G_STEP_VAGUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 107))?], &[])?);
    rt::gset(n::G_STEP_EMPTY, rt::b(B::frozenset, &[rt::split(rt::k(K + 108))?], &[])?);
    rt::gset(n::G_STEP_LEADS, rt::k(K + 109).clone());
    rt::gset(n::G_ALREADY_LEADS, rt::k(K + 110).clone());
    rt::gset(n::G_PAST_WORD, rt::pattern(rt::k(K + 111 /* ^[a-z]{2,}(?:ed|en|ght)$ */), &V::Int(0))?);
    rt::gset(n::G_SHORT_PAST, rt::b(B::frozenset, &[rt::split(rt::k(K + 112 /* bled fled shed sped */))?], &[])?);
    rt::gset(n::G_PAST_STEP_ED, rt::pattern(rt::k(K + 113 /* ^[a-z]{3,}ed$ */), &V::Int(0))?);
    rt::gset(n::G_PAST_IRREGULAR, rt::b(B::frozenset, &[rt::split(rt::k(K + 114))?], &[])?);
    rt::gset(n::G_DONE_LEADS, rt::k(K + 115).clone());
    rt::gset(n::G_PRESENT_LEADS, rt::k(K + 116).clone());
    rt::gset(n::G_DOING_WORD, rt::pattern(&rt::add(&rt::add(rt::k(K + 102 /* (?: */), &rt::g_checked(n::G_DOING, "DOING")?)?, rt::k(K + 117 /* |[a-z]{2,}ed)\\b */))?, &V::Int(2))?);
    rt::gset(n::G_TAIL_WORD, rt::pattern(rt::k(K + 118), &V::Int(2))?);
    rt::gset(n::G_PRONOUN_TAIL, rt::pattern(rt::k(K + 119), &V::Int(2))?);
    rt::gset(n::G_MORE_STEP_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 120))?], &[])?);
    rt::gset(n::G_STEP_WORDS, V::Int(22));
    rt::gset(n::G_CLAUSE, rt::pattern(rt::k(K + 121 /* \\s*;\\s*|:\\s+|\\s+then\\s+|\\s+-\\s+|,\\s+and\\s+ */), &V::Int(0))?);
    rt::gset(n::G_words_of, rt::def(&SIG_words_of, vec![], self::words_of));
    rt::gset(n::G_reads_as_not_worked, rt::def(&SIG_reads_as_not_worked, vec![], self::reads_as_not_worked));
    rt::gset(n::G_STILL_STATE, rt::pattern(rt::k(K + 122 /* \\bstill\\s+(?P<state>[a-z' ]{2,30})\\W*$ */), &V::Int(0))?);
    rt::gset(n::G_NOT_A_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 123))?], &[])?);
    rt::gset(n::G_STILL_ASKS, rt::pattern(rt::k(K + 124), &V::Int(0))?);
    rt::gset(n::G_the_still_state, rt::def(&SIG_the_still_state, vec![], self::the_still_state));
    rt::gset(n::G_still_the_state, rt::def(&SIG_still_the_state, vec![], self::still_the_state));
    rt::gset(n::G_might_be_a_report, rt::def(&SIG_might_be_a_report, vec![], self::might_be_a_report));
    rt::gset(n::G_names_a_trade, rt::def(&SIG_names_a_trade, vec![], self::names_a_trade));
    rt::gset(n::G_after_an_answer, rt::def(&SIG_after_an_answer, vec![], self::after_an_answer));
    rt::gset(n::G_last_answer_words, rt::def(&SIG_last_answer_words, vec![], self::last_answer_words));
    rt::gset(n::G_PROBLEM_OR_FIX, rt::pattern(rt::k(K + 125), &V::Int(0))?);
    rt::gset(n::G_asks_for_a_fix, rt::def(&SIG_asks_for_a_fix, vec![], self::asks_for_a_fix));
    rt::gset(n::G_FAULT, rt::pattern(rt::k(K + 126), &V::Int(0))?);
    rt::gset(n::G_HEALTH, rt::pattern(rt::k(K + 127), &V::Int(0))?);
    rt::gset(n::G_MARK, rt::pattern(rt::k(K + 128), &V::Int(0))?);
    rt::gset(n::G_EVIDENCE, { let mut d238 = rt::Dict::default();
rt::dict_put(&mut d238, rt::k(K + 17 /* fault */).clone(), rt::g_checked(n::G_FAULT, "FAULT")?)?;
rt::dict_put(&mut d238, rt::k(K + 129 /* health */).clone(), rt::g_checked(n::G_HEALTH, "HEALTH")?)?;
rt::dict_put(&mut d238, rt::k(K + 130 /* mark */).clone(), rt::g_checked(n::G_MARK, "MARK")?)?;
V::dict(d238) });
    rt::gset(n::G_BUYING, rt::pattern(rt::k(K + 131), &V::Int(0))?);
    rt::gset(n::G_buying, rt::def(&SIG_buying, vec![], self::buying));
    rt::gset(n::G_person_said, rt::def(&SIG_person_said, vec![], self::person_said));
    rt::gset(n::G__the_lines, rt::def(&SIG__the_lines, vec![], self::_the_lines));
    rt::gset(n::G__names, rt::def(&SIG__names, vec![], self::_names));
    rt::gset(n::G_STILL_SPECIFIC, rt::pattern(rt::k(K + 132), &V::Int(0))?);
    rt::gset(n::G_NAMED_TRY, rt::pattern(rt::k(K + 133), &V::Int(0))?);
    rt::gset(n::G_names_a_thing, rt::def(&SIG_names_a_thing, vec![], self::names_a_thing));
    rt::gset(n::G_has_evidence, rt::def(&SIG_has_evidence, vec![], self::has_evidence));
    rt::gset(n::G_asked_what_its_doing, rt::def(&SIG_asked_what_its_doing, vec![], self::asked_what_its_doing));
    rt::gset(n::G_already_named, rt::def(&SIG_already_named, vec![], self::already_named));
    rt::gset(n::G__the_answered_line, rt::def(&SIG__the_answered_line, vec![], self::_the_answered_line));
    rt::gset(n::G_trade_for, rt::def(&SIG_trade_for, vec![], self::trade_for));
    rt::gset(n::G_ACTED_SAID, rt::pattern(rt::k(K + 134), &V::Int(0))?);
    rt::gset(n::G_SAY_ADVICE, rt::pattern(rt::k(K + 135), &V::Int(0))?);
    rt::gset(n::G_TOLD_THE_BOT, rt::pattern(rt::k(K + 136 /* \\b(?:told|said|texted|messaged|emailed|called|asked)\\s+you\\b */), &V::Int(0))?);
    rt::gset(n::G_ACTED_REPLIES, rt::k(K + 137).clone());
    rt::gset(n::G_acted_pool, rt::def(&SIG_acted_pool, vec![], self::acted_pool));
    rt::gset(n::G_STEP_TAIL_NOUN, rt::pattern(rt::k(K + 138 /* ^(?:the|a|an|my|its|their|our|your|his|her|this|that)\\b */), &V::Int(2))?);
    rt::gset(n::G__up_to_the_contrast, rt::def(&SIG__up_to_the_contrast, vec![], self::_up_to_the_contrast));
    rt::gset(n::G__read_step_tried, rt::def(&SIG__read_step_tried, vec![], self::_read_step_tried));
    rt::gset(n::G_the_step_tried, rt::def(&SIG_the_step_tried, vec![], self::the_step_tried));
    rt::gset(n::G_PAST_STEP, rt::pattern(rt::k(K + 139), &V::Int(2))?);
    rt::gset(n::G__the_past_step, rt::def(&SIG__the_past_step, vec![], self::_the_past_step));
    rt::gset(n::G__the_last_answer, rt::def(&SIG__the_last_answer, vec![], self::_the_last_answer));
    rt::gset(n::G__stem, rt::def(&SIG__stem, vec![], self::_stem));
    rt::gset(n::G__step_stems, rt::def(&SIG__step_stems, vec![], self::_step_stems));
    rt::gset(n::G_SAME_STEP, rt::b(B::frozenset, &[rt::k(K + 140).clone()], &[])?);
    rt::gset(n::G__names_it, rt::def(&SIG__names_it, vec![], self::_names_it));
    rt::gset(n::G_MOVES, rt::pattern(rt::k(K + 141 /* ,\\s*|\\s+so\\s+|\\s+and\\s+ */), &V::Int(2))?);
    rt::gset(n::G__the_move_after, rt::def(&SIG__the_move_after, vec![], self::_the_move_after));
    rt::gset(n::G__the_move_pieces, rt::def(&SIG__the_move_pieces, vec![], self::_the_move_pieces));
    rt::gset(n::G__clauses, rt::def(&SIG__clauses, vec![], self::_clauses));
    rt::gset(n::G__a_step, rt::def(&SIG__a_step, vec![], self::_a_step));
    rt::gset(n::G_A_CONDITION, rt::pattern(rt::k(K + 142 /* ^(?:if|when|once|unless|whenever|wherever)\\b */), &V::Int(2))?);
    rt::gset(n::G__opens_a_step, rt::def(&SIG__opens_a_step, vec![], self::_opens_a_step));
    rt::gset(n::G__the_step_after, rt::def(&SIG__the_step_after, vec![], self::_the_step_after));
    rt::gset(n::G__the_steps_of, rt::def(&SIG__the_steps_of, vec![], self::_the_steps_of));
    rt::gset(n::G__list_heads, rt::def(&SIG__list_heads, vec![], self::_list_heads));
    rt::gset(n::G_STEP_TIMING, rt::b(B::frozenset, &[rt::split(rt::k(K + 143))?], &[])?);
    rt::gset(n::G__object_stems, rt::def(&SIG__object_stems, vec![], self::_object_stems));
    rt::gset(n::G_in_the_answer, rt::def(&SIG_in_the_answer, vec![], self::in_the_answer));
    rt::gset(n::G_KEEPS_IT_RIGHT, rt::pattern(rt::k(K + 144), &V::Int(2))?);
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G__the_first_step_left, rt::def(&SIG__the_first_step_left, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_the_first_step_left));
    rt::gset(n::G__with_its_tail, rt::def(&SIG__with_its_tail, vec![], self::_with_its_tail));
    rt::gset(n::G__the_advice_after, rt::def(&SIG__the_advice_after, vec![], self::_the_advice_after));
    rt::gset(n::G__walk_answer, rt::def(&SIG__walk_answer, vec![V::Undef, V::Undef, V::Bool(true)], self::_walk_answer));
    rt::gset(n::G_reads_as_a_step_done, rt::def(&SIG_reads_as_a_step_done, vec![], self::reads_as_a_step_done));
    rt::gset(n::G__as_a_lead, rt::def(&SIG__as_a_lead, vec![], self::_as_a_lead));
    rt::gset(n::G_next_step_pool, rt::def(&SIG_next_step_pool, vec![], self::next_step_pool));
    rt::gset(n::G_NEXT_LEADS, rt::k(K + 145).clone());
    rt::gset(n::G_NEXT_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 146))?], &[])?);
    rt::gset(n::G__asks_for_the_next_part, rt::def(&SIG__asks_for_the_next_part, vec![], self::_asks_for_the_next_part));
    rt::gset(n::G_next_step_ask_pool, rt::def(&SIG_next_step_ask_pool, vec![], self::next_step_ask_pool));
    rt::gset(n::G__somebody_is_the_subject, rt::def(&SIG__somebody_is_the_subject, vec![], self::_somebody_is_the_subject));
    rt::gset(n::G_still_tail, rt::def(&SIG_still_tail, vec![], self::still_tail));
    rt::gset(n::G_a_card_is_not_the_answer, rt::def(&SIG_a_card_is_not_the_answer, vec![], self::a_card_is_not_the_answer));
    rt::gset(n::G_still_going_on, rt::def(&SIG_still_going_on, vec![], self::still_going_on));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G_pool_for, rt::def(&SIG_pool_for, vec![], self::pool_for));
    rt::gset(n::G_IN_CARE, rt::pattern(rt::k(K + 147), &V::Int(0))?);
    rt::gset(n::G_SHE, rt::b(B::frozenset, &[rt::split(rt::k(K + 148))?], &[])?);
    rt::gset(n::G_HE, rt::b(B::frozenset, &[rt::split(rt::k(K + 149))?], &[])?);
    rt::gset(n::G_STILL_ABOUT_A_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 150))?], &[])?);
    rt::gset(n::G_POINTING, rt::b(B::frozenset, &[rt::split(rt::k(K + 151))?], &[])?);
    rt::gset(n::G_IN_CARE_ASK, rt::k(K + 152).clone());
    rt::gset(n::G_IN_CARE_ASK_UNNAMED, rt::k(K + 153).clone());
    rt::gset(n::G_IN_CARE_SELF, rt::k(K + 154).clone());
    rt::gset(n::G__the_person_word, rt::def(&SIG__the_person_word, vec![], self::_the_person_word));
    rt::gset(n::G__a_report_on_a_person, rt::def(&SIG__a_report_on_a_person, vec![], self::_a_report_on_a_person));
    rt::gset(n::G__in_care, rt::def(&SIG__in_care, vec![], self::_in_care));
    rt::gset(n::G_in_care_pool, rt::def(&SIG_in_care_pool, vec![], self::in_care_pool));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
