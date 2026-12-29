//! Generated from `bot/knowledge/wording.py` by tools/py2rs.py.
//!
//! What to say.
//!
//! The message or email for a landlord, a refund, a boss, a friend. Each entry is the
//! wording itself, ready to adapt, plus the one thing to keep in mind about tone.
//!
//! The matcher in bot/knowledge/lookup.py finds the entry; bot/modules/answers.py answers.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 284;
const K: u32 = 53135;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 22873;
    pub const G_owns_the_deed: u32 = 22874;
    pub const G_MACHINE_SOUNDS: u32 = 22875;
    pub const G_entry: u32 = 22876;
    pub const G_the_fault: u32 = 22877;
    pub const G_SLIPS: u32 = 22878;
    pub const G_NOISE_WORDS: u32 = 22879;
    pub const G__A_CHILD_NAMED: u32 = 22880;
    pub const G__ONLY_SAID_ABOUT_A_CHILD: u32 = 22881;
    pub const G__SOMEBODY_AT_HOME: u32 = 22882;
    pub const G__THEIR_SCREENS: u32 = 22883;
    pub const G__MY_OWN_SCREENS: u32 = 22884;
    pub const G_the_line_said: u32 = 22885;
    pub const G__names_one_of: u32 = 22886;
    pub const G_screens_are_a_childs: u32 = 22887;
    pub const G_screens_are_somebody_elses: u32 = 22888;
    pub const G__birthday_age: u32 = 22889;
    pub const G__ordinal: u32 = 22890;
    pub const G__NO_FUSS: u32 = 22891;
    pub const G__names_an_age: u32 = 22892;
    pub const G__A_COLLEAGUE: u32 = 22893;
    pub const G__A_CLOSE_ONE: u32 = 22894;
    pub const G__card_birthday: u32 = 22895;
    pub const G__card_plain: u32 = 22896;
    pub const G__ASKS_FOR_THE_WORDS: u32 = 22897;
    pub const G__asks_for_the_words: u32 = 22898;
    pub const G_ANSWERS: u32 = 22899;
    pub const G_SPELLINGS: u32 = 22900;
    pub const G_THANKS_ANY: u32 = 22901;
    pub const G_THANKS_FLOWERS: u32 = 22902;
    pub const G_THANKS_GIFT: u32 = 22903;
    pub const G_THANKS_STAY: u32 = 22904;
    pub const G_THANKS_MEAL: u32 = 22905;
    pub const G_THANKS_WRITTEN: u32 = 22906;
    pub const G_THANKS_LIFT: u32 = 22907;
    pub const G_THANKS_FAVOUR: u32 = 22908;
    pub const G_THANKS_PERSON: u32 = 22909;
    pub const G__MOVING_OUT: u32 = 22910;
    pub const G__MOVING_AWAY: u32 = 22911;
    pub const G__BABY: u32 = 22912;
    pub const G__SAID_IT_IS_NEWS: u32 = 22913;
    pub const G__MONEY: u32 = 22914;
    pub const G__SHARED_HOUSE: u32 = 22915;
    pub const G__HOUSEHOLD_MONEY: u32 = 22916;
    pub const G__PARENT_MONEY: u32 = 22917;
    pub const G__SHARE_MONEY: u32 = 22918;
    pub const G__MESS: u32 = 22919;
    pub const G__RAISE_MONEY: u32 = 22920;
    pub const G__RAISE_CAT_OUTSIDE: u32 = 22921;
    pub const G__RAISE_CAT: u32 = 22922;
    pub const G__RAISE_ANIMAL: u32 = 22923;
    pub const G__RAISE_CHILD: u32 = 22924;
    pub const G__RAISE_HOUSE: u32 = 22925;
    pub const G__RAISE_SMOKE: u32 = 22926;
    pub const G__RAISE_EXAMPLES: u32 = 22927;
    pub const G__RAISE_PLAIN: u32 = 22928;
    pub const G__RAISE_ASK_SUBJECTS: u32 = 22929;
    pub const G__raise_example: u32 = 22930;
    pub const G__HURT_PART: u32 = 22931;
    pub const G__SOMEONE_HURT_A_PART: u32 = 22932;
    pub const G__not_a_hurt_body: u32 = 22933;
    pub const G__raise_problem: u32 = 22934;
    pub const G__TALKS_OVER: u32 = 22935;
    pub const G__saying_it: u32 = 22936;
    pub const G__thanks_has: u32 = 22937;
    pub const G_thanks_note: u32 = 22938;
    pub const G__inflections: u32 = 22939;
    pub const G__SPELLING_WORDS: u32 = 22940;
    pub const G__SPELLING_SLIPS: u32 = 22941;
    pub const G__SPELLING_ENTRY_IDS: u32 = 22942;
    pub const G__slip: u32 = 22943;
    pub const G__SPELLING_TIPS: u32 = 22944;
    pub const G__spelling: u32 = 22945;
    pub const G_SAID: u32 = 22946;
    pub const G_SAY: u32 = 22947;
    pub const G_MOURNING: u32 = 22948;
    pub const G_ON_THE_PHONE: u32 = 22949;
    pub const G__EULOGY_LENGTH: u32 = 22950;
    pub const G__EULOGY_START: u32 = 22951;
    pub const G__eulogy: u32 = 22952;
    pub const G_FOLLOW_UP_THANKS: u32 = 22953;
    pub const G_FOLLOW_UP_CHASE: u32 = 22954;
    pub const G_INTERVIEW_WORDS: u32 = 22955;
    pub const G_CHASE_WORDS: u32 = 22956;
    pub const G__said: u32 = 22957;
    pub const G_WHEN_WORDS: u32 = 22958;
    pub const G__TRADES: u32 = 22959;
    pub const G_FOLLOW_UP_ASK: u32 = 22960;
    pub const G_NOT_A_JOB: u32 = 22961;
    pub const G_FOLLOW_UP_AFTER_INTERVIEW: u32 = 22962;
    pub const G_FOLLOW_UP_WHEN: u32 = 22963;
    pub const G__follow_up_general: u32 = 22964;
    pub const G_EARLY_WORDS: u32 = 22965;
    pub const G_TIME_OFF_SCRIPT: u32 = 22966;
    pub const G_EARLY_SCRIPT: u32 = 22967;
    pub const G_TIME_OFF_SCRIPT_YES: u32 = 22968;
    pub const G_EARLY_SCRIPT_YES: u32 = 22969;
    pub const G_YES_WORDS: u32 = 22970;
    pub const G__ALREADY_HAD: u32 = 22971;
    pub const G__HAS_THE_TIME: u32 = 22972;
    pub const G__AWAY_OR_HOME: u32 = 22973;
    pub const G__USE_THE_WEEK: u32 = 22974;
    pub const G__ASKING_FRAME: u32 = 22975;
    pub const G__MONTHS_NAMED: u32 = 22976;
    pub const G__HOW_LONG: u32 = 22977;
    pub const G__ASKS_TO_HAVE: u32 = 22978;
    pub const G__ASK_VERBS: u32 = 22979;
    pub const G__asks_for_the_time: u32 = 22980;
    pub const G__time_off: u32 = 22981;
    pub const G__follow_up: u32 = 22982;
    pub const G_MY_DOG_NOISE: u32 = 22983;
    pub const G_COMFORT_SAY: u32 = 22984;
    pub const G_COMFORT: u32 = 22985;
    pub const G_NERVES_BODY: u32 = 22986;
    pub const G_SIGNS: u32 = 22987;
    pub const G_sign_said: u32 = 22988;
    pub const G__SIGN_PLURAL: u32 = 22989;
    pub const G_nerves_opening: u32 = 22990;
    pub const G_TOLD_OFF: u32 = 22991;
    pub const G_COMFORT_SITUATIONS: u32 = 22992;
    pub const G_COMFORT_UNNAMED: u32 = 22993;
    pub const G_COMFORT_LAST: u32 = 22994;
    pub const G_A_BEHAVIOUR_TOWARD_THE_ASKER: u32 = 22995;
    pub const G_COMFORT_PLAIN: u32 = 22996;
    pub const G__comfort: u32 = 22997;
    pub const G__BEING_WRITTEN: u32 = 22998;
    pub const G__the_notice_is_being_written: u32 = 22999;
    pub const G_ENTRIES: u32 = 23000;
    pub const G_TALKING_IS_NOT_A_CHAT: u32 = 23001;
    pub const G_ASKING: u32 = 23002;
    pub const G__NOT_A_SIMPLE_NO: u32 = 23003;
    pub const G_LEAVING_SPEECH: u32 = 23004;
    pub const G_A_JOB_LEFT_UNDONE: u32 = 23005;
}


/// The line as one lower-case string with spaces round it, or "" when there is no line.
pub fn the_line_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o3 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o3) { o3 } else { { let o2 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } } } }))?], &[])?)?;
    return Ok(if rt::truthy(&v_said) { { let mut s4 = String::new(); s4.push_str(" "); rt::push_str(&mut s4, &v_said); s4.push_str(" "); V::from(s4) } } else { rt::k(K + 1 /*  */).clone() });
}
static SIG_the_line_said: rt::Sig = rt::Sig { name: "the_line_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _names_one_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_phrases = a[1].clone();
    let mut v_tokens = V::Undef;
    v_tokens = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?;
    return Ok(V::Bool({ let mut r5 = false;
    'g5: for x6 in rt::iter(&v_phrases)? {
    let v_phrase = x6;
    if rt::truthy(&if rt::contains(&v_phrase, rt::k(K + 0 /*   */))? { V::Bool(rt::contains(&v_said, &v_phrase)?) } else { V::Bool(rt::contains(&v_tokens, &v_phrase)?) }) { r5 = true; break 'g5; }
    }
r5 }));
}
static SIG__names_one_of: rt::Sig = rt::Sig { name: "_names_one_of", params: &["said", "phrases"], positional: 2, vararg: false, kwarg: false };

/// True when the screens in the line belong to a child, so a parent's limit answer fits.
pub fn screens_are_a_childs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::the_line_said(&[v_understood.clone()])?;
    if !rt::truthy(&rt::strip(&v_said)?) {
        return Ok(V::Bool(true));
    }
    if { let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::g(n::G__ONLY_SAID_ABOUT_A_CHILD))? {
    let v_phrase = x8;
    if rt::contains(&v_said, &v_phrase)? { r7 = true; break 'g7; }
    }
r7 } {
        return Ok(V::Bool(true));
    }
    return Ok(self::_names_one_of(&[v_said.clone(), rt::g(n::G__A_CHILD_NAMED)])?);
}
static SIG_screens_are_a_childs: rt::Sig = rt::Sig { name: "screens_are_a_childs", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the phone in the line is not the writer's own.
///
/// A line that says "my phone" or "im on" is the writer's whatever else it names, which is what
/// keeps "my girlfriend says im always on my phone" off the card about her phone.
pub fn screens_are_somebody_elses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::the_line_said(&[v_understood.clone()])?;
    if !rt::truthy(&rt::strip(&v_said)?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MY_OWN_SCREENS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::screens_are_a_childs(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__THEIR_SCREENS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r9 = false;
    'g9: for x10 in rt::iter(&rt::g(n::G__SOMEBODY_AT_HOME))? {
    let v_phrase = x10;
    if rt::contains(&v_said, &rt::add(&v_phrase, rt::k(K + 0 /*   */))?)? { r9 = true; break 'g9; }
    }
r9 }));
}
static SIG_screens_are_somebody_elses: rt::Sig = rt::Sig { name: "screens_are_somebody_elses", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The age the line names, as an int, or None.
///
/// A card for a child of seven answered with an example that said "Happy 40th": the phrasing was
/// a fixed string, so the number in it was the number in the person who wrote it. People give the
/// age as an ordinal ("70th", "7th"), or as a plain number after the word ("turning 7", "turns 5").
pub fn _birthday_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_age = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_found = rt::b(B::re_search, &[rt::k(K + 5 /* \\b(\\d{1,3})(?:st|nd|rd|th)\\b */).clone(), v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        v_found = rt::b(B::re_search, &[rt::k(K + 6 /* (?:birthday|turning|turns|going on|hits?)\\D{0,12}(\\d{1,3})\\b */).clone(), v_said.clone()], &[])?;
    }
    if !rt::truthy(&v_found) {
        v_found = rt::b(B::re_search, &[rt::k(K + 7).clone(), v_said.clone()], &[])?;
    }
    if !rt::truthy(&v_found) {
        v_found = rt::b(B::re_search, &[rt::k(K + 8 /* \\b(\\d{1,2})\\s*(?:year|yr)s?[ -]?old\\b */).clone(), v_said.clone()], &[])?;
    }
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_age = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
    return Ok(if { let c12_0 = V::Int(1); let c12_1 = v_age.clone(); rt::le(&c12_0, &c12_1)? && { let c12_2 = V::Int(120); rt::le(&c12_1, &c12_2)? } } { v_age.clone() } else { V::None });
}
static SIG__birthday_age: rt::Sig = rt::Sig { name: "_birthday_age", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _ordinal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    if rt::contains(rt::k(K + 9), &rt::rem(&v_number, &V::Int(100))?)? {
        return Ok(rt::rem(rt::k(K + 10 /* %dth */), &v_number)?);
    }
    return Ok(rt::rem(rt::k(K + 11 /* %d%s */), &V::tuple(vec![v_number.clone(), rt::method(&{ let mut d13 = rt::Dict::default();
rt::dict_put(&mut d13, V::Int(1), rt::k(K + 12 /* st */).clone())?;
rt::dict_put(&mut d13, V::Int(2), rt::k(K + 13 /* nd */).clone())?;
rt::dict_put(&mut d13, V::Int(3), rt::k(K + 14 /* rd */).clone())?;
V::dict(d13) }, "get", &[rt::rem(&v_number, &V::Int(10))?, rt::k(K + 15 /* th */).clone()], &[])?]))?);
}
static SIG__ordinal: rt::Sig = rt::Sig { name: "_ordinal", params: &["number"], positional: 1, vararg: false, kwarg: false };

/// The line gives the age the card is for, which is what picks its example.
///
/// One signal, the same weight as a key word, and the card still has to be in the line: a
/// birthday card row is the answer to "what do i write in my nans card", but only the age
/// says which card it is when the line never says "birthday".
pub fn _names_an_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::Bool(!rt::is_none(&self::_birthday_age(&[v_words.clone()])?)));
}
static SIG__names_an_age: rt::Sig = rt::Sig { name: "_names_an_age", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The words for a birthday card, with the age the person gave rather than a made-up one.
pub fn _card_birthday(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_age = V::Undef;
    let mut v_which = V::Undef;
    let mut v_example = V::Undef;
    v_reading = if rt::isa(&v_reading, &[B::dict]) { v_reading.clone() } else { V::dict(rt::Dict::default()) };
    v_said = { let o16 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o16) { o16 } else { { let o15 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } } } };
    v_age = self::_birthday_age(&[v_said.clone()])?;
    v_which = if rt::truthy(&v_age) { self::_ordinal(&[v_age.clone()])? } else { rt::k(K + 16 /* birthday */).clone() };
    if rt::truthy(&rt::method(&rt::g(n::G__NO_FUSS), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::rem(rt::k(K + 17), &v_which)?);
    }
    if (rt::truthy(&v_age) && rt::lt(&v_age, &V::Int(13))?) {
        v_example = rt::rem(rt::k(K + 18), &v_which)?;
    } else {
        if (rt::truthy(&v_age) && rt::lt(&v_age, &V::Int(18))?) {
            v_example = rt::rem(rt::k(K + 19), &v_which)?;
        } else {
            if rt::truthy(&rt::method(&rt::g(n::G__A_COLLEAGUE), "search", &[v_said.clone()], &[])?) {
                v_example = rt::rem(rt::k(K + 20), &v_which)?;
            } else {
                if rt::truthy(&rt::method(&rt::g(n::G__A_CLOSE_ONE), "search", &[v_said.clone()], &[])?) {
                    v_example = rt::rem(rt::k(K + 21), &v_which)?;
                } else {
                    v_example = rt::rem(rt::k(K + 22), &v_which)?;
                }
            }
        }
    }
    return Ok(rt::add(rt::k(K + 23), &v_example)?);
}
static SIG__card_birthday: rt::Sig = rt::Sig { name: "_card_birthday", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The card for an occasion the line never names, and the quiet one when it asks for one.
///
/// "what do i write in a card for my neighbour" is the two-line note, and that is right for a
/// card with no occasion. The same line with a person who hates a fuss in it ("a card for
/// someone who hates a big do") is asking for the quiet card, and the whole paragraph about
/// naming one real thing and one wish is exactly what they said they did not want.
pub fn _card_plain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_reading = if rt::isa(&v_reading, &[B::dict]) { v_reading.clone() } else { V::dict(rt::Dict::default()) };
    v_said = { let o19 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o19) { o19 } else { { let o18 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 1 /*  */).clone() } } } };
    if rt::truthy(&rt::method(&rt::g(n::G__NO_FUSS), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 24).clone());
    }
    return Ok(rt::k(K + 25).clone());
}
static SIG__card_plain: rt::Sig = rt::Sig { name: "_card_plain", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// A shape: the line asks what words to use, whatever modal carries the ask.
pub fn _asks_for_the_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ASKS_FOR_THE_WORDS), "search", &[rt::lower(&rt::str(&{ let o20 = v_line.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)));
}
static SIG__asks_for_the_words: rt::Sig = rt::Sig { name: "_asks_for_the_words", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The example sentence for this line, from the subject it names - or None.
pub fn _raise_example(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_patterns = a[1].clone();
    let mut v_pattern = V::Undef;
    let mut v_words = V::Undef;
    'l22: for x21 in rt::iter(&rt::g(n::G__RAISE_EXAMPLES))? {
        let w23 = x21;
        let u23 = rt::unpack(&w23, 2)?;
        v_pattern = u23[0].clone();
        v_words = u23[1].clone();
        if (!rt::is_none(&v_patterns) && !rt::contains(&v_patterns, &v_pattern)?) {
            continue 'l22;
        }
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_line.clone()], &[])?) {
            return Ok(v_words.clone());
        }
    }
    return Ok(V::None);
}
static SIG__raise_example: rt::Sig = rt::Sig { name: "_raise_example", params: &["line", "patterns"], positional: 2, vararg: false, kwarg: false };

/// False for a line whose "hurt" is on a body, which the body tables answer better.
pub fn _not_a_hurt_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o27 = rt::get(&{ let o29 = v_understood.clone(); if rt::truthy(&o29) { o29 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o27) { o27 } else { { let o24 = rt::get(&{ let o26 = v_understood.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 1 /*  */).clone() } } } });
    return Ok(V::Bool(rt::is_none(&rt::method(&rt::g(n::G__SOMEONE_HURT_A_PART), "search", &[v_line.clone()], &[])?)));
}
static SIG__not_a_hurt_body: rt::Sig = rt::Sig { name: "_not_a_hurt_body", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The same advice for every problem between friends, with an example that fits this one.
pub fn _raise_problem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_example = V::Undef;
    v_line = rt::str(&{ let o33 = rt::get(&{ let o35 = v_understood.clone(); if rt::truthy(&o35) { o35 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o33) { o33 } else { { let o30 = rt::get(&{ let o32 = v_understood.clone(); if rt::truthy(&o32) { o32 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o30) { o30 } else { rt::k(K + 1 /*  */).clone() } } } });
    v_example = { let o36 = self::_raise_example(&[v_line.clone(), V::None])?; if rt::truthy(&o36) { o36 } else { rt::g(n::G__RAISE_PLAIN) } };
    return Ok(rt::add(&rt::add(rt::k(K + 26), &v_example)?, rt::k(K + 27))?);
}
static SIG__raise_problem: rt::Sig = rt::Sig { name: "_raise_problem", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How to say one specific piece of news to the people it concerns.
pub fn _saying_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_example = V::Undef;
    v_line = rt::str(&{ let o40 = rt::get(&{ let o42 = v_understood.clone(); if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o40) { o40 } else { { let o37 = rt::get(&{ let o39 = v_understood.clone(); if rt::truthy(&o39) { o39 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o37) { o37 } else { rt::k(K + 1 /*  */).clone() } } } });
    if rt::truthy(&rt::method(&rt::g(n::G__TALKS_OVER), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 28).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MOVING_OUT), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 29).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MOVING_AWAY), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 30).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__BABY), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 31).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__RAISE_SMOKE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__RAISE_HOUSE), "search", &[v_line.clone()], &[])?)) {
        v_example = { let o43 = self::_raise_example(&[v_line.clone(), rt::g(n::G__RAISE_ASK_SUBJECTS)])?; if rt::truthy(&o43) { o43 } else { rt::k(K + 32).clone() } };
        return Ok(rt::add(&rt::add(rt::k(K + 33), &v_example)?, rt::k(K + 34))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MESS), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 35).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__SHARED_HOUSE), "search", &[v_line.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G__MONEY), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__SHARE_MONEY), "search", &[v_line.clone()], &[])?))) {
        return Ok(rt::k(K + 36).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__PARENT_MONEY), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__MONEY), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__HOUSEHOLD_MONEY), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 37).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__SAID_IT_IS_NEWS), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 38).clone());
}
static SIG__saying_it: rt::Sig = rt::Sig { name: "_saying_it", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the line named one of these words or phrases.
pub fn _thanks_has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_typed = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_word = V::Undef;
    v_typed = V::set({ let mut t44 = rt::Set::default();
    for x45 in rt::iter(&{ let o46 = rt::get(&v_understood, rt::k(K + 40 /* words */))?; if rt::truthy(&o46) { o46 } else { rt::k(K + 39).clone() } })? {
    let v_word = x45;
    let y44 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t44, y44)?;
    }
t44 });
    v_clean = rt::lower(&{ let o48 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o48) { o48 } else { { let o47 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o47) { o47 } else { rt::k(K + 1 /*  */).clone() } } } })?;
    'l50: for x49 in rt::iter(&v_words)? {
        v_word = x49;
        if rt::contains(&v_word, rt::k(K + 0 /*   */))? {
            if rt::contains(&v_clean, &v_word)? {
                return Ok(V::Bool(true));
            }
        } else {
            if rt::contains(&v_typed, &v_word)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__thanks_has: rt::Sig = rt::Sig { name: "_thanks_has", params: &["understood", "words"], positional: 2, vararg: false, kwarg: false };

/// A thank-you note about the thing this line names, in two or three lines.
///
/// Public because the language domain answers "how do i write a thank you note" with it too:
/// that entry used to carry one example, and the example was always the same afternoon with
/// some twins, so a note to a teacher or a nurse came back about a cake.
pub fn thanks_note(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_thanks_has(&[v_understood.clone(), rt::g(n::G_THANKS_FLOWERS)])?) {
        return Ok(rt::k(K + 41).clone());
    }
    if rt::truthy(&self::_thanks_has(&[v_understood.clone(), rt::g(n::G_THANKS_GIFT)])?) {
        return Ok(rt::k(K + 42).clone());
    }
    if rt::truthy(&self::_thanks_has(&[v_understood.clone(), rt::g(n::G_THANKS_STAY)])?) {
        return Ok(rt::k(K + 43).clone());
    }
    if rt::truthy(&self::_thanks_has(&[v_understood.clone(), rt::g(n::G_THANKS_MEAL)])?) {
        return Ok(rt::k(K + 44).clone());
    }
    if rt::truthy(&self::_thanks_has(&[v_understood.clone(), rt::g(n::G_THANKS_LIFT)])?) {
        return Ok(rt::k(K + 45).clone());
    }
    if rt::truthy(&self::_thanks_has(&[v_understood.clone(), rt::g(n::G_THANKS_FAVOUR)])?) {
        return Ok(rt::k(K + 46).clone());
    }
    if rt::truthy(&self::_thanks_has(&[v_understood.clone(), rt::g(n::G_THANKS_PERSON)])?) {
        return Ok(rt::k(K + 47).clone());
    }
    return Ok(rt::g(n::G_THANKS_ANY));
}
static SIG_thanks_note: rt::Sig = rt::Sig { name: "thanks_note", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The forms of a table word people actually type: "separately" and "separates" ask the same
/// question as "separate", and the matcher does not make them from the base word.
pub fn _inflections(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_forms = V::Undef;
    v_forms = rt::set(vec![v_word.clone()])?;
    if (!rt::contains(&v_word, rt::k(K + 0 /*   */))? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))?) {
        let _ = rt::method(&v_forms, "update", &[rt::set(vec![rt::add(&v_word, rt::k(K + 48 /* ly */))?, rt::add(&v_word, rt::k(K + 49 /* s */))?, rt::add(&v_word, rt::k(K + 50 /* es */))?, rt::add(&v_word, rt::k(K + 51 /* ing */))?, rt::add(&v_word, rt::k(K + 52 /* ed */))?])?], &[])?;
        if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 53 /* e */).clone()], &[])?) {
            let _ = rt::method(&v_forms, "update", &[rt::set(vec![rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 51 /* ing */))?, rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 52 /* ed */))?, rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 48 /* ly */))?])?], &[])?;
        }
    }
    return Ok(v_forms.clone());
}
static SIG__inflections: rt::Sig = rt::Sig { name: "_inflections", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Why the word this line asks about is spelled the way it is.
pub fn _spelling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_word = V::Undef;
    let mut v_tip = V::Undef;
    let mut v_phrase = V::Undef;
    v_clean = rt::lower(&{ let o51 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o51) { o51 } else { rt::k(K + 1 /*  */).clone() } })?;
    'l53: for x52 in rt::iter(&rt::split(&rt::method(&rt::method(&rt::method(&v_clean, "replace", &[rt::k(K + 54 /* ? */).clone(), rt::k(K + 0 /*   */).clone()], &[])?, "replace", &[rt::k(K + 55 /* , */).clone(), rt::k(K + 0 /*   */).clone()], &[])?, "replace", &[rt::k(K + 56 /* : */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?)? {
        v_word = x52;
        v_tip = rt::get(&rt::g(n::G__SPELLING_TIPS), &rt::method(&v_word, "strip", &[rt::k(K + 57 /* . */).clone()], &[])?)?;
        if rt::truthy(&v_tip) {
            return Ok(v_tip.clone());
        }
    }
    'l55: for x54 in rt::iter(&rt::method(&rt::g(n::G__SPELLING_TIPS), "items", &[], &[])?)? {
        let w56 = x54;
        let u56 = rt::unpack(&w56, 2)?;
        v_phrase = u56[0].clone();
        v_tip = u56[1].clone();
        if (rt::contains(&v_phrase, rt::k(K + 0 /*   */))? && rt::contains(&v_clean, &v_phrase)?) {
            return Ok(v_tip.clone());
        }
    }
    return Ok(V::None);
}
static SIG__spelling: rt::Sig = rt::Sig { name: "_spelling", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The structure, the length and the opening line, depending on what was asked.
pub fn _eulogy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_has = V::Undef;
    v_clean = rt::lower(&{ let o57 = rt::get(&{ let o59 = v_understood.clone(); if rt::truthy(&o59) { o59 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 1 /*  */).clone() } })?;
    v_has = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_clean = v_clean.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_wanted = a[0].clone();
    Ok(V::Bool({ let mut r60 = false;
    'g60: for x61 in rt::iter(&v_wanted)? {
    let v_shape = x61;
    if rt::contains(&v_clean, &v_shape)? { r60 = true; break 'g60; }
    }
r60 }))
}) };
    if rt::truthy(&rt::call(&v_has.clone(), &{ let mut i62: Vec<V> = Vec::new();
i62.extend(rt::collect(&rt::g(n::G__EULOGY_LENGTH))?); i62 }, &[])?) {
        return Ok(rt::k(K + 58).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &{ let mut i63: Vec<V> = Vec::new();
i63.extend(rt::collect(&rt::g(n::G__EULOGY_START))?); i63 }, &[])?) {
        return Ok(rt::k(K + 59).clone());
    }
    return Ok(rt::k(K + 60).clone());
}
static SIG__eulogy: rt::Sig = rt::Sig { name: "_eulogy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_word = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 61 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 61 /* \\b */))?, v_said.clone()], &[])?)));
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["said", "word"], positional: 2, vararg: false, kwarg: false };

/// A line that asks how long to wait before following up, with nothing named in it at all.
pub fn _follow_up_general(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::g(n::G_FOLLOW_UP_WHEN));
}
static SIG__follow_up_general: rt::Sig = rt::Sig { name: "_follow_up_general", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a request for time off, not a statement that the time is theirs.
///
/// The reply function can stand down, but the row the table picks should be the row that
/// answers, or a test that reads the table sees the wrong one. Both checks live here.
pub fn _asks_for_the_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o65 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o65) { o65 } else { { let o64 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o64) { o64 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    if { let mut r66 = false;
    'g66: for x67 in rt::iter(&rt::g(n::G__ALREADY_HAD))? {
    let v_phrase = x67;
    if rt::contains(&v_said, &v_phrase)? { r66 = true; break 'g66; }
    }
r66 } {
        return Ok(V::Bool(false));
    }
    if { let mut r68 = false;
    'g68: for x69 in rt::iter(&rt::g(n::G__AWAY_OR_HOME))? {
    let v_phrase = x69;
    if rt::contains(&v_said, &v_phrase)? { r68 = true; break 'g68; }
    }
r68 } {
        return Ok(V::Bool(false));
    }
    if { let mut r70 = false;
    'g70: for x71 in rt::iter(&rt::g(n::G__USE_THE_WEEK))? {
    let v_phrase = x71;
    if rt::contains(&v_said, &v_phrase)? { r70 = true; break 'g70; }
    }
r70 } {
        return Ok(V::Bool(false));
    }
    if (({ let mut r72 = false;
    'g72: for x73 in rt::iter(&rt::g(n::G__MONTHS_NAMED))? {
    let v_word = x73;
    if rt::contains(&v_said, &v_word)? { r72 = true; break 'g72; }
    }
r72 } || { let mut r74 = false;
    'g74: for x75 in rt::iter(&rt::g(n::G__HOW_LONG))? {
    let v_word = x75;
    if rt::contains(&v_said, &v_word)? { r74 = true; break 'g74; }
    }
r74 }) && !{ let mut r76 = false;
    'g76: for x77 in rt::iter(&rt::g(n::G__ASKS_TO_HAVE))? {
    let v_word = x77;
    if rt::contains(&v_said, &v_word)? { r76 = true; break 'g76; }
    }
r76 }) {
        return Ok(V::Bool(false));
    }
    if ({ let mut r78 = false;
    'g78: for x79 in rt::iter(&rt::g(n::G__HAS_THE_TIME))? {
    let v_phrase = x79;
    if rt::contains(&v_said, &v_phrase)? { r78 = true; break 'g78; }
    }
r78 } && !{ let mut r80 = false;
    'g80: for x81 in rt::iter(&rt::g(n::G__ASKING_FRAME))? {
    let v_phrase = x81;
    if rt::contains(&v_said, &v_phrase)? { r80 = true; break 'g80; }
    }
r80 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r82 = false;
    'g82: for x83 in rt::iter(&rt::g(n::G__ASKING_FRAME))? {
    let v_phrase = x83;
    if rt::contains(&v_said, &v_phrase)? { r82 = true; break 'g82; }
    }
r82 }));
}
static SIG__asks_for_the_time: rt::Sig = rt::Sig { name: "_asks_for_the_time", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A day off wants the dates; an afternoon off wants the time and who covers it.
pub fn _time_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_early = V::Undef;
    let mut v_asking = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o85 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o85) { o85 } else { { let o84 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o84) { o84 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_early = V::Bool({ let mut r86 = false;
    'g86: for x87 in rt::iter(&rt::g(n::G_EARLY_WORDS))? {
    let v_phrase = x87;
    if (rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_phrase)?, rt::k(K + 0 /*   */))?)? || rt::contains(&v_said, &v_phrase)?) { r86 = true; break 'g86; }
    }
r86 });
    v_asking = V::Bool({ let mut r88 = false;
    'g88: for x89 in rt::iter(&rt::g(n::G_YES_WORDS))? {
    let v_word = x89;
    if rt::contains(&v_said, &v_word)? { r88 = true; break 'g88; }
    }
r88 });
    if rt::truthy(&v_early) {
        return Ok(if rt::truthy(&v_asking) { rt::g(n::G_EARLY_SCRIPT_YES) } else { rt::g(n::G_EARLY_SCRIPT) });
    }
    return Ok(if rt::truthy(&v_asking) { rt::g(n::G_TIME_OFF_SCRIPT_YES) } else { rt::g(n::G_TIME_OFF_SCRIPT) });
}
static SIG__time_off: rt::Sig = rt::Sig { name: "_time_off", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The thank-you note if there was an interview, the chase if there has not been one yet.
pub fn _follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_thanked = V::Undef;
    let mut v_chasing = V::Undef;
    v_said = { let o91 = rt::get(&v_understood, rt::k(K + 62 /* norm_text */))?; if rt::truthy(&o91) { o91 } else { { let o90 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o90) { o90 } else { rt::k(K + 1 /*  */).clone() } } } };
    v_thanked = V::Bool({ let mut r92 = false;
    'g92: for x93 in rt::iter(&rt::g(n::G_INTERVIEW_WORDS))? {
    let v_word = x93;
    if rt::truthy(&self::_said(&[v_said.clone(), v_word.clone()])?) { r92 = true; break 'g92; }
    }
r92 });
    v_chasing = V::Bool({ let mut r94 = false;
    'g94: for x95 in rt::iter(&rt::g(n::G_CHASE_WORDS))? {
    let v_word = x95;
    if rt::truthy(&self::_said(&[v_said.clone(), v_word.clone()])?) { r94 = true; break 'g94; }
    }
r94 });
    if { let mut r96 = false;
    'g96: for x97 in rt::iter(&rt::g(n::G_WHEN_WORDS))? {
    let v_word = x97;
    if rt::truthy(&self::_said(&[v_said.clone(), v_word.clone()])?) { r96 = true; break 'g96; }
    }
r96 } {
        return Ok(if rt::truthy(&v_thanked) { rt::g(n::G_FOLLOW_UP_AFTER_INTERVIEW) } else { rt::g(n::G_FOLLOW_UP_CHASE) });
    }
    if rt::truthy(&v_thanked) {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![rt::g(n::G_FOLLOW_UP_THANKS), rt::g(n::G_FOLLOW_UP_CHASE)])], &[])?);
    }
    if rt::truthy(&v_chasing) {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![rt::g(n::G_FOLLOW_UP_CHASE), rt::g(n::G_FOLLOW_UP_THANKS)])], &[])?);
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![rt::g(n::G_FOLLOW_UP_THANKS), rt::g(n::G_FOLLOW_UP_CHASE)])], &[])?);
}
static SIG__follow_up: rt::Sig = rt::Sig { name: "_follow_up", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The sign the person actually named, in their words, or None when they named none.
pub fn sign_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_label = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o98 = v_text.clone(); if rt::truthy(&o98) { o98 } else { rt::k(K + 1 /*  */).clone() } }))?;
    'l100: for x99 in rt::iter(&rt::g(n::G_SIGNS))? {
        let w101 = x99;
        let u101 = rt::unpack(&w101, 2)?;
        v_phrases = u101[0].clone();
        v_label = u101[1].clone();
        if { let mut r102 = false;
        'g102: for x103 in rt::iter(&v_phrases)? {
        let v_phrase = x103;
        if rt::contains(&v_said, &v_phrase)? { r102 = true; break 'g102; }
        }
r102 } {
            return Ok(v_label.clone());
        }
    }
    return Ok(V::None);
}
static SIG_sign_said: rt::Sig = rt::Sig { name: "sign_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// `Shaky hands before an interview are ...` in the person's own words.
///
/// `situation` is "before an exam"; `tail` starts with the predicate ("adrenaline, not a bug").
/// A line that names no sign gets "That feeling", which is true of every one of them.
pub fn nerves_opening(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_situation = a[1].clone();
    let mut v_tail = a[2].clone();
    let mut v_label = V::Undef;
    v_label = self::sign_said(&[v_text.clone()])?;
    if rt::is_none(&v_label) {
        return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 63 /* That feeling  */), &v_situation)?, rt::k(K + 64 /*  is  */))?, &v_tail)?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&v_label, rt::k(K + 0 /*   */))?, &v_situation)?, &if rt::contains(&rt::g(n::G__SIGN_PLURAL), &v_label)? { rt::k(K + 65 /*  are  */).clone() } else { rt::k(K + 64 /*  is  */).clone() })?, &v_tail)?);
}
static SIG_nerves_opening: rt::Sig = rt::Sig { name: "nerves_opening", params: &["text", "situation", "tail"], positional: 3, vararg: false, kwarg: false };

/// The first sentence for the bad thing the line names, and the same rule under it.
pub fn _comfort(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_words = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o104 = rt::get(&{ let o106 = v_understood.clone(); if rt::truthy(&o106) { o106 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o104) { o104 } else { rt::k(K + 1 /*  */).clone() } })?)?, rt::k(K + 0 /*   */))?;
    v_leans = rt::get(&{ let o108 = v_understood.clone(); if rt::truthy(&o108) { o108 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 66 /* leans_on */))?;
    v_earlier = rt::k(K + 1 /*  */).clone();
    if (rt::isa(&v_leans, &[B::dict]) && rt::isa(&rt::get(&v_leans, rt::k(K + 40 /* words */))?, &[B::list])) {
        v_earlier = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l109: Vec<V> = Vec::new();
        for x110 in rt::iter(&rt::index(&v_leans, rt::k(K + 40 /* words */))?)? {
        let v_w = x110;
        if !rt::isa(&v_w, &[B::str]) { continue; }
        l109.push(v_w.clone());
        }
l109 })?)?)?, rt::k(K + 0 /*   */))?;
    }
    'l112: for x111 in rt::iter(&rt::g(n::G_COMFORT))? {
        let w113 = x111;
        let u113 = rt::unpack(&w113, 2)?;
        v_words = u113[0].clone();
        v_reply = u113[1].clone();
        'l115: for x114 in rt::iter(&v_words)? {
            v_word = x114;
            if rt::contains(&v_word, rt::k(K + 0 /*   */))? {
                if (rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? || rt::contains(&v_earlier, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)?) {
                    return Ok(v_reply.clone());
                }
            } else {
                if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 61 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 61 /* \\b */))?, rt::add(&v_said, &v_earlier)?], &[])?) {
                    return Ok(v_reply.clone());
                }
            }
        }
    }
    if !{ let mut r116 = false;
    'g116: for x117 in rt::iter(&rt::add(&rt::g(n::G_COMFORT_SITUATIONS), &rt::g(n::G_COMFORT_UNNAMED))?)? {
    let v_word = x117;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 61 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 61 /* \\b */))?, rt::add(&v_said, &v_earlier)?], &[])?) { r116 = true; break 'g116; }
    }
r116 } {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_COMFORT_LAST));
}
static SIG__comfort: rt::Sig = rt::Sig { name: "_comfort", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the notice is being written now, rather than reported after the fact.
pub fn _the_notice_is_being_written(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    v_reading = { let o119 = v_understood.clone(); if rt::truthy(&o119) { o119 } else { V::dict(rt::Dict::default()) } };
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__BEING_WRITTEN), "search", &[rt::str(&{ let o120 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o120) { o120 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)));
}
static SIG__the_notice_is_being_written: rt::Sig = rt::Sig { name: "_the_notice_is_being_written", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_owns_the_deed, rt::import_from(crate::compose::repair::ID, "owns_the_deed")?);
    rt::gset(n::G_MACHINE_SOUNDS, rt::import_from(crate::knowledge::lookup::ID, "MACHINE_SOUNDS")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_the_fault, rt::import_from(crate::knowledge::lookup::ID, "the_fault")?);
    rt::gset(n::G_SLIPS, rt::import_from(crate::knowledge::lookup::ID, "SLIPS")?);
    rt::gset(n::G_NOISE_WORDS, rt::k(K + 67).clone());
    rt::gset(n::G__A_CHILD_NAMED, rt::k(K + 68).clone());
    rt::gset(n::G__ONLY_SAID_ABOUT_A_CHILD, rt::k(K + 69).clone());
    rt::gset(n::G__SOMEBODY_AT_HOME, rt::k(K + 70).clone());
    rt::gset(n::G__THEIR_SCREENS, rt::pattern(rt::k(K + 71), &V::Int(0))?);
    rt::gset(n::G__MY_OWN_SCREENS, rt::pattern(rt::k(K + 72), &V::Int(0))?);
    rt::gset(n::G_the_line_said, rt::def(&SIG_the_line_said, vec![], self::the_line_said));
    rt::gset(n::G__names_one_of, rt::def(&SIG__names_one_of, vec![], self::_names_one_of));
    rt::gset(n::G_screens_are_a_childs, rt::def(&SIG_screens_are_a_childs, vec![], self::screens_are_a_childs));
    rt::gset(n::G_screens_are_somebody_elses, rt::def(&SIG_screens_are_somebody_elses, vec![], self::screens_are_somebody_elses));
    rt::gset(n::G__birthday_age, rt::def(&SIG__birthday_age, vec![], self::_birthday_age));
    rt::gset(n::G__ordinal, rt::def(&SIG__ordinal, vec![], self::_ordinal));
    rt::gset(n::G__NO_FUSS, rt::pattern(rt::k(K + 73), &V::Int(0))?);
    rt::gset(n::G__names_an_age, rt::def(&SIG__names_an_age, vec![], self::_names_an_age));
    rt::gset(n::G__A_COLLEAGUE, rt::pattern(rt::k(K + 74), &V::Int(0))?);
    rt::gset(n::G__A_CLOSE_ONE, rt::pattern(rt::k(K + 75), &V::Int(0))?);
    rt::gset(n::G__card_birthday, rt::def(&SIG__card_birthday, vec![], self::_card_birthday));
    rt::gset(n::G__card_plain, rt::def(&SIG__card_plain, vec![], self::_card_plain));
    rt::gset(n::G__ASKS_FOR_THE_WORDS, rt::pattern(rt::k(K + 76), &V::Int(0))?);
    rt::gset(n::G__asks_for_the_words, rt::def(&SIG__asks_for_the_words, vec![], self::_asks_for_the_words));
    rt::gset(n::G_ANSWERS, rt::k(K + 77).clone());
    rt::gset(n::G_SPELLINGS, rt::k(K + 78).clone());
    rt::gset(n::G_THANKS_ANY, rt::k(K + 79).clone());
    rt::gset(n::G_THANKS_FLOWERS, rt::k(K + 80).clone());
    rt::gset(n::G_THANKS_GIFT, rt::k(K + 81).clone());
    rt::gset(n::G_THANKS_STAY, rt::k(K + 82).clone());
    rt::gset(n::G_THANKS_MEAL, rt::k(K + 83).clone());
    rt::gset(n::G_THANKS_WRITTEN, rt::k(K + 84).clone());
    rt::gset(n::G_THANKS_LIFT, rt::k(K + 85).clone());
    rt::gset(n::G_THANKS_FAVOUR, rt::k(K + 86).clone());
    rt::gset(n::G_THANKS_PERSON, rt::k(K + 87).clone());
    rt::gset(n::G__MOVING_OUT, rt::pattern(rt::k(K + 88), &V::Int(2))?);
    rt::gset(n::G__MOVING_AWAY, rt::pattern(rt::k(K + 89), &V::Int(2))?);
    rt::gset(n::G__BABY, rt::pattern(rt::k(K + 90), &V::Int(2))?);
    rt::gset(n::G__SAID_IT_IS_NEWS, rt::pattern(rt::k(K + 91), &V::Int(2))?);
    rt::gset(n::G__MONEY, rt::pattern(rt::k(K + 92), &V::Int(2))?);
    rt::gset(n::G__SHARED_HOUSE, rt::pattern(rt::k(K + 93 /* \\b(?:housemate|flatmate|roommate|house ?mate)s?\\b */), &V::Int(2))?);
    rt::gset(n::G__HOUSEHOLD_MONEY, rt::pattern(rt::k(K + 94), &V::Int(2))?);
    rt::gset(n::G__PARENT_MONEY, rt::pattern(rt::k(K + 95), &V::Int(2))?);
    rt::gset(n::G__SHARE_MONEY, rt::pattern(rt::k(K + 96), &V::Int(2))?);
    rt::gset(n::G__MESS, rt::pattern(rt::k(K + 97), &V::Int(2))?);
    rt::gset(n::G__RAISE_MONEY, rt::pattern(rt::k(K + 98), &V::Int(2))?);
    rt::gset(n::G__RAISE_CAT_OUTSIDE, rt::pattern(rt::k(K + 99), &V::Int(2))?);
    rt::gset(n::G__RAISE_CAT, rt::pattern(rt::k(K + 100 /* \\b(?:cat|cats|kitten|kittens)\\b */), &V::Int(2))?);
    rt::gset(n::G__RAISE_ANIMAL, rt::pattern(rt::k(K + 101 /* \\b(?:dog|dogs|puppy|pets?|animal|horse|rabbit|parrot)\\b */), &V::Int(2))?);
    rt::gset(n::G__RAISE_CHILD, rt::pattern(rt::k(K + 102), &V::Int(2))?);
    rt::gset(n::G__RAISE_HOUSE, rt::pattern(rt::k(K + 103), &V::Int(2))?);
    rt::gset(n::G__RAISE_SMOKE, rt::pattern(rt::k(K + 104 /* \\bsmok\\w*|\\bcigarette\\w*|\\bvap\\w*|\\bsmoking\\b */), &V::Int(2))?);
    rt::gset(n::G__RAISE_EXAMPLES, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G__RAISE_CAT_OUTSIDE, "_RAISE_CAT_OUTSIDE")?, rt::k(K + 105).clone()]), V::tuple(vec![rt::g_checked(n::G__RAISE_CAT, "_RAISE_CAT")?, rt::k(K + 106).clone()]), V::tuple(vec![rt::g_checked(n::G__RAISE_ANIMAL, "_RAISE_ANIMAL")?, rt::k(K + 107).clone()]), V::tuple(vec![rt::g_checked(n::G__RAISE_CHILD, "_RAISE_CHILD")?, rt::k(K + 108).clone()]), V::tuple(vec![rt::g_checked(n::G__RAISE_SMOKE, "_RAISE_SMOKE")?, rt::k(K + 109).clone()]), V::tuple(vec![rt::g_checked(n::G__RAISE_HOUSE, "_RAISE_HOUSE")?, rt::k(K + 32).clone()]), V::tuple(vec![rt::g_checked(n::G__RAISE_MONEY, "_RAISE_MONEY")?, rt::k(K + 110 /* \"I lent you £200 and I have been unsure how to bring it up\" */).clone()])]));
    rt::gset(n::G__RAISE_PLAIN, rt::k(K + 111 /* \"I felt left out when the plans changed\" */).clone());
    rt::gset(n::G__RAISE_ASK_SUBJECTS, V::tuple(vec![rt::g_checked(n::G__RAISE_CAT_OUTSIDE, "_RAISE_CAT_OUTSIDE")?, rt::g_checked(n::G__RAISE_CAT, "_RAISE_CAT")?, rt::g_checked(n::G__RAISE_ANIMAL, "_RAISE_ANIMAL")?, rt::g_checked(n::G__RAISE_CHILD, "_RAISE_CHILD")?, rt::g_checked(n::G__RAISE_SMOKE, "_RAISE_SMOKE")?]));
    rt::gset(n::G__raise_example, rt::def(&SIG__raise_example, vec![V::Undef, V::None], self::_raise_example));
    rt::gset(n::G__HURT_PART, rt::k(K + 112).clone());
    rt::gset(n::G__SOMEONE_HURT_A_PART, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 113), &rt::g_checked(n::G__HURT_PART, "_HURT_PART")?)?, rt::k(K + 114 /* \\b|\\bhurt\\w*\\s+(?:my|his|her|their|your)\\s+ */))?, &rt::g_checked(n::G__HURT_PART, "_HURT_PART")?)?, rt::k(K + 115 /* \\b|\\bhurt\\w*\\s+(?:himself|herself|themselves|myself)\\b */))?, &V::Int(2))?);
    rt::gset(n::G__not_a_hurt_body, rt::def(&SIG__not_a_hurt_body, vec![], self::_not_a_hurt_body));
    rt::gset(n::G__raise_problem, rt::def(&SIG__raise_problem, vec![], self::_raise_problem));
    rt::gset(n::G__TALKS_OVER, rt::pattern(rt::k(K + 116), &V::Int(2))?);
    rt::gset(n::G__saying_it, rt::def(&SIG__saying_it, vec![], self::_saying_it));
    rt::gset(n::G__thanks_has, rt::def(&SIG__thanks_has, vec![], self::_thanks_has));
    rt::gset(n::G_thanks_note, rt::def(&SIG_thanks_note, vec![], self::thanks_note));
    rt::gset(n::G__inflections, rt::def(&SIG__inflections, vec![], self::_inflections));
    rt::gset(n::G__SPELLING_WORDS, rt::b(B::tuple, &[rt::b(B::sorted, &[V::set({ let mut t121 = rt::Set::default();
    for x122 in rt::iter(&rt::g_checked(n::G_SPELLINGS, "SPELLINGS")?)? {
    let u123 = rt::unpack(&x122, 3)?;
    let v_right = u123[0].clone();
    let v_slips = u123[1].clone();
    let v__tip = u123[2].clone();
    for x124 in rt::iter(&rt::add(&V::tuple(vec![v_right.clone()]), &v_slips)?)? {
    let v_word = x124;
    for x125 in rt::iter(&if rt::eq(&v_word, &v_right) { self::_inflections(&[v_word.clone()])? } else { V::tuple(vec![v_word.clone()]) })? {
    let v_form = x125;
    let y121 = v_form.clone();
    rt::set_put(&mut t121, y121)?;
    }
    }
    }
t121 })], &[])?], &[])?);
    rt::gset(n::G__SPELLING_SLIPS, V::tuple({ let mut l126: Vec<V> = Vec::new();
    for x127 in rt::iter(&rt::g_checked(n::G_SPELLINGS, "SPELLINGS")?)? {
    let u128 = rt::unpack(&x127, 3)?;
    let v__right = u128[0].clone();
    let v_slips = u128[1].clone();
    let v__tip = u128[2].clone();
    for x129 in rt::iter(&v_slips)? {
    let v_slip = x129;
    l126.push(v_slip.clone());
    }
    }
l126 }));
    rt::gset(n::G__SPELLING_ENTRY_IDS, rt::k(K + 117).clone());
    'l131: for x130 in rt::iter(&rt::g_checked(n::G__SPELLING_SLIPS, "_SPELLING_SLIPS")?)? {
        rt::gset(n::G__slip, x130);
        let _ = rt::method(&rt::method(&rt::g_checked(n::G_SLIPS, "SLIPS")?, "setdefault", &[rt::g_checked(n::G__slip, "_slip")?, rt::b(B::set, &[], &[])?], &[])?, "update", &[rt::g_checked(n::G__SPELLING_ENTRY_IDS, "_SPELLING_ENTRY_IDS")?], &[])?;
    }
    rt::gset(n::G__SPELLING_TIPS, { let mut d132 = rt::Dict::default();
    for x133 in rt::iter(&rt::g_checked(n::G_SPELLINGS, "SPELLINGS")?)? {
    let u134 = rt::unpack(&x133, 3)?;
    let v_right = u134[0].clone();
    let v_slips = u134[1].clone();
    let v_tip = u134[2].clone();
    for x135 in rt::iter(&rt::add(&V::tuple(vec![v_right.clone()]), &v_slips)?)? {
    let v_word = x135;
    for x136 in rt::iter(&self::_inflections(&[v_word.clone()])?)? {
    let v_form = x136;
    let (a132, b132) = (v_form.clone(), v_tip.clone());
    rt::dict_put(&mut d132, a132, b132)?;
    }
    }
    }
V::dict(d132) });
    rt::gset(n::G__spelling, rt::def(&SIG__spelling, vec![], self::_spelling));
    rt::gset(n::G_SAID, rt::k(K + 118).clone());
    rt::gset(n::G_SAY, rt::k(K + 119).clone());
    rt::gset(n::G_MOURNING, rt::k(K + 120).clone());
    rt::gset(n::G_ON_THE_PHONE, rt::k(K + 121).clone());
    rt::gset(n::G__EULOGY_LENGTH, rt::k(K + 122).clone());
    rt::gset(n::G__EULOGY_START, rt::k(K + 123).clone());
    rt::gset(n::G__eulogy, rt::def(&SIG__eulogy, vec![], self::_eulogy));
    rt::gset(n::G_FOLLOW_UP_THANKS, rt::k(K + 124).clone());
    rt::gset(n::G_FOLLOW_UP_CHASE, rt::k(K + 125).clone());
    rt::gset(n::G_INTERVIEW_WORDS, rt::k(K + 126).clone());
    rt::gset(n::G_CHASE_WORDS, rt::k(K + 127).clone());
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G_WHEN_WORDS, rt::k(K + 128).clone());
    rt::gset(n::G__TRADES, rt::k(K + 129).clone());
    rt::gset(n::G_FOLLOW_UP_ASK, rt::k(K + 130).clone());
    rt::gset(n::G_NOT_A_JOB, rt::add(&rt::g_checked(n::G__TRADES, "_TRADES")?, rt::k(K + 131))?);
    rt::gset(n::G_FOLLOW_UP_AFTER_INTERVIEW, rt::k(K + 132).clone());
    rt::gset(n::G_FOLLOW_UP_WHEN, rt::k(K + 133).clone());
    rt::gset(n::G__follow_up_general, rt::def(&SIG__follow_up_general, vec![], self::_follow_up_general));
    rt::gset(n::G_EARLY_WORDS, rt::k(K + 134).clone());
    rt::gset(n::G_TIME_OFF_SCRIPT, rt::k(K + 135).clone());
    rt::gset(n::G_EARLY_SCRIPT, rt::k(K + 136).clone());
    rt::gset(n::G_TIME_OFF_SCRIPT_YES, rt::k(K + 137).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_EARLY_SCRIPT_YES, rt::k(K + 138).clone());
    rt::gset(n::G_YES_WORDS, rt::k(K + 139).clone());
    rt::gset(n::G__ALREADY_HAD, rt::k(K + 140).clone());
    rt::gset(n::G__HAS_THE_TIME, rt::k(K + 141).clone());
    rt::gset(n::G__AWAY_OR_HOME, rt::k(K + 142).clone());
    rt::gset(n::G__USE_THE_WEEK, rt::k(K + 143).clone());
    rt::gset(n::G__ASKING_FRAME, rt::k(K + 144).clone());
    rt::gset(n::G__MONTHS_NAMED, rt::k(K + 145).clone());
    rt::gset(n::G__HOW_LONG, rt::k(K + 146).clone());
    rt::gset(n::G__ASKS_TO_HAVE, rt::k(K + 147).clone());
    rt::gset(n::G__ASK_VERBS, rt::k(K + 148).clone());
    rt::gset(n::G__asks_for_the_time, rt::def(&SIG__asks_for_the_time, vec![], self::_asks_for_the_time));
    rt::gset(n::G__time_off, rt::def(&SIG__time_off, vec![], self::_time_off));
    rt::gset(n::G__follow_up, rt::def(&SIG__follow_up, vec![], self::_follow_up));
    rt::gset(n::G_MY_DOG_NOISE, V::tuple({ let mut l137: Vec<V> = Vec::new();
    for x138 in rt::iter(rt::k(K + 149))? {
    let v_owner = x138;
    for x139 in rt::iter(rt::k(K + 150))? {
    let v_verb = x139;
    l137.push(rt::rem(rt::k(K + 151 /* %s %s */), &V::tuple(vec![v_owner.clone(), v_verb.clone()]))?);
    }
    }
l137 }));
    rt::gset(n::G_COMFORT_SAY, rt::k(K + 152).clone());
    rt::gset(n::G_COMFORT, rt::k(K + 153).clone());
    rt::gset(n::G_NERVES_BODY, rt::k(K + 154).clone());
    rt::gset(n::G_SIGNS, rt::k(K + 155).clone());
    rt::gset(n::G_sign_said, rt::def(&SIG_sign_said, vec![], self::sign_said));
    rt::gset(n::G__SIGN_PLURAL, rt::b(B::frozenset, &[rt::k(K + 156).clone()], &[])?);
    rt::gset(n::G_nerves_opening, rt::def(&SIG_nerves_opening, vec![], self::nerves_opening));
    rt::gset(n::G_TOLD_OFF, rt::k(K + 157).clone());
    rt::gset(n::G_COMFORT_SITUATIONS, V::tuple({ let mut l140: Vec<V> = Vec::new();
    for x141 in rt::iter(&rt::g_checked(n::G_COMFORT, "COMFORT")?)? {
    let u142 = rt::unpack(&x141, 2)?;
    let v_words = u142[0].clone();
    let v__reply = u142[1].clone();
    for x143 in rt::iter(&v_words)? {
    let v_word = x143;
    l140.push(v_word.clone());
    }
    }
l140 }));
    rt::gset(n::G_COMFORT_UNNAMED, rt::k(K + 158).clone());
    rt::gset(n::G_COMFORT_LAST, rt::k(K + 159).clone());
    rt::gset(n::G_A_BEHAVIOUR_TOWARD_THE_ASKER, rt::k(K + 160).clone());
    rt::gset(n::G_COMFORT_PLAIN, rt::k(K + 161).clone());
    rt::gset(n::G__comfort, rt::def(&SIG__comfort, vec![], self::_comfort));
    rt::gset(n::G__BEING_WRITTEN, rt::pattern(rt::k(K + 162), &V::Int(2))?);
    rt::gset(n::G__the_notice_is_being_written, rt::def(&SIG__the_notice_is_being_written, vec![], self::_the_notice_is_being_written));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i144: Vec<V> = Vec::new();
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 163 /* card-writing */).clone(), V::tuple(vec![rt::add(rt::k(K + 164), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 165).clone()]), rt::k(K + 166).clone(), rt::add(&rt::add(&rt::g_checked(n::G_SAID, "SAID")?, &rt::g_checked(n::G_ON_THE_PHONE, "ON_THE_PHONE")?)?, rt::k(K + 167))?, V::Int(1), rt::add(rt::k(K + 168), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 169 /* card-birthday */).clone(), V::tuple(vec![rt::add(rt::k(K + 170), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 171).clone()]), rt::g(n::G__card_birthday), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 172))?, V::Int(1), rt::add(rt::k(K + 173), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, V::tuple(vec![rt::g(n::G__names_an_age)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 174 /* card-congrats */).clone(), V::tuple(vec![rt::add(rt::k(K + 175), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 176).clone()]), rt::k(K + 177).clone(), rt::add(&rt::add(&rt::g_checked(n::G_SAID, "SAID")?, &rt::g_checked(n::G_MOURNING, "MOURNING")?)?, rt::k(K + 178))?, V::Int(1), rt::add(rt::k(K + 179), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 180 /* card-new-home */).clone(), V::tuple(vec![rt::add(rt::k(K + 175), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 181).clone()]), rt::k(K + 182).clone(), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 183))?, V::Int(1), rt::add(rt::k(K + 179), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 184 /* card-something */).clone(), V::tuple(vec![rt::add(rt::k(K + 185), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 186).clone()]), rt::g(n::G__card_plain), rt::add(&rt::g_checked(n::G_MOURNING, "MOURNING")?, rt::k(K + 187))?, V::Int(-1), rt::k(K + 188).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_names_an_age(&[{ let o147 = rt::get(&{ let o149 = v_reading.clone(); if rt::truthy(&o149) { o149 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o147) { o147 } else { rt::get(&{ let o146 = v_reading.clone(); if rt::truthy(&o146) { o146 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))? } }])?)))
}) }, V::tuple(vec![rt::g(n::G__asks_for_the_words)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 189 /* card-anniversary */).clone(), V::tuple(vec![rt::add(rt::k(K + 190), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 191).clone()]), rt::k(K + 192).clone(), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 193))?, V::Int(1), rt::add(rt::k(K + 194), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 195 /* card-valentines */).clone(), V::tuple(vec![rt::add(rt::k(K + 196), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 197).clone()]), rt::k(K + 198).clone(), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 199))?, V::Int(1), rt::add(rt::k(K + 200), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 201 /* card-parents-day */).clone(), V::tuple(vec![rt::add(rt::k(K + 190), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 202).clone()]), rt::k(K + 203).clone(), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 204))?, V::Int(1), rt::add(rt::k(K + 194), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 205 /* card-new-baby */).clone(), V::tuple(vec![rt::add(rt::k(K + 206), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 207).clone()]), rt::k(K + 208).clone(), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 209))?, V::Int(1), rt::add(rt::k(K + 210), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 211 /* card-get-well */).clone(), V::tuple(vec![rt::add(rt::k(K + 212), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 213).clone(), rt::k(K + 214).clone()]), rt::k(K + 215).clone(), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 216))?, V::Int(1), rt::add(rt::k(K + 217), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 218 /* card-wedding */).clone(), V::tuple(vec![rt::add(rt::k(K + 212), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 219).clone()]), rt::k(K + 220).clone(), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 221))?, V::Int(1), rt::add(rt::k(K + 217), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 222 /* card-christening */).clone(), V::tuple(vec![rt::add(rt::k(K + 212), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 223).clone()]), rt::k(K + 224).clone(), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 225))?, V::Int(1), rt::add(rt::k(K + 217), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 226 /* card-christmas */).clone(), V::tuple(vec![rt::add(rt::k(K + 227), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 228).clone()]), rt::k(K + 229).clone(), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 230))?, V::Int(1), rt::add(rt::k(K + 231), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 232 /* landlord-broken-boiler */).clone(), rt::k(K + 233).clone(), crate::knowledge::lookup::the_fault(&[rt::k(K + 234).clone(), rt::k(K + 235).clone(), rt::default(crate::knowledge::lookup::n::G_the_fault, 2)])?, rt::k(K + 236).clone(), V::Int(0), rt::k(K + 237).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 238 /* neighbour-dangerous-dog */).clone(), rt::k(K + 239).clone(), rt::k(K + 240).clone(), rt::k(K + 241).clone(), V::Int(2), rt::k(K + 242).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 243 /* neighbour-noise */).clone(), V::tuple(vec![rt::k(K + 244).clone(), rt::add(&rt::add(rt::k(K + 245), &rt::g_checked(n::G_NOISE_WORDS, "NOISE_WORDS")?)?, rt::k(K + 246))?]), rt::k(K + 247).clone(), rt::add(rt::k(K + 248), &rt::g_checked(n::G_MY_DOG_NOISE, "MY_DOG_NOISE")?)?, V::Int(1), rt::add(rt::k(K + 249), &rt::g_checked(n::G_NOISE_WORDS, "NOISE_WORDS")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 250 /* ask-for-refund */).clone(), rt::k(K + 251).clone(), rt::k(K + 252).clone(), rt::k(K + 253).clone(), V::Int(0), rt::k(K + 254).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 255 /* decline-a-meeting */).clone(), rt::k(K + 256).clone(), rt::k(K + 257).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 258 /* apology-message */).clone(), rt::k(K + 259).clone(), rt::k(K + 260).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 261).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 262 /* accept-an-apology */).clone(), rt::k(K + 263).clone(), rt::k(K + 264).clone(), rt::k(K + 265).clone(), V::Int(2), rt::k(K + 266).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 267 /* apology-somebody-owes */).clone(), rt::k(K + 268).clone(), rt::k(K + 269).clone(), rt::k(K + 270).clone(), V::Int(3), rt::k(K + 271).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 272 /* email-to-teacher */).clone(), rt::k(K + 273).clone(), rt::k(K + 274).clone(), rt::k(K + 275).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 276 /* note-to-school-absence */).clone(), rt::k(K + 277).clone(), rt::k(K + 278).clone(), rt::k(K + 279).clone(), V::Int(2), rt::k(K + 280).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 281 /* asking-for-time-off */).clone(), rt::k(K + 282).clone(), rt::g(n::G__time_off), rt::k(K + 283).clone(), V::Int(2), rt::k(K + 284).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_the_time), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 285 /* follow-up-email */).clone(), rt::k(K + 286).clone(), rt::g(n::G__follow_up), rt::add(rt::k(K + 287), &rt::g_checked(n::G_NOT_A_JOB, "NOT_A_JOB")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 288 /* raise-a-problem-with-friend */).clone(), rt::k(K + 289).clone(), rt::g(n::G__raise_problem), rt::k(K + 290).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_hurt_body), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 291 /* tell-someone-you-cant-come */).clone(), rt::k(K + 292).clone(), rt::k(K + 293).clone(), rt::k(K + 294).clone(), V::Int(0), rt::k(K + 295).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 296 /* how-to-tell-them */).clone(), rt::k(K + 297).clone(), rt::g(n::G__saying_it), rt::k(K + 298).clone(), V::Int(0), rt::k(K + 299).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 300 /* tell-kids-santa */).clone(), rt::k(K + 301).clone(), rt::k(K + 302).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 303).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 304 /* break-hard-news-to-children */).clone(), rt::k(K + 305).clone(), rt::k(K + 306).clone(), rt::k(K + 307).clone(), V::Int(1), rt::k(K + 308).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 309 /* news-pregnancy */).clone(), V::tuple(vec![rt::add(rt::k(K + 310), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 311).clone()]), rt::k(K + 312).clone(), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 313))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 314 /* news-splitting-up */).clone(), V::tuple(vec![rt::add(rt::k(K + 315), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 316).clone()]), rt::k(K + 317).clone(), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 318))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 319 /* news-diagnosis */).clone(), V::tuple(vec![rt::add(rt::k(K + 320), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 321).clone()]), rt::k(K + 322).clone(), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 323))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 324 /* news-lost-job */).clone(), V::tuple(vec![rt::add(rt::k(K + 320), &rt::g_checked(n::G_SAY, "SAY")?)?, rt::k(K + 325).clone()]), rt::k(K + 326).clone(), rt::add(&rt::g_checked(n::G_SAID, "SAID")?, rt::k(K + 327))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 328 /* quit-a-job-message */).clone(), rt::k(K + 329).clone(), rt::k(K + 330).clone(), rt::add(rt::k(K + 331), &rt::g_checked(n::G_ON_THE_PHONE, "ON_THE_PHONE")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_notice_is_being_written), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 332 /* voicemail */).clone(), rt::k(K + 333).clone(), rt::k(K + 334).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 335 /* asking-for-a-favour */).clone(), rt::k(K + 336).clone(), rt::k(K + 337).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 338).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 339 /* message-cancelling-dinner */).clone(), rt::k(K + 340).clone(), rt::k(K + 341).clone(), rt::k(K + 342).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 343 /* friend-keeps-cancelling */).clone(), rt::k(K + 344).clone(), rt::k(K + 345).clone(), rt::k(K + 346).clone(), V::Int(0), rt::k(K + 347).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 348 /* comfort-someone */).clone(), V::tuple(vec![rt::g_checked(n::G_COMFORT_SAY, "COMFORT_SAY")?, rt::add(&rt::g_checked(n::G_COMFORT_SITUATIONS, "COMFORT_SITUATIONS")?, rt::k(K + 349))?, rt::k(K + 350).clone()]), rt::g(n::G__comfort), rt::k(K + 351).clone(), V::Int(1), rt::g_checked(n::G_COMFORT_SAY, "COMFORT_SAY")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 352 /* comfort-plainly */).clone(), rt::k(K + 353).clone(), rt::g_checked(n::G_COMFORT_PLAIN, "COMFORT_PLAIN")?, rt::add(&rt::add(&rt::g_checked(n::G_COMFORT_SITUATIONS, "COMFORT_SITUATIONS")?, rt::k(K + 354))?, &rt::g_checked(n::G_A_BEHAVIOUR_TOWARD_THE_ASKER, "A_BEHAVIOUR_TOWARD_THE_ASKER")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 355 /* affect-vs-effect */).clone(), rt::k(K + 356).clone(), rt::k(K + 357).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 358 /* fewer-vs-less */).clone(), rt::k(K + 359).clone(), rt::k(K + 360).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 361 /* how-to-pronounce */).clone(), rt::k(K + 362).clone(), rt::k(K + 363).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 364 /* word-count-essay */).clone(), rt::k(K + 365).clone(), rt::k(K + 366).clone(), rt::k(K + 367).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 368 /* write-a-eulogy */).clone(), rt::k(K + 369).clone(), rt::g(n::G__eulogy), rt::k(K + 370).clone(), V::Int(1), rt::k(K + 371).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 372 /* write-a-toast */).clone(), rt::k(K + 373).clone(), rt::k(K + 374).clone(), rt::k(K + 375).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 376 /* thank-you-card-note */).clone(), rt::k(K + 377).clone(), rt::g_checked(n::G_THANKS_ANY, "THANKS_ANY")?, rt::k(K + 378).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 379 /* thanks-for-hospitality */).clone(), rt::k(K + 380).clone(), rt::g(n::G_thanks_note), rt::k(K + 381).clone(), V::Int(1), rt::k(K + 382).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 383 /* learn-spanish-20-minutes */).clone(), rt::k(K + 384).clone(), rt::k(K + 385).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 386 /* spanish-train-station */).clone(), rt::k(K + 387).clone(), rt::k(K + 388).clone(), rt::k(K + 389).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 390 /* trains-in-italy */).clone(), rt::k(K + 391).clone(), rt::k(K + 392).clone(), rt::k(K + 393).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 394 /* spelling-tricky-word */).clone(), V::tuple(vec![rt::k(K + 395).clone(), rt::g_checked(n::G__SPELLING_WORDS, "_SPELLING_WORDS")?]), rt::g(n::G__spelling), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 396).clone(), rt::g_checked(n::G__SPELLING_SLIPS, "_SPELLING_SLIPS")?, V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 397 /* improve-spelling */).clone(), rt::k(K + 398).clone(), rt::k(K + 399).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 400).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 401 /* spelling-pick-one */).clone(), V::tuple(vec![rt::k(K + 402).clone(), rt::g_checked(n::G__SPELLING_SLIPS, "_SPELLING_SLIPS")?]), rt::g(n::G__spelling), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 403).clone(), rt::g_checked(n::G__SPELLING_SLIPS, "_SPELLING_SLIPS")?, V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i144.push(crate::knowledge::lookup::entry(&[rt::k(K + 404 /* letter-to-mp */).clone(), rt::k(K + 405).clone(), rt::k(K + 406).clone(), rt::k(K + 407).clone(), V::Int(0), rt::k(K + 408).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i144 }));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_TALKING_IS_NOT_A_CHAT, rt::k(K + 409).clone());
    rt::gset(n::G_ASKING, rt::k(K + 410).clone());
    rt::gset(n::G__NOT_A_SIMPLE_NO, rt::k(K + 411).clone());
    let mut y150 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z150 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 412 /* ask-for-help */).clone(), rt::k(K + 413).clone(), rt::k(K + 414).clone(), rt::k(K + 415).clone(), V::Int(0), rt::add(&rt::g_checked(n::G_ASKING, "ASKING")?, rt::k(K + 416))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 417 /* ask-for-space */).clone(), rt::k(K + 418).clone(), rt::k(K + 419).clone(), rt::k(K + 420).clone(), V::Int(0), rt::add(&rt::g_checked(n::G_ASKING, "ASKING")?, rt::k(K + 421))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 422 /* ask-for-quiet */).clone(), rt::k(K + 423).clone(), rt::k(K + 424).clone(), rt::k(K + 425).clone(), V::Int(0), rt::add(&rt::g_checked(n::G_ASKING, "ASKING")?, rt::k(K + 426))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 427 /* leave-a-party */).clone(), rt::k(K + 428).clone(), rt::k(K + 429).clone(), rt::k(K + 430).clone(), V::Int(0), rt::add(&rt::g_checked(n::G_ASKING, "ASKING")?, rt::k(K + 431))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 432 /* end-a-conversation */).clone(), rt::k(K + 433).clone(), rt::k(K + 434).clone(), rt::add(rt::k(K + 435), &rt::g_checked(n::G_TALKING_IS_NOT_A_CHAT, "TALKING_IS_NOT_A_CHAT")?)?, V::Int(1), rt::add(&rt::g_checked(n::G_ASKING, "ASKING")?, rt::k(K + 436))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 437 /* console-someone */).clone(), rt::k(K + 438).clone(), rt::k(K + 439).clone(), rt::k(K + 440).clone(), V::Int(0), rt::add(&rt::g_checked(n::G_ASKING, "ASKING")?, rt::k(K + 441))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 442 /* apologise-to-a-customer */).clone(), rt::k(K + 443).clone(), rt::k(K + 444).clone(), rt::k(K + 445).clone(), V::Int(0), rt::add(&rt::g_checked(n::G_ASKING, "ASKING")?, rt::k(K + 446))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y150, &z150)?;
    rt::gset(n::G_ENTRIES, y150);
    let mut y151 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z151 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 447 /* thanks-for-a-gift */).clone(), rt::k(K + 448).clone(), rt::k(K + 449).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 450).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 451 /* asked-if-pregnant */).clone(), rt::k(K + 452).clone(), rt::k(K + 453).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 454).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y151, &z151)?;
    rt::gset(n::G_ENTRIES, y151);
    rt::gset(n::G_LEAVING_SPEECH, rt::k(K + 455).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 456 /* leaving-speech */).clone(), rt::k(K + 457).clone(), rt::g_checked(n::G_LEAVING_SPEECH, "LEAVING_SPEECH")?, rt::k(K + 458).clone(), V::Int(2), rt::k(K + 459).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_A_JOB_LEFT_UNDONE, rt::k(K + 460).clone());
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    Ok(())
}
