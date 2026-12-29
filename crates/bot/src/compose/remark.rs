//! Generated from `bot/compose/remark.py` by tools/py2rs.py.
//!
//! The reply to an ordinary statement that says what the person means to do.
//!
//! Most of the lines the bot cannot answer are not questions. Someone tells it they are thinking of
//! moving, that they mean to go back to college, that they want to start saving. The reply such a
//! line gets today comes from one pool that has to fit every statement at once ("Got it. Is there
//! anything you'd like a hand with?"), and a line that would fit any message is the failure
//! STYLE.md names. But a plan has a shape, and a friend answers the shape: not with a stock nod,
//! and not with a question about what it is doing (a thing that has gone wrong is
//! `bot/compose/trouble.py`'s), but with the part people forget - the first step, and what has been
//! in the way.
//!
//! A plan is read from cues that say the person means to do something over time ("planning to",
//! "want to", "saving up", "applying for"), and from a "going to" or a "thinking of" whose next
//! word is a thing you plan ("going to move house", "thinking of moving") rather than a thing you
//! do now ("going to have a bath") or the object of a thought ("thinking about my mum"). A line
//! that asks something is left alone too, whatever else it says: "got any ideas for somewhere
//! warmer next year" is a request for ideas, and "should i move" is a doubt, not a plan.
//!
//! The other half of the same family is a report: a statement about something that has already
//! happened ("the shop was shut", "the bus was late again", "i started a new job"). It is not a
//! question, so no module answers it; it is not a plan, so the above passes it; and it is not a
//! fault of theirs to troubleshoot (that is `bot/compose/trouble.py`). What is left for it today is
//! the same stocking pool ("Got it. Is there anything you'd like a hand with?"), and a friend
//! answers a report the way they answer a plan: by its shape, with the feeling it deserves - a small
//! setback is a nuisance, a thing that keeps happening is "again?", and something new that has
//! started is worth a question. The line is still left to the caller's own pools when it carries a
//! feeling, a loss or good news: those read better with the mood than with the shape.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 84;
const K: u32 = 7320;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8682;
    pub const G_pick: u32 = 8683;
    pub const G_trouble: u32 = 8684;
    pub const G_A_THING_TAKEN: u32 = 8685;
    pub const G_facts: u32 = 8686;
    pub const G_OTHER_PEOPLE: u32 = 8687;
    pub const G_without_leaders: u32 = 8688;
    pub const G_PLAN: u32 = 8689;
    pub const G_BOOKED: u32 = 8690;
    pub const G_STEP_NOUNS: u32 = 8691;
    pub const G_BIGGER_PLAN: u32 = 8692;
    pub const G_ARRANGEMENT: u32 = 8693;
    pub const G_GOING_TO: u32 = 8694;
    pub const G_PLANNED_VERBS: u32 = 8695;
    pub const G_NOT_PLAIN: u32 = 8696;
    pub const G_COUNTERFACTUAL: u32 = 8697;
    pub const G_MARKED_DATE: u32 = 8698;
    pub const G_CRISIS: u32 = 8699;
    pub const G_ASKS: u32 = 8700;
    pub const G_DOUBT: u32 = 8701;
    pub const G_BARRIER: u32 = 8702;
    pub const G_PLAN_REPLIES_PLAIN: u32 = 8703;
    pub const G_PLAN_REPLIES: u32 = 8704;
    pub const G_DEPENDANT: u32 = 8705;
    pub const G_DEPENDANT_WANT: u32 = 8706;
    pub const G_ASKED_OF_THE_PERSON: u32 = 8707;
    pub const G_WANTS_TO_BE: u32 = 8708;
    pub const G_A_WEAPON: u32 = 8709;
    pub const G_WEAPON_WORDS: u32 = 8710;
    pub const G_NOT_A_WEAPON: u32 = 8711;
    pub const G_A_LOSS_IN_THE_LINE: u32 = 8712;
    pub const G_A_CONDOLENCE: u32 = 8713;
    pub const G_DEPENDANT_WANT_REPLIES: u32 = 8714;
    pub const G_SETBACK: u32 = 8715;
    pub const G_RISE: u32 = 8716;
    pub const G_PRICE: u32 = 8717;
    pub const G_MISSED: u32 = 8718;
    pub const G_OWN_SLIP: u32 = 8719;
    pub const G_DEADLINE_LATER: u32 = 8720;
    pub const G_PRESENT_SETBACK: u32 = 8721;
    pub const G_BURGLED: u32 = 8722;
    pub const G_BURGLED_HOME: u32 = 8723;
    pub const G_NOT_A_BREAK_IN: u32 = 8724;
    pub const G_BURGLED_SOMEONE_ELSE: u32 = 8725;
    pub const G_BURGLED_NOT_THEIRS: u32 = 8726;
    pub const G_BARE_SETBACK: u32 = 8727;
    pub const G_NEVER_CAME_SUBJECT: u32 = 8728;
    pub const G_DONE_TO_ME: u32 = 8729;
    pub const G_SMASHED: u32 = 8730;
    pub const G_SMASHED_OF_A_THING: u32 = 8731;
    pub const G_A_GROUP_OF_PEOPLE: u32 = 8732;
    pub const G_A_PERSON_OF_THEIRS: u32 = 8733;
    pub const G_A_PERSON_LOST: u32 = 8734;
    pub const G_CRACKED_A_JOKE: u32 = 8735;
    pub const G_A_THING_CARRIED_OFF: u32 = 8736;
    pub const G_A_NIGHT_OUT: u32 = 8737;
    pub const G__a_good_night_out: u32 = 8738;
    pub const G_done_to_me: u32 = 8739;
    pub const G_REPORT_BODY: u32 = 8740;
    pub const G_STARTED_VERDICT: u32 = 8741;
    pub const G_STARTED_GONE_BADLY: u32 = 8742;
    pub const G_AGAIN: u32 = 8743;
    pub const G_STARTED: u32 = 8744;
    pub const G__AHEAD_DAY: u32 = 8745;
    pub const G_START_AHEAD: u32 = 8746;
    pub const G_START_PAST: u32 = 8747;
    pub const G_START_PRESENT: u32 = 8748;
    pub const G_START_CLOCK: u32 = 8749;
    pub const G_REPORT_FEELING: u32 = 8750;
    pub const G_TAKEN_FROM_THEM: u32 = 8751;
    pub const G_NOT_A_LOSS: u32 = 8752;
    pub const G_TOOK_IT_IN: u32 = 8753;
    pub const G__a_thing_taken: u32 = 8754;
    pub const G_LOSS_FOLLOW: u32 = 8755;
    pub const G_LOSS_FOLLOW_REPLIES: u32 = 8756;
    pub const G__the_loss_was_asked: u32 = 8757;
    pub const G__the_answers_take_it: u32 = 8758;
    pub const G_SETBACK_REPLIES: u32 = 8759;
    pub const G_AGAIN_REPLIES: u32 = 8760;
    pub const G_STARTED_REPLIES: u32 = 8761;
    pub const G_STARTED_AHEAD_REPLIES: u32 = 8762;
    pub const G_BURGLED_REPLIES: u32 = 8763;
    pub const G_BURGLED_FOR_SOMEONE_REPLIES: u32 = 8764;
    pub const G_SLIP_REPLIES: u32 = 8765;
    pub const G_STARTED_FINE_REPLIES: u32 = 8766;
    pub const G_STARTED_BADLY_REPLIES: u32 = 8767;
    pub const G__missed_a_person: u32 = 8768;
    pub const G_reads_as_report: u32 = 8769;
    pub const G__still_to_come: u32 = 8770;
    pub const G_STARTED_WELL: u32 = 8771;
    pub const G_FIRST_STRETCH: u32 = 8772;
    pub const G__started_badly: u32 = 8773;
    pub const G__reads_as_a_break_in: u32 = 8774;
    pub const G_break_in_reply_for: u32 = 8775;
    pub const G_report_reply_for: u32 = 8776;
    pub const G_REGRET: u32 = 8777;
    pub const G_NO_REGRET: u32 = 8778;
    pub const G_REGRET_LINES: u32 = 8779;
    pub const G_REGRET_LINES_PLAIN: u32 = 8780;
    pub const G_FIRST_PERSON: u32 = 8781;
    pub const G_PRACTICAL_ASK: u32 = 8782;
    pub const G_POLITE: u32 = 8783;
    pub const G_FUTURE_REGRET: u32 = 8784;
    pub const G_SHOULDNT_HAVE: u32 = 8785;
    pub const G_PUT_DOWN: u32 = 8786;
    pub const G__OWN_SHOULD: u32 = 8787;
    pub const G__HARM_AT_PERSON: u32 = 8788;
    pub const G_WISH_I: u32 = 8789;
    pub const G_reads_as_regret: u32 = 8790;
    pub const G_regret_reply_for: u32 = 8791;
    pub const G_THEIR_PERSON: u32 = 8792;
    pub const G_THEIR_QUALIFIER: u32 = 8793;
    pub const G_THEIR_CHILD: u32 = 8794;
    pub const G_THEIR_NAME_AGE: u32 = 8795;
    pub const G_THEIR_NAME: u32 = 8796;
    pub const G_AGE_WORDS: u32 = 8797;
    pub const G_THEIR_AGE: u32 = 8798;
    pub const G_BABY_WORDS: u32 = 8799;
    pub const G_YEAR_UNIT: u32 = 8800;
    pub const G_THEIR_PLACE: u32 = 8801;
    pub const G_THEIR_JOB: u32 = 8802;
    pub const G_THEIR_JOB_LINES: u32 = 8803;
    pub const G_THEIR_ELDER: u32 = 8804;
    pub const G_THEIR_ELDER_AGE: u32 = 8805;
    pub const G_THEIR_ELDER_LINES: u32 = 8806;
    pub const G_NOT_A_NAME_AFTER_CALLED: u32 = 8807;
    pub const G_THEIR_CALLED: u32 = 8808;
    pub const G_THEIR_NAME_SO: u32 = 8809;
    pub const G_THEIR_LIKING: u32 = 8810;
    pub const G_NOT_A_THING: u32 = 8811;
    pub const G_THE_THING_IS_A_CLAUSE: u32 = 8812;
    pub const G_THEIR_DISLIKE: u32 = 8813;
    pub const G_THEIR_HATE: u32 = 8814;
    pub const G_NOT_A_TASTE_AS_A_THING: u32 = 8815;
    pub const G_TASTE_TOO_LONG: u32 = 8816;
    pub const G_THEIR_DISLIKE_LINES: u32 = 8817;
    pub const G_THEIR_HATE_LINES: u32 = 8818;
    pub const G__a_taste_they_refuse: u32 = 8819;
    pub const G_SHE_PEOPLE: u32 = 8820;
    pub const G_HE_PEOPLE: u32 = 8821;
    pub const G_THEY_PERSON: u32 = 8822;
    pub const G_SHE_PERSON: u32 = 8823;
    pub const G_HE_PERSON: u32 = 8824;
    pub const G_person_pronouns: u32 = 8825;
    pub const G_fill_person: u32 = 8826;
    pub const G_THEIR_MOOD_WITH_YOU: u32 = 8827;
    pub const G_THEIR_MOOD_WITH_YOU_LINES: u32 = 8828;
    pub const G_GOING_ON: u32 = 8829;
    pub const G_GOING_ON_LINES: u32 = 8830;
    pub const G_their_mood_going_on_reply_for: u32 = 8831;
    pub const G__pronoun_person: u32 = 8832;
    pub const G_their_mood_with_you_reply_for: u32 = 8833;
    pub const G_THEIR_NAME_LINES: u32 = 8834;
    pub const G_THEIR_NAME_GROWN_LINES: u32 = 8835;
    pub const G_A_CHILD_NAMED: u32 = 8836;
    pub const G_THEIR_NAME_AGE_LINES: u32 = 8837;
    pub const G_THEIR_NAMES_LINES: u32 = 8838;
    pub const G_THEIR_BABY_LINES: u32 = 8839;
    pub const G_THEIR_SMALL_LINES: u32 = 8840;
    pub const G_THEIR_CHILD_LINES: u32 = 8841;
    pub const G_THEIR_TEEN_LINES: u32 = 8842;
    pub const G_THEIR_GROWN_LINES: u32 = 8843;
    pub const G_THEIR_PLACE_LINES: u32 = 8844;
    pub const G_THEIR_LIKING_LINES: u32 = 8845;
    pub const G_PLACE_CODES: u32 = 8846;
    pub const G_name_a_place: u32 = 8847;
    pub const G_fill_age: u32 = 8848;
    pub const G__age_pool: u32 = 8849;
    pub const G__the_job_in: u32 = 8850;
    pub const G__pick_filled: u32 = 8851;
    pub const G_A_HELD_NAME_AND_AN_AGE: u32 = 8852;
    pub const G_A_MILESTONE_TAIL: u32 = 8853;
    pub const G_AGE_PUT_RIGHT: u32 = 8854;
    pub const G_AGE_FIRST_TOLD: u32 = 8855;
    pub const G_AGE_ALREADY_HAD: u32 = 8856;
    pub const G__the_people_in: u32 = 8857;
    pub const G__the_age_i_had: u32 = 8858;
    pub const G__an_age_put_right: u32 = 8859;
    pub const G_their_people_reply_for: u32 = 8860;
    pub const G_OWN_HAVE: u32 = 8861;
    pub const G_OWN_SPACES: u32 = 8862;
    pub const G_OWN_KIT: u32 = 8863;
    pub const G_OWN_KIT_NAMES: u32 = 8864;
    pub const G_OWN_FACTS: u32 = 8865;
    pub const G_OWN_SPACES_PLAIN: u32 = 8866;
    pub const G_OWN_KIT_PLAIN: u32 = 8867;
    pub const G_OWN_ELECTRIC: u32 = 8868;
    pub const G_OWN_ELECTRIC_CAR: u32 = 8869;
    pub const G_OWN_ASKS: u32 = 8870;
    pub const G_OWN_KIT_ASKS: u32 = 8871;
    pub const G_OWN_NOT_THE_THING: u32 = 8872;
    pub const G_OWN_TWO_THINGS: u32 = 8873;
    pub const G_OWN_FAULT: u32 = 8874;
    pub const G_OWN_TIME: u32 = 8875;
    pub const G_OWN_ARTICLE: u32 = 8876;
    pub const G_OWN_TAIL: u32 = 8877;
    pub const G__the_thing_they_have: u32 = 8878;
    pub const G__the_class_word: u32 = 8879;
    pub const G__article: u32 = 8880;
    pub const G__the_fact_about: u32 = 8881;
    pub const G__capped: u32 = 8882;
    pub const G_a_thing_of_theirs_reply_for: u32 = 8883;
    pub const G__RELATION_PERSON: u32 = 8884;
    pub const G_MARRIAGE_IN_TROUBLE: u32 = 8885;
    pub const G_BAD_WITH_THEM: u32 = 8886;
    pub const G_QUIET_BETWEEN_THEM: u32 = 8887;
    pub const G_ROWS_BETWEEN_THEM: u32 = 8888;
    pub const G_RELATION_GONE_WRONG: u32 = 8889;
    pub const G_NOT_A_RELATION_TROUBLE: u32 = 8890;
    pub const G_THE_QUIET_LINES: u32 = 8891;
    pub const G_THE_ROWS_LINES: u32 = 8892;
    pub const G_THE_RELATION_LINES: u32 = 8893;
    pub const G_the_two_of_them: u32 = 8894;
    pub const G__has_phrase: u32 = 8895;
    pub const G__planned_word: u32 = 8896;
    pub const G_THOUGHT_OBJECT: u32 = 8897;
    pub const G__going_to_plan: u32 = 8898;
    pub const G_reads_as_plan: u32 = 8899;
    pub const G__asked_last: u32 = 8900;
    pub const G_a_want_said_back: u32 = 8901;
    pub const G_dependant_want_reply_for: u32 = 8902;
    pub const G_reply_for: u32 = 8903;
    pub const G_ARRANGED: u32 = 8904;
    pub const G_DOUBLE_BOOKED: u32 = 8905;
    pub const G_WENT_WRONG: u32 = 8906;
    pub const G_TURNED: u32 = 8907;
    pub const G_BOOKED_REPLIES: u32 = 8908;
    pub const G_ALREADY_DATED: u32 = 8909;
    pub const G_QUESTION_FIRST: u32 = 8910;
    pub const G_THE_PERSON_WITH_IT: u32 = 8911;
    pub const G_HAD_IT_BOOKED: u32 = 8912;
    pub const G_reads_as_arranged: u32 = 8913;
    pub const G__says_when_it_is: u32 = 8914;
    pub const G_arranged_reply_for: u32 = 8915;
    pub const G_INTEREST_DOING: u32 = 8916;
    pub const G_INTEREST_STARTED: u32 = 8917;
    pub const G_INTEREST_DOING_PLAIN: u32 = 8918;
    pub const G_INTEREST_STARTED_PLAIN: u32 = 8919;
    pub const G_INTEREST_BACK: u32 = 8920;
    pub const G_INTEREST_BACK_PLAIN: u32 = 8921;
    pub const G_NOT_AN_INTEREST: u32 = 8922;
    pub const G__named: u32 = 8923;
    pub const G_interest_reply_for: u32 = 8924;
}


/// True when "smashed" means drunk, so the setback reading stands down.
///
/// "we were smashed" and "got smashed last night" have no thing of theirs in front of them, so
/// they are the night out. "the lads got smashed at the party" is people who drank. Every other
/// thing said to be smashed - "my phone got smashed", "my glasses got smashed" - is broken.
pub fn _a_good_night_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_SMASHED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_SMASHED_OF_A_THING), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_GROUP_OF_PEOPLE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_NIGHT_OUT), "search", &[v_clean.clone()], &[])?)));
    }
    return Ok(V::Bool(false));
}
static SIG__a_good_night_out: rt::Sig = rt::Sig { name: "_a_good_night_out", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line reports something done to a thing of theirs, for the pools that cheer.
pub fn done_to_me(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (!rt::truthy(&rt::method(&rt::g(n::G_DONE_TO_ME), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_a_good_night_out(&[v_clean.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_CRACKED_A_JOKE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_OF_THEIRS), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_LOST), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_THING_CARRIED_OFF), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_done_to_me: rt::Sig = rt::Sig { name: "done_to_me", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True for a report of something of theirs taken by somebody else.
pub fn _a_thing_taken(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || !rt::truthy(&rt::method(&rt::g(n::G_TAKEN_FROM_THEM), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((!rt::truthy(&rt::method(&rt::g(n::G_NOT_A_LOSS), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_TOOK_IT_IN), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_thing_taken: rt::Sig = rt::Sig { name: "_a_thing_taken", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last reply was the loss pool asking its question.
pub fn _the_loss_was_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&{ let o4 = rt::get(&{ let o6 = v_memory.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o4) { o4 } else { V::list(vec![]) } })? {
    let v_t = x3;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l2.push(v_t.clone());
    }
l2 });
    v_last = rt::strip(&rt::str(&{ let o7 = rt::get(&if rt::truthy(&v_turns) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) }, rt::k(K + 3 /* bot */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::Bool(rt::contains(&rt::g(n::G_A_THING_TAKEN), &v_last)?));
}
static SIG__the_loss_was_asked: rt::Sig = rt::Sig { name: "_the_loss_was_asked", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the knowledge module answers this line itself.
///
/// Asked the same way `fallback.py` asks it for the identity card: the module that owns the
/// answer says whether it has one, and a hit that comes back empty is not an answer.
pub fn _the_answers_take_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let r9: Result<(), rt::Exc> = 't9: {
        let _ = rt::tr!('t9, rt::import_from(crate::modules::ID, "answers"));
        return Ok(V::Bool(!rt::is_none(&rt::tr!('t9, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_clean.clone(), V::dict(rt::Dict::default())], &[])))));
        Ok(())
    };
    if let Err(e9) = r9 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_answers_take_it: rt::Sig = rt::Sig { name: "_the_answers_take_it", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when "missed" is about a person: "i missed my dad" is not a bus that went without me.
pub fn _missed_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    'l12: for x11 in rt::iter(&rt::method(&rt::g(n::G_MISSED), "finditer", &[v_clean.clone()], &[])?)? {
        v_match = x11;
        if rt::contains(&rt::g(n::G_OTHER_PEOPLE), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__missed_a_person: rt::Sig = rt::Sig { name: "_missed_a_person", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// 'setback', 'again', 'started' or None: the shape of the thing they told us.
pub fn reads_as_report(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 4 /* ? */))?) {
        return Ok(V::None);
    }
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_REPORT_FEELING))? || rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_REPORT_BODY))?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_missed_a_person(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_reads_as_a_break_in(&[v_clean.clone(), v_words.clone()])?) {
        return Ok(rt::k(K + 5 /* burgled */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_STARTED), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 6 /* started */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OWN_SLIP), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 7 /* slip */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MISSED), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_DEADLINE_LATER), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 7 /* slip */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_BARE_SETBACK), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_NEVER_CAME_SUBJECT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_AGAIN), "search", &[v_clean.clone()], &[])?) { rt::k(K + 8 /* again */).clone() } else { V::None });
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SETBACK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BARE_SETBACK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::done_to_me(&[v_clean.clone()])?) || (rt::truthy(&rt::method(&rt::g(n::G_RISE), "search", &[v_clean.clone()], &[])?) && rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_PRICE))?)) {
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_AGAIN), "search", &[v_clean.clone()], &[])?) { rt::k(K + 8 /* again */).clone() } else { rt::k(K + 9 /* setback */).clone() });
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AGAIN), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_PRESENT_SETBACK), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 8 /* again */).clone());
    }
    return Ok(V::None);
}
static SIG_reads_as_report: rt::Sig = rt::Sig { name: "reads_as_report", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// A start the person is telling the bot about before it has happened.
///
/// Two ways a start is still ahead: a day or a stretch of time that has not come ("i start my
/// new job monday", "my first day is thursday"), or a verb in the present with no day at all
/// ("i start a new job" - a start named and not yet had). A past verb makes it a report whatever
/// day is in the line, and a clock time ("i start work at 9") is a shift today, not a date.
pub fn _still_to_come(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_START_PAST), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_START_CLOCK), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_START_AHEAD), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_START_PRESENT), "search", &[v_clean.clone()], &[])?))));
}
static SIG__still_to_come: rt::Sig = rt::Sig { name: "_still_to_come", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when a start is said with something wrong in it and nothing to say it came right.
///
/// "a few teething problems but going ok" says both, and the good half is the one the person
/// means, so the order of the words decides it.
pub fn _started_badly(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_bad = V::Undef;
    v_bad = rt::method(&rt::g(n::G_STARTED_GONE_BADLY), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_bad) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::is_none(&rt::method(&rt::g(n::G_STARTED_WELL), "search", &[v_clean.clone(), rt::method(&v_bad, "end", &[], &[])?], &[])?)));
}
static SIG__started_badly: rt::Sig = rt::Sig { name: "_started_badly", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a home being entered, rather than a thing to repair.
///
/// "burgled" always is one. "broken into" is also a shed door, a gate and a cupboard, and those
/// keep the hinge answer, so with that verb the home has to be named and no repairable thing may
/// be in the line.
pub fn _reads_as_a_break_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_BURGLED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_BURGLED_NOT_THEIRS), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_BURGLED_SOMEONE_ELSE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 10 /* \\b(?:burgled|burglary)\\b */).clone(), v_clean.clone(), V::Int(2)], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_NOT_A_BREAK_IN))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_BURGLED_HOME), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11).clone(), v_clean.clone()], &[])?))));
}
static SIG__reads_as_a_break_in: rt::Sig = rt::Sig { name: "_reads_as_a_break_in", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// The reply to a home being broken into, or None when the line is not one.
///
/// Its own function so the pools that answer a sad day can stand aside for it: "someone broke
/// into our house" is read as bad news and answered "Ugh, that's a lot to carry", which is a
/// shrug at a break-in.
pub fn break_in_reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_pool = V::Undef;
    if !rt::truthy(&self::_reads_as_a_break_in(&[v_clean.clone(), v_words.clone()])?) {
        return Ok(V::None);
    }
    v_pool = if rt::truthy(&rt::method(&rt::g(n::G_BURGLED_SOMEONE_ELSE), "search", &[v_clean.clone()], &[])?) { rt::g(n::G_BURGLED_FOR_SOMEONE_REPLIES) } else { rt::g(n::G_BURGLED_REPLIES) };
    return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?);
}
static SIG_break_in_reply_for: rt::Sig = rt::Sig { name: "break_in_reply_for", params: &["clean", "words", "memory"], positional: 3, vararg: false, kwarg: false };

/// A reply to a report of something that happened, or None to leave it to the caller.
pub fn report_reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_shape = V::Undef;
    let mut v_pool = V::Undef;
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_NOT_PLAIN))? || rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_CRISIS)])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_COUNTERFACTUAL)])?) || rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_MARKED_DATE))?) {
        return Ok(V::None);
    }
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_ASKS))? || rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_DOUBT)])?)) {
        return Ok(V::None);
    }
    v_shape = self::reads_as_report(&[v_clean.clone(), v_words.clone()])?;
    if rt::eq_str(&v_shape, "burgled") {
        return Ok(self::break_in_reply_for(&[v_clean.clone(), v_words.clone(), v_memory.clone()])?);
    }
    if (rt::truthy(&self::_a_thing_taken(&[v_clean.clone()])?) && !rt::truthy(&self::_the_answers_take_it(&[v_clean.clone()])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_A_THING_TAKEN), v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::truthy(&self::_the_loss_was_asked(&[v_memory.clone()])?) && !rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_ASKS))? && rt::truthy(&rt::method(&rt::g(n::G_LOSS_FOLLOW), "search", &[v_clean.clone()], &[])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_LOSS_FOLLOW_REPLIES), v_memory.clone(), v_clean.clone()])?);
    }
    if !rt::truthy(&v_shape) {
        return Ok(V::None);
    }
    if (!rt::eq_str(&v_shape, "started") && rt::truthy(&crate::compose::trouble::reads_as_trouble(&[v_clean.clone(), v_words.clone(), v_clean.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::eq_str(&v_shape, "started") && rt::truthy(&self::_started_badly(&[v_clean.clone()])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_FIRST_STRETCH), "search", &[v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        return Ok(crate::compose::pick(&[rt::g(n::G_STARTED_BADLY_REPLIES), v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::eq_str(&v_shape, "started") && rt::truthy(&rt::method(&rt::g(n::G_STARTED_VERDICT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_STARTED_FINE_REPLIES), v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::eq_str(&v_shape, "started") && rt::truthy(&self::_still_to_come(&[v_clean.clone()])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_STARTED_AHEAD_REPLIES), v_memory.clone(), v_clean.clone()])?);
    }
    v_pool = rt::index(&{ let mut d13 = rt::Dict::default();
rt::dict_put(&mut d13, rt::k(K + 9 /* setback */).clone(), rt::g(n::G_SETBACK_REPLIES))?;
rt::dict_put(&mut d13, rt::k(K + 8 /* again */).clone(), rt::g(n::G_AGAIN_REPLIES))?;
rt::dict_put(&mut d13, rt::k(K + 6 /* started */).clone(), rt::g(n::G_STARTED_REPLIES))?;
rt::dict_put(&mut d13, rt::k(K + 7 /* slip */).clone(), rt::g(n::G_SLIP_REPLIES))?;
V::dict(d13) }, &v_shape)?;
    if (rt::truthy(&self::_asked_last(&[v_memory.clone()])?) && !rt::eq_str(&v_shape, "started")) {
        v_pool = { let o14 = V::tuple({ let mut l15: Vec<V> = Vec::new();
        for x16 in rt::iter(&v_pool)? {
        let v_o = x16;
        if !!rt::truthy(&rt::method(&v_o, "endswith", &[rt::k(K + 4 /* ? */).clone()], &[])?) { continue; }
        l15.push(v_o.clone());
        }
l15 }); if rt::truthy(&o14) { o14 } else { v_pool.clone() } };
    }
    return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?);
}
static SIG_report_reply_for: rt::Sig = rt::Sig { name: "report_reply_for", params: &["clean", "words", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line is a regret the person is telling the bot about.
pub fn reads_as_regret(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 4 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 12).clone(), v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_NO_REGRET))? || rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_NOT_PLAIN))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_CRISIS)])?) || rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_COUNTERFACTUAL)])?)) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_FIRST_PERSON), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WISH_I), "search", &[v_clean.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G__OWN_SHOULD), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_SHOULDNT_HAVE), "search", &[v_clean.clone()], &[])?))) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_POLITE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PRACTICAL_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FUTURE_REGRET), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PUT_DOWN), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__HARM_AT_PERSON), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 13 /* \\b(?:no|dont|don't|never|not)\\s+regrets?\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 14 /* \\bregrets?\\s+(?:nothing|none)\\b */).clone(), v_clean.clone()], &[])?) || rt::contains(&v_clean, rt::k(K + 15 /* regret a thing */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_REGRET), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SHOULDNT_HAVE), "search", &[v_clean.clone()], &[])?))));
}
static SIG_reads_as_regret: rt::Sig = rt::Sig { name: "reads_as_regret", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// A reply to a regret, or None to leave the line to the caller.
///
/// `repaired` is the same line with its chat-speak put right, as the rest of the composer
/// reads one (bot/understanding's `plain`). The words above are written for the standard
/// spelling, so "i shudnt have said anything" was a regret when it was typed with its
/// apostrophe and a small account of the day when it was not - the same feeling, two turns
/// depending on how fast the person typed. The typed line is asked first, so a line that
/// reads with no repair is untouched.
pub fn regret_reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_repaired = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_pool = V::Undef;
    v_said = v_clean.clone();
    v_words = { let o17 = v_words.clone(); if rt::truthy(&o17) { o17 } else { rt::split(&v_clean)? } };
    if !rt::truthy(&self::reads_as_regret(&[v_clean.clone(), v_words.clone()])?) {
        if !(rt::truthy(&v_repaired) && !rt::eq(&v_repaired, &v_clean) && rt::truthy(&self::reads_as_regret(&[v_repaired.clone(), rt::split(&v_repaired)?])?)) {
            return Ok(V::None);
        }
        v_said = v_repaired.clone();
        v_words = rt::split(&v_repaired)?;
    }
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_ASKS))? || rt::truthy(&self::_has_phrase(&[v_said.clone(), rt::g(n::G_DOUBT)])?)) {
        return Ok(V::None);
    }
    v_pool = if rt::truthy(&self::_asked_last(&[v_memory.clone()])?) { rt::g(n::G_REGRET_LINES_PLAIN) } else { rt::g(n::G_REGRET_LINES) };
    return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_said.clone()])?);
}
static SIG_regret_reply_for: rt::Sig = rt::Sig { name: "regret_reply_for", params: &["clean", "words", "memory", "repaired"], positional: 4, vararg: false, kwarg: false };

/// A reply to a line that is only what one of their people will not have, or None.
pub fn _a_taste_they_refuse(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_pattern = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_person = V::Undef;
    if (!rt::isa(&v_clean, &[B::str]) || rt::contains(&v_clean, rt::k(K + 4 /* ? */))?) {
        return Ok(V::None);
    }
    'l19: for x18 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_THEIR_DISLIKE), rt::g(n::G_THEIR_DISLIKE_LINES)]), V::tuple(vec![rt::g(n::G_THEIR_HATE), rt::g(n::G_THEIR_HATE_LINES)])]))? {
        let w20 = x18;
        let u20 = rt::unpack(&w20, 2)?;
        v_pattern = u20[0].clone();
        v_pool = u20[1].clone();
        v_match = rt::method(&v_pattern, "match", &[v_clean.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l19;
        }
        v_thing = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 16 /* thing */).clone()], &[])?)?)?], &[])?;
        v_bare = rt::b(B::re_sub, &[rt::k(K + 17 /* ^(?:the|a|an|his|her|their|its)  */).clone(), rt::k(K + 1 /*  */).clone(), v_thing.clone()], &[])?;
        if { let mut r21 = false;
        'g21: for x22 in rt::iter(&rt::g(n::G_THE_THING_IS_A_CLAUSE))? {
        let v_hang = x22;
        if rt::contains(&rt::add(&rt::add(rt::k(K + 0 /*   */), &v_thing)?, rt::k(K + 0 /*   */))?, &v_hang)? { r21 = true; break 'g21; }
        }
r21 } {
            continue 'l19;
        }
        if (!rt::truthy(&v_bare) || rt::gt(&V::int(rt::len(&rt::split(&v_bare)?)?), &rt::g(n::G_TASTE_TOO_LONG))?) {
            continue 'l19;
        }
        if (rt::contains(&rt::g(n::G_NOT_A_THING), &v_bare)? || rt::meets(&rt::b(B::set, &[rt::split(&v_bare)?], &[])?, &rt::g(n::G_NOT_A_TASTE_AS_A_THING))?) {
            continue 'l19;
        }
        if (rt::contains(&rt::g(n::G_AGE_WORDS), &rt::index(&rt::split(&v_bare)?, &V::Int(0))?)? || rt::truthy(&rt::method(&v_bare, "isdigit", &[], &[])?)) {
            continue 'l19;
        }
        v_thing = rt::b(B::re_sub, &[rt::k(K + 18 /* \\b(?:my|our)\\b */).clone(), rt::k(K + 19 /* your */).clone(), v_thing.clone()], &[])?;
        v_person = rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 20 /* person */).clone()], &[])?)?;
        return Ok(self::_pick_filled(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["line", "thing", "person"], positional: 3, vararg: false, kwarg: false }; let defaults = vec![V::Undef, v_thing.clone(), v_person.clone()]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_line = a[0].clone();
        let mut v_thing = a[1].clone();
        let mut v_person = a[2].clone();
        Ok(self::fill_person(&[rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 21 /* {Thing} */).clone(), rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?], &[])?, "replace", &[rt::k(K + 22 /* {thing} */).clone(), v_thing.clone()], &[])?, v_person.clone()])?)
}) }])?);
    }
    return Ok(V::None);
}
static SIG__a_taste_they_refuse: rt::Sig = rt::Sig { name: "_a_taste_they_refuse", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pronoun, the object and the verb forms for the person word in the line.
pub fn person_pronouns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_person_word = a[0].clone();
    let mut v_word = V::Undef;
    v_word = rt::lower(&rt::strip(&rt::str(&{ let o23 = v_person_word.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if rt::contains(&rt::g(n::G_SHE_PEOPLE), &v_word)? {
        return Ok(rt::g(n::G_SHE_PERSON));
    }
    if rt::contains(&rt::g(n::G_HE_PEOPLE), &v_word)? {
        return Ok(rt::g(n::G_HE_PERSON));
    }
    return Ok(rt::g(n::G_THEY_PERSON));
}
static SIG_person_pronouns: rt::Sig = rt::Sig { name: "person_pronouns", params: &["person_word"], positional: 1, vararg: false, kwarg: false };

/// The pool line with the person's own pronouns and the verb that agrees with them.
///
/// The placeholders come in both cases, because a person's pronoun and the verb that agrees
/// with it can start a sentence as well as sit inside one: "{y}. {Do} {they} still let you fuss
/// over {them}?" was "18 years old. Do he still let you fuss over him?" while a hard "Does"
/// would have said "Does they" to a cousin. A line that starts on a placeholder is capitalised
/// for the same reason.
pub fn fill_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_person_word = a[1].clone();
    let mut v_they = V::Undef;
    let mut v_them = V::Undef;
    let mut v_their = V::Undef;
    let mut v_do = V::Undef;
    let mut v_are = V::Undef;
    let mut v_filled = V::Undef;
    let w24 = self::person_pronouns(&[v_person_word.clone()])?;
    let u24 = rt::unpack(&w24, 5)?;
    v_they = u24[0].clone();
    v_them = u24[1].clone();
    v_their = u24[2].clone();
    v_do = u24[3].clone();
    v_are = u24[4].clone();
    v_filled = rt::method(&rt::method(&rt::method(&rt::method(&rt::method(&rt::method(&rt::method(&rt::method(&rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 23 /* {they} */).clone(), v_they.clone()], &[])?, "replace", &[rt::k(K + 24 /* {them} */).clone(), v_them.clone()], &[])?, "replace", &[rt::k(K + 25 /* {their} */).clone(), v_their.clone()], &[])?, "replace", &[rt::k(K + 26 /* {do} */).clone(), v_do.clone()], &[])?, "replace", &[rt::k(K + 27 /* {are} */).clone(), v_are.clone()], &[])?, "replace", &[rt::k(K + 28 /* {They} */).clone(), rt::method(&v_they, "capitalize", &[], &[])?], &[])?, "replace", &[rt::k(K + 29 /* {Them} */).clone(), rt::method(&v_them, "capitalize", &[], &[])?], &[])?, "replace", &[rt::k(K + 30 /* {Their} */).clone(), rt::method(&v_their, "capitalize", &[], &[])?], &[])?, "replace", &[rt::k(K + 31 /* {Do} */).clone(), rt::method(&v_do, "capitalize", &[], &[])?], &[])?, "replace", &[rt::k(K + 32 /* {Are} */).clone(), rt::method(&v_are, "capitalize", &[], &[])?], &[])?;
    return Ok(v_filled.clone());
}
static SIG_fill_person: rt::Sig = rt::Sig { name: "fill_person", params: &["line", "person_word"], positional: 2, vararg: false, kwarg: false };

/// "it happens most weeks" after a mood with them, or None to leave the line to the caller.
pub fn their_mood_going_on_reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_kept = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_person = V::Undef;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 4 /* ? */))?) {
        return Ok(V::None);
    }
    v_kept = rt::get(&{ let o26 = v_memory.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 33 /* mood_with_you */))?;
    if !rt::isa(&v_kept, &[B::dict]) {
        return Ok(V::None);
    }
    v_turns = { let o27 = rt::get(&{ let o29 = v_memory.clone(); if rt::truthy(&o29) { o29 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o27) { o27 } else { V::list(vec![]) } };
    if !{ let c30_0 = V::Int(0); let c30_1 = rt::sub(&V::int(rt::len(&v_turns)?), &rt::b(B::int, &[{ let o31 = rt::get(&v_kept, rt::k(K + 34 /* at */))?; if rt::truthy(&o31) { o31 } else { V::Int(0) } }], &[])?)?; rt::le(&c30_0, &c30_1)? && { let c30_2 = V::Int(2); rt::le(&c30_1, &c30_2)? } } {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_GOING_ON), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_CRISIS)])?) {
        return Ok(V::None);
    }
    v_person = self::_pronoun_person(&[{ let o32 = rt::get(&v_kept, rt::k(K + 20 /* person */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 1 /*  */).clone() } }])?;
    return Ok(self::_pick_filled(&[rt::g(n::G_GOING_ON_LINES), v_memory.clone(), v_clean.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["line"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_person = v_person.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    Ok(self::fill_person(&[v_line.clone(), v_person.clone()])?)
}) }])?);
}
static SIG_their_mood_going_on_reply_for: rt::Sig = rt::Sig { name: "their_mood_going_on_reply_for", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The relation whose pronouns are the ones in the line: "he snapped" is a husband here.
///
/// The pronoun sets in this file are keyed by the relation ("husband", "wife"), so a bare "he"
/// filled every line with "they" - "You are left guessing when they do that" about a line that
/// said he. Anything else is passed through as it is (an empty word means "they").
pub fn _pronoun_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_person = a[0].clone();
    return Ok(rt::method(&{ let mut d33 = rt::Dict::default();
rt::dict_put(&mut d33, rt::k(K + 35 /* he */).clone(), rt::k(K + 36 /* husband */).clone())?;
rt::dict_put(&mut d33, rt::k(K + 37 /* she */).clone(), rt::k(K + 38 /* wife */).clone())?;
rt::dict_put(&mut d33, rt::k(K + 39 /* they */).clone(), rt::k(K + 1 /*  */).clone())?;
V::dict(d33) }, "get", &[v_person.clone(), v_person.clone()], &[])?);
}
static SIG__pronoun_person: rt::Sig = rt::Sig { name: "_pronoun_person", params: &["person"], positional: 1, vararg: false, kwarg: false };

/// A reply to "somebody was off with me", or None to leave the line to whoever owns it.
pub fn their_mood_with_you_reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    let v_person = rt::cell(V::Undef);
    let mut v_word = V::Undef;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 4 /* ? */))?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_THEIR_MOOD_WITH_YOU), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_clean)?], &[])?;
    if (rt::truthy(&self::_has_phrase(&[v_said.clone(), rt::g(n::G_CRISIS)])?) || rt::truthy(&self::_has_phrase(&[v_said.clone(), rt::g(n::G_NOT_PLAIN)])?)) {
        return Ok(V::None);
    }
    v_person.set(rt::k(K + 1 /*  */).clone());
    'l35: for x34 in rt::iter(rt::k(K + 40))? {
        v_word = x34;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 41 /* \\b */), &v_word)?, rt::k(K + 41 /* \\b */))?, v_said.clone()], &[])?) {
            v_person.set(v_word.clone());
            break 'l35;
        }
    }
    v_person.set(self::_pronoun_person(&[v_person.get()])?);
    if rt::isa(&v_memory, &[B::dict]) {
        let w38 = { let mut d36 = rt::Dict::default();
rt::dict_put(&mut d36, rt::k(K + 20 /* person */).clone(), v_person.get())?;
rt::dict_put(&mut d36, rt::k(K + 34 /* at */).clone(), V::int(rt::len(&{ let o37 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o37) { o37 } else { V::list(vec![]) } })?))?;
V::dict(d36) };
        rt::set_index(&v_memory, rt::k(K + 33 /* mood_with_you */), w38)?;
    }
    return Ok(self::_pick_filled(&[rt::g(n::G_THEIR_MOOD_WITH_YOU_LINES), v_memory.clone(), v_clean.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["line"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_person = v_person.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    Ok(self::fill_person(&[v_line.clone(), rt::bound(&v_person.get(), "person")?])?)
}) }])?);
}
static SIG_their_mood_with_you_reply_for: rt::Sig = rt::Sig { name: "their_mood_with_you_reply_for", params: &["clean", "words", "memory"], positional: 3, vararg: false, kwarg: false };

/// The place as a person would write it, for a pool line that opens with it.
pub fn name_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_place = V::Undef;
    let mut v_lead = V::Undef;
    v_place = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_said)?], &[])?;
    v_lead = rt::k(K + 1 /*  */).clone();
    if (rt::truthy(&rt::method(&rt::lower(&v_place)?, "startswith", &[rt::k(K + 42 /* the  */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_place)?), &V::Int(4))?) {
        let p39_0 = rt::k(K + 43 /* The  */).clone();
        let p39_1 = rt::slice(&v_place, &V::Int(4), &V::None, &V::None)?;
        v_lead = p39_0;
        v_place = p39_1;
    }
    return Ok(rt::add(&v_lead, &rt::join(rt::k(K + 0 /*   */), { let mut l40: Vec<V> = Vec::new();
    for x41 in rt::iter(&rt::split(&v_place)?)? {
    let v_word = x41;
    l40.push(rt::method(&rt::g(n::G_PLACE_CODES), "get", &[rt::lower(&v_word)?, rt::method(&v_word, "title", &[], &[])?], &[])?);
    }
l40 })?)?);
}
static SIG_name_a_place: rt::Sig = rt::Sig { name: "name_a_place", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The pool line with the age filled in: a one-year-old is "1 year old", not "1 years".
pub fn fill_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_n = a[1].clone();
    let mut v_months = a[2].clone();
    let mut v_years = V::Undef;
    let mut v_count = V::Undef;
    v_years = { let mut s42 = String::new(); rt::push_str(&mut s42, &v_n); s42.push_str(" year"); rt::push_str(&mut s42, &if !rt::eq(&v_n, &V::Int(1)) { rt::k(K + 44 /* s */).clone() } else { rt::k(K + 1 /*  */).clone() }); s42.push_str(" old"); V::from(s42) };
    v_count = if rt::truthy(&v_months) { { let mut s43 = String::new(); rt::push_str(&mut s43, &v_n); s43.push_str(" month"); rt::push_str(&mut s43, &if !rt::eq(&v_n, &V::Int(1)) { rt::k(K + 44 /* s */).clone() } else { rt::k(K + 1 /*  */).clone() }); V::from(s43) } } else { v_years.clone() };
    return Ok(rt::method(&rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 45 /* {y} */).clone(), v_years.clone()], &[])?, "replace", &[rt::k(K + 46 /* {m} */).clone(), v_count.clone()], &[])?, "replace", &[rt::k(K + 47 /* {n} */).clone(), rt::str(&v_n)], &[])?);
}
static SIG_fill_age: rt::Sig = rt::Sig { name: "fill_age", params: &["line", "n", "months"], positional: 3, vararg: false, kwarg: false };

/// The pool for a child of this age: a baby is a different conversation from a grown one.
pub fn _age_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_n = a[0].clone();
    let mut v_months = a[1].clone();
    if (rt::truthy(&v_months) && rt::le(&v_n, &V::Int(30))?) {
        return Ok(rt::g(n::G_THEIR_BABY_LINES));
    }
    if rt::lt(&v_n, &V::Int(5))? {
        return Ok(rt::g(n::G_THEIR_SMALL_LINES));
    }
    if rt::lt(&v_n, &V::Int(13))? {
        return Ok(rt::g(n::G_THEIR_CHILD_LINES));
    }
    if rt::lt(&v_n, &V::Int(18))? {
        return Ok(rt::g(n::G_THEIR_TEEN_LINES));
    }
    return Ok(rt::g(n::G_THEIR_GROWN_LINES));
}
static SIG__age_pool: rt::Sig = rt::Sig { name: "_age_pool", params: &["n", "months"], positional: 2, vararg: false, kwarg: false };

/// The job the phrase names, written the way a person would, or None if it names no job.
///
/// "nurse" and "builder" are on the store's list. "care assistant" is the same trade with a word
/// in front, so a two-word phrase counts when one of its words does. "of thirty years" is not a
/// job however the line is read, and more than two words is a description, not a trade.
pub fn _the_job_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l44: Vec<V> = Vec::new();
    for x45 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 48 /* [\\s'-]+ */).clone(), rt::strip(&rt::str(&{ let o46 = v_phrase.clone(); if rt::truthy(&o46) { o46 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_w = x45;
    if !rt::truthy(&v_w) { continue; }
    l44.push(v_w.clone());
    }
l44 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(2))?) {
        return Ok(V::None);
    }
    if !rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(crate::memory::facts::n::G_JOB_WORDS))? {
        return Ok(V::None);
    }
    return Ok(rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?, "title", &[], &[])?);
}
static SIG__the_job_in: rt::Sig = rt::Sig { name: "_the_job_in", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// One of the pool, chosen after the line is filled in.
///
/// The pools carry the person's word, the number and the pronouns as placeholders, and the picker
/// keeps the reply just given out of the choice. Choosing a template and filling it afterwards
/// hides the line from the picker, so "my brother is a chef" then "he works in town" asked "what
/// does a normal day look like for him?" twice running. Filling first, then choosing, is the same
/// reply with the repeat actually visible to it.
pub fn _pick_filled(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_fill = a[3].clone();
    return Ok(crate::compose::pick(&[V::list({ let mut l47: Vec<V> = Vec::new();
    for x48 in rt::iter(&v_lines)? {
    let v_line = x48;
    l47.push(rt::call(&v_fill.clone(), &[v_line.clone()], &[])?);
    }
l47 }), v_memory.clone(), v_clean.clone()])?);
}
static SIG__pick_filled: rt::Sig = rt::Sig { name: "_pick_filled", params: &["lines", "memory", "clean", "fill"], positional: 4, vararg: false, kwarg: false };

/// Every entry the store holds for that name, the people and the animals.
pub fn _the_people_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_found = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_theirs = V::Undef;
    v_held = if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) };
    v_found = V::list(vec![]);
    'l52: for x50 in rt::iter(&{ let o51 = rt::get(&v_held, rt::k(K + 49 /* others */))?; if rt::truthy(&o51) { o51 } else { V::list(vec![]) } })? {
        v_entry = x50;
        if (rt::isa(&v_entry, &[B::dict]) && rt::eq(&rt::lower(&rt::strip(&rt::str(&{ let o53 = rt::get(&v_entry, rt::k(K + 50 /* name */))?; if rt::truthy(&o53) { o53 } else { rt::k(K + 1 /*  */).clone() } }))?)?, &v_name)) {
            let _ = rt::method(&v_found, "append", &[v_entry.clone()], &[])?;
        }
    }
    v_theirs = if rt::isa(&rt::get(&v_held, rt::k(K + 51 /* user */))?, &[B::dict]) { rt::get(&v_held, rt::k(K + 51 /* user */))? } else { V::dict(rt::Dict::default()) };
    'l57: for x55 in rt::iter(&{ let o56 = rt::get(&v_theirs, rt::k(K + 52 /* pets */))?; if rt::truthy(&o56) { o56 } else { V::list(vec![]) } })? {
        v_entry = x55;
        if (rt::isa(&v_entry, &[B::dict]) && rt::eq(&rt::lower(&rt::strip(&rt::str(&{ let o58 = rt::get(&v_entry, rt::k(K + 50 /* name */))?; if rt::truthy(&o58) { o58 } else { rt::k(K + 1 /*  */).clone() } }))?)?, &v_name)) {
            let _ = rt::method(&v_found, "append", &[v_entry.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__the_people_in: rt::Sig = rt::Sig { name: "_the_people_in", params: &["memory", "name"], positional: 2, vararg: false, kwarg: false };

/// The age an earlier turn gave that name, or None: the store overwrites it in place.
pub fn _the_age_i_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_old = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_value = V::Undef;
    v_held = if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) };
    v_old = V::None;
    'l62: for x60 in rt::iter(&{ let o61 = rt::get(&v_held, rt::k(K + 53 /* facts_log */))?; if rt::truthy(&o61) { o61 } else { V::list(vec![]) } })? {
        v_fact = x60;
        v_value = if rt::isa(&v_fact, &[B::dict]) { rt::get(&v_fact, rt::k(K + 54 /* value */))? } else { V::None };
        if !rt::isa(&v_value, &[B::dict]) {
            continue 'l62;
        }
        if !rt::eq(&rt::lower(&rt::strip(&rt::str(&{ let o63 = rt::get(&v_value, rt::k(K + 50 /* name */))?; if rt::truthy(&o63) { o63 } else { rt::k(K + 1 /*  */).clone() } }))?)?, &v_name) {
            continue 'l62;
        }
        if (rt::isa(&rt::get(&v_value, rt::k(K + 55 /* age */))?, &[B::int]) && rt::truthy(&rt::index(&v_value, rt::k(K + 55 /* age */))?)) {
            v_old = rt::index(&v_value, rt::k(K + 55 /* age */))?;
        }
    }
    return Ok(v_old.clone());
}
static SIG__the_age_i_had: rt::Sig = rt::Sig { name: "_the_age_i_had", params: &["name", "memory"], positional: 2, vararg: false, kwarg: false };

/// A known child or animal, named alone with a new age, said back with the age it had.
pub fn _an_age_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_name = V::Undef;
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    let mut v_n = V::Undef;
    let mut v_spelled = V::Undef;
    let mut v_old = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_A_MILESTONE_TAIL), "search", &[{ let o64 = v_clean.clone(); if rt::truthy(&o64) { o64 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_A_HELD_NAME_AND_AN_AGE), "match", &[{ let o65 = v_clean.clone(); if rt::truthy(&o65) { o65 } else { rt::k(K + 1 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_name = rt::method(&v_match, "group", &[rt::k(K + 50 /* name */).clone()], &[])?;
    v_found = self::_the_people_in(&[v_memory.clone(), v_name.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_said = rt::method(&v_match, "group", &[rt::k(K + 56 /* n */).clone()], &[])?;
    v_n = if rt::truthy(&rt::method(&v_said, "isdigit", &[], &[])?) { rt::b(B::int, &[v_said.clone()], &[])? } else { rt::index(&rt::g(n::G_AGE_WORDS), &v_said)? };
    if (!rt::truthy(&v_n) || rt::gt(&v_n, &V::Int(120))?) {
        return Ok(V::None);
    }
    v_spelled = rt::method(&rt::strip(&rt::str(&{ let o66 = rt::get(&rt::index(&v_found, &V::Int(0))?, rt::k(K + 50 /* name */))?; if rt::truthy(&o66) { o66 } else { v_name.clone() } }))?, "title", &[], &[])?;
    v_old = self::_the_age_i_had(&[v_name.clone(), v_memory.clone()])?;
    if (!rt::isa(&v_old, &[B::int]) || !rt::truthy(&v_old)) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_AGE_FIRST_TOLD), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("name", v_spelled.clone()), ("n", v_n.clone())])?);
    }
    if rt::eq(&v_old, &v_n) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_AGE_ALREADY_HAD), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("name", v_spelled.clone()), ("n", v_n.clone())])?);
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_AGE_PUT_RIGHT), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("name", v_spelled.clone()), ("n", v_n.clone()), ("old", v_old.clone())])?);
}
static SIG__an_age_put_right: rt::Sig = rt::Sig { name: "_an_age_put_right", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A reply to a plain fact about one of their people, or None to leave it to the caller.
pub fn their_people_reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_refused = V::Undef;
    let mut v_put_right = V::Undef;
    let v_match = rt::cell(V::Undef);
    let v_said = rt::cell(V::Undef);
    let v_n = rt::cell(V::Undef);
    let mut v_job = V::Undef;
    let mut v_place = V::Undef;
    let v_name = rt::cell(V::Undef);
    let v_months = rt::cell(V::Undef);
    let mut v_person = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_line = V::Undef;
    let mut v_names = V::Undef;
    let mut v_thing = V::Undef;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 4 /* ? */))?) {
        return Ok(V::None);
    }
    v_clean = { let o67 = crate::understanding::normalize::without_leaders(&[v_clean.clone()])?; if rt::truthy(&o67) { o67 } else { v_clean.clone() } };
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_NOT_PLAIN))? || rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_CRISIS)])?)) {
        return Ok(V::None);
    }
    v_refused = self::_a_taste_they_refuse(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_refused) {
        return Ok(v_refused.clone());
    }
    v_put_right = self::_an_age_put_right(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_put_right) {
        return Ok(v_put_right.clone());
    }
    v_match.set(rt::method(&rt::g(n::G_THEIR_ELDER_AGE), "match", &[v_clean.clone()], &[])?);
    if rt::truthy(&v_match.get()) {
        v_said.set(rt::method(&v_match.get(), "group", &[rt::k(K + 56 /* n */).clone()], &[])?);
        v_n.set(if rt::truthy(&rt::method(&v_said.get(), "isdigit", &[], &[])?) { rt::b(B::int, &[v_said.get()], &[])? } else { rt::index(&rt::g(n::G_AGE_WORDS), &v_said.get())? });
        return Ok(self::_pick_filled(&[rt::g(n::G_THEIR_ELDER_LINES), v_memory.clone(), v_clean.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["line"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_match = v_match.clone(); let v_n = v_n.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_line = a[0].clone();
        Ok(self::fill_person(&[self::fill_age(&[v_line.clone(), rt::bound(&v_n.get(), "n")?, V::Bool(false)])?, rt::method(&rt::bound(&v_match.get(), "match")?, "group", &[rt::k(K + 20 /* person */).clone()], &[])?])?)
}) }])?);
    }
    v_match.set(rt::method(&rt::g(n::G_THEIR_JOB), "match", &[v_clean.clone()], &[])?);
    if rt::truthy(&v_match.get()) {
        v_job = self::_the_job_in(&[rt::method(&v_match.get(), "group", &[rt::k(K + 57 /* phrase */).clone()], &[])?])?;
        if rt::truthy(&v_job) {
            return Ok(self::_pick_filled(&[rt::g(n::G_THEIR_JOB_LINES), v_memory.clone(), v_clean.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["line"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_job = v_job.clone(); let v_match = v_match.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_line = a[0].clone();
            Ok(self::fill_person(&[rt::method(&v_line, "replace", &[rt::k(K + 58 /* {Job} */).clone(), v_job.clone()], &[])?, rt::method(&rt::bound(&v_match.get(), "match")?, "group", &[rt::k(K + 20 /* person */).clone()], &[])?])?)
}) }])?);
        }
    }
    v_match.set(rt::method(&rt::g(n::G_THEIR_PLACE), "match", &[v_clean.clone()], &[])?);
    if rt::truthy(&v_match.get()) {
        v_place = self::name_a_place(&[rt::method(&v_match.get(), "group", &[rt::k(K + 59 /* place */).clone()], &[])?])?;
        return Ok(self::_pick_filled(&[rt::g(n::G_THEIR_PLACE_LINES), v_memory.clone(), v_clean.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["line"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_match = v_match.clone(); let v_place = v_place.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_line = a[0].clone();
        Ok(self::fill_person(&[rt::method(&v_line, "replace", &[rt::k(K + 60 /* {place} */).clone(), v_place.clone()], &[])?, rt::method(&rt::bound(&v_match.get(), "match")?, "group", &[rt::k(K + 20 /* person */).clone()], &[])?])?)
}) }])?);
    }
    v_match.set(rt::method(&rt::g(n::G_THEIR_NAME_AGE), "match", &[v_clean.clone()], &[])?);
    if rt::truthy(&v_match.get()) {
        v_name.set(rt::method(&rt::strip(&rt::method(&v_match.get(), "group", &[rt::k(K + 50 /* name */).clone()], &[])?)?, "title", &[], &[])?);
        v_n.set(rt::str(&rt::b(B::int, &[rt::method(&v_match.get(), "group", &[rt::k(K + 55 /* age */).clone()], &[])?], &[])?));
        return Ok(self::_pick_filled(&[rt::g(n::G_THEIR_NAME_AGE_LINES), v_memory.clone(), v_clean.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["line"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_match = v_match.clone(); let v_n = v_n.clone(); let v_name = v_name.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_line = a[0].clone();
        Ok(self::fill_person(&[rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 61 /* {name} */).clone(), rt::bound(&v_name.get(), "name")?], &[])?, "replace", &[rt::k(K + 47 /* {n} */).clone(), rt::bound(&v_n.get(), "n")?], &[])?, rt::method(&rt::bound(&v_match.get(), "match")?, "group", &[rt::k(K + 20 /* person */).clone()], &[])?])?)
}) }])?);
    }
    v_match.set(rt::method(&rt::g(n::G_THEIR_AGE), "match", &[v_clean.clone()], &[])?);
    if rt::truthy(&v_match.get()) {
        v_months.set(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 62 /* months?|mths?|\\bmth\\b */).clone(), rt::method(&v_match.get(), "group", &[V::Int(0)], &[])?], &[])?)));
        v_said.set(rt::method(&v_match.get(), "group", &[rt::k(K + 56 /* n */).clone()], &[])?);
        v_n.set(if rt::truthy(&rt::method(&v_said.get(), "isdigit", &[], &[])?) { rt::b(B::int, &[v_said.get()], &[])? } else { rt::index(&rt::g(n::G_AGE_WORDS), &v_said.get())? });
        if (!rt::truthy(&v_months.get()) && rt::truthy(&rt::method(&v_said.get(), "isdigit", &[], &[])?) && rt::contains(&rt::g(n::G_BABY_WORDS), &rt::method(&v_match.get(), "group", &[rt::k(K + 20 /* person */).clone()], &[])?)? && !rt::truthy(&rt::method(&rt::g(n::G_YEAR_UNIT), "search", &[rt::method(&v_match.get(), "group", &[V::Int(0)], &[])?], &[])?)) {
            if rt::gt(&v_n.get(), &V::Int(24))? {
                return Ok(V::None);
            }
            v_months.set(V::Bool(true));
        }
        return Ok(self::_pick_filled(&[self::_age_pool(&[v_n.get(), v_months.get()])?, v_memory.clone(), v_clean.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["line"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_match = v_match.clone(); let v_months = v_months.clone(); let v_n = v_n.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_line = a[0].clone();
        Ok(self::fill_person(&[self::fill_age(&[v_line.clone(), rt::bound(&v_n.get(), "n")?, rt::bound(&v_months.get(), "months")?])?, rt::method(&rt::bound(&v_match.get(), "match")?, "group", &[rt::k(K + 20 /* person */).clone()], &[])?])?)
}) }])?);
    }
    v_match.set(rt::method(&rt::g(n::G_THEIR_NAME), "match", &[v_clean.clone()], &[])?);
    if rt::truthy(&v_match.get()) {
        v_name.set(rt::method(&rt::strip(&rt::method(&v_match.get(), "group", &[rt::k(K + 50 /* name */).clone()], &[])?)?, "title", &[], &[])?);
        v_person = rt::lower(&rt::strip(&{ let o68 = rt::method(&v_match.get(), "group", &[rt::k(K + 20 /* person */).clone()], &[])?; if rt::truthy(&o68) { o68 } else { rt::k(K + 1 /*  */).clone() } })?)?;
        v_pool = if rt::contains(&rt::g(n::G_A_CHILD_NAMED), &v_person)? { rt::g(n::G_THEIR_NAME_LINES) } else { rt::g(n::G_THEIR_NAME_GROWN_LINES) };
        return Ok(self::_pick_filled(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["line"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_match = v_match.clone(); let v_name = v_name.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_line = a[0].clone();
        Ok(self::fill_person(&[rt::method(&v_line, "replace", &[rt::k(K + 61 /* {name} */).clone(), rt::bound(&v_name.get(), "name")?], &[])?, rt::method(&rt::bound(&v_match.get(), "match")?, "group", &[rt::k(K + 20 /* person */).clone()], &[])?])?)
}) }])?);
    }
    v_match.set(rt::method(&rt::g(n::G_THEIR_NAME_SO), "match", &[v_clean.clone()], &[])?);
    if rt::truthy(&v_match.get()) {
        v_name.set(rt::strip(&rt::method(&v_match.get(), "group", &[rt::k(K + 50 /* name */).clone()], &[])?)?);
        if rt::truthy(&crate::memory::facts::a_name_could_be(&[rt::lower(&v_name.get())?])?) {
            v_line = crate::compose::pick(&[rt::g(n::G_THEIR_NAME_AGE_LINES), v_memory.clone(), v_clean.clone()])?;
            v_line = rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 61 /* {name} */).clone(), rt::method(&v_name.get(), "title", &[], &[])?], &[])?, "replace", &[rt::k(K + 47 /* {n} */).clone(), rt::str(&rt::b(B::int, &[rt::method(&v_match.get(), "group", &[rt::k(K + 55 /* age */).clone()], &[])?], &[])?)], &[])?;
            return Ok(self::fill_person(&[v_line.clone(), rt::method(&v_match.get(), "group", &[rt::k(K + 20 /* person */).clone()], &[])?])?);
        }
    }
    v_match.set(rt::method(&rt::g(n::G_THEIR_CALLED), "match", &[v_clean.clone()], &[])?);
    if rt::truthy(&v_match.get()) {
        v_names = V::list({ let mut l69: Vec<V> = Vec::new();
        for x70 in rt::iter(&rt::method(&rt::method(&v_match.get(), "group", &[rt::k(K + 63 /* names */).clone()], &[])?, "split", &[rt::k(K + 64 /*  and  */).clone()], &[])?)? {
        let v_word = x70;
        l69.push(rt::strip(&v_word)?);
        }
l69 });
        if { let mut r71 = true;
        'g71: for x72 in rt::iter(&v_names)? {
        let v_word = x72;
        if !(rt::truthy(&crate::memory::facts::a_name_could_be(&[rt::lower(&v_word)?])?) && !rt::contains(&rt::g(n::G_NOT_A_NAME_AFTER_CALLED), &rt::lower(&v_word)?)? && !rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) { r71 = false; break 'g71; }
        }
r71 } {
            v_said.set(rt::join(rt::k(K + 64 /*  and  */), { let mut l73: Vec<V> = Vec::new();
            for x74 in rt::iter(&v_names)? {
            let v_word = x74;
            l73.push(rt::method(&v_word, "title", &[], &[])?);
            }
l73 })?);
            if rt::eq(&V::int(rt::len(&v_names)?), &V::Int(2)) {
                return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_THEIR_NAMES_LINES), v_memory.clone(), v_clean.clone()])?, "replace", &[rt::k(K + 65 /* {names} */).clone(), v_said.get()], &[])?);
            }
            if rt::truthy(&rt::method(&v_match.get(), "group", &[rt::k(K + 55 /* age */).clone()], &[])?) {
                v_line = crate::compose::pick(&[rt::g(n::G_THEIR_NAME_AGE_LINES), v_memory.clone(), v_clean.clone()])?;
                return Ok(rt::method(&rt::method(&self::fill_person(&[v_line.clone(), rt::method(&v_match.get(), "group", &[rt::k(K + 20 /* person */).clone()], &[])?])?, "replace", &[rt::k(K + 61 /* {name} */).clone(), v_said.get()], &[])?, "replace", &[rt::k(K + 47 /* {n} */).clone(), rt::str(&rt::b(B::int, &[rt::method(&v_match.get(), "group", &[rt::k(K + 55 /* age */).clone()], &[])?], &[])?)], &[])?);
            }
            v_line = rt::method(&crate::compose::pick(&[rt::g(n::G_THEIR_NAME_LINES), v_memory.clone(), v_clean.clone()])?, "replace", &[rt::k(K + 61 /* {name} */).clone(), v_said.get()], &[])?;
            return Ok(self::fill_person(&[v_line.clone(), rt::method(&v_match.get(), "group", &[rt::k(K + 20 /* person */).clone()], &[])?])?);
        }
    }
    v_match.set(rt::method(&rt::g(n::G_THEIR_LIKING), "match", &[v_clean.clone()], &[])?);
    if rt::truthy(&v_match.get()) {
        v_thing = rt::strip(&rt::method(&v_match.get(), "group", &[rt::k(K + 16 /* thing */).clone()], &[])?)?;
        if rt::contains(&rt::g(n::G_NOT_A_THING), &rt::index(&rt::split(&v_thing)?, &V::Int(0))?)? {
            return Ok(V::None);
        }
        if { let mut r75 = false;
        'g75: for x76 in rt::iter(&rt::g(n::G_THE_THING_IS_A_CLAUSE))? {
        let v_word = x76;
        if rt::contains(&{ let mut s77 = String::new(); s77.push_str(" "); rt::push_str(&mut s77, &v_thing); s77.push_str(" "); V::from(s77) }, &v_word)? { r75 = true; break 'g75; }
        }
r75 } {
            return Ok(V::None);
        }
        v_said.set(rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?);
        return Ok(self::_pick_filled(&[rt::g(n::G_THEIR_LIKING_LINES), v_memory.clone(), v_clean.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["line"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_match = v_match.clone(); let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_line = a[0].clone();
        Ok(self::fill_person(&[rt::method(&v_line, "replace", &[rt::k(K + 22 /* {thing} */).clone(), rt::bound(&v_said.get(), "said")?], &[])?, rt::method(&rt::bound(&v_match.get(), "match")?, "group", &[rt::k(K + 20 /* person */).clone()], &[])?])?)
}) }])?);
    }
    return Ok(V::None);
}
static SIG_their_people_reply_for: rt::Sig = rt::Sig { name: "their_people_reply_for", params: &["clean", "words", "memory"], positional: 3, vararg: false, kwarg: false };

/// The thing the line says they have, and which class it is in, or None.
pub fn _the_thing_they_have(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_article = V::Undef;
    let mut v_words = V::Undef;
    let mut v_key = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::strip(&rt::lower(&rt::str(&{ let o78 = v_clean.clone(); if rt::truthy(&o78) { o78 } else { rt::k(K + 1 /*  */).clone() } }))?)?, "rstrip", &[rt::k(K + 66 /* .!, */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 4 /* ? */))?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_OWN_HAVE), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_thing = rt::strip(&{ let o80 = rt::method(&v_match, "group", &[rt::k(K + 68 /* one */).clone()], &[])?; if rt::truthy(&o80) { o80 } else { { let o79 = rt::method(&v_match, "group", &[rt::k(K + 67 /* two */).clone()], &[])?; if rt::truthy(&o79) { o79 } else { rt::k(K + 1 /*  */).clone() } } } })?;
    'l82: for x81 in rt::iter(&rt::g(n::G_OWN_ARTICLE))? {
        v_article = x81;
        if rt::truthy(&rt::method(&v_thing, "startswith", &[v_article.clone()], &[])?) {
            v_thing = rt::slice(&v_thing, &V::int(rt::len(&v_article)?), &V::None, &V::None)?;
            break 'l82;
        }
    }
    v_thing = rt::strip(&rt::method(&rt::g(n::G_OWN_TAIL), "sub", &[rt::k(K + 1 /*  */).clone(), v_thing.clone()], &[])?)?;
    v_words = rt::split(&v_thing)?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(4))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_OWN_NOT_THE_THING), "search", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OWN_FAULT), "search", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OWN_TIME), "search", &[v_thing.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OWN_TWO_THINGS), "search", &[v_thing.clone()], &[])?) {
        return Ok(V::None);
    }
    v_key = self::_the_class_word(&[v_thing.clone()])?;
    if !rt::truthy(&v_key) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_thing.clone(), if rt::contains(&rt::g(n::G_OWN_SPACES), &v_key)? { rt::k(K + 69 /* space */).clone() } else { rt::k(K + 70 /* kit */).clone() }]));
}
static SIG__the_thing_they_have: rt::Sig = rt::Sig { name: "_the_thing_they_have", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The longest ending of the phrase that names a space or a piece of kit, or "".
///
/// Longest first, so "sewing machine" is not read as a machine and "record player" is not read as
/// a player - the two-word names are things of their own.
pub fn _the_class_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_size = V::Undef;
    let mut v_tail = V::Undef;
    v_words = rt::split(&rt::str(&{ let o83 = v_thing.clone(); if rt::truthy(&o83) { o83 } else { rt::k(K + 1 /*  */).clone() } }))?;
    'l85: for x84 in rt::iter(rt::k(K + 71))? {
        v_size = x84;
        if rt::ge(&V::int(rt::len(&v_words)?), &v_size)? {
            v_tail = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &rt::neg(&v_size)?, &V::None, &V::None)?], &[])?;
            if (rt::contains(&rt::g(n::G_OWN_SPACES), &v_tail)? || rt::contains(&rt::g(n::G_OWN_KIT), &v_tail)? || rt::contains(&rt::g(n::G_OWN_KIT_NAMES), &v_tail)? || rt::contains(&rt::g(n::G_OWN_FACTS), &v_tail)?) {
                return Ok(v_tail.clone());
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_class_word: rt::Sig = rt::Sig { name: "_the_class_word", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// A or An, by the sound the first word makes: "an allotment", "a spare room".
pub fn _article(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_word = V::Undef;
    v_word = rt::lower(&rt::strip(&rt::str(&{ let o86 = v_thing.clone(); if rt::truthy(&o86) { o86 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_word) {
        return Ok(rt::k(K + 72 /* A */).clone());
    }
    if (rt::contains(rt::k(K + 73 /* aeiou */), &rt::index(&v_word, &V::Int(0))?)? && !rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 74).clone()], &[])?)) {
        return Ok(rt::k(K + 75 /* An */).clone());
    }
    return Ok(rt::k(K + 72 /* A */).clone());
}
static SIG__article: rt::Sig = rt::Sig { name: "_article", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The one true thing about this kind of thing, filled in the way the person said it.
///
/// Matched on the head noun, so "a small patch" finds the patch, "the spare room upstairs" finds
/// the room and "a big garden" finds the garden. With no fact of its own the class line stands,
/// because a reply that only asks a question is not an answer.
pub fn _the_fact_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_article = V::Undef;
    let mut v_key = V::Undef;
    let mut v_fact = V::Undef;
    v_article = self::_article(&[v_thing.clone()])?;
    v_key = { let o87 = self::_the_class_word(&[v_thing.clone()])?; if rt::truthy(&o87) { o87 } else { rt::k(K + 1 /*  */).clone() } };
    v_fact = rt::get(&rt::g(n::G_OWN_FACTS), &v_key)?;
    if (rt::eq_str(&v_key, "car") && rt::truthy(&rt::method(&rt::g(n::G_OWN_ELECTRIC), "search", &[v_thing.clone()], &[])?)) {
        v_fact = rt::g(n::G_OWN_ELECTRIC_CAR);
    }
    if !rt::truthy(&v_fact) {
        v_fact = if rt::eq_str(&v_kind, "space") { rt::g(n::G_OWN_SPACES_PLAIN) } else { rt::g(n::G_OWN_KIT_PLAIN) };
    }
    v_fact = rt::method(&rt::method(&v_fact, "replace", &[rt::k(K + 77 /* {A} */).clone(), v_article.clone()], &[])?, "replace", &[rt::k(K + 22 /* {thing} */).clone(), v_thing.clone()], &[])?;
    return Ok(v_fact.clone());
}
static SIG__the_fact_about: rt::Sig = rt::Sig { name: "_the_fact_about", params: &["thing", "kind"], positional: 2, vararg: false, kwarg: false };

pub fn _capped(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(if rt::truthy(&v_line) { rt::add(&rt::method(&rt::index(&v_line, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_line, &V::Int(1), &V::None, &V::None)?)? } else { v_line.clone() });
}
static SIG__capped: rt::Sig = rt::Sig { name: "_capped", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// A reply to a plain fact about a thing they have, or None to leave it to the caller.
pub fn a_thing_of_theirs_reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_asks = V::Undef;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 4 /* ? */))?) {
        return Ok(V::None);
    }
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_NOT_PLAIN))? || rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_CRISIS)])?)) {
        return Ok(V::None);
    }
    v_found = self::_the_thing_they_have(&[v_clean.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w88 = v_found.clone();
    let u88 = rt::unpack(&w88, 2)?;
    v_thing = u88[0].clone();
    v_kind = u88[1].clone();
    v_fact = self::_capped(&[self::_the_fact_about(&[v_thing.clone(), v_kind.clone()])?])?;
    v_asks = if rt::eq_str(&v_kind, "space") { rt::g(n::G_OWN_ASKS) } else { rt::g(n::G_OWN_KIT_ASKS) };
    return Ok(self::_pick_filled(&[V::list({ let mut l89: Vec<V> = Vec::new();
    for x90 in rt::iter(&v_asks)? {
    let v_ask = x90;
    l89.push({ let mut s91 = String::new(); rt::push_str(&mut s91, &v_fact); s91.push_str(". "); rt::push_str(&mut s91, &v_ask); V::from(s91) });
    }
l89 }), v_memory.clone(), v_clean.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["line"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    Ok(v_line.clone())
}) }])?);
}
static SIG_a_thing_of_theirs_reply_for: rt::Sig = rt::Sig { name: "a_thing_of_theirs_reply_for", params: &["clean", "words", "memory"], positional: 3, vararg: false, kwarg: false };

/// A reply to a relationship said to be in trouble, or None to leave it to the caller.
///
/// The line has no question in it, so nothing reads it as one: without this the store files it
/// as a fact and says it back, or the floor says it is listening, and both of those answer a
/// marriage the way they answer a bus timetable.
pub fn the_two_of_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_pool = V::Undef;
    let mut v_found = V::Undef;
    let mut v_who = V::Undef;
    let mut v_pair = V::Undef;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 4 /* ? */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_RELATION_TROUBLE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_pool = V::None;
    if rt::truthy(&rt::method(&rt::g(n::G_QUIET_BETWEEN_THEM), "search", &[v_clean.clone()], &[])?) {
        v_pool = rt::g(n::G_THE_QUIET_LINES);
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G_ROWS_BETWEEN_THEM), "search", &[v_clean.clone()], &[])?) {
            v_pool = rt::g(n::G_THE_ROWS_LINES);
        } else {
            if (rt::truthy(&rt::method(&rt::g(n::G_MARRIAGE_IN_TROUBLE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BAD_WITH_THEM), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_RELATION_GONE_WRONG), "search", &[v_clean.clone()], &[])?)) {
                v_pool = rt::g(n::G_THE_RELATION_LINES);
            }
        }
    }
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    v_found = rt::b(B::re_search, &[rt::rem(rt::k(K + 78 /* \\b(?:my|our)\\s+(%s)\\b */), &rt::g(n::G__RELATION_PERSON))?, v_clean.clone()], &[])?;
    v_who = if rt::truthy(&v_found) { rt::add(rt::k(K + 79 /* your  */), &rt::method(&v_found, "group", &[V::Int(1)], &[])?)? } else { rt::k(K + 80 /* the two of you */).clone() };
    v_pair = if rt::truthy(&v_found) { rt::add(rt::k(K + 81 /* you and your  */), &rt::method(&v_found, "group", &[V::Int(1)], &[])?)? } else { rt::k(K + 80 /* the two of you */).clone() };
    return Ok(self::_pick_filled(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["line"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_pair = v_pair.clone(); let v_who = v_who.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    Ok(rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 82 /* {who} */).clone(), v_who.clone()], &[])?, "replace", &[rt::k(K + 83 /* {pair} */).clone(), v_pair.clone()], &[])?)
}) }])?);
}
static SIG_the_two_of_them: rt::Sig = rt::Sig { name: "the_two_of_them", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _has_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_phrases = a[1].clone();
    return Ok(V::Bool({ let mut r92 = false;
    'g92: for x93 in rt::iter(&v_phrases)? {
    let v_phrase = x93;
    if rt::contains(&{ let mut s94 = String::new(); s94.push_str(" "); rt::push_str(&mut s94, &v_clean); s94.push_str(" "); V::from(s94) }, &{ let mut s95 = String::new(); s95.push_str(" "); rt::push_str(&mut s95, &v_phrase); s95.push_str(" "); V::from(s95) })? { r92 = true; break 'g92; }
    }
r92 }));
}
static SIG__has_phrase: rt::Sig = rt::Sig { name: "_has_phrase", params: &["clean", "phrases"], positional: 2, vararg: false, kwarg: false };

/// True when a word is one of PLANNED_VERBS or an ordinary inflection of one.
///
/// "thinking of moving house" has to count ("moving" is the plan), while "thinking about my mum"
/// and "i keep thinking about it" must not: the object of a thought is not a plan. So the word
/// after the opener has to be a verb of the work a plan is made of, in whatever form it is said.
pub fn _planned_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_verb = V::Undef;
    if rt::contains(&rt::g(n::G_PLANNED_VERBS), &v_word)? {
        return Ok(V::Bool(true));
    }
    'l97: for x96 in rt::iter(&rt::g(n::G_PLANNED_VERBS))? {
        v_verb = x96;
        if rt::contains(&V::tuple(vec![rt::add(&v_verb, rt::k(K + 84 /* ing */))?, rt::add(&rt::slice(&v_verb, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 84 /* ing */))?, rt::add(&v_verb, rt::k(K + 44 /* s */))?, rt::add(&v_verb, rt::k(K + 85 /* d */))?, rt::add(&rt::add(&v_verb, &rt::index(&v_verb, &V::Int(-1))?)?, rt::k(K + 84 /* ing */))?, rt::add(&rt::slice(&v_verb, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 86 /* ed */))?]), &v_word)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__planned_word: rt::Sig = rt::Sig { name: "_planned_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

pub fn _going_to_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_opener = V::Undef;
    let mut v_at = V::Undef;
    let mut v_rest = V::Undef;
    'l99: for x98 in rt::iter(&rt::g(n::G_GOING_TO))? {
        v_opener = x98;
        v_at = rt::method(&v_clean, "find", &[v_opener.clone()], &[])?;
        if rt::lt(&v_at, &V::Int(0))? {
            continue 'l99;
        }
        v_rest = rt::split(&rt::slice(&v_clean, &rt::add(&v_at, &V::int(rt::len(&v_opener)?))?, &V::None, &V::None)?)?;
        if (rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(1))? && rt::contains(rt::k(K + 87), &rt::index(&v_rest, &V::Int(0))?)?) {
            return Ok(V::Bool(rt::eq_str(&rt::index(&v_rest, &V::Int(1))?, "on")));
        }
        if (rt::truthy(&v_rest) && rt::truthy(&self::_planned_word(&[rt::index(&v_rest, &V::Int(0))?])?)) {
            return Ok(V::Bool(true));
        }
        if (rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(1))? && rt::contains(rt::k(K + 89), &rt::index(&v_rest, &V::Int(0))?)? && rt::eq_str(&rt::index(&v_rest, &V::Int(1))?, "back")) {
            return Ok(V::Bool(true));
        }
        if (rt::contains(rt::k(K + 91), &rt::strip(&v_opener)?)? && !rt::meets(&rt::b(B::set, &[rt::slice(&v_rest, &V::None, &V::Int(3), &V::None)?], &[])?, &rt::g(n::G_THOUGHT_OBJECT))?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__going_to_plan: rt::Sig = rt::Sig { name: "_going_to_plan", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line says what the person means to do, over time.
pub fn reads_as_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::meets(&rt::b(B::set, &[rt::split(&v_clean)?], &[])?, &rt::g(n::G_ARRANGEMENT))? {
        return Ok(self::_has_phrase(&[v_clean.clone(), rt::g(n::G_PLAN)])?);
    }
    if (rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_PLAN)])?) || rt::truthy(&self::_going_to_plan(&[v_clean.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_BOOKED), "search", &[v_clean.clone()], &[])?) && rt::meets(&rt::b(B::set, &[rt::split(&v_clean)?], &[])?, &rt::g(n::G_STEP_NOUNS))? && rt::meets(&rt::b(B::set, &[rt::split(&v_clean)?], &[])?, &rt::g(n::G_BIGGER_PLAN))?)));
}
static SIG_reads_as_plan: rt::Sig = rt::Sig { name: "reads_as_plan", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last reply ended on a question.
pub fn _asked_last(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = { let o100 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o100) { o100 } else { V::list(vec![]) } };
    v_last = rt::strip(&rt::str(&{ let o101 = rt::get(&if rt::truthy(&v_turns) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) }, rt::k(K + 3 /* bot */))?; if rt::truthy(&o101) { o101 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(rt::method(&v_last, "endswith", &[rt::k(K + 4 /* ? */).clone()], &[])?);
}
static SIG__asked_last: rt::Sig = rt::Sig { name: "_asked_last", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the store's answer to this line only filed the want, so the reader can take it.
///
/// The test is the shape, not a list of frames: a reply that only says the line back has filed
/// the want and answered nothing, whether it opens "Noted:", "Got it -" or, straight after a
/// feeling, ends "That explains it - no wonder it sits on you." The store's own shaped answers
/// are not that shape - "So you are thinking about a horse. Who would look after it in the day?"
/// is a better reply than anything this pool can say, and it says something the line did not.
/// A death in the line keeps the store's turn whatever shape its answer has.
pub fn a_want_said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said_back = a[0].clone();
    let mut v_clean = a[1].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_A_LOSS_IN_THE_LINE), "search", &[rt::str(&{ let o103 = v_clean.clone(); if rt::truthy(&o103) { o103 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_CONDOLENCE), "search", &[rt::str(&{ let o104 = v_said_back.clone(); if rt::truthy(&o104) { o104 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::memory::ID, "repeat")?;
    return Ok(crate::memory::repeat::only_said_it_back(&[v_clean.clone(), v_said_back.clone()])?);
}
static SIG_a_want_said_back: rt::Sig = rt::Sig { name: "a_want_said_back", params: &["said_back", "clean"], positional: 2, vararg: false, kwarg: false };

/// A reply to a want somebody the person looks after has, or None to leave it to the caller.
///
/// The line is a request for help with that want, so the reply is the first step of it - never
/// the echo, which files the want and answers nothing. Everything this reader does not own is
/// left to the caller: a want of the person's own (that is `reply_for` above), a want aimed at
/// the person rather than at a thing ("my son wants me to buy him a car"), a line about a loss
/// or an emergency, and any line that asks something.
pub fn dependant_want_reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_options = V::Undef;
    if (!rt::truthy(&v_clean) || !rt::truthy(&rt::method(&rt::g(n::G_DEPENDANT_WANT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_NOT_PLAIN))? || rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_CRISIS)])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ASKED_OF_THE_PERSON), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WANTS_TO_BE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_A_WEAPON))? {
        return Ok(V::None);
    }
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_WEAPON_WORDS))? && !rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_NOT_A_WEAPON)])?)) {
        return Ok(V::None);
    }
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_ASKS))? || rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_DOUBT)])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_COUNTERFACTUAL)])?) {
        return Ok(V::None);
    }
    v_options = rt::g(n::G_DEPENDANT_WANT_REPLIES);
    if rt::truthy(&self::_asked_last(&[v_memory.clone()])?) {
        v_options = { let o105 = V::tuple({ let mut l106: Vec<V> = Vec::new();
        for x107 in rt::iter(&v_options)? {
        let v_o = x107;
        if !!rt::truthy(&rt::method(&v_o, "endswith", &[rt::k(K + 4 /* ? */).clone()], &[])?) { continue; }
        l106.push(v_o.clone());
        }
l106 }); if rt::truthy(&o105) { o105 } else { v_options.clone() } };
    }
    return Ok(crate::compose::pick(&[v_options.clone(), v_memory.clone(), v_clean.clone()])?);
}
static SIG_dependant_want_reply_for: rt::Sig = rt::Sig { name: "dependant_want_reply_for", params: &["clean", "words", "memory"], positional: 3, vararg: false, kwarg: false };

/// A short reply that fits the plan in a statement, or None to leave it to the caller.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_topics = a[3].clone();
    let mut v_options = V::Undef;
    if (!rt::truthy(&v_clean) || rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_NOT_PLAIN))? || rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_CRISIS)])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_COUNTERFACTUAL)])?) || rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_MARKED_DATE))?) {
        return Ok(V::None);
    }
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_ASKS))? || rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_DOUBT)])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::reads_as_plan(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_options = if rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_BARRIER)])?) { rt::g(n::G_PLAN_REPLIES_PLAIN) } else { rt::g(n::G_PLAN_REPLIES) };
    if rt::truthy(&self::_asked_last(&[v_memory.clone()])?) {
        v_options = { let o108 = V::tuple({ let mut l109: Vec<V> = Vec::new();
        for x110 in rt::iter(&v_options)? {
        let v_o = x110;
        if !!rt::truthy(&rt::method(&v_o, "endswith", &[rt::k(K + 4 /* ? */).clone()], &[])?) { continue; }
        l109.push(v_o.clone());
        }
l109 }); if rt::truthy(&o108) { o108 } else { v_options.clone() } };
    }
    return Ok(crate::compose::pick(&[v_options.clone(), v_memory.clone(), v_clean.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["clean", "words", "memory", "topics"], positional: 4, vararg: false, kwarg: false };

/// True when the line says the person has booked or is booking something of their own.
pub fn reads_as_arranged(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_booked = V::Undef;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 4 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DOUBLE_BOOKED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WENT_WRONG), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_booked = rt::method(&rt::g(n::G_ARRANGED), "search", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_booked) && rt::truthy(&rt::method(&rt::g(n::G_TURNED), "search", &[rt::slice(&v_clean, &rt::method(&v_booked, "start", &[], &[])?, &V::None, &V::None)?], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HAD_IT_BOOKED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_booked) && rt::truthy(&rt::method(&rt::g(n::G_QUESTION_FIRST), "match", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_THE_PERSON_WITH_IT), "match", &[rt::slice(&v_clean, &rt::method(&v_booked, "start", &[], &[])?, &V::None, &V::None)?], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&v_booked)));
}
static SIG_reads_as_arranged: rt::Sig = rt::Sig { name: "reads_as_arranged", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line already says when the thing it names is.
///
/// The plan reader's own future-date reader (`facts.FUTURE`) is the whole of it, so every way of
/// saying a date the store understands counts here too - "in june", "next friday", "on the 3rd",
/// "tomorrow", "in three weeks", and a date after the verb that carries it ("the term ends 12
/// july").
pub fn _says_when_it_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(((rt::truthy(&v_clean) && rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_FUTURE), "search", &[v_clean.clone()], &[])?)) || rt::meets(&rt::b(B::set, &[rt::split(&rt::method(&rt::method(&rt::lower(&rt::str(&{ let o112 = v_clean.clone(); if rt::truthy(&o112) { o112 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 92 /* , */).clone(), rt::k(K + 0 /*   */).clone()], &[])?, "replace", &[rt::k(K + 93 /* . */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?], &[])?, &rt::bit_or(&rt::g(crate::memory::facts::n::G_DAYS), &rt::g(crate::memory::facts::n::G_MONTHS))?)?)));
}
static SIG__says_when_it_is: rt::Sig = rt::Sig { name: "_says_when_it_is", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A reply to a thing the person has arranged, or None to leave it to the caller.
pub fn arranged_reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_options = V::Undef;
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_NOT_PLAIN))? || rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_CRISIS)])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_COUNTERFACTUAL)])?) || rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_MARKED_DATE))?) {
        return Ok(V::None);
    }
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_ASKS))? || rt::truthy(&self::_has_phrase(&[v_clean.clone(), rt::g(n::G_DOUBT)])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::reads_as_arranged(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_options = rt::g(n::G_BOOKED_REPLIES);
    if rt::truthy(&self::_says_when_it_is(&[v_clean.clone()])?) {
        v_options = V::tuple({ let mut l113: Vec<V> = Vec::new();
        for x114 in rt::iter(&v_options)? {
        let v_o = x114;
        l113.push(rt::method(&rt::g(n::G_ALREADY_DATED), "get", &[v_o.clone(), v_o.clone()], &[])?);
        }
l113 });
    }
    if rt::truthy(&self::_asked_last(&[v_memory.clone()])?) {
        v_options = { let o115 = V::tuple({ let mut l116: Vec<V> = Vec::new();
        for x117 in rt::iter(&v_options)? {
        let v_o = x117;
        if !!rt::truthy(&rt::method(&v_o, "endswith", &[rt::k(K + 4 /* ? */).clone()], &[])?) { continue; }
        l116.push(v_o.clone());
        }
l116 }); if rt::truthy(&o115) { o115 } else { v_options.clone() } };
    }
    return Ok(crate::compose::pick(&[v_options.clone(), v_memory.clone(), v_clean.clone()])?);
}
static SIG_arranged_reply_for: rt::Sig = rt::Sig { name: "arranged_reply_for", params: &["clean", "words", "memory"], positional: 3, vararg: false, kwarg: false };

/// The template with the activity in it, capitalised when it opens the sentence.
pub fn _named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_template = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&v_template, "replace", &[rt::k(K + 22 /* {thing} */).clone(), v_thing.clone()], &[])?;
    return Ok(rt::method(&v_said, "replace", &[rt::k(K + 21 /* {Thing} */).clone(), rt::add(&rt::method(&rt::index(&v_thing, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?], &[])?);
}
static SIG__named: rt::Sig = rt::Sig { name: "_named", params: &["template", "thing"], positional: 2, vararg: false, kwarg: false };

/// A reply to an activity the person is into, or None to leave it to the caller.
///
/// `interest` is `understood["taking_up"]`: the activity and whether it is new. Nothing else is
/// read here - the understanding engine has already said whose interest it is and fenced the
/// lines where "into" means a person, a fight or a debt - so this only decides the wording.
pub fn interest_reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_interest = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_started = V::Undef;
    let mut v_back = V::Undef;
    let mut v_asked_last = V::Undef;
    let mut v_options = V::Undef;
    if !rt::isa(&v_interest, &[B::dict]) {
        return Ok(V::None);
    }
    v_thing = rt::strip(&rt::str(&{ let o118 = rt::get(&v_interest, rt::k(K + 94 /* text */))?; if rt::truthy(&o118) { o118 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (!rt::truthy(&v_thing) || { let mut r119 = false;
    'g119: for x120 in rt::iter(&rt::split(&v_thing)?)? {
    let v_word = x120;
    if rt::contains(&rt::g(n::G_NOT_AN_INTEREST), &v_word)? { r119 = true; break 'g119; }
    }
r119 }) {
        return Ok(V::None);
    }
    v_started = V::Bool(rt::eq_str(&rt::get(&v_interest, rt::k(K + 95 /* shape */))?, "started"));
    v_back = V::Bool(rt::truthy(&rt::get(&v_interest, rt::k(K + 90 /* back */))?));
    v_asked_last = self::_asked_last(&[v_memory.clone()])?;
    if rt::truthy(&v_back) {
        v_options = if rt::truthy(&v_asked_last) { rt::g(n::G_INTEREST_BACK_PLAIN) } else { rt::g(n::G_INTEREST_BACK) };
    } else {
        v_options = if rt::truthy(&v_started) { rt::g(n::G_INTEREST_STARTED_PLAIN) } else { rt::g(n::G_INTEREST_DOING_PLAIN) };
        if !rt::truthy(&v_asked_last) {
            v_options = if rt::truthy(&v_started) { rt::g(n::G_INTEREST_STARTED) } else { rt::g(n::G_INTEREST_DOING) };
        }
    }
    return Ok(crate::compose::pick(&[V::tuple({ let mut l121: Vec<V> = Vec::new();
    for x122 in rt::iter(&v_options)? {
    let v_template = x122;
    l121.push(self::_named(&[v_template.clone(), v_thing.clone()])?);
    }
l121 }), v_memory.clone(), v_thing.clone()])?);
}
static SIG_interest_reply_for: rt::Sig = rt::Sig { name: "interest_reply_for", params: &["interest", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_trouble, rt::import_from(crate::compose::ID, "trouble")?);
    rt::gset(n::G_A_THING_TAKEN, rt::import_from(crate::compose::fallback_data::ID, "A_THING_TAKEN")?);
    rt::gset(n::G_facts, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_OTHER_PEOPLE, rt::import_from(crate::understanding::kinds::ID, "OTHER_PEOPLE")?);
    rt::gset(n::G_without_leaders, rt::import_from(crate::understanding::normalize::ID, "without_leaders")?);
    rt::gset(n::G_PLAN, rt::k(K + 96).clone());
    rt::gset(n::G_BOOKED, rt::pattern(rt::k(K + 97 /* \\bbook(?:ed|ing)\\b */), &V::Int(0))?);
    rt::gset(n::G_STEP_NOUNS, rt::b(B::frozenset, &[rt::k(K + 98).clone()], &[])?);
    rt::gset(n::G_BIGGER_PLAN, rt::b(B::frozenset, &[rt::k(K + 99).clone()], &[])?);
    rt::gset(n::G_ARRANGEMENT, rt::b(B::frozenset, &[rt::k(K + 100).clone()], &[])?);
    rt::gset(n::G_GOING_TO, rt::k(K + 101).clone());
    rt::gset(n::G_PLANNED_VERBS, rt::b(B::frozenset, &[rt::k(K + 102).clone()], &[])?);
    rt::gset(n::G_NOT_PLAIN, rt::b(B::frozenset, &[rt::k(K + 103).clone()], &[])?);
    rt::gset(n::G_COUNTERFACTUAL, rt::k(K + 104).clone());
    rt::gset(n::G_MARKED_DATE, rt::b(B::frozenset, &[rt::k(K + 105).clone()], &[])?);
    rt::gset(n::G_CRISIS, rt::k(K + 106).clone());
    rt::gset(n::G_ASKS, rt::b(B::frozenset, &[rt::k(K + 107).clone()], &[])?);
    rt::gset(n::G_DOUBT, rt::k(K + 108).clone());
    rt::gset(n::G_BARRIER, rt::k(K + 109).clone());
    rt::gset(n::G_PLAN_REPLIES_PLAIN, rt::k(K + 110).clone());
    rt::gset(n::G_PLAN_REPLIES, rt::k(K + 111).clone());
    rt::gset(n::G_DEPENDANT, rt::b(B::frozenset, &[rt::split(rt::k(K + 112))?], &[])?);
    rt::gset(n::G_DEPENDANT_WANT, rt::pattern(&rt::add(&rt::add(rt::k(K + 113 /* \\b(?:my|our|his|her|their)\\s+(?: */), &rt::method(rt::k(K + 114 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_DEPENDANT, "DEPENDANT")?], &[])?], &[])?)?, rt::k(K + 115))?, &V::Int(2))?);
    rt::gset(n::G_ASKED_OF_THE_PERSON, rt::pattern(rt::k(K + 116 /* \\b(?:wants?|needs?|would\\s+like)\\s+(?:me|us)\\b */), &V::Int(2))?);
    rt::gset(n::G_WANTS_TO_BE, rt::pattern(rt::k(K + 117 /* \\bwants?\\s+to\\s+be\\b */), &V::Int(2))?);
    rt::gset(n::G_A_WEAPON, rt::b(B::frozenset, &[rt::split(rt::k(K + 118))?], &[])?);
    rt::gset(n::G_WEAPON_WORDS, rt::b(B::frozenset, &[rt::k(K + 119).clone()], &[])?);
    rt::gset(n::G_NOT_A_WEAPON, rt::k(K + 120).clone());
    rt::gset(n::G_A_LOSS_IN_THE_LINE, rt::pattern(rt::k(K + 121), &V::Int(2))?);
    rt::gset(n::G_A_CONDOLENCE, rt::pattern(rt::k(K + 122), &V::Int(2))?);
    rt::gset(n::G_DEPENDANT_WANT_REPLIES, rt::k(K + 123).clone());
    rt::gset(n::G_SETBACK, rt::pattern(rt::k(K + 124), &V::Int(0))?);
    rt::gset(n::G_RISE, rt::pattern(rt::k(K + 125), &V::Int(0))?);
    rt::gset(n::G_PRICE, rt::b(B::frozenset, &[rt::split(rt::k(K + 126))?], &[])?);
    rt::gset(n::G_MISSED, rt::pattern(rt::k(K + 127 /* \\bmissed\\s+(?:the|my|a|our|his|her|their)?\\s*(\\w+) */), &V::Int(0))?);
    rt::gset(n::G_OWN_SLIP, rt::pattern(rt::k(K + 128), &V::Int(0))?);
    rt::gset(n::G_DEADLINE_LATER, rt::pattern(rt::k(K + 129), &V::Int(0))?);
    rt::gset(n::G_PRESENT_SETBACK, rt::pattern(rt::k(K + 130), &V::Int(0))?);
    rt::gset(n::G_BURGLED, rt::pattern(rt::k(K + 131), &V::Int(2))?);
    rt::gset(n::G_BURGLED_HOME, rt::pattern(rt::k(K + 132), &V::Int(2))?);
    rt::gset(n::G_NOT_A_BREAK_IN, rt::b(B::frozenset, &[rt::k(K + 133).clone()], &[])?);
    rt::gset(n::G_BURGLED_SOMEONE_ELSE, rt::pattern(rt::k(K + 134), &V::Int(2))?);
    rt::gset(n::G_BURGLED_NOT_THEIRS, rt::pattern(rt::k(K + 135), &V::Int(2))?);
    rt::gset(n::G_BARE_SETBACK, rt::pattern(rt::k(K + 136), &V::Int(0))?);
    rt::gset(n::G_NEVER_CAME_SUBJECT, rt::pattern(rt::k(K + 137), &V::Int(0))?);
    rt::gset(n::G_DONE_TO_ME, rt::pattern(rt::k(K + 138), &V::Int(0))?);
    rt::gset(n::G_SMASHED, rt::pattern(rt::k(K + 139 /* \\bsmashed\\b */), &V::Int(0))?);
    rt::gset(n::G_SMASHED_OF_A_THING, rt::pattern(rt::k(K + 140), &V::Int(0))?);
    rt::gset(n::G_A_GROUP_OF_PEOPLE, rt::pattern(rt::k(K + 141), &V::Int(0))?);
    rt::gset(n::G_A_PERSON_OF_THEIRS, rt::pattern(rt::k(K + 142), &V::Int(0))?);
    rt::gset(n::G_A_PERSON_LOST, rt::pattern(rt::k(K + 143 /* \\b(?:went\\s+missing|gone\\s+missing|disappeared|vanished)\\b */), &V::Int(0))?);
    rt::gset(n::G_CRACKED_A_JOKE, rt::pattern(rt::k(K + 144), &V::Int(0))?);
    rt::gset(n::G_A_THING_CARRIED_OFF, rt::pattern(rt::k(K + 145), &V::Int(0))?);
    rt::gset(n::G_A_NIGHT_OUT, rt::pattern(rt::k(K + 146), &V::Int(0))?);
    rt::gset(n::G__a_good_night_out, rt::def(&SIG__a_good_night_out, vec![], self::_a_good_night_out));
    rt::gset(n::G_done_to_me, rt::def(&SIG_done_to_me, vec![], self::done_to_me));
    rt::gset(n::G_REPORT_BODY, rt::b(B::frozenset, &[rt::k(K + 147).clone()], &[])?);
    rt::gset(n::G_STARTED_VERDICT, rt::pattern(rt::k(K + 148), &V::Int(0))?);
    rt::gset(n::G_STARTED_GONE_BADLY, rt::pattern(rt::k(K + 149), &V::Int(0))?);
    rt::gset(n::G_AGAIN, rt::pattern(rt::k(K + 150), &V::Int(0))?);
    rt::gset(n::G_STARTED, rt::pattern(rt::k(K + 151), &V::Int(0))?);
    rt::gset(n::G__AHEAD_DAY, rt::k(K + 152).clone());
    rt::gset(n::G_START_AHEAD, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 153 /* \\b(?:(?:on|next|this)\\s+ */), &rt::g_checked(n::G__AHEAD_DAY, "_AHEAD_DAY")?)?, rt::k(K + 154))?, &rt::g_checked(n::G__AHEAD_DAY, "_AHEAD_DAY")?)?, rt::k(K + 155 /* |(?:is|are)\\s+(?:on\\s+|this\\s+|next\\s+)? */))?, &rt::g_checked(n::G__AHEAD_DAY, "_AHEAD_DAY")?)?, rt::k(K + 156 /* |(?:is|are)\\s+(?:tomorrow|tonight))\\b */))?, &V::Int(2))?);
    rt::gset(n::G_START_PAST, rt::pattern(rt::k(K + 157 /* \\b(?:started|began|begun)\\b */), &V::Int(2))?);
    rt::gset(n::G_START_PRESENT, rt::pattern(rt::k(K + 158 /* \\b(?:start|starts|starting|begin|begins|beginning)\\b */), &V::Int(2))?);
    rt::gset(n::G_START_CLOCK, rt::pattern(rt::k(K + 159 /* \\bat\\s+\\d{1,2}(?::\\d{2})?\\b|\\b\\d{1,2}\\s*o'?clock\\b */), &V::Int(2))?);
    rt::gset(n::G_REPORT_FEELING, rt::b(B::frozenset, &[rt::k(K + 160).clone()], &[])?);
    rt::gset(n::G_TAKEN_FROM_THEM, rt::pattern(rt::k(K + 161), &V::Int(0))?);
    rt::gset(n::G_NOT_A_LOSS, rt::pattern(rt::k(K + 162), &V::Int(0))?);
    rt::gset(n::G_TOOK_IT_IN, rt::pattern(rt::k(K + 163), &V::Int(0))?);
    rt::gset(n::G__a_thing_taken, rt::def(&SIG__a_thing_taken, vec![], self::_a_thing_taken));
    rt::gset(n::G_LOSS_FOLLOW, rt::pattern(rt::k(K + 164), &V::Int(0))?);
    rt::gset(n::G_LOSS_FOLLOW_REPLIES, rt::k(K + 165).clone());
    rt::gset(n::G__the_loss_was_asked, rt::def(&SIG__the_loss_was_asked, vec![], self::_the_loss_was_asked));
    rt::gset(n::G__the_answers_take_it, rt::def(&SIG__the_answers_take_it, vec![], self::_the_answers_take_it));
    rt::gset(n::G_SETBACK_REPLIES, rt::k(K + 166).clone());
    rt::gset(n::G_AGAIN_REPLIES, rt::k(K + 167).clone());
    rt::gset(n::G_STARTED_REPLIES, rt::k(K + 168).clone());
    rt::gset(n::G_STARTED_AHEAD_REPLIES, rt::k(K + 169).clone());
    rt::gset(n::G_BURGLED_REPLIES, rt::k(K + 170).clone());
    rt::gset(n::G_BURGLED_FOR_SOMEONE_REPLIES, rt::k(K + 171).clone());
    rt::gset(n::G_SLIP_REPLIES, rt::k(K + 172).clone());
    rt::gset(n::G_STARTED_FINE_REPLIES, rt::k(K + 173).clone());
    rt::gset(n::G_STARTED_BADLY_REPLIES, rt::k(K + 174).clone());
    rt::gset(n::G__missed_a_person, rt::def(&SIG__missed_a_person, vec![], self::_missed_a_person));
    rt::gset(n::G_reads_as_report, rt::def(&SIG_reads_as_report, vec![], self::reads_as_report));
    rt::gset(n::G__still_to_come, rt::def(&SIG__still_to_come, vec![], self::_still_to_come));
    rt::gset(n::G_STARTED_WELL, rt::pattern(rt::k(K + 175), &V::Int(0))?);
    rt::gset(n::G_FIRST_STRETCH, rt::pattern(rt::k(K + 176 /* \\bfirst\\s+(?:day|week|shift|month)\\b */), &V::Int(0))?);
    rt::gset(n::G__started_badly, rt::def(&SIG__started_badly, vec![], self::_started_badly));
    rt::gset(n::G__reads_as_a_break_in, rt::def(&SIG__reads_as_a_break_in, vec![], self::_reads_as_a_break_in));
    rt::gset(n::G_break_in_reply_for, rt::def(&SIG_break_in_reply_for, vec![], self::break_in_reply_for));
    rt::gset(n::G_report_reply_for, rt::def(&SIG_report_reply_for, vec![], self::report_reply_for));
    rt::gset(n::G_REGRET, rt::pattern(rt::k(K + 177), &V::Int(64))?);
    rt::gset(n::G_NO_REGRET, rt::b(B::frozenset, &[rt::k(K + 178).clone()], &[])?);
    rt::gset(n::G_REGRET_LINES, rt::k(K + 179).clone());
    rt::gset(n::G_REGRET_LINES_PLAIN, rt::k(K + 180).clone());
    rt::gset(n::G_FIRST_PERSON, rt::pattern(rt::k(K + 181), &V::Int(0))?);
    rt::gset(n::G_PRACTICAL_ASK, rt::pattern(rt::k(K + 182), &V::Int(0))?);
    rt::gset(n::G_POLITE, rt::pattern(rt::k(K + 183), &V::Int(0))?);
    rt::gset(n::G_FUTURE_REGRET, rt::pattern(rt::k(K + 184), &V::Int(0))?);
    rt::gset(n::G_SHOULDNT_HAVE, rt::pattern(rt::k(K + 185), &V::Int(0))?);
    rt::gset(n::G_PUT_DOWN, rt::pattern(rt::k(K + 186), &V::Int(0))?);
    rt::gset(n::G__OWN_SHOULD, rt::pattern(rt::k(K + 187 /* ^\\s*(?:[a-z]+,?\\s+){0,2}(?:i|we)(?:'?ve|ve)?\\s+should */), &V::Int(0))?);
    rt::gset(n::G__HARM_AT_PERSON, rt::pattern(rt::k(K + 188), &V::Int(0))?);
    rt::gset(n::G_WISH_I, rt::pattern(rt::k(K + 189 /* ^\\s*wish\\s+(?:i|we)\\b */), &V::Int(0))?);
    rt::gset(n::G_reads_as_regret, rt::def(&SIG_reads_as_regret, vec![V::Undef, rt::k(K + 190).clone()], self::reads_as_regret));
    rt::gset(n::G_regret_reply_for, rt::def(&SIG_regret_reply_for, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::regret_reply_for));
    rt::gset(n::G_THEIR_PERSON, rt::k(K + 191).clone());
    rt::gset(n::G_THEIR_QUALIFIER, rt::k(K + 192).clone());
    rt::gset(n::G_THEIR_CHILD, rt::k(K + 193).clone());
    rt::gset(n::G_THEIR_NAME_AGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 194 /* ^my (?: */), &rt::g_checked(n::G_THEIR_QUALIFIER, "THEIR_QUALIFIER")?)?, rt::k(K + 195 /* )?(?P<person> */))?, &rt::g_checked(n::G_THEIR_CHILD, "THEIR_CHILD")?)?, rt::k(K + 196))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_NAME, rt::pattern(&rt::add(&rt::add(rt::k(K + 197 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_PERSON, "THEIR_PERSON")?)?, rt::k(K + 198))?, &V::Int(0))?);
    rt::gset(n::G_AGE_WORDS, rt::k(K + 199).clone());
    rt::gset(n::G_THEIR_AGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 200 /* ^(?:my|our|the) (?: */), &rt::g_checked(n::G_THEIR_QUALIFIER, "THEIR_QUALIFIER")?)?, rt::k(K + 195 /* )?(?P<person> */))?, &rt::g_checked(n::G_THEIR_CHILD, "THEIR_CHILD")?)?, rt::k(K + 201))?, &rt::method(rt::k(K + 114 /* | */), "join", &[rt::g_checked(n::G_AGE_WORDS, "AGE_WORDS")?], &[])?)?, rt::k(K + 202))?, &V::Int(0))?);
    rt::gset(n::G_BABY_WORDS, rt::b(B::frozenset, &[rt::k(K + 203).clone()], &[])?);
    rt::gset(n::G_YEAR_UNIT, rt::pattern(rt::k(K + 204 /* \\b(?:years?|yrs?)\\b|\\d\\s*(?:years?|yrs?|y/o|y\\.o|yo|yr)\\b */), &V::Int(0))?);
    rt::gset(n::G_THEIR_PLACE, rt::pattern(&rt::add(&rt::add(rt::k(K + 197 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_PERSON, "THEIR_PERSON")?)?, rt::k(K + 205))?, &V::Int(0))?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_THEIR_JOB, rt::pattern(&rt::add(&rt::add(rt::k(K + 197 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_PERSON, "THEIR_PERSON")?)?, rt::k(K + 206))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_JOB_LINES, rt::k(K + 207).clone());
    rt::gset(n::G_THEIR_ELDER, rt::k(K + 208).clone());
    rt::gset(n::G_THEIR_ELDER_AGE, rt::pattern(&rt::add(&rt::add(rt::k(K + 197 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_ELDER, "THEIR_ELDER")?)?, rt::k(K + 209))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_ELDER_LINES, rt::k(K + 210).clone());
    rt::gset(n::G_NOT_A_NAME_AFTER_CALLED, rt::b(B::frozenset, &[rt::split(rt::k(K + 211))?], &[])?);
    rt::gset(n::G_THEIR_CALLED, rt::pattern(&rt::add(&rt::add(rt::k(K + 197 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_PERSON, "THEIR_PERSON")?)?, rt::k(K + 212))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_NAME_SO, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 194 /* ^my (?: */), &rt::g_checked(n::G_THEIR_QUALIFIER, "THEIR_QUALIFIER")?)?, rt::k(K + 195 /* )?(?P<person> */))?, &rt::g_checked(n::G_THEIR_CHILD, "THEIR_CHILD")?)?, rt::k(K + 213))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_LIKING, rt::pattern(&rt::add(&rt::add(rt::k(K + 197 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_PERSON, "THEIR_PERSON")?)?, rt::k(K + 214))?, &V::Int(0))?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::k(K + 215).clone()], &[])?);
    rt::gset(n::G_THE_THING_IS_A_CLAUSE, rt::k(K + 216).clone());
    rt::gset(n::G_THEIR_DISLIKE, rt::pattern(&rt::add(&rt::add(rt::k(K + 197 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_PERSON, "THEIR_PERSON")?)?, rt::k(K + 217))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_HATE, rt::pattern(&rt::add(&rt::add(rt::k(K + 197 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_PERSON, "THEIR_PERSON")?)?, rt::k(K + 218))?, &V::Int(0))?);
    rt::gset(n::G_NOT_A_TASTE_AS_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 219))?], &[])?);
    rt::gset(n::G_TASTE_TOO_LONG, V::Int(4));
    rt::gset(n::G_THEIR_DISLIKE_LINES, rt::k(K + 220).clone());
    rt::gset(n::G_THEIR_HATE_LINES, rt::k(K + 221).clone());
    rt::gset(n::G__a_taste_they_refuse, rt::def(&SIG__a_taste_they_refuse, vec![], self::_a_taste_they_refuse));
    rt::gset(n::G_SHE_PEOPLE, rt::b(B::frozenset, &[rt::k(K + 222).clone()], &[])?);
    rt::gset(n::G_HE_PEOPLE, rt::b(B::frozenset, &[rt::k(K + 223).clone()], &[])?);
    rt::gset(n::G_THEY_PERSON, rt::k(K + 224).clone());
    rt::gset(n::G_SHE_PERSON, rt::k(K + 225).clone());
    rt::gset(n::G_HE_PERSON, rt::k(K + 226).clone());
    rt::gset(n::G_person_pronouns, rt::def(&SIG_person_pronouns, vec![], self::person_pronouns));
    rt::gset(n::G_fill_person, rt::def(&SIG_fill_person, vec![], self::fill_person));
    rt::gset(n::G_THEIR_MOOD_WITH_YOU, rt::pattern(rt::k(K + 227), &V::Int(2))?);
    rt::gset(n::G_THEIR_MOOD_WITH_YOU_LINES, rt::k(K + 228).clone());
    rt::gset(n::G_GOING_ON, rt::pattern(rt::k(K + 229), &V::Int(2))?);
    rt::gset(n::G_GOING_ON_LINES, rt::k(K + 230).clone());
    rt::gset(n::G_their_mood_going_on_reply_for, rt::def(&SIG_their_mood_going_on_reply_for, vec![], self::their_mood_going_on_reply_for));
    rt::gset(n::G__pronoun_person, rt::def(&SIG__pronoun_person, vec![], self::_pronoun_person));
    rt::gset(n::G_their_mood_with_you_reply_for, rt::def(&SIG_their_mood_with_you_reply_for, vec![], self::their_mood_with_you_reply_for));
    rt::gset(n::G_THEIR_NAME_LINES, rt::k(K + 231).clone());
    rt::gset(n::G_THEIR_NAME_GROWN_LINES, rt::k(K + 232).clone());
    rt::gset(n::G_A_CHILD_NAMED, rt::b(B::frozenset, &[rt::method(&rt::method(&rt::g_checked(n::G_THEIR_CHILD, "THEIR_CHILD")?, "strip", &[rt::k(K + 233 /* (?:) */).clone()], &[])?, "split", &[rt::k(K + 114 /* | */).clone()], &[])?], &[])?);
    rt::gset(n::G_THEIR_NAME_AGE_LINES, rt::k(K + 234).clone());
    rt::gset(n::G_THEIR_NAMES_LINES, rt::k(K + 235).clone());
    rt::gset(n::G_THEIR_BABY_LINES, rt::k(K + 236).clone());
    rt::gset(n::G_THEIR_SMALL_LINES, rt::k(K + 237).clone());
    rt::gset(n::G_THEIR_CHILD_LINES, rt::k(K + 238).clone());
    rt::gset(n::G_THEIR_TEEN_LINES, rt::k(K + 239).clone());
    rt::gset(n::G_THEIR_GROWN_LINES, rt::k(K + 240).clone());
    rt::gset(n::G_THEIR_PLACE_LINES, rt::k(K + 241).clone());
    rt::gset(n::G_THEIR_LIKING_LINES, rt::k(K + 242).clone());
    rt::gset(n::G_PLACE_CODES, rt::k(K + 243).clone());
    rt::gset(n::G_name_a_place, rt::def(&SIG_name_a_place, vec![], self::name_a_place));
    rt::gset(n::G_fill_age, rt::def(&SIG_fill_age, vec![V::Undef, V::Undef, V::Bool(false)], self::fill_age));
    rt::gset(n::G__age_pool, rt::def(&SIG__age_pool, vec![V::Undef, V::Bool(false)], self::_age_pool));
    rt::gset(n::G__the_job_in, rt::def(&SIG__the_job_in, vec![], self::_the_job_in));
    rt::gset(n::G__pick_filled, rt::def(&SIG__pick_filled, vec![], self::_pick_filled));
    rt::gset(n::G_A_HELD_NAME_AND_AN_AGE, rt::pattern(&rt::add(&rt::add(rt::k(K + 244), &rt::method(rt::k(K + 114 /* | */), "join", &[rt::g_checked(n::G_AGE_WORDS, "AGE_WORDS")?], &[])?)?, rt::k(K + 202))?, &V::Int(0))?);
    rt::gset(n::G_A_MILESTONE_TAIL, rt::pattern(rt::k(K + 245), &V::Int(0))?);
    rt::gset(n::G_AGE_PUT_RIGHT, rt::k(K + 246).clone());
    rt::gset(n::G_AGE_FIRST_TOLD, rt::k(K + 247).clone());
    rt::gset(n::G_AGE_ALREADY_HAD, rt::k(K + 248).clone());
    rt::gset(n::G__the_people_in, rt::def(&SIG__the_people_in, vec![], self::_the_people_in));
    rt::gset(n::G__the_age_i_had, rt::def(&SIG__the_age_i_had, vec![], self::_the_age_i_had));
    rt::gset(n::G__an_age_put_right, rt::def(&SIG__an_age_put_right, vec![], self::_an_age_put_right));
    rt::gset(n::G_their_people_reply_for, rt::def(&SIG_their_people_reply_for, vec![], self::their_people_reply_for));
    rt::gset(n::G_OWN_HAVE, rt::pattern(rt::k(K + 249), &V::Int(0))?);
    rt::gset(n::G_OWN_SPACES, rt::b(B::frozenset, &[rt::split(rt::k(K + 250))?], &[])?);
    rt::gset(n::G_OWN_KIT, rt::b(B::frozenset, &[rt::split(rt::k(K + 251))?], &[])?);
    rt::gset(n::G_OWN_KIT_NAMES, rt::b(B::frozenset, &[rt::k(K + 252).clone()], &[])?);
    rt::gset(n::G_OWN_FACTS, rt::k(K + 253).clone());
    rt::gset(n::G_OWN_SPACES_PLAIN, rt::k(K + 254).clone());
    rt::gset(n::G_OWN_KIT_PLAIN, rt::k(K + 255).clone());
    rt::gset(n::G_OWN_ELECTRIC, rt::pattern(rt::k(K + 256 /* \\b(?:electric|electrical|ev|hybrid)\\b */), &V::Int(0))?);
    rt::gset(n::G_OWN_ELECTRIC_CAR, rt::k(K + 257).clone());
    rt::gset(n::G_OWN_ASKS, rt::k(K + 258).clone());
    rt::gset(n::G_OWN_KIT_ASKS, rt::k(K + 259).clone());
    rt::gset(n::G_OWN_NOT_THE_THING, rt::pattern(rt::k(K + 260), &V::Int(0))?);
    rt::gset(n::G_OWN_TWO_THINGS, rt::pattern(rt::k(K + 261), &V::Int(0))?);
    rt::gset(n::G_OWN_FAULT, rt::pattern(rt::k(K + 262), &V::Int(0))?);
    rt::gset(n::G_OWN_TIME, rt::pattern(rt::k(K + 263), &V::Int(0))?);
    rt::gset(n::G_OWN_ARTICLE, rt::k(K + 264).clone());
    rt::gset(n::G_OWN_TAIL, rt::pattern(rt::k(K + 265), &V::Int(0))?);
    rt::gset(n::G__the_thing_they_have, rt::def(&SIG__the_thing_they_have, vec![], self::_the_thing_they_have));
    rt::gset(n::G__the_class_word, rt::def(&SIG__the_class_word, vec![], self::_the_class_word));
    rt::gset(n::G__article, rt::def(&SIG__article, vec![], self::_article));
    rt::gset(n::G__the_fact_about, rt::def(&SIG__the_fact_about, vec![], self::_the_fact_about));
    rt::gset(n::G__capped, rt::def(&SIG__capped, vec![], self::_capped));
    rt::gset(n::G_a_thing_of_theirs_reply_for, rt::def(&SIG_a_thing_of_theirs_reply_for, vec![], self::a_thing_of_theirs_reply_for));
    rt::gset(n::G__RELATION_PERSON, rt::k(K + 266).clone());
    rt::gset(n::G_MARRIAGE_IN_TROUBLE, rt::pattern(rt::k(K + 267), &V::Int(0))?);
    rt::gset(n::G_BAD_WITH_THEM, rt::pattern(&rt::rem(rt::k(K + 268), &rt::g_checked(n::G__RELATION_PERSON, "_RELATION_PERSON")?)?, &V::Int(0))?);
    rt::gset(n::G_QUIET_BETWEEN_THEM, rt::pattern(&rt::rem(rt::k(K + 269), &V::tuple(vec![rt::g_checked(n::G__RELATION_PERSON, "_RELATION_PERSON")?, rt::g_checked(n::G__RELATION_PERSON, "_RELATION_PERSON")?, rt::g_checked(n::G__RELATION_PERSON, "_RELATION_PERSON")?]))?, &V::Int(0))?);
    rt::gset(n::G_ROWS_BETWEEN_THEM, rt::pattern(&rt::rem(rt::k(K + 270), &V::tuple(vec![rt::g_checked(n::G__RELATION_PERSON, "_RELATION_PERSON")?, rt::g_checked(n::G__RELATION_PERSON, "_RELATION_PERSON")?]))?, &V::Int(0))?);
    rt::gset(n::G_RELATION_GONE_WRONG, rt::pattern(&rt::rem(rt::k(K + 271), &V::tuple(vec![rt::g_checked(n::G__RELATION_PERSON, "_RELATION_PERSON")?, rt::g_checked(n::G__RELATION_PERSON, "_RELATION_PERSON")?]))?, &V::Int(0))?);
    rt::gset(n::G_NOT_A_RELATION_TROUBLE, rt::pattern(rt::k(K + 272), &V::Int(0))?);
    rt::gset(n::G_THE_QUIET_LINES, rt::k(K + 273).clone());
    rt::gset(n::G_THE_ROWS_LINES, rt::k(K + 274).clone());
    rt::gset(n::G_THE_RELATION_LINES, rt::k(K + 275).clone());
    rt::gset(n::G_the_two_of_them, rt::def(&SIG_the_two_of_them, vec![V::Undef, V::None], self::the_two_of_them));
    rt::gset(n::G__has_phrase, rt::def(&SIG__has_phrase, vec![], self::_has_phrase));
    rt::gset(n::G__planned_word, rt::def(&SIG__planned_word, vec![], self::_planned_word));
    rt::gset(n::G_THOUGHT_OBJECT, rt::bit_or(&rt::b(B::frozenset, &[rt::k(K + 276).clone()], &[])?, &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?);
    rt::gset(n::G__going_to_plan, rt::def(&SIG__going_to_plan, vec![], self::_going_to_plan));
    rt::gset(n::G_reads_as_plan, rt::def(&SIG_reads_as_plan, vec![], self::reads_as_plan));
    rt::gset(n::G__asked_last, rt::def(&SIG__asked_last, vec![], self::_asked_last));
    rt::gset(n::G_a_want_said_back, rt::def(&SIG_a_want_said_back, vec![], self::a_want_said_back));
    rt::gset(n::G_dependant_want_reply_for, rt::def(&SIG_dependant_want_reply_for, vec![], self::dependant_want_reply_for));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 190).clone()], self::reply_for));
    rt::gset(n::G_ARRANGED, rt::pattern(rt::k(K + 277), &V::Int(0))?);
    rt::gset(n::G_DOUBLE_BOOKED, rt::pattern(rt::k(K + 278 /* \\b(?:double|over|re)[- ]?book\\w* */), &V::Int(0))?);
    rt::gset(n::G_WENT_WRONG, rt::pattern(rt::k(K + 279), &V::Int(0))?);
    rt::gset(n::G_TURNED, rt::pattern(rt::k(K + 280), &V::Int(0))?);
    rt::gset(n::G_BOOKED_REPLIES, rt::k(K + 281).clone());
    rt::gset(n::G_ALREADY_DATED, rt::k(K + 282).clone());
    rt::gset(n::G_QUESTION_FIRST, rt::pattern(rt::k(K + 283), &V::Int(2))?);
    rt::gset(n::G_THE_PERSON_WITH_IT, rt::pattern(rt::k(K + 284 /* ^(?:i|we|i'?m|im|i'?ve|ive|we'?re|were|we'?ve|weve)\\b */), &V::Int(2))?);
    rt::gset(n::G_HAD_IT_BOOKED, rt::pattern(rt::k(K + 285 /* \\bhad\\b(?:\\s+\\w+){0,5}\\s+booked\\b */), &V::Int(2))?);
    rt::gset(n::G_reads_as_arranged, rt::def(&SIG_reads_as_arranged, vec![], self::reads_as_arranged));
    rt::gset(n::G__says_when_it_is, rt::def(&SIG__says_when_it_is, vec![], self::_says_when_it_is));
    rt::gset(n::G_arranged_reply_for, rt::def(&SIG_arranged_reply_for, vec![], self::arranged_reply_for));
    rt::gset(n::G_INTEREST_DOING, rt::k(K + 286).clone());
    rt::gset(n::G_INTEREST_STARTED, rt::k(K + 287).clone());
    rt::gset(n::G_INTEREST_DOING_PLAIN, rt::k(K + 288).clone());
    rt::gset(n::G_INTEREST_STARTED_PLAIN, rt::k(K + 289).clone());
    rt::gset(n::G_INTEREST_BACK, rt::k(K + 290).clone());
    rt::gset(n::G_INTEREST_BACK_PLAIN, rt::k(K + 291).clone());
    rt::gset(n::G_NOT_AN_INTEREST, rt::b(B::frozenset, &[rt::split(rt::k(K + 292))?], &[])?);
    rt::gset(n::G__named, rt::def(&SIG__named, vec![], self::_named));
    rt::gset(n::G_interest_reply_for, rt::def(&SIG_interest_reply_for, vec![], self::interest_reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
