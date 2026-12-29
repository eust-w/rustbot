//! Generated from `bot/memory/trips.py` by tools/py2rs.py.
//!
//! A trip the person is going on, said plainly, is answered about the trip.
//!
//! The store files a trip in the words it was said in ("Cornwall in August"), so the parts of it are
//! there to answer with - where, when, and who is going. What was missing was the reply to the line
//! itself. Main answered
//!
//!     we're going to cornwall in august   -> "Noted: you're going to cornwall in august."
//!     were going to spain in july         -> "Thanks for telling me - I'm here if you want to dig
//!                                             into any of that."
//!     were off to spain in june           -> "I'm listening - say more if it helps."
//!     we booked cornwall for august       -> "Good - that's one off the list."
//!
//! which is the line said back, a stock line, or a line about nothing in particular. A friend says
//! something about the trip: what the time of year means for booking it, what changes with two kids
//! in the car, and often one thing they would want to know themselves.
//!
//! The second half is the follow-up. Once a trip is live, the short line that only adds a detail to
//! it - "with two kids", "for a week", "we're driving" - is a detail of the trip and is answered
//! about the trip, where main echoed it back ("Got it - the kids would love it").
//!
//! Both shapes are read here and nowhere else, and every other line is left alone: a question about
//! where to go, a trip already taken ("we went to cornwall in august"), a plan that is not a trip
//! ("we're going to the gym tomorrow"), and the store's own recall asks all keep their own answers.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 394;
const K: u32 = 65222;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 31650;
    pub const G_ack: u32 = 31651;
    pub const G_facts: u32 = 31652;
    pub const G_last_bot: u32 = 31653;
    pub const G_not_a_trip: u32 = 31654;
    pub const G_plan_line: u32 = 31655;
    pub const G_user: u32 = 31656;
    pub const G_DAYS: u32 = 31657;
    pub const G_KIN: u32 = 31658;
    pub const G_MONTHS: u32 = 31659;
    pub const G_NOT_PLACES: u32 = 31660;
    pub const G_PLACE_VERBS: u32 = 31661;
    pub const G_GOING: u32 = 31662;
    pub const G_GOING_BARE: u32 = 31663;
    pub const G_TO_PLACE: u32 = 31664;
    pub const G_IN_PLACE: u32 = 31665;
    pub const G_BOOKED_PLACE: u32 = 31666;
    pub const G_NOT_A_TRIP: u32 = 31667;
    pub const G_NOT_AN_AMOUNT: u32 = 31668;
    pub const G_NOT_A_PLACE: u32 = 31669;
    pub const G_A_PERSON_IS_NOT_A_PLACE: u32 = 31670;
    pub const G__NOT_A_THING_OF_THEIRS: u32 = 31671;
    pub const G_A_HAPPY_COURT: u32 = 31672;
    pub const G_EVERYDAY_TRIP: u32 = 31673;
    pub const G_ON_A: u32 = 31674;
    pub const G_WITH_WHO: u32 = 31675;
    pub const G_NUMBER_WORD: u32 = 31676;
    pub const G_FOR_HOW_LONG: u32 = 31677;
    pub const G_JUST_HOW_LONG: u32 = 31678;
    pub const G_TIME_WORD: u32 = 31679;
    pub const G_DURATION: u32 = 31680;
    pub const G_PACKING: u32 = 31681;
    pub const G_PACKING_SAID: u32 = 31682;
    pub const G_ONE_THING_NEEDED: u32 = 31683;
    pub const G_NO_THING_NAMED: u32 = 31684;
    pub const G__one_thing_they_need: u32 = 31685;
    pub const G_OUT_OF_SEASON: u32 = 31686;
    pub const G_AN_EVENT_NOT_A_PLACE: u32 = 31687;
    pub const G_PACKING_FOR: u32 = 31688;
    pub const G_PACKING_NOTES: u32 = 31689;
    pub const G_PACKING_NO_MONTH: u32 = 31690;
    pub const G_PACKING_NO_PLACE: u32 = 31691;
    pub const G_PACKING_NO_PLACE_NO_MONTH: u32 = 31692;
    pub const G_PACKING_WITH_KIDS: u32 = 31693;
    pub const G_VISIT_PACKING: u32 = 31694;
    pub const G_VISIT_PACKING_FOR_A_MEAL: u32 = 31695;
    pub const G_VISIT_PACKING_FOR_A_BABY: u32 = 31696;
    pub const G_A_STAY_LENGTH: u32 = 31697;
    pub const G_VISIT_HOW_LONG: u32 = 31698;
    pub const G_VISIT_A_WEEK: u32 = 31699;
    pub const G_VISIT_A_FEW_DAYS: u32 = 31700;
    pub const G_VISIT_A_WEEKEND: u32 = 31701;
    pub const G_A_MEAL: u32 = 31702;
    pub const G_A_NEW_BABY: u32 = 31703;
    pub const G_THE_FLIGHT: u32 = 31704;
    pub const G_HOW_LONG_ASK: u32 = 31705;
    pub const G_THE_MODE: u32 = 31706;
    pub const G_THE_DRIVE: u32 = 31707;
    pub const G_THE_JOURNEY_ASK: u32 = 31708;
    pub const G_THE_LENGTH_ASK: u32 = 31709;
    pub const G_THE_LENGTH_NOT_SAID: u32 = 31710;
    pub const G_THE_LENGTH_NOT_SAID_NAMED: u32 = 31711;
    pub const G_THE_NIGHTS_FIRST: u32 = 31712;
    pub const G_JOURNEY_MODE: u32 = 31713;
    pub const G_BY: u32 = 31714;
    pub const G_PEAK: u32 = 31715;
    pub const G_BUSY: u32 = 31716;
    pub const G_QUIET: u32 = 31717;
    pub const G_PEAK_NOTES: u32 = 31718;
    pub const G_PEAK_BOOKED_NOTES: u32 = 31719;
    pub const G_BUSY_NOTES: u32 = 31720;
    pub const G_QUIET_NOTES: u32 = 31721;
    pub const G_SEASON_NOTES: u32 = 31722;
    pub const G_WINTER_SUN: u32 = 31723;
    pub const G_KIDS_NOTES: u32 = 31724;
    pub const G_KIDS_NUMBERED: u32 = 31725;
    pub const G_KIDS_ONE: u32 = 31726;
    pub const G_WEEK_NOTES: u32 = 31727;
    pub const G_WEEK_NOTES_LAND: u32 = 31728;
    pub const G_SEASON: u32 = 31729;
    pub const G_SEA_PLACES: u32 = 31730;
    pub const G_DAY_NOTES: u32 = 31731;
    pub const G_WEEKEND_NOTES: u32 = 31732;
    pub const G_LONG_NOTES: u32 = 31733;
    pub const G_ASK_WHEN: u32 = 31734;
    pub const G_ASK_WHEN_NO_QUESTION: u32 = 31735;
    pub const G_OUTING: u32 = 31736;
    pub const G_SEA_NOTES: u32 = 31737;
    pub const G_LAND_NOTES: u32 = 31738;
    pub const G_INDOOR_NOTES: u32 = 31739;
    pub const G_SEA: u32 = 31740;
    pub const G_TICKETED: u32 = 31741;
    pub const G_OPEN_AIR: u32 = 31742;
    pub const G_ASK_WHAT: u32 = 31743;
    pub const G_ASK_VISIT: u32 = 31744;
    pub const G_JUST_A_DETAIL: u32 = 31745;
    pub const G_WARM: u32 = 31746;
    pub const G_WORD: u32 = 31747;
    pub const G__start: u32 = 31748;
    pub const G__low: u32 = 31749;
    pub const G_BOOKED: u32 = 31750;
    pub const G_BOOKED_DONE: u32 = 31751;
    pub const G_BOOKED_IN_PLACE: u32 = 31752;
    pub const G_WHEN_WORD: u32 = 31753;
    pub const G_BOOKED_IN_WHEN: u32 = 31754;
    pub const G_PLURAL_RELATIONS: u32 = 31755;
    pub const G_A_POSSESSION_NOT_A_PLACE: u32 = 31756;
    pub const G__a_relation_not_a_place: u32 = 31757;
    pub const G_A_CARING_PLACE_HEAD: u32 = 31758;
    pub const G__a_person_visited: u32 = 31759;
    pub const G__places: u32 = 31760;
    pub const G_BOOKED_THING: u32 = 31761;
    pub const G__the_thing_booked: u32 = 31762;
    pub const G_STAY_THING: u32 = 31763;
    pub const G__a_thing_booked_for_when: u32 = 31764;
    pub const G_STOP_AFTER: u32 = 31765;
    pub const G__month: u32 = 31766;
    pub const G_A_WHEN_PHRASE: u32 = 31767;
    pub const G_BARE_DAY: u32 = 31768;
    pub const G__when_phrase: u32 = 31769;
    pub const G__GROUP: u32 = 31770;
    pub const G__COUNT: u32 = 31771;
    pub const G_BARE_WHO: u32 = 31772;
    pub const G__who: u32 = 31773;
    pub const G__how_long: u32 = 31774;
    pub const G__how_getting_there: u32 = 31775;
    pub const G__by_the_sea: u32 = 31776;
    pub const G__a_carded_place: u32 = 31777;
    pub const G_a_moved_destination: u32 = 31778;
    pub const G__the_last_line_named_an_animal: u32 = 31779;
    pub const G__keep_the_new_place: u32 = 31780;
    pub const G__the_place_put_right: u32 = 31781;
    pub const G_a_trip: u32 = 31782;
    pub const G_the_trip_they_booked: u32 = 31783;
    pub const G__the_trip_so_far: u32 = 31784;
    pub const G__asked_last: u32 = 31785;
    pub const G__told: u32 = 31786;
    pub const G__pick: u32 = 31787;
    pub const G__join: u32 = 31788;
    pub const G_SMALL: u32 = 31789;
    pub const G__with_them: u32 = 31790;
    pub const G__yours: u32 = 31791;
    pub const G__mid: u32 = 31792;
    pub const G__cap: u32 = 31793;
    pub const G__seasons_we_know: u32 = 31794;
    pub const G__their_month: u32 = 31795;
    pub const G__in_its_season: u32 = 31796;
    pub const G__a_winter_place: u32 = 31797;
    pub const G__when_note: u32 = 31798;
    pub const G__the_visit_length: u32 = 31799;
    pub const G__who_note: u32 = 31800;
    pub const G__a_note: u32 = 31801;
    pub const G_SOMEWHERE_TO_EAT: u32 = 31802;
    pub const G_SOMEWHERE_TO_STAY: u32 = 31803;
    pub const G__a_known_city: u32 = 31804;
    pub const G_EAT_WITHOUT_A_CARD: u32 = 31805;
    pub const G_STAY_WITHOUT_A_CARD: u32 = 31806;
    pub const G_EAT_WITHOUT_A_TOWN: u32 = 31807;
    pub const G_EAT_ADVICE: u32 = 31808;
    pub const G_STAY_ADVICE: u32 = 31809;
    pub const G_STAY_WITHOUT_A_TOWN: u32 = 31810;
    pub const G__the_areas_of: u32 = 31811;
    pub const G__somewhere_for: u32 = 31812;
    pub const G_WEEKEND_AWAY: u32 = 31813;
    pub const G_A_BABY: u32 = 31814;
    pub const G__the_kind_of_trip: u32 = 31815;
    pub const G__the_warm_week_is_out_of_season: u32 = 31816;
    pub const G__an_event_not_a_place: u32 = 31817;
    pub const G_a_packing_question_about_the_trip: u32 = 31818;
    pub const G_the_bag_beats_the_list: u32 = 31819;
    pub const G_reply_for: u32 = 31820;
    pub const G_JUST_A_MONTH: u32 = 31821;
    pub const G__only_a_length: u32 = 31822;
    pub const G__the_month_answered: u32 = 31823;
    pub const G__PLURAL_PEOPLE: u32 = 31824;
    pub const G__as_a_visit: u32 = 31825;
    pub const G__a_new_trip: u32 = 31826;
    pub const G__a_length_said: u32 = 31827;
    pub const G__the_length_asked: u32 = 31828;
    pub const G__a_detail: u32 = 31829;
}


/// The thing a "will i need ..." asks about, or "" when it names nothing in particular.
pub fn _one_thing_they_need(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    v_found = rt::method(&rt::g(n::G_ONE_THING_NEEDED), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_thing = rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 1 /* thing */).clone()], &[])?)?;
    if rt::contains(&rt::g(n::G_NO_THING_NAMED), &v_thing)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_thing.clone());
}
static SIG__one_thing_they_need: rt::Sig = rt::Sig { name: "_one_thing_they_need", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// A reply that begins with a place whose "the" was lowered mid-sentence still opens a line.
pub fn _start(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = rt::str(&{ let o1 = v_said.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(if rt::truthy(&v_said) { rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)? } else { v_said.clone() });
}
static SIG__start: rt::Sig = rt::Sig { name: "_start", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn _low(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?);
}
static SIG__low: rt::Sig = rt::Sig { name: "_low", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the place the line names is somebody of theirs, not somewhere.
pub fn _a_relation_not_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    v_found = rt::method(&rt::g(n::G_A_POSSESSION_NOT_A_PLACE), "match", &[rt::strip(&v_place)?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_word = rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?;
    return Ok(V::Bool((rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_word)? || rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &rt::method(&v_word, "rstrip", &[rt::k(K + 3 /* s */).clone()], &[])?)? || rt::contains(&rt::g(n::G_PLURAL_RELATIONS), &v_word)?)));
}
static SIG__a_relation_not_a_place: rt::Sig = rt::Sig { name: "_a_relation_not_a_place", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// The person a line is going to see, with the words that belong to them, or "".
///
/// "im off to my brothers tonight" and "we are going to my in laws" name a person, and a person
/// is not a destination - but the visit is still something to answer, and the shrug ("Worth
/// doing. What would you like help with first?") is not it. The words after "to" are kept as the
/// trip's place so `_as_a_visit` can say them back as theirs, and a visit said as the purpose of
/// the journey ("visiting my parents this weekend", "im going to see my sister on sunday") names
/// no place at all, so it is read from the line itself.
pub fn _a_person_visited(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_who = V::Undef;
    let mut v_phrase = V::Undef;
    if rt::truthy(&rt::method(&rt::g(crate::memory::not_a_trip::n::G_IN_A_CARING_PLACE), "search", &[rt::str(&{ let o3 = v_line.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_who = crate::memory::not_a_trip::the_visit(&[v_line.clone()])?;
    if rt::truthy(&v_who) {
        return Ok(v_who.clone());
    }
    v_phrase = self::_places(&[v_line.clone(), V::Bool(true)])?;
    return Ok(if (rt::truthy(&v_phrase) && rt::truthy(&self::_a_relation_not_a_place(&[v_phrase.clone()])?)) { v_phrase.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__a_person_visited: rt::Sig = rt::Sig { name: "_a_person_visited", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The place a line says it is going to, in the person's own casing, or "".
///
/// With a_visit the relation fence below stands aside: a person is not a place, and the visit
/// answer needs the words to say back ("my brothers"), not the trip card that names a town.
pub fn _places(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_a_visit = a[1].clone();
    let mut v_booked = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_place = V::Undef;
    let mut v_low = V::Undef;
    let mut v_head = V::Undef;
    let mut v_bare_place = V::Undef;
    v_booked = rt::method(&rt::g(n::G_BOOKED), "search", &[v_line.clone()], &[])?;
    if (rt::truthy(&v_booked) && rt::truthy(&self::_the_thing_booked(&[self::_low(&[rt::slice(&rt::str(&v_line), &rt::method(&v_booked, "end", &[], &[])?, &V::None, &V::None)?])?])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l5: for x4 in rt::iter(&V::tuple(vec![rt::g(n::G_TO_PLACE), rt::g(n::G_BOOKED_IN_PLACE), rt::g(n::G_BOOKED_IN_WHEN), rt::g(n::G_BOOKED_PLACE), rt::g(n::G_IN_PLACE)]))? {
        v_pattern = x4;
        v_found = rt::method(&v_pattern, "search", &[v_line.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l5;
        }
        v_words = V::list({ let mut l6: Vec<V> = Vec::new();
        for x7 in rt::iter(&rt::split(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)? {
        let v_w = x7;
        if !rt::truthy(&v_w) { continue; }
        l6.push(v_w.clone());
        }
l6 });
        v_kept = V::list(vec![]);
        'l9: for x8 in rt::iter(&v_words)? {
            v_word = x8;
            v_bare = rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 4 /* ,.;:!? */).clone()], &[])?;
            if (!rt::truthy(&v_kept) && rt::contains(rt::k(K + 5), &v_bare)?) {
                let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
                continue 'l9;
            }
            if (!rt::truthy(&v_kept) && (rt::contains(&rt::g(n::G_NOT_A_PLACE), &v_bare)? || rt::contains(&rt::g(n::G_MONTHS), &v_bare)? || rt::contains(&rt::g(n::G_DAYS), &v_bare)? || rt::contains(&rt::g(n::G_SEASON), &v_bare)? || rt::contains(&rt::g(n::G_STOP_AFTER), &v_bare)?)) {
                break 'l9;
            }
            if (rt::truthy(&v_kept) && (rt::contains(&rt::g(n::G_MONTHS), &v_bare)? || rt::contains(&rt::g(n::G_DAYS), &v_bare)? || rt::contains(&rt::g(n::G_SEASON), &v_bare)? || rt::contains(&rt::g(n::G_STOP_AFTER), &v_bare)? || rt::contains(rt::k(K + 6), &v_bare)?)) {
                break 'l9;
            }
            let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
        }
        v_place = rt::method(&rt::method(rt::k(K + 2 /*   */), "join", &[v_kept.clone()], &[])?, "strip", &[rt::k(K + 7 /*  ,.;:!? */).clone()], &[])?;
        v_low = rt::lower(&v_place)?;
        v_head = V::list({ let mut l10: Vec<V> = Vec::new();
        for x11 in rt::iter(&rt::split(&v_low)?)? {
        let v_word = x11;
        if !!rt::contains(rt::k(K + 5), &v_word)? { continue; }
        l10.push(v_word.clone());
        }
l10 });
        if (rt::truthy(&v_head) && (rt::contains(&rt::g(n::G_TIME_WORD), &rt::index(&v_head, &V::Int(0))?)? || rt::truthy(&rt::method(&rt::g(n::G_DURATION), "match", &[v_low.clone()], &[])?))) {
            continue 'l5;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_TRIP), "match", &[v_low.clone()], &[])?) {
            continue 'l5;
        }
        if rt::truthy(&crate::memory::not_a_trip::not_a_destination(&[v_words.clone(), v_place.clone()])?) {
            continue 'l5;
        }
        if (!rt::truthy(&v_place) || rt::contains(&rt::g(n::G_NOT_A_PLACE), &v_low)? || rt::contains(&rt::g(n::G_MONTHS), &v_low)? || rt::contains(&rt::g(n::G_DAYS), &v_low)? || rt::meets(&rt::g(n::G_SEASON), &rt::b(B::set, &[rt::split(&v_low)?], &[])?)?) {
            continue 'l5;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_CARING_PLACE_HEAD), "match", &[v_low.clone()], &[])?) {
            continue 'l5;
        }
        v_bare_place = rt::b(B::re_sub, &[rt::k(K + 8 /* ^(?:the|a|an)\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), v_low.clone()], &[])?;
        if (rt::contains(&rt::g(n::G_NOT_A_PLACE), &v_bare_place)? || rt::contains(&rt::g(n::G_MONTHS), &v_bare_place)? || rt::contains(&rt::g(n::G_DAYS), &v_bare_place)?) {
            continue 'l5;
        }
        if (!rt::truthy(&v_a_visit) && rt::truthy(&self::_a_relation_not_a_place(&[v_low.clone()])?)) {
            continue 'l5;
        }
        if (rt::contains(rt::k(K + 5), &v_low)? || rt::lt(&V::int(rt::len(&v_low)?), &V::Int(3))?) {
            continue 'l5;
        }
        if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 9 /* \\bbook */).clone(), v_line.clone(), V::Int(2)], &[])?) && (rt::truthy(&self::_the_thing_booked(&[v_low.clone()])?) || rt::truthy(&self::_a_thing_booked_for_when(&[v_low.clone()])?))) {
            continue 'l5;
        }
        return Ok(v_place.clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__places: rt::Sig = rt::Sig { name: "_places", params: &["line", "a_visit"], positional: 2, vararg: false, kwarg: false };

/// Whether the words name the thing that was booked rather than somewhere to go.
pub fn _the_thing_booked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&rt::split(&v_low)?)? {
    let v_w = x13;
    if !!rt::contains(rt::k(K + 10), &v_w)? { continue; }
    l12.push(v_w.clone());
    }
l12 });
    return Ok(V::Bool((rt::truthy(&v_words) && rt::contains(&rt::g(n::G_BOOKED_THING), &rt::index(&v_words, &V::Int(0))?)?)));
}
static SIG__the_thing_booked: rt::Sig = rt::Sig { name: "_the_thing_booked", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// Whether the words name the thing booked, where a date and not a place follows it.
pub fn _a_thing_booked_for_when(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&rt::split(&v_low)?)? {
    let v_w = x15;
    if !!rt::contains(rt::k(K + 10), &v_w)? { continue; }
    l14.push(v_w.clone());
    }
l14 });
    return Ok(V::Bool((rt::truthy(&v_words) && rt::contains(&rt::g(n::G_STAY_THING), &rt::index(&v_words, &V::Int(0))?)?)));
}
static SIG__a_thing_booked_for_when: rt::Sig = rt::Sig { name: "_a_thing_booked_for_when", params: &["low"], positional: 1, vararg: false, kwarg: false };

pub fn _month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_word = V::Undef;
    'l17: for x16 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[self::_low(&[v_line.clone()])?], &[])?)? {
        v_word = x16;
        if rt::contains(&rt::g(n::G_MONTHS), &v_word)? {
            return Ok(v_word.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__month: rt::Sig = rt::Sig { name: "_month", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The date the line gives without naming a month ("next month"), or "".
pub fn _when_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_day = V::Undef;
    v_said = rt::str(&{ let o18 = v_line.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 0 /*  */).clone() } });
    v_found = rt::method(&rt::g(n::G_A_WHEN_PHRASE), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?)?], &[])?);
    }
    v_day = rt::method(&rt::g(n::G_BARE_DAY), "search", &[v_said.clone()], &[])?;
    return Ok(if rt::truthy(&v_day) { rt::lower(&rt::method(&v_day, "group", &[V::Int(1)], &[])?)? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__when_phrase: rt::Sig = rt::Sig { name: "_when_phrase", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _who(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_bare = V::Undef;
    v_found = rt::method(&rt::g(n::G_WITH_WHO), "search", &[v_line.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(rt::method(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 7 /*  ,.;:!? */).clone()], &[])?);
    }
    v_bare = rt::method(&rt::g(n::G_BARE_WHO), "match", &[v_line.clone()], &[])?;
    return Ok(if rt::truthy(&v_bare) { rt::method(&rt::method(&v_bare, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 7 /*  ,.;:!? */).clone()], &[])? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__who: rt::Sig = rt::Sig { name: "_who", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _how_long(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_bare = V::Undef;
    v_found = rt::method(&rt::g(n::G_FOR_HOW_LONG), "search", &[v_line.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(rt::method(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 7 /*  ,.;:!? */).clone()], &[])?);
    }
    v_bare = rt::method(&rt::g(n::G_JUST_HOW_LONG), "match", &[rt::method(&v_line, "strip", &[rt::k(K + 11 /*  .,;:!? */).clone()], &[])?], &[])?;
    if rt::truthy(&v_bare) {
        return Ok(rt::strip(&{ let o19 = rt::method(&v_bare, "group", &[V::Int(1)], &[])?; if rt::truthy(&o19) { o19 } else { rt::method(&v_bare, "group", &[V::Int(2)], &[])? } })?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__how_long: rt::Sig = rt::Sig { name: "_how_long", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _how_getting_there(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_BY), "search", &[v_line.clone()], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__how_getting_there: rt::Sig = rt::Sig { name: "_how_getting_there", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether a week there is a week of beach days: a coast, or a place famous for one.
///
/// A place nobody named on the list is given the general week note, which says nothing about
/// beaches or hills, so a guess about Scotland cannot promise sand.
pub fn _by_the_sea(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[rt::split(&rt::method(&self::_low(&[v_place.clone()])?, "replace", &[rt::k(K + 12 /* - */).clone(), rt::k(K + 2 /*   */).clone()], &[])?)?], &[])?;
    return Ok(V::Bool(rt::meets(&v_words, &rt::bit_or(&rt::g(n::G_SEA_PLACES), &rt::const_set(rt::k(K + 13), true))?)?));
}
static SIG__by_the_sea: rt::Sig = rt::Sig { name: "_by_the_sea", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// Whether the knowledge base has a card of its own for this place.
///
/// A card is the better answer to the trip itself - "In Rome: the Colosseum with a timed ticket,
/// the Pantheon..." names what to see, where a note about the month does not - so the trip reader
/// stands back for those places and lets the card answer. It walks in again on the next turn,
/// for the detail the card does not cover (how long, the drive, what to pack), because the store
/// keeps the plan. bot/knowledge/travel.py draws the line: the cities it has a card for, and the
/// countries it has one for, are the places a "going to X" line is already answered about.
pub fn _a_carded_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_name = V::Undef;
    let mut v_table = V::Undef;
    let r20: Result<(), rt::Exc> = 't20: {
        let _ = rt::tr!('t20, rt::import_from(crate::knowledge::ID, "travel"));
        Ok(())
    };
    if let Err(e20) = r20 {
        {
            return Ok(V::Bool(false));
        }
    }
    v_key = rt::strip(&self::_low(&[v_place.clone()])?)?;
    if rt::truthy(&rt::method(&v_key, "startswith", &[rt::k(K + 14 /* the  */).clone()], &[])?) {
        v_key = rt::slice(&v_key, &V::Int(4), &V::None, &V::None)?;
    }
    'l22: for x21 in rt::iter(rt::k(K + 15))? {
        v_name = x21;
        v_table = { let o24 = rt::b(B::getattr_, &[V::Module(crate::knowledge::travel::ID), v_name.clone(), V::None], &[])?; if rt::truthy(&o24) { o24 } else { V::dict(rt::Dict::default()) } };
        if rt::contains(&V::set({ let mut t25 = rt::Set::default();
        for x26 in rt::iter(&v_table)? {
        let v_other = x26;
        let y25 = rt::lower(&rt::str(&v_other))?;
        rt::set_put(&mut t25, y25)?;
        }
t25 }), &v_key)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_carded_place: rt::Sig = rt::Sig { name: "_a_carded_place", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// The trip the conversation is on, with its place put right, or None.
///
/// "we moved it to florence" is not a trip of its own: it is the trip already in the chat, moved.
/// The month, who and how long come from that trip, so the reply says Florence in June rather
/// than asking when it is, and the store keeps the new place (`facts` moves the plan). With no
/// trip in the chat the place is all there is, and the reply asks the one thing a friend would.
pub fn a_moved_destination(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_place = V::Undef;
    let mut v_live = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&v_line) || rt::contains(&v_line, rt::k(K + 16 /* ? */))?) {
        return Ok(V::None);
    }
    v_place = crate::memory::facts::a_moved_place(&[v_line.clone()])?;
    if !rt::truthy(&v_place) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_last_line_named_an_animal(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_live = self::_the_trip_so_far(&[v_memory.clone()])?;
    if !rt::truthy(&v_live) {
        return Ok({ let mut d27 = rt::Dict::default();
rt::dict_put(&mut d27, rt::k(K + 17 /* place */).clone(), v_place.clone())?;
rt::dict_put(&mut d27, rt::k(K + 18 /* month */).clone(), rt::k(K + 0 /*  */).clone())?;
rt::dict_put(&mut d27, rt::k(K + 19 /* when */).clone(), rt::k(K + 0 /*  */).clone())?;
rt::dict_put(&mut d27, rt::k(K + 20 /* who */).clone(), rt::k(K + 0 /*  */).clone())?;
rt::dict_put(&mut d27, rt::k(K + 21 /* how_long */).clone(), rt::k(K + 0 /*  */).clone())?;
rt::dict_put(&mut d27, rt::k(K + 22 /* by */).clone(), rt::k(K + 0 /*  */).clone())?;
V::dict(d27) });
    }
    if rt::eq(&self::_low(&[self::_cap(&[{ let o28 = rt::get(&v_live, rt::k(K + 17 /* place */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 0 /*  */).clone() } }])?])?, &self::_low(&[v_place.clone()])?) {
        return Ok(V::None);
    }
    let _ = self::_keep_the_new_place(&[v_memory.clone(), v_place.clone(), { let o29 = rt::get(&v_live, rt::k(K + 17 /* place */))?; if rt::truthy(&o29) { o29 } else { rt::k(K + 0 /*  */).clone() } }, v_line.clone()])?;
    return Ok(rt::b(B::dict, &[v_live.clone()], &[("place", v_place.clone())])?);
}
static SIG_a_moved_destination: rt::Sig = rt::Sig { name: "a_moved_destination", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line before this one gave an animal a name or asked about one.
///
/// Read through `facts.extract`, so every shape of naming an animal counts ("my dog is called
/// rex", "we're getting a puppy called Biscuit") and a line about anything else does not.
pub fn _the_last_line_named_an_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_words = V::Undef;
    let mut v_found = V::Undef;
    v_turns = V::list({ let mut l30: Vec<V> = Vec::new();
    for x31 in rt::iter(&{ let o32 = rt::get(&v_memory, rt::k(K + 23 /* turns */))?; if rt::truthy(&o32) { o32 } else { V::list(vec![]) } })? {
    let v_turn = x31;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l30.push(v_turn.clone());
    }
l30 });
    v_said = rt::k(K + 0 /*  */).clone();
    'l34: for x33 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x33;
        v_words = rt::get(&v_turn, rt::k(K + 24 /* user */))?;
        if (rt::isa(&v_words, &[B::str]) && rt::truthy(&rt::strip(&v_words)?)) {
            v_said = v_words.clone();
            break 'l34;
        }
    }
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_found = crate::memory::facts::extract(&[v_said.clone(), V::Bool(false)])?;
    return Ok(V::Bool((rt::truthy(&rt::get(&v_found, rt::k(K + 25 /* pets */))?) || rt::truthy(&rt::get(&v_found, rt::k(K + 26 /* pets_gone */))?))));
}
static SIG__the_last_line_named_an_animal: rt::Sig = rt::Sig { name: "_the_last_line_named_an_animal", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The store keeps the place the trip is going to now, in place of the one it left.
///
/// The trip is already in the chat, so the plan is the same plan with a new destination: "we are
/// going to cornwall in august" then "no we changed it to devon" is a week in Devon, and the next
/// line that names nothing ("what should we do there") has to be read against Devon.
///
/// Only the trip's own entries move. Everything else the chat has been told stays where it was -
/// "my sister is coming in june" is not a holiday, and the store still has to be able to say
/// "you are going to Devon in August, and your sister is coming in June".
pub fn _keep_the_new_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_place = a[1].clone();
    let mut v_old = a[2].clone();
    let mut v_said = a[3].clone();
    let mut v_known = V::Undef;
    let mut v_old_place = V::Undef;
    let mut v_log = V::Undef;
    v_known = crate::memory::user(&[v_memory.clone()])?;
    v_old_place = rt::strip(&rt::str(&{ let o35 = v_old.clone(); if rt::truthy(&o35) { o35 } else { rt::k(K + 0 /*  */).clone() } }))?;
    let w36 = self::_the_place_put_right(&[rt::get(&v_known, rt::k(K + 27 /* places */))?, v_old_place.clone(), v_place.clone()])?;
    rt::set_index(&v_known, rt::k(K + 27 /* places */), w36)?;
    let w37 = self::_the_place_put_right(&[rt::get(&v_known, rt::k(K + 28 /* plans */))?, v_old_place.clone(), v_place.clone()])?;
    rt::set_index(&v_known, rt::k(K + 28 /* plans */), w37)?;
    let w40 = 'n38: {     for x39 in rt::iter(&rt::index(&v_known, rt::k(K + 28 /* plans */))?)? {
    let v_entry = x39;
    if !rt::contains(&self::_low(&[v_entry.clone()])?, &self::_low(&[v_place.clone()])?)? { continue; }
    break 'n38 v_entry.clone();
    }
v_place.clone() };
    rt::set_index(&v_known, rt::k(K + 29 /* plan */), w40)?;
    v_log = rt::get(&v_memory, rt::k(K + 30 /* facts_log */))?;
    if !rt::isa(&v_log, &[B::list]) {
        let q41 = V::list(vec![]);
        v_log = q41.clone();
        let w42 = q41.clone();
        rt::set_index(&v_memory, rt::k(K + 30 /* facts_log */), w42)?;
    }
    let _ = rt::method(&v_log, "append", &[{ let mut d43 = rt::Dict::default();
rt::dict_put(&mut d43, rt::k(K + 31 /* key */).clone(), rt::k(K + 27 /* places */).clone())?;
rt::dict_put(&mut d43, rt::k(K + 32 /* value */).clone(), v_place.clone())?;
rt::dict_put(&mut d43, rt::k(K + 33 /* turn */).clone(), V::int(rt::len(&{ let o44 = rt::get(&v_memory, rt::k(K + 23 /* turns */))?; if rt::truthy(&o44) { o44 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d43, rt::k(K + 34 /* text */).clone(), v_said.clone())?;
V::dict(d43) }], &[])?;
    let _ = rt::method(&v_log, "append", &[{ let mut d45 = rt::Dict::default();
rt::dict_put(&mut d45, rt::k(K + 31 /* key */).clone(), rt::k(K + 29 /* plan */).clone())?;
rt::dict_put(&mut d45, rt::k(K + 32 /* value */).clone(), v_place.clone())?;
rt::dict_put(&mut d45, rt::k(K + 33 /* turn */).clone(), V::int(rt::len(&{ let o46 = rt::get(&v_memory, rt::k(K + 23 /* turns */))?; if rt::truthy(&o46) { o46 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d45, rt::k(K + 34 /* text */).clone(), v_said.clone())?;
V::dict(d45) }], &[])?;
    Ok(V::None)
}
static SIG__keep_the_new_place: rt::Sig = rt::Sig { name: "_keep_the_new_place", params: &["memory", "place", "old", "said"], positional: 4, vararg: false, kwarg: false };

/// The chat's own list with the destination put right, and every other entry left alone.
///
/// The old place is replaced inside the entry that names it, so "Cornwall in august" becomes
/// "Devon in august" and keeps its month and its place in the list. Entries that name nothing
/// about the trip are copied as they are, and the new place is added only when no entry named the
/// old one.
pub fn _the_place_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entries = a[0].clone();
    let mut v_old = a[1].clone();
    let mut v_place = a[2].clone();
    let mut v_kept = V::Undef;
    let mut v_put_right = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_text = V::Undef;
    v_kept = V::list(vec![]);
    v_put_right = V::Bool(false);
    'l48: for x47 in rt::iter(&if rt::isa(&v_entries, &[B::list]) { v_entries.clone() } else { V::list(vec![]) })? {
        v_entry = x47;
        v_text = rt::strip(&rt::str(&{ let o49 = v_entry.clone(); if rt::truthy(&o49) { o49 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if !rt::truthy(&v_text) {
            continue 'l48;
        }
        if (rt::truthy(&v_old) && rt::contains(&self::_low(&[v_text.clone()])?, &self::_low(&[v_old.clone()])?)?) {
            v_text = rt::b(B::re_sub, &[rt::b(B::re_escape, &[v_old.clone()], &[])?, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["_m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_place = v_place.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v__m = a[0].clone();
            Ok(v_place.clone())
}) }, v_text.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
            v_put_right = V::Bool(true);
        }
        if !rt::contains(&v_kept, &v_text)? {
            let _ = rt::method(&v_kept, "append", &[v_text.clone()], &[])?;
        }
    }
    if (!rt::truthy(&v_put_right) && !rt::contains(&v_kept, &v_place)?) {
        let _ = rt::method(&v_kept, "append", &[v_place.clone()], &[])?;
    }
    return Ok(v_kept.clone());
}
static SIG__the_place_put_right: rt::Sig = rt::Sig { name: "_the_place_put_right", params: &["entries", "old", "place"], positional: 3, vararg: false, kwarg: false };

/// The trip this line states, as {place, month, who, how_long, by}, or None.
///
/// A trip is a going to a place that is not one of the everyday ones, in a line that is not a
/// question and not a trip already taken. Everything the line does not say is "".
pub fn a_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_cards = a[2].clone();
    let mut v_line = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_low = V::Undef;
    let mut v_visit = V::Undef;
    let mut v_place = V::Undef;
    v_line = rt::strip(&rt::str(&{ let o50 = v_text.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&v_line, "endswith", &[rt::k(K + 16 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    v_kind = crate::memory::ack::reads_as_a_trip(&[v_line.clone()])?;
    if (rt::truthy(&v_kind) && !rt::eq_str(&v_kind, "trip")) {
        return Ok(V::None);
    }
    v_low = self::_low(&[v_line.clone()])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_EVERYDAY_TRIP), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ON_A), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 36 /* \\bwent\\b|\\bhave been\\b|\\bwas in\\b|\\blast year\\b */).clone(), v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 37).clone(), v_low.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 38 /* \\b(?:we're|were|we are|i'm|im|i am)\\b */).clone(), v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_visit = self::_a_person_visited(&[v_line.clone()])?;
    if rt::truthy(&v_visit) {
        return Ok({ let mut d51 = rt::Dict::default();
rt::dict_put(&mut d51, rt::k(K + 17 /* place */).clone(), v_visit.clone())?;
rt::dict_put(&mut d51, rt::k(K + 18 /* month */).clone(), self::_month(&[v_low.clone()])?)?;
rt::dict_put(&mut d51, rt::k(K + 19 /* when */).clone(), self::_when_phrase(&[v_low.clone()])?)?;
rt::dict_put(&mut d51, rt::k(K + 20 /* who */).clone(), self::_who(&[v_low.clone()])?)?;
rt::dict_put(&mut d51, rt::k(K + 21 /* how_long */).clone(), self::_how_long(&[v_low.clone()])?)?;
rt::dict_put(&mut d51, rt::k(K + 22 /* by */).clone(), rt::k(K + 0 /*  */).clone())?;
rt::dict_put(&mut d51, rt::k(K + 39 /* visit */).clone(), V::Bool(true))?;
rt::dict_put(&mut d51, rt::k(K + 40 /* meal */).clone(), V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_MEAL), "search", &[v_low.clone()], &[])?)))?;
rt::dict_put(&mut d51, rt::k(K + 41 /* baby */).clone(), V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_NEW_BABY), "search", &[v_low.clone()], &[])?)))?;
V::dict(d51) });
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_GOING), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GOING_BARE), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_place = self::_places(&[v_line.clone(), V::Bool(false)])?;
    if !rt::truthy(&v_place) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_cards) && rt::truthy(&self::_a_carded_place(&[v_place.clone()])?) && !(rt::truthy(&rt::method(&rt::g(n::G_BOOKED_DONE), "search", &[v_low.clone()], &[])?) && (rt::truthy(&self::_month(&[v_low.clone()])?) || rt::truthy(&self::_when_phrase(&[v_low.clone()])?)))) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::get(&crate::memory::facts::extract(&[v_line.clone(), V::Bool(false)])?, rt::k(K + 42 /* name */))?) {
        return Ok(V::None);
    }
    return Ok({ let mut d52 = rt::Dict::default();
rt::dict_put(&mut d52, rt::k(K + 17 /* place */).clone(), v_place.clone())?;
rt::dict_put(&mut d52, rt::k(K + 18 /* month */).clone(), self::_month(&[v_low.clone()])?)?;
rt::dict_put(&mut d52, rt::k(K + 19 /* when */).clone(), self::_when_phrase(&[v_low.clone()])?)?;
rt::dict_put(&mut d52, rt::k(K + 20 /* who */).clone(), self::_who(&[v_low.clone()])?)?;
rt::dict_put(&mut d52, rt::k(K + 21 /* how_long */).clone(), self::_how_long(&[v_low.clone()])?)?;
rt::dict_put(&mut d52, rt::k(K + 22 /* by */).clone(), self::_how_getting_there(&[v_low.clone()])?)?;
V::dict(d52) });
}
static SIG_a_trip: rt::Sig = rt::Sig { name: "a_trip", params: &["text", "memory", "cards"], positional: 3, vararg: false, kwarg: false };

/// The (place, when) a line says it has booked, or ("", "").
///
/// "we booked a cottage in cornwall for august" is a trip to Cornwall in August, and the store
/// reads only the shape a trip is said in ("im going to cornwall in august"), so it kept nothing
/// and "where are we going" answered "You haven't said - where are you going?". A booking is the
/// same trip said as a thing already done.
pub fn the_trip_they_booked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_place = V::Undef;
    v_said = rt::str(&{ let o53 = v_text.clone(); if rt::truthy(&o53) { o53 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&rt::method(&rt::g(n::G_BOOKED), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 43).clone());
    }
    v_place = self::_places(&[v_said.clone(), V::Bool(false)])?;
    if !rt::truthy(&v_place) {
        return Ok(rt::k(K + 43).clone());
    }
    return Ok(V::tuple(vec![v_place.clone(), { let o54 = self::_month(&[v_said.clone()])?; if rt::truthy(&o54) { o54 } else { self::_when_phrase(&[v_said.clone()])? } }]));
}
static SIG_the_trip_they_booked: rt::Sig = rt::Sig { name: "the_trip_they_booked", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The trip the conversation is on, from the plan the store keeps, or None.
///
/// The plan is kept as the phrase the person said it in ("Cornwall in August"), so the parts are
/// read from the line it came from - a plan can be a trip without the phrase saying so.
pub fn _the_trip_so_far(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_facts = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_latest = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_said = V::Undef;
    let mut v_trip = V::Undef;
    let mut v_turn = V::Undef;
    v_facts = crate::memory::user(&[v_memory.clone()])?;
    v_plans = V::list({ let mut l55: Vec<V> = Vec::new();
    for x56 in rt::iter(&{ let o57 = rt::get(&v_facts, rt::k(K + 28 /* plans */))?; if rt::truthy(&o57) { o57 } else { V::list(vec![]) } })? {
    let v_p = x56;
    if !(rt::isa(&v_p, &[B::str]) && rt::truthy(&rt::strip(&v_p)?)) { continue; }
    l55.push(v_p.clone());
    }
l55 });
    v_latest = rt::get(&v_facts, rt::k(K + 29 /* plan */))?;
    if (rt::isa(&v_latest, &[B::str]) && rt::truthy(&rt::strip(&v_latest)?)) {
        let _ = rt::method(&v_plans, "append", &[v_latest.clone()], &[])?;
    }
    'l59: for x58 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_plans, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_plan = x58;
        v_said = { let o60 = crate::memory::plan_line(&[v_memory.clone(), v_plan.clone()])?; if rt::truthy(&o60) { o60 } else { v_plan.clone() } };
        v_trip = self::a_trip(&[v_said.clone(), v_memory.clone(), V::Bool(false)])?;
        if rt::truthy(&v_trip) {
            let w61 = v_plan.clone();
            rt::set_index(&v_trip, rt::k(K + 29 /* plan */), w61)?;
            return Ok(v_trip.clone());
        }
    }
    'l64: for x62 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o63 = rt::get(&v_memory, rt::k(K + 23 /* turns */))?; if rt::truthy(&o63) { o63 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x62;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l64;
        }
        v_trip = self::a_trip(&[{ let o65 = rt::get(&v_turn, rt::k(K + 24 /* user */))?; if rt::truthy(&o65) { o65 } else { rt::k(K + 0 /*  */).clone() } }, v_memory.clone(), V::Bool(false)])?;
        if rt::truthy(&v_trip) {
            let w66 = rt::k(K + 0 /*  */).clone();
            rt::set_index(&v_trip, rt::k(K + 29 /* plan */), w66)?;
            return Ok(v_trip.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_trip_so_far: rt::Sig = rt::Sig { name: "_the_trip_so_far", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the bot's last reply ended on a question, so this one must not ask another.
pub fn _asked_last(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(rt::method(&rt::strip(&rt::str(&{ let o67 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o67) { o67 } else { rt::k(K + 0 /*  */).clone() } }))?, "endswith", &[rt::k(K + 16 /* ? */).clone()], &[])?);
}
static SIG__asked_last: rt::Sig = rt::Sig { name: "_asked_last", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The replies already given this conversation, so the same line is not said twice.
pub fn _told(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    v_turns = { let o68 = rt::get(&v_memory, rt::k(K + 23 /* turns */))?; if rt::truthy(&o68) { o68 } else { V::list(vec![]) } };
    return Ok(V::set({ let mut t69 = rt::Set::default();
    for x70 in rt::iter(&v_turns)? {
    let v_t = x70;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    let y69 = self::_low(&[rt::get(&v_t, rt::k(K + 44 /* bot */))?])?;
    rt::set_put(&mut t69, y69)?;
    }
t69 }));
}
static SIG__told: rt::Sig = rt::Sig { name: "_told", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// One of options, never one the bot has just said. Same line and same turn, same pick.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_said_inside = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_seed = V::Undef;
    let mut v_turn = V::Undef;
    v_said = self::_told(&[v_text.clone(), v_memory.clone()])?;
    v_said_inside = rt::method(rt::k(K + 2 /*   */), "join", &[v_said.clone()], &[])?;
    v_turns = { let o71 = rt::get(&v_memory, rt::k(K + 23 /* turns */))?; if rt::truthy(&o71) { o71 } else { V::list(vec![]) } };
    v_fresh = V::list({ let mut l72: Vec<V> = Vec::new();
    for x73 in rt::iter(&v_options)? {
    let v_o = x73;
    if !(!rt::contains(&v_said, &self::_low(&[v_o.clone()])?)? && !(rt::gt(&V::int(rt::len(&v_o)?), &V::Int(15))? && rt::contains(&v_said_inside, &self::_low(&[v_o.clone()])?)?)) { continue; }
    l72.push(v_o.clone());
    }
l72 });
    v_fresh = { let o74 = v_fresh.clone(); if rt::truthy(&o74) { o74 } else { rt::b(B::list, &[v_options.clone()], &[])? } };
    v_seed = V::Int(0);
    'l76: for x75 in rt::iter(&rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x75;
        if rt::isa(&v_turn, &[B::dict]) {
            v_seed = rt::add(&rt::mul(&v_seed, &V::Int(31))?, &rt::b(B::sum, &[rt::generator({ let mut l77: Vec<V> = Vec::new();
            for x78 in rt::iter(&rt::str(&{ let o79 = rt::get(&v_turn, rt::k(K + 24 /* user */))?; if rt::truthy(&o79) { o79 } else { rt::k(K + 0 /*  */).clone() } }))? {
            let v_c = x78;
            l77.push(rt::b(B::ord, &[v_c.clone()], &[])?);
            }
l77 })], &[])?)?;
        }
    }
    v_seed = rt::add(&rt::add(&rt::mul(&v_seed, &V::Int(7919))?, &rt::b(B::sum, &[rt::generator({ let mut l80: Vec<V> = Vec::new();
    for x81 in rt::iter(&rt::str(&{ let o82 = v_text.clone(); if rt::truthy(&o82) { o82 } else { rt::k(K + 0 /*  */).clone() } }))? {
    let v_c = x81;
    l80.push(rt::b(B::ord, &[v_c.clone()], &[])?);
    }
l80 })], &[])?)?, &V::int(rt::len(&v_turns)?))?;
    return Ok(rt::index(&v_fresh, &rt::rem(&v_seed, &V::int(rt::len(&v_fresh)?))?)?);
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["options", "memory", "text"], positional: 3, vararg: false, kwarg: false };

/// Sentences joined as sentences: each one opens with a capital.
pub fn _join(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_parts = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_part = V::Undef;
    v_out = V::list(vec![]);
    'l84: for x83 in rt::iter(&v_parts)? {
        v_part = x83;
        v_part = rt::strip(&rt::str(&{ let o85 = v_part.clone(); if rt::truthy(&o85) { o85 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if rt::truthy(&v_part) {
            let _ = rt::method(&v_out, "append", &[rt::add(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[v_out.clone()], &[])?);
}
static SIG__join: rt::Sig = rt::Sig { name: "_join", params: &["parts"], positional: 1, vararg: false, kwarg: false };

/// Somebody coming along who is not a child: the trip said with them, and the useful ask.
pub fn _with_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_line = a[3].clone();
    let mut v_ask = V::Undef;
    v_ask = self::_pick(&[rt::g(n::G_ASK_WHAT), v_memory.clone(), v_line.clone()])?;
    return Ok(rt::method(rt::k(K + 45 /* {0} with {1}. {2} */), "format", &[self::_mid(&[v_named.clone()])?, rt::lower(&self::_yours(&[v_who.clone()])?)?, rt::add(&rt::method(&rt::slice(&v_ask, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_ask, &V::Int(1), &V::None, &V::None)?)?], &[])?);
}
static SIG__with_them: rt::Sig = rt::Sig { name: "_with_them", params: &["named", "who", "memory", "line"], positional: 4, vararg: false, kwarg: false };

/// The people the person is going with, said back as theirs: "with my mum" -> "with your mum".
///
/// The bot is not the one going, so the person's own word for their family and friends is the
/// one word that has to turn round. A name is left exactly as they said it.
pub fn _yours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    v_words = V::list(vec![]);
    'l88: for x86 in rt::iter(&rt::split(&rt::str(&{ let o87 = v_who.clone(); if rt::truthy(&o87) { o87 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
        v_word = x86;
        v_low = rt::lower(&v_word)?;
        if rt::contains(rt::k(K + 46), &v_low)? {
            let _ = rt::method(&v_words, "append", &[if !rt::eq_str(&v_low, "ours") { rt::k(K + 48 /* your */).clone() } else { rt::k(K + 49 /* yours */).clone() }], &[])?;
        } else {
            if rt::eq_str(&v_low, "mine") {
                let _ = rt::method(&v_words, "append", &[rt::k(K + 49 /* yours */).clone()], &[])?;
            } else {
                let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__yours: rt::Sig = rt::Sig { name: "_yours", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// A place as it reads inside a sentence: "The Isle of Wight" -> "the Isle of Wight".
pub fn _mid(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    v_named = rt::str(&{ let o89 = v_named.clone(); if rt::truthy(&o89) { o89 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(if rt::truthy(&rt::method(&v_named, "startswith", &[rt::k(K + 51 /* The  */).clone()], &[])?) { rt::add(rt::k(K + 14 /* the  */), &rt::slice(&v_named, &V::Int(4), &V::None, &V::None)?)? } else { v_named.clone() });
}
static SIG__mid: rt::Sig = rt::Sig { name: "_mid", params: &["named"], positional: 1, vararg: false, kwarg: false };

/// The place as it is written: "cornwall" -> "Cornwall", "the isle of wight" -> "The Isle of
/// Wight".
pub fn _cap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_position = V::Undef;
    let mut v_word = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o90 = v_text.clone(); if rt::truthy(&o90) { o90 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_text) {
        return Ok(v_text.clone());
    }
    v_words = V::list(vec![]);
    'l92: for x91 in rt::iter(&rt::b(B::enumerate, &[rt::split(&v_text)?], &[])?)? {
        let w93 = x91;
        let u93 = rt::unpack(&w93, 2)?;
        v_position = u93[0].clone();
        v_word = u93[1].clone();
        if (rt::truthy(&v_position) && rt::contains(&rt::g(n::G_SMALL), &rt::lower(&v_word)?)?) {
            let _ = rt::method(&v_words, "append", &[rt::lower(&v_word)?], &[])?;
        } else {
            if rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isalpha", &[], &[])?) {
                let _ = rt::method(&v_words, "append", &[rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?], &[])?;
            } else {
                let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__cap: rt::Sig = rt::Sig { name: "_cap", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The knowledge base's own note on when to go there, or "".
///
/// Its travel data carries the seasons of the cities and countries people ask about, month by
/// month. Cornwall and Devon are not in it and keep the general season below; Thailand and Dubai
/// are, and there the general note is the wrong way round - January is their high season, not
/// their quiet one - so a place it knows is never given a guess about the weather or the prices.
pub fn _seasons_we_know(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_note = V::Undef;
    let mut v_country = V::Undef;
    let r94: Result<(), rt::Exc> = 't94: {
        let _ = rt::tr!('t94, rt::import_from(crate::knowledge::ID, "travel"));
        Ok(())
    };
    if let Err(e94) = r94 {
        {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    v_key = rt::strip(&self::_low(&[{ let o95 = v_place.clone(); if rt::truthy(&o95) { o95 } else { rt::k(K + 0 /*  */).clone() } }])?)?;
    if rt::truthy(&rt::method(&v_key, "startswith", &[rt::k(K + 14 /* the  */).clone()], &[])?) {
        v_key = rt::slice(&v_key, &V::Int(4), &V::None, &V::None)?;
    }
    if !rt::truthy(&v_key) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_note = rt::get(&rt::g(crate::knowledge::travel::n::G_CITY_BEST_TIME), &v_key)?;
    if rt::truthy(&v_note) {
        return Ok(v_note.clone());
    }
    v_country = rt::method(&rt::g(crate::knowledge::travel::n::G_CITY_COUNTRY), "get", &[v_key.clone(), v_key.clone()], &[])?;
    return Ok({ let o97 = rt::get(&rt::g(crate::knowledge::travel::n::G_BEST_TIME), &v_country)?; if rt::truthy(&o97) { o97 } else { { let o96 = rt::get(&rt::g(crate::knowledge::travel::n::G_BEST_TIME), &v_key)?; if rt::truthy(&o96) { o96 } else { rt::k(K + 0 /*  */).clone() } } } });
}
static SIG__seasons_we_know: rt::Sig = rt::Sig { name: "_seasons_we_know", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// The sentence of that note which names their month, or "".
pub fn _their_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_note = a[0].clone();
    let mut v_month = a[1].clone();
    let mut v_sentence = V::Undef;
    let mut v_said = V::Undef;
    'l99: for x98 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 52 /* (?<=[.!?])\\s+ */).clone(), v_note.clone()], &[])?)? {
        v_sentence = x98;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 53 /* \\b */), &v_month)?, rt::k(K + 53 /* \\b */))?, rt::lower(&v_sentence)?], &[])?) {
            v_said = self::_mid(&[rt::strip(&v_sentence)?])?;
            return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__their_month: rt::Sig = rt::Sig { name: "_their_month", params: &["note", "month"], positional: 2, vararg: false, kwarg: false };

/// Whether the knowledge base's own month picks name this place as a place to go then.
///
/// It is the same data that answers "where should I go in January", read the other way round: a
/// month that names the place is a month worth going there, so "lanzarote in january" is not
/// told it is out of season.
pub fn _in_its_season(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_month = a[1].clone();
    let mut v_picks = V::Undef;
    let mut v_row = V::Undef;
    let mut v_key = V::Undef;
    let r100: Result<(), rt::Exc> = 't100: {
        let _ = rt::tr!('t100, rt::import_from(crate::knowledge::ID, "travel"));
        Ok(())
    };
    if let Err(e100) = r100 {
        {
            return Ok(V::Bool(false));
        }
    }
    v_picks = { let o102 = rt::b(B::getattr_, &[V::Module(crate::knowledge::travel::ID), rt::k(K + 54 /* _MONTH_PICKS */).clone(), V::None], &[])?; if rt::truthy(&o102) { o102 } else { V::dict(rt::Dict::default()) } };
    v_row = self::_low(&[{ let o103 = rt::get(&v_picks, &v_month)?; if rt::truthy(&o103) { o103 } else { rt::k(K + 0 /*  */).clone() } }])?;
    if !rt::truthy(&v_row) {
        return Ok(V::Bool(false));
    }
    v_key = rt::strip(&self::_low(&[{ let o104 = v_place.clone(); if rt::truthy(&o104) { o104 } else { rt::k(K + 0 /*  */).clone() } }])?)?;
    if rt::truthy(&rt::method(&v_key, "startswith", &[rt::k(K + 14 /* the  */).clone()], &[])?) {
        v_key = rt::slice(&v_key, &V::Int(4), &V::None, &V::None)?;
    }
    if rt::lt(&V::int(rt::len(&v_key)?), &V::Int(4))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 53 /* \\b */), &rt::b(B::re_escape, &[v_key.clone()], &[])?)?, rt::k(K + 53 /* \\b */))?, v_row.clone()], &[])?)));
}
static SIG__in_its_season: rt::Sig = rt::Sig { name: "_in_its_season", params: &["place", "month"], positional: 2, vararg: false, kwarg: false };

/// Whether this is somewhere the winter is the season, not the off-season.
pub fn _a_winter_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_key = V::Undef;
    v_key = rt::strip(&self::_low(&[{ let o105 = v_place.clone(); if rt::truthy(&o105) { o105 } else { rt::k(K + 0 /*  */).clone() } }])?)?;
    if rt::truthy(&rt::method(&v_key, "startswith", &[rt::k(K + 14 /* the  */).clone()], &[])?) {
        v_key = rt::slice(&v_key, &V::Int(4), &V::None, &V::None)?;
    }
    return Ok(V::Bool({ let mut r106 = false;
    'g106: for x107 in rt::iter(&rt::g(n::G_WINTER_SUN))? {
    let v_word = x107;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 53 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 53 /* \\b */))?, v_key.clone()], &[])?) { r106 = true; break 'g106; }
    }
r106 }));
}
static SIG__a_winter_place: rt::Sig = rt::Sig { name: "_a_winter_place", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// The one useful sentence a friend adds about a trip in that month: the season itself.
pub fn _when_note(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_month = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_booked = a[3].clone();
    let mut v_place = a[4].clone();
    let mut v_known = V::Undef;
    let mut v_notes = V::Undef;
    v_known = self::_seasons_we_know(&[v_place.clone()])?;
    if rt::truthy(&v_known) {
        return Ok(self::_their_month(&[v_known.clone(), v_month.clone()])?);
    }
    if (rt::contains(&rt::g(n::G_QUIET), &v_month)? && (rt::truthy(&self::_a_winter_place(&[v_place.clone()])?) || rt::truthy(&self::_in_its_season(&[v_place.clone(), v_month.clone()])?))) {
        return Ok(self::_pick(&[V::list({ let mut l108: Vec<V> = Vec::new();
        for x109 in rt::iter(&rt::g(n::G_SEASON_NOTES))? {
        let v_n = x109;
        l108.push(rt::method(&v_n, "format", &[], &[("month", self::_cap(&[v_month.clone()])?)])?);
        }
l108 }), v_memory.clone(), v_text.clone()])?);
    }
    if rt::contains(&rt::g(n::G_PEAK), &v_month)? {
        v_notes = if rt::truthy(&v_booked) { rt::g(n::G_PEAK_BOOKED_NOTES) } else { rt::g(n::G_PEAK_NOTES) };
    } else {
        if rt::contains(&rt::g(n::G_BUSY), &v_month)? {
            v_notes = rt::g(n::G_BUSY_NOTES);
        } else {
            if rt::contains(&rt::g(n::G_QUIET), &v_month)? {
                v_notes = rt::g(n::G_QUIET_NOTES);
            } else {
                return Ok(rt::k(K + 0 /*  */).clone());
            }
        }
    }
    return Ok(self::_pick(&[V::list({ let mut l110: Vec<V> = Vec::new();
    for x111 in rt::iter(&v_notes)? {
    let v_n = x111;
    l110.push(rt::method(&v_n, "format", &[], &[("month", self::_cap(&[v_month.clone()])?)])?);
    }
l110 }), v_memory.clone(), v_text.clone()])?);
}
static SIG__when_note: rt::Sig = rt::Sig { name: "_when_note", params: &["month", "memory", "text", "booked", "place"], positional: 5, vararg: false, kwarg: false };

/// The sentence a visit gets for how long it lasts, or "" when the line gave no length.
pub fn _the_visit_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_how_long = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_low = V::Undef;
    if !rt::truthy(&v_how_long) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_low = self::_low(&[v_how_long.clone()])?;
    if rt::contains(&v_low, rt::k(K + 55 /* weekend */))? {
        return Ok(self::_pick(&[rt::g(n::G_VISIT_A_WEEKEND), v_memory.clone(), v_text.clone()])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 56 /* night|\\bday */).clone(), v_low.clone()], &[])?) {
        return Ok(self::_pick(&[rt::g(n::G_VISIT_A_FEW_DAYS), v_memory.clone(), v_text.clone()])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 57 /* week|fortnight|month */).clone(), v_low.clone()], &[])?) {
        return Ok(self::_pick(&[rt::g(n::G_VISIT_A_WEEK), v_memory.clone(), v_text.clone()])?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_visit_length: rt::Sig = rt::Sig { name: "_the_visit_length", params: &["how_long", "memory", "text"], positional: 3, vararg: false, kwarg: false };

/// The sentence about who is going and for how long, if the line said either.
pub fn _who_note(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_how_long = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_place = a[4].clone();
    let mut v_notes = V::Undef;
    v_notes = V::list(vec![]);
    if (rt::truthy(&v_who) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 58 /* \\bkids?\\b|\\bchild|\\bchildren\\b|\\bbaby\\b|\\btoddler */).clone(), v_who.clone()], &[])?)) {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 59 /* \\b(?:two|three|four|five|six|\\d+)\\b */).clone(), v_who.clone()], &[])?) {
            let _ = rt::method(&v_notes, "extend", &[rt::generator({ let mut l112: Vec<V> = Vec::new();
            for x113 in rt::iter(&rt::g(n::G_KIDS_NUMBERED))? {
            let v_n = x113;
            l112.push(rt::method(&v_n, "format", &[], &[("who", v_who.clone())])?);
            }
l112 })], &[])?;
        } else {
            let _ = rt::method(&v_notes, "extend", &[rt::g(n::G_KIDS_NOTES)], &[])?;
        }
    }
    if (rt::truthy(&v_how_long) && rt::contains(&v_how_long, rt::k(K + 55 /* weekend */))?) {
        let _ = rt::method(&v_notes, "extend", &[rt::g(n::G_WEEKEND_NOTES)], &[])?;
    } else {
        if (rt::truthy(&v_how_long) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 56 /* night|\\bday */).clone(), v_how_long.clone()], &[])?)) {
            let _ = rt::method(&v_notes, "extend", &[rt::g(n::G_DAY_NOTES)], &[])?;
        } else {
            if (rt::truthy(&v_how_long) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 57 /* week|fortnight|month */).clone(), v_how_long.clone()], &[])?)) {
                if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 60).clone(), v_how_long.clone()], &[])?) {
                    let _ = rt::method(&v_notes, "extend", &[rt::g(n::G_LONG_NOTES)], &[])?;
                } else {
                    if (rt::is_none(&v_place) || rt::truthy(&self::_by_the_sea(&[v_place.clone()])?)) {
                        let _ = rt::method(&v_notes, "extend", &[rt::g(n::G_WEEK_NOTES)], &[])?;
                    } else {
                        let _ = rt::method(&v_notes, "extend", &[rt::g(n::G_WEEK_NOTES_LAND)], &[])?;
                    }
                }
            }
        }
    }
    if !rt::truthy(&v_notes) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(self::_pick(&[v_notes.clone(), v_memory.clone(), v_text.clone()])?);
}
static SIG__who_note: rt::Sig = rt::Sig { name: "_who_note", params: &["who", "how_long", "memory", "text", "place"], positional: 5, vararg: false, kwarg: false };

/// Both notes, when the month and the people are both worth a sentence.
pub fn _a_note(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_month = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_how_long = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_text = a[4].clone();
    let mut v_booked = a[5].clone();
    let mut v_place = a[6].clone();
    let mut v_parts = V::Undef;
    v_parts = V::list({ let mut l114: Vec<V> = Vec::new();
    for x115 in rt::iter(&V::tuple(vec![self::_when_note(&[v_month.clone(), v_memory.clone(), v_text.clone(), v_booked.clone(), v_place.clone()])?, self::_who_note(&[v_who.clone(), v_how_long.clone(), v_memory.clone(), v_text.clone(), v_place.clone()])?]))? {
    let v_n = x115;
    if !rt::truthy(&v_n) { continue; }
    l114.push(v_n.clone());
    }
l114 });
    return Ok(self::_join(&[v_parts.clone()])?);
}
static SIG__a_note: rt::Sig = rt::Sig { name: "_a_note", params: &["month", "who", "how_long", "memory", "text", "booked", "place"], positional: 7, vararg: false, kwarg: false };

/// Whether the knowledge base has a card for this place, so its own answer keeps the turn.
pub fn _a_known_city(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    v_place = rt::method(&self::_low(&[v_place.clone()])?, "strip", &[rt::k(K + 11 /*  .,;:!? */).clone()], &[])?;
    if !rt::truthy(&v_place) {
        return Ok(V::Bool(false));
    }
    let r116: Result<(), rt::Exc> = 't116: {
        let _ = rt::tr!('t116, rt::import_from(crate::knowledge::travel::ID, "CITIES"));
        Ok(())
    };
    if let Err(e116) = r116 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool((rt::contains(&rt::g(crate::knowledge::travel::n::G_CITIES), &v_place)? || rt::contains(&rt::g(crate::knowledge::travel::n::G_CITIES), &rt::index(&rt::split(&v_place)?, &V::Int(0))?)?)));
}
static SIG__a_known_city: rt::Sig = rt::Sig { name: "_a_known_city", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// The parts of the town the knowledge base says to stay in, or "" when it says none.
pub fn _the_areas_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let r117: Result<(), rt::Exc> = 't117: {
        let _ = rt::tr!('t117, rt::import_from(crate::knowledge::travel::ID, "CITY_AREA"));
        Ok(())
    };
    if let Err(e117) = r117 {
        {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    return Ok(rt::str(&{ let o118 = rt::get(&rt::g(crate::knowledge::travel::n::G_CITY_AREA), &rt::method(&self::_low(&[v_place.clone()])?, "strip", &[rt::k(K + 11 /*  .,;:!? */).clone()], &[])?)?; if rt::truthy(&o118) { o118 } else { rt::k(K + 0 /*  */).clone() } }));
}
static SIG__the_areas_of: rt::Sig = rt::Sig { name: "_the_areas_of", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// The reply to "and somewhere to eat" / "somewhere to stay", or None for anything else.
///
/// Only the two needs the chat can answer: a place to eat and a place for the night. A town the
/// knowledge base has a card for is left to it, so this never takes a good answer away.
pub fn _somewhere_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_eat = V::Undef;
    let mut v_stay = V::Undef;
    let mut v_trip = V::Undef;
    let mut v_place = V::Undef;
    let mut v_understood = V::Undef;
    let mut v_ref = V::Undef;
    let mut v_found = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pool = V::Undef;
    v_eat = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SOMEWHERE_TO_EAT), "search", &[v_line.clone()], &[])?));
    v_stay = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SOMEWHERE_TO_STAY), "search", &[v_line.clone()], &[])?));
    if !(rt::truthy(&v_eat) || rt::truthy(&v_stay)) {
        return Ok(V::None);
    }
    v_trip = { let o120 = self::_the_trip_so_far(&[v_memory.clone()])?; if rt::truthy(&o120) { o120 } else { V::dict(rt::Dict::default()) } };
    v_place = self::_cap(&[self::_as_a_visit(&[rt::str(&{ let o121 = rt::get(&v_trip, rt::k(K + 17 /* place */))?; if rt::truthy(&o121) { o121 } else { rt::k(K + 0 /*  */).clone() } })])?])?;
    if !rt::truthy(&v_place) {
        v_understood = rt::get(&v_memory, rt::k(K + 61 /* understood */))?;
        v_ref = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 62 /* ref */))? } else { V::None };
        if (rt::isa(&v_ref, &[B::dict]) && rt::truthy(&rt::get(&v_ref, rt::k(K + 63 /* there */))?)) {
            v_place = self::_cap(&[rt::str(&rt::index(&v_ref, rt::k(K + 63 /* there */))?)])?;
        }
    }
    if !rt::truthy(&v_place) {
        'l126: for x122 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l123: Vec<V> = Vec::new();
        for x124 in rt::iter(&{ let o125 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 27 /* places */))?; if rt::truthy(&o125) { o125 } else { V::list(vec![]) } })? {
        let v_p = x124;
        if !rt::truthy(&v_p) { continue; }
        l123.push(v_p.clone());
        }
l123 })], &[])?)? {
            v_found = x122;
            v_place = self::_cap(&[rt::str(&v_found)])?;
            break 'l126;
        }
    }
    if !rt::truthy(&v_place) {
        'l131: for x127 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l128: Vec<V> = Vec::new();
        for x129 in rt::iter(&{ let o130 = rt::get(&v_memory, rt::k(K + 23 /* turns */))?; if rt::truthy(&o130) { o130 } else { V::list(vec![]) } })? {
        let v_t = x129;
        if !rt::isa(&v_t, &[B::dict]) { continue; }
        l128.push(v_t.clone());
        }
l128 })], &[])?)? {
            v_turn = x127;
            v_said = self::_places(&[rt::str(&{ let o132 = rt::get(&v_turn, rt::k(K + 24 /* user */))?; if rt::truthy(&o132) { o132 } else { rt::k(K + 0 /*  */).clone() } }), V::Bool(false)])?;
            if rt::truthy(&v_said) {
                v_place = self::_cap(&[v_said.clone()])?;
                break 'l131;
            }
        }
    }
    if (rt::truthy(&v_place) && rt::truthy(&self::_a_known_city(&[v_place.clone()])?) && (rt::truthy(&v_eat) || rt::truthy(&self::_the_areas_of(&[v_place.clone()])?))) {
        return Ok(V::None);
    }
    if rt::truthy(&v_place) {
        v_pool = if rt::truthy(&v_eat) { rt::g(n::G_EAT_WITHOUT_A_CARD) } else { rt::g(n::G_STAY_WITHOUT_A_CARD) };
        return Ok(self::_pick(&[V::list({ let mut l133: Vec<V> = Vec::new();
        for x134 in rt::iter(&v_pool)? {
        let v_line = x134;
        l133.push(rt::method(&v_line, "format", &[], &[("place", self::_mid(&[v_place.clone()])?)])?);
        }
l133 }), v_memory.clone(), v_line.clone()])?);
    }
    if rt::truthy(&self::_asked_last(&[v_memory.clone()])?) {
        return Ok(self::_pick(&[rt::b(B::list, &[if rt::truthy(&v_eat) { rt::g(n::G_EAT_ADVICE) } else { rt::g(n::G_STAY_ADVICE) }], &[])?, v_memory.clone(), v_line.clone()])?);
    }
    return Ok(self::_pick(&[rt::b(B::list, &[if rt::truthy(&v_eat) { rt::g(n::G_EAT_WITHOUT_A_TOWN) } else { rt::g(n::G_STAY_WITHOUT_A_TOWN) }], &[])?, v_memory.clone(), v_line.clone()])?);
}
static SIG__somewhere_for: rt::Sig = rt::Sig { name: "_somewhere_for", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The trip said as a kind rather than a place: "a weekend away", "a week away".
pub fn _the_kind_of_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_how_long = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_low(&[v_how_long.clone()])?;
    if rt::contains(&v_said, rt::k(K + 55 /* weekend */))? {
        return Ok(rt::k(K + 64 /* a weekend away */).clone());
    }
    if rt::contains(&v_said, rt::k(K + 65 /* fortnight */))? {
        return Ok(rt::k(K + 66 /* a fortnight away */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 67 /* \\bweek */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::k(K + 68 /* a week away */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 69 /* \\bmonth */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::k(K + 70 /* a month away */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 71 /* \\bday */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::k(K + 72 /* a few days away */).clone());
    }
    return Ok(rt::k(K + 64 /* a weekend away */).clone());
}
static SIG__the_kind_of_trip: rt::Sig = rt::Sig { name: "_the_kind_of_trip", params: &["how_long"], positional: 1, vararg: false, kwarg: false };

/// True for the month the knowledge base's warm-week list gets wrong for a cold place.
pub fn _the_warm_week_is_out_of_season(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_month = a[0].clone();
    return Ok(V::Bool(rt::contains(&rt::g(n::G_OUT_OF_SEASON), &rt::strip(&self::_low(&[{ let o135 = v_month.clone(); if rt::truthy(&o135) { o135 } else { rt::k(K + 0 /*  */).clone() } }])?)?)?));
}
static SIG__the_warm_week_is_out_of_season: rt::Sig = rt::Sig { name: "_the_warm_week_is_out_of_season", params: &["month"], positional: 1, vararg: false, kwarg: false };

/// True when the "place" the trip reading found is a thing they are going to, not a town.
pub fn _an_event_not_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_bare = V::Undef;
    let mut v_word = V::Undef;
    v_bare = rt::strip(&self::_low(&[{ let o136 = v_place.clone(); if rt::truthy(&o136) { o136 } else { rt::k(K + 0 /*  */).clone() } }])?)?;
    'l138: for x137 in rt::iter(rt::k(K + 73))? {
        v_word = x137;
        if rt::truthy(&rt::method(&v_bare, "startswith", &[v_word.clone()], &[])?) {
            v_bare = rt::slice(&v_bare, &V::int(rt::len(&v_word)?), &V::None, &V::None)?;
            break 'l138;
        }
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_AN_EVENT_NOT_A_PLACE), &v_bare)?));
}
static SIG__an_event_not_a_place: rt::Sig = rt::Sig { name: "_an_event_not_a_place", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// The trip a packing question belongs to, or None.
///
/// Read by `answers` before it takes the line, so a bag written down for a baby does not answer
/// a question about a weekend away. The line itself has to be a packing question, the chat has
/// to be on a trip, and nothing in the recent lines may mention a baby: when one does, the
/// question is about that baby and every module is free to answer it.
///
/// The reading and the reply have to agree about which packing questions are the trip's, or the
/// answer module stands down for a line nothing else will take: `what should i pack for the
/// flight` after a trip to Rome lost the boarding-pass answer to a search hedge, because this
/// reading said "the trip" and `_a_detail` then refused the tail. The tail is read here with the
/// same test, so a question about something else to pack for keeps its own card.
pub fn a_packing_question_about_the_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_live = V::Undef;
    let mut v_said = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_place = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_line = self::_low(&[v_text.clone()])?;
    v_found = if rt::truthy(&v_line) { rt::method(&rt::g(n::G_PACKING), "search", &[v_line.clone()], &[])? } else { V::None };
    if (!rt::truthy(&v_found) || rt::truthy(&rt::method(&rt::g(n::G_A_BABY), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l141: for x139 in rt::iter(&rt::slice(&{ let o140 = rt::get(&v_memory, rt::k(K + 23 /* turns */))?; if rt::truthy(&o140) { o140 } else { V::list(vec![]) } }, &V::Int(-6), &V::None, &V::None)?)? {
        v_turn = x139;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::method(&rt::g(n::G_A_BABY), "search", &[self::_low(&[rt::get(&v_turn, rt::k(K + 24 /* user */))?])?], &[])?)) {
            return Ok(V::None);
        }
    }
    v_live = self::_the_trip_so_far(&[v_memory.clone()])?;
    if !rt::truthy(&v_live) {
        'l146: for x142 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l143: Vec<V> = Vec::new();
        for x144 in rt::iter(&rt::slice(&{ let o145 = rt::get(&v_memory, rt::k(K + 23 /* turns */))?; if rt::truthy(&o145) { o145 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
        let v_t = x144;
        if !rt::isa(&v_t, &[B::dict]) { continue; }
        l143.push(v_t.clone());
        }
l143 })], &[])?)? {
            v_turn = x142;
            v_said = self::_low(&[rt::get(&v_turn, rt::k(K + 24 /* user */))?])?;
            if (rt::truthy(&rt::method(&rt::g(n::G_WEEKEND_AWAY), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::strip(&v_said)?, "endswith", &[rt::k(K + 16 /* ? */).clone()], &[])?)) {
                v_live = { let mut d147 = rt::Dict::default();
rt::dict_put(&mut d147, rt::k(K + 17 /* place */).clone(), rt::k(K + 0 /*  */).clone())?;
rt::dict_put(&mut d147, rt::k(K + 18 /* month */).clone(), self::_month(&[v_said.clone()])?)?;
rt::dict_put(&mut d147, rt::k(K + 19 /* when */).clone(), rt::k(K + 0 /*  */).clone())?;
rt::dict_put(&mut d147, rt::k(K + 20 /* who */).clone(), self::_who(&[v_said.clone()])?)?;
rt::dict_put(&mut d147, rt::k(K + 21 /* how_long */).clone(), { let o148 = self::_how_long(&[v_said.clone()])?; if rt::truthy(&o148) { o148 } else { rt::k(K + 74 /* a weekend */).clone() } })?;
rt::dict_put(&mut d147, rt::k(K + 22 /* by */).clone(), rt::k(K + 0 /*  */).clone())?;
rt::dict_put(&mut d147, rt::k(K + 29 /* plan */).clone(), rt::k(K + 0 /*  */).clone())?;
V::dict(d147) };
                break 'l146;
            }
        }
    }
    if !rt::truthy(&v_live) {
        return Ok(V::None);
    }
    v_tail = rt::method(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 75 /*  ?.!, */).clone()], &[])?;
    v_place = self::_low(&[rt::get(&v_live, rt::k(K + 17 /* place */))?])?;
    if rt::truthy(&self::_an_event_not_a_place(&[v_place.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_tail) && !(rt::truthy(&rt::method(&rt::g(n::G_PACKING_FOR), "match", &[v_tail.clone()], &[])?) || (rt::truthy(&v_place) && rt::eq(&v_tail, &rt::add(rt::k(K + 76 /* for  */), &v_place)?)))) {
        return Ok(V::None);
    }
    return Ok(v_live.clone());
}
static SIG_a_packing_question_about_the_trip: rt::Sig = rt::Sig { name: "a_packing_question_about_the_trip", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the bag for the place and the month is the better answer than the list.
///
/// The knowledge base's packing lists are written for a month, so they are the better answer
/// most of the year; in October the warm-week list answers a cold place with cotton tops, shorts
/// and swimwear, and there the bag the store keeps wins. The answer module stands down for the
/// line on this reading and nothing else, so every other month keeps the answer it had.
pub fn the_bag_beats_the_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_live = V::Undef;
    v_live = self::a_packing_question_about_the_trip(&[v_text.clone(), v_memory.clone()])?;
    return Ok({ let o149 = V::Bool(rt::truthy(&v_live)); if !rt::truthy(&o149) { o149 } else { self::_the_warm_week_is_out_of_season(&[rt::get(&v_live, rt::k(K + 18 /* month */))?])? } });
}
static SIG_the_bag_beats_the_list: rt::Sig = rt::Sig { name: "the_bag_beats_the_list", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a trip said out loud, or a detail added to one, or None.
///
/// Only two shapes: the line that states a trip, and the short line that adds a detail to a trip
/// the conversation is already on. Everything else is another module's.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_cards = a[2].clone();
    let mut v_line = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_trip = V::Undef;
    let mut v_live = V::Undef;
    let mut v_somewhere = V::Undef;
    let mut v_about_the_trip = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_month = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_line = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o150 = v_text.clone(); if rt::truthy(&o150) { o150 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    v_moved = self::a_moved_destination(&[v_line.clone(), v_memory.clone()])?;
    if rt::truthy(&v_moved) {
        return Ok(self::_start(&[self::_a_new_trip(&[v_line.clone(), v_moved.clone(), v_memory.clone()])?])?);
    }
    v_trip = self::a_trip(&[v_line.clone(), v_memory.clone(), v_cards.clone()])?;
    if rt::truthy(&v_trip) {
        return Ok(self::_start(&[self::_a_new_trip(&[v_line.clone(), v_trip.clone(), v_memory.clone()])?])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_STAY_LENGTH), "search", &[v_line.clone()], &[])?) {
        v_live = self::_the_trip_so_far(&[v_memory.clone()])?;
        if (rt::truthy(&v_live) && rt::truthy(&rt::get(&v_live, rt::k(K + 39 /* visit */))?)) {
            return Ok(self::_start(&[self::_pick(&[rt::g(n::G_VISIT_HOW_LONG), v_memory.clone(), v_line.clone()])?])?);
        }
    }
    v_somewhere = self::_somewhere_for(&[v_line.clone(), v_memory.clone()])?;
    if rt::truthy(&v_somewhere) {
        return Ok(self::_start(&[v_somewhere.clone()])?);
    }
    v_about_the_trip = { let o154 = rt::method(&rt::g(n::G_PACKING), "search", &[v_line.clone()], &[])?; if rt::truthy(&o154) { o154 } else { { let o153 = rt::method(&rt::g(n::G_PACKING_SAID), "match", &[v_line.clone()], &[])?; if rt::truthy(&o153) { o153 } else { { let o152 = rt::method(&rt::g(n::G_THE_DRIVE), "search", &[v_line.clone()], &[])?; if rt::truthy(&o152) { o152 } else { { let o151 = rt::method(&rt::g(n::G_THE_FLIGHT), "search", &[v_line.clone()], &[])?; if rt::truthy(&o151) { o151 } else { rt::method(&rt::g(n::G_THE_JOURNEY_ASK), "search", &[v_line.clone()], &[])? } } } } } } } };
    if ((rt::truthy(&rt::method(&rt::g(n::G_JUST_A_DETAIL), "match", &[v_line.clone()], &[])?) || rt::truthy(&self::_only_a_length(&[v_line.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_PACKING_SAID), "match", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THE_JOURNEY_ASK), "search", &[v_line.clone()], &[])?)) && (!rt::truthy(&rt::method(&v_line, "endswith", &[rt::k(K + 16 /* ? */).clone()], &[])?) || rt::truthy(&v_about_the_trip))) {
        v_live = { let o155 = self::_the_trip_so_far(&[v_memory.clone()])?; if rt::truthy(&o155) { o155 } else { self::a_packing_question_about_the_trip(&[v_line.clone(), v_memory.clone()])? } };
        if rt::truthy(&v_live) {
            v_detail = self::_a_detail(&[v_line.clone(), v_live.clone(), v_memory.clone()])?;
            if rt::truthy(&v_detail) {
                return Ok(self::_start(&[v_detail.clone()])?);
            }
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_THE_LENGTH_ASK), "search", &[v_line.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_THE_FLIGHT), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THE_DRIVE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THE_JOURNEY_ASK), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THE_MODE), "search", &[v_line.clone()], &[])?))) {
        v_live = self::_the_trip_so_far(&[v_memory.clone()])?;
        if (rt::truthy(&v_live) && !rt::truthy(&rt::get(&v_live, rt::k(K + 21 /* how_long */))?) && !rt::truthy(&self::_a_length_said(&[v_memory.clone()])?)) {
            return Ok(self::_start(&[self::_the_length_asked(&[v_live.clone(), v_memory.clone(), v_line.clone()])?])?);
        }
    }
    v_month = self::_the_month_answered(&[v_line.clone(), v_memory.clone()])?;
    if rt::truthy(&v_month) {
        v_live = self::_the_trip_so_far(&[v_memory.clone()])?;
        if rt::truthy(&v_live) {
            v_live = rt::b(B::dict, &[v_live.clone()], &[("month", v_month.clone())])?;
            return Ok(self::_start(&[self::_a_new_trip(&[v_line.clone(), v_live.clone(), v_memory.clone()])?])?);
        }
    }
    return Ok(V::None);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory", "cards"], positional: 3, vararg: false, kwarg: false };

/// Whether the line is the length of the stay and nothing else: "for ten days", "two weeks".
///
/// A length is how people answer "how long are you going for", so it is a detail of the trip the
/// chat is on. The words are the only thing on the line, so nothing else is being said.
pub fn _only_a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_bare = V::Undef;
    v_bare = rt::method(&self::_low(&[v_line.clone()])?, "strip", &[rt::k(K + 11 /*  .,;:!? */).clone()], &[])?;
    v_bare = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 77).clone(), rt::k(K + 0 /*  */).clone(), v_bare.clone()], &[])?)?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_FOR_HOW_LONG), "fullmatch", &[v_bare.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_JUST_HOW_LONG), "match", &[v_bare.clone()], &[])?))));
}
static SIG__only_a_length: rt::Sig = rt::Sig { name: "_only_a_length", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The month in a line that is only a month, when the bot's last line asked a trip's when.
pub fn _the_month_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    v_asked = self::_low(&[crate::memory::last_bot(&[v_memory.clone()])?])?;
    if !rt::contains(&v_asked, rt::k(K + 19 /* when */))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_JUST_A_MONTH), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_word = rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?;
    return Ok(if rt::contains(&rt::g(n::G_MONTHS), &v_word)? { v_word.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_month_answered: rt::Sig = rt::Sig { name: "_the_month_answered", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// A relative or friend someone is visiting, said back as a place they belong to.
///
/// "im going to my sisters for the weekend" is not a trip to a place called My Sisters. The
/// person is named with a possessive, so the reply says it the way a friend would: "your
/// sister's", "your parents'". A thing after the person stays after it: "my parents house" is
/// "your parents' house", not "Your Parents House's". A word that is already a place stays as
/// it was.
pub fn _as_a_visit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_person = V::Undef;
    let mut v_low = V::Undef;
    let mut v_own = V::Undef;
    let mut v_owner = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_first = V::Undef;
    v_match = rt::method(&rt::g(n::G_A_PERSON_IS_NOT_A_PLACE), "match", &[v_place.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(v_place.clone());
    }
    v_person = rt::method(&v_match, "group", &[rt::k(K + 78 /* person */).clone()], &[])?;
    v_low = rt::lower(&v_person)?;
    v_own = rt::method(&{ let o156 = rt::method(&v_match, "group", &[rt::k(K + 79 /* poss */).clone()], &[])?; if rt::truthy(&o156) { o156 } else { rt::k(K + 0 /*  */).clone() } }, "replace", &[rt::k(K + 80 /* ’ */).clone(), rt::k(K + 81 /* ' */).clone()], &[])?;
    if rt::truthy(&v_own) {
        v_owner = rt::add(&v_person, &v_own)?;
    } else {
        if rt::contains(&rt::g(n::G__PLURAL_PEOPLE), &v_low)? {
            v_owner = rt::add(&v_person, &if rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) { rt::k(K + 81 /* ' */).clone() } else { rt::k(K + 82 /* 's */).clone() })?;
        } else {
            v_owner = rt::add(&v_person, rt::k(K + 82 /* 's */))?;
        }
    }
    v_rest = rt::method(&rt::slice(&v_place, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 11 /*  .,;:!? */).clone()], &[])?;
    v_first = if rt::truthy(&v_rest) { rt::lower(&rt::index(&rt::split(&v_rest)?, &V::Int(0))?)? } else { rt::k(K + 0 /*  */).clone() };
    if (rt::truthy(&v_rest) && !rt::contains(&rt::g(n::G__NOT_A_THING_OF_THEIRS), &v_first)?) {
        return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 83 /* your  */), &v_owner)?, rt::k(K + 2 /*   */))?, &v_rest)?);
    }
    return Ok(rt::add(rt::k(K + 83 /* your  */), &v_owner)?);
}
static SIG__as_a_visit: rt::Sig = rt::Sig { name: "_as_a_visit", params: &["place"], positional: 1, vararg: false, kwarg: false };

pub fn _a_new_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_trip = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_visit = V::Undef;
    let mut v_place = V::Undef;
    let mut v_who = V::Undef;
    let mut v_month = V::Undef;
    let mut v_outing = V::Undef;
    let mut v_word = V::Undef;
    let mut v_sea = V::Undef;
    let mut v_said = V::Undef;
    let mut v_who_note = V::Undef;
    let mut v_notes = V::Undef;
    let mut v_day = V::Undef;
    let mut v_named = V::Undef;
    let mut v_booked = V::Undef;
    let mut v_note = V::Undef;
    let mut v_ask = V::Undef;
    v_visit = self::_as_a_visit(&[rt::index(&v_trip, rt::k(K + 17 /* place */))?])?;
    let p157_0 = self::_cap(&[v_visit.clone()])?;
    let p157_1 = rt::index(&v_trip, rt::k(K + 20 /* who */))?;
    v_place = p157_0;
    v_who = p157_1;
    v_month = rt::index(&v_trip, rt::k(K + 18 /* month */))?;
    v_outing = rt::method(&rt::g(n::G_OUTING), "match", &[self::_low(&[rt::index(&v_trip, rt::k(K + 17 /* place */))?])?], &[])?;
    if rt::truthy(&v_outing) {
        v_word = rt::lower(&rt::method(&v_outing, "group", &[V::Int(1)], &[])?)?;
        v_sea = V::Bool(rt::contains(&rt::g(n::G_SEA), &v_word)?);
        v_said = rt::method(rt::k(K + 84 /* A day {0} the {1}, {2}.  */), "format", &[if rt::contains(&rt::g(n::G_OPEN_AIR), &v_word)? { rt::k(K + 85 /* in */).clone() } else { rt::k(K + 86 /* at */).clone() }, v_word.clone(), self::_pick(&[rt::g(n::G_WARM), v_memory.clone(), v_line.clone()])?], &[])?;
        v_who_note = rt::k(K + 0 /*  */).clone();
        if (rt::truthy(&v_who) && rt::truthy(&v_sea)) {
            v_who_note = self::_who_note(&[v_who.clone(), rt::index(&v_trip, rt::k(K + 21 /* how_long */))?, v_memory.clone(), v_line.clone(), V::None])?;
        }
        if rt::truthy(&v_who_note) {
            return Ok(rt::add(&v_said, &self::_join(&[V::list(vec![v_who_note.clone()])])?)?);
        }
        v_notes = if rt::truthy(&v_sea) { rt::g(n::G_SEA_NOTES) } else { if rt::contains(&rt::g(n::G_TICKETED), &v_word)? { rt::g(n::G_INDOOR_NOTES) } else { rt::g(n::G_LAND_NOTES) } };
        return Ok(rt::add(&v_said, &self::_join(&[V::list(vec![self::_pick(&[v_notes.clone(), v_memory.clone(), v_line.clone()])?])])?)?);
    }
    v_day = { let o158 = rt::get(&v_trip, rt::k(K + 19 /* when */))?; if rt::truthy(&o158) { o158 } else { rt::k(K + 0 /*  */).clone() } };
    v_day = if (rt::contains(&rt::g(n::G_DAYS), &v_day)? && !rt::eq_str(&v_day, "weekend")) { v_day.clone() } else { rt::k(K + 0 /*  */).clone() };
    v_named = rt::add(&v_place, &if rt::truthy(&v_month) { rt::add(rt::k(K + 87 /*  in  */), &self::_cap(&[v_month.clone()])?)? } else { if rt::truthy(&v_day) { rt::add(rt::k(K + 88 /*  on  */), &self::_cap(&[v_day.clone()])?)? } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::truthy(&v_who) {
        let z159 = rt::add(rt::k(K + 89 /*  with  */), &self::_yours(&[v_who.clone()])?)?;
        rt::iadd(&mut v_named, &z159)?;
    }
    v_booked = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 9 /* \\bbook */).clone(), v_line.clone(), V::Int(2)], &[])?));
    v_said = if rt::truthy(&v_booked) { rt::method(rt::k(K + 90 /* {0} is booked, then.  */), "format", &[v_named.clone()], &[])? } else { rt::method(rt::k(K + 91 /* {0}, {1}.  */), "format", &[v_named.clone(), self::_pick(&[rt::g(n::G_WARM), v_memory.clone(), v_line.clone()])?], &[])? };
    if !rt::eq(&v_visit, &rt::index(&v_trip, rt::k(K + 17 /* place */))?) {
        v_note = self::_join(&[V::list({ let mut l160: Vec<V> = Vec::new();
        for x161 in rt::iter(&V::tuple(vec![self::_who_note(&[v_who.clone(), rt::k(K + 0 /*  */).clone(), v_memory.clone(), v_line.clone(), V::None])?, self::_the_visit_length(&[rt::index(&v_trip, rt::k(K + 21 /* how_long */))?, v_memory.clone(), v_line.clone()])?]))? {
        let v_part = x161;
        if !rt::truthy(&v_part) { continue; }
        l160.push(v_part.clone());
        }
l160 })])?;
        if rt::truthy(&v_note) {
            return Ok(self::_join(&[V::list(vec![v_said.clone(), v_note.clone()])])?);
        }
        v_ask = self::_pick(&[rt::g(n::G_ASK_VISIT), v_memory.clone(), v_line.clone()])?;
        return Ok(self::_join(&[V::list(vec![v_said.clone(), rt::add(&rt::method(&rt::slice(&v_ask, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_ask, &V::Int(1), &V::None, &V::None)?)?])])?);
    }
    v_note = self::_a_note(&[v_month.clone(), v_who.clone(), rt::index(&v_trip, rt::k(K + 21 /* how_long */))?, v_memory.clone(), v_line.clone(), v_booked.clone(), rt::index(&v_trip, rt::k(K + 17 /* place */))?])?;
    if rt::truthy(&v_note) {
        return Ok(rt::add(&v_said, &v_note)?);
    }
    if rt::truthy(&v_booked) {
        return Ok(rt::add(&v_said, rt::k(K + 92))?);
    }
    if (!rt::truthy(&v_month) && rt::truthy(&v_day)) {
        return Ok(rt::strip(&v_said)?);
    }
    if (!rt::truthy(&v_month) && rt::truthy(&rt::get(&v_trip, rt::k(K + 19 /* when */))?)) {
        return Ok(rt::add(&rt::add(&v_said, &rt::method(&rt::slice(&self::_pick(&[rt::g(n::G_ASK_WHAT), v_memory.clone(), v_line.clone()])?, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?)?, &rt::slice(&self::_pick(&[rt::g(n::G_ASK_WHAT), v_memory.clone(), v_line.clone()])?, &V::Int(1), &V::None, &V::None)?)?);
    }
    if !rt::truthy(&v_month) {
        if rt::truthy(&self::_asked_last(&[v_memory.clone()])?) {
            return Ok(rt::method(&self::_pick(&[rt::g(n::G_ASK_WHEN_NO_QUESTION), v_memory.clone(), v_line.clone()])?, "format", &[], &[("place", v_place.clone())])?);
        }
        return Ok(rt::method(&self::_pick(&[rt::g(n::G_ASK_WHEN), v_memory.clone(), v_line.clone()])?, "format", &[], &[("place", v_place.clone())])?);
    }
    return Ok(rt::add(&rt::add(&v_said, &rt::method(&rt::slice(&self::_pick(&[rt::g(n::G_ASK_WHAT), v_memory.clone(), v_line.clone()])?, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?)?, &rt::slice(&self::_pick(&[rt::g(n::G_ASK_WHAT), v_memory.clone(), v_line.clone()])?, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__a_new_trip: rt::Sig = rt::Sig { name: "_a_new_trip", params: &["line", "trip", "memory"], positional: 3, vararg: false, kwarg: false };

/// The length the chat has already given for the trip, in their own words, or None.
///
/// "we are going to spain in august" / "its for two weeks" / "how long are we there for": the
/// length is on the table even though no slot holds it - nothing files a line that only says a
/// length - and the ask is answered by the line they said it on ("You said two weeks."). Asking
/// the question back there told the person the chat had not heard what they had just said, which
/// is what the ask branch did before this guard.
pub fn _a_length_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    'l164: for x162 in rt::iter(&rt::b(B::reversed, &[{ let o163 = rt::get(&v_memory, rt::k(K + 23 /* turns */))?; if rt::truthy(&o163) { o163 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x162;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l164;
        }
        v_text = rt::str(&{ let o165 = rt::get(&v_turn, rt::k(K + 24 /* user */))?; if rt::truthy(&o165) { o165 } else { rt::k(K + 0 /*  */).clone() } });
        if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&rt::method(&v_text, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 16 /* ? */).clone()], &[])?)) {
            continue 'l164;
        }
        v_found = rt::method(&rt::g(n::G_FOR_HOW_LONG), "search", &[v_text.clone()], &[])?;
        if rt::truthy(&v_found) {
            return Ok(rt::method(&v_found, "group", &[V::Int(1)], &[])?);
        }
    }
    return Ok(V::None);
}
static SIG__a_length_said: rt::Sig = rt::Sig { name: "_a_length_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The length of the stay asked while the chat has not said one: the question back.
pub fn _the_length_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_trip = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_place = V::Undef;
    let mut v_month = V::Undef;
    let mut v_options = V::Undef;
    let mut v_named = V::Undef;
    v_place = self::_cap(&[self::_as_a_visit(&[{ let o166 = rt::get(&v_trip, rt::k(K + 17 /* place */))?; if rt::truthy(&o166) { o166 } else { rt::k(K + 0 /*  */).clone() } }])?])?;
    v_month = { let o167 = rt::get(&v_trip, rt::k(K + 18 /* month */))?; if rt::truthy(&o167) { o167 } else { rt::k(K + 0 /*  */).clone() } };
    v_options = rt::g(n::G_THE_LENGTH_NOT_SAID);
    if rt::truthy(&v_place) {
        v_named = self::_mid(&[rt::add(&v_place, &if rt::truthy(&v_month) { rt::add(rt::k(K + 87 /*  in  */), &self::_cap(&[v_month.clone()])?)? } else { rt::k(K + 0 /*  */).clone() })?])?;
        v_options = V::tuple({ let mut l168: Vec<V> = Vec::new();
        for x169 in rt::iter(&rt::g(n::G_THE_LENGTH_NOT_SAID_NAMED))? {
        let v_n = x169;
        l168.push(rt::method(&v_n, "format", &[], &[("named", v_named.clone())])?);
        }
l168 });
    }
    return Ok(self::_join(&[V::list(vec![self::_pick(&[v_options.clone(), v_memory.clone(), v_line.clone()])?, self::_pick(&[rt::g(n::G_THE_NIGHTS_FIRST), v_memory.clone(), v_line.clone()])?])])?);
}
static SIG__the_length_asked: rt::Sig = rt::Sig { name: "_the_length_asked", params: &["trip", "memory", "line"], positional: 3, vararg: false, kwarg: false };

pub fn _a_detail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_trip = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_low = V::Undef;
    let mut v_place = V::Undef;
    let mut v_month = V::Undef;
    let mut v_named = V::Undef;
    let mut v_who = V::Undef;
    let mut v_how_long = V::Undef;
    let mut v_by = V::Undef;
    let mut v_told = V::Undef;
    let mut v_kids = V::Undef;
    let mut v_packing = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_said_as_a_need = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_notes = V::Undef;
    let mut v_note = V::Undef;
    v_low = self::_low(&[v_line.clone()])?;
    let p170_0 = self::_cap(&[self::_as_a_visit(&[rt::index(&v_trip, rt::k(K + 17 /* place */))?])?])?;
    let p170_1 = rt::index(&v_trip, rt::k(K + 18 /* month */))?;
    v_place = p170_0;
    v_month = p170_1;
    v_named = rt::add(&v_place, &if rt::truthy(&v_month) { rt::add(rt::k(K + 87 /*  in  */), &self::_cap(&[v_month.clone()])?)? } else { rt::k(K + 0 /*  */).clone() })?;
    v_who = { let o171 = self::_who(&[v_low.clone()])?; if rt::truthy(&o171) { o171 } else { rt::k(K + 0 /*  */).clone() } };
    v_how_long = self::_how_long(&[v_low.clone()])?;
    v_by = if !rt::contains(&v_low, &self::_low(&[v_place.clone()])?)? { self::_how_getting_there(&[v_low.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    v_told = V::list(vec![]);
    v_named = self::_mid(&[v_named.clone()])?;
    v_kids = rt::b(B::re_search, &[rt::k(K + 58 /* \\bkids?\\b|\\bchild|\\bchildren\\b|\\bbaby\\b|\\btoddler */).clone(), { let o172 = v_who.clone(); if rt::truthy(&o172) { o172 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    v_packing = { let o173 = rt::method(&rt::g(n::G_PACKING), "match", &[v_low.clone()], &[])?; if rt::truthy(&o173) { o173 } else { rt::method(&rt::g(n::G_PACKING_SAID), "match", &[v_low.clone()], &[])? } };
    if rt::truthy(&v_packing) {
        v_tail = rt::method(&rt::method(&v_packing, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 75 /*  ?.!, */).clone()], &[])?;
        v_said_as_a_need = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PACKING_SAID), "match", &[v_low.clone()], &[])?));
        if !rt::truthy(&v_place) {
            v_kind = self::_the_kind_of_trip(&[{ let o174 = rt::get(&v_trip, rt::k(K + 21 /* how_long */))?; if rt::truthy(&o174) { o174 } else { rt::k(K + 0 /*  */).clone() } }])?;
            if rt::truthy(&v_month) {
                v_pool = V::list({ let mut l175: Vec<V> = Vec::new();
                for x176 in rt::iter(&rt::g(n::G_PACKING_NO_PLACE))? {
                let v_n = x176;
                l175.push(rt::method(&v_n, "format", &[], &[("kind", v_kind.clone()), ("month", self::_cap(&[v_month.clone()])?)])?);
                }
l175 });
            } else {
                v_pool = V::list({ let mut l177: Vec<V> = Vec::new();
                for x178 in rt::iter(&rt::g(n::G_PACKING_NO_PLACE_NO_MONTH))? {
                let v_n = x178;
                l177.push(rt::method(&v_n, "format", &[], &[("kind", v_kind.clone())])?);
                }
l177 });
            }
            return Ok(self::_join(&[V::list(vec![self::_pick(&[v_pool.clone(), v_memory.clone(), v_line.clone()])?])])?);
        }
        if rt::truthy(&rt::get(&v_trip, rt::k(K + 39 /* visit */))?) {
            if (rt::truthy(&v_said_as_a_need) && rt::truthy(&self::_one_thing_they_need(&[v_low.clone()])?)) {
                return Ok(V::None);
            }
            if rt::truthy(&rt::get(&v_trip, rt::k(K + 41 /* baby */))?) {
                return Ok(self::_pick(&[rt::g(n::G_VISIT_PACKING_FOR_A_BABY), v_memory.clone(), v_line.clone()])?);
            }
            if rt::truthy(&rt::get(&v_trip, rt::k(K + 40 /* meal */))?) {
                return Ok(self::_pick(&[rt::g(n::G_VISIT_PACKING_FOR_A_MEAL), v_memory.clone(), v_line.clone()])?);
            }
            return Ok(self::_pick(&[V::list({ let mut l179: Vec<V> = Vec::new();
            for x180 in rt::iter(&rt::g(n::G_VISIT_PACKING))? {
            let v_n = x180;
            l179.push(rt::method(&v_n, "format", &[], &[("place", self::_mid(&[v_place.clone()])?)])?);
            }
l179 }), v_memory.clone(), v_line.clone()])?);
        }
        if (rt::truthy(&v_tail) && !rt::truthy(&v_said_as_a_need) && !(rt::truthy(&rt::method(&rt::g(n::G_PACKING_FOR), "match", &[v_tail.clone()], &[])?) || rt::eq(&self::_low(&[v_tail.clone()])?, &rt::add(rt::k(K + 76 /* for  */), &self::_low(&[v_place.clone()])?)?))) {
            return Ok(V::None);
        }
        if rt::truthy(&self::_an_event_not_a_place(&[v_place.clone()])?) {
            return Ok(V::None);
        }
        if rt::truthy(&v_month) {
            v_notes = V::list({ let mut l181: Vec<V> = Vec::new();
            for x182 in rt::iter(&rt::g(n::G_PACKING_NOTES))? {
            let v_n = x182;
            l181.push(rt::method(&v_n, "format", &[], &[("place", self::_mid(&[v_place.clone()])?), ("month", self::_cap(&[v_month.clone()])?)])?);
            }
l181 });
        } else {
            v_notes = V::list({ let mut l183: Vec<V> = Vec::new();
            for x184 in rt::iter(&rt::g(n::G_PACKING_NO_MONTH))? {
            let v_n = x184;
            l183.push(rt::method(&v_n, "format", &[], &[("place", self::_mid(&[v_place.clone()])?)])?);
            }
l183 });
        }
        if rt::truthy(&v_kids) {
            let _ = rt::method(&v_notes, "append", &[rt::g(n::G_PACKING_WITH_KIDS)], &[])?;
        }
        return Ok(self::_join(&[V::list(vec![self::_pick(&[v_notes.clone(), v_memory.clone(), v_line.clone()])?])])?);
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_THE_FLIGHT), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THE_DRIVE), "search", &[v_low.clone()], &[])?)) && rt::truthy(&rt::method(&rt::g(n::G_HOW_LONG_ASK), "search", &[v_low.clone()], &[])?) && rt::truthy(&self::_a_carded_place(&[v_place.clone()])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_by) && !rt::truthy(&rt::method(&rt::g(n::G_THE_MODE), "search", &[v_low.clone()], &[])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_THE_FLIGHT), "search", &[v_low.clone()], &[])?) {
            v_by = rt::k(K + 93 /* flying */).clone();
        } else {
            if rt::truthy(&rt::method(&rt::g(n::G_THE_DRIVE), "search", &[v_low.clone()], &[])?) {
                v_by = rt::k(K + 94 /* driving */).clone();
            } else {
                if rt::truthy(&rt::method(&rt::g(n::G_THE_JOURNEY_ASK), "search", &[v_low.clone()], &[])?) {
                    v_by = if rt::truthy(&rt::method(&rt::g(n::G_JOURNEY_MODE), "search", &[v_low.clone()], &[])?) { rt::k(K + 94 /* driving */).clone() } else { rt::k(K + 95 /* either */).clone() };
                }
            }
        }
    }
    if (rt::eq_str(&v_by, "either") || (!rt::truthy(&v_by) && rt::truthy(&rt::method(&rt::g(n::G_THE_MODE), "search", &[v_low.clone()], &[])?))) {
        let _ = rt::method(&v_told, "append", &[rt::method(rt::k(K + 96), "format", &[v_named.clone()], &[])?], &[])?;
    } else {
        if rt::contains(rt::k(K + 97), &v_by)? {
            let _ = rt::method(&v_told, "append", &[rt::method(rt::k(K + 98), "format", &[v_named.clone()], &[])?], &[])?;
        } else {
            if rt::contains(rt::k(K + 99), &v_by)? {
                let _ = rt::method(&v_told, "append", &[rt::method(rt::k(K + 100), "format", &[v_named.clone()], &[])?], &[])?;
            } else {
                if rt::contains(rt::k(K + 101), &v_by)? {
                    let _ = rt::method(&v_told, "append", &[rt::method(rt::k(K + 102), "format", &[v_named.clone()], &[])?], &[])?;
                } else {
                    if rt::contains(rt::k(K + 103), &v_by)? {
                        let _ = rt::method(&v_told, "append", &[rt::method(rt::k(K + 104), "format", &[v_named.clone()], &[])?], &[])?;
                    }
                }
            }
        }
    }
    if rt::truthy(&v_told) {
        if rt::truthy(&v_who) {
            let _ = rt::method(&v_told, "append", &[{ let o185 = self::_who_note(&[v_who.clone(), v_how_long.clone(), v_memory.clone(), v_line.clone(), v_place.clone()])?; if rt::truthy(&o185) { o185 } else { self::_with_them(&[v_named.clone(), v_who.clone(), v_memory.clone(), v_line.clone()])? } }], &[])?;
        }
        return Ok(self::_join(&[V::list({ let mut l186: Vec<V> = Vec::new();
        for x187 in rt::iter(&v_told)? {
        let v_t = x187;
        if !rt::truthy(&v_t) { continue; }
        l186.push(v_t.clone());
        }
l186 })])?);
    }
    if (rt::truthy(&v_who) && rt::truthy(&v_kids)) {
        return Ok(self::_join(&[V::list(vec![self::_who_note(&[v_who.clone(), v_how_long.clone(), v_memory.clone(), v_line.clone(), v_place.clone()])?])])?);
    }
    if rt::truthy(&v_who) {
        return Ok(self::_with_them(&[v_named.clone(), v_who.clone(), v_memory.clone(), v_line.clone()])?);
    }
    v_note = self::_who_note(&[v_who.clone(), v_how_long.clone(), v_memory.clone(), v_line.clone(), v_place.clone()])?;
    if rt::truthy(&v_note) {
        return Ok(self::_join(&[V::list(vec![v_note.clone()])])?);
    }
    return Ok(V::None);
}
static SIG__a_detail: rt::Sig = rt::Sig { name: "_a_detail", params: &["line", "trip", "memory"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ack, rt::import_from(crate::memory::ID, "ack")?);
    rt::gset(n::G_facts, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_last_bot, rt::import_from(crate::memory::ID, "last_bot")?);
    rt::gset(n::G_not_a_trip, rt::import_from(crate::memory::ID, "not_a_trip")?);
    rt::gset(n::G_plan_line, rt::import_from(crate::memory::ID, "plan_line")?);
    rt::gset(n::G_user, rt::import_from(crate::memory::ID, "user")?);
    rt::gset(n::G_DAYS, rt::import_from(crate::memory::facts::ID, "DAYS")?);
    rt::gset(n::G_KIN, rt::import_from(crate::memory::facts::ID, "KIN")?);
    rt::gset(n::G_MONTHS, rt::import_from(crate::memory::facts::ID, "MONTHS")?);
    rt::gset(n::G_NOT_PLACES, rt::import_from(crate::memory::facts::ID, "NOT_PLACES")?);
    rt::gset(n::G_PLACE_VERBS, rt::import_from(crate::memory::facts::ID, "PLACE_VERBS")?);
    rt::gset(n::G_GOING, rt::pattern(rt::k(K + 105), &V::Int(2))?);
    rt::gset(n::G_GOING_BARE, rt::pattern(rt::k(K + 106), &V::Int(2))?);
    rt::gset(n::G_TO_PLACE, rt::pattern(rt::k(K + 107), &V::Int(2))?);
    rt::gset(n::G_IN_PLACE, rt::pattern(rt::k(K + 108), &V::Int(2))?);
    rt::gset(n::G_BOOKED_PLACE, rt::pattern(rt::k(K + 109), &V::Int(2))?);
    rt::gset(n::G_NOT_A_TRIP, rt::pattern(rt::k(K + 110), &V::Int(2))?);
    rt::gset(n::G_NOT_AN_AMOUNT, rt::b(B::frozenset, &[rt::split(rt::k(K + 111))?], &[])?);
    rt::gset(n::G_NOT_A_PLACE, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 112))?], &[])?, &rt::g_checked(n::G_NOT_AN_AMOUNT, "NOT_AN_AMOUNT")?)?);
    rt::gset(n::G_A_PERSON_IS_NOT_A_PLACE, rt::pattern(&rt::add(&rt::add(rt::k(K + 113 /* ^(?:my|our|his|her|their)\\s+(?P<person>(?: */), &rt::method(rt::k(K + 114 /* | */), "join", &[rt::b(B::sorted, &[rt::add(&rt::g_checked(n::G_KIN, "KIN")?, rt::k(K + 115))?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 116 /* ))(?P<plural>s)?(?P<poss>['\\u2019]s?)?(?!\\w) */))?, &V::Int(2))?);
    rt::gset(n::G__NOT_A_THING_OF_THEIRS, rt::b(B::frozenset, &[rt::k(K + 117).clone()], &[])?);
    rt::gset(n::G_A_HAPPY_COURT, rt::k(K + 118 /* \\b(?:adopt\\w*|adoption)\\b */).clone());
    rt::gset(n::G_EVERYDAY_TRIP, rt::pattern(&{ let mut s188 = String::new(); s188.push_str("\\b(?:to the (?:gym|shops?|pub|supermarket|doctors?|dentist|hospital|school|office|bank)|off to work|going to work|to bed|to sleep|to the loo|to the tip|(?!.*"); rt::push_str(&mut s188, &rt::g_checked(n::G_A_HAPPY_COURT, "A_HAPPY_COURT")?); s188.push_str(")to (?:the )?court|to (?:the )?prison|to (?:the )?job ?centre|to (?:a |the )?funeral|to (?:the )?crematorium|to (?:the )?coroner'?s?|to (?:a |the )?tribunal|to (?:an |the )?interview)\\b"); V::from(s188) }, &V::Int(2))?);
    rt::gset(n::G_ON_A, rt::pattern(rt::k(K + 119), &V::Int(2))?);
    rt::gset(n::G_WITH_WHO, rt::pattern(rt::k(K + 120), &V::Int(2))?);
    rt::gset(n::G_NUMBER_WORD, rt::k(K + 121).clone());
    rt::gset(n::G_FOR_HOW_LONG, rt::pattern(&rt::add(&rt::add(rt::k(K + 122 /* \\bfor\\s+( */), &rt::g_checked(n::G_NUMBER_WORD, "NUMBER_WORD")?)?, rt::k(K + 123))?, &V::Int(2))?);
    rt::gset(n::G_JUST_HOW_LONG, rt::pattern(&rt::add(&rt::add(rt::k(K + 124 /* ^(?:(?:just|only|about|maybe|probably)\\s+)?( */), &rt::g_checked(n::G_NUMBER_WORD, "NUMBER_WORD")?)?, rt::k(K + 125))?, &V::Int(2))?);
    rt::gset(n::G_TIME_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 126))?], &[])?);
    rt::gset(n::G_DURATION, rt::pattern(&rt::add(&rt::add(rt::k(K + 127 /* ^(?: */), &rt::g_checked(n::G_NUMBER_WORD, "NUMBER_WORD")?)?, rt::k(K + 128))?, &V::Int(2))?);
    rt::gset(n::G_PACKING, rt::pattern(rt::k(K + 129), &V::Int(2))?);
    rt::gset(n::G_PACKING_SAID, rt::pattern(rt::k(K + 130), &V::Int(2))?);
    rt::gset(n::G_ONE_THING_NEEDED, rt::pattern(rt::k(K + 131), &V::Int(2))?);
    rt::gset(n::G_NO_THING_NAMED, rt::b(B::frozenset, &[rt::split(rt::k(K + 132))?], &[])?);
    rt::gset(n::G__one_thing_they_need, rt::def(&SIG__one_thing_they_need, vec![], self::_one_thing_they_need));
    rt::gset(n::G_OUT_OF_SEASON, rt::b(B::frozenset, &[rt::k(K + 133).clone()], &[])?);
    rt::gset(n::G_AN_EVENT_NOT_A_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 134))?], &[])?);
    rt::gset(n::G_PACKING_FOR, rt::pattern(rt::k(K + 135), &V::Int(2))?);
    rt::gset(n::G_PACKING_NOTES, rt::k(K + 136).clone());
    rt::gset(n::G_PACKING_NO_MONTH, rt::k(K + 137).clone());
    rt::gset(n::G_PACKING_NO_PLACE, rt::k(K + 138).clone());
    rt::gset(n::G_PACKING_NO_PLACE_NO_MONTH, rt::k(K + 139).clone());
    rt::gset(n::G_PACKING_WITH_KIDS, rt::k(K + 140).clone());
    rt::gset(n::G_VISIT_PACKING, rt::k(K + 141).clone());
    rt::gset(n::G_VISIT_PACKING_FOR_A_MEAL, rt::k(K + 142).clone());
    rt::gset(n::G_VISIT_PACKING_FOR_A_BABY, rt::k(K + 143).clone());
    rt::gset(n::G_A_STAY_LENGTH, rt::pattern(rt::k(K + 144), &V::Int(2))?);
    rt::gset(n::G_VISIT_HOW_LONG, rt::k(K + 145).clone());
    rt::gset(n::G_VISIT_A_WEEK, rt::k(K + 146).clone());
    rt::gset(n::G_VISIT_A_FEW_DAYS, rt::k(K + 147).clone());
    rt::gset(n::G_VISIT_A_WEEKEND, rt::k(K + 148).clone());
    rt::gset(n::G_A_MEAL, rt::pattern(rt::k(K + 149 /* \\b(?:dinner|lunch|tea|supper|brunch|barbecue|bbq|roast)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_NEW_BABY, rt::pattern(rt::k(K + 150), &V::Int(2))?);
    rt::gset(n::G_THE_FLIGHT, rt::pattern(rt::k(K + 151 /* \\bhow (?:long|far) (?:is|does) the flight\\b */), &V::Int(0))?);
    rt::gset(n::G_HOW_LONG_ASK, rt::pattern(rt::k(K + 152 /* \\bhow (?:long|far)\\b */), &V::Int(2))?);
    rt::gset(n::G_THE_MODE, rt::pattern(rt::k(K + 153 /* \\bhow (?:do|are) we get(?:ting)? there\\b */), &V::Int(0))?);
    rt::gset(n::G_THE_DRIVE, rt::pattern(rt::k(K + 154), &V::Int(2))?);
    rt::gset(n::G_THE_JOURNEY_ASK, rt::pattern(rt::k(K + 155), &V::Int(2))?);
    rt::gset(n::G_THE_LENGTH_ASK, rt::pattern(rt::k(K + 156), &V::Int(2))?);
    rt::gset(n::G_THE_LENGTH_NOT_SAID, rt::k(K + 157).clone());
    rt::gset(n::G_THE_LENGTH_NOT_SAID_NAMED, rt::k(K + 158).clone());
    rt::gset(n::G_THE_NIGHTS_FIRST, rt::k(K + 159).clone());
    rt::gset(n::G_JOURNEY_MODE, rt::pattern(rt::k(K + 160 /* \\bdriv\\w*|\\bby\\s+car\\b|\\bin\\s+the\\s+car\\b */), &V::Int(2))?);
    rt::gset(n::G_BY, rt::pattern(rt::k(K + 161), &V::Int(2))?);
    rt::gset(n::G_PEAK, rt::k(K + 162).clone());
    rt::gset(n::G_BUSY, rt::k(K + 163).clone());
    rt::gset(n::G_QUIET, rt::k(K + 164).clone());
    rt::gset(n::G_PEAK_NOTES, rt::k(K + 165).clone());
    rt::gset(n::G_PEAK_BOOKED_NOTES, rt::k(K + 166).clone());
    rt::gset(n::G_BUSY_NOTES, rt::k(K + 167).clone());
    rt::gset(n::G_QUIET_NOTES, rt::k(K + 168).clone());
    rt::gset(n::G_SEASON_NOTES, rt::k(K + 169).clone());
    rt::gset(n::G_WINTER_SUN, rt::k(K + 170).clone());
    rt::gset(n::G_KIDS_NOTES, rt::k(K + 171).clone());
    rt::gset(n::G_KIDS_NUMBERED, rt::k(K + 172).clone());
    rt::gset(n::G_KIDS_ONE, rt::k(K + 173).clone());
    rt::gset(n::G_WEEK_NOTES, rt::k(K + 174).clone());
    rt::gset(n::G_WEEK_NOTES_LAND, rt::k(K + 175).clone());
    rt::gset(n::G_SEASON, rt::b(B::frozenset, &[rt::split(rt::k(K + 176))?], &[])?);
    rt::gset(n::G_SEA_PLACES, rt::b(B::frozenset, &[rt::split(rt::k(K + 177))?], &[])?);
    rt::gset(n::G_DAY_NOTES, rt::k(K + 178).clone());
    rt::gset(n::G_WEEKEND_NOTES, rt::k(K + 179).clone());
    rt::gset(n::G_LONG_NOTES, rt::k(K + 180).clone());
    rt::gset(n::G_ASK_WHEN, rt::k(K + 181).clone());
    rt::gset(n::G_ASK_WHEN_NO_QUESTION, rt::k(K + 182).clone());
    rt::gset(n::G_OUTING, rt::pattern(rt::k(K + 183), &V::Int(2))?);
    rt::gset(n::G_SEA_NOTES, rt::k(K + 184).clone());
    rt::gset(n::G_LAND_NOTES, rt::k(K + 185).clone());
    rt::gset(n::G_INDOOR_NOTES, rt::k(K + 186).clone());
    rt::gset(n::G_SEA, rt::k(K + 187).clone());
    rt::gset(n::G_TICKETED, rt::k(K + 188).clone());
    rt::gset(n::G_OPEN_AIR, rt::k(K + 189).clone());
    rt::gset(n::G_ASK_WHAT, rt::k(K + 190).clone());
    rt::gset(n::G_ASK_VISIT, rt::k(K + 191).clone());
    rt::gset(n::G_JUST_A_DETAIL, rt::pattern(rt::k(K + 192), &V::Int(2))?);
    rt::gset(n::G_WARM, rt::k(K + 193).clone());
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 194 /* [a-z0-9'\\u2019]+ */), &V::Int(0))?);
    rt::gset(n::G__start, rt::def(&SIG__start, vec![], self::_start));
    rt::gset(n::G__low, rt::def(&SIG__low, vec![], self::_low));
    rt::gset(n::G_BOOKED, rt::pattern(rt::k(K + 195 /* \\bbook\\w*\\b */), &V::Int(2))?);
    rt::gset(n::G_BOOKED_DONE, rt::pattern(rt::k(K + 196 /* \\bbooked\\b */), &V::Int(2))?);
    rt::gset(n::G_BOOKED_IN_PLACE, rt::pattern(rt::k(K + 197), &V::Int(2))?);
    rt::gset(n::G_WHEN_WORD, rt::method(rt::k(K + 114 /* | */), "join", &[rt::b(B::sorted, &[rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_MONTHS, "MONTHS")?, &rt::g_checked(n::G_DAYS, "DAYS")?)?, &rt::g_checked(n::G_SEASON, "SEASON")?)?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G_BOOKED_IN_WHEN, rt::pattern(&rt::add(&rt::add(rt::k(K + 198), &rt::g_checked(n::G_WHEN_WORD, "WHEN_WORD")?)?, rt::k(K + 199 /* |next|this|a\\s+(?:few|couple)|\\d) */))?, &V::Int(2))?);
    rt::gset(n::G_PLURAL_RELATIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 200))?], &[])?);
    rt::gset(n::G_A_POSSESSION_NOT_A_PLACE, rt::pattern(rt::k(K + 201), &V::Int(0))?);
    rt::gset(n::G__a_relation_not_a_place, rt::def(&SIG__a_relation_not_a_place, vec![], self::_a_relation_not_a_place));
    rt::gset(n::G_A_CARING_PLACE_HEAD, rt::pattern(rt::k(K + 202), &V::Int(2))?);
    rt::gset(n::G__a_person_visited, rt::def(&SIG__a_person_visited, vec![], self::_a_person_visited));
    rt::gset(n::G__places, rt::def(&SIG__places, vec![V::Undef, V::Bool(false)], self::_places));
    rt::gset(n::G_BOOKED_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 203))?], &[])?);
    rt::gset(n::G__the_thing_booked, rt::def(&SIG__the_thing_booked, vec![], self::_the_thing_booked));
    rt::gset(n::G_STAY_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 204))?], &[])?);
    rt::gset(n::G__a_thing_booked_for_when, rt::def(&SIG__a_thing_booked_for_when, vec![], self::_a_thing_booked_for_when));
    rt::gset(n::G_STOP_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 205))?], &[])?);
    rt::gset(n::G__month, rt::def(&SIG__month, vec![], self::_month));
    rt::gset(n::G_A_WHEN_PHRASE, rt::pattern(rt::k(K + 206), &V::Int(2))?);
    rt::gset(n::G_BARE_DAY, rt::pattern(&rt::add(&rt::add(rt::k(K + 207 /* \\b( */), &rt::method(rt::k(K + 114 /* | */), "join", &[rt::b(B::sorted, &[rt::sub(&rt::g_checked(n::G_DAYS, "DAYS")?, &rt::const_set(rt::k(K + 208), false))?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 209 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__when_phrase, rt::def(&SIG__when_phrase, vec![], self::_when_phrase));
    rt::gset(n::G__GROUP, rt::k(K + 210).clone());
    rt::gset(n::G__COUNT, rt::k(K + 211).clone());
    rt::gset(n::G_BARE_WHO, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 212 /* ^\\s*(?:and\\s+|oh\\s+|also\\s+|plus\\s+)?((?: */), &rt::g_checked(n::G__COUNT, "_COUNT")?)?, rt::k(K + 213 /* \\s+ */))?, &rt::g_checked(n::G__GROUP, "_GROUP")?)?, rt::k(K + 214))?, &rt::g_checked(n::G__COUNT, "_COUNT")?)?, rt::k(K + 215 /* \\s+)? */))?, &rt::g_checked(n::G__GROUP, "_GROUP")?)?, rt::k(K + 216 /* )*)\\b */))?, &V::Int(2))?);
    rt::gset(n::G__who, rt::def(&SIG__who, vec![], self::_who));
    rt::gset(n::G__how_long, rt::def(&SIG__how_long, vec![], self::_how_long));
    rt::gset(n::G__how_getting_there, rt::def(&SIG__how_getting_there, vec![], self::_how_getting_there));
    rt::gset(n::G__by_the_sea, rt::def(&SIG__by_the_sea, vec![], self::_by_the_sea));
    rt::gset(n::G__a_carded_place, rt::def(&SIG__a_carded_place, vec![], self::_a_carded_place));
    rt::gset(n::G_a_moved_destination, rt::def(&SIG_a_moved_destination, vec![], self::a_moved_destination));
    rt::gset(n::G__the_last_line_named_an_animal, rt::def(&SIG__the_last_line_named_an_animal, vec![], self::_the_last_line_named_an_animal));
    rt::gset(n::G__keep_the_new_place, rt::def(&SIG__keep_the_new_place, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone(), rt::k(K + 0 /*  */).clone()], self::_keep_the_new_place));
    rt::gset(n::G__the_place_put_right, rt::def(&SIG__the_place_put_right, vec![], self::_the_place_put_right));
    rt::gset(n::G_a_trip, rt::def(&SIG_a_trip, vec![V::Undef, V::Undef, V::Bool(true)], self::a_trip));
    rt::gset(n::G_the_trip_they_booked, rt::def(&SIG_the_trip_they_booked, vec![], self::the_trip_they_booked));
    rt::gset(n::G__the_trip_so_far, rt::def(&SIG__the_trip_so_far, vec![], self::_the_trip_so_far));
    rt::gset(n::G__asked_last, rt::def(&SIG__asked_last, vec![], self::_asked_last));
    rt::gset(n::G__told, rt::def(&SIG__told, vec![], self::_told));
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![], self::_pick));
    rt::gset(n::G__join, rt::def(&SIG__join, vec![], self::_join));
    rt::gset(n::G_SMALL, rt::b(B::frozenset, &[rt::split(rt::k(K + 217 /* of the and on in de du van der le la */))?], &[])?);
    rt::gset(n::G__with_them, rt::def(&SIG__with_them, vec![], self::_with_them));
    rt::gset(n::G__yours, rt::def(&SIG__yours, vec![], self::_yours));
    rt::gset(n::G__mid, rt::def(&SIG__mid, vec![], self::_mid));
    rt::gset(n::G__cap, rt::def(&SIG__cap, vec![], self::_cap));
    rt::gset(n::G__seasons_we_know, rt::def(&SIG__seasons_we_know, vec![], self::_seasons_we_know));
    rt::gset(n::G__their_month, rt::def(&SIG__their_month, vec![], self::_their_month));
    rt::gset(n::G__in_its_season, rt::def(&SIG__in_its_season, vec![], self::_in_its_season));
    rt::gset(n::G__a_winter_place, rt::def(&SIG__a_winter_place, vec![], self::_a_winter_place));
    rt::gset(n::G__when_note, rt::def(&SIG__when_note, vec![V::Undef, V::Undef, V::Undef, V::Bool(false), rt::k(K + 0 /*  */).clone()], self::_when_note));
    rt::gset(n::G__the_visit_length, rt::def(&SIG__the_visit_length, vec![], self::_the_visit_length));
    rt::gset(n::G__who_note, rt::def(&SIG__who_note, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::None], self::_who_note));
    rt::gset(n::G__a_note, rt::def(&SIG__a_note, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Bool(false), rt::k(K + 0 /*  */).clone()], self::_a_note));
    rt::gset(n::G_SOMEWHERE_TO_EAT, rt::pattern(rt::k(K + 218), &V::Int(2))?);
    rt::gset(n::G_SOMEWHERE_TO_STAY, rt::pattern(rt::k(K + 219), &V::Int(2))?);
    rt::gset(n::G__a_known_city, rt::def(&SIG__a_known_city, vec![], self::_a_known_city));
    rt::gset(n::G_EAT_WITHOUT_A_CARD, rt::k(K + 220).clone());
    rt::gset(n::G_STAY_WITHOUT_A_CARD, rt::k(K + 221).clone());
    rt::gset(n::G_EAT_WITHOUT_A_TOWN, rt::k(K + 222).clone());
    rt::gset(n::G_EAT_ADVICE, rt::k(K + 223).clone());
    rt::gset(n::G_STAY_ADVICE, rt::k(K + 224).clone());
    rt::gset(n::G_STAY_WITHOUT_A_TOWN, rt::k(K + 225).clone());
    rt::gset(n::G__the_areas_of, rt::def(&SIG__the_areas_of, vec![], self::_the_areas_of));
    rt::gset(n::G__somewhere_for, rt::def(&SIG__somewhere_for, vec![], self::_somewhere_for));
    rt::gset(n::G_WEEKEND_AWAY, rt::pattern(rt::k(K + 226), &V::Int(2))?);
    rt::gset(n::G_A_BABY, rt::pattern(rt::k(K + 227), &V::Int(0))?);
    rt::gset(n::G__the_kind_of_trip, rt::def(&SIG__the_kind_of_trip, vec![], self::_the_kind_of_trip));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__the_warm_week_is_out_of_season, rt::def(&SIG__the_warm_week_is_out_of_season, vec![], self::_the_warm_week_is_out_of_season));
    rt::gset(n::G__an_event_not_a_place, rt::def(&SIG__an_event_not_a_place, vec![], self::_an_event_not_a_place));
    rt::gset(n::G_a_packing_question_about_the_trip, rt::def(&SIG_a_packing_question_about_the_trip, vec![], self::a_packing_question_about_the_trip));
    rt::gset(n::G_the_bag_beats_the_list, rt::def(&SIG_the_bag_beats_the_list, vec![], self::the_bag_beats_the_list));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::Undef, V::Bool(true)], self::reply_for));
    rt::gset(n::G_JUST_A_MONTH, rt::pattern(rt::k(K + 228), &V::Int(2))?);
    rt::gset(n::G__only_a_length, rt::def(&SIG__only_a_length, vec![], self::_only_a_length));
    rt::gset(n::G__the_month_answered, rt::def(&SIG__the_month_answered, vec![], self::_the_month_answered));
    rt::gset(n::G__PLURAL_PEOPLE, rt::b(B::frozenset, &[rt::k(K + 229).clone()], &[])?);
    rt::gset(n::G__as_a_visit, rt::def(&SIG__as_a_visit, vec![], self::_as_a_visit));
    rt::gset(n::G__a_new_trip, rt::def(&SIG__a_new_trip, vec![], self::_a_new_trip));
    rt::gset(n::G__a_length_said, rt::def(&SIG__a_length_said, vec![], self::_a_length_said));
    rt::gset(n::G__the_length_asked, rt::def(&SIG__the_length_asked, vec![], self::_the_length_asked));
    rt::gset(n::G__a_detail, rt::def(&SIG__a_detail, vec![], self::_a_detail));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
