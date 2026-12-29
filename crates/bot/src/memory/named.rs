//! Generated from `bot/memory/named.py` by tools/py2rs.py.
//!
//! A follow-up that names one thing takes the ask before it with it.
//!
//! "my mum is coming to stay" / "what should i cook" / "and a pudding" is a person carrying on the
//! same request about a new thing: what they want is pudding ideas. The knowledge base has the
//! answer ("ideas for pudding" gives the crumble), but the line on its own names a pudding and asks
//! nothing, so nothing in it is answerable and the turn fell to the small talk: "Thanks for telling
//! me - I'm here if you want to dig into any of that", which is the one reply a follow-up must not
//! get.
//!
//! This reads the line as the ask it carries: the thing it names, put back into the request the
//! previous line made. The rule is narrow on purpose:
//!
//! * the line must be a thing and nothing else - an optional "and"/"or"/"also"/"plus" or
//!   "what about"/"how about" in front, then a short noun phrase, with no verb, no question of its
//!   own and no word pointing back at the last subject ("and what about it", "and how long");
//! * the line just before it must have asked for suggestions ("what should i cook", "what can i
//!   make", "any ideas"), because that is the ask a thing can be carried into;
//! * the phrase it hands back is "ideas for <thing>", and the caller uses it only when the line
//!   itself has no answer of its own - so a line that answers today still answers tomorrow.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 337;
const K: u32 = 59148;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26738;
    pub const G_earlier: u32 = 26739;
    pub const G_the_carried_topic: u32 = 26740;
    pub const G_is_ack: u32 = 26741;
    pub const G_the_subject: u32 = 26742;
    pub const G_trouble: u32 = 26743;
    pub const G_reads_as_bad_news: u32 = 26744;
    pub const G_kinds: u32 = 26745;
    pub const G_CONTINUES: u32 = 26746;
    pub const G__answers_the_bot: u32 = 26747;
    pub const G_LEAD: u32 = 26748;
    pub const G_QUANT: u32 = 26749;
    pub const G_ASKING: u32 = 26750;
    pub const G_POINTS_BACK: u32 = 26751;
    pub const G_ASKS_FOR_AN_ANSWER: u32 = 26752;
    pub const G_VERBS: u32 = 26753;
    pub const G_TAKES_BACK: u32 = 26754;
    pub const G_ASKED_FOR_IDEAS: u32 = 26755;
    pub const G_MOST_WORDS: u32 = 26756;
    pub const G_SAID_NOT_A_FOOD: u32 = 26757;
    pub const G_A_THANK_YOU: u32 = 26758;
    pub const G_PREP: u32 = 26759;
    pub const G__previous_ask: u32 = 26760;
    pub const G_TAKE_BACK_LEAD: u32 = 26761;
    pub const G_TAKE_BACK_WHOLE: u32 = 26762;
    pub const G_takes_back: u32 = 26763;
    pub const G_THE_ASKING: u32 = 26764;
    pub const G_THE_ASKING_TAIL: u32 = 26765;
    pub const G_WHO_X_IS: u32 = 26766;
    pub const G_MOST_WORDS_ASKED_ABOUT: u32 = 26767;
    pub const G_POINTED_AT: u32 = 26768;
    pub const G_THE_ASKING_VERB: u32 = 26769;
    pub const G_the_one_asked_about: u32 = 26770;
    pub const G_thing: u32 = 26771;
    pub const G__looks_like_a_thing: u32 = 26772;
    pub const G_NAME_WORD: u32 = 26773;
    pub const G_IN_FRONT_OF_THE_NAME: u32 = 26774;
    pub const G_AFTER_THE_NAME: u32 = 26775;
    pub const G_carries_a_name: u32 = 26776;
    pub const G_the_name_in: u32 = 26777;
    pub const G_A_NAME_ASK: u32 = 26778;
    pub const G_JUST_A_NAME: u32 = 26779;
    pub const G_NOT_A_NAME: u32 = 26780;
    pub const G_asked_for_a_name: u32 = 26781;
    pub const G_the_name_given: u32 = 26782;
    pub const G_SPAN_WORDS: u32 = 26783;
    pub const G_NOT_GOT: u32 = 26784;
    pub const G_NOT_A_SHELF: u32 = 26785;
    pub const G__not_got: u32 = 26786;
    pub const G__said_the_food: u32 = 26787;
    pub const G__last_reply: u32 = 26788;
    pub const G_PART_WORDS: u32 = 26789;
    pub const G_PART_LEAD: u32 = 26790;
    pub const G_the_thing_named: u32 = 26791;
    pub const G_about_the_thing: u32 = 26792;
    pub const G_A_MEASURE_AGAIN: u32 = 26793;
    pub const G_A_FITTING: u32 = 26794;
    pub const G_WANTS_A_NEW_ONE: u32 = 26795;
    pub const G_ASKED_THE_MEASURE: u32 = 26796;
    pub const G__THE_LIFE: u32 = 26797;
    pub const G_NAMED_A_THING: u32 = 26798;
    pub const G_NOT_THE_THING_ITSELF: u32 = 26799;
    pub const G__the_thing_they_named: u32 = 26800;
    pub const G_a_measure_asked_again: u32 = 26801;
    pub const G_A_GOAL: u32 = 26802;
    pub const G_GOAL_VERB: u32 = 26803;
    pub const G_OUTCOME_ASK: u32 = 26804;
    pub const G_AIM_VERB: u32 = 26805;
    pub const G_A_DEADLINE_CLAUSE: u32 = 26806;
    pub const G_LENGTH_WORDS: u32 = 26807;
    pub const G_DISTRESS: u32 = 26808;
    pub const G__a_length_ask: u32 = 26809;
    pub const G_ACTIVITY_WORDS: u32 = 26810;
    pub const G__a_length_ask_of_the_aim: u32 = 26811;
    pub const G_LENGTH_KEY_WORDS: u32 = 26812;
    pub const G_A_LENGTH_STATED: u32 = 26813;
    pub const G_A_PACE: u32 = 26814;
    pub const G__answers_a_pace: u32 = 26815;
    pub const G__the_entry: u32 = 26816;
    pub const G__answers_a_length: u32 = 26817;
    pub const G__the_length_entry_about: u32 = 26818;
    pub const G__answers_a_length_about: u32 = 26819;
    pub const G__an_aim_before_the_side_question: u32 = 26820;
    pub const G__the_aim_and_its_length_question: u32 = 26821;
    pub const G_a_goal_measured: u32 = 26822;
    pub const G_a_length_about_an_aim_on_a_deadline: u32 = 26823;
    pub const G_NO_THANKS: u32 = 26824;
    pub const G__no_thanks: u32 = 26825;
    pub const G_follow_up: u32 = 26826;
    pub const G_BARE_ANOTHER: u32 = 26827;
    pub const G_VIEW_FRAME: u32 = 26828;
    pub const G_VIEW_MANNER: u32 = 26829;
    pub const G_VIEW_POSSESSIVE: u32 = 26830;
    pub const G_names_nothing_to_be_about: u32 = 26831;
    pub const G_FEELING_FILLER: u32 = 26832;
    pub const G_FEELING_SAID_AS_A_PHRASE: u32 = 26833;
    pub const G__only_how_they_feel: u32 = 26834;
    pub const G_about_it: u32 = 26835;
    pub const G_MEASURE_ASK: u32 = 26836;
    pub const G_PROGRESS_ASK: u32 = 26837;
    pub const G_A_GERUND: u32 = 26838;
    pub const G_A_DOING_NAMED: u32 = 26839;
    pub const G_A_FIGURE_ON_THE_END: u32 = 26840;
    pub const G_a_figure_on_the_doing: u32 = 26841;
    pub const G_is_a_progress_ask: u32 = 26842;
    pub const G__the_doing: u32 = 26843;
    pub const G_A_PLAN_TO_THE_DOING: u32 = 26844;
    pub const G_A_HOW_GOOD: u32 = 26845;
    pub const G_the_doing_the_plan_named: u32 = 26846;
    pub const G__the_plan_said: u32 = 26847;
    pub const G__the_ing: u32 = 26848;
    pub const G_PROGRESS_WORDS: u32 = 26849;
    pub const G_MEASURE_VERBS: u32 = 26850;
    pub const G_MEASURE_WORDS: u32 = 26851;
    pub const G_A_FAULT: u32 = 26852;
    pub const G_NOT_THE_THING: u32 = 26853;
    pub const G_A_GETTING: u32 = 26854;
    pub const G_ASPECT_ASKS: u32 = 26855;
    pub const G_FED_THINGS: u32 = 26856;
    pub const G_ASPECT_FILLERS: u32 = 26857;
    pub const G_ASPECT_NOUNS: u32 = 26858;
    pub const G_IN_PROGRESS: u32 = 26859;
    pub const G__the_doing_in_hand: u32 = 26860;
    pub const G_THE_LENGTH_FOR_IT: u32 = 26861;
    pub const G_LENGTH_NOT: u32 = 26862;
    pub const G_LENGTH_FILLERS: u32 = 26863;
    pub const G_JOURNEY: u32 = 26864;
    pub const G_the_duration_for_the_doing: u32 = 26865;
    pub const G__the_place_belongs_to_the_doing: u32 = 26866;
    pub const G__the_aspect_asked: u32 = 26867;
    pub const G_BEST_TIME_TO_DO: u32 = 26868;
    pub const G_POINTS_AT_A_THING: u32 = 26869;
    pub const G_A_VAGUE_JOB: u32 = 26870;
    pub const G_A_BARE_JOB: u32 = 26871;
    pub const G_NOT_THE_JOB: u32 = 26872;
    pub const G__the_job_before: u32 = 26873;
    pub const G_the_best_time_to_do_it: u32 = 26874;
    pub const G__only_the_measure: u32 = 26875;
    pub const G_about_the_subject: u32 = 26876;
    pub const G__AND_AT_THE_START: u32 = 26877;
    pub const G__without_and_at_the_start: u32 = 26878;
    pub const G_PLACE_WORDS: u32 = 26879;
    pub const G_PLACE_PAIRS: u32 = 26880;
    pub const G_LIGHT_DOING: u32 = 26881;
    pub const G_PLACE_PREPOSITIONS: u32 = 26882;
    pub const G_PLACE_ARTICLES: u32 = 26883;
    pub const G_BASE_DOING: u32 = 26884;
    pub const G__the_forms: u32 = 26885;
    pub const G_DOING_BASE: u32 = 26886;
    pub const G_DOING: u32 = 26887;
    pub const G__the_doing_word: u32 = 26888;
    pub const G__a_doing_word: u32 = 26889;
    pub const G__what_the_chat_is_on: u32 = 26890;
    pub const G__the_thing_in_hand: u32 = 26891;
    pub const G__the_place_phrase: u32 = 26892;
    pub const G__about_the_thing_in_the_place: u32 = 26893;
    pub const G__the_rewrite_earns_its_place: u32 = 26894;
    pub const G_STATE_WORDS: u32 = 26895;
    pub const G_A_FIGURE: u32 = 26896;
    pub const G_A_PLACE: u32 = 26897;
    pub const G__thing_in_hand: u32 = 26898;
    pub const G__only_a_particle: u32 = 26899;
    pub const G__the_answers_own_subject: u32 = 26900;
    pub const G_reported_states: u32 = 26901;
    pub const G_CARE_VERBS: u32 = 26902;
    pub const G_A_HOW_OFTEN: u32 = 26903;
    pub const G_CARE_NOT_THE_THING: u32 = 26904;
    pub const G_WHERE_IT_STANDS: u32 = 26905;
    pub const G__the_persons_own_words: u32 = 26906;
    pub const G__NOT_THE_PRACTICE: u32 = 26907;
    pub const G_PERSON_OPEN: u32 = 26908;
    pub const G_FACT_OPEN: u32 = 26909;
    pub const G_FACT_FILLER: u32 = 26910;
    pub const G_TIMES_ONLY: u32 = 26911;
    pub const G_JOINING: u32 = 26912;
    pub const G_FACT_MOST_WORDS: u32 = 26913;
    pub const G_A_CHOICE: u32 = 26914;
    pub const G_COUNT_WORDS: u32 = 26915;
    pub const G_PEOPLE_WORDS: u32 = 26916;
    pub const G_NOT_THE_SUBJECT: u32 = 26917;
    pub const G__NOT_A_PRONOUN: u32 = 26918;
    pub const G_stated_about_the_person: u32 = 26919;
    pub const G__a_place_of_its_own: u32 = 26920;
    pub const G_subject_words: u32 = 26921;
    pub const G_care_reports: u32 = 26922;
    pub const G__A_CONNECTIVE: u32 = 26923;
    pub const G_a_faulty_thing: u32 = 26924;
    pub const G__A_TIME_IN_A_REPLY: u32 = 26925;
    pub const G__the_answer_gave_a_time: u32 = 26926;
    pub const G_the_thing: u32 = 26927;
    pub const G_subject_word: u32 = 26928;
    pub const G__the_noun_in: u32 = 26929;
    pub const G__the_record_before: u32 = 26930;
    pub const G_A_PURPOSE: u32 = 26931;
    pub const G_NOT_A_THING_END: u32 = 26932;
    pub const G_a_newer_thing: u32 = 26933;
    pub const G_A_TRIP_PART: u32 = 26934;
    pub const G__ASK_FILLER: u32 = 26935;
    pub const G__GOING_AWAY: u32 = 26936;
    pub const G__the_trip_place: u32 = 26937;
    pub const G__LIVING_THERE: u32 = 26938;
    pub const G__A_TIME_WORD: u32 = 26939;
    pub const G__the_opening_place: u32 = 26940;
    pub const G__the_opening_place_at: u32 = 26941;
    pub const G__the_place_the_bot_just_named: u32 = 26942;
    pub const G_a_part_of_the_trip: u32 = 26943;
    pub const G_asks_a_part_of_the_trip: u32 = 26944;
    pub const G_LIMIT: u32 = 26945;
    pub const G_the_food_it_is_about: u32 = 26946;
}


/// True when the line is a short reply to the bot's last turn, not a continuation of it.
pub fn _answers_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool((rt::truthy(&crate::memory::topics::is_ack(&[v_text.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_CONTINUES), "match", &[rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } })], &[])?))));
}
static SIG__answers_the_bot: rt::Sig = rt::Sig { name: "_answers_the_bot", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line the person put before this one, when it asked for suggestions.
pub fn _previous_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&{ let o5 = rt::get(&{ let o7 = v_memory.clone(); if rt::truthy(&o7) { o7 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o5) { o5 } else { V::list(vec![]) } })? {
    let v_t = x4;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l3.push(v_t.clone());
    }
l3 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = rt::str(&{ let o8 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 2 /* user */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G_ASKED_FOR_IDEAS), "search", &[v_said.clone()], &[])?) { v_said.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__previous_ask: rt::Sig = rt::Sig { name: "_previous_ask", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line is the person taking something back off the record.
///
/// "forget the chicken", "drop the whole trip", "take that back", "never mind": the line gives no
/// fact and asks nothing, so its reply is an acknowledgement rather than an answer. A reader that
/// hands the last thing said back - "say that again", "repeat that" - has nothing to repeat in it,
/// and handing it back twice ("Sure - Got it - forget the chicken.") is worse than the answer
/// before it.
pub fn takes_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_first = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::strip(&rt::str(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } }))?)?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::method(&rt::method(&rt::g(n::G_TAKE_BACK_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[])?, "strip", &[rt::k(K + 4 /*  .,;:!? */).clone()], &[])?;
    if !rt::truthy(&v_rest) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&v_rest, "startswith", &[rt::g(n::G_TAKE_BACK_WHOLE)], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(6))? {
        return Ok(V::Bool(false));
    }
    v_first = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 5 /* [\\s,]+ */).clone(), v_rest.clone(), V::Int(1)], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 6 /* .,;:!? */).clone()], &[])?;
    return Ok(V::Bool(rt::contains(&rt::g(n::G_TAKES_BACK), &v_first)?));
}
static SIG_takes_back: rt::Sig = rt::Sig { name: "takes_back", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The one thing a framed line asks about: "tell me about emma" -> "emma".
///
/// The asking is taken off the front, one frame at a time, and what is left has to be a thing
/// and nothing else: "who is meg on eastenders" leaves "meg on eastenders", which is a programme
/// and not a name the chat holds, so it is not handed back. This only says what the line is
/// about; whether the chat holds it is for the caller to check.
pub fn the_one_asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_last_verb = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_new = V::Undef;
    let mut v_trimmed = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&rt::str(&{ let o10 = v_text.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }), "replace", &[rt::k(K + 7 /* ’ */).clone(), rt::k(K + 8 /* ' */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 9 /*  ?!.,;: */).clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_last_verb = rt::method(&rt::g(n::G_WHO_X_IS), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_last_verb) {
        v_said = rt::method(&rt::method(&v_last_verb, "group", &[rt::k(K + 10 /* thing */).clone()], &[])?, "strip", &[rt::k(K + 9 /*  ?!.,;: */).clone()], &[])?;
    }
    v_changed = V::Bool(true);
    'l11: loop {
        if !rt::truthy(&v_changed) { break 'l11; }
        v_changed = V::Bool(false);
        'l13: for x12 in rt::iter(&rt::g(n::G_THE_ASKING))? {
            v_frame = x12;
            v_new = rt::method(&rt::method(&v_frame, "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[("count", V::Int(1))])?, "strip", &[rt::k(K + 9 /*  ?!.,;: */).clone()], &[])?;
            if (rt::truthy(&v_new) && !rt::eq(&v_new, &v_said)) {
                v_said = v_new.clone();
                v_changed = V::Bool(true);
            }
        }
        v_trimmed = rt::method(&rt::method(&rt::g(n::G_THE_ASKING_TAIL), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[])?, "strip", &[rt::k(K + 9 /*  ?!.,;: */).clone()], &[])?;
        if (rt::truthy(&v_trimmed) && !rt::eq(&v_trimmed, &v_said)) {
            v_said = v_trimmed.clone();
            v_changed = V::Bool(true);
        }
    }
    if rt::contains(&rt::g(n::G_POINTED_AT), &rt::lower(&v_said)?)? {
        return Ok(v_said.clone());
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_MOST_WORDS_ASKED_ABOUT))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_THE_ASKING_VERB), "match", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if { let mut r14 = false;
    'g14: for x15 in rt::iter(&rt::split(&v_said)?)? {
    let v_word = x15;
    if rt::contains(&rt::g(n::G_VERBS), &rt::lower(&v_word)?)? { r14 = true; break 'g14; }
    }
r14 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&self::_looks_like_a_thing(&[v_said.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_said.clone());
}
static SIG_the_one_asked_about: rt::Sig = rt::Sig { name: "the_one_asked_about", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing the line names on its own ("pudding", "a starter"), or "".
///
/// The line has to be that and nothing else: an ask of its own, a verb, a word pointing back at
/// the last subject, or a word that asks for advice all mean the line is not a bare name.
pub fn thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o16 = v_text.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::add(&rt::g(n::G_MOST_WORDS), &V::Int(4))?)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKING), "match", &[v_said.clone()], &[])?) {
        if !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 11 /* ^\\s*(?:what|how)\\s+about\\b */).clone(), v_said.clone(), V::Int(2)], &[])?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    v_rest = rt::method(&rt::g(n::G_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[])?;
    v_rest = rt::method(&rt::g(n::G_QUANT), "sub", &[rt::k(K + 0 /*  */).clone(), rt::method(&v_rest, "strip", &[rt::k(K + 4 /*  .,;:!? */).clone()], &[])?], &[])?;
    v_rest = rt::method(&v_rest, "strip", &[rt::k(K + 4 /*  .,;:!? */).clone()], &[])?;
    if !rt::truthy(&v_rest) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_words = V::list({ let mut l17: Vec<V> = Vec::new();
    for x18 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 5 /* [\\s,]+ */).clone(), v_rest.clone()], &[])?)? {
    let v_w = x18;
    if !rt::truthy(&v_w) { continue; }
    l17.push(v_w.clone());
    }
l17 });
    if rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_MOST_WORDS))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l20: for x19 in rt::iter(&v_words)? {
        v_word = x19;
        v_bare = rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 6 /* .,;:!? */).clone()], &[])?;
        if (rt::contains(&rt::g(n::G_POINTS_BACK), &v_bare)? || rt::contains(&rt::g(n::G_VERBS), &v_bare)? || rt::contains(&rt::g(n::G_TAKES_BACK), &v_bare)? || rt::contains(&rt::g(n::G_ASKS_FOR_AN_ANSWER), &v_bare)? || rt::contains(rt::k(K + 12), &v_bare)?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 13 /* [a-z] */).clone(), v_bare.clone()], &[])?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    if !rt::truthy(&self::_looks_like_a_thing(&[rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG_thing: rt::Sig = rt::Sig { name: "thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A thing, not a sentence: it must not be a bare pronoun or a word with a digit in it, and it
/// must have at least one word of real length (a name or a noun, not "a bit").
pub fn _looks_like_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&v_phrase)?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if { let mut r21 = false;
    'g21: for x22 in rt::iter(&v_words)? {
    let v_word = x22;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 14 /* \\d */).clone(), v_word.clone()], &[])?) { r21 = true; break 'g21; }
    }
r21 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r23 = false;
    'g23: for x24 in rt::iter(&v_words)? {
    let v_word = x24;
    if rt::ge(&V::int(rt::len(&rt::b(B::re_sub, &[rt::k(K + 15 /* [^a-z] */).clone(), rt::k(K + 0 /*  */).clone(), rt::lower(&v_word)?], &[])?)?), &V::Int(3))? { r23 = true; break 'g23; }
    }
r23 }));
}
static SIG__looks_like_a_thing: rt::Sig = rt::Sig { name: "_looks_like_a_thing", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// True when the line, or a value from it, is said with the naming word in it.
pub fn carries_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NAME_WORD), "search", &[rt::str(&{ let o25 = v_text.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG_carries_a_name: rt::Sig = rt::Sig { name: "carries_a_name", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The name a value carries, or "" when the value is not said with the naming word.
///
/// A correction says the name inside the frame that names it - "no its called tim" hands over
/// "called tim" - and the frame is not part of the name: kept whole, the cat was filed as
/// "Called tim" and said back as "I'll call the cat Called tim". Only a value with the naming
/// word in it is touched, so an ordinary value ("tim", "tree nuts") is handed back untouched
/// by the caller, which is the turn's own value and not this reader's.
pub fn the_name_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_rest = V::Undef;
    v_text = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&rt::str(&{ let o26 = v_value.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 0 /*  */).clone() } }), "replace", &[rt::k(K + 7 /* ’ */).clone(), rt::k(K + 8 /* ' */).clone()], &[])?)?], &[])?;
    if !rt::truthy(&self::carries_a_name(&[v_text.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_words = rt::split(&v_text)?;
    'l28: for x27 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w29 = x27;
        let u29 = rt::unpack(&w29, 2)?;
        v_index = u29[0].clone();
        v_word = u29[1].clone();
        v_bare = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 16 /* .,!?;: */).clone()], &[])?)?;
        if !rt::contains(rt::k(K + 17), &v_bare)? {
            continue 'l28;
        }
        v_rest = V::list({ let mut l30: Vec<V> = Vec::new();
        for x31 in rt::iter(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?)? {
        let v_one = x31;
        if !!rt::contains(&rt::g(n::G_IN_FRONT_OF_THE_NAME), &rt::lower(&rt::method(&v_one, "strip", &[rt::k(K + 16 /* .,!?;: */).clone()], &[])?)?)? { continue; }
        l30.push(v_one.clone());
        }
l30 });
        'l32: loop {
            if !(rt::truthy(&v_rest) && rt::contains(&rt::g(n::G_AFTER_THE_NAME), &rt::lower(&rt::method(&rt::index(&v_rest, &V::Int(-1))?, "strip", &[rt::k(K + 16 /* .,!?;: */).clone()], &[])?)?)?) { break 'l32; }
            let _ = rt::method(&v_rest, "pop", &[], &[])?;
        }
        if rt::truthy(&v_rest) {
            return Ok(rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[v_rest.clone()], &[])?, "strip", &[rt::k(K + 18 /*  .,!?;: */).clone()], &[])?);
        }
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG_the_name_in: rt::Sig = rt::Sig { name: "the_name_in", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// Whether the bot's own last line asked what the new animal or person is called.
pub fn asked_for_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* turns */))? } else { V::None };
    'l35: for x33 in rt::iter(&rt::b(B::reversed, &[{ let o34 = v_turns.clone(); if rt::truthy(&o34) { o34 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x33;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o36 = rt::get(&v_turn, rt::k(K + 19 /* bot */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 0 /*  */).clone() } }))?)) {
            return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_NAME_ASK), "search", &[rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&rt::index(&v_turn, rt::k(K + 19 /* bot */))?))?], &[])?], &[])?)));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_asked_for_a_name: rt::Sig = rt::Sig { name: "asked_for_a_name", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The name this line hands over in answer to the bot's own "what's it called", or "".
///
/// Only when the bot asked. "biscuit" on its own is the food in the kitchen in any other
/// conversation, and "hes called biscuit" a turn after "What's its name?" is the answer to that
/// question: the reply has to take the name up, not open a new subject with it. Read from the
/// bot's own line in memory["turns"], so a bare name said unprompted is left alone.
pub fn the_name_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_framed = V::Undef;
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&rt::str(&{ let o37 = v_text.clone(); if rt::truthy(&o37) { o37 } else { rt::k(K + 0 /*  */).clone() } }), "replace", &[rt::k(K + 7 /* ’ */).clone(), rt::k(K + 8 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&self::asked_for_a_name(&[v_memory.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_framed = self::the_name_in(&[v_said.clone()])?;
    if rt::truthy(&v_framed) {
        return Ok(v_framed.clone());
    }
    v_found = rt::method(&rt::g(n::G_JUST_A_NAME), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_name = rt::method(&v_found, "group", &[rt::k(K + 20 /* name */).clone()], &[])?;
    if rt::contains(&rt::g(n::G_NOT_A_NAME), &rt::lower(&v_name)?)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_name.clone());
}
static SIG_the_name_given: rt::Sig = rt::Sig { name: "the_name_given", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The food this line says they have not got, in the line's own words.
///
/// "i dont have any cheese" a turn after a frittata said "cheese on top is worth it" is a limit
/// on that idea, and the answer to it is the same dish without the cheese. Said with no idea on
/// the table at all, it is still a question about the kitchen: the dish table answers "what can
/// i make without cheese", and a line it has no dish for falls through to the acknowledgement.
/// A line about eating a food rather than about having it is not this reader's (NOT_A_SHELF).
pub fn _not_got(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_food = V::Undef;
    let mut v_words = V::Undef;
    let mut v_after = V::Undef;
    v_match = rt::method(&rt::g(n::G_NOT_GOT), "match", &[rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o38 = v_text.clone(); if rt::truthy(&o38) { o38 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_food = rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 21 /* food */).clone()], &[])?)?;
    if rt::truthy(&self::carries_a_name(&[v_food.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&self::_looks_like_a_thing(&[v_food.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let _ = rt::import_from(crate::understanding::normalize::ID, "IRREGULAR_PARTICIPLES")?;
    v_words = rt::split(&rt::lower(&v_food)?)?;
    if { let mut r39 = false;
    'g39: for x40 in rt::iter(&v_words)? {
    let v_word = x40;
    if rt::contains(&rt::g(n::G_NOT_A_SHELF), &v_word)? { r39 = true; break 'g39; }
    }
r39 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_after = if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? { rt::index(&v_words, &V::Int(1))? } else { rt::k(K + 0 /*  */).clone() };
    if (!rt::truthy(&rt::strip(&{ let o41 = rt::get(&rt::method(&v_match, "groupdict", &[], &[])?, rt::k(K + 22 /* holding */))?; if rt::truthy(&o41) { o41 } else { rt::k(K + 0 /*  */).clone() } })?) && rt::contains(&rt::g(crate::understanding::normalize::n::G_IRREGULAR_PARTICIPLES), &rt::index(&v_words, &V::Int(0))?)? && (!rt::truthy(&v_after) || rt::contains(&rt::g(n::G_SPAN_WORDS), &v_after)?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if ({ let mut r42 = false;
    'g42: for x43 in rt::iter(&v_words)? {
    let v_word = x43;
    if rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)? { r42 = true; break 'g42; }
    }
r42 } || rt::truthy(&rt::method(&rt::g(n::G_ASKING), "match", &[v_food.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if { let mut r44 = false;
    'g44: for x45 in rt::iter(&rt::split(&rt::lower(&v_food)?)?)? {
    let v_word = x45;
    if rt::contains(&rt::g(n::G_SAID_NOT_A_FOOD), &v_word)? { r44 = true; break 'g44; }
    }
r44 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if { let mut r46 = false;
    'g46: for x47 in rt::iter(&rt::split(&rt::lower(&v_food)?)?)? {
    let v_word = x47;
    if rt::contains(&rt::g(n::G_A_THANK_YOU), &v_word)? { r46 = true; break 'g46; }
    }
r46 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_food)?)?), &rt::g(n::G_MOST_WORDS))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_food.clone());
}
static SIG__not_got: rt::Sig = rt::Sig { name: "_not_got", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the answer on the table is one this food was part of.
pub fn _said_the_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_food = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&self::_last_reply(&[v_memory.clone()])?)?;
    return Ok(V::Bool((rt::truthy(&v_said) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 23 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&v_food)?], &[])?)?, rt::k(K + 0 /*  */))?, v_said.clone()], &[])?))));
}
static SIG__said_the_food: rt::Sig = rt::Sig { name: "_said_the_food", params: &["memory", "food"], positional: 2, vararg: false, kwarg: false };

/// What the bot said on the turn before this one, or "".
pub fn _last_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(crate::memory::holds::last_reply(&[v_memory.clone()])?);
}
static SIG__last_reply: rt::Sig = rt::Sig { name: "_last_reply", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The thing the person named as the chat's subject ("washing machine"), or "".
///
/// `the_subject` reads the newest turn's words, and a turn about a part of the thing is not the
/// thing: after "my washing machine smells" / "i clean the filter" the subject reads "filter",
/// and a line asking about another part of the machine has nobody to belong to. What the person
/// named is still the machine, so a reader that has to own a part asks with this.
pub fn the_thing_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(self::_the_thing_they_named(&[v_memory.clone()])?);
}
static SIG_the_thing_named: rt::Sig = rt::Sig { name: "the_thing_named", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The part of the subject this line asks about, written as a question, or "".
///
/// `owner` writes the part under that thing instead of the newest turn's subject: a caller that
/// finds the part reaches nothing under the last turn's words tries the thing the person named.
/// The subject itself is never owned by a part, so a line naming it still reads as no part.
///
/// "and its population" with the chat on Spain -> "population of spain"; "what about the food"
/// in Rome -> "food of rome". Empty for anything that is not that shape: a question of its own,
/// a verb, a thing carrying the previous ask (that is `follow_up`'s job), a part with no
/// subject to belong to, or a line that names the subject itself.
pub fn about_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_owner = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_thing_said = V::Undef;
    let mut v_said_words = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o48 = v_text.clone(); if rt::truthy(&o48) { o48 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 24 /*  .!? */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::add(&rt::g(n::G_PART_WORDS), &V::Int(5))?)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ASKING), "match", &[v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 11 /* ^\\s*(?:what|how)\\s+about\\b */).clone(), v_said.clone(), V::Int(2)], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&self::follow_up(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_rest = rt::method(&rt::method(&rt::g(n::G_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[])?, "strip", &[rt::k(K + 4 /*  .,;:!? */).clone()], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_PART_LEAD), "match", &[v_rest.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_rest = rt::method(&rt::method(&rt::g(n::G_QUANT), "sub", &[rt::k(K + 0 /*  */).clone(), v_rest.clone()], &[])?, "strip", &[rt::k(K + 4 /*  .,;:!? */).clone()], &[])?;
    v_words = V::list({ let mut l49: Vec<V> = Vec::new();
    for x50 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 5 /* [\\s,]+ */).clone(), v_rest.clone()], &[])?)? {
    let v_word = x50;
    if !rt::truthy(&rt::method(&v_word, "strip", &[rt::k(K + 6 /* .,;:!? */).clone()], &[])?) { continue; }
    l49.push(rt::method(&v_word, "strip", &[rt::k(K + 6 /* .,;:!? */).clone()], &[])?);
    }
l49 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_PART_WORDS))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_part = V::list(vec![]);
    'l52: for x51 in rt::iter(&v_words)? {
        v_word = x51;
        v_bare = rt::lower(&v_word)?;
        if rt::contains(&rt::g(n::G_POINTS_BACK), &v_bare)? {
            continue 'l52;
        }
        if (rt::contains(&rt::g(n::G_VERBS), &v_bare)? || rt::contains(rt::k(K + 25), &v_bare)?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        if (!rt::truthy(&v_part) && (rt::contains(&rt::g(n::G_PREP), &v_bare)? || rt::contains(rt::k(K + 26), &v_bare)?)) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        let _ = rt::method(&v_part, "append", &[v_word.clone()], &[])?;
    }
    if (!rt::truthy(&v_part) || !rt::truthy(&self::_looks_like_a_thing(&[rt::method(rt::k(K + 3 /*   */), "join", &[v_part.clone()], &[])?])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::meets(&rt::b(B::set, &[rt::split(&rt::lower(&rt::index(&v_part, &V::Int(0))?)?)?], &[])?, &rt::const_set(rt::k(K + 27), false))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_thing_said = { let o53 = rt::strip(&rt::str(&{ let o54 = v_owner.clone(); if rt::truthy(&o54) { o54 } else { rt::k(K + 0 /*  */).clone() } }))?; if rt::truthy(&o53) { o53 } else { crate::memory::topics::subject(&[v_memory.clone()])? } };
    if !rt::truthy(&v_thing_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said_words = V::set({ let mut t55 = rt::Set::default();
    for x56 in rt::iter(&rt::split(&rt::method(rt::k(K + 3 /*   */), "join", &[v_part.clone()], &[])?)?)? {
    let v_word = x56;
    let y55 = rt::lower(&v_word)?;
    rt::set_put(&mut t55, y55)?;
    }
t55 });
    if rt::meets(&v_said_words, &V::set({ let mut t57 = rt::Set::default();
    for x58 in rt::iter(&rt::split(&v_thing_said)?)? {
    let v_word = x58;
    let y57 = rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 6 /* .,;:!? */).clone()], &[])?;
    rt::set_put(&mut t57, y57)?;
    }
t57 }))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 3 /*   */), "join", &[v_part.clone()], &[])?, rt::k(K + 28 /*  of  */))?, &v_thing_said)?);
}
static SIG_about_the_thing: rt::Sig = rt::Sig { name: "about_the_thing", params: &["text", "memory", "owner"], positional: 3, vararg: false, kwarg: false };

/// The thing on the table as the person named it ("boiler", "washing machine"), or "".
pub fn _the_thing_they_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    v_turns = V::list({ let mut l59: Vec<V> = Vec::new();
    for x60 in rt::iter(&{ let o61 = rt::get(&{ let o63 = v_memory.clone(); if rt::truthy(&o63) { o63 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o61) { o61 } else { V::list(vec![]) } })? {
    let v_row = x60;
    if !rt::isa(&v_row, &[B::dict]) { continue; }
    l59.push(v_row.clone());
    }
l59 });
    'l65: for x64 in rt::iter(&rt::slice(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?, &V::None, &V::None, &V::Int(-1))?)? {
        v_turn = x64;
        v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o66 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o66) { o66 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        'l68: for x67 in rt::iter(&rt::method(&rt::g(n::G_NAMED_A_THING), "finditer", &[v_said.clone()], &[])?)? {
            v_match = x67;
            v_words = V::list({ let mut l69: Vec<V> = Vec::new();
            for x70 in rt::iter(&rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)? {
            let v_word = x70;
            if !(!rt::contains(&rt::g(n::G_NOT_THE_THING_ITSELF), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { continue; }
            l69.push(v_word.clone());
            }
l69 });
            if rt::truthy(&v_words) {
                return Ok(rt::method(rt::k(K + 3 /*   */), "join", &[rt::slice(&v_words, &V::Int(-2), &V::None, &V::None)?], &[])?);
            }
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_thing_they_named: rt::Sig = rt::Sig { name: "_the_thing_they_named", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The measure question this line asks again about a new one, or "".
///
/// Two shapes, and both are questions about a job with a time in it:
///
/// - the line only adds to the turn before, and that turn asked how long: "my boiler is broken" /
///   "how long will it take" / "and a new one fitted?". The measure is the one from the turn
///   before and the thing is the one on the table.
/// - the line asks it with the words of its own: "my boiler is 15 years old" / "how long does it
///   take to fit a new one". "one" points back at the boiler.
///
/// Only the shape is read here. Whether the knowledge base has a fitting row for that thing is
/// the caller's question, and the caller keeps the answer only where it beats the line on its
/// own. A line that asks how long the thing LASTS, or what it costs, is that other question and
/// is left alone.
pub fn a_measure_asked_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_adds_on = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_before = V::Undef;
    let mut v_thing = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o71 = v_text.clone(); if rt::truthy(&o71) { o71 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 24 /*  .!? */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(12))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_MEASURE_AGAIN), "match", &[v_said.clone()], &[])?) && rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(8))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__THE_LIFE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_WANTS_A_NEW_ONE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_adds_on = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_MEASURE_AGAIN), "match", &[v_said.clone()], &[])?));
    if (rt::truthy(&v_adds_on) && !(rt::truthy(&rt::method(&rt::g(n::G_A_FITTING), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKED_THE_MEASURE), "search", &[v_said.clone()], &[])?))) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (!rt::truthy(&v_adds_on) && !rt::truthy(&rt::method(&rt::g(n::G_ASKED_THE_MEASURE), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_turns = V::list({ let mut l72: Vec<V> = Vec::new();
    for x73 in rt::iter(&{ let o74 = rt::get(&{ let o76 = v_memory.clone(); if rt::truthy(&o76) { o76 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o74) { o74 } else { V::list(vec![]) } })? {
    let v_row = x73;
    if !rt::isa(&v_row, &[B::dict]) { continue; }
    l72.push(v_row.clone());
    }
l72 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&v_adds_on) {
        v_before = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o77 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 2 /* user */))?; if rt::truthy(&o77) { o77 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if !rt::truthy(&rt::method(&rt::g(n::G_ASKED_THE_MEASURE), "search", &[v_before.clone()], &[])?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    v_thing = self::_the_thing_they_named(&[v_memory.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::add(rt::k(K + 29 /* how long does it take to fit a new  */), &v_thing)?);
}
static SIG_a_measure_asked_again: rt::Sig = rt::Sig { name: "a_measure_asked_again", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a length question and nothing else.
pub fn _a_length_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 30 /* [a-z']+ */).clone(), rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o78 = v_text.clone(); if rt::truthy(&o78) { o78 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(8))?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 31).clone(), rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r79 = true;
    'g79: for x80 in rt::iter(&v_words)? {
    let v_word = x80;
    if !rt::contains(&rt::g(n::G_LENGTH_WORDS), &v_word)? { r79 = false; break 'g79; }
    }
r79 }));
}
static SIG__a_length_ask: rt::Sig = rt::Sig { name: "_a_length_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A length question about the aim on the line before, however the activity is named.
///
/// Wider than `_a_length_ask` by the activity words above and by "of", which is how the activity
/// is joined to the length ("how many weeks of training"). It is only ever asked when the turn
/// before is an aim in the person's own words, so the width costs nothing on a line with no aim
/// behind it.
pub fn _a_length_ask_of_the_aim(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 30 /* [a-z']+ */).clone(), rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o81 = v_text.clone(); if rt::truthy(&o81) { o81 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(10))?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 31).clone(), rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r82 = true;
    'g82: for x83 in rt::iter(&v_words)? {
    let v_word = x83;
    if !(rt::contains(&rt::g(n::G_LENGTH_WORDS), &v_word)? || rt::contains(&rt::g(n::G_ACTIVITY_WORDS), &v_word)? || rt::eq_str(&v_word, "of")) { r82 = false; break 'g82; }
    }
r82 }));
}
static SIG__a_length_ask_of_the_aim: rt::Sig = rt::Sig { name: "_a_length_ask_of_the_aim", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the rewritten ask reaches an entry that answers with a rate of progress.
pub fn _answers_a_pace(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ask = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    v_found = self::_the_entry(&[v_ask.clone(), v_memory.clone()])?;
    if rt::is_none(&v_found) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_PACE), "search", &[rt::str(&{ let o84 = rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 33 /* reply */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o84) { o84 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__answers_a_pace: rt::Sig = rt::Sig { name: "_answers_a_pace", params: &["ask", "memory"], positional: 2, vararg: false, kwarg: false };

/// The knowledge entry the rewritten ask reaches, or None.
pub fn _the_entry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ask = a[0].clone();
    let mut v_memory = a[1].clone();
    let r85: Result<(), rt::Exc> = 't85: {
        let _ = rt::tr!('t85, rt::import_from(crate::knowledge::lookup::ID, "find"));
        let _ = rt::tr!('t85, rt::import_from(crate::understanding::ID, "understand"));
        return Ok(rt::tr!('t85, crate::knowledge::lookup::find(&[rt::tr!('t85, crate::understanding::understand(&[v_ask.clone(), v_memory.clone()])), V::None, V::None, V::Bool(false)])));
        Ok(())
    };
    if let Err(e85) = r85 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__the_entry: rt::Sig = rt::Sig { name: "_the_entry", params: &["ask", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the rewritten ask reaches an entry that answers a length.
pub fn _answers_a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ask = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_part = V::Undef;
    let mut v_phrase = V::Undef;
    v_found = self::_the_entry(&[v_ask.clone(), v_memory.clone()])?;
    if rt::is_none(&v_found) {
        return Ok(V::Bool(false));
    }
    v_reply = rt::str(&{ let o86 = rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 33 /* reply */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o86) { o86 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&rt::method(&rt::g(n::G_A_LENGTH_STATED), "search", &[v_reply.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    'l89: for x87 in rt::iter(&{ let o88 = rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 35 /* key */).clone(), rt::k(K + 34).clone()], &[])?; if rt::truthy(&o88) { o88 } else { rt::k(K + 34).clone() } })? {
        v_part = x87;
        'l91: for x90 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_phrase = x90;
            if rt::meets(&rt::b(B::set, &[rt::split(&rt::lower(&rt::str(&v_phrase))?)?], &[])?, &rt::g(n::G_LENGTH_KEY_WORDS))? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__answers_a_length: rt::Sig = rt::Sig { name: "_answers_a_length", params: &["ask", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the ask reaches an entry that states a length and is about the aim itself.
///
/// `_answers_a_length` also asks that the entry be *keyed* on a length word, which is how a
/// question about the length of a job is told from one about the job. An entry can answer a
/// length without a length word in its key - the 10k training entry is keyed on "10k" and
/// "training" and opens "a 10k takes about ten weeks" - so the entry is matched to the aim by a
/// word they share instead.
pub fn _the_length_entry_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ask = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_aim_words = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_keyed = V::Undef;
    let mut v_part = V::Undef;
    let mut v_phrase = V::Undef;
    v_found = self::_the_entry(&[v_ask.clone(), v_memory.clone()])?;
    if rt::is_none(&v_found) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_LENGTH_STATED), "search", &[rt::str(&{ let o92 = rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 33 /* reply */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o92) { o92 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        return Ok(V::None);
    }
    v_keyed = rt::b(B::set, &[], &[])?;
    'l95: for x93 in rt::iter(&{ let o94 = rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 35 /* key */).clone(), rt::k(K + 34).clone()], &[])?; if rt::truthy(&o94) { o94 } else { rt::k(K + 34).clone() } })? {
        v_part = x93;
        'l97: for x96 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_phrase = x96;
            let z98 = rt::b(B::set, &[rt::split(&rt::lower(&rt::str(&v_phrase))?)?], &[])?;
            rt::ior(&mut v_keyed, &z98)?;
        }
    }
    if !rt::meets(&v_keyed, &V::set({ let mut t99 = rt::Set::default();
    for x100 in rt::iter(&v_aim_words)? {
    let v_w = x100;
    if !rt::gt(&V::int(rt::len(&v_w)?), &V::Int(1))? { continue; }
    let y99 = v_w.clone();
    rt::set_put(&mut t99, y99)?;
    }
t99 }))? {
        return Ok(V::None);
    }
    return Ok(v_found.clone());
}
static SIG__the_length_entry_about: rt::Sig = rt::Sig { name: "_the_length_entry_about", params: &["ask", "memory", "aim_words"], positional: 3, vararg: false, kwarg: false };

/// True when the ask reaches an entry that states a length about the aim itself.
pub fn _answers_a_length_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ask = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_aim_words = a[2].clone();
    return Ok(V::Bool(!rt::is_none(&self::_the_length_entry_about(&[v_ask.clone(), v_memory.clone(), v_aim_words.clone()])?)));
}
static SIG__answers_a_length_about: rt::Sig = rt::Sig { name: "_answers_a_length_about", params: &["ask", "memory", "aim_words"], positional: 3, vararg: false, kwarg: false };

/// The last aim in the chat, when the turn before was not one, or "".
///
/// Only read when the turn before this one answered with no length and no rate. "my boiler is
/// broken" / "how long will it take" is "Ten minutes" and a recipe answer is "40 minutes": there
/// the thing on the table has a length of its own, so the question is its and the aim is left
/// alone. A lunch suggestion says nothing about how long a stone takes to lose, so the question
/// goes back to the aim the person set - three turns is as far as it looks, because a plan that
/// old is another conversation.
pub fn _an_aim_before_the_side_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turns = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_row = V::Undef;
    let mut v_line = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o101 = rt::get(&{ let o103 = v_memory.clone(); if rt::truthy(&o103) { o103 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 36 /* last_answer */))?; if rt::truthy(&o101) { o101 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_LENGTH_STATED), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PACE), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l107: for x104 in rt::iter(&rt::b(B::reversed, &[rt::slice(&V::list({ let mut l105: Vec<V> = Vec::new();
    for x106 in rt::iter(&rt::slice(&v_turns, &V::None, &V::Int(-1), &V::None)?)? {
    let v_r = x106;
    if !rt::isa(&v_r, &[B::dict]) { continue; }
    l105.push(v_r.clone());
    }
l105 }), &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_row = x104;
        v_line = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o108 = rt::get(&v_row, rt::k(K + 2 /* user */))?; if rt::truthy(&o108) { o108 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if (rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(n::G_A_GOAL), "match", &[v_line.clone()], &[])?)) {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__an_aim_before_the_side_question: rt::Sig = rt::Sig { name: "_an_aim_before_the_side_question", params: &["turns", "memory"], positional: 2, vararg: false, kwarg: false };

/// The length question this line asks about the aim on the line before, and whether the aim
/// carried a deadline: (ask, deadline), or ("", False).
///
/// The aim is the turn before this one, said as their own ("im trying to get fit before my
/// wedding"), with the deadline clause taken off it. The question handed back is that aim put
/// into the length ask the knowledge base answers - "how long does it take to get fit". An aim
/// on a deadline is often a change of pace rather than a job to finish, so the question is tried
/// the other way round too ("how fast can i lose weight"), and that is the form that reaches an
/// answer stating a rate.
pub fn _the_aim_and_its_length_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_outcome = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_before = V::Undef;
    let mut v_match = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_what = V::Undef;
    let mut v_deadline = V::Undef;
    let mut v_goal = V::Undef;
    let mut v_words = V::Undef;
    let mut v_state = V::Undef;
    let mut v_aim = V::Undef;
    let mut v_activity = V::Undef;
    let mut v_as_it_stands = V::Undef;
    let mut v_said = V::Undef;
    let mut v_with_the_activity = V::Undef;
    let mut v_found = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_paced = V::Undef;
    v_outcome = rt::method(&rt::g(n::G_OUTCOME_ASK), "search", &[rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o109 = v_text.clone(); if rt::truthy(&o109) { o109 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?;
    if (!rt::truthy(&self::_a_length_ask(&[v_text.clone()])?) && !rt::truthy(&self::_a_length_ask_of_the_aim(&[v_text.clone()])?) && !rt::truthy(&v_outcome)) {
        return Ok(rt::k(K + 37).clone());
    }
    v_turns = V::list({ let mut l110: Vec<V> = Vec::new();
    for x111 in rt::iter(&{ let o112 = rt::get(&{ let o114 = v_memory.clone(); if rt::truthy(&o114) { o114 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o112) { o112 } else { V::list(vec![]) } })? {
    let v_row = x111;
    if !rt::isa(&v_row, &[B::dict]) { continue; }
    l110.push(v_row.clone());
    }
l110 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 37).clone());
    }
    v_before = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o115 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 2 /* user */))?; if rt::truthy(&o115) { o115 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_before) {
        return Ok(rt::k(K + 37).clone());
    }
    v_match = rt::method(&rt::g(n::G_A_GOAL), "match", &[v_before.clone()], &[])?;
    if !rt::truthy(&v_match) {
        v_before = self::_an_aim_before_the_side_question(&[v_turns.clone(), v_memory.clone()])?;
        if !rt::truthy(&v_before) {
            return Ok(rt::k(K + 37).clone());
        }
        v_match = rt::method(&rt::g(n::G_A_GOAL), "match", &[v_before.clone()], &[])?;
        if !rt::truthy(&v_match) {
            return Ok(rt::k(K + 37).clone());
        }
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 38 /* \\bhow\\s+(?:long|soon|many)\\b */).clone(), v_before.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 37).clone());
    }
    v_verb = rt::method(&rt::g(n::G_GOAL_VERB), "get", &[rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 39 /* how */).clone()], &[])?)?, rt::k(K + 0 /*  */).clone()], &[])?;
    v_what = rt::b(B::re_sub, &[rt::k(K + 40 /* ^to\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), rt::method(&v_match, "group", &[rt::k(K + 41 /* what */).clone()], &[])?], &[("flags", V::Int(2))])?;
    v_deadline = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_DEADLINE_CLAUSE), "search", &[v_what.clone()], &[])?));
    v_goal = rt::method(&rt::method(&rt::g(n::G_A_DEADLINE_CLAUSE), "sub", &[rt::k(K + 0 /*  */).clone(), v_what.clone()], &[])?, "strip", &[rt::k(K + 42 /*  .,;:- */).clone()], &[])?;
    v_words = rt::split(&v_goal)?;
    if !{ let c116_0 = V::Int(1); let c116_1 = V::int(rt::len(&v_words)?); rt::le(&c116_0, &c116_1)? && { let c116_2 = V::Int(6); rt::le(&c116_1, &c116_2)? } } {
        return Ok(rt::k(K + 37).clone());
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 43 /* [a-z]{3} */).clone(), v_goal.clone()], &[])?) {
        return Ok(rt::k(K + 37).clone());
    }
    if { let mut r117 = false;
    'g117: for x118 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 30 /* [a-z']+ */).clone(), rt::lower(&v_goal)?], &[])?)? {
    let v_word = x118;
    if rt::contains(&rt::g(n::G_DISTRESS), &v_word)? { r117 = true; break 'g117; }
    }
r117 } {
        return Ok(rt::k(K + 37).clone());
    }
    if rt::truthy(&v_outcome) {
        v_state = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 44 /* \\s+ */).clone(), rt::k(K + 3 /*   */).clone(), rt::method(&v_outcome, "group", &[rt::k(K + 45 /* state */).clone()], &[])?], &[])?)?;
        if !rt::eq(&v_state, &rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 46 /* ^(?: */), &rt::method(rt::k(K + 47 /* | */), "join", &[rt::b(B::sorted, &[rt::g(n::G_AIM_VERB)], &[])?], &[])?)?, rt::k(K + 48 /* )\\s+ */))?, rt::k(K + 0 /*  */).clone(), rt::lower(&v_goal)?], &[])?) {
            return Ok(rt::k(K + 37).clone());
        }
    }
    v_aim = rt::strip(&rt::lower(&rt::add(&v_verb, &v_goal)?)?)?;
    v_activity = V::list({ let mut l119: Vec<V> = Vec::new();
    for x120 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 30 /* [a-z']+ */).clone(), rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o121 = v_text.clone(); if rt::truthy(&o121) { o121 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?)? {
    let v_w = x120;
    if !rt::contains(&rt::g(n::G_ACTIVITY_WORDS), &v_w)? { continue; }
    l119.push(v_w.clone());
    }
l119 });
    if rt::truthy(&v_activity) {
        v_as_it_stands = rt::method(rt::k(K + 3 /*   */), "join", &[rt::b(B::re_findall, &[rt::k(K + 30 /* [a-z']+ */).clone(), rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o122 = v_text.clone(); if rt::truthy(&o122) { o122 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?], &[])?;
        if rt::truthy(&self::_answers_a_length_about(&[v_as_it_stands.clone(), v_memory.clone(), rt::split(&rt::lower(&v_goal)?)?])?) {
            return Ok(V::tuple(vec![rt::k(K + 0 /*  */).clone(), v_deadline.clone()]));
        }
        v_said = rt::lower(&rt::strip(&rt::str(&{ let o123 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 19 /* bot */))?; if rt::truthy(&o123) { o123 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
        'l125: for x124 in rt::iter(&V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 49 /* how long does  */), &rt::index(&v_activity, &V::Int(0))?)?, rt::k(K + 50 /*  for  */))?, &v_aim)?, rt::k(K + 51 /*  take */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 49 /* how long does  */), &rt::index(&v_activity, &V::Int(0))?)?, rt::k(K + 50 /*  for  */))?, &rt::b(B::re_sub, &[rt::k(K + 52 /* ^[a-z]+\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), v_aim.clone()], &[])?)?, rt::k(K + 51 /*  take */))?]))? {
            v_with_the_activity = x124;
            v_found = self::_the_length_entry_about(&[v_with_the_activity.clone(), v_memory.clone(), rt::split(&rt::lower(&v_goal)?)?])?;
            if rt::is_none(&v_found) {
                continue 'l125;
            }
            v_reply = rt::lower(&rt::strip(&rt::str(&{ let o126 = rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 33 /* reply */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o126) { o126 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
            if (rt::truthy(&v_reply) && rt::contains(&v_said, &rt::slice(&v_reply, &V::None, &V::Int(70), &V::None)?)?) {
                continue 'l125;
            }
            return Ok(V::tuple(vec![v_with_the_activity.clone(), v_deadline.clone()]));
        }
    }
    v_asked = rt::add(rt::k(K + 53 /* how long does it take to  */), &v_aim)?;
    if rt::truthy(&self::_answers_a_length(&[v_asked.clone(), v_memory.clone()])?) {
        return Ok(V::tuple(vec![v_asked.clone(), v_deadline.clone()]));
    }
    v_paced = rt::add(rt::k(K + 54 /* how fast can i  */), &rt::lower(&rt::add(&v_verb, &v_goal)?)?)?;
    if rt::truthy(&self::_answers_a_pace(&[v_paced.clone(), v_memory.clone()])?) {
        return Ok(V::tuple(vec![v_paced.clone(), v_deadline.clone()]));
    }
    if rt::truthy(&self::_answers_a_pace(&[v_asked.clone(), v_memory.clone()])?) {
        return Ok(V::tuple(vec![v_asked.clone(), v_deadline.clone()]));
    }
    return Ok(V::tuple(vec![rt::k(K + 0 /*  */).clone(), v_deadline.clone()]));
}
static SIG__the_aim_and_its_length_question: rt::Sig = rt::Sig { name: "_the_aim_and_its_length_question", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The length question this line asks about the aim on the line before, or "".
///
/// The caller keeps the answer only where it beats the line on its own, so a bare "how long will
/// it take" that today reaches an entry still reaches it.
pub fn a_goal_measured(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(rt::index(&self::_the_aim_and_its_length_question(&[v_text.clone(), v_memory.clone()])?, &V::Int(0))?);
}
static SIG_a_goal_measured: rt::Sig = rt::Sig { name: "a_goal_measured", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The length question about the aim, when the aim named a deadline, or "".
///
/// A bare "how long will it take" names nothing of its own, so the knowledge base answers about
/// whatever subject the chat left in memory - and with an aim on a deadline that subject is the
/// deadline: "im aiming to get fit before the holiday" makes "holiday" the subject, and the
/// length question then gets the package-travel rules. The aim is the thing they are asking
/// about, so where it carried a deadline this question is taken before the line's own read, and
/// not only where the line reaches nothing.
pub fn a_length_about_an_aim_on_a_deadline(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_deadline = V::Undef;
    let w127 = self::_the_aim_and_its_length_question(&[v_text.clone(), v_memory.clone()])?;
    let u127 = rt::unpack(&w127, 2)?;
    v_asked = u127[0].clone();
    v_deadline = u127[1].clone();
    return Ok(if rt::truthy(&v_deadline) { v_asked.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG_a_length_about_an_aim_on_a_deadline: rt::Sig = rt::Sig { name: "a_length_about_an_aim_on_a_deadline", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line turns the answer down and names nothing of its own.
pub fn _no_thanks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NO_THANKS), "match", &[rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o128 = v_text.clone(); if rt::truthy(&o128) { o128 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?)));
}
static SIG__no_thanks: rt::Sig = rt::Sig { name: "_no_thanks", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The ask this line carries ("ideas for pudding"), or "" when it carries none.
pub fn follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_aim = V::Undef;
    let mut v_again = V::Undef;
    let mut v_missing = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_said = V::Undef;
    v_aim = self::a_goal_measured(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_aim) {
        return Ok(v_aim.clone());
    }
    v_again = self::a_measure_asked_again(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_again) {
        return Ok(v_again.clone());
    }
    v_missing = self::_not_got(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_missing) {
        v_ask = self::_previous_ask(&[v_memory.clone()])?;
        if rt::truthy(&v_ask) {
            if rt::truthy(&self::_said_the_food(&[v_memory.clone(), v_missing.clone()])?) {
                return Ok(rt::add(&rt::add(&rt::method(&v_ask, "rstrip", &[rt::k(K + 55 /*  .,!? */).clone()], &[])?, rt::k(K + 56 /*  without  */))?, &v_missing)?);
            }
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        return Ok(rt::add(rt::k(K + 57 /* what can i make without  */), &v_missing)?);
    }
    if rt::truthy(&self::_answers_the_bot(&[v_text.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&self::_no_thanks(&[v_text.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&crate::compose::trouble::reads_as_trouble(&[v_text.clone(), V::None, rt::default(crate::compose::trouble::n::G_reads_as_trouble, 2)])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BARE_ANOTHER), "match", &[{ let o129 = v_text.clone(); if rt::truthy(&o129) { o129 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(if rt::truthy(&self::_previous_ask(&[v_memory.clone()])?) { rt::k(K + 58 /* ideas for anything else */).clone() } else { rt::k(K + 0 /*  */).clone() });
    }
    v_said = self::thing(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&self::_previous_ask(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::add(rt::k(K + 59 /* ideas for  */), &v_said)?);
}
static SIG_follow_up: rt::Sig = rt::Sig { name: "follow_up", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the thing a follow-up names is only the person asking for a view.
///
/// "honest view" and "your thoughts" name the ask, not a subject: every word of them is doing
/// that and nothing else is left, so there is no thing for the earlier turn to be about.
pub fn names_nothing_to_be_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l130: Vec<V> = Vec::new();
    for x131 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 30 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o132 = v_said.clone(); if rt::truthy(&o132) { o132 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x131;
    if !!rt::contains(&rt::g(n::G_VIEW_POSSESSIVE), &v_word)? { continue; }
    l130.push(v_word.clone());
    }
l130 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r135 = true;
    'g135: for x136 in rt::iter(&v_words)? {
    let v_word = x136;
    if !(rt::contains(&rt::g(n::G_VIEW_FRAME), &v_word)? || rt::contains(&rt::g(n::G_VIEW_MANNER), &v_word)?) { r135 = false; break 'g135; }
    }
r135 })));
}
static SIG_names_nothing_to_be_about: rt::Sig = rt::Sig { name: "names_nothing_to_be_about", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True for a line whose whole content is how the person says they feel.
///
/// "just tired", "im so shattered", "feeling low": the reading says the feeling (its `emotion`)
/// and every other word in the line is a filler or the feeling's own adjective, so there is no
/// thing in it to ask about. A question, or a feeling with anything else in the line, is not
/// this: "why am i so tired" and "im tired all the time" are the entry's own questions.
///
/// A feeling said straight after a knowledge answer is not small talk either: it is about the
/// answer's subject ("the baby woke up five times last night" / "im shattered"), and the
/// answer's own follow-up ("any tips") is read from that answer. Standing down there read the
/// card's step as gone and the next ask came back as "what have you tried so far".
pub fn _only_how_they_feel(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_low = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_read = rt::get(&v_memory, rt::k(K + 60 /* understood */))?;
    if (!rt::isa(&v_read, &[B::dict]) || !rt::truthy(&rt::get(&v_read, rt::k(K + 61 /* emotion */))?)) {
        return Ok(V::Bool(false));
    }
    v_turns = { let o137 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o137) { o137 } else { rt::k(K + 34).clone() } };
    if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) && rt::eq_str(&rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 63 /* module */))?, "answers")) {
        return Ok(V::Bool(false));
    }
    v_low = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o138 = v_text.clone(); if rt::truthy(&o138) { o138 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::contains(&v_low, rt::k(K + 64 /* ? */))? || rt::eq_str(&rt::str(&{ let o139 = rt::get(&v_read, rt::k(K + 66 /* kind */))?; if rt::truthy(&o139) { o139 } else { rt::k(K + 0 /*  */).clone() } }), "question")) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::compose::draft::ID, "FEELING")?;
    let _ = rt::import_from(crate::compose::draft::ID, "FEELING_PHRASES")?;
    'l141: for x140 in rt::iter(&rt::add(&rt::b(B::tuple, &[rt::g(crate::compose::draft::n::G_FEELING_PHRASES)], &[])?, &rt::g(n::G_FEELING_SAID_AS_A_PHRASE))?)? {
        v_phrase = x140;
        v_low = rt::method(&v_low, "replace", &[v_phrase.clone(), rt::k(K + 3 /*   */).clone()], &[])?;
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 30 /* [a-z']+ */).clone(), v_low.clone()], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&V::list({ let mut l142: Vec<V> = Vec::new();
    for x143 in rt::iter(&v_words)? {
    let v_word = x143;
    if !(!rt::contains(&rt::g(n::G_FEELING_FILLER), &v_word)? && !rt::contains(&rt::g(crate::compose::draft::n::G_FEELING), &v_word)?) { continue; }
    l142.push(v_word.clone());
    }
l142 }))));
}
static SIG__only_how_they_feel: rt::Sig = rt::Sig { name: "_only_how_they_feel", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The question a bare thing carries after a turn about something ("what about frosting").
///
/// "im making a cake" / "frosting" is a person asking about the frosting of the cake they are
/// making, and the knowledge base has an entry for it. On its own the line names a thing and
/// asks nothing, so `follow_up` above stands aside - its previous turn was not a request for
/// ideas - and nothing else reads it as a question: the lookup finds nothing, and the turn comes
/// back as "I'm listening - say more if it helps." The thing they named is what the turn is
/// about, so that is the question asked. Only where the lookup answered nothing at all, so no
/// line that answers today moves.
pub fn about_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_corrected = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_was = V::Undef;
    if rt::truthy(&self::_answers_the_bot(&[v_text.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&crate::compose::trouble::reads_as_trouble(&[v_text.clone(), V::None, rt::default(crate::compose::trouble::n::G_reads_as_trouble, 2)])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    if rt::truthy(&crate::compose::fallback::reads_as_a_judgement(&[v_text.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&self::_only_how_they_feel(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let _ = rt::import_from(crate::memory::ID, "facts")?;
    v_corrected = { let o144 = crate::memory::facts::without_the_correction_opener(&[v_text.clone()])?; if rt::truthy(&o144) { o144 } else { v_text.clone() } };
    v_said = self::thing(&[v_corrected.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_turns = V::list({ let mut l145: Vec<V> = Vec::new();
    for x146 in rt::iter(&{ let o147 = rt::get(&{ let o149 = v_memory.clone(); if rt::truthy(&o149) { o149 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o147) { o147 } else { V::list(vec![]) } })? {
    let v_turn = x146;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l145.push(v_turn.clone());
    }
l145 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_was = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o150 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 2 /* user */))?; if rt::truthy(&o150) { o150 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_was) || rt::eq(&v_was, &rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o151 = v_text.clone(); if rt::truthy(&o151) { o151 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&self::names_nothing_to_be_about(&[v_said.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::add(rt::k(K + 67 /* what about  */), &v_said)?);
}
static SIG_about_it: rt::Sig = rt::Sig { name: "about_it", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The figure the plan put on the doing ("run 5k"), or "" when the plan named none.
pub fn a_figure_on_the_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_one = V::Undef;
    if !rt::truthy(&v_word) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = self::_the_plan_said(&[v_memory.clone(), v_word.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 68 /* [a-z0-9']+ */).clone(), v_said.clone()], &[])?;
    'l153: for x152 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?], &[])?)? {
        let w154 = x152;
        let u154 = rt::unpack(&w154, 2)?;
        v_index = u154[0].clone();
        v_one = u154[1].clone();
        if (rt::eq(&v_one, &rt::lower(&v_word)?) && rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE_ON_THE_END), "match", &[rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?], &[])?)) {
            return Ok(rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG_a_figure_on_the_doing: rt::Sig = rt::Sig { name: "a_figure_on_the_doing", params: &["memory", "word"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks how good, how fluent or how far along the doing is.
///
/// Read from the asking alone, so the answer side can tell a progress ask (which the subject has
/// already been written into as a doing) from the other measures that point back.
pub fn is_a_progress_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PROGRESS_ASK), "search", &[rt::str(&{ let o155 = v_text.clone(); if rt::truthy(&o155) { o155 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG_is_a_progress_ask: rt::Sig = rt::Sig { name: "is_a_progress_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The doing the plan named, written as the competence is said with it, or "".
///
/// "im learning to cycle" / "how long until im good at it" points at cycling, and the point of
/// writing it in is that the entry for cycling is reached. Written behind an article it is another
/// word entirely ("the cycle"), and left bare ("the run") the same. Only a word the plan named as
/// a doing is turned this way: a thing stays as it is, because "good at the guitar" is right and
/// "good at guitaring" is not.
pub fn _the_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_found = V::Undef;
    let mut v_doing = V::Undef;
    v_said = self::_the_plan_said(&[v_memory.clone(), v_word.clone()])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&v_word)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_word = rt::lower(&v_word)?;
    v_named = V::Bool(false);
    'l157: for x156 in rt::iter(&rt::method(&rt::g(n::G_A_DOING_NAMED), "finditer", &[v_said.clone()], &[])?)? {
        v_found = x156;
        v_doing = { let o159 = rt::method(&v_found, "group", &[rt::k(K + 70 /* doing */).clone()], &[])?; if rt::truthy(&o159) { o159 } else { { let o158 = rt::method(&v_found, "group", &[rt::k(K + 69 /* also */).clone()], &[])?; if rt::truthy(&o158) { o158 } else { rt::k(K + 0 /*  */).clone() } } } };
        if rt::eq(&v_doing, &v_word) {
            v_named = V::Bool(true);
            break 'l157;
        }
        if (rt::truthy(&rt::method(&v_doing, "endswith", &[rt::k(K + 71 /* ing */).clone()], &[])?) && rt::eq(&rt::method(&rt::slice(&v_doing, &V::None, &V::Int(-3), &V::None)?, "rstrip", &[rt::k(K + 72 /* n */).clone()], &[])?, &rt::method(&v_word, "rstrip", &[rt::k(K + 72 /* n */).clone()], &[])?)) {
            v_named = V::Bool(true);
            break 'l157;
        }
    }
    if !rt::truthy(&v_named) {
        v_named = self::the_doing_the_plan_named(&[v_word.clone(), v_memory.clone()])?;
    }
    if !rt::truthy(&v_named) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(self::_the_ing(&[v_word.clone()])?);
}
static SIG__the_doing: rt::Sig = rt::Sig { name: "_the_doing", params: &["word", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the plan named this word as something to do ("want to run") and not a thing.
pub fn the_doing_the_plan_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_plan_said(&[v_memory.clone(), v_word.clone()])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&v_word)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::rem(&rt::getattr(&rt::g(n::G_A_PLAN_TO_THE_DOING), "pattern")?, &rt::b(B::re_escape, &[rt::lower(&v_word)?], &[])?)?, v_said.clone(), V::Int(2)], &[])?)));
}
static SIG_the_doing_the_plan_named: rt::Sig = rt::Sig { name: "the_doing_the_plan_named", params: &["word", "memory"], positional: 2, vararg: false, kwarg: false };

/// What the person said the plan in, looking back a few turns, or "".
///
/// The topic has already been narrowed to the thing by the time a follow-up is read ("run"), so
/// the words that say it was a doing ("learn to run 5k") are in the turn before: the newest user
/// line that names the word is the plan.
pub fn _the_plan_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_row = V::Undef;
    let mut v_line = V::Undef;
    let mut v_topic = V::Undef;
    v_turns = V::list({ let mut l160: Vec<V> = Vec::new();
    for x161 in rt::iter(&{ let o162 = rt::get(&{ let o164 = v_memory.clone(); if rt::truthy(&o164) { o164 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o162) { o162 } else { V::list(vec![]) } })? {
    let v_row = x161;
    if !rt::isa(&v_row, &[B::dict]) { continue; }
    l160.push(v_row.clone());
    }
l160 });
    v_said = V::list(vec![]);
    'l166: for x165 in rt::iter(&rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?)? {
        v_row = x165;
        v_line = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o167 = rt::get(&v_row, rt::k(K + 2 /* user */))?; if rt::truthy(&o167) { o167 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if (rt::truthy(&v_line) && rt::contains(&rt::b(B::re_findall, &[rt::k(K + 68 /* [a-z0-9']+ */).clone(), v_line.clone()], &[])?, &rt::lower(&v_word)?)?) {
            let _ = rt::method(&v_said, "append", &[v_line.clone()], &[])?;
        }
    }
    v_topic = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o168 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o168) { o168 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if rt::truthy(&v_topic) {
        let _ = rt::method(&v_said, "append", &[v_topic.clone()], &[])?;
    }
    return Ok(rt::method(rt::k(K + 73 /*  |  */), "join", &[v_said.clone()], &[])?);
}
static SIG__the_plan_said: rt::Sig = rt::Sig { name: "_the_plan_said", params: &["memory", "word"], positional: 2, vararg: false, kwarg: false };

/// The -ing form of a bare verb: "run" -> "running", "cycle" -> "cycling".
pub fn _the_ing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if (!rt::truthy(&v_word) || rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 71 /* ing */).clone()], &[])?)) {
        return Ok(v_word.clone());
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 74 /* e */).clone()], &[])?) && !rt::contains(rt::k(K + 75 /* aeiou */), &rt::index(&v_word, &V::Int(-2))?)?) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 71 /* ing */))?);
    }
    if (rt::le(&V::int(rt::len(&v_word)?), &V::Int(5))? && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 76 /* [^aeiou][aeiou][bdgklmnprst]$ */).clone(), v_word.clone()], &[])?)) {
        return Ok(rt::add(&rt::add(&v_word, &rt::index(&v_word, &V::Int(-1))?)?, rt::k(K + 71 /* ing */))?);
    }
    return Ok(rt::add(&v_word, rt::k(K + 71 /* ing */))?);
}
static SIG__the_ing: rt::Sig = rt::Sig { name: "_the_ing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The doing in progress in the line before this one: "learning to drive", or "".
pub fn _the_doing_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    'l173: for x169 in rt::iter(&rt::b(B::reversed, &[{ let o170 = rt::get(&{ let o172 = v_memory.clone(); if rt::truthy(&o172) { o172 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o170) { o170 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x169;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l173;
        }
        v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o174 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o174) { o174 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
        if !rt::truthy(&v_said) {
            continue 'l173;
        }
        v_found = rt::method(&rt::g(n::G_IN_PROGRESS), "search", &[v_said.clone()], &[])?;
        return Ok(if rt::truthy(&v_found) { rt::method(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 77 /*  ,;:- */).clone()], &[])? } else { rt::k(K + 0 /*  */).clone() });
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_doing_in_hand: rt::Sig = rt::Sig { name: "_the_doing_in_hand", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The length ask written about the doing in progress, or "" when the line is not that ask.
///
/// "im cooking pasta" / "how long on the hob" is one question: what the pasta needs on the heat.
/// Written with the doing in it ("how long does it take to cooking pasta") it reaches the entry
/// that knows - dried pasta is 8 to 12 minutes - where the line on its own reaches the row about
/// pasta left out of the fridge. Only the shape is read here; whether the doing's entry then
/// answers it is the caller's question, and a place word ("on the hob") is dropped rather than
/// kept, because "cooking pasta on the hob" is what reaches the left-out row. The "to ... -ing"
/// is not English, and it is never shown to anybody: it is tested by which entry it reaches, and
/// it is the wording that takes both pasta (8 to 12 minutes) and rice (1 part to 1.5, 12
/// minutes) to the cooking rows.
pub fn the_duration_for_the_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_doing = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o175 = v_text.clone(); if rt::truthy(&o175) { o175 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 78 /*  .!?, */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(8))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_THE_LENGTH_FOR_IT), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LENGTH_NOT), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l177: for x176 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 30 /* [a-z']+ */).clone(), rt::lower(&v_said)?], &[])?)? {
        v_word = x176;
        if (rt::contains(&rt::g(n::G_MEASURE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_MEASURE_VERBS), &v_word)? || rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)?) {
            continue 'l177;
        }
        if (rt::contains(&rt::g(n::G_LENGTH_FILLERS), &v_word)? || rt::contains(&rt::g(n::G_PLACE_WORDS), &v_word)?) {
            continue 'l177;
        }
        if (rt::contains(&rt::g(n::G_PLACE_PREPOSITIONS), &v_word)? || rt::contains(&rt::g(n::G_PLACE_ARTICLES), &v_word)?) {
            continue 'l177;
        }
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_doing = self::_the_doing_in_hand(&[v_memory.clone()])?;
    if (!rt::truthy(&v_doing) || rt::gt(&V::int(rt::len(&rt::split(&v_doing)?)?), &V::Int(7))? || rt::truthy(&rt::method(&rt::g(n::G_JOURNEY), "match", &[v_doing.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&self::_the_place_belongs_to_the_doing(&[v_said.clone(), v_doing.clone(), v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::add(rt::k(K + 53 /* how long does it take to  */), &v_doing)?);
}
static SIG_the_duration_for_the_doing: rt::Sig = rt::Sig { name: "the_duration_for_the_doing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line's place is not the doing's place, so the doing cannot answer it.
///
/// The place is dropped from the written ask, which is safe only where the doing is the thing
/// that is done in it: "how long on the hob" after "im cooking pasta" is the pasta's time on the
/// heat. A place ask is written about whatever the doing in hand is, though, and the doing can be
/// something else entirely: after "im learning to drive", "how long in the oven" was written out
/// as "how long does it take to learning to drive" and the person asking about an oven was told
/// how many lessons it takes to pass a driving test.
///
/// The understanding engine reads the kind of thing a place is, and every knowledge domain
/// declares the kinds of thing it answers (`bot.knowledge.by_topic`), so an entry whose domain
/// does not answer the place's kind of thing is an answer to a different question: cooking is a
/// kind the pasta entry answers, so "on the hob" is the pasta's place, and a kitchen is not a
/// kind the driving entry answers.
///
/// The reading is of the place the line names, not of the line: the engine's `topic` for a length
/// ask carries the doing in hand along with the line ("how long does that take" after "im
/// planning to retrain as a plumber" reads `maths-and-numbers` here and `home-and-diy` in
/// another chat), so asking it which kind of thing the line is about refused a rewrite that is
/// right - the plumber's own length answer - on every chat whose doing scored a house or a DIY
/// topic (bronze-camera, #9963). A line that names no place of its own is not asking about one,
/// so nothing is refused. Where either reading is missing nothing is refused either, which
/// leaves the caller's own checks as they are.
pub fn _the_place_belongs_to_the_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_doing = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_place = V::Undef;
    let mut v_item = V::Undef;
    let mut v_domain = V::Undef;
    let mut v_kind = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "by_topic")?;
    let _ = rt::import_from(crate::understanding::ID, "understand")?;
    let _ = rt::import_from(crate::memory::topics::ID, "_entry")?;
    v_place = rt::str(&{ let o178 = rt::get(&{ let o180 = crate::understanding::understand(&[v_said.clone(), v_memory.clone()])?; if rt::truthy(&o180) { o180 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 79 /* subject */))?; if rt::truthy(&o178) { o178 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&v_place) {
        return Ok(V::Bool(false));
    }
    v_item = crate::memory::topics::_entry(&[rt::add(rt::k(K + 53 /* how long does it take to  */), &v_doing)?])?;
    if rt::is_none(&v_item) {
        return Ok(V::Bool(false));
    }
    v_domain = rt::str(&{ let o181 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 80 /* domain */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o181) { o181 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&v_domain) {
        return Ok(V::Bool(false));
    }
    v_kind = rt::str(&{ let o182 = rt::get(&{ let o184 = crate::understanding::understand(&[v_place.clone(), v_memory.clone()])?; if rt::truthy(&o184) { o184 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 81 /* topic */))?; if rt::truthy(&o182) { o182 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&v_kind) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(&rt::method(&crate::knowledge::by_topic(&[V::None])?, "get", &[v_domain.clone(), rt::k(K + 34).clone()], &[])?, &v_kind)?));
}
static SIG__the_place_belongs_to_the_doing: rt::Sig = rt::Sig { name: "_the_place_belongs_to_the_doing", params: &["said", "doing", "memory"], positional: 3, vararg: false, kwarg: false };

/// The question shape for a line that names only an aspect ("the cost"), or "".
pub fn _the_aspect_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_rest = V::Undef;
    let mut v_nouns = V::Undef;
    let mut v_shape = V::Undef;
    v_rest = V::list({ let mut l185: Vec<V> = Vec::new();
    for x186 in rt::iter(&v_low)? {
    let v_word = x186;
    if !!rt::contains(&rt::g(n::G_ASPECT_FILLERS), &v_word)? { continue; }
    l185.push(v_word.clone());
    }
l185 });
    if !rt::eq(&V::int(rt::len(&v_rest)?), &V::Int(1)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l188: for x187 in rt::iter(&rt::g(n::G_ASPECT_ASKS))? {
        let w189 = x187;
        let u189 = rt::unpack(&w189, 2)?;
        v_nouns = u189[0].clone();
        v_shape = u189[1].clone();
        if !rt::contains(&v_nouns, &rt::index(&v_rest, &V::Int(0))?)? {
            continue 'l188;
        }
        if (rt::contains(&v_shape, rt::k(K + 82 /* {thing} */))? && rt::truthy(&rt::method(&v_shape, "startswith", &[rt::k(K + 83 /* what do i feed */).clone()], &[])?) && !rt::contains(&rt::g(n::G_FED_THINGS), &v_thing)?) {
            continue 'l188;
        }
        return Ok(v_shape.clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_aspect_asked: rt::Sig = rt::Sig { name: "_the_aspect_asked", params: &["low", "thing"], positional: 2, vararg: false, kwarg: false };

/// The job the line before named, as a bare verb: "the hedge needs cutting back" -> "cut".
pub fn _the_job_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_found = V::Undef;
    v_turns = V::list({ let mut l190: Vec<V> = Vec::new();
    for x191 in rt::iter(&{ let o192 = rt::get(&{ let o194 = v_memory.clone(); if rt::truthy(&o194) { o194 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o192) { o192 } else { V::list(vec![]) } })? {
    let v_row = x191;
    if !rt::isa(&v_row, &[B::dict]) { continue; }
    l190.push(v_row.clone());
    }
l190 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o195 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 2 /* user */))?; if rt::truthy(&o195) { o195 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    'l197: for x196 in rt::iter(&rt::b(B::reversed, &[rt::b(B::re_findall, &[rt::k(K + 30 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?)? {
        v_word = x196;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::contains(&rt::g(n::G_NOT_THE_JOB), &v_word)?) {
            continue 'l197;
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 71 /* ing */).clone()], &[])?) || (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 84 /* ed */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?)) {
            v_stem = if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 71 /* ing */).clone()], &[])?) { rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)? } else { rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)? };
            if (rt::gt(&V::int(rt::len(&v_stem)?), &V::Int(3))? && rt::eq(&rt::index(&v_stem, &V::Int(-1))?, &rt::index(&v_stem, &V::Int(-2))?) && !rt::contains(rt::k(K + 85 /* lsz */), &rt::index(&v_stem, &V::Int(-1))?)?) {
                v_stem = rt::slice(&v_stem, &V::None, &V::Int(-1), &V::None)?;
            }
            if (rt::gt(&V::int(rt::len(&v_stem)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_NOT_THE_JOB), &v_stem)?) {
                return Ok(v_stem.clone());
            }
        }
    }
    v_found = rt::method(&rt::g(n::G_A_BARE_JOB), "search", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_found) && !rt::contains(&rt::g(n::G_NOT_THE_JOB), &rt::method(&v_found, "group", &[V::Int(1)], &[])?)?) {
        return Ok(rt::method(&v_found, "group", &[V::Int(1)], &[])?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_job_before: rt::Sig = rt::Sig { name: "_the_job_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The ask written out with the thing it points at, or "".
///
/// Only the ask that names nothing but a job and a word pointing back: "when is the best time to
/// do it", "what is the best day to plant them". The thing is the one the reading resolved the
/// pointing word to ("courgette plants"), so the line becomes the question about it. A line that
/// names a thing of its own ("when is the best time to plant tomatoes") is already that question
/// and is left alone, and so is one that points at nothing.
pub fn the_best_time_to_do_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_ref = V::Undef;
    let mut v_target = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said_target = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_job = V::Undef;
    let mut v_before = V::Undef;
    let mut v_head = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o198 = v_text.clone(); if rt::truthy(&o198) { o198 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 24 /*  .!? */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(14))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_BEST_TIME_TO_DO), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 30 /* [a-z']+ */).clone(), rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 86 /* rest */).clone()], &[])?)?], &[])?;
    if !{ let mut r199 = false;
    'g199: for x200 in rt::iter(&v_words)? {
    let v_word = x200;
    if rt::contains(&rt::g(n::G_POINTS_AT_A_THING), &v_word)? { r199 = true; break 'g199; }
    }
r199 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if { let mut r201 = false;
    'g201: for x202 in rt::iter(&v_words)? {
    let v_word = x202;
    if (!rt::contains(&rt::g(n::G_POINTS_AT_A_THING), &v_word)? && !rt::contains(&rt::g(n::G_A_VAGUE_JOB), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { r201 = true; break 'g201; }
    }
r201 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_ref = if rt::isa(&v_understood, &[B::dict]) { rt::get(&{ let o204 = v_understood.clone(); if rt::truthy(&o204) { o204 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 87 /* ref */))? } else { V::None };
    v_target = rt::k(K + 0 /*  */).clone();
    'l206: for x205 in rt::iter(rt::k(K + 88))? {
        v_word = x205;
        v_said_target = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o207 = rt::get(&{ let o209 = v_ref.clone(); if rt::truthy(&o209) { o209 } else { V::dict(rt::Dict::default()) } }, &v_word)?; if rt::truthy(&o207) { o207 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
        if (rt::truthy(&v_said_target) && !rt::contains(&rt::g(n::G_POINTS_AT_A_THING), &rt::lower(&v_said_target)?)?) {
            v_target = v_said_target.clone();
            break 'l206;
        }
    }
    if !rt::truthy(&v_target) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_rest = rt::method(&v_found, "group", &[rt::k(K + 86 /* rest */).clone()], &[])?;
    v_job = rt::b(B::re_match, &[rt::k(K + 89 /* (\\w+) */).clone(), v_rest.clone()], &[])?;
    if (rt::truthy(&v_job) && rt::contains(&rt::g(n::G_A_VAGUE_JOB), &rt::lower(&rt::method(&v_job, "group", &[V::Int(1)], &[])?)?)?) {
        v_before = self::_the_job_before(&[v_memory.clone()])?;
        if !rt::truthy(&v_before) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        if rt::truthy(&v_before) {
            v_rest = rt::strip(&rt::slice(&v_rest, &rt::method(&v_job, "end", &[], &[])?, &V::None, &V::None)?)?;
            v_rest = rt::b(B::re_sub, &[rt::k(K + 90 /* \\b(?:it|its|them|that|this|those|these|one|ones)\\b */).clone(), v_target.clone(), v_rest.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
            return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 91 /* when is the best time to  */), &v_before)?, rt::k(K + 3 /*   */))?, &v_rest)?);
        }
    }
    v_head = rt::slice(&v_said, &V::None, &rt::method(&v_found, "start", &[rt::k(K + 86 /* rest */).clone()], &[])?, &V::None)?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 90 /* \\b(?:it|its|them|that|this|those|these|one|ones)\\b */).clone(), v_target.clone(), v_rest.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
    return Ok(rt::add(&v_head, &v_rest)?);
}
static SIG_the_best_time_to_do_it: rt::Sig = rt::Sig { name: "the_best_time_to_do_it", params: &["text", "understood", "memory"], positional: 3, vararg: false, kwarg: false };

/// Whether a line is nothing but the asking, the measure and a bare doing, so it points back.
///
/// A line with a noun of its own says what it is about and is somebody else's job; these are the
/// words that leave it with nothing of its own ("how many times a week", "how often should i go").
pub fn _only_the_measure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    return Ok(V::Bool({ let mut r210 = true;
    'g210: for x211 in rt::iter(&rt::b(B::enumerate, &[v_low.clone()], &[])?)? {
    let u212 = rt::unpack(&x211, 2)?;
    let v_index = u212[0].clone();
    let v_word = u212[1].clone();
    if !(rt::contains(&rt::g(n::G_MEASURE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_LIGHT_DOING), &v_word)? || rt::contains(&rt::g(n::G_PLACE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_PLACE_PREPOSITIONS), &v_word)? || rt::contains(&rt::g(n::G_PLACE_ARTICLES), &v_word)? || (rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_low)?))? && rt::contains(&rt::g(n::G_PLACE_PAIRS), &V::tuple(vec![v_word.clone(), rt::index(&v_low, &rt::add(&v_index, &V::Int(1))?)?]))?)) { r210 = false; break 'g210; }
    }
r210 }));
}
static SIG__only_the_measure: rt::Sig = rt::Sig { name: "_only_the_measure", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The measure ask written about the subject of the chat, or "".
///
/// "how long should it be" and "how much would that cost" name nothing: they point back at what
/// the chat is on, and the entry matcher has only the topic's newest words to go on. Written with
/// the subject in, the same line reaches the entry that knows it - "how much would the dog cost",
/// "how long should the speech be". Only the shape is read here (a measure ask, a word pointing
/// back, and nothing else of its own); whether the line then reaches an entry is the caller's
/// question, and the caller uses the answer only where it beats the line on its own.
pub fn about_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    let mut v_timed = V::Undef;
    let mut v_said_the_thing = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_place = V::Undef;
    let mut v_faulty = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_progress = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_in_hand = V::Undef;
    let v_written = rt::cell(V::Undef);
    let mut v_doing = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o213 = v_text.clone(); if rt::truthy(&o213) { o213 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_said = rt::method(&v_said, "strip", &[rt::k(K + 24 /*  .!? */).clone()], &[])?;
    v_said = self::_without_and_at_the_start(&[v_said.clone()])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(12))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_low = V::list({ let mut l214: Vec<V> = Vec::new();
    for x215 in rt::iter(&rt::split(&v_said)?)? {
    let v_word = x215;
    l214.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 6 /* .,;:!? */).clone()], &[])?);
    }
l214 });
    v_timed = self::the_duration_for_the_doing(&[v_said.clone(), v_memory.clone()])?;
    if rt::truthy(&v_timed) {
        return Ok(v_timed.clone());
    }
    v_said_the_thing = self::subject_word(&[v_memory.clone()])?;
    v_asked = self::_the_aspect_asked(&[v_low.clone(), v_said_the_thing.clone()])?;
    if rt::truthy(&v_asked) {
        return Ok(if rt::truthy(&v_said_the_thing) { rt::method(&v_asked, "format", &[], &[("thing", v_said_the_thing.clone())])? } else { rt::k(K + 0 /*  */).clone() });
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_MEASURE_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_place = self::_the_place_phrase(&[v_low.clone()])?;
    if (!rt::truthy(&v_place) && !{ let mut r216 = false;
    'g216: for x217 in rt::iter(&v_low)? {
    let v_word = x217;
    if rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)? { r216 = true; break 'g216; }
    }
r216 } && !rt::truthy(&self::_only_the_measure(&[v_low.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_faulty = self::a_faulty_thing(&[v_memory.clone()])?;
    'l218: loop {
        if !(rt::truthy(&v_faulty) && rt::truthy(&v_low) && rt::contains(&rt::g(n::G__A_CONNECTIVE), &rt::index(&v_low, &V::Int(0))?)?) { break 'l218; }
        v_low = rt::slice(&v_low, &V::Int(1), &V::None, &V::None)?;
    }
    v_bare = V::Bool(!{ let mut r219 = false;
    'g219: for x220 in rt::iter(&v_low)? {
    let v_word = x220;
    if rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)? { r219 = true; break 'g219; }
    }
r219 });
    v_progress = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PROGRESS_ASK), "search", &[v_said.clone()], &[])?));
    'l222: for x221 in rt::iter(&rt::b(B::enumerate, &[v_low.clone()], &[])?)? {
        let w223 = x221;
        let u223 = rt::unpack(&w223, 2)?;
        v_index = u223[0].clone();
        v_word = u223[1].clone();
        if (rt::contains(&rt::g(n::G_MEASURE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)? || (rt::truthy(&v_bare) && rt::contains(&rt::g(n::G_LIGHT_DOING), &v_word)?)) {
            continue 'l222;
        }
        if rt::contains(&rt::g(n::G_PLACE_WORDS), &v_word)? {
            continue 'l222;
        }
        if (rt::truthy(&v_faulty) && rt::contains(&rt::g(n::G_MEASURE_VERBS), &v_word)?) {
            continue 'l222;
        }
        if (rt::truthy(&v_progress) && rt::contains(&rt::g(n::G_PROGRESS_WORDS), &v_word)?) {
            continue 'l222;
        }
        if (rt::contains(&rt::g(n::G_PLACE_PREPOSITIONS), &v_word)? || rt::contains(&rt::g(n::G_PLACE_ARTICLES), &v_word)?) {
            continue 'l222;
        }
        if (rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_low)?))? && rt::contains(&rt::g(n::G_PLACE_PAIRS), &V::tuple(vec![v_word.clone(), rt::index(&v_low, &rt::add(&v_index, &V::Int(1))?)?]))?) {
            continue 'l222;
        }
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said_the_thing = self::subject_word(&[v_memory.clone()])?;
    if rt::truthy(&v_place) {
        v_in_hand = { let o224 = self::_the_thing_in_hand(&[v_memory.clone(), v_said.clone()])?; if rt::truthy(&o224) { o224 } else { v_said_the_thing.clone() } };
        if !rt::truthy(&v_in_hand) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        return Ok(self::_about_the_thing_in_the_place(&[v_low.clone(), v_place.clone(), v_in_hand.clone(), v_said.clone(), v_memory.clone()])?);
    }
    if !rt::truthy(&v_said_the_thing) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&v_low) && rt::lt(&V::int(rt::len(&v_low)?), &V::int(rt::len(&rt::split(&v_said)?)?))?) {
        v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::slice(&rt::split(&v_said)?, &rt::neg(&V::int(rt::len(&v_low)?))?, &V::None, &V::None)?], &[])?;
    }
    if !{ let mut r225 = false;
    'g225: for x226 in rt::iter(&v_low)? {
    let v_word = x226;
    if rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)? { r225 = true; break 'g225; }
    }
r225 } {
        return Ok(rt::add(&rt::add(&v_said, rt::k(K + 3 /*   */))?, &v_said_the_thing)?);
    }
    v_written.set(rt::add(rt::k(K + 92 /* the  */), &v_said_the_thing)?);
    v_doing = if rt::truthy(&v_progress) { self::_the_doing(&[v_said_the_thing.clone(), v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if (rt::truthy(&v_doing) && !rt::truthy(&rt::method(&rt::g(n::G_A_HOW_GOOD), "search", &[v_said.clone()], &[])?) && rt::truthy(&self::a_figure_on_the_doing(&[v_memory.clone(), v_said_the_thing.clone()])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 93 /* \\bhow\\s+long\\b */).clone(), v_said.clone(), V::Int(2)], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&v_doing) || (rt::truthy(&v_progress) && rt::truthy(&rt::method(&rt::g(n::G_A_GERUND), "match", &[v_said_the_thing.clone()], &[])?))) {
        v_written.set({ let o227 = v_doing.clone(); if rt::truthy(&o227) { o227 } else { v_said_the_thing.clone() } });
    }
    return Ok(rt::b(B::re_sub, &[rt::k(K + 94 /* \\b(?:it|that|this|they|them|those|these|one|ones)\\b */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["found"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_written = v_written.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    Ok(rt::bound(&v_written.get(), "written")?)
}) }, v_said.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?);
}
static SIG_about_the_subject: rt::Sig = rt::Sig { name: "about_the_subject", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _without_and_at_the_start(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(rt::method(&rt::g(n::G__AND_AT_THE_START), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[("count", V::Int(1))])?);
}
static SIG__without_and_at_the_start: rt::Sig = rt::Sig { name: "_without_and_at_the_start", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn _the_forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_base = a[0].clone();
    let mut v_forms = V::Undef;
    v_forms = rt::set(vec![v_base.clone(), rt::add(&v_base, rt::k(K + 95 /* s */))?, rt::add(&v_base, rt::k(K + 71 /* ing */))?, rt::add(&v_base, rt::k(K + 84 /* ed */))?])?;
    if rt::contains(rt::k(K + 75 /* aeiou */), &rt::index(&v_base, &V::Int(-1))?)? {
        let _ = rt::method(&v_forms, "add", &[rt::add(&rt::slice(&v_base, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 71 /* ing */))?], &[])?;
    } else {
        if rt::truthy(&rt::method(&v_base, "endswith", &[rt::k(K + 96 /* y */).clone()], &[])?) {
            let z228 = rt::set(vec![rt::add(&rt::slice(&v_base, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 97 /* ies */))?, rt::add(&rt::slice(&v_base, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 98 /* ied */))?])?;
            rt::ior(&mut v_forms, &z228)?;
        } else {
            if !rt::contains(rt::k(K + 99 /* aeiouwxy */), &rt::index(&v_base, &V::Int(-1))?)? {
                let z229 = rt::set(vec![rt::add(&rt::add(&v_base, &rt::index(&v_base, &V::Int(-1))?)?, rt::k(K + 71 /* ing */))?, rt::add(&rt::add(&v_base, &rt::index(&v_base, &V::Int(-1))?)?, rt::k(K + 84 /* ed */))?])?;
                rt::ior(&mut v_forms, &z229)?;
            }
        }
    }
    return Ok(v_forms.clone());
}
static SIG__the_forms: rt::Sig = rt::Sig { name: "_the_forms", params: &["base"], positional: 1, vararg: false, kwarg: false };

/// The doing in the line, in its plain form ("reheating" -> "reheat"), or "".
pub fn _the_doing_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    'l232: for x230 in rt::iter(&rt::split(&rt::str(&{ let o231 = v_text.clone(); if rt::truthy(&o231) { o231 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
        v_word = x230;
        v_bare = rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 6 /* .,;:!? */).clone()], &[])?;
        if rt::contains(&rt::g(n::G_DOING_BASE), &v_bare)? {
            return Ok(rt::index(&rt::g(n::G_DOING_BASE), &v_bare)?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_doing_word: rt::Sig = rt::Sig { name: "_the_doing_word", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _a_doing_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&self::_the_doing_word(&[v_text.clone()])?)));
}
static SIG__a_doing_word: rt::Sig = rt::Sig { name: "_a_doing_word", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line before this one: what the person said, or the record the chat was left on.
pub fn _what_the_chat_is_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_this_line = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_was = V::Undef;
    let mut v_record = V::Undef;
    v_mine = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o233 = v_this_line.clone(); if rt::truthy(&o233) { o233 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    'l238: for x234 in rt::iter(&rt::b(B::reversed, &[{ let o235 = rt::get(&{ let o237 = v_memory.clone(); if rt::truthy(&o237) { o237 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o235) { o235 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x234;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l238;
        }
        v_was = rt::str(&{ let o239 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o239) { o239 } else { rt::k(K + 0 /*  */).clone() } });
        if (!rt::truthy(&rt::strip(&v_was)?) || rt::eq(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&v_was)?)?], &[])?, &v_mine)) {
            continue 'l238;
        }
        return Ok(v_was.clone());
    }
    v_record = rt::get(&{ let o241 = v_memory.clone(); if rt::truthy(&o241) { o241 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 81 /* topic */))?;
    if (rt::isa(&v_record, &[B::dict]) && rt::truthy(&rt::get(&v_record, rt::k(K + 100 /* text */))?)) {
        return Ok(rt::str(&rt::index(&v_record, rt::k(K + 100 /* text */))?));
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__what_the_chat_is_on: rt::Sig = rt::Sig { name: "_what_the_chat_is_on", params: &["memory", "this_line"], positional: 2, vararg: false, kwarg: false };

/// The thing the line before this one is about: "rice" out of "how do i cook rice".
pub fn _the_thing_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_this_line = a[1].clone();
    let mut v_was = V::Undef;
    let mut v_word = V::Undef;
    v_was = self::_what_the_chat_is_on(&[v_memory.clone(), v_this_line.clone()])?;
    'l245: for x242 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l243: Vec<V> = Vec::new();
    for x244 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 101 /* [^a-z']+ */).clone(), rt::lower(&v_was)?], &[])?)? {
    let v_part = x244;
    if !rt::truthy(&v_part) { continue; }
    l243.push(v_part.clone());
    }
l243 })], &[])?)? {
        v_word = x242;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G_MEASURE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_PLACE_WORDS), &v_word)?) {
            continue 'l245;
        }
        if (rt::contains(&rt::g(n::G_DOING), &v_word)? || rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)? || rt::contains(&rt::g(n::G_PLACE_PREPOSITIONS), &v_word)?) {
            continue 'l245;
        }
        return Ok(v_word.clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_thing_in_hand: rt::Sig = rt::Sig { name: "_the_thing_in_hand", params: &["memory", "this_line"], positional: 2, vararg: false, kwarg: false };

/// The place the line names with its preposition and article ("in the microwave"), or "".
pub fn _the_place_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_first = V::Undef;
    let mut v_start = V::Undef;
    'l247: for x246 in rt::iter(&rt::b(B::enumerate, &[v_low.clone()], &[])?)? {
        let w248 = x246;
        let u248 = rt::unpack(&w248, 2)?;
        v_index = u248[0].clone();
        v_word = u248[1].clone();
        if !rt::contains(&rt::g(n::G_PLACE_WORDS), &v_word)? {
            continue 'l247;
        }
        v_first = v_index.clone();
        if (rt::truthy(&v_index) && rt::contains(&rt::g(n::G_PLACE_PAIRS), &V::tuple(vec![rt::index(&v_low, &rt::sub(&v_index, &V::Int(1))?)?, v_word.clone()]))?) {
            v_first = rt::sub(&v_index, &V::Int(1))?;
        }
        v_start = v_first.clone();
        'l249: loop {
            if !(rt::truthy(&v_start) && (rt::contains(&rt::g(n::G_PLACE_PREPOSITIONS), &rt::index(&v_low, &rt::sub(&v_start, &V::Int(1))?)?)? || rt::contains(&rt::g(n::G_PLACE_ARTICLES), &rt::index(&v_low, &rt::sub(&v_start, &V::Int(1))?)?)?)) { break 'l249; }
            let z250 = V::Int(1);
            rt::isub(&mut v_start, &z250)?;
        }
        return Ok(rt::method(rt::k(K + 3 /*   */), "join", &[rt::slice(&v_low, &v_start, &rt::add(&v_index, &V::Int(1))?, &V::None)?], &[])?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_place_phrase: rt::Sig = rt::Sig { name: "_the_place_phrase", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The ask about the place, written about the thing it is done to, or "".
///
/// "how do i cook rice" then "how long in the microwave" is a question about the rice, in the
/// microwave. Read on its own words the place is the only thing the line names, so it reaches the
/// entry about the appliance and the person asking about their rice is told how long a microwave
/// lasts. Written about the thing - "how long does the rice take in the microwave" - it reaches the
/// entry that knows, and the answer is the ten minutes on full power they wanted.
pub fn _about_the_thing_in_the_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_place = a[1].clone();
    let mut v_said_the_thing = a[2].clone();
    let mut v_this_line = a[3].clone();
    let mut v_memory = a[4].clone();
    let mut v_doing = V::Undef;
    let mut v_measure = V::Undef;
    let mut v_word = V::Undef;
    let mut v_written = V::Undef;
    if rt::contains(&rt::g(n::G_PLACE_WORDS), &v_said_the_thing)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_doing = self::_the_doing_word(&[self::_what_the_chat_is_on(&[v_memory.clone(), v_this_line.clone()])?])?;
    if !rt::truthy(&v_doing) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_measure = V::list(vec![]);
    'l252: for x251 in rt::iter(&v_low)? {
        v_word = x251;
        if (rt::contains(&rt::g(n::G_PLACE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_PLACE_PREPOSITIONS), &v_word)? || rt::contains(&rt::g(n::G_PLACE_ARTICLES), &v_word)?) {
            break 'l252;
        }
        if rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)? {
            break 'l252;
        }
        let _ = rt::method(&v_measure, "append", &[v_word.clone()], &[])?;
    }
    if (!rt::truthy(&v_measure) || (!rt::contains(&v_measure, rt::k(K + 39 /* how */))? && !rt::contains(&v_measure, rt::k(K + 41 /* what */))?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::eq(&v_measure, &V::list(vec![rt::k(K + 39 /* how */).clone(), rt::k(K + 102 /* long */).clone()])) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_written = rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 53 /* how long does it take to  */), &v_doing)?, rt::k(K + 3 /*   */))?, &v_said_the_thing)?, rt::k(K + 3 /*   */))?, &v_place)?;
    if !rt::truthy(&self::_the_rewrite_earns_its_place(&[rt::method(rt::k(K + 3 /*   */), "join", &[v_low.clone()], &[])?, v_written.clone(), v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_written.clone());
}
static SIG__about_the_thing_in_the_place: rt::Sig = rt::Sig { name: "_about_the_thing_in_the_place", params: &["low", "place", "said_the_thing", "this_line", "memory"], positional: 5, vararg: false, kwarg: false };

/// Whether writing the thing into the place ask beats asking the place on its own.
///
/// The two asks have to reach different cards, and the card the thing finds must not be the one
/// that has just answered. "how long in the oven" after the roasting method reaches that method
/// again, and the person gets "Nothing separate for the oven - it is the same advice: 30 to 40
/// minutes" where today they get the figure itself. A card already on the screen is never worth
/// reaching a second time.
pub fn _the_rewrite_earns_its_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_alone = a[0].clone();
    let mut v_written = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_was = V::Undef;
    let mut v_became = V::Undef;
    let mut v_last = V::Undef;
    let _ = rt::import_from(crate::memory::topics::ID, "_entry")?;
    v_was = crate::memory::topics::_entry(&[v_alone.clone()])?;
    v_became = crate::memory::topics::_entry(&[v_written.clone()])?;
    if (rt::is_none(&v_was) || rt::is_none(&v_became) || rt::is(&v_became, &v_was)) {
        return Ok(V::Bool(false));
    }
    v_last = rt::get(&{ let o254 = v_memory.clone(); if rt::truthy(&o254) { o254 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 36 /* last_answer */))?;
    if (rt::isa(&v_last, &[B::dict]) && rt::truthy(&rt::get(&v_last, rt::k(K + 103 /* id */))?) && rt::eq(&rt::get(&v_last, rt::k(K + 103 /* id */))?, &rt::b(B::getattr_, &[v_became.clone(), rt::k(K + 103 /* id */).clone(), V::None], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__the_rewrite_earns_its_place: rt::Sig = rt::Sig { name: "_the_rewrite_earns_its_place", params: &["alone", "written", "memory"], positional: 3, vararg: false, kwarg: false };

/// The thing the last answer was about, in one word ("phone", "carpet"), or "".
///
/// `subject_word` reads the noun a measure ask is about, and it takes the last content word of the
/// topic phrase: after "my phone battery drains fast" it gives "fast", which is what the line
/// says about the phone rather than the phone. A report is about the thing the answer on the
/// screen was about, and that answer's own key words say it: the topic's words in the order the
/// person said them, kept where the answer is keyed on one. Words are compared by their opening,
/// because a key holds one form of a word ("drains") and the line another ("drain").
pub fn _thing_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_topic = V::Undef;
    let mut v_said = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_subject_keys = V::Undef;
    let mut v_found = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_only = V::Undef;
    v_topic = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 81 /* topic */))? } else { V::None };
    v_said = if rt::isa(&v_topic, &[B::dict]) { rt::get(&{ let o256 = v_topic.clone(); if rt::truthy(&o256) { o256 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 104 /* words */))? } else { V::None };
    if (!rt::isa(&v_said, &[B::list]) || !rt::truthy(&v_said)) {
        return Ok(self::subject_word(&[v_memory.clone()])?);
    }
    v_answer = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 36 /* last_answer */))? } else { V::None };
    v_keys = V::list({ let mut l257: Vec<V> = Vec::new();
    for x258 in rt::iter(&{ let o259 = rt::get(&{ let o261 = v_answer.clone(); if rt::truthy(&o261) { o261 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 105 /* keys */))?; if rt::truthy(&o259) { o259 } else { rt::k(K + 34).clone() } })? {
    let v_word = x258;
    l257.push(rt::lower(&rt::str(&v_word))?);
    }
l257 });
    v_subject_keys = self::_the_answers_own_subject(&[v_answer.clone()])?;
    v_found = V::list(vec![]);
    'l263: for x262 in rt::iter(&V::tuple(vec![v_subject_keys.clone(), v_keys.clone()]))? {
        v_wanted = x262;
        'l265: for x264 in rt::iter(&rt::b(B::reversed, &[v_said.clone()], &[])?)? {
            v_word = x264;
            v_bare = rt::method(&rt::lower(&rt::str(&v_word))?, "strip", &[rt::k(K + 6 /* .,;:!? */).clone()], &[])?;
            if (rt::lt(&V::int(rt::len(&v_bare)?), &V::Int(3))? || rt::contains(&rt::g(n::G_NOT_THE_THING), &v_bare)? || rt::contains(&rt::g(n::G_STATE_WORDS), &v_bare)?) {
                continue 'l265;
            }
            if rt::contains(&v_found, &v_bare)? {
                continue 'l265;
            }
            if rt::truthy(&self::_only_a_particle(&[v_bare.clone(), { let o266 = rt::get(&{ let o268 = v_topic.clone(); if rt::truthy(&o268) { o268 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 100 /* text */))?; if rt::truthy(&o266) { o266 } else { rt::k(K + 0 /*  */).clone() } }])?) {
                continue 'l265;
            }
            if { let mut r269 = false;
            'g269: for x270 in rt::iter(&v_wanted)? {
            let v_key = x270;
            if rt::eq(&rt::slice(&v_key, &V::None, &V::Int(4), &V::None)?, &rt::slice(&v_bare, &V::None, &V::Int(4), &V::None)?) { r269 = true; break 'g269; }
            }
r269 } {
                let _ = rt::method(&v_found, "append", &[v_bare.clone()], &[])?;
            }
        }
    }
    if !rt::truthy(&v_found) {
        v_only = self::subject_word(&[v_memory.clone()])?;
        return Ok(if rt::truthy(&v_only) { V::list(vec![v_only.clone()]) } else { V::list(vec![]) });
    }
    return Ok(v_found.clone());
}
static SIG__thing_in_hand: rt::Sig = rt::Sig { name: "_thing_in_hand", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when every time the text says the word, it is the particle of a phrasal verb.
///
/// "i keep waking up at 3am and cant get back to sleep" is about the sleep, and the "back" in it
/// follows "get". Read as the thing in hand it wrote "my back is been about three weeks now" for
/// the follow-up "its been about three weeks now", and the sore-back-for-a-week card answered a
/// line about sleep with a paragraph about a body nobody had mentioned. A word the person says as
/// a thing of its own ("my back is sore") is not touched: only a word that never appears without
/// a verb in front of it is left out.
pub fn _only_a_particle(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    let mut v_last = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o271 = v_text.clone(); if rt::truthy(&o271) { o271 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?, rt::k(K + 3 /*   */))?;
    v_found = rt::b(B::list, &[rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 23 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 23 /* \\b */))?, v_said.clone()], &[])?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    'l273: for x272 in rt::iter(&v_found)? {
        v_match = x272;
        v_before = rt::split(&rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?;
        if !rt::truthy(&v_before) {
            return Ok(V::Bool(false));
        }
        v_last = rt::method(&rt::index(&v_before, &V::Int(-1))?, "strip", &[rt::k(K + 106 /* .,;:!?() */).clone()], &[])?;
        if !(rt::contains(&rt::g(crate::understanding::kinds::n::G_VERBISH), &v_last)? || rt::contains(&rt::g(crate::understanding::kinds::n::G_VERB_FORMS), &v_last)? || rt::truthy(&rt::method(&v_last, "endswith", &[rt::k(K + 107).clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__only_a_particle: rt::Sig = rt::Sig { name: "_only_a_particle", params: &["word", "text"], positional: 2, vararg: false, kwarg: false };

/// The subject words of the entry the answer came from ("battery", "charge"), or ().
pub fn _the_answers_own_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_entry_id = V::Undef;
    let mut v_item = V::Undef;
    let mut v_first = V::Undef;
    let mut v_parts = V::Undef;
    v_entry_id = if rt::isa(&v_answer, &[B::dict]) { rt::get(&{ let o275 = v_answer.clone(); if rt::truthy(&o275) { o275 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 103 /* id */))? } else { rt::k(K + 0 /*  */).clone() };
    if !rt::truthy(&v_entry_id) {
        return Ok(rt::k(K + 34).clone());
    }
    let r276: Result<(), rt::Exc> = 't276: {
        let _ = rt::tr!('t276, rt::import_from(crate::knowledge::ID, "entries"));
        'l278: for x277 in rt::tr!('t276, rt::iter(&rt::tr!('t276, crate::knowledge::entries(&[])))) {
            v_item = x277;
            if (rt::eq(&rt::tr!('t276, rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 103 /* id */).clone(), rt::k(K + 0 /*  */).clone()], &[])), &v_entry_id) && rt::truthy(&rt::tr!('t276, rt::getattr(&v_item, "key")))) {
                v_first = rt::tr!('t276, rt::index(&rt::tr!('t276, rt::getattr(&v_item, "key")), &V::Int(0)));
                v_parts = if rt::isa(&v_first, &[B::tuple, B::list, B::frozenset, B::set]) { v_first.clone() } else { V::tuple(vec![v_first.clone()]) };
                return Ok(V::tuple({ let mut l279: Vec<V> = Vec::new();
                for x280 in rt::tr!('t276, rt::iter(&v_parts)) {
                let v_part = x280;
                if !rt::isa(&v_part, &[B::str]) { continue; }
                l279.push(rt::tr!('t276, rt::lower(&rt::str(&v_part))));
                }
l279 }));
            }
        }
        Ok(())
    };
    if let Err(e276) = r276 {
        {
            return Ok(rt::k(K + 34).clone());
        }
    }
    return Ok(rt::k(K + 34).clone());
}
static SIG__the_answers_own_subject: rt::Sig = rt::Sig { name: "_the_answers_own_subject", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The line with the thing in hand written in where it points back, and its neighbours.
///
/// "its on 4% and the charger is at work" is about the phone the chat is on, and the person is
/// telling the bot where it stands rather than asking anything. The line names its state, not its
/// subject, so the knowledge base cannot reach an answer; with the subject in it the same line
/// does. Empty unless three things hold, so a line that says what it is about is left alone:
///
/// - it points back ("it", "its", "they") rather than naming a subject;
/// - it reports something (a figure, a state word, or where the thing is);
/// - the chat is on a thing, and the line does not name that thing itself.
///
/// A line can hold more than one thing for the "it" to be ("red wine out of a carpet" is the
/// carpet when something still smells, and the wine when something has stained), and nothing here
/// can tell which the person means: the read is only a rewrite, and the caller takes the first
/// one that reaches an answer the conversation has not already had.
pub fn reported_states(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    let mut v_things = V::Undef;
    let mut v_reported = V::Undef;
    let mut v_reads = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_written = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o281 = v_text.clone(); if rt::truthy(&o281) { o281 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 24 /*  .!? */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(16))?) {
        return Ok(V::list(vec![]));
    }
    v_low = V::list({ let mut l282: Vec<V> = Vec::new();
    for x283 in rt::iter(&rt::split(&v_said)?)? {
    let v_word = x283;
    l282.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 106 /* .,;:!?() */).clone()], &[])?);
    }
l282 });
    if !{ let mut r284 = false;
    'g284: for x285 in rt::iter(&v_low)? {
    let v_word = x285;
    if rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)? { r284 = true; break 'g284; }
    }
r284 } {
        return Ok(V::list(vec![]));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ASKING), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MEASURE_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::list(vec![]));
    }
    v_things = self::_thing_in_hand(&[v_memory.clone()])?;
    if !rt::truthy(&v_things) {
        return Ok(V::list(vec![]));
    }
    v_reported = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PLACE), "search", &[v_said.clone()], &[])?) || rt::meets(&V::set({ let mut t286 = rt::Set::default();
    for x287 in rt::iter(&v_low)? {
    let v_word = x287;
    let y286 = v_word.clone();
    rt::set_put(&mut t286, y286)?;
    }
t286 }), &rt::g(n::G_STATE_WORDS))?));
    if !rt::truthy(&v_reported) {
        return Ok(V::list(vec![]));
    }
    v_reads = V::list(vec![]);
    'l289: for x288 in rt::iter(&v_things)? {
        v_thing = x288;
        if rt::contains(&v_low, &v_thing)? {
            continue 'l289;
        }
        v_written = rt::b(B::re_sub, &[rt::k(K + 108 /* \\b(?:its|it's)\\b */).clone(), rt::add(&rt::add(rt::k(K + 109 /* my  */), &v_thing)?, rt::k(K + 110 /*  is */))?, v_said.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
        v_written = rt::b(B::re_sub, &[rt::k(K + 111 /* \\b(?:it|they|them|their)\\b */).clone(), rt::add(rt::k(K + 109 /* my  */), &v_thing)?, v_written.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
        if !rt::contains(&v_reads, &v_written)? {
            let _ = rt::method(&v_reads, "append", &[v_written.clone()], &[])?;
        }
    }
    return Ok(v_reads.clone());
}
static SIG_reported_states: rt::Sig = rt::Sig { name: "reported_states", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The words the person used for the thing in hand, as they spelled them, best first.
///
/// `_thing_in_hand` hands back the topic's words, and a topic is kept as stems: the thing after
/// "im growing tomatoes in the greenhouse" is "tomatoe", which no entry is keyed on, and by the
/// time the practice is read the topic is the practice line itself ("feed every week"), which
/// names no thing at all. So the thing is read from the answer on the screen - its own subject
/// words first, then its keys - and the spelling is taken from the person's own earlier line, kept
/// only where it matches that thing by its opening. Words that are the practice rather than the
/// thing ("feed", "every", "week") are dropped: written in front of a practice, a verb reaches
/// whatever entry fits it ("growing feed every week" reached the houseplant-feed card).
pub fn _the_persons_own_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_answer = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_own = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_word = V::Undef;
    let mut v_found = V::Undef;
    let mut v_source = V::Undef;
    let mut v_key = V::Undef;
    v_answer = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 36 /* last_answer */))? } else { V::None };
    v_wanted = rt::b(B::list, &[self::_the_answers_own_subject(&[v_answer.clone()])?], &[])?;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o291 = v_memory.clone(); if rt::truthy(&o291) { o291 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))? } else { V::None };
    v_own = V::list(vec![]);
    'l294: for x292 in rt::iter(&rt::b(B::reversed, &[{ let o293 = v_turns.clone(); if rt::truthy(&o293) { o293 } else { rt::k(K + 34).clone() } }], &[])?)? {
        v_turn = x292;
        'l299: for x295 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 112 /* [^A-Za-z']+ */).clone(), rt::lower(&rt::str(&{ let o296 = rt::get(&{ let o298 = v_turn.clone(); if rt::truthy(&o298) { o298 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* user */))?; if rt::truthy(&o296) { o296 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
            v_word = x295;
            if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && !rt::contains(&v_own, &v_word)?) {
                let _ = rt::method(&v_own, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    v_found = V::list(vec![]);
    'l303: for x300 in rt::iter(&V::tuple(vec![v_wanted.clone(), V::list({ let mut l301: Vec<V> = Vec::new();
    for x302 in rt::iter(&self::_thing_in_hand(&[v_memory.clone()])?)? {
    let v_word = x302;
    l301.push(rt::lower(&rt::str(&v_word))?);
    }
l301 })]))? {
        v_source = x300;
        'l305: for x304 in rt::iter(&v_source)? {
            v_key = x304;
            'l307: for x306 in rt::iter(&v_own)? {
                v_word = x306;
                if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::contains(&v_found, &v_word)? || rt::contains(&rt::g(n::G__NOT_THE_PRACTICE), &v_word)?) {
                    continue 'l307;
                }
                if (rt::contains(&rt::g(n::G_NOT_THE_THING), &v_word)? || rt::contains(&rt::g(n::G_MEASURE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_STATE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_WHERE_IT_STANDS), &v_word)?) {
                    continue 'l307;
                }
                if rt::eq(&rt::slice(&v_key, &V::None, &V::Int(4), &V::None)?, &rt::slice(&v_word, &V::None, &V::Int(4), &V::None)?) {
                    let _ = rt::method(&v_found, "append", &[v_word.clone()], &[])?;
                }
            }
        }
        if rt::truthy(&v_found) {
            break 'l303;
        }
    }
    if rt::truthy(&v_found) {
        return Ok(v_found.clone());
    }
    return Ok(V::list({ let mut l308: Vec<V> = Vec::new();
    for x309 in rt::iter(&self::_thing_in_hand(&[v_memory.clone()])?)? {
    let v_word = x309;
    if !(rt::gt(&V::int(rt::len(&rt::str(&v_word))?), &V::Int(3))? && !rt::contains(&rt::g(n::G__NOT_THE_PRACTICE), &rt::lower(&rt::str(&v_word))?)? && !rt::contains(&rt::g(n::G_WHERE_IT_STANDS), &rt::lower(&rt::str(&v_word))?)?) { continue; }
    l308.push(rt::lower(&rt::str(&v_word))?);
    }
l308 }));
}
static SIG__the_persons_own_words: rt::Sig = rt::Sig { name: "_the_persons_own_words", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line rewritten with the subject of the chat in front of it: ["pension im 34 ..."].
///
/// Empty unless four things hold, so a line that says what it is about is left alone:
///
/// - it is short and asks nothing ("how long will it take" is the ask readers' line);
/// - it states a fact rather than a feeling: it opens on the person ("im ...", "we ...", "my
///   ...") or on a preposition ("for a ...", "with ..."), or it says a figure;
/// - the chat is on a subject, and the line does not name that subject itself;
/// - the subject is a thing the knowledge base keeps an entry about, which is the caller's
///   question: the read is only a rewrite.
///
/// The subject goes in front ("pension im 34 and self employed") because the entry is keyed on
/// the subject and the fact, in that order of importance, and the line's own wording is kept:
/// the person's words are what the entry for that pairing is keyed on.
pub fn stated_about_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    let mut v_named = V::Undef;
    let mut v_reads = V::Undef;
    let mut v_word = V::Undef;
    let mut v_written = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o310 = v_text.clone(); if rt::truthy(&o310) { o310 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 24 /*  .!? */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_FACT_MOST_WORDS))?) {
        return Ok(V::list(vec![]));
    }
    if (rt::contains(&rt::str(&{ let o311 = v_text.clone(); if rt::truthy(&o311) { o311 } else { rt::k(K + 0 /*  */).clone() } }), rt::k(K + 64 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_ASKING), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MEASURE_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::list(vec![]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CHOICE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::list(vec![]));
    }
    if rt::truthy(&self::_a_place_of_its_own(&[v_memory.clone()])?) {
        return Ok(V::list(vec![]));
    }
    v_low = V::list({ let mut l312: Vec<V> = Vec::new();
    for x313 in rt::iter(&rt::split(&v_said)?)? {
    let v_word = x313;
    l312.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 106 /* .,;:!?() */).clone()], &[])?);
    }
l312 });
    if !(rt::truthy(&rt::method(&rt::g(n::G_PERSON_OPEN), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FACT_OPEN), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::list(vec![]));
    }
    v_named = V::list({ let mut l314: Vec<V> = Vec::new();
    for x315 in rt::iter(&v_low)? {
    let v_word = x315;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_TIMES_ONLY), &v_word)? && !rt::contains(&rt::g(n::G_FACT_FILLER), &v_word)?) { continue; }
    l314.push(v_word.clone());
    }
l314 });
    if !rt::truthy(&v_named) {
        return Ok(V::list(vec![]));
    }
    if { let mut r316 = true;
    'g316: for x317 in rt::iter(&v_named)? {
    let v_word = x317;
    if !(rt::contains(&rt::g(n::G_PEOPLE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_COUNT_WORDS), &v_word)?) { r316 = false; break 'g316; }
    }
r316 } {
        return Ok(V::list(vec![]));
    }
    v_reads = V::list(vec![]);
    'l319: for x318 in rt::iter(&self::subject_words(&[v_memory.clone(), v_text.clone()])?)? {
        v_word = x318;
        if rt::contains(&v_low, &v_word)? {
            continue 'l319;
        }
        v_written = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::add(&rt::add(&v_word, rt::k(K + 3 /*   */))?, &v_said)?)?], &[])?;
        if !rt::contains(&v_reads, &v_written)? {
            let _ = rt::method(&v_reads, "append", &[v_written.clone()], &[])?;
        }
    }
    return Ok(v_reads.clone());
}
static SIG_stated_about_the_person: rt::Sig = rt::Sig { name: "stated_about_the_person", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the reading found a place named in this line.
pub fn _a_place_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_found = V::Undef;
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    if !rt::isa(&v_read, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    'l322: for x320 in rt::iter(&{ let o321 = rt::get(&v_read, rt::k(K + 113 /* entities */))?; if rt::truthy(&o321) { o321 } else { rt::k(K + 34).clone() } })? {
        v_found = x320;
        if (rt::isa(&v_found, &[B::dict]) && rt::eq_str(&rt::get(&v_found, rt::k(K + 115 /* type */))?, "place")) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_place_of_its_own: rt::Sig = rt::Sig { name: "_a_place_of_its_own", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The nouns the chat is on, best first: ["boiler"], ["pension"], ["cat", "mat"].
///
/// `the_subject` is the phrase the conversation is about, which on a statement is the sentence
/// itself ("my boiler is banging"). On a line the store has already noted as the topic ("usually
/// in the morning" after a boiler) that phrase is this very line, so the subject before it is
/// read instead: `the_carried_topic` is the record of what the chat was on before this line.
/// The words a knowledge entry is keyed on are the nouns in it, so the verbs ("banging",
/// "weeing"), the pointing words and the words that say nothing ("my", "is") are dropped, and
/// what is left is tried in the order the chat said it.
pub fn subject_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_was = V::Undef;
    let mut v_record = V::Undef;
    let mut v_said = V::Undef;
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    let _ = rt::import_from(crate::understanding::ID, "kinds")?;
    v_was = rt::k(K + 0 /*  */).clone();
    if rt::truthy(&v_text) {
        v_record = crate::memory::topics::carried_topic(&[v_memory.clone(), v_text.clone()])?;
        v_was = if rt::isa(&v_record, &[B::dict]) { rt::str(&{ let o323 = rt::get(&{ let o325 = v_record.clone(); if rt::truthy(&o325) { o325 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 100 /* text */))?; if rt::truthy(&o323) { o323 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
    }
    v_said = rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o327 = v_was.clone(); if rt::truthy(&o327) { o327 } else { { let o326 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o326) { o326 } else { rt::k(K + 0 /*  */).clone() } } } }))?], &[])?)?;
    v_out = V::list(vec![]);
    'l329: for x328 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 116 /* [^a-z0-9]+ */).clone(), v_said.clone()], &[])?)? {
        v_word = x328;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&v_out, &v_word)?) {
            continue 'l329;
        }
        if (rt::contains(&rt::g(n::G_NOT_THE_THING), &v_word)? || rt::contains(&rt::g(n::G_MEASURE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_STATE_WORDS), &v_word)?) {
            continue 'l329;
        }
        if rt::contains(&rt::g(n::G__NOT_A_PRONOUN), &v_word)? {
            continue 'l329;
        }
        if (rt::contains(&rt::g(crate::understanding::kinds::n::G_VERBISH), &v_word)? || rt::contains(&rt::g(crate::understanding::kinds::n::G_VERB_FORMS), &v_word)? || rt::contains(&rt::g(n::G_NOT_THE_SUBJECT), &v_word)?) {
            continue 'l329;
        }
        let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
    }
    return Ok(rt::slice(&v_out, &V::None, &V::Int(4), &V::None)?);
}
static SIG_subject_words: rt::Sig = rt::Sig { name: "subject_words", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The line rewritten with the thing in hand in front of it: ["tomatoes feed every week"].
///
/// One read only, for the best word for the thing. Every word that might be the thing also
/// reaches entries of its own, and a second read is a second chance to reach a word-mate:
/// "chillies feed weekly" was answered from "growing feed weekly", because the houseplant-feed
/// card is keyed on "growing" and "feed" and says nothing about chillies. The first word is the
/// one the answer on the screen is about, so it is the only one written in.
///
/// Empty unless four things hold, so a line that says what it is about is left alone:
///
/// - it names a practice (a care verb) and how often, and is short;
/// - it points back ("them", "it") or says nothing else that names an object;
/// - it names no one of its own ("i feed the kids every day" is about the kids);
/// - the chat is on a thing, and the line does not name that thing itself.
///
/// The rewrite puts the thing first ("tomatoes feed every week") rather than in the subject's
/// place ("i feed my tomatoes every week"), because "feed" with "my" in front of the object
/// reads as meals for the household and the meal-plan entry takes it. Which of the reads answers
/// is the caller's question, and the caller's guard.
pub fn care_reports(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_word = V::Undef;
    let mut v_things = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o330 = v_text.clone(); if rt::truthy(&o330) { o330 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 24 /*  .!? */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(12))?) {
        return Ok(V::list(vec![]));
    }
    v_low = V::list({ let mut l331: Vec<V> = Vec::new();
    for x332 in rt::iter(&rt::split(&v_said)?)? {
    let v_word = x332;
    l331.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 106 /* .,;:!?() */).clone()], &[])?);
    }
l331 });
    if !{ let mut r333 = false;
    'g333: for x334 in rt::iter(&v_low)? {
    let v_word = x334;
    if rt::contains(&rt::g(n::G_CARE_VERBS), &v_word)? { r333 = true; break 'g333; }
    }
r333 } {
        return Ok(V::list(vec![]));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_HOW_OFTEN), "search", &[v_said.clone()], &[])?) {
        return Ok(V::list(vec![]));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ASKING), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MEASURE_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::list(vec![]));
    }
    if { let mut r335 = false;
    'g335: for x336 in rt::iter(&v_low)? {
    let v_word = x336;
    if rt::contains(&rt::g(n::G_CARE_NOT_THE_THING), &v_word)? { r335 = true; break 'g335; }
    }
r335 } {
        return Ok(V::list(vec![]));
    }
    v_rest = rt::b(B::re_sub, &[rt::k(K + 117 /* ^\\s*(?:i|we|im|i'm|ive|i've)\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), v_said.clone()], &[("flags", V::Int(2))])?;
    'l338: for x337 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_POINTS_BACK)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_word = x337;
        v_rest = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 23 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 23 /* \\b */))?, rt::k(K + 0 /*  */).clone(), v_rest.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
    }
    v_rest = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&v_rest)?], &[])?;
    if !rt::truthy(&v_rest) {
        return Ok(V::list(vec![]));
    }
    v_things = self::_the_persons_own_words(&[v_memory.clone()])?;
    if (!rt::truthy(&v_things) || rt::contains(&v_low, &rt::index(&v_things, &V::Int(0))?)?) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list(vec![rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::add(&rt::add(&rt::index(&v_things, &V::Int(0))?, rt::k(K + 3 /*   */))?, &v_rest)?)?], &[])?]));
}
static SIG_care_reports: rt::Sig = rt::Sig { name: "care_reports", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the chat is on a thing that has stopped working, not on a plan about one.
///
/// "my boiler is broken" / "how long will it take" is a question about the repair, and the entry
/// that knows the answer is filed under the boiler *and* the repair, so a measure ask carrying the
/// thing alone reaches nothing. Only the line's own words decide: a fault said of the thing, with
/// nothing being planned about it ("im thinking of getting a new boiler" is a plan, and the price
/// of a new one is what that person wants).
pub fn a_faulty_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o339 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o339) { o339 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_the_answer_gave_a_time(&[v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r340 = false;
    'g340: for x341 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 118 /* [^a-z]+ */).clone(), v_said.clone()], &[])?)? {
    let v_word = x341;
    if rt::contains(&rt::g(n::G_A_FAULT), &v_word)? { r340 = true; break 'g340; }
    }
r340 }));
}
static SIG_a_faulty_thing: rt::Sig = rt::Sig { name: "a_faulty_thing", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the reply just before this line said how long something takes.
pub fn _the_answer_gave_a_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = { let o342 = rt::get(&{ let o344 = v_memory.clone(); if rt::truthy(&o344) { o344 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o342) { o342 } else { V::list(vec![]) } };
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_TIME_IN_A_REPLY), "search", &[rt::str(&{ let o345 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 19 /* bot */))?; if rt::truthy(&o345) { o345 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__the_answer_gave_a_time: rt::Sig = rt::Sig { name: "_the_answer_gave_a_time", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The phrase naming the thing the chat is on, without the words for how it is, or "".
///
/// "my washing machine has stopped" is on the subject "washing machine stopped", and the thing is
/// the washing machine. A measure ask written with one word of it ("how long will the machine
/// take") reaches the row about how long machines last, where the phrase reaches the row filed for
/// the washing machine's repair: an entry keyed on a phrase is only reachable with the phrase.
pub fn the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    v_said = rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o346 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o346) { o346 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_kept = V::list({ let mut l347: Vec<V> = Vec::new();
    for x348 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 116 /* [^a-z0-9]+ */).clone(), v_said.clone()], &[])?)? {
    let v_word = x348;
    if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_A_FAULT), &v_word)? && !rt::contains(&rt::g(n::G_NOT_THE_THING), &v_word)? && !rt::contains(&rt::g(n::G_MEASURE_WORDS), &v_word)? && !rt::contains(rt::k(K + 119), &v_word)?) { continue; }
    l347.push(v_word.clone());
    }
l347 });
    return Ok(rt::method(rt::k(K + 3 /*   */), "join", &[rt::slice(&v_kept, &V::None, &V::Int(4), &V::None)?], &[])?);
}
static SIG_the_thing: rt::Sig = rt::Sig { name: "the_thing", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The thing the chat is on, in one word ("speech", "dog"), or "".
///
/// `topics.subject` is the phrase the conversation is about ("worried speech", "getting a dog"),
/// and the noun in it is the last content word that is not a feeling and not the verb of getting
/// it. The thing is what a measure ask is asked about, so the noun is what is needed, not the
/// phrase.
pub fn subject_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_newest = V::Undef;
    let mut v_own = V::Undef;
    let mut v_before = V::Undef;
    v_said = rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o349 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o349) { o349 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?;
    v_found = self::_the_noun_in(&[v_said.clone()])?;
    if (rt::truthy(&v_found) && { let mut r350 = true;
    'g350: for x351 in rt::iter(&v_found)? {
    let v_word = x351;
    if !rt::contains(&rt::g(n::G_A_GETTING), &v_word)? { r350 = false; break 'g350; }
    }
r350 }) {
        v_newest = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o353 = v_memory.clone(); if rt::truthy(&o353) { o353 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 81 /* topic */))? } else { V::None };
        v_own = if rt::isa(&v_newest, &[B::dict]) { rt::str(&{ let o354 = rt::get(&{ let o356 = v_newest.clone(); if rt::truthy(&o356) { o356 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 100 /* text */))?; if rt::truthy(&o354) { o354 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
        v_found = self::_the_noun_in(&[rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&v_own)?], &[])?)?])?;
    }
    if (rt::truthy(&v_found) && rt::contains(&rt::g(n::G_PLACE_WORDS), &rt::index(&v_found, &V::Int(-1))?)?) {
        v_before = self::_the_record_before(&[v_memory.clone()])?;
        if rt::truthy(&v_before) {
            v_found = { let o357 = self::_the_noun_in(&[rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o358 = rt::get(&v_before, rt::k(K + 100 /* text */))?; if rt::truthy(&o358) { o358 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?])?; if rt::truthy(&o357) { o357 } else { v_found.clone() } };
        }
    }
    return Ok(if rt::truthy(&v_found) { rt::index(&v_found, &V::Int(-1))? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG_subject_word: rt::Sig = rt::Sig { name: "subject_word", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _the_noun_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if !rt::truthy(&v_said) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list({ let mut l359: Vec<V> = Vec::new();
    for x360 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 118 /* [^a-z]+ */).clone(), v_said.clone()], &[])?)? {
    let v_word = x360;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_NOT_THE_THING), &v_word)? && !rt::contains(&rt::g(n::G_MEASURE_WORDS), &v_word)? && !rt::contains(&rt::g(n::G_A_FAULT), &v_word)? && !rt::contains(rt::k(K + 120), &v_word)?) { continue; }
    l359.push(v_word.clone());
    }
l359 }));
}
static SIG__the_noun_in: rt::Sig = rt::Sig { name: "_the_noun_in", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The record the chat was on before the newest one, while it is the same conversation.
pub fn _the_record_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_records = V::Undef;
    let mut v_newest = V::Undef;
    let mut v_now = V::Undef;
    let mut v_record = V::Undef;
    v_records = V::list({ let mut l361: Vec<V> = Vec::new();
    for x362 in rt::iter(&{ let o363 = rt::get(&{ let o365 = v_memory.clone(); if rt::truthy(&o365) { o365 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 121 /* topics */))?; if rt::truthy(&o363) { o363 } else { V::list(vec![]) } })? {
    let v_record = x362;
    if !(rt::isa(&v_record, &[B::dict]) && rt::truthy(&rt::get(&v_record, rt::k(K + 100 /* text */))?)) { continue; }
    l361.push(v_record.clone());
    }
l361 });
    v_newest = rt::get(&{ let o367 = v_memory.clone(); if rt::truthy(&o367) { o367 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 81 /* topic */))?;
    v_now = rt::str(&{ let o368 = rt::get(&{ let o370 = v_newest.clone(); if rt::truthy(&o370) { o370 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 100 /* text */))?; if rt::truthy(&o368) { o368 } else { rt::k(K + 0 /*  */).clone() } });
    'l372: for x371 in rt::iter(&rt::b(B::reversed, &[v_records.clone()], &[])?)? {
        v_record = x371;
        if !rt::eq(&rt::str(&{ let o373 = rt::get(&v_record, rt::k(K + 100 /* text */))?; if rt::truthy(&o373) { o373 } else { rt::k(K + 0 /*  */).clone() } }), &v_now) {
            return Ok(v_record.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_record_before: rt::Sig = rt::Sig { name: "_the_record_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The thing the line just before the ask said they need, or "".
///
/// "my car failed its mot" / "it needs a new spring" / "how much would that cost" is a question
/// about the spring: the subject the chat opened with is the MOT, and the price of the test is not
/// what is being asked. An English line puts the thing it is about at its end, so the last word of
/// the line before the ask is the newer thing, when it is a noun of its own and not what the
/// subject is for ("it would be for the kids" leaves the subject standing).
pub fn a_newer_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_tail = V::Undef;
    v_turns = V::list({ let mut l374: Vec<V> = Vec::new();
    for x375 in rt::iter(&{ let o376 = rt::get(&{ let o378 = v_memory.clone(); if rt::truthy(&o378) { o378 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o376) { o376 } else { V::list(vec![]) } })? {
    let v_turn = x375;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l374.push(v_turn.clone());
    }
l374 });
    if (!rt::truthy(&v_turns) || !rt::truthy(&v_word)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_last = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o379 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 2 /* user */))?; if rt::truthy(&o379) { o379 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 24 /*  .!? */).clone()], &[])?;
    if (!rt::truthy(&v_last) || rt::truthy(&rt::method(&rt::g(n::G_A_PURPOSE), "search", &[v_last.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_tail = rt::method(&rt::index(&rt::split(&v_last)?, &V::Int(-1))?, "strip", &[rt::k(K + 6 /* .,;:!? */).clone()], &[])?;
    if (rt::lt(&V::int(rt::len(&v_tail)?), &V::Int(4))? || rt::contains(&rt::g(n::G_VERBS), &v_tail)? || rt::contains(&rt::g(n::G_NOT_A_THING_END), &v_tail)? || rt::contains(&rt::g(n::G_POINTS_BACK), &v_tail)? || rt::contains(&rt::g(n::G_A_FAULT), &v_tail)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_ASPECT_NOUNS), &v_tail)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::eq(&v_tail, &v_word) || rt::contains(&v_tail, &v_word)? || rt::contains(&v_word, &v_tail)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_tail.clone());
}
static SIG_a_newer_thing: rt::Sig = rt::Sig { name: "a_newer_thing", params: &["memory", "word"], positional: 2, vararg: false, kwarg: false };

/// The place the chat is going to, in the person's own spelling, or "".
pub fn _the_trip_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_known = V::Undef;
    let mut v_places = V::Undef;
    let mut v_place = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_named_at = V::Undef;
    let mut v_index = V::Undef;
    let mut v_line = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_card = V::Undef;
    let mut v_card_at = V::Undef;
    v_known = rt::get(&{ let o381 = v_memory.clone(); if rt::truthy(&o381) { o381 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* user */))?;
    if !rt::isa(&v_known, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_places = V::list({ let mut l382: Vec<V> = Vec::new();
    for x383 in rt::iter(&{ let o384 = rt::get(&v_known, rt::k(K + 122 /* places */))?; if rt::truthy(&o384) { o384 } else { V::list(vec![]) } })? {
    let v_place = x383;
    if !rt::truthy(&rt::strip(&rt::str(&v_place))?) { continue; }
    l382.push(rt::strip(&rt::str(&v_place))?);
    }
l382 });
    if !rt::truthy(&v_places) {
        return Ok(self::_the_place_the_bot_just_named(&[v_memory.clone()])?);
    }
    v_place = rt::index(&v_places, &V::Int(-1))?;
    v_said = rt::lower(&v_place)?;
    v_turns = V::list({ let mut l385: Vec<V> = Vec::new();
    for x386 in rt::iter(&{ let o387 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o387) { o387 } else { V::list(vec![]) } })? {
    let v_turn = x386;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l385.push(v_turn.clone());
    }
l385 });
    v_named_at = V::Int(-1);
    'l389: for x388 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x388;
        v_line = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o390 = rt::get(&rt::index(&v_turns, &v_index)?, rt::k(K + 2 /* user */))?; if rt::truthy(&o390) { o390 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 123 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_said.clone()], &[])?)?, rt::k(K + 124 /* (?![a-z]) */))?, v_line.clone()], &[])?) {
            continue 'l389;
        }
        if !rt::truthy(&rt::method(&rt::g(n::G__GOING_AWAY), "search", &[v_line.clone()], &[])?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        v_named_at = v_index.clone();
        break 'l389;
    }
    if rt::lt(&v_named_at, &V::Int(0))? {
        v_plan = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o391 = rt::get(&v_known, rt::k(K + 125 /* plan */))?; if rt::truthy(&o391) { o391 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if !(rt::contains(&v_plan, &v_said)? && rt::truthy(&rt::method(&rt::g(n::G__GOING_AWAY), "search", &[v_plan.clone()], &[])?)) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    let w392 = self::_the_opening_place_at(&[v_memory.clone()])?;
    let u392 = rt::unpack(&w392, 2)?;
    v_card = u392[0].clone();
    v_card_at = u392[1].clone();
    if (rt::truthy(&v_card) && rt::gt(&v_card_at, &v_named_at)?) {
        return Ok(v_card.clone());
    }
    return Ok(v_place.clone());
}
static SIG__the_trip_place: rt::Sig = rt::Sig { name: "_the_trip_place", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The place a card on the screen opens on, or "".
///
/// A card about one place says so in its first words: "In Lisbon: Alfama on foot...", "In Rome
/// the cheap meal is pizza al taglio...". That is the bot naming the place the whole answer is
/// about, which is as good as the person naming it for reading the next line.
pub fn _the_opening_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(rt::index(&self::_the_opening_place_at(&[v_memory.clone()])?, &V::Int(0))?);
}
static SIG__the_opening_place: rt::Sig = rt::Sig { name: "_the_opening_place", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// (the place a card on the screen opens on, the turn it came on), or ("", -1).
pub fn _the_opening_place_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_back = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_place = V::Undef;
    v_turns = rt::get(&{ let o394 = v_memory.clone(); if rt::truthy(&o394) { o394 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 126).clone());
    }
    'l396: for x395 in rt::iter(&rt::b(B::enumerate, &[rt::b(B::reversed, &[v_turns.clone()], &[])?], &[])?)? {
        let w397 = x395;
        let u397 = rt::unpack(&w397, 2)?;
        v_back = u397[0].clone();
        v_turn = u397[1].clone();
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l396;
        }
        v_opening = rt::b(B::re_match, &[rt::k(K + 127 /* \\s*in\\s+(.{2,40}?)(?=[,:.!?]|\\s(?:the|a|an|is|it|you|we)\\b) */).clone(), rt::str(&{ let o398 = rt::get(&v_turn, rt::k(K + 19 /* bot */))?; if rt::truthy(&o398) { o398 } else { rt::k(K + 0 /*  */).clone() } }), V::Int(2)], &[])?;
        if !rt::truthy(&v_opening) {
            continue 'l396;
        }
        v_place = rt::strip(&rt::method(&v_opening, "group", &[V::Int(1)], &[])?)?;
        if rt::contains(&rt::g(n::G__A_TIME_WORD), &rt::lower(&v_place)?)? {
            continue 'l396;
        }
        if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 128 /* (?i)(?:the|a|an|your|my|his|her|their|our|this|that)\\b */).clone(), v_place.clone()], &[])?) {
            continue 'l396;
        }
        if !rt::truthy(&rt::method(&rt::slice(&v_place, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) {
            continue 'l396;
        }
        return Ok(V::tuple(vec![v_place.clone(), rt::sub(&rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, &v_back)?]));
    }
    return Ok(rt::k(K + 126).clone());
}
static SIG__the_opening_place_at: rt::Sig = rt::Sig { name: "_the_opening_place_at", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The place on the card the bot just gave, when no line in the chat named one.
///
/// "tell me about lisbon" names no trip - there is no going, no week, no booking - so the store
/// files no place and the food-and-cost follow-ups after the card lost the city: "and the food
/// like there" / "is it expensive" got the household shopping plan. The card itself says which
/// city the chat is on. A line that puts the person at home keeps this out: "i live in rome"
/// followed by "is it expensive" is not a holiday, and the card is what answers "what's it like
/// there" anyway.
pub fn _the_place_the_bot_just_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_place = V::Undef;
    let mut v_turn = V::Undef;
    v_place = self::_the_opening_place(&[v_memory.clone()])?;
    if !rt::truthy(&v_place) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l403: for x399 in rt::iter(&{ let o400 = rt::get(&{ let o402 = v_memory.clone(); if rt::truthy(&o402) { o402 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o400) { o400 } else { V::list(vec![]) } })? {
        v_turn = x399;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::method(&rt::g(n::G__LIVING_THERE), "search", &[rt::str(&{ let o404 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o404) { o404 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    return Ok(v_place.clone());
}
static SIG__the_place_the_bot_just_named: rt::Sig = rt::Sig { name: "_the_place_the_bot_just_named", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line as the question it asks about the place the chat is on, or "".
///
/// See A_TRIP_PART: "and where should i eat" after a trip to Rome is "where should i eat in
/// rome", and the card filed for that question is the one that answers it.
pub fn a_part_of_the_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_place = V::Undef;
    let mut v_said = V::Undef;
    let mut v_part = V::Undef;
    let mut v_words = V::Undef;
    let mut v_earliest = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_found = V::Undef;
    let mut v_at = V::Undef;
    let mut v_matched = V::Undef;
    let mut v_word = V::Undef;
    v_place = self::_the_trip_place(&[v_memory.clone()])?;
    if !rt::truthy(&v_place) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o405 = v_text.clone(); if rt::truthy(&o405) { o405 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 24 /*  .!? */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(8))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_part = rt::k(K + 0 /*  */).clone();
    v_words = rt::b(B::set, &[], &[])?;
    v_earliest = V::None;
    'l407: for x406 in rt::iter(&rt::g(n::G_A_TRIP_PART))? {
        let w408 = x406;
        let u408 = rt::unpack(&w408, 2)?;
        v_pattern = u408[0].clone();
        v_asked = u408[1].clone();
        v_found = rt::b(B::set, &[rt::method(&v_pattern, "findall", &[v_said.clone()], &[])?], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l407;
        }
        v_at = rt::b(B::min, &[rt::generator({ let mut l409: Vec<V> = Vec::new();
        for x410 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_said.clone()], &[])?)? {
        let v_found_ = x410;
        l409.push(rt::method(&v_found_, "start", &[], &[])?);
        }
l409 })], &[])?;
        if (rt::is_none(&v_earliest) || rt::lt(&v_at, &v_earliest)?) {
            v_part = v_asked.clone();
            v_earliest = v_at.clone();
            v_words = rt::bit_or(&rt::b(B::set, &[rt::b(B::re_split, &[rt::k(K + 118 /* [^a-z]+ */).clone(), rt::method(rt::k(K + 3 /*   */), "join", &[v_found.clone()], &[])?], &[])?], &[])?, &v_found)?;
        }
    }
    if !rt::truthy(&v_part) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l412: for x411 in rt::iter(&v_words)? {
        v_matched = x411;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 129 /* \\b(?:a|an)\\s+ */), &rt::b(B::re_escape, &[v_matched.clone()], &[])?)?, rt::k(K + 23 /* \\b */))?, v_said.clone()], &[])?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    'l414: for x413 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 101 /* [^a-z']+ */).clone(), v_said.clone()], &[])?)? {
        v_word = x413;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G__ASK_FILLER), &v_word)? || rt::contains(&v_words, &v_word)?) {
            continue 'l414;
        }
        if (rt::contains(rt::k(K + 130), &v_word)? && rt::truthy(&rt::method(&v_part, "startswith", &[rt::k(K + 131 /* how many days */).clone()], &[])?)) {
            continue 'l414;
        }
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::method(&v_part, "format", &[], &[("place", if rt::truthy(&rt::method(&v_place, "isupper", &[], &[])?) { rt::lower(&v_place)? } else { v_place.clone() })])?);
}
static SIG_a_part_of_the_trip: rt::Sig = rt::Sig { name: "a_part_of_the_trip", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks about a part of the trip, whether it names the place or not.
///
/// "how many days do i need" after the card for a city is the days question for that city, and
/// the trip reader writes it out ("how many days in berlin") for the entry that answers it. The
/// same question with the city already in it - "how many days in berlin" as the person first
/// typed it, or as the reader wrote it - is the same ask, so the place can also come out of the
/// line before the rest is read as the part.
pub fn asks_a_part_of_the_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_place = V::Undef;
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    if rt::truthy(&self::a_part_of_the_trip(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_place = self::_the_trip_place(&[v_memory.clone()])?;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o415 = v_text.clone(); if rt::truthy(&o415) { o415 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_name = rt::lower(&v_place)?;
    if (!rt::truthy(&v_name) || !rt::contains(&v_said, &v_name)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&self::a_part_of_the_trip(&[rt::method(&v_said, "replace", &[v_name.clone(), rt::k(K + 3 /*   */).clone()], &[])?, v_memory.clone()])?)));
}
static SIG_asks_a_part_of_the_trip: rt::Sig = rt::Sig { name: "asks_a_part_of_the_trip", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The food the conversation has moved to, when a bare line's "it" is that food.
///
/// "i burnt the rice" then "can i still eat it" is a question about the rice, and the store
/// holds it: the understanding engine has already read what the bare line leans on, and that
/// is `leans_on.subject`. The knowledge base's own scan for a dish does not know it - a food
/// with no plan of its own (rice, pasta, potatoes) is skipped over - so it hands back the last
/// dish it heard of, which after this chat is a cake two turns back, and the cake's "3 days in
/// a tin" is a keeping fact about the wrong food.
///
/// Two things stop it. The line naming the food itself means the entries can read it as it
/// stands, so nothing has to be put back in. And the line the food came from ruling it out of
/// the dish ("i have no eggs", "no butter left for the cake") is a limit on the dish, not a
/// move to another one: the dish is still in hand.
pub fn the_food_it_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_food = V::Undef;
    let mut v_line = V::Undef;
    let mut v_raised = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_record = rt::get(&v_understood, rt::k(K + 132 /* leans_on */))?;
    if !rt::isa(&v_record, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_food = rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o416 = rt::get(&v_record, rt::k(K + 79 /* subject */))?; if rt::truthy(&o416) { o416 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?;
    if !rt::truthy(&v_food) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_line = rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o418 = rt::get(&v_understood, rt::k(K + 133 /* clean */))?; if rt::truthy(&o418) { o418 } else { { let o417 = rt::get(&v_understood, rt::k(K + 100 /* text */))?; if rt::truthy(&o417) { o417 } else { rt::k(K + 0 /*  */).clone() } } } }))?], &[])?)?;
    if (!rt::truthy(&v_line) || rt::contains(&v_line, &v_food)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_raised = rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o419 = rt::get(&v_record, rt::k(K + 100 /* text */))?; if rt::truthy(&o419) { o419 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?;
    if (rt::truthy(&v_raised) && rt::truthy(&rt::method(&rt::g(n::G_LIMIT), "search", &[v_raised.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_food.clone());
}
static SIG_the_food_it_is_about: rt::Sig = rt::Sig { name: "the_food_it_is_about", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_earlier, rt::import_from(crate::memory::ID, "holds")?);
    rt::gset(n::G_the_carried_topic, rt::import_from(crate::memory::topics::ID, "carried_topic")?);
    rt::gset(n::G_is_ack, rt::import_from(crate::memory::topics::ID, "is_ack")?);
    rt::gset(n::G_the_subject, rt::import_from(crate::memory::topics::ID, "subject")?);
    rt::gset(n::G_trouble, rt::import_from(crate::compose::ID, "trouble")?);
    rt::gset(n::G_reads_as_bad_news, rt::import_from(crate::compose::badnews::ID, "reads_as_bad_news")?);
    rt::gset(n::G_kinds, rt::import_from(crate::understanding::ID, "kinds")?);
    rt::gset(n::G_CONTINUES, rt::pattern(rt::k(K + 134 /* ^\\s*(?:and|or|plus|also|but|then)\\b */), &V::Int(2))?);
    rt::gset(n::G__answers_the_bot, rt::def(&SIG__answers_the_bot, vec![], self::_answers_the_bot));
    rt::gset(n::G_LEAD, rt::pattern(rt::k(K + 135), &V::Int(2))?);
    rt::gset(n::G_QUANT, rt::pattern(rt::k(K + 136), &V::Int(2))?);
    rt::gset(n::G_ASKING, rt::pattern(rt::k(K + 137), &V::Int(2))?);
    rt::gset(n::G_POINTS_BACK, rt::b(B::frozenset, &[rt::split(rt::k(K + 138))?], &[])?);
    rt::gset(n::G_ASKS_FOR_AN_ANSWER, rt::b(B::frozenset, &[rt::split(rt::k(K + 139))?], &[])?);
    rt::gset(n::G_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 140))?], &[])?);
    rt::gset(n::G_TAKES_BACK, rt::b(B::frozenset, &[rt::split(rt::k(K + 141))?], &[])?);
    rt::gset(n::G_ASKED_FOR_IDEAS, rt::pattern(rt::k(K + 142), &V::Int(2))?);
    rt::gset(n::G_MOST_WORDS, V::Int(4));
    rt::gset(n::G_SAID_NOT_A_FOOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 143))?], &[])?);
    rt::gset(n::G_A_THANK_YOU, rt::b(B::frozenset, &[rt::split(rt::k(K + 144 /* thanks thank thankyou thank-you thx ta cheers mate love hun */))?], &[])?);
    rt::gset(n::G_PREP, rt::b(B::frozenset, &[rt::k(K + 145).clone()], &[])?);
    rt::gset(n::G__previous_ask, rt::def(&SIG__previous_ask, vec![], self::_previous_ask));
    rt::gset(n::G_TAKE_BACK_LEAD, rt::pattern(rt::k(K + 146), &V::Int(2))?);
    rt::gset(n::G_TAKE_BACK_WHOLE, rt::k(K + 147).clone());
    rt::gset(n::G_takes_back, rt::def(&SIG_takes_back, vec![], self::takes_back));
    rt::gset(n::G_THE_ASKING, V::tuple(vec![rt::pattern(rt::k(K + 148 /* ^\\s*(?:and|also|so|ok|okay|but|then|well|oh)\\b[\\s,]* */), &V::Int(2))?, rt::pattern(rt::k(K + 149 /* ^\\s*(?:can|could|would)\\s+you\\s+(?:please\\s+)? */), &V::Int(2))?, rt::pattern(rt::k(K + 150), &V::Int(2))?, rt::pattern(rt::k(K + 151 /* ^\\s*(?:tell|remind)\\s+me\\s+ */), &V::Int(2))?, rt::pattern(rt::k(K + 152 /* ^\\s*(?:anything|something|more|a\\s+bit)\\s+about\\s+ */), &V::Int(2))?, rt::pattern(rt::k(K + 153 /* ^\\s*(?:what|how)\\s+about\\s+ */), &V::Int(2))?, rt::pattern(rt::k(K + 154 /* ^\\s*same\\s+(?:for|as)\\s+ */), &V::Int(2))?, rt::pattern(rt::k(K + 155 /* ^\\s*what\\s+of\\s+ */), &V::Int(2))?, rt::pattern(rt::k(K + 156), &V::Int(2))?, rt::pattern(rt::k(K + 157 /* ^\\s*(?:what\\s+is|what's|whats|what)\\s+ */), &V::Int(2))?, rt::pattern(rt::k(K + 158 /* ^\\s*who(?:'s|s| is| was)\\s+ */), &V::Int(2))?]));
    rt::gset(n::G_THE_ASKING_TAIL, rt::pattern(rt::k(K + 159), &V::Int(2))?);
    rt::gset(n::G_WHO_X_IS, rt::pattern(rt::k(K + 160), &V::Int(2))?);
    rt::gset(n::G_MOST_WORDS_ASKED_ABOUT, V::Int(3));
    rt::gset(n::G_POINTED_AT, rt::b(B::frozenset, &[rt::k(K + 161).clone()], &[])?);
    rt::gset(n::G_THE_ASKING_VERB, rt::pattern(rt::k(K + 162), &V::Int(2))?);
    rt::gset(n::G_the_one_asked_about, rt::def(&SIG_the_one_asked_about, vec![], self::the_one_asked_about));
    rt::gset(n::G_thing, rt::def(&SIG_thing, vec![], self::thing));
    rt::gset(n::G__looks_like_a_thing, rt::def(&SIG__looks_like_a_thing, vec![], self::_looks_like_a_thing));
    rt::gset(n::G_NAME_WORD, rt::pattern(rt::k(K + 163 /* \\b(?:called|named|names?)\\b|name'?s */), &V::Int(2))?);
    rt::gset(n::G_IN_FRONT_OF_THE_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 164 /* is not was isnt aint it its really actually */))?], &[])?);
    rt::gset(n::G_AFTER_THE_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 165 /* instead now then actually please ok okay */))?], &[])?);
    rt::gset(n::G_carries_a_name, rt::def(&SIG_carries_a_name, vec![], self::carries_a_name));
    rt::gset(n::G_the_name_in, rt::def(&SIG_the_name_in, vec![], self::the_name_in));
    rt::gset(n::G_A_NAME_ASK, rt::pattern(rt::k(K + 166), &V::Int(2))?);
    rt::gset(n::G_JUST_A_NAME, rt::pattern(rt::k(K + 167), &V::Int(0))?);
    rt::gset(n::G_NOT_A_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 168))?], &[])?);
    rt::gset(n::G_asked_for_a_name, rt::def(&SIG_asked_for_a_name, vec![], self::asked_for_a_name));
    rt::gset(n::G_the_name_given, rt::def(&SIG_the_name_given, vec![V::Undef, V::None], self::the_name_given));
    rt::gset(n::G_SPAN_WORDS, rt::b(B::frozenset, &[rt::k(K + 169).clone()], &[])?);
    rt::gset(n::G_NOT_GOT, rt::pattern(rt::k(K + 170), &V::Int(2))?);
    rt::gset(n::G_NOT_A_SHELF, rt::b(B::frozenset, &[rt::split(rt::k(K + 171))?], &[])?);
    rt::gset(n::G__not_got, rt::def(&SIG__not_got, vec![V::Undef, V::None], self::_not_got));
    rt::gset(n::G__said_the_food, rt::def(&SIG__said_the_food, vec![], self::_said_the_food));
    rt::gset(n::G__last_reply, rt::def(&SIG__last_reply, vec![], self::_last_reply));
    rt::gset(n::G_PART_WORDS, V::Int(4));
    rt::gset(n::G_PART_LEAD, rt::pattern(rt::k(K + 172), &V::Int(2))?);
    rt::gset(n::G_the_thing_named, rt::def(&SIG_the_thing_named, vec![], self::the_thing_named));
    rt::gset(n::G_about_the_thing, rt::def(&SIG_about_the_thing, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::about_the_thing));
    rt::gset(n::G_A_MEASURE_AGAIN, rt::pattern(rt::k(K + 173 /* ^\\s*(?:and|or|also|plus|what\\s+about|how\\s+about)\\b[\\s,]* */), &V::Int(2))?);
    rt::gset(n::G_A_FITTING, rt::pattern(rt::k(K + 174), &V::Int(2))?);
    rt::gset(n::G_WANTS_A_NEW_ONE, rt::pattern(rt::k(K + 175), &V::Int(2))?);
    rt::gset(n::G_ASKED_THE_MEASURE, rt::pattern(rt::k(K + 93 /* \\bhow\\s+long\\b */), &V::Int(2))?);
    rt::gset(n::G__THE_LIFE, rt::pattern(rt::k(K + 176), &V::Int(2))?);
    rt::gset(n::G_NAMED_A_THING, rt::pattern(rt::k(K + 177), &V::Int(2))?);
    rt::gset(n::G_NOT_THE_THING_ITSELF, rt::b(B::frozenset, &[rt::split(rt::k(K + 178))?], &[])?);
    rt::gset(n::G__the_thing_they_named, rt::def(&SIG__the_thing_they_named, vec![], self::_the_thing_they_named));
    rt::gset(n::G_a_measure_asked_again, rt::def(&SIG_a_measure_asked_again, vec![], self::a_measure_asked_again));
    rt::gset(n::G_A_GOAL, rt::pattern(rt::k(K + 179), &V::Int(2))?);
    rt::gset(n::G_GOAL_VERB, rt::k(K + 180).clone());
    rt::gset(n::G_OUTCOME_ASK, rt::pattern(rt::k(K + 181), &V::Int(2))?);
    rt::gset(n::G_AIM_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 182))?], &[])?);
    rt::gset(n::G_A_DEADLINE_CLAUSE, rt::pattern(rt::k(K + 183 /* \\s+(?:before|by|until|till|ahead\\s+of|in\\s+time\\s+for)\\s+.*$ */), &V::Int(2))?);
    rt::gset(n::G_LENGTH_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 184))?], &[])?);
    rt::gset(n::G_DISTRESS, rt::b(B::frozenset, &[rt::split(rt::k(K + 185))?], &[])?);
    rt::gset(n::G__a_length_ask, rt::def(&SIG__a_length_ask, vec![], self::_a_length_ask));
    rt::gset(n::G_ACTIVITY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 186))?], &[])?);
    rt::gset(n::G__a_length_ask_of_the_aim, rt::def(&SIG__a_length_ask_of_the_aim, vec![], self::_a_length_ask_of_the_aim));
    rt::gset(n::G_LENGTH_KEY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 187))?], &[])?);
    rt::gset(n::G_A_LENGTH_STATED, rt::pattern(rt::k(K + 188), &V::Int(2))?);
    rt::gset(n::G_A_PACE, rt::pattern(rt::k(K + 189), &V::Int(2))?);
    rt::gset(n::G__answers_a_pace, rt::def(&SIG__answers_a_pace, vec![], self::_answers_a_pace));
    rt::gset(n::G__the_entry, rt::def(&SIG__the_entry, vec![], self::_the_entry));
    rt::gset(n::G__answers_a_length, rt::def(&SIG__answers_a_length, vec![], self::_answers_a_length));
    rt::gset(n::G__the_length_entry_about, rt::def(&SIG__the_length_entry_about, vec![], self::_the_length_entry_about));
    rt::gset(n::G__answers_a_length_about, rt::def(&SIG__answers_a_length_about, vec![], self::_answers_a_length_about));
    rt::gset(n::G__an_aim_before_the_side_question, rt::def(&SIG__an_aim_before_the_side_question, vec![], self::_an_aim_before_the_side_question));
    rt::gset(n::G__the_aim_and_its_length_question, rt::def(&SIG__the_aim_and_its_length_question, vec![], self::_the_aim_and_its_length_question));
    rt::gset(n::G_a_goal_measured, rt::def(&SIG_a_goal_measured, vec![], self::a_goal_measured));
    rt::gset(n::G_a_length_about_an_aim_on_a_deadline, rt::def(&SIG_a_length_about_an_aim_on_a_deadline, vec![], self::a_length_about_an_aim_on_a_deadline));
    rt::gset(n::G_NO_THANKS, rt::pattern(rt::k(K + 190), &V::Int(2))?);
    rt::gset(n::G__no_thanks, rt::def(&SIG__no_thanks, vec![], self::_no_thanks));
    rt::gset(n::G_follow_up, rt::def(&SIG_follow_up, vec![], self::follow_up));
    rt::gset(n::G_BARE_ANOTHER, rt::pattern(rt::k(K + 191), &V::Int(2))?);
    rt::gset(n::G_VIEW_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 192 /* view opinion take takes thinking thoughts tuppence */))?], &[])?);
    rt::gset(n::G_VIEW_MANNER, rt::b(B::frozenset, &[rt::split(rt::k(K + 193))?], &[])?);
    rt::gset(n::G_VIEW_POSSESSIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 194 /* your my our the a an and also plus too then */))?], &[])?);
    rt::gset(n::G_names_nothing_to_be_about, rt::def(&SIG_names_nothing_to_be_about, vec![], self::names_nothing_to_be_about));
    rt::gset(n::G_FEELING_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 195))?], &[])?);
    rt::gset(n::G_FEELING_SAID_AS_A_PHRASE, rt::k(K + 196).clone());
    rt::gset(n::G__only_how_they_feel, rt::def(&SIG__only_how_they_feel, vec![], self::_only_how_they_feel));
    rt::gset(n::G_about_it, rt::def(&SIG_about_it, vec![], self::about_it));
    rt::gset(n::G_MEASURE_ASK, rt::pattern(rt::k(K + 197), &V::Int(2))?);
    rt::gset(n::G_PROGRESS_ASK, rt::pattern(rt::k(K + 198), &V::Int(2))?);
    rt::gset(n::G_A_GERUND, rt::pattern(rt::k(K + 199 /* ^[a-z]{4,}ing$ */), &V::Int(0))?);
    rt::gset(n::G_A_DOING_NAMED, rt::pattern(rt::k(K + 200), &V::Int(2))?);
    rt::gset(n::G_A_FIGURE_ON_THE_END, rt::pattern(rt::k(K + 201 /* ^\\d+[a-z]{0,2}$ */), &V::Int(2))?);
    rt::gset(n::G_a_figure_on_the_doing, rt::def(&SIG_a_figure_on_the_doing, vec![], self::a_figure_on_the_doing));
    rt::gset(n::G_is_a_progress_ask, rt::def(&SIG_is_a_progress_ask, vec![], self::is_a_progress_ask));
    rt::gset(n::G__the_doing, rt::def(&SIG__the_doing, vec![], self::_the_doing));
    rt::gset(n::G_A_PLAN_TO_THE_DOING, rt::pattern(rt::k(K + 202), &V::Int(2))?);
    rt::gset(n::G_A_HOW_GOOD, rt::pattern(rt::k(K + 203), &V::Int(2))?);
    rt::gset(n::G_the_doing_the_plan_named, rt::def(&SIG_the_doing_the_plan_named, vec![], self::the_doing_the_plan_named));
    rt::gset(n::G__the_plan_said, rt::def(&SIG__the_plan_said, vec![], self::_the_plan_said));
    rt::gset(n::G__the_ing, rt::def(&SIG__the_ing, vec![], self::_the_ing));
    rt::gset(n::G_PROGRESS_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 204))?], &[])?);
    rt::gset(n::G_MEASURE_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 205))?], &[])?);
    rt::gset(n::G_MEASURE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 206))?], &[])?);
    rt::gset(n::G_A_FAULT, rt::b(B::frozenset, &[rt::split(rt::k(K + 207))?], &[])?);
    rt::gset(n::G_NOT_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 208))?], &[])?);
    rt::gset(n::G_A_GETTING, rt::b(B::frozenset, &[rt::split(rt::k(K + 209))?], &[])?);
    rt::gset(n::G_ASPECT_ASKS, V::tuple(vec![V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 210 /* cost costs price prices expense expenses upkeep costing */))?], &[])?, rt::k(K + 211 /* how much does the {thing} cost */).clone()]), V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 212 /* food feeding feed diet */))?], &[])?, rt::k(K + 213 /* what do i feed the {thing} */).clone()])]));
    rt::gset(n::G_FED_THINGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 214))?], &[])?);
    rt::gset(n::G_ASPECT_FILLERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 215))?], &[])?);
    rt::gset(n::G_ASPECT_NOUNS, rt::method(&rt::b(B::frozenset, &[], &[])?, "union", &{ let mut i420: Vec<V> = Vec::new();
i420.extend(rt::collect(&rt::generator({ let mut l421: Vec<V> = Vec::new();
    for x422 in rt::iter(&rt::g_checked(n::G_ASPECT_ASKS, "ASPECT_ASKS")?)? {
    let u423 = rt::unpack(&x422, 2)?;
    let v_nouns = u423[0].clone();
    let v__ = u423[1].clone();
    l421.push(v_nouns.clone());
    }
l421 }))?); i420 }, &[])?);
    rt::gset(n::G_IN_PROGRESS, rt::pattern(rt::k(K + 216), &V::Int(2))?);
    rt::gset(n::G__the_doing_in_hand, rt::def(&SIG__the_doing_in_hand, vec![], self::_the_doing_in_hand));
    rt::gset(n::G_THE_LENGTH_FOR_IT, rt::pattern(rt::k(K + 217), &V::Int(2))?);
    rt::gset(n::G_LENGTH_NOT, rt::pattern(rt::k(K + 218), &V::Int(2))?);
    rt::gset(n::G_LENGTH_FILLERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 219))?], &[])?);
    rt::gset(n::G_JOURNEY, rt::pattern(rt::k(K + 220), &V::Int(2))?);
    rt::gset(n::G_the_duration_for_the_doing, rt::def(&SIG_the_duration_for_the_doing, vec![], self::the_duration_for_the_doing));
    rt::gset(n::G__the_place_belongs_to_the_doing, rt::def(&SIG__the_place_belongs_to_the_doing, vec![], self::_the_place_belongs_to_the_doing));
    rt::gset(n::G__the_aspect_asked, rt::def(&SIG__the_aspect_asked, vec![], self::_the_aspect_asked));
    rt::gset(n::G_BEST_TIME_TO_DO, rt::pattern(rt::k(K + 221), &V::Int(2))?);
    rt::gset(n::G_POINTS_AT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 222 /* it its them that this these those one ones */))?], &[])?);
    rt::gset(n::G_A_VAGUE_JOB, rt::b(B::frozenset, &[rt::split(rt::k(K + 223))?], &[])?);
    rt::gset(n::G_A_BARE_JOB, rt::pattern(rt::k(K + 224), &V::Int(2))?);
    rt::gset(n::G_NOT_THE_JOB, rt::b(B::frozenset, &[rt::split(rt::k(K + 225))?], &[])?);
    rt::gset(n::G__the_job_before, rt::def(&SIG__the_job_before, vec![], self::_the_job_before));
    rt::gset(n::G_the_best_time_to_do_it, rt::def(&SIG_the_best_time_to_do_it, vec![V::Undef, V::Undef, V::None], self::the_best_time_to_do_it));
    rt::gset(n::G__only_the_measure, rt::def(&SIG__only_the_measure, vec![], self::_only_the_measure));
    rt::gset(n::G_about_the_subject, rt::def(&SIG_about_the_subject, vec![], self::about_the_subject));
    rt::gset(n::G__AND_AT_THE_START, rt::pattern(rt::k(K + 226 /* ^(?:and|then|also|so)\\s+ */), &V::Int(2))?);
    rt::gset(n::G__without_and_at_the_start, rt::def(&SIG__without_and_at_the_start, vec![], self::_without_and_at_the_start));
    rt::gset(n::G_PLACE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 227))?], &[])?);
    rt::gset(n::G_PLACE_PAIRS, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 228), true)], &[])?);
    rt::gset(n::G_LIGHT_DOING, rt::b(B::frozenset, &[rt::split(rt::k(K + 229 /* go goes going do does doing get take use try keep start */))?], &[])?);
    rt::gset(n::G_PLACE_PREPOSITIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 230 /* in on at into under over */))?], &[])?);
    rt::gset(n::G_PLACE_ARTICLES, rt::b(B::frozenset, &[rt::split(rt::k(K + 231 /* the a an my our your their */))?], &[])?);
    rt::gset(n::G_BASE_DOING, rt::k(K + 232).clone());
    rt::gset(n::G__the_forms, rt::def(&SIG__the_forms, vec![], self::_the_forms));
    rt::gset(n::G_DOING_BASE, { let mut d424 = rt::Dict::default();
    for x425 in rt::iter(&rt::g_checked(n::G_BASE_DOING, "BASE_DOING")?)? {
    let v_base = x425;
    for x426 in rt::iter(&self::_the_forms(&[v_base.clone()])?)? {
    let v_form = x426;
    let (a424, b424) = (v_form.clone(), v_base.clone());
    rt::dict_put(&mut d424, a424, b424)?;
    }
    }
V::dict(d424) });
    rt::gset(n::G_DOING, rt::b(B::frozenset, &[rt::g_checked(n::G_DOING_BASE, "DOING_BASE")?], &[])?);
    rt::gset(n::G__the_doing_word, rt::def(&SIG__the_doing_word, vec![], self::_the_doing_word));
    rt::gset(n::G__a_doing_word, rt::def(&SIG__a_doing_word, vec![], self::_a_doing_word));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__what_the_chat_is_on, rt::def(&SIG__what_the_chat_is_on, vec![], self::_what_the_chat_is_on));
    rt::gset(n::G__the_thing_in_hand, rt::def(&SIG__the_thing_in_hand, vec![], self::_the_thing_in_hand));
    rt::gset(n::G__the_place_phrase, rt::def(&SIG__the_place_phrase, vec![], self::_the_place_phrase));
    rt::gset(n::G__about_the_thing_in_the_place, rt::def(&SIG__about_the_thing_in_the_place, vec![], self::_about_the_thing_in_the_place));
    rt::gset(n::G__the_rewrite_earns_its_place, rt::def(&SIG__the_rewrite_earns_its_place, vec![], self::_the_rewrite_earns_its_place));
    rt::gset(n::G_STATE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 233))?], &[])?);
    rt::gset(n::G_A_FIGURE, rt::pattern(rt::k(K + 234), &V::Int(2))?);
    rt::gset(n::G_A_PLACE, rt::pattern(rt::k(K + 235), &V::Int(2))?);
    rt::gset(n::G__thing_in_hand, rt::def(&SIG__thing_in_hand, vec![], self::_thing_in_hand));
    rt::gset(n::G__only_a_particle, rt::def(&SIG__only_a_particle, vec![], self::_only_a_particle));
    rt::gset(n::G__the_answers_own_subject, rt::def(&SIG__the_answers_own_subject, vec![], self::_the_answers_own_subject));
    rt::gset(n::G_reported_states, rt::def(&SIG_reported_states, vec![], self::reported_states));
    rt::gset(n::G_CARE_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 236))?], &[])?);
    rt::gset(n::G_A_HOW_OFTEN, rt::pattern(rt::k(K + 237), &V::Int(2))?);
    rt::gset(n::G_CARE_NOT_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 238))?], &[])?);
    rt::gset(n::G_WHERE_IT_STANDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 239))?], &[])?);
    rt::gset(n::G__the_persons_own_words, rt::def(&SIG__the_persons_own_words, vec![], self::_the_persons_own_words));
    rt::gset(n::G__NOT_THE_PRACTICE, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 240))?], &[])?, &rt::g_checked(n::G_CARE_VERBS, "CARE_VERBS")?)?);
    rt::gset(n::G_PERSON_OPEN, rt::pattern(rt::k(K + 241), &V::Int(2))?);
    rt::gset(n::G_FACT_OPEN, rt::pattern(rt::k(K + 242), &V::Int(2))?);
    rt::gset(n::G_FACT_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 243))?], &[])?);
    rt::gset(n::G_TIMES_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 244))?], &[])?);
    rt::gset(n::G_JOINING, rt::b(B::frozenset, &[rt::split(rt::k(K + 245))?], &[])?);
    rt::gset(n::G_FACT_MOST_WORDS, V::Int(14));
    rt::gset(n::G_A_CHOICE, rt::pattern(rt::k(K + 246), &V::Int(2))?);
    rt::gset(n::G_COUNT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 247))?], &[])?);
    rt::gset(n::G_PEOPLE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 248))?], &[])?);
    rt::gset(n::G_NOT_THE_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 249))?], &[])?);
    rt::gset(n::G__NOT_A_PRONOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 250))?], &[])?);
    rt::gset(n::G_stated_about_the_person, rt::def(&SIG_stated_about_the_person, vec![], self::stated_about_the_person));
    rt::gset(n::G__a_place_of_its_own, rt::def(&SIG__a_place_of_its_own, vec![], self::_a_place_of_its_own));
    rt::gset(n::G_subject_words, rt::def(&SIG_subject_words, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::subject_words));
    rt::gset(n::G_care_reports, rt::def(&SIG_care_reports, vec![], self::care_reports));
    rt::gset(n::G__A_CONNECTIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 251 /* and so but also then ok okay please */))?], &[])?);
    rt::gset(n::G_a_faulty_thing, rt::def(&SIG_a_faulty_thing, vec![], self::a_faulty_thing));
    rt::gset(n::G__A_TIME_IN_A_REPLY, rt::pattern(rt::k(K + 252), &V::Int(2))?);
    rt::gset(n::G__the_answer_gave_a_time, rt::def(&SIG__the_answer_gave_a_time, vec![], self::_the_answer_gave_a_time));
    rt::gset(n::G_the_thing, rt::def(&SIG_the_thing, vec![], self::the_thing));
    rt::gset(n::G_subject_word, rt::def(&SIG_subject_word, vec![], self::subject_word));
    rt::gset(n::G__the_noun_in, rt::def(&SIG__the_noun_in, vec![], self::_the_noun_in));
    rt::gset(n::G__the_record_before, rt::def(&SIG__the_record_before, vec![], self::_the_record_before));
    rt::gset(n::G_A_PURPOSE, rt::pattern(rt::k(K + 253), &V::Int(2))?);
    rt::gset(n::G_NOT_A_THING_END, rt::b(B::frozenset, &[rt::split(rt::k(K + 254))?], &[])?);
    rt::gset(n::G_a_newer_thing, rt::def(&SIG_a_newer_thing, vec![], self::a_newer_thing));
    rt::gset(n::G_A_TRIP_PART, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 255), &V::Int(0))?, rt::k(K + 256 /* where should i stay in {place} */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 257), &V::Int(0))?, rt::k(K + 258 /* where should i eat in {place} */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 259), &V::Int(0))?, rt::k(K + 260 /* what should i see in {place} */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 261 /* \\b(?:days?|long enough|enough time|how long)\\b */), &V::Int(0))?, rt::k(K + 262 /* how many days in {place} */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 263), &V::Int(0))?, rt::k(K + 264 /* when should i go to {place} */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 265), &V::Int(0))?, rt::k(K + 266 /* is {place} expensive */).clone()])]));
    rt::gset(n::G__ASK_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 267))?], &[])?);
    rt::gset(n::G__GOING_AWAY, rt::pattern(rt::k(K + 268), &V::Int(2))?);
    rt::gset(n::G__the_trip_place, rt::def(&SIG__the_trip_place, vec![], self::_the_trip_place));
    rt::gset(n::G__LIVING_THERE, rt::pattern(rt::k(K + 269), &V::Int(2))?);
    rt::gset(n::G__A_TIME_WORD, rt::b(B::frozenset, &[rt::k(K + 270).clone()], &[])?);
    rt::gset(n::G__the_opening_place, rt::def(&SIG__the_opening_place, vec![], self::_the_opening_place));
    rt::gset(n::G__the_opening_place_at, rt::def(&SIG__the_opening_place_at, vec![], self::_the_opening_place_at));
    rt::gset(n::G__the_place_the_bot_just_named, rt::def(&SIG__the_place_the_bot_just_named, vec![], self::_the_place_the_bot_just_named));
    rt::gset(n::G_a_part_of_the_trip, rt::def(&SIG_a_part_of_the_trip, vec![], self::a_part_of_the_trip));
    rt::gset(n::G_asks_a_part_of_the_trip, rt::def(&SIG_asks_a_part_of_the_trip, vec![], self::asks_a_part_of_the_trip));
    rt::gset(n::G_LIMIT, rt::pattern(rt::k(K + 271), &V::Int(2))?);
    rt::gset(n::G_the_food_it_is_about, rt::def(&SIG_the_food_it_is_about, vec![], self::the_food_it_is_about));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
