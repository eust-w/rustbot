//! Generated from `bot/knowledge/language.py` by tools/py2rs.py.
//!
//! Language and writing: spelling, the words people mix up, punctuation, and how to word a
//! message that is hard to send.
//!
//! The answers lane owns this domain. English has a small number of traps that ordinary people
//! hit over and over — its and it's, affect and effect, fewer and less, the doubles in
//! "necessary" — and a rule answers all of them without any guessing, which is exactly the kind
//! of knowledge a knowledge base should hold. The second half is the writing people ask for
//! help with: saying no to an invitation, asking for more time, a condolence card, a complaint
//! letter, an apology. Each entry gives the words to use, not just advice about them.
//!
//! Keys are the words being compared (both of them, so a passing mention is not enough), or the
//! thing being written plus what the line wants to do with it ("condolence" and "card").

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 212;
const K: u32 = 33962;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 17537;
    pub const G_string: u32 = 17538;
    pub const G_entry: u32 = 17539;
    pub const G_ANIMAL_NOUNS: u32 = 17540;
    pub const G_thanks_note: u32 = 17541;
    pub const G_ANSWERS: u32 = 17542;
    pub const G__apology: u32 = 17543;
    pub const G__fewer: u32 = 17544;
    pub const G__FIGURES: u32 = 17545;
    pub const G__figure_of_speech: u32 = 17546;
    pub const G__RING_OR_WRITE: u32 = 17547;
    pub const G_DASH_LOOKS: u32 = 17548;
    pub const G_A_DASH_OF_SOMETHING: u32 = 17549;
    pub const G__dash_is_the_mark: u32 = 17550;
    pub const G__dash_or_hyphen: u32 = 17551;
    pub const G__comma_rules: u32 = 17552;
    pub const G__end_mark: u32 = 17553;
    pub const G__speak_clearly: u32 = 17554;
    pub const G__mentions: u32 = 17555;
    pub const G_WORD_GLOSSES: u32 = 17556;
    pub const G_EVERYDAY_WORDS: u32 = 17557;
    pub const G__A_MEANING_IS_ASKED: u32 = 17558;
    pub const G__WHAT_IS: u32 = 17559;
    pub const G__FILLER: u32 = 17560;
    pub const G__asks_what_a_word_means: u32 = 17561;
    pub const G__same_word: u32 = 17562;
    pub const G__word_meaning: u32 = 17563;
    pub const G_ASK_FOR_THE_WORD: u32 = 17564;
    pub const G__an_everyday_word: u32 = 17565;
    pub const G__paragraph: u32 = 17566;
    pub const G__EXT_WORDS: u32 = 17567;
    pub const G__EXT_SUBJECTS: u32 = 17568;
    pub const G__EXT_ILL: u32 = 17569;
    pub const G__EXT_LATE: u32 = 17570;
    pub const G__EXT_LATE_WORK: u32 = 17571;
    pub const G__late_names_the_work: u32 = 17572;
    pub const G__a_deadline_extension: u32 = 17573;
    pub const G__NOT_MATHS_BRACKETS: u32 = 17574;
    pub const G__NOT_A_PUNCTUATION_BRACKET: u32 = 17575;
    pub const G__BUYING_BRACKETS: u32 = 17576;
    pub const G__WRITING_BRACKETS: u32 = 17577;
    pub const G__brackets_are_punctuation: u32 = 17578;
    pub const G__ellipsis_reply: u32 = 17579;
    pub const G__speech_marks_reply: u32 = 17580;
    pub const G__list_reply: u32 = 17581;
    pub const G__PLUSES_REPLY: u32 = 17582;
    pub const G__PLUS_FORMS: u32 = 17583;
    pub const G__offers_two_of_the_family: u32 = 17584;
    pub const G__asks_which_of_the_two: u32 = 17585;
    pub const G__THE_TWO_FIGURES: u32 = 17586;
    pub const G__the_figure_that_was_named: u32 = 17587;
    pub const G_ENTRIES: u32 = 17588;
    pub const G_WORD_SETS: u32 = 17589;
    pub const G__SYNONYM_ASK: u32 = 17590;
    pub const G__ASK_SPANS: u32 = 17591;
    pub const G__CONNECTORS: u32 = 17592;
    pub const G__PADDING: u32 = 17593;
    pub const G__PHRASE_KEYS: u32 = 17594;
    pub const G__span_after_ask: u32 = 17595;
    pub const G__synonyms: u32 = 17596;
    pub const G__PLURAL_GROUPS: u32 = 17597;
    pub const G__UNCOUNTABLE: u32 = 17598;
    pub const G__PLAIN_NOUNS: u32 = 17599;
    pub const G__plain_plurals: u32 = 17600;
    pub const G__plurals_by_word: u32 = 17601;
    pub const G_PLURALS: u32 = 17602;
    pub const G_PLURAL_SINGULARS: u32 = 17603;
    pub const G__PLURAL_ASK: u32 = 17604;
    pub const G__PLURAL_ASK_FRAME: u32 = 17605;
    pub const G__PLURAL_GENERAL: u32 = 17606;
    pub const G__PLURAL_RULE: u32 = 17607;
    pub const G__the_words_of: u32 = 17608;
    pub const G__names_a_word_to_change: u32 = 17609;
    pub const G__PLURAL_RULE_SENTENCE: u32 = 17610;
    pub const G__PLURAL_LATIN_TWIN: u32 = 17611;
    pub const G__PLURAL_OES: u32 = 17612;
    pub const G__PLURAL_SAME_WORD: u32 = 17613;
    pub const G__PLURAL_NO_COUNT: u32 = 17614;
    pub const G__PLURAL_NONE_SENTENCE: u32 = 17615;
    pub const G__PLURAL_NOT_A_NOUN_AT_ALL: u32 = 17616;
    pub const G__PLURAL_US_SENTENCE: u32 = 17617;
    pub const G__PLURAL_NOT_THE_NOUN: u32 = 17618;
    pub const G__the_words_the_ask_names: u32 = 17619;
    pub const G__the_plural_by_its_ending: u32 = 17620;
    pub const G__plural_of: u32 = 17621;
    pub const G_IRREGULAR_VERBS: u32 = 17622;
    pub const G__PAST_ASK: u32 = 17623;
    pub const G__VOWELS: u32 = 17624;
    pub const G__DOUBLED_L: u32 = 17625;
    pub const G__line_text: u32 = 17626;
    pub const G__regular_form: u32 = 17627;
    pub const G__irregular_past: u32 = 17628;
    pub const G__PAST_OF: u32 = 17629;
    pub const G__names_a_past_table_verb: u32 = 17630;
    pub const G__names_a_past_verb: u32 = 17631;
    pub const G__TWO_VERBS: u32 = 17632;
    pub const G__regular_past: u32 = 17633;
    pub const G_GRAMMAR_TERMS: u32 = 17634;
    pub const G__GRAMMAR_WORDS: u32 = 17635;
    pub const G__GRAMMAR_ASK: u32 = 17636;
    pub const G__grammar_term: u32 = 17637;
    pub const G__SOMEBODY_FORGETTING: u32 = 17638;
    pub const G__nobody_in_the_line_is_forgetting: u32 = 17639;
    pub const G__POEM_FORMS: u32 = 17640;
    pub const G__POEM_ASK: u32 = 17641;
    pub const G__poem_form: u32 = 17642;
    pub const G__write_an_email: u32 = 17643;
    pub const G_PERSONAL_NEWS: u32 = 17644;
    pub const G__VERSE_INSTANCE_LEAD: u32 = 17645;
    pub const G__VERSE_METHOD_WORDS: u32 = 17646;
    pub const G__asks_for_the_verse: u32 = 17647;
    pub const G__AN_OPENING_QUESTION: u32 = 17648;
    pub const G__AN_OPENING_IS_WRITTEN: u32 = 17649;
    pub const G__an_opening_is_written_not_asked: u32 = 17650;
    pub const G_A_COUNTED_MINUTE: u32 = 17651;
    pub const G_EVERY_MINUTE: u32 = 17652;
    pub const G__minutes_are_a_length_of_time: u32 = 17653;
    pub const G__PET_PHOTO: u32 = 17654;
    pub const G__FOOD_PHOTO: u32 = 17655;
    pub const G__PLACE_PHOTO: u32 = 17656;
    pub const G__PHOTO_DETAIL: u32 = 17657;
    pub const G__PHOTO_DETAIL_PEOPLE: u32 = 17658;
    pub const G__PHOTO_DETAIL_ANY: u32 = 17659;
    pub const G__PEOPLE_PHOTO: u32 = 17660;
    pub const G__the_photo_of: u32 = 17661;
    pub const G__the_caption_detail: u32 = 17662;
    pub const G__a_caption: u32 = 17663;
    pub const G__KIND_ASKS: u32 = 17664;
    pub const G__KIND_SUBJECTS: u32 = 17665;
    pub const G__ANIMAL_KIND: u32 = 17666;
    pub const G__STRANGER_KIND: u32 = 17667;
    pub const G__BAKE_KIND: u32 = 17668;
    pub const G__LOOKS_KIND: u32 = 17669;
    pub const G__PLACE_KIND: u32 = 17670;
    pub const G__PEOPLE_KIND: u32 = 17671;
    pub const G__A_KIND_WORD: u32 = 17672;
    pub const G__who_the_kind_word_is_for: u32 = 17673;
    pub const G__a_kind_word: u32 = 17674;
    pub const G__A_MATTER_TO_RAISE: u32 = 17675;
    pub const G__the_matter_is_worth_praise: u32 = 17676;
    pub const G__MARK_WORDS: u32 = 17677;
    pub const G__MARK_ASK: u32 = 17678;
    pub const G__MARK_BY_LOOK: u32 = 17679;
    pub const G__mark_unnamed: u32 = 17680;
}


pub fn _apology(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::method(rt::k(K + 0 /*   */), "join", &[{ let o1 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o1) { o1 } else { V::list(vec![]) } }], &[])?;
    if { let mut r2 = false;
    'g2: for x3 in rt::iter(rt::k(K + 2))? {
    let v_word = x3;
    if rt::contains(&v_words, &v_word)? { r2 = true; break 'g2; }
    }
r2 } {
        return Ok(rt::k(K + 3).clone());
    }
    return Ok(rt::k(K + 4).clone());
}
static SIG__apology: rt::Sig = rt::Sig { name: "_apology", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _fewer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::method(rt::k(K + 0 /*   */), "join", &[{ let o4 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o4) { o4 } else { V::list(vec![]) } }], &[])?;
    if (rt::contains(&v_words, rt::k(K + 5 /* money */))? || rt::contains(&v_words, rt::k(K + 6 /* time */))? || rt::contains(&v_words, rt::k(K + 7 /* water */))?) {
        return Ok(rt::k(K + 8).clone());
    }
    return Ok(rt::k(K + 9).clone());
}
static SIG__fewer: rt::Sig = rt::Sig { name: "_fewer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _figure_of_speech(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_reply = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(rt::k(K + 10))? {
    let v_k = x6;
    l5.push(rt::str(&{ let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, &v_k)?; if rt::truthy(&o7) { o7 } else { rt::k(K + 11 /*  */).clone() } }));
    }
l5 })?)?;
    'l11: for x10 in rt::iter(&rt::g(n::G__FIGURES))? {
        let w12 = x10;
        let u12 = rt::unpack(&w12, 2)?;
        v_words = u12[0].clone();
        v_reply = u12[1].clone();
        if { let mut r13 = false;
        'g13: for x14 in rt::iter(&v_words)? {
        let v_word = x14;
        if rt::contains(&v_said, &v_word)? { r13 = true; break 'g13; }
        }
r13 } {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::k(K + 12).clone());
}
static SIG__figure_of_speech: rt::Sig = rt::Sig { name: "_figure_of_speech", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line means the punctuation mark, not a dash of a liquid.
pub fn _dash_is_the_mark(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    v_said = rt::k(K + 11 /*  */).clone();
    'l16: for x15 in rt::iter(rt::k(K + 13))? {
        v_name = x15;
        v_said = rt::str(&{ let o17 = rt::get(&{ let o19 = v_reading.clone(); if rt::truthy(&o19) { o19 } else { V::dict(rt::Dict::default()) } }, &v_name)?; if rt::truthy(&o17) { o17 } else { rt::k(K + 11 /*  */).clone() } });
        if rt::truthy(&v_said) {
            break 'l16;
        }
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_DASH_OF_SOMETHING), "search", &[rt::lower(&v_said)?], &[])?)));
}
static SIG__dash_is_the_mark: rt::Sig = rt::Sig { name: "_dash_is_the_mark", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The dash the line names, or the rule that tells the two apart.
pub fn _dash_or_hyphen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_looks = V::Undef;
    let mut v_reply = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o20 = rt::get(&{ let o22 = v_understood.clone(); if rt::truthy(&o22) { o22 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 11 /*  */).clone() } }))?;
    'l24: for x23 in rt::iter(&rt::g(n::G_DASH_LOOKS))? {
        let w25 = x23;
        let u25 = rt::unpack(&w25, 2)?;
        v_looks = u25[0].clone();
        v_reply = u25[1].clone();
        if (rt::truthy(&self::_mentions(&[v_text.clone(), v_looks.clone()])?) || { let mut r26 = false;
        'g26: for x27 in rt::iter(&v_looks)? {
        let v_look = x27;
        if (rt::contains(&v_look, rt::k(K + 0 /*   */))? && rt::contains(&v_text, &v_look)?) { r26 = true; break 'g26; }
        }
r26 }) {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::k(K + 15).clone());
}
static SIG__dash_or_hyphen: rt::Sig = rt::Sig { name: "_dash_or_hyphen", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The general rule, or the however one when that is the word the line names.
pub fn _comma_rules(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o28 = rt::get(&{ let o30 = v_understood.clone(); if rt::truthy(&o30) { o30 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 11 /*  */).clone() } }))?;
    if rt::contains(&v_text, rt::k(K + 16 /* however */))? {
        return Ok(rt::k(K + 17).clone());
    }
    return Ok(rt::k(K + 18).clone());
}
static SIG__comma_rules: rt::Sig = rt::Sig { name: "_comma_rules", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Which mark ends the sentence the line asks about.
pub fn _end_mark(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o31 = rt::get(&{ let o33 = v_understood.clone(); if rt::truthy(&o33) { o33 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 11 /*  */).clone() } }))?;
    if (rt::contains(&v_text, rt::k(K + 19 /* question mark */))? || rt::contains(&v_text, rt::k(K + 20 /* questions mark */))?) {
        return Ok(rt::k(K + 21).clone());
    }
    if rt::contains(&v_text, rt::k(K + 22 /* exclamation */))? {
        return Ok(rt::k(K + 23).clone());
    }
    return Ok(rt::k(K + 24).clone());
}
static SIG__end_mark: rt::Sig = rt::Sig { name: "_end_mark", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The filler, the mumble or the nerves: the one that is in the line.
pub fn _speak_clearly(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o34 = rt::get(&{ let o36 = v_understood.clone(); if rt::truthy(&o36) { o36 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o34) { o34 } else { rt::k(K + 11 /*  */).clone() } }))?;
    if rt::truthy(&self::_mentions(&[v_text.clone(), rt::k(K + 25).clone()])?) {
        return Ok(rt::k(K + 26).clone());
    }
    if rt::truthy(&self::_mentions(&[v_text.clone(), rt::k(K + 27).clone()])?) {
        return Ok(rt::k(K + 28).clone());
    }
    return Ok(rt::k(K + 29).clone());
}
static SIG__speak_clearly: rt::Sig = rt::Sig { name: "_speak_clearly", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A word, with its plural and its -ing allowed: the line says the thing, not the spelling.
pub fn _mentions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_form = V::Undef;
    v_said = rt::b(B::re_findall, &[rt::k(K + 30 /* [a-z']+ */).clone(), v_text.clone()], &[])?;
    'l38: for x37 in rt::iter(&v_words)? {
        v_word = x37;
        'l40: for x39 in rt::iter(&V::tuple(vec![v_word.clone(), rt::add(&v_word, rt::k(K + 31 /* s */))?, rt::add(&v_word, rt::k(K + 32 /* es */))?, rt::add(&v_word, rt::k(K + 33 /* ing */))?, rt::add(&v_word, rt::k(K + 34 /* ed */))?]))? {
            v_form = x39;
            if rt::contains(&v_said, &v_form)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__mentions: rt::Sig = rt::Sig { name: "_mentions", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the line is asking what a word or saying means, not using it.
pub fn _asks_what_a_word_means(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_clean = rt::str(&{ let o41 = rt::get(&v_understood, rt::k(K + 14 /* clean */))?; if rt::truthy(&o41) { o41 } else { rt::k(K + 11 /*  */).clone() } });
    if (rt::truthy(&v_clean) && rt::truthy(&rt::method(&rt::g(n::G__A_MEANING_IS_ASKED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l42: Vec<V> = Vec::new();
    for x43 in rt::iter(&{ let o44 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o44) { o44 } else { rt::k(K + 35).clone() } })? {
    let v_word = x43;
    l42.push(rt::lower(&rt::str(&v_word))?);
    }
l42 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(6))?) {
        return Ok(V::Bool(false));
    }
    'l45: loop {
        if !(rt::truthy(&v_words) && (rt::contains(&rt::g(n::G__WHAT_IS), &rt::index(&v_words, &V::Int(0))?)? || rt::contains(&rt::g(n::G__FILLER), &rt::index(&v_words, &V::Int(0))?)?)) { break 'l45; }
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    return Ok(V::Bool((rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) || rt::contains(&rt::g(n::G_EVERYDAY_WORDS), &rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?)?)));
}
static SIG__asks_what_a_word_means: rt::Sig = rt::Sig { name: "_asks_what_a_word_means", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The table's word and the word the line said, allowing a regular ending.
///
/// The key is written once and people say it in any form: the row is keyed on "boundaries" and
/// the line says "boundary", which the scoring already reads as the same word, so the reply has
/// to as well - otherwise the row is chosen and then has nothing to say, and the person got the
/// fallback ("I can take a single word apart...") about a word the table holds. Only a regular
/// ending counts, and only where no key is the word itself: an exact key always wins, so the
/// table's own "gaslighting" is not read as "gaslight".
pub fn _same_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_ending = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_phrase)?), &V::Int(4))? || rt::lt(&V::int(rt::len(&v_said)?), &V::Int(4))?) {
        return Ok(V::Bool(false));
    }
    'l47: for x46 in rt::iter(rt::k(K + 36))? {
        v_ending = x46;
        if (rt::eq(&v_said, &rt::add(&v_phrase, &v_ending)?) || rt::eq(&v_phrase, &rt::add(&v_said, &v_ending)?)) {
            return Ok(V::Bool(true));
        }
    }
    if (rt::truthy(&rt::method(&v_phrase, "endswith", &[rt::k(K + 37 /* y */).clone()], &[])?) && rt::eq(&v_said, &rt::add(&rt::slice(&v_phrase, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 38 /* ies */))?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 37 /* y */).clone()], &[])?) && rt::eq(&v_phrase, &rt::add(&rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 38 /* ies */))?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__same_word: rt::Sig = rt::Sig { name: "_same_word", params: &["phrase", "said"], positional: 2, vararg: false, kwarg: false };

pub fn _word_meaning(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_tables = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_table = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_reply = V::Undef;
    v_said = V::list({ let mut l48: Vec<V> = Vec::new();
    for x49 in rt::iter(&{ let o50 = rt::get(&{ let o52 = v_understood.clone(); if rt::truthy(&o52) { o52 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o50) { o50 } else { rt::k(K + 35).clone() } })? {
    let v_word = x49;
    l48.push(rt::lower(&rt::str(&v_word))?);
    }
l48 });
    v_flat = rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?;
    'l54: for x53 in rt::iter(&v_tables)? {
        v_table = x53;
        'l56: for x55 in rt::iter(&rt::method(&v_table, "items", &[], &[])?)? {
            let w57 = x55;
            let u57 = rt::unpack(&w57, 2)?;
            v_phrase = u57[0].clone();
            v_reply = u57[1].clone();
            if (rt::contains(&v_said, &v_phrase)? || (rt::contains(&v_phrase, rt::k(K + 0 /*   */))? && rt::contains(&v_flat, &v_phrase)?)) {
                return Ok(v_reply.clone());
            }
        }
    }
    'l59: for x58 in rt::iter(&v_tables)? {
        v_table = x58;
        'l61: for x60 in rt::iter(&rt::method(&v_table, "items", &[], &[])?)? {
            let w62 = x60;
            let u62 = rt::unpack(&w62, 2)?;
            v_phrase = u62[0].clone();
            v_reply = u62[1].clone();
            if (!rt::contains(&v_phrase, rt::k(K + 0 /*   */))? && { let mut r63 = false;
            'g63: for x64 in rt::iter(&v_said)? {
            let v_word = x64;
            if rt::truthy(&self::_same_word(&[v_phrase.clone(), v_word.clone()])?) { r63 = true; break 'g63; }
            }
r63 }) {
                return Ok(v_reply.clone());
            }
        }
    }
    return Ok(rt::g(n::G_ASK_FOR_THE_WORD));
}
static SIG__word_meaning: rt::Sig = rt::Sig { name: "_word_meaning", params: &["memory", "understood", "tables"], positional: 3, vararg: false, kwarg: false };

/// The everyday table's definition, or None when the table has not got the word.
///
/// The row's fence reads the shape of the line ("what does X mean", "define X"), and that shape
/// is the same for every word there is: "what does gut mean" and "what does mean time mean" are
/// that asks with words the table does not hold. Answering them with the sentence that asks for
/// a word hands back an ask for the very word the person just gave - and on main the first was
/// the bloating card and the second the honest hedge, so the row has to stand down and let the
/// other rows read the line as they did before.
pub fn _an_everyday_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reply = V::Undef;
    v_reply = self::_word_meaning(&[v_memory.clone(), v_understood.clone(), V::tuple(vec![rt::g(n::G_EVERYDAY_WORDS)])])?;
    return Ok(if rt::eq(&v_reply, &rt::g(n::G_ASK_FOR_THE_WORD)) { V::None } else { v_reply.clone() });
}
static SIG__an_everyday_word: rt::Sig = rt::Sig { name: "_an_everyday_word", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What a paragraph is, or how long one is: the length ask wants the number first.
pub fn _paragraph(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o65 = rt::get(&{ let o67 = v_understood.clone(); if rt::truthy(&o67) { o67 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o65) { o65 } else { rt::k(K + 11 /*  */).clone() } }))?;
    if (rt::contains(&v_text, rt::k(K + 39 /* how long */))? || rt::contains(&v_text, rt::k(K + 40 /* how many words */))? || rt::contains(&v_text, rt::k(K + 41 /* how much */))?) {
        return Ok(rt::k(K + 42).clone());
    }
    return Ok(rt::k(K + 43).clone());
}
static SIG__paragraph: rt::Sig = rt::Sig { name: "_paragraph", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless the line's only sign of a deadline is the bare word "late".
pub fn _late_names_the_work(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o71 = rt::get(&{ let o73 = v_understood.clone(); if rt::truthy(&o73) { o73 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o71) { o71 } else { { let o68 = rt::get(&{ let o70 = v_understood.clone(); if rt::truthy(&o70) { o70 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 44 /* text */))?; if rt::truthy(&o68) { o68 } else { rt::k(K + 11 /*  */).clone() } } } })?;
    if !rt::truthy(&rt::method(&rt::g(n::G__EXT_LATE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r74 = false;
    'g74: for x75 in rt::iter(&rt::g(n::G__EXT_LATE_WORK))? {
    let v_word = x75;
    if rt::contains(&v_text, &v_word)? { r74 = true; break 'g74; }
    }
r74 }));
}
static SIG__late_names_the_work: rt::Sig = rt::Sig { name: "_late_names_the_work", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _a_deadline_extension(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&{ let o76 = rt::get(&{ let o78 = v_understood.clone(); if rt::truthy(&o78) { o78 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 44 /* text */))?; if rt::truthy(&o76) { o76 } else { rt::k(K + 11 /*  */).clone() } })?;
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 45).clone(), v_line.clone()], &[])?) && !{ let mut r79 = false;
    'g79: for x80 in rt::iter(&rt::g(n::G__EXT_SUBJECTS))? {
    let v_word = x80;
    if rt::contains(&v_line, &v_word)? { r79 = true; break 'g79; }
    }
r79 }) {
        return Ok(V::None);
    }
    if { let mut r81 = false;
    'g81: for x82 in rt::iter(rt::k(K + 46))? {
    let v_w = x82;
    if rt::contains(&v_line, &v_w)? { r81 = true; break 'g81; }
    }
r81 } {
        return Ok(rt::k(K + 47).clone());
    }
    if { let mut r83 = false;
    'g83: for x84 in rt::iter(rt::k(K + 48))? {
    let v_w = x84;
    if rt::contains(&v_line, &v_w)? { r83 = true; break 'g83; }
    }
r83 } {
        return Ok(rt::k(K + 49).clone());
    }
    if { let mut r85 = false;
    'g85: for x86 in rt::iter(rt::k(K + 50))? {
    let v_w = x86;
    if rt::contains(&v_line, &v_w)? { r85 = true; break 'g85; }
    }
r85 } {
        return Ok(rt::k(K + 51).clone());
    }
    if { let mut r87 = false;
    'g87: for x88 in rt::iter(rt::k(K + 52))? {
    let v_w = x88;
    if rt::contains(&v_line, &v_w)? { r87 = true; break 'g87; }
    }
r87 } {
        return Ok(rt::k(K + 53).clone());
    }
    if { let mut r89 = false;
    'g89: for x90 in rt::iter(&rt::g(n::G__EXT_ILL))? {
    let v_w = x90;
    if rt::contains(&v_line, &v_w)? { r89 = true; break 'g89; }
    }
r89 } {
        return Ok(rt::k(K + 54).clone());
    }
    if { let mut r91 = false;
    'g91: for x92 in rt::iter(rt::k(K + 55))? {
    let v_w = x92;
    if rt::contains(&v_line, &v_w)? { r91 = true; break 'g91; }
    }
r91 } {
        return Ok(rt::k(K + 56).clone());
    }
    return Ok(rt::k(K + 57).clone());
}
static SIG__a_deadline_extension: rt::Sig = rt::Sig { name: "_a_deadline_extension", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line means the mark, not a sum, a band of money or a piece of metal.
pub fn _brackets_are_punctuation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_low = V::Undef;
    v_said = rt::k(K + 11 /*  */).clone();
    'l94: for x93 in rt::iter(rt::k(K + 13))? {
        v_name = x93;
        v_said = rt::str(&{ let o95 = rt::get(&{ let o97 = v_reading.clone(); if rt::truthy(&o97) { o97 } else { V::dict(rt::Dict::default()) } }, &v_name)?; if rt::truthy(&o95) { o95 } else { rt::k(K + 11 /*  */).clone() } });
        if rt::truthy(&v_said) {
            break 'l94;
        }
    }
    v_low = rt::lower(&v_said)?;
    if rt::truthy(&rt::method(&rt::g(n::G__WRITING_BRACKETS), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__NOT_A_PUNCTUATION_BRACKET), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__BUYING_BRACKETS), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__NOT_MATHS_BRACKETS), "search", &[v_low.clone()], &[])?)));
}
static SIG__brackets_are_punctuation: rt::Sig = rt::Sig { name: "_brackets_are_punctuation", params: &["reading"], positional: 1, vararg: false, kwarg: false };

pub fn _ellipsis_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 58).clone());
}
static SIG__ellipsis_reply: rt::Sig = rt::Sig { name: "_ellipsis_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _speech_marks_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 59).clone());
}
static SIG__speech_marks_reply: rt::Sig = rt::Sig { name: "_speech_marks_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _list_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o98 = rt::get(&{ let o100 = v_understood.clone(); if rt::truthy(&o100) { o100 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o98) { o98 } else { rt::k(K + 11 /*  */).clone() } }))?;
    if rt::contains(&v_text, rt::k(K + 60 /* bullet */))? {
        return Ok(rt::k(K + 61).clone());
    }
    return Ok(rt::k(K + 62).clone());
}
static SIG__list_reply: rt::Sig = rt::Sig { name: "_list_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line holds two of those forms, as "is it octopuses or octopi" does.
///
/// A shape reads the line as it was typed, so this counts spellings rather than words of the
/// key: the question is which of the two to use, and one spelling on its own is not that
/// question - it is the plural row's, or this row's without a plural to choose.
pub fn _offers_two_of_the_family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::gt(&V::int(rt::len(&V::set({ let mut t101 = rt::Set::default();
    for x102 in rt::iter(&rt::split(&v_line)?)? {
    let v_word = x102;
    if !rt::contains(&rt::g(n::G__PLUS_FORMS), &v_word)? { continue; }
    let y101 = v_word.clone();
    rt::set_put(&mut t101, y101)?;
    }
t101 }))?), &V::Int(1))?));
}
static SIG__offers_two_of_the_family: rt::Sig = rt::Sig { name: "_offers_two_of_the_family", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line offers two forms and asks which: "octopuses or octopi".
pub fn _asks_which_of_the_two(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(rt::contains(&self::_the_words_of(&[v_understood.clone()])?, rt::k(K + 63 /* or */))?));
}
static SIG__asks_which_of_the_two: rt::Sig = rt::Sig { name: "_asks_which_of_the_two", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _the_figure_that_was_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named_metaphor = V::Undef;
    let mut v_named_simile = V::Undef;
    v_reading = { let o104 = v_understood.clone(); if rt::truthy(&o104) { o104 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l105: Vec<V> = Vec::new();
    for x106 in rt::iter(rt::k(K + 64))? {
    let v_k = x106;
    l105.push(rt::str(&{ let o107 = rt::get(&v_reading, &v_k)?; if rt::truthy(&o107) { o107 } else { rt::k(K + 11 /*  */).clone() } }));
    }
l105 })?)?;
    v_named_metaphor = V::Bool(rt::contains(&v_said, rt::k(K + 65 /* metaphor */))?);
    v_named_simile = V::Bool(rt::contains(&v_said, rt::k(K + 66 /* simile */))?);
    if (rt::truthy(&v_named_metaphor) && !rt::truthy(&v_named_simile)) {
        return Ok(rt::index(&rt::g(n::G__THE_TWO_FIGURES), rt::k(K + 65 /* metaphor */))?);
    }
    if (rt::truthy(&v_named_simile) && !rt::truthy(&v_named_metaphor)) {
        return Ok(rt::index(&rt::g(n::G__THE_TWO_FIGURES), rt::k(K + 66 /* simile */))?);
    }
    return Ok(rt::k(K + 67).clone());
}
static SIG__the_figure_that_was_named: rt::Sig = rt::Sig { name: "_the_figure_that_was_named", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The words the line is asking about: everything after "another word for" and its kin.
pub fn _span_after_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_end = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_size = V::Undef;
    let mut v_start = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_end = V::Int(0);
    'l109: for x108 in rt::iter(&rt::g(n::G__ASK_SPANS))? {
        v_parts = x108;
        v_size = V::int(rt::len(&v_parts)?);
        'l111: for x110 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_said)?), &v_size)?, &V::Int(1))?], &[])?)? {
            v_start = x110;
            if (rt::eq(&rt::slice(&v_said, &v_start, &rt::add(&v_start, &v_size)?, &V::None)?, &v_parts) && rt::gt(&rt::add(&v_start, &v_size)?, &v_end)?) {
                v_end = rt::add(&v_start, &v_size)?;
            }
        }
    }
    if rt::eq(&v_end, &V::Int(0)) {
        'l113: for x112 in rt::iter(&rt::b(B::enumerate, &[v_said.clone()], &[])?)? {
            let w114 = x112;
            let u114 = rt::unpack(&w114, 2)?;
            v_index = u114[0].clone();
            v_word = u114[1].clone();
            if rt::contains(&rt::g(n::G__CONNECTORS), &v_word)? {
                v_end = rt::add(&v_index, &V::Int(1))?;
            }
        }
    }
    return Ok(rt::slice(&v_said, &v_end, &V::None, &V::None)?);
}
static SIG__span_after_ask: rt::Sig = rt::Sig { name: "_span_after_ask", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The set for the word the line asked about, or None so another module can answer.
pub fn _synonyms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_span = V::Undef;
    let mut v_start = V::Undef;
    let mut v_key = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_word = V::Undef;
    v_said = V::list({ let mut l115: Vec<V> = Vec::new();
    for x116 in rt::iter(&{ let o117 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o117) { o117 } else { rt::k(K + 35).clone() } })? {
    let v_word = x116;
    l115.push(rt::lower(&rt::str(&v_word))?);
    }
l115 });
    v_span = self::_span_after_ask(&[v_said.clone()])?;
    'l119: for x118 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_span)?)], &[])?)? {
        v_start = x118;
        'l121: for x120 in rt::iter(&rt::g(n::G__PHRASE_KEYS))? {
            v_key = x120;
            v_parts = rt::split(&v_key)?;
            if rt::eq(&rt::slice(&v_span, &v_start, &rt::add(&v_start, &V::int(rt::len(&v_parts)?))?, &V::None)?, &v_parts) {
                v_rest = rt::slice(&v_span, &rt::add(&v_start, &V::int(rt::len(&v_parts)?))?, &V::None, &V::None)?;
                if { let mut r122 = true;
                'g122: for x123 in rt::iter(&v_rest)? {
                let v_word = x123;
                if !rt::contains(&rt::g(n::G__PADDING), &v_word)? { r122 = false; break 'g122; }
                }
r122 } {
                    return Ok(rt::index(&rt::g(n::G_WORD_SETS), &v_key)?);
                }
            }
        }
        v_word = rt::index(&v_span, &v_start)?;
        if (!rt::contains(&rt::g(n::G_WORD_SETS), &v_word)? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 31 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_WORD_SETS), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) {
            v_word = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
        }
        if (rt::contains(&rt::g(n::G_WORD_SETS), &v_word)? && !rt::contains(&v_word, rt::k(K + 0 /*   */))?) {
            v_rest = rt::slice(&v_span, &rt::add(&v_start, &V::Int(1))?, &V::None, &V::None)?;
            if { let mut r124 = true;
            'g124: for x125 in rt::iter(&v_rest)? {
            let v_one = x125;
            if !rt::contains(&rt::g(n::G__PADDING), &v_one)? { r124 = false; break 'g124; }
            }
r124 } {
                return Ok(rt::index(&rt::g(n::G_WORD_SETS), &v_word)?);
            }
        }
    }
    return Ok(V::None);
}
static SIG__synonyms: rt::Sig = rt::Sig { name: "_synonyms", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// {noun: noun + "s"} for the everyday nouns no group above already answers.
pub fn _plain_plurals(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_taken = V::Undef;
    let mut v__pattern = V::Undef;
    let mut v_words = V::Undef;
    v_taken = rt::b(B::set, &[rt::g(n::G__UNCOUNTABLE)], &[])?;
    'l127: for x126 in rt::iter(&rt::g(n::G__PLURAL_GROUPS))? {
        let w128 = x126;
        let u128 = rt::unpack(&w128, 2)?;
        v__pattern = u128[0].clone();
        v_words = u128[1].clone();
        let z129 = rt::b(B::set, &[v_words.clone()], &[])?;
        rt::ior(&mut v_taken, &z129)?;
    }
    return Ok({ let mut d130 = rt::Dict::default();
    for x131 in rt::iter(&rt::g(n::G__PLAIN_NOUNS))? {
    let v_one = x131;
    if !!rt::contains(&v_taken, &v_one)? { continue; }
    let (a130, b130) = (v_one.clone(), rt::add(&v_one, rt::k(K + 31 /* s */))?);
    rt::dict_put(&mut d130, a130, b130)?;
    }
V::dict(d130) });
}
static SIG__plain_plurals: rt::Sig = rt::Sig { name: "_plain_plurals", params: &[], positional: 0, vararg: false, kwarg: false };

/// Every word the table holds, with its plural and the pattern of its group.
pub fn _plurals_by_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_table = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_words = V::Undef;
    let mut v_one = V::Undef;
    let mut v_more = V::Undef;
    v_table = V::dict(rt::Dict::default());
    'l134: for x133 in rt::iter(&rt::g(n::G__PLURAL_GROUPS))? {
        let w135 = x133;
        let u135 = rt::unpack(&w135, 2)?;
        v_pattern = u135[0].clone();
        v_words = u135[1].clone();
        'l137: for x136 in rt::iter(&rt::method(&v_words, "items", &[], &[])?)? {
            let w138 = x136;
            let u138 = rt::unpack(&w138, 2)?;
            v_one = u138[0].clone();
            v_more = u138[1].clone();
            let w139 = V::tuple(vec![v_more.clone(), v_pattern.clone()]);
            rt::set_index(&v_table, &v_one, w139)?;
        }
    }
    return Ok(v_table.clone());
}
static SIG__plurals_by_word: rt::Sig = rt::Sig { name: "_plurals_by_word", params: &[], positional: 0, vararg: false, kwarg: false };

/// The line's own words, lowercased and with the punctuation taken off the ends.
pub fn _the_words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::list({ let mut l140: Vec<V> = Vec::new();
    for x141 in rt::iter(&{ let o142 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o142) { o142 } else { rt::k(K + 35).clone() } })? {
    let v_one = x141;
    l140.push(rt::method(&rt::lower(&rt::str(&v_one))?, "strip", &[rt::k(K + 68 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?);
    }
l140 }));
}
static SIG__the_words_of: rt::Sig = rt::Sig { name: "_the_words_of", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a word this table has, or asks about plurals in general.
///
/// The row is reached by the ask rather than by the word, so the guard is what keeps it off a
/// plural question about a word another row answers better: "what is the plural of octopus" and
/// "whats the plural of virus" belong to the row that says octopuses or octopi, and a line with
/// no word of this table in it ("whats the plural of that", "how do plurals work" is the
/// general case below) is no answer of this row's to give.
pub fn _names_a_word_to_change(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    v_said = self::_the_words_of(&[v_understood.clone()])?;
    'l144: for x143 in rt::iter(&v_said)? {
        v_word = x143;
        if (rt::contains(&rt::g(n::G_PLURALS), &v_word)? || rt::contains(&rt::g(n::G_PLURAL_SINGULARS), &v_word)? || rt::contains(&rt::g(n::G__UNCOUNTABLE), &v_word)?) {
            return Ok(V::Bool(true));
        }
    }
    if { let mut r145 = false;
    'g145: for x146 in rt::iter(&v_said)? {
    let v_word = x146;
    if rt::contains(&rt::g(n::G__PLURAL_GENERAL), &v_word)? { r145 = true; break 'g145; }
    }
r145 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&self::_the_words_the_ask_names(&[v_understood.clone()])?)));
}
static SIG__names_a_word_to_change: rt::Sig = rt::Sig { name: "_names_a_word_to_change", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The words the line asks the plural of, read after the ask; empty when it names none.
pub fn _the_words_the_ask_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_named = V::Undef;
    v_said = self::_the_words_of(&[v_understood.clone()])?;
    let mut else148 = true;
    'l148: for x147 in rt::iter(&rt::b(B::enumerate, &[v_said.clone()], &[])?)? {
        let w149 = x147;
        let u149 = rt::unpack(&w149, 2)?;
        v_at = u149[0].clone();
        v_word = u149[1].clone();
        if (rt::contains(&rt::g(n::G__PLURAL_ASK), &v_word)? || rt::contains(&rt::g(n::G__PLURAL_ASK_FRAME), &v_word)?) {
            else148 = false;
            break 'l148;
        }
    }
    if else148 {
        return Ok(V::list(vec![]));
    }
    v_named = V::list({ let mut l150: Vec<V> = Vec::new();
    for x151 in rt::iter(&rt::slice(&v_said, &rt::add(&rt::bound(&v_at, "at")?, &V::Int(1))?, &V::None, &V::None)?)? {
    let v_word = x151;
    if !(!rt::contains(&rt::g(n::G__PLURAL_NOT_THE_NOUN), &v_word)? && !rt::contains(&rt::g(n::G__PLURAL_ASK), &v_word)? && !rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) && !rt::contains(&rt::g(n::G_PLURALS), &v_word)? && !rt::contains(&rt::g(n::G_PLURAL_SINGULARS), &v_word)? && !rt::contains(&rt::g(n::G__UNCOUNTABLE), &v_word)? && !rt::contains(&rt::g(n::G__PLUS_FORMS), &v_word)?) { continue; }
    l150.push(v_word.clone());
    }
l150 });
    return Ok(v_named.clone());
}
static SIG__the_words_the_ask_names: rt::Sig = rt::Sig { name: "_the_words_the_ask_names", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The plural of a noun no group holds, and the sentence for its ending.
///
/// Only the endings that are certain are read: -s, -x, -z, -ch, -sh take -es, a consonant then y
/// becomes -ies, the -o words in the list take -es, and everything else adds s. A -f or -fe word
/// is left to the group above, because half of them keep the -f (roof, chief, giraffe) and
/// "giraves" is a worse answer than a punt.
pub fn _the_plural_by_its_ending(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_more = V::Undef;
    let mut v_twin = V::Undef;
    let mut v_rule = V::Undef;
    if rt::contains(&rt::g(n::G__PLURAL_SAME_WORD), &v_word)? {
        return Ok({ let mut s152 = String::new(); rt::push_str(&mut s152, &rt::method(&v_word, "capitalize", &[], &[])?); s152.push_str(" is its own plural - the same word for one and for many: one "); rt::push_str(&mut s152, &v_word); s152.push_str(", two "); rt::push_str(&mut s152, &v_word); s152.push_str("."); V::from(s152) });
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::g(n::G__PLURAL_NO_COUNT)], &[])?) {
        return Ok(rt::method(&rt::g(n::G__PLURAL_NONE_SENTENCE), "format", &[], &[("Word", rt::method(&v_word, "capitalize", &[], &[])?), ("word", v_word.clone())])?);
    }
    if rt::contains(&rt::g(n::G__PLURAL_NOT_A_NOUN_AT_ALL), &v_word)? {
        return Ok(rt::g(n::G__PLURAL_RULE));
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 69 /* us */).clone()], &[])?) {
        v_more = rt::add(&rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?, rt::k(K + 70 /* uses */))?;
        v_twin = rt::get(&rt::g(n::G__PLURAL_LATIN_TWIN), &v_word)?;
        if rt::truthy(&v_twin) {
            return Ok({ let mut s153 = String::new(); rt::push_str(&mut s153, &rt::method(&v_more, "capitalize", &[], &[])?); s153.push_str(" is the plural of "); rt::push_str(&mut s153, &v_word); s153.push_str(", and "); rt::push_str(&mut s153, &v_twin); s153.push_str(" is the Latin form plenty of people still use. "); rt::push_str(&mut s153, &rt::g(n::G__PLURAL_US_SENTENCE)); V::from(s153) });
        }
        return Ok({ let mut s154 = String::new(); rt::push_str(&mut s154, &rt::method(&v_more, "capitalize", &[], &[])?); s154.push_str(" is the plural of "); rt::push_str(&mut s154, &v_word); s154.push_str(". "); rt::push_str(&mut s154, &rt::g(n::G__PLURAL_US_SENTENCE)); V::from(s154) });
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 71).clone()], &[])?) {
        v_more = rt::add(&v_word, &if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 72 /* z */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 73 /* zz */).clone()], &[])?)) { rt::k(K + 74 /* zes */).clone() } else { rt::k(K + 32 /* es */).clone() })?;
        v_rule = rt::k(K + 32 /* es */).clone();
    } else {
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 37 /* y */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(rt::k(K + 75 /* aeiou */), &rt::index(&v_word, &V::Int(-2))?)?) {
            let p155_0 = rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 38 /* ies */))?;
            let p155_1 = rt::k(K + 38 /* ies */).clone();
            v_more = p155_0;
            v_rule = p155_1;
        } else {
            if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 76 /* o */).clone()], &[])?) {
                let w156 = if rt::contains(&rt::g(n::G__PLURAL_OES), &v_word)? { V::tuple(vec![rt::add(&v_word, rt::k(K + 32 /* es */))?, rt::k(K + 77 /* oes */).clone()]) } else { V::tuple(vec![rt::add(&v_word, rt::k(K + 31 /* s */))?, rt::k(K + 78 /* os */).clone()]) };
                let u156 = rt::unpack(&w156, 2)?;
                v_more = u156[0].clone();
                v_rule = u156[1].clone();
            } else {
                let p157_0 = rt::add(&v_word, rt::k(K + 31 /* s */))?;
                let p157_1 = rt::k(K + 79 /* plain */).clone();
                v_more = p157_0;
                v_rule = p157_1;
            }
        }
    }
    return Ok({ let mut s158 = String::new(); rt::push_str(&mut s158, &rt::method(&v_more, "capitalize", &[], &[])?); s158.push_str(" is the plural of "); rt::push_str(&mut s158, &v_word); s158.push_str(". "); rt::push_str(&mut s158, &rt::index(&rt::g(n::G__PLURAL_RULE_SENTENCE), &v_rule)?); V::from(s158) });
}
static SIG__the_plural_by_its_ending: rt::Sig = rt::Sig { name: "_the_plural_by_its_ending", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The plural of the word the line asked about, with its pattern, or None to pass.
pub fn _plural_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_found = V::Undef;
    let mut v_more = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_one = V::Undef;
    let mut v_asked = V::Undef;
    v_said = self::_the_words_of(&[v_understood.clone()])?;
    'l160: for x159 in rt::iter(&v_said)? {
        v_word = x159;
        if rt::contains(&rt::g(n::G__PLURAL_GENERAL), &v_word)? {
            continue 'l160;
        }
        v_found = rt::get(&rt::g(n::G_PLURALS), &v_word)?;
        if !rt::is_none(&v_found) {
            let w161 = v_found.clone();
            let u161 = rt::unpack(&w161, 2)?;
            v_more = u161[0].clone();
            v_pattern = u161[1].clone();
            if rt::eq(&v_more, &v_word) {
                return Ok({ let mut s162 = String::new(); rt::push_str(&mut s162, &rt::method(&v_word, "capitalize", &[], &[])?); s162.push_str(" is its own plural - the same word for one and for many: one "); rt::push_str(&mut s162, &v_word); s162.push_str(", two "); rt::push_str(&mut s162, &v_word); s162.push_str(". "); rt::push_str(&mut s162, &v_pattern); V::from(s162) });
            }
            return Ok({ let mut s163 = String::new(); rt::push_str(&mut s163, &rt::method(&v_more, "capitalize", &[], &[])?); s163.push_str(" is the plural of "); rt::push_str(&mut s163, &v_word); s163.push_str(". "); rt::push_str(&mut s163, &v_pattern); V::from(s163) });
        }
        v_one = rt::get(&rt::g(n::G_PLURAL_SINGULARS), &v_word)?;
        if !rt::is_none(&v_one) {
            return Ok({ let mut s164 = String::new(); rt::push_str(&mut s164, &rt::method(&v_word, "capitalize", &[], &[])?); s164.push_str(" is already plural - one "); rt::push_str(&mut s164, &v_one); s164.push_str(", two "); rt::push_str(&mut s164, &v_word); s164.push_str(". "); rt::push_str(&mut s164, &rt::index(&rt::index(&rt::g(n::G_PLURALS), &v_one)?, &V::Int(1))?); V::from(s164) });
        }
        if rt::contains(&rt::g(n::G__UNCOUNTABLE), &v_word)? {
            return Ok({ let mut s165 = String::new(); rt::push_str(&mut s165, &rt::method(&v_word, "capitalize", &[], &[])?); s165.push_str(" has no plural in the everyday sense: you would say some "); rt::push_str(&mut s165, &v_word); s165.push_str(", or a bit of "); rt::push_str(&mut s165, &v_word); s165.push_str(", not "); rt::push_str(&mut s165, &v_word); s165.push_str("s."); V::from(s165) });
        }
    }
    'l167: for x166 in rt::iter(&v_said)? {
        v_word = x166;
        if rt::contains(&rt::g(n::G__PLURAL_GENERAL), &v_word)? {
            return Ok(rt::g(n::G__PLURAL_RULE));
        }
    }
    v_asked = self::_the_words_the_ask_names(&[v_understood.clone()])?;
    if rt::eq(&V::int(rt::len(&rt::b(B::set, &[v_asked.clone()], &[])?)?), &V::Int(1)) {
        return Ok(self::_the_plural_by_its_ending(&[rt::index(&v_asked, &V::Int(0))?])?);
    }
    if rt::truthy(&v_asked) {
        return Ok(rt::g(n::G__PLURAL_RULE));
    }
    return Ok(V::None);
}
static SIG__plural_of: rt::Sig = rt::Sig { name: "_plural_of", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _line_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(rt::lower(&{ let o171 = rt::get(&{ let o173 = v_understood.clone(); if rt::truthy(&o173) { o173 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o171) { o171 } else { { let o168 = rt::get(&{ let o170 = v_understood.clone(); if rt::truthy(&o170) { o170 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 44 /* text */))?; if rt::truthy(&o168) { o168 } else { rt::k(K + 11 /*  */).clone() } } } })?);
}
static SIG__line_text: rt::Sig = rt::Sig { name: "_line_text", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The past tense a regular verb takes, by the spelling rules people are taught.
///
/// An e takes a d (hope, hoped); a consonant and a y becomes -ied (carry, carried); a one
/// syllable verb ending in one vowel and one consonant doubles that consonant (stop, stopped).
/// The vowel-group count is what keeps "visit" and "open" from becoming "visitted" and
/// "openned".
pub fn _regular_form(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_verb = a[0].clone();
    let mut v_groups = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_letter = V::Undef;
    let mut v_vowel = V::Undef;
    if !rt::truthy(&v_verb) {
        return Ok(rt::add(&v_verb, rt::k(K + 34 /* ed */))?);
    }
    if rt::truthy(&rt::method(&v_verb, "endswith", &[rt::k(K + 80 /* e */).clone()], &[])?) {
        return Ok(rt::add(&v_verb, rt::k(K + 81 /* d */))?);
    }
    if (rt::truthy(&rt::method(&v_verb, "endswith", &[rt::k(K + 37 /* y */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_verb)?), &V::Int(1))? && !rt::contains(&rt::g(n::G__VOWELS), &rt::index(&v_verb, &V::Int(-2))?)?) {
        return Ok(rt::add(&rt::slice(&v_verb, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 82 /* ied */))?);
    }
    if rt::contains(&rt::g(n::G__DOUBLED_L), &v_verb)? {
        return Ok(rt::add(&rt::add(&v_verb, &rt::index(&v_verb, &V::Int(-1))?)?, rt::k(K + 34 /* ed */))?);
    }
    if (rt::gt(&V::int(rt::len(&v_verb)?), &V::Int(2))? && !rt::contains(&rt::g(n::G__VOWELS), &rt::index(&v_verb, &V::Int(-1))?)? && !rt::contains(rt::k(K + 83 /* wxy */), &rt::index(&v_verb, &V::Int(-1))?)?) {
        if (rt::contains(&rt::g(n::G__VOWELS), &rt::index(&v_verb, &V::Int(-2))?)? && !rt::contains(&rt::g(n::G__VOWELS), &rt::index(&v_verb, &V::Int(-3))?)?) {
            let p174_0 = V::Int(0);
            let p174_1 = V::Bool(false);
            v_groups = p174_0;
            v_previous = p174_1;
            'l176: for x175 in rt::iter(&v_verb)? {
                v_letter = x175;
                v_vowel = V::Bool(rt::contains(&rt::g(n::G__VOWELS), &v_letter)?);
                if (rt::truthy(&v_vowel) && !rt::truthy(&v_previous)) {
                    let z177 = V::Int(1);
                    rt::iadd(&mut v_groups, &z177)?;
                }
                v_previous = v_vowel.clone();
            }
            if rt::eq(&v_groups, &V::Int(1)) {
                return Ok(rt::add(&rt::add(&v_verb, &rt::index(&v_verb, &V::Int(-1))?)?, rt::k(K + 34 /* ed */))?);
            }
        }
    }
    return Ok(rt::add(&v_verb, rt::k(K + 34 /* ed */))?);
}
static SIG__regular_form: rt::Sig = rt::Sig { name: "_regular_form", params: &["verb"], positional: 1, vararg: false, kwarg: false };

/// The two forms of the verb the line names, in the words of a person asking.
///
/// The verb is the one after "past ... of", the same way the regular row reads it. Scanning the
/// line for the first table verb instead was a fault of its own: "can you tell me the past tense
/// of swim" is a question about swim, and tell and do are in the table and come first, so the
/// person got a confident answer about a verb they did not ask about.
pub fn _irregular_past(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_past = V::Undef;
    let mut v_participle = V::Undef;
    v_text = self::_line_text(&[v_understood.clone()])?;
    v_match = rt::method(&rt::g(n::G__PAST_OF), "search", &[v_text.clone()], &[])?;
    if (!rt::truthy(&v_match) || !rt::contains(&rt::g(n::G_IRREGULAR_VERBS), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?) {
        return Ok(V::None);
    }
    v_verb = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    let w178 = rt::index(&rt::g(n::G_IRREGULAR_VERBS), &v_verb)?;
    let u178 = rt::unpack(&w178, 2)?;
    v_past = u178[0].clone();
    v_participle = u178[1].clone();
    if rt::eq(&v_participle, &v_past) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 84 /* The past tense of  */), &v_verb)?, rt::k(K + 85 /*  is  */))?, &v_past)?, rt::k(K + 86 /* , and the past participle is the same: 'I  */))?, &v_past)?, rt::k(K + 87 /*  it yesterday, I have  */))?, &v_past)?, rt::k(K + 88))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 84 /* The past tense of  */), &v_verb)?, rt::k(K + 85 /*  is  */))?, &v_past)?, rt::k(K + 89 /*  - 'I  */))?, &v_past)?, rt::k(K + 90 /*  yesterday' - and the past participle is  */))?, &v_participle)?, rt::k(K + 91 /* , the one that goes with have: 'I have  */))?, &v_participle)?, rt::k(K + 92))?);
}
static SIG__irregular_past: rt::Sig = rt::Sig { name: "_irregular_past", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The row's own question: a frame saying "past ... of", and a verb of the table after it.
///
/// Without it the table in the key means any mention of any table verb: "when do i use past
/// tense" is not the past tense of do, and "i have a question about past tense" is not the past
/// tense of have.
pub fn _names_a_past_table_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G__PAST_OF), "search", &[self::_line_text(&[v_understood.clone()])?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_match) && rt::contains(&rt::g(n::G_IRREGULAR_VERBS), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)));
}
static SIG__names_a_past_table_verb: rt::Sig = rt::Sig { name: "_names_a_past_table_verb", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _names_a_past_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G__PAST_OF), "search", &[self::_line_text(&[v_understood.clone()])?], &[])?;
    if (!rt::truthy(&v_match) || rt::contains(&rt::g(n::G_IRREGULAR_VERBS), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__names_a_past_verb: rt::Sig = rt::Sig { name: "_names_a_past_verb", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The -ed rule, with the verb the line names.
pub fn _regular_past(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_verb = V::Undef;
    v_match = rt::method(&rt::g(n::G__PAST_OF), "search", &[self::_line_text(&[v_understood.clone()])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_verb = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    if rt::contains(&rt::g(n::G_IRREGULAR_VERBS), &v_verb)? {
        return Ok(self::_irregular_past(&[v_memory.clone(), v_understood.clone()])?);
    }
    if rt::contains(&rt::g(n::G__TWO_VERBS), &v_verb)? {
        return Ok(rt::index(&rt::g(n::G__TWO_VERBS), &v_verb)?);
    }
    if rt::gt(&V::int(rt::len(&v_verb)?), &V::Int(12))? {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 93 /* I don't know a verb ' */), &v_verb)?, rt::k(K + 94))?, &v_verb)?, rt::k(K + 95))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::method(&v_verb, "capitalize", &[], &[])?, rt::k(K + 96 /*  ->  */))?, &self::_regular_form(&[v_verb.clone()])?)?, rt::k(K + 97))?);
}
static SIG__regular_past: rt::Sig = rt::Sig { name: "_regular_past", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _grammar_term(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_reply = V::Undef;
    v_said = V::list({ let mut l179: Vec<V> = Vec::new();
    for x180 in rt::iter(&{ let o181 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o181) { o181 } else { rt::k(K + 35).clone() } })? {
    let v_word = x180;
    l179.push(rt::lower(&rt::str(&v_word))?);
    }
l179 });
    v_flat = rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?;
    'l183: for x182 in rt::iter(&rt::method(&rt::g(n::G_GRAMMAR_TERMS), "items", &[], &[])?)? {
        let w184 = x182;
        let u184 = rt::unpack(&w184, 2)?;
        v_phrase = u184[0].clone();
        v_reply = u184[1].clone();
        if (rt::contains(&v_said, &v_phrase)? || rt::contains(&v_said, &rt::add(&rt::method(&v_phrase, "rstrip", &[rt::k(K + 31 /* s */).clone()], &[])?, rt::k(K + 31 /* s */))?)?) {
            return Ok(v_reply.clone());
        }
        if (rt::contains(&v_phrase, rt::k(K + 0 /*   */))? && rt::contains(&v_flat, &v_phrase)?) {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::k(K + 98).clone());
}
static SIG__grammar_term: rt::Sig = rt::Sig { name: "_grammar_term", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless the line is about a person losing their words, not about the words.
pub fn _nobody_in_the_line_is_forgetting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o186 = rt::get(&v_understood, rt::k(K + 14 /* clean */))?; if rt::truthy(&o186) { o186 } else { { let o185 = rt::get(&v_understood, rt::k(K + 44 /* text */))?; if rt::truthy(&o185) { o185 } else { rt::k(K + 11 /*  */).clone() } } } }))?], &[])?)?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__SOMEBODY_FORGETTING), "search", &[v_said.clone()], &[])?)));
}
static SIG__nobody_in_the_line_is_forgetting: rt::Sig = rt::Sig { name: "_nobody_in_the_line_is_forgetting", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _poem_form(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_word = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_one = V::Undef;
    v_said = V::list({ let mut l187: Vec<V> = Vec::new();
    for x188 in rt::iter(&{ let o189 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o189) { o189 } else { rt::k(K + 35).clone() } })? {
    let v_word = x188;
    l187.push(rt::lower(&rt::str(&v_word))?);
    }
l187 });
    v_flat = rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?;
    'l191: for x190 in rt::iter(&rt::g(n::G__POEM_FORMS))? {
        let w192 = x190;
        let u192 = rt::unpack(&w192, 2)?;
        v_word = u192[0].clone();
        v_reply = u192[1].clone();
        'l194: for x193 in rt::iter(&v_word)? {
            v_one = x193;
            if (rt::contains(&v_said, &v_one)? || (rt::contains(&v_one, rt::k(K + 0 /*   */))? && rt::contains(&v_flat, &v_one)?)) {
                return Ok(v_reply.clone());
            }
        }
    }
    return Ok(rt::k(K + 99).clone());
}
static SIG__poem_form: rt::Sig = rt::Sig { name: "_poem_form", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The shape of an email, with the sample subject line in the world the line names.
///
/// The card's own example was "Invoice 2144 - payment due", so "how do i email my teacher" and
/// "how do i email my plumber" were answered about an invoice: right about the shape of a
/// message and wrong about the person's life, which reads as a different answer altogether.
/// Only the example moves; every sentence after it is the same advice.
pub fn _write_an_email(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let _ = rt::import_from(crate::compose::draft::ID, "example_subject")?;
    return Ok(rt::rem(rt::k(K + 100), &crate::compose::draft::example_subject(&[v_understood.clone()])?)?);
}
static SIG__write_an_email: rt::Sig = rt::Sig { name: "_write_an_email", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks for a poem of this form rather than for its rules.
pub fn _asks_for_the_verse(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l195: Vec<V> = Vec::new();
    for x196 in rt::iter(&{ let o197 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o197) { o197 } else { rt::k(K + 35).clone() } })? {
    let v_word = x196;
    l195.push(rt::lower(&rt::str(&v_word))?);
    }
l195 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if { let mut r198 = false;
    'g198: for x199 in rt::iter(&v_words)? {
    let v_word = x199;
    if (rt::contains(&rt::g(n::G__VERSE_METHOD_WORDS), &v_word)? && !rt::contains(rt::k(K + 101), &v_word)?) { r198 = true; break 'g198; }
    }
r198 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__VERSE_INSTANCE_LEAD), "match", &[rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?], &[])?)));
}
static SIG__asks_for_the_verse: rt::Sig = rt::Sig { name: "_asks_for_the_verse", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line asks for a question to ask: an interview question is not a first line.
pub fn _an_opening_is_written_not_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::lower(&rt::str(&{ let o202 = rt::get(&v_reading, rt::k(K + 14 /* clean */))?; if rt::truthy(&o202) { o202 } else { { let o201 = rt::get(&v_reading, rt::k(K + 44 /* text */))?; if rt::truthy(&o201) { o201 } else { rt::k(K + 11 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__AN_OPENING_QUESTION), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__AN_OPENING_IS_WRITTEN), "search", &[v_text.clone()], &[])?)));
}
static SIG__an_opening_is_written_not_asked: rt::Sig = rt::Sig { name: "_an_opening_is_written_not_asked", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line has a "minutes" that is not a count of them, so the row keeps it.
///
/// A count is not enough to stand the row down on its own: "the meeting ran 90 minutes, how do
/// i write up the minutes" counts minutes and then asks for the minutes of the meeting, and
/// standing down there lost the card to a count that is not the subject. The question the
/// guard asks is whether every minute word in the line is a count - only then is the line
/// about a length of time and not about the record of a meeting.
pub fn _minutes_are_a_length_of_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o203 = rt::get(&{ let o205 = v_understood.clone(); if rt::truthy(&o205) { o205 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o203) { o203 } else { rt::k(K + 11 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool(rt::gt(&V::int(rt::len(&rt::method(&rt::g(n::G_EVERY_MINUTE), "findall", &[v_text.clone()], &[])?)?), &V::int(rt::len(&rt::method(&rt::g(n::G_A_COUNTED_MINUTE), "findall", &[v_text.clone()], &[])?)?))?));
}
static SIG__minutes_are_a_length_of_time: rt::Sig = rt::Sig { name: "_minutes_are_a_length_of_time", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What is in the picture, when the line says: "a photo of my dog in the snow".
pub fn _the_photo_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_word = V::Undef;
    let mut v_subject = V::Undef;
    v_found = rt::b(B::re_search, &[rt::k(K + 102).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 11 /*  */).clone());
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 30 /* [a-z']+ */).clone(), rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
    v_kept = V::list(vec![]);
    'l207: for x206 in rt::iter(&v_words)? {
        v_word = x206;
        if rt::contains(rt::k(K + 103), &v_word)? {
            break 'l207;
        }
        let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
    }
    'l208: loop {
        if !(rt::truthy(&v_kept) && rt::contains(rt::k(K + 104), &rt::index(&v_kept, &V::Int(-1))?)?) { break 'l208; }
        let _ = rt::method(&v_kept, "pop", &[], &[])?;
    }
    if (!rt::truthy(&v_kept) || rt::gt(&V::int(rt::len(&v_kept)?), &V::Int(6))?) {
        return Ok(rt::k(K + 11 /*  */).clone());
    }
    v_subject = rt::method(rt::k(K + 0 /*   */), "join", &[v_kept.clone()], &[])?;
    if { let mut r209 = true;
    'g209: for x210 in rt::iter(&v_kept)? {
    let v_word = x210;
    if !rt::contains(rt::k(K + 105), &v_word)? { r209 = false; break 'g209; }
    }
r209 } {
        return Ok(rt::k(K + 11 /*  */).clone());
    }
    return Ok(v_subject.clone());
}
static SIG__the_photo_of: rt::Sig = rt::Sig { name: "_the_photo_of", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The half of the caption the picture cannot show, chosen for the kind of picture.
pub fn _the_caption_detail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_detail = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &v_subject)?, rt::k(K + 0 /*   */))?;
    if ({ let mut r211 = false;
    'g211: for x212 in rt::iter(&rt::g(n::G__PEOPLE_PHOTO))? {
    let v_word = x212;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r211 = true; break 'g211; }
    }
r211 } || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 106 /* \\b(?:me|us|we)\\b */).clone(), v_subject.clone()], &[])?)) {
        return Ok(rt::g(n::G__PHOTO_DETAIL_PEOPLE));
    }
    'l214: for x213 in rt::iter(&rt::g(n::G__PHOTO_DETAIL))? {
        let w215 = x213;
        let u215 = rt::unpack(&w215, 2)?;
        v_words = u215[0].clone();
        v_detail = u215[1].clone();
        if { let mut r216 = false;
        'g216: for x217 in rt::iter(&v_words)? {
        let v_word = x217;
        if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r216 = true; break 'g216; }
        }
r216 } {
            return Ok(v_detail.clone());
        }
    }
    return Ok(rt::g(n::G__PHOTO_DETAIL_ANY));
}
static SIG__the_caption_detail: rt::Sig = rt::Sig { name: "_the_caption_detail", params: &["subject"], positional: 1, vararg: false, kwarg: false };

/// The one-line caption rule, with an example built from the picture the person named.
pub fn _a_caption(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_said = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_example = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o218 = rt::get(&{ let o220 = v_understood.clone(); if rt::truthy(&o220) { o220 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o218) { o218 } else { rt::k(K + 11 /*  */).clone() } }))?;
    v_subject = self::_the_photo_of(&[v_clean.clone()])?;
    if !rt::truthy(&v_subject) {
        return Ok(rt::k(K + 107).clone());
    }
    v_said = rt::add(&rt::method(&rt::index(&v_subject, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_subject, &V::Int(1), &V::None, &V::None)?)?;
    v_typed = rt::b(B::re_sub, &[rt::k(K + 108 /* \\bi\\b */).clone(), rt::k(K + 109 /* I */).clone(), v_said.clone()], &[])?;
    v_example = rt::rem(rt::k(K + 110 /* %s, %s */), &V::tuple(vec![v_typed.clone(), self::_the_caption_detail(&[v_subject.clone()])?]))?;
    return Ok(rt::rem(rt::k(K + 111), &v_example)?);
}
static SIG__a_caption: rt::Sig = rt::Sig { name: "_a_caption", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Who the line is about, from the words after about/for/to, or the words anywhere in it.
pub fn _who_the_kind_word_is_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_after = V::Undef;
    let mut v_said = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_place = V::Undef;
    let mut v_words = V::Undef;
    v_after = rt::b(B::re_search, &[rt::k(K + 112 /* \\b(?:about|for|to)\\s+(.+)$ */).clone(), v_clean.clone()], &[])?;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &if rt::truthy(&v_after) { rt::method(&v_after, "group", &[V::Int(1)], &[])? } else { v_clean.clone() })?, rt::k(K + 0 /*   */))?;
    v_whole = rt::add(&rt::add(rt::k(K + 0 /*   */), &v_clean)?, rt::k(K + 0 /*   */))?;
    'l222: for x221 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 113 /* stranger */).clone(), rt::g(n::G__STRANGER_KIND)]), V::tuple(vec![rt::k(K + 114 /* animal */).clone(), rt::g(n::G__ANIMAL_KIND)]), V::tuple(vec![rt::k(K + 115 /* person */).clone(), rt::g(n::G__PEOPLE_KIND)]), V::tuple(vec![rt::k(K + 116 /* bake */).clone(), rt::g(n::G__BAKE_KIND)]), V::tuple(vec![rt::k(K + 117 /* looks */).clone(), rt::g(n::G__LOOKS_KIND)]), V::tuple(vec![rt::k(K + 118 /* place */).clone(), rt::g(n::G__PLACE_KIND)])]))? {
        let w223 = x221;
        let u223 = rt::unpack(&w223, 2)?;
        v_place = u223[0].clone();
        v_words = u223[1].clone();
        if { let mut r224 = false;
        'g224: for x225 in rt::iter(&v_words)? {
        let v_word = x225;
        if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r224 = true; break 'g224; }
        }
r224 } {
            return Ok(v_place.clone());
        }
        if { let mut r226 = false;
        'g226: for x227 in rt::iter(&v_words)? {
        let v_word = x227;
        if rt::contains(&v_whole, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r226 = true; break 'g226; }
        }
r226 } {
            return Ok(v_place.clone());
        }
    }
    return Ok(rt::k(K + 119 /* someone */).clone());
}
static SIG__who_the_kind_word_is_for: rt::Sig = rt::Sig { name: "_who_the_kind_word_is_for", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A compliment the person can copy, chosen for what the line says it is about.
pub fn _a_kind_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o228 = rt::get(&{ let o230 = v_understood.clone(); if rt::truthy(&o230) { o230 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o228) { o228 } else { rt::k(K + 11 /*  */).clone() } }))?;
    return Ok(rt::index(&rt::g(n::G__A_KIND_WORD), &self::_who_the_kind_word_is_for(&[v_clean.clone()])?)?);
}
static SIG__a_kind_word: rt::Sig = rt::Sig { name: "_a_kind_word", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless the line names a thing to raise with somebody, rather than a thing to praise.
pub fn _the_matter_is_worth_praise(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_after = V::Undef;
    let mut v_matter = V::Undef;
    let mut v_word = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o231 = rt::get(&{ let o233 = v_understood.clone(); if rt::truthy(&o233) { o233 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o231) { o231 } else { rt::k(K + 11 /*  */).clone() } }))?;
    v_after = rt::b(B::re_search, &[rt::k(K + 120 /* \\babout\\s+(.+)$ */).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_after) {
        return Ok(V::Bool(true));
    }
    v_matter = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_after, "group", &[V::Int(1)], &[])?)?], &[])?)?, rt::k(K + 0 /*   */))?;
    'l235: for x234 in rt::iter(&rt::g(n::G__A_MATTER_TO_RAISE))? {
        v_word = x234;
        if rt::contains(&v_matter, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__the_matter_is_worth_praise: rt::Sig = rt::Sig { name: "_the_matter_is_worth_praise", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The mark from the way it looks or the key it sits on, else how to describe it.
pub fn _mark_unnamed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_looks = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_sign = V::Undef;
    let mut v_name = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o236 = rt::get(&{ let o238 = v_understood.clone(); if rt::truthy(&o238) { o238 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o236) { o236 } else { rt::k(K + 11 /*  */).clone() } }))?;
    'l240: for x239 in rt::iter(&rt::g(n::G__MARK_BY_LOOK))? {
        let w241 = x239;
        let u241 = rt::unpack(&w241, 2)?;
        v_looks = u241[0].clone();
        v_reply = u241[1].clone();
        if (rt::truthy(&self::_mentions(&[v_text.clone(), v_looks.clone()])?) || { let mut r242 = false;
        'g242: for x243 in rt::iter(&v_looks)? {
        let v_look = x243;
        if (rt::contains(&v_look, rt::k(K + 0 /*   */))? && rt::contains(&v_text, &v_look)?) { r242 = true; break 'g242; }
        }
r242 }) {
            return Ok(v_reply.clone());
        }
    }
    'l245: for x244 in rt::iter(rt::k(K + 121))? {
        let w246 = x244;
        let u246 = rt::unpack(&w246, 2)?;
        v_sign = u246[0].clone();
        v_name = u246[1].clone();
        if rt::contains(&v_text, &v_sign)? {
            return Ok(rt::index(&rt::g(n::G_GRAMMAR_TERMS), &v_name)?);
        }
    }
    'l248: for x247 in rt::iter(&rt::method(&rt::g(n::G_GRAMMAR_TERMS), "items", &[], &[])?)? {
        let w249 = x247;
        let u249 = rt::unpack(&w249, 2)?;
        v_name = u249[0].clone();
        v_reply = u249[1].clone();
        if rt::contains(&v_text, &v_name)? {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::k(K + 122).clone());
}
static SIG__mark_unnamed: rt::Sig = rt::Sig { name: "_mark_unnamed", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANIMAL_NOUNS, rt::import_from(crate::knowledge::pets::ID, "ANIMAL_NOUNS")?);
    rt::gset(n::G_thanks_note, rt::import_from(crate::knowledge::wording::ID, "thanks_note")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 123).clone());
    rt::gset(n::G__apology, rt::def(&SIG__apology, vec![], self::_apology));
    rt::gset(n::G__fewer, rt::def(&SIG__fewer, vec![], self::_fewer));
    rt::gset(n::G__FIGURES, rt::k(K + 124).clone());
    rt::gset(n::G__figure_of_speech, rt::def(&SIG__figure_of_speech, vec![], self::_figure_of_speech));
    rt::gset(n::G__RING_OR_WRITE, rt::k(K + 125).clone());
    rt::gset(n::G_DASH_LOOKS, rt::k(K + 126).clone());
    rt::gset(n::G_A_DASH_OF_SOMETHING, rt::pattern(rt::k(K + 127 /* \\bdash(?:es)? of\\b */), &V::Int(2))?);
    rt::gset(n::G__dash_is_the_mark, rt::def(&SIG__dash_is_the_mark, vec![], self::_dash_is_the_mark));
    rt::gset(n::G__dash_or_hyphen, rt::def(&SIG__dash_or_hyphen, vec![], self::_dash_or_hyphen));
    rt::gset(n::G__comma_rules, rt::def(&SIG__comma_rules, vec![], self::_comma_rules));
    rt::gset(n::G__end_mark, rt::def(&SIG__end_mark, vec![], self::_end_mark));
    rt::gset(n::G__speak_clearly, rt::def(&SIG__speak_clearly, vec![], self::_speak_clearly));
    rt::gset(n::G__mentions, rt::def(&SIG__mentions, vec![], self::_mentions));
    rt::gset(n::G_WORD_GLOSSES, rt::k(K + 128).clone());
    rt::gset(n::G_EVERYDAY_WORDS, rt::k(K + 129).clone());
    rt::gset(n::G__A_MEANING_IS_ASKED, rt::pattern(rt::k(K + 130), &V::Int(2))?);
    rt::gset(n::G__WHAT_IS, rt::k(K + 131).clone());
    rt::gset(n::G__FILLER, rt::b(B::frozenset, &[rt::k(K + 132).clone()], &[])?);
    rt::gset(n::G__asks_what_a_word_means, rt::def(&SIG__asks_what_a_word_means, vec![], self::_asks_what_a_word_means));
    rt::gset(n::G__same_word, rt::def(&SIG__same_word, vec![], self::_same_word));
    rt::gset(n::G__word_meaning, rt::def(&SIG__word_meaning, vec![V::Undef, V::Undef, V::tuple(vec![rt::g_checked(n::G_WORD_GLOSSES, "WORD_GLOSSES")?, rt::g_checked(n::G_EVERYDAY_WORDS, "EVERYDAY_WORDS")?])], self::_word_meaning));
    rt::gset(n::G_ASK_FOR_THE_WORD, rt::k(K + 133).clone());
    rt::gset(n::G__an_everyday_word, rt::def(&SIG__an_everyday_word, vec![], self::_an_everyday_word));
    rt::gset(n::G__paragraph, rt::def(&SIG__paragraph, vec![], self::_paragraph));
    rt::gset(n::G__EXT_WORDS, rt::k(K + 134).clone());
    rt::gset(n::G__EXT_SUBJECTS, rt::k(K + 135).clone());
    rt::gset(n::G__EXT_ILL, rt::k(K + 136).clone());
    rt::gset(n::G__EXT_LATE, rt::pattern(rt::k(K + 137 /* \\blate\\b */), &V::Int(0))?);
    rt::gset(n::G__EXT_LATE_WORK, rt::k(K + 138).clone());
    rt::gset(n::G__late_names_the_work, rt::def(&SIG__late_names_the_work, vec![], self::_late_names_the_work));
    rt::gset(n::G__a_deadline_extension, rt::def(&SIG__a_deadline_extension, vec![], self::_a_deadline_extension));
    rt::gset(n::G__NOT_MATHS_BRACKETS, rt::pattern(rt::k(K + 139), &V::Int(0))?);
    rt::gset(n::G__NOT_A_PUNCTUATION_BRACKET, rt::pattern(rt::k(K + 140), &V::Int(0))?);
    rt::gset(n::G__BUYING_BRACKETS, rt::pattern(rt::k(K + 141), &V::Int(0))?);
    rt::gset(n::G__WRITING_BRACKETS, rt::pattern(rt::k(K + 142), &V::Int(0))?);
    rt::gset(n::G__brackets_are_punctuation, rt::def(&SIG__brackets_are_punctuation, vec![], self::_brackets_are_punctuation));
    rt::gset(n::G__ellipsis_reply, rt::def(&SIG__ellipsis_reply, vec![], self::_ellipsis_reply));
    rt::gset(n::G__speech_marks_reply, rt::def(&SIG__speech_marks_reply, vec![], self::_speech_marks_reply));
    rt::gset(n::G__list_reply, rt::def(&SIG__list_reply, vec![], self::_list_reply));
    rt::gset(n::G__PLUSES_REPLY, rt::k(K + 143).clone());
    rt::gset(n::G__PLUS_FORMS, rt::k(K + 144).clone());
    rt::gset(n::G__offers_two_of_the_family, rt::def(&SIG__offers_two_of_the_family, vec![], self::_offers_two_of_the_family));
    rt::gset(n::G__asks_which_of_the_two, rt::def(&SIG__asks_which_of_the_two, vec![], self::_asks_which_of_the_two));
    rt::gset(n::G__THE_TWO_FIGURES, rt::k(K + 145).clone());
    rt::gset(n::G__the_figure_that_was_named, rt::def(&SIG__the_figure_that_was_named, vec![], self::_the_figure_that_was_named));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i250: Vec<V> = Vec::new();
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 146 /* affect-effect */).clone(), rt::k(K + 147).clone(), rt::k(K + 148).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 149 /* its-its */).clone(), rt::k(K + 150).clone(), rt::k(K + 151).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 152 /* your-youre */).clone(), rt::k(K + 153).clone(), rt::k(K + 154).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 155 /* their-there */).clone(), rt::k(K + 156).clone(), rt::k(K + 157).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 158 /* fewer-less */).clone(), rt::k(K + 159).clone(), rt::g(n::G__fewer), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 160 /* lose-loose */).clone(), rt::k(K + 161).clone(), rt::k(K + 162).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 163 /* then-than */).clone(), rt::k(K + 164).clone(), rt::k(K + 165).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 166 /* could-of */).clone(), rt::k(K + 167).clone(), rt::k(K + 168).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 169 /* practice-practise */).clone(), rt::k(K + 170).clone(), rt::k(K + 171).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 172 /* who-whom */).clone(), rt::k(K + 173).clone(), rt::k(K + 174).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 175 /* complement-compliment */).clone(), rt::k(K + 176).clone(), rt::k(K + 177).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 178 /* amount-number */).clone(), rt::k(K + 179).clone(), rt::k(K + 180).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 181 /* ie-eg */).clone(), rt::k(K + 182).clone(), rt::k(K + 183).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 184 /* alot-a-lot */).clone(), rt::k(K + 185).clone(), rt::k(K + 186).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 187 /* to-too */).clone(), rt::k(K + 188).clone(), rt::k(K + 189).clone(), rt::k(K + 190).clone(), V::Int(0), rt::k(K + 191).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 192 /* quiet-quite */).clone(), rt::k(K + 193).clone(), rt::k(K + 194).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 195).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 196 /* apart-a-part */).clone(), rt::k(K + 197).clone(), rt::k(K + 198).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 199).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 200 /* everyday-every-day */).clone(), rt::k(K + 201).clone(), rt::k(K + 202).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 203).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 204 /* anyway-any-way */).clone(), rt::k(K + 205).clone(), rt::k(K + 206).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 207).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 208 /* onto-on-to */).clone(), rt::k(K + 209).clone(), rt::k(K + 210).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 211).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 212 /* altogether-all-together */).clone(), rt::k(K + 213).clone(), rt::k(K + 214).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 215).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 216 /* desert-dessert */).clone(), rt::k(K + 217).clone(), rt::k(K + 218).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 219 /* stationery-stationary */).clone(), rt::k(K + 220).clone(), rt::k(K + 221).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 222 /* principal-principle */).clone(), rt::k(K + 223).clone(), rt::k(K + 224).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 225 /* passed-past */).clone(), rt::k(K + 226).clone(), rt::k(K + 227).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 228 /* whose-whos */).clone(), rt::k(K + 229).clone(), rt::k(K + 230).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 231 /* me-or-i */).clone(), rt::k(K + 232).clone(), rt::k(K + 233).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 234 /* advice-advise */).clone(), rt::k(K + 235).clone(), rt::k(K + 236).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 237 /* could-care-less */).clone(), rt::k(K + 238).clone(), rt::k(K + 239).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 240 /* capital-letters */).clone(), rt::k(K + 241).clone(), rt::k(K + 242).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 243 /* spell-definitely */).clone(), rt::k(K + 244).clone(), rt::k(K + 245).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 246 /* spell-necessary */).clone(), rt::k(K + 247).clone(), rt::k(K + 248).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 249 /* spell-accommodation */).clone(), rt::k(K + 250).clone(), rt::k(K + 251).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 252 /* spell-separate */).clone(), rt::k(K + 253).clone(), rt::k(K + 254).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 255 /* spell-receive */).clone(), rt::k(K + 256).clone(), rt::k(K + 257).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 258 /* spell-embarrass */).clone(), rt::k(K + 259).clone(), rt::k(K + 260).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 261 /* spell-rhythm */).clone(), rt::k(K + 262).clone(), rt::k(K + 263).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 264 /* spell-restaurant */).clone(), rt::k(K + 265).clone(), rt::k(K + 266).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 267 /* spell-uk-us */).clone(), rt::k(K + 268).clone(), rt::k(K + 269).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 270 /* spell-check */).clone(), rt::k(K + 271).clone(), rt::k(K + 272).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 273 /* apostrophes-plural */).clone(), rt::k(K + 274).clone(), rt::k(K + 275).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 276 /* apostrophe-after-s */).clone(), rt::k(K + 277).clone(), rt::k(K + 278).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 279 /* semicolon */).clone(), rt::k(K + 280).clone(), rt::k(K + 281).clone(), rt::k(K + 282).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 283 /* i-before-e */).clone(), rt::k(K + 284).clone(), rt::k(K + 285).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 286 /* comma-splice */).clone(), rt::k(K + 287).clone(), rt::k(K + 288).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 289 /* ellipsis */).clone(), rt::k(K + 290).clone(), rt::g(n::G__ellipsis_reply), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 291 /* brackets-punctuation */).clone(), rt::k(K + 292).clone(), rt::k(K + 293).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__brackets_are_punctuation), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 294 /* speech-marks */).clone(), rt::k(K + 295).clone(), rt::g(n::G__speech_marks_reply), rt::k(K + 296).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 297 /* list-punctuation */).clone(), rt::k(K + 298).clone(), rt::g(n::G__list_reply), rt::k(K + 299).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 300 /* dash-hyphen */).clone(), rt::k(K + 301).clone(), rt::g(n::G__dash_or_hyphen), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__dash_is_the_mark), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 302 /* cancel-plans-politely */).clone(), rt::k(K + 303).clone(), rt::k(K + 304).clone(), rt::k(K + 305).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 306 /* decline-invitation */).clone(), rt::k(K + 307).clone(), rt::k(K + 308).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 309 /* rsvp-invitation */).clone(), rt::k(K + 310).clone(), rt::k(K + 311).clone(), rt::k(K + 312).clone(), V::Int(0), rt::k(K + 313).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 314 /* word-an-invitation */).clone(), rt::k(K + 315).clone(), rt::k(K + 316).clone(), rt::k(K + 317).clone(), V::Int(1), rt::k(K + 318).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 319 /* plus-one */).clone(), rt::k(K + 320).clone(), rt::k(K + 321).clone(), rt::k(K + 322).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 323 /* when-to-send-invitations */).clone(), rt::k(K + 324).clone(), rt::k(K + 325).clone(), rt::k(K + 326).clone(), V::Int(1), rt::k(K + 327).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 328 /* deadline-extension */).clone(), V::tuple(vec![rt::g_checked(n::G__EXT_WORDS, "_EXT_WORDS")?, rt::add(&rt::add(rt::k(K + 329), &rt::g_checked(n::G__EXT_SUBJECTS, "_EXT_SUBJECTS")?)?, rt::k(K + 330))?]), rt::g(n::G__a_deadline_extension), rt::k(K + 331).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__late_names_the_work), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 332 /* condolence-message */).clone(), rt::k(K + 333).clone(), rt::k(K + 334).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 335 /* ring-or-write */).clone(), V::tuple(vec![rt::g_checked(n::G__RING_OR_WRITE, "_RING_OR_WRITE")?, rt::k(K + 336).clone(), rt::k(K + 337).clone()]), rt::k(K + 338).clone(), rt::k(K + 339).clone(), V::Int(0), V::tuple(vec![rt::g_checked(n::G__RING_OR_WRITE, "_RING_OR_WRITE")?]), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 340 /* write-a-letter */).clone(), rt::k(K + 341).clone(), rt::k(K + 342).clone(), rt::k(K + 343).clone(), V::Int(0), rt::k(K + 344).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 345 /* formal-letter */).clone(), rt::k(K + 346).clone(), rt::k(K + 347).clone(), rt::k(K + 348).clone(), V::Int(3), rt::k(K + 349).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 350 /* complaint-letter */).clone(), rt::k(K + 351).clone(), rt::k(K + 352).clone(), rt::k(K + 353).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 354 /* love-letter */).clone(), rt::k(K + 355).clone(), rt::k(K + 356).clone(), rt::k(K + 357).clone(), V::Int(0), rt::k(K + 358).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 359 /* apology-fits-the-person */).clone(), rt::k(K + 360).clone(), rt::g(n::G__apology), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 361 /* chase-payment */).clone(), rt::k(K + 362).clone(), rt::k(K + 363).clone(), rt::k(K + 364).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 365 /* emojis-at-work */).clone(), rt::k(K + 366).clone(), rt::k(K + 367).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 368 /* clear-writing */).clone(), rt::k(K + 369).clone(), rt::k(K + 370).clone(), rt::k(K + 371).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 372 /* writing-improve */).clone(), rt::k(K + 373).clone(), rt::k(K + 374).clone(), rt::k(K + 375).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 376 /* email-subject */).clone(), rt::k(K + 377).clone(), rt::k(K + 378).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 379 /* proofread */).clone(), rt::k(K + 380).clone(), rt::k(K + 381).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 382 /* thank-you-note */).clone(), rt::k(K + 383).clone(), rt::g(crate::knowledge::wording::n::G_thanks_note), rt::k(K + 384).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 385 /* give-feedback */).clone(), rt::k(K + 386).clone(), rt::k(K + 387).clone(), rt::k(K + 388).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 389 /* disagree-kindly */).clone(), rt::k(K + 390).clone(), rt::k(K + 391).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 392 /* bad-news-email */).clone(), rt::k(K + 393).clone(), rt::k(K + 394).clone(), rt::k(K + 395).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 396 /* congratulations-message */).clone(), rt::k(K + 397).clone(), rt::k(K + 398).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 399 /* metaphor-simile */).clone(), rt::k(K + 400).clone(), rt::g(n::G__the_figure_that_was_named), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 401 /* figure-of-speech */).clone(), rt::k(K + 402).clone(), rt::g(n::G__figure_of_speech), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 403 /* word-meaning */).clone(), V::tuple(vec![rt::k(K + 404).clone(), rt::b(B::tuple, &[rt::g_checked(n::G_WORD_GLOSSES, "WORD_GLOSSES")?], &[])?]), rt::g(n::G__word_meaning), rt::k(K + 405).clone(), V::Int(0), rt::k(K + 406).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 407 /* everyday-word-meaning */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_EVERYDAY_WORDS, "EVERYDAY_WORDS")?], &[])?, rt::b(B::tuple, &[rt::g_checked(n::G_EVERYDAY_WORDS, "EVERYDAY_WORDS")?], &[])?, rt::k(K + 408).clone()]), rt::g(n::G__an_everyday_word), rt::k(K + 409).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_what_a_word_means), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 410 /* active-passive */).clone(), rt::k(K + 411).clone(), rt::k(K + 412).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 413 /* colon-use */).clone(), rt::k(K + 414).clone(), rt::k(K + 415).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 416 /* comma-before-but */).clone(), rt::k(K + 417).clone(), rt::k(K + 418).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 419 /* start-with-and */).clone(), rt::k(K + 420).clone(), rt::k(K + 421).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 422).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 423 /* apostrophe-contractions */).clone(), rt::k(K + 424).clone(), rt::k(K + 425).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 426).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 427 /* am-pm */).clone(), rt::k(K + 428).clone(), rt::k(K + 429).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 430 /* alright-all-right */).clone(), rt::k(K + 431).clone(), rt::k(K + 432).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 433).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 434 /* titles-italics */).clone(), rt::k(K + 435).clone(), rt::k(K + 436).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 437).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 438 /* numbers-in-writing */).clone(), rt::k(K + 439).clone(), rt::k(K + 440).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 441).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 442 /* seasons-capitals */).clone(), rt::k(K + 443).clone(), rt::k(K + 444).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 445).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 446 /* contractions-essay */).clone(), rt::k(K + 447).clone(), rt::k(K + 448).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 449).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 450 /* rhetorical-question */).clone(), rt::k(K + 451).clone(), rt::k(K + 452).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 453 /* oxymoron */).clone(), rt::k(K + 454).clone(), rt::k(K + 455).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 456 /* synonym */).clone(), rt::k(K + 457).clone(), rt::k(K + 458).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 459 /* spaces-after-full-stop */).clone(), rt::k(K + 460).clone(), rt::k(K + 461).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 462 /* formal-date */).clone(), rt::k(K + 463).clone(), rt::k(K + 464).clone(), rt::k(K + 465).clone(), V::Int(2), rt::k(K + 466).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 467 /* homophone */).clone(), rt::k(K + 468).clone(), rt::k(K + 469).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 470 /* grey-gray */).clone(), rt::k(K + 471).clone(), rt::k(K + 472).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 473).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 474 /* comma-before-and */).clone(), rt::k(K + 475).clone(), rt::k(K + 476).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 477 /* oxford-comma */).clone(), rt::k(K + 478).clone(), rt::k(K + 479).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 480 /* comma-rules */).clone(), rt::k(K + 481).clone(), rt::g(n::G__comma_rules), rt::k(K + 482).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 483 /* sentence-end */).clone(), rt::k(K + 484).clone(), rt::g(n::G__end_mark), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 485 /* speak-clearly */).clone(), rt::k(K + 486).clone(), rt::g(n::G__speak_clearly), rt::k(K + 487).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 488 /* plural-octopus */).clone(), rt::k(K + 489).clone(), rt::g_checked(n::G__PLUSES_REPLY, "_PLUSES_REPLY")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 490 /* which-plural-of-a-us-word */).clone(), V::tuple(vec![rt::g_checked(n::G__PLUS_FORMS, "_PLUS_FORMS")?]), rt::g_checked(n::G__PLUSES_REPLY, "_PLUSES_REPLY")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_which_of_the_two), V::tuple(vec![rt::g(n::G__offers_two_of_the_family)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 491 /* leaving-group-chat */).clone(), rt::k(K + 492).clone(), rt::k(K + 493).clone(), rt::k(K + 494).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 495 /* word-start-email */).clone(), rt::k(K + 496).clone(), rt::k(K + 497).clone(), rt::k(K + 498).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 499 /* letter-salutation */).clone(), rt::k(K + 500).clone(), rt::k(K + 501).clone(), rt::k(K + 502).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 503 /* envelope-addressing */).clone(), rt::k(K + 504).clone(), rt::k(K + 505).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 506 /* paragraph-length */).clone(), rt::k(K + 507).clone(), rt::g(n::G__paragraph), rt::k(K + 508).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 509 /* write-a-poem */).clone(), rt::k(K + 510).clone(), rt::k(K + 511).clone(), rt::k(K + 512).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 513 /* write-dialogue */).clone(), rt::k(K + 514).clone(), rt::k(K + 515).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 516 /* use-a-thesaurus */).clone(), rt::k(K + 517).clone(), rt::k(K + 518).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 519 /* use-a-dictionary */).clone(), rt::k(K + 520).clone(), rt::k(K + 521).clone(), rt::k(K + 522).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 523 /* repeating-yourself */).clone(), rt::k(K + 524).clone(), rt::k(K + 525).clone(), rt::k(K + 526).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 527 /* word-sign-off */).clone(), rt::k(K + 528).clone(), rt::k(K + 529).clone(), rt::k(K + 530).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i250.push(crate::knowledge::lookup::entry(&[rt::k(K + 531 /* word-close-a-letter */).clone(), rt::k(K + 532).clone(), rt::k(K + 529).clone(), rt::k(K + 533).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i250 }));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_WORD_SETS, rt::k(K + 534).clone());
    rt::gset(n::G__SYNONYM_ASK, rt::k(K + 535).clone());
    rt::gset(n::G__ASK_SPANS, V::tuple({ let mut l251: Vec<V> = Vec::new();
    for x252 in rt::iter(&rt::g_checked(n::G__SYNONYM_ASK, "_SYNONYM_ASK")?)? {
    let v_one = x252;
    l251.push(rt::b(B::tuple, &[rt::split(&v_one)?], &[])?);
    }
l251 }));
    rt::gset(n::G__CONNECTORS, rt::k(K + 536).clone());
    rt::gset(n::G__PADDING, rt::b(B::frozenset, &[rt::k(K + 537).clone()], &[])?);
    rt::gset(n::G__PHRASE_KEYS, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::generator({ let mut l253: Vec<V> = Vec::new();
    for x254 in rt::iter(&rt::g_checked(n::G_WORD_SETS, "WORD_SETS")?)? {
    let v_one = x254;
    if !rt::contains(&v_one, rt::k(K + 0 /*   */))? { continue; }
    l253.push(v_one.clone());
    }
l253 })], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    Ok(rt::neg(&V::int(rt::len(&rt::split(&v_one)?)?))?)
}) })])?], &[])?);
    rt::gset(n::G__span_after_ask, rt::def(&SIG__span_after_ask, vec![], self::_span_after_ask));
    rt::gset(n::G__synonyms, rt::def(&SIG__synonyms, vec![], self::_synonyms));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 538 /* word-synonyms */).clone(), V::tuple(vec![rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_WORD_SETS, "WORD_SETS")?], &[])?, rt::k(K + 539))?, rt::g_checked(n::G__SYNONYM_ASK, "_SYNONYM_ASK")?]), rt::g(n::G__synonyms), rt::k(K + 540).clone(), V::Int(0), rt::g_checked(n::G__SYNONYM_ASK, "_SYNONYM_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__PLURAL_GROUPS, rt::k(K + 541).clone());
    rt::gset(n::G__UNCOUNTABLE, rt::const_set(rt::k(K + 542), true));
    rt::gset(n::G__PLAIN_NOUNS, rt::split(rt::k(K + 543))?);
    rt::gset(n::G__plain_plurals, rt::def(&SIG__plain_plurals, vec![], self::_plain_plurals));
    rt::gset(n::G__PLURAL_GROUPS, rt::add(&rt::g_checked(n::G__PLURAL_GROUPS, "_PLURAL_GROUPS")?, &V::tuple(vec![V::tuple(vec![rt::k(K + 544).clone(), self::_plain_plurals(&[])?])]))?);
    rt::gset(n::G__plurals_by_word, rt::def(&SIG__plurals_by_word, vec![], self::_plurals_by_word));
    rt::gset(n::G_PLURALS, self::_plurals_by_word(&[])?);
    rt::gset(n::G_PLURAL_SINGULARS, { let mut d255 = rt::Dict::default();
    for x256 in rt::iter(&rt::method(&rt::g_checked(n::G_PLURALS, "PLURALS")?, "items", &[], &[])?)? {
    let u257 = rt::unpack(&x256, 2)?;
    let v_one = u257[0].clone();
    let u258 = rt::unpack(&u257[1], 2)?;
    let v_more = u258[0].clone();
    let v__pattern = u258[1].clone();
    if !!rt::eq(&v_more, &v_one) { continue; }
    let (a255, b255) = (v_more.clone(), v_one.clone());
    rt::dict_put(&mut d255, a255, b255)?;
    }
V::dict(d255) });
    rt::gset(n::G__PLURAL_ASK, rt::k(K + 545).clone());
    rt::gset(n::G__PLURAL_ASK_FRAME, rt::k(K + 546).clone());
    rt::gset(n::G__PLURAL_GENERAL, rt::k(K + 547).clone());
    rt::gset(n::G__PLURAL_RULE, rt::k(K + 548).clone());
    rt::gset(n::G__the_words_of, rt::def(&SIG__the_words_of, vec![], self::_the_words_of));
    rt::gset(n::G__names_a_word_to_change, rt::def(&SIG__names_a_word_to_change, vec![], self::_names_a_word_to_change));
    rt::gset(n::G__PLURAL_RULE_SENTENCE, rt::k(K + 549).clone());
    rt::gset(n::G__PLURAL_LATIN_TWIN, rt::k(K + 550).clone());
    rt::gset(n::G__PLURAL_OES, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 551), true)], &[])?);
    rt::gset(n::G__PLURAL_SAME_WORD, rt::const_set(rt::k(K + 552), true));
    rt::gset(n::G__PLURAL_NO_COUNT, rt::k(K + 553).clone());
    rt::gset(n::G__PLURAL_NONE_SENTENCE, rt::k(K + 554).clone());
    rt::gset(n::G__PLURAL_NOT_A_NOUN_AT_ALL, rt::const_set(rt::k(K + 555), true));
    rt::gset(n::G__PLURAL_US_SENTENCE, rt::k(K + 556).clone());
    rt::gset(n::G__PLURAL_NOT_THE_NOUN, rt::const_set(rt::k(K + 557), true));
    let mut y259 = rt::g_checked(n::G__PLURAL_NOT_THE_NOUN, "_PLURAL_NOT_THE_NOUN")?;
    let z259 = rt::bit_or(&rt::b(B::set, &[rt::g_checked(n::G__PLURAL_ASK, "_PLURAL_ASK")?], &[])?, &rt::b(B::set, &[rt::g_checked(n::G__PLURAL_ASK_FRAME, "_PLURAL_ASK_FRAME")?], &[])?)?;
    rt::ior(&mut y259, &z259)?;
    rt::gset(n::G__PLURAL_NOT_THE_NOUN, y259);
    rt::gset(n::G__the_words_the_ask_names, rt::def(&SIG__the_words_the_ask_names, vec![], self::_the_words_the_ask_names));
    rt::gset(n::G__the_plural_by_its_ending, rt::def(&SIG__the_plural_by_its_ending, vec![], self::_the_plural_by_its_ending));
    rt::gset(n::G__plural_of, rt::def(&SIG__plural_of, vec![], self::_plural_of));
    rt::gset(n::G_IRREGULAR_VERBS, rt::k(K + 558).clone());
    rt::gset(n::G__PAST_ASK, rt::k(K + 559).clone());
    rt::gset(n::G__VOWELS, rt::k(K + 75 /* aeiou */).clone());
    rt::gset(n::G__DOUBLED_L, rt::const_set(rt::k(K + 560), true));
    rt::gset(n::G__line_text, rt::def(&SIG__line_text, vec![], self::_line_text));
    rt::gset(n::G__regular_form, rt::def(&SIG__regular_form, vec![], self::_regular_form));
    rt::gset(n::G__irregular_past, rt::def(&SIG__irregular_past, vec![], self::_irregular_past));
    rt::gset(n::G__PAST_OF, rt::pattern(rt::k(K + 561), &V::Int(0))?);
    rt::gset(n::G__names_a_past_table_verb, rt::def(&SIG__names_a_past_table_verb, vec![], self::_names_a_past_table_verb));
    rt::gset(n::G__names_a_past_verb, rt::def(&SIG__names_a_past_verb, vec![], self::_names_a_past_verb));
    rt::gset(n::G__TWO_VERBS, rt::k(K + 562).clone());
    rt::gset(n::G__regular_past, rt::def(&SIG__regular_past, vec![], self::_regular_past));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 563 /* regular-past */).clone(), V::tuple(vec![rt::g_checked(n::G__PAST_ASK, "_PAST_ASK")?, rt::g_checked(n::G__PAST_ASK, "_PAST_ASK")?]), rt::g(n::G__regular_past), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__names_a_past_verb), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 564 /* irregular-past */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_IRREGULAR_VERBS, "IRREGULAR_VERBS")?], &[])?, rt::g_checked(n::G__PAST_ASK, "_PAST_ASK")?]), rt::g(n::G__irregular_past), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__names_a_past_table_verb), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 565 /* plural-word */).clone(), V::tuple(vec![rt::g_checked(n::G__PLURAL_ASK, "_PLURAL_ASK")?, rt::g_checked(n::G__PLURAL_ASK_FRAME, "_PLURAL_ASK_FRAME")?]), rt::g(n::G__plural_of), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__names_a_word_to_change), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_GRAMMAR_TERMS, rt::k(K + 566).clone());
    rt::gset(n::G__GRAMMAR_WORDS, rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_GRAMMAR_TERMS, "GRAMMAR_TERMS")?], &[])?, rt::k(K + 567))?);
    rt::gset(n::G__GRAMMAR_ASK, rt::k(K + 568).clone());
    rt::gset(n::G__grammar_term, rt::def(&SIG__grammar_term, vec![], self::_grammar_term));
    rt::gset(n::G__SOMEBODY_FORGETTING, rt::pattern(rt::k(K + 569), &V::Int(0))?);
    rt::gset(n::G__nobody_in_the_line_is_forgetting, rt::def(&SIG__nobody_in_the_line_is_forgetting, vec![], self::_nobody_in_the_line_is_forgetting));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 570 /* grammar-term */).clone(), V::tuple(vec![rt::g_checked(n::G__GRAMMAR_WORDS, "_GRAMMAR_WORDS")?, rt::g_checked(n::G__GRAMMAR_ASK, "_GRAMMAR_ASK")?]), rt::g(n::G__grammar_term), rt::k(K + 571).clone(), V::Int(0), rt::g_checked(n::G__GRAMMAR_ASK, "_GRAMMAR_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__nobody_in_the_line_is_forgetting), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__POEM_FORMS, rt::k(K + 572).clone());
    rt::gset(n::G__POEM_ASK, rt::k(K + 573).clone());
    rt::gset(n::G__poem_form, rt::def(&SIG__poem_form, vec![], self::_poem_form));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 574 /* poem-form */).clone(), V::tuple(vec![V::tuple({ let mut l260: Vec<V> = Vec::new();
    for x261 in rt::iter(&rt::g_checked(n::G__POEM_FORMS, "_POEM_FORMS")?)? {
    let u262 = rt::unpack(&x261, 2)?;
    let v_words = u262[0].clone();
    let v__ = u262[1].clone();
    for x263 in rt::iter(&v_words)? {
    let v_word = x263;
    l260.push(v_word.clone());
    }
    }
l260 }), rt::g_checked(n::G__POEM_ASK, "_POEM_ASK")?]), rt::g(n::G__poem_form), rt::k(K + 575).clone(), V::Int(0), rt::g_checked(n::G__POEM_ASK, "_POEM_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 576 /* book-review */).clone(), rt::k(K + 577).clone(), rt::k(K + 578).clone(), rt::k(K + 579).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__write_an_email, rt::def(&SIG__write_an_email, vec![], self::_write_an_email));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 580 /* write-an-email */).clone(), rt::k(K + 581).clone(), rt::g(n::G__write_an_email), rt::k(K + 582).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_PERSONAL_NEWS, rt::k(K + 583).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 584 /* write-a-text */).clone(), rt::k(K + 585).clone(), rt::k(K + 586).clone(), rt::add(rt::k(K + 587), &rt::g_checked(n::G_PERSONAL_NEWS, "PERSONAL_NEWS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 588 /* book-blurb */).clone(), rt::k(K + 589).clone(), rt::k(K + 590).clone(), rt::k(K + 591).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 592 /* write-an-obituary */).clone(), rt::k(K + 593).clone(), rt::k(K + 594).clone(), rt::k(K + 595).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__VERSE_INSTANCE_LEAD, rt::pattern(rt::k(K + 596), &V::Int(0))?);
    rt::gset(n::G__VERSE_METHOD_WORDS, rt::b(B::frozenset, &[rt::k(K + 597).clone()], &[])?);
    rt::gset(n::G__asks_for_the_verse, rt::def(&SIG__asks_for_the_verse, vec![], self::_asks_for_the_verse));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 598 /* write-a-limerick */).clone(), rt::k(K + 599).clone(), rt::k(K + 600).clone(), rt::k(K + 601).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_asks_for_the_verse(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 602 /* write-a-sonnet */).clone(), rt::k(K + 603).clone(), rt::k(K + 604).clone(), rt::k(K + 605).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 606 /* word-parts */).clone(), rt::k(K + 607).clone(), rt::k(K + 608).clone(), rt::k(K + 609).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 610 /* write-a-diary */).clone(), rt::k(K + 611).clone(), rt::k(K + 612).clone(), rt::k(K + 613).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 614 /* write-a-toast-few-words */).clone(), rt::k(K + 615).clone(), rt::k(K + 616).clone(), rt::add(rt::k(K + 617), &rt::g_checked(n::G_ANIMAL_NOUNS, "ANIMAL_NOUNS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 618 /* book-summary */).clone(), rt::k(K + 619).clone(), rt::k(K + 620).clone(), rt::k(K + 621).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__AN_OPENING_QUESTION, rt::pattern(rt::k(K + 622), &V::Int(0))?);
    rt::gset(n::G__AN_OPENING_IS_WRITTEN, rt::pattern(rt::k(K + 623), &V::Int(0))?);
    rt::gset(n::G__an_opening_is_written_not_asked, rt::def(&SIG__an_opening_is_written_not_asked, vec![], self::_an_opening_is_written_not_asked));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 624 /* story-first-line */).clone(), rt::k(K + 625).clone(), rt::k(K + 626).clone(), rt::add(rt::k(K + 627), &rt::g_checked(n::G_PERSONAL_NEWS, "PERSONAL_NEWS")?)?, V::Int(2), rt::k(K + 628).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_opening_is_written_not_asked), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 629 /* describe-a-character */).clone(), rt::k(K + 630).clone(), rt::k(K + 631).clone(), rt::add(rt::k(K + 632), &rt::g_checked(n::G_PERSONAL_NEWS, "PERSONAL_NEWS")?)?, V::Int(1), rt::k(K + 633).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 634 /* write-a-fight-scene */).clone(), rt::k(K + 635).clone(), rt::k(K + 636).clone(), rt::add(rt::k(K + 637), &rt::g_checked(n::G_PERSONAL_NEWS, "PERSONAL_NEWS")?)?, V::Int(1), rt::k(K + 638).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_A_COUNTED_MINUTE, rt::pattern(rt::k(K + 639), &V::Int(0))?);
    rt::gset(n::G_EVERY_MINUTE, rt::pattern(rt::k(K + 640 /* \\b(?:minutes|minute|mins|min)\\b */), &V::Int(0))?);
    rt::gset(n::G__minutes_are_a_length_of_time, rt::def(&SIG__minutes_are_a_length_of_time, vec![], self::_minutes_are_a_length_of_time));
    Ok(())
}

fn init_4() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 641 /* meeting-minutes */).clone(), rt::k(K + 642).clone(), rt::k(K + 643).clone(), rt::add(rt::k(K + 644), &rt::g_checked(n::G_PERSONAL_NEWS, "PERSONAL_NEWS")?)?, V::Int(1), rt::k(K + 645).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__minutes_are_a_length_of_time), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 646 /* write-a-work-report */).clone(), rt::k(K + 647).clone(), rt::k(K + 648).clone(), rt::add(rt::k(K + 649), &rt::g_checked(n::G_PERSONAL_NEWS, "PERSONAL_NEWS")?)?, V::Int(1), rt::k(K + 650).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 651 /* wedding-reading */).clone(), rt::k(K + 652).clone(), rt::k(K + 653).clone(), rt::add(rt::k(K + 654), &rt::g_checked(n::G_PERSONAL_NEWS, "PERSONAL_NEWS")?)?, V::Int(1), rt::k(K + 655).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 656 /* school-speech */).clone(), rt::k(K + 657).clone(), rt::k(K + 658).clone(), rt::add(rt::k(K + 659), &rt::g_checked(n::G_PERSONAL_NEWS, "PERSONAL_NEWS")?)?, V::Int(1), rt::k(K + 650).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__PET_PHOTO, rt::k(K + 660).clone());
    rt::gset(n::G__FOOD_PHOTO, rt::k(K + 661).clone());
    rt::gset(n::G__PLACE_PHOTO, rt::k(K + 662).clone());
    rt::gset(n::G__PHOTO_DETAIL, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G__PET_PHOTO, "_PET_PHOTO")?, rt::k(K + 663).clone()]), V::tuple(vec![rt::g_checked(n::G__FOOD_PHOTO, "_FOOD_PHOTO")?, rt::k(K + 664 /* and it did not last the afternoon */).clone()]), V::tuple(vec![rt::g_checked(n::G__PLACE_PHOTO, "_PLACE_PHOTO")?, rt::k(K + 665 /* and nobody else was awake yet */).clone()])]));
    rt::gset(n::G__PHOTO_DETAIL_PEOPLE, rt::k(K + 666 /* and the hour before anybody started posing */).clone());
    rt::gset(n::G__PHOTO_DETAIL_ANY, rt::k(K + 667 /* and the part of the day nobody photographs */).clone());
    rt::gset(n::G__PEOPLE_PHOTO, rt::k(K + 668).clone());
    rt::gset(n::G__the_photo_of, rt::def(&SIG__the_photo_of, vec![], self::_the_photo_of));
    rt::gset(n::G__the_caption_detail, rt::def(&SIG__the_caption_detail, vec![], self::_the_caption_detail));
    rt::gset(n::G__a_caption, rt::def(&SIG__a_caption, vec![], self::_a_caption));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 669 /* write-a-caption */).clone(), rt::k(K + 670).clone(), rt::g(n::G__a_caption), rt::k(K + 671).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__KIND_ASKS, rt::k(K + 672).clone());
    rt::gset(n::G__KIND_SUBJECTS, rt::k(K + 673).clone());
    rt::gset(n::G__ANIMAL_KIND, rt::k(K + 674).clone());
    rt::gset(n::G__STRANGER_KIND, rt::k(K + 675).clone());
    rt::gset(n::G__BAKE_KIND, rt::k(K + 676).clone());
    rt::gset(n::G__LOOKS_KIND, rt::k(K + 677).clone());
    rt::gset(n::G__PLACE_KIND, rt::k(K + 678).clone());
    rt::gset(n::G__PEOPLE_KIND, rt::k(K + 679).clone());
    rt::gset(n::G__A_KIND_WORD, rt::k(K + 680).clone());
    rt::gset(n::G__who_the_kind_word_is_for, rt::def(&SIG__who_the_kind_word_is_for, vec![], self::_who_the_kind_word_is_for));
    rt::gset(n::G__a_kind_word, rt::def(&SIG__a_kind_word, vec![], self::_a_kind_word));
    rt::gset(n::G__A_MATTER_TO_RAISE, rt::k(K + 681).clone());
    rt::gset(n::G__the_matter_is_worth_praise, rt::def(&SIG__the_matter_is_worth_praise, vec![], self::_the_matter_is_worth_praise));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 682 /* a-kind-word */).clone(), V::tuple(vec![rt::g_checked(n::G__KIND_ASKS, "_KIND_ASKS")?, rt::add(&rt::g_checked(n::G__KIND_SUBJECTS, "_KIND_SUBJECTS")?, rt::k(K + 683))?]), rt::g(n::G__a_kind_word), rt::k(K + 684).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_matter_is_worth_praise), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 685 /* write-a-blog-post */).clone(), rt::k(K + 686).clone(), rt::k(K + 687).clone(), rt::k(K + 688).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 689 /* about-me-page */).clone(), rt::k(K + 690).clone(), rt::k(K + 691).clone(), rt::k(K + 692).clone(), V::Int(1), rt::k(K + 693).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 694 /* write-a-product-review */).clone(), rt::k(K + 695).clone(), rt::k(K + 696).clone(), rt::k(K + 697).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 698 /* public-speaking-nerves */).clone(), rt::k(K + 699).clone(), rt::k(K + 700).clone(), rt::k(K + 701).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__MARK_WORDS, rt::k(K + 702).clone());
    rt::gset(n::G__MARK_ASK, rt::k(K + 703).clone());
    rt::gset(n::G__MARK_BY_LOOK, rt::k(K + 704).clone());
    rt::gset(n::G__mark_unnamed, rt::def(&SIG__mark_unnamed, vec![], self::_mark_unnamed));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 705 /* mark-unnamed */).clone(), V::tuple(vec![rt::g_checked(n::G__MARK_WORDS, "_MARK_WORDS")?, rt::g_checked(n::G__MARK_ASK, "_MARK_ASK")?]), rt::g(n::G__mark_unnamed), rt::k(K + 706).clone(), V::Int(0), rt::g_checked(n::G__MARK_ASK, "_MARK_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    init_4()?;
    Ok(())
}
