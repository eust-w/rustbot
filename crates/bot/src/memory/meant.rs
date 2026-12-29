//! Generated from `bot/memory/meant.py` by tools/py2rs.py.
//!
//! They ask what the bot meant, and the answer is in the line it just gave.
//!
//! "what do you mean by that" is one of the commonest follow-ups in the language, and it was
//! answered with a search hedge ("That's beyond what I know well, sorry - searching for it will turn
//! up better sources"), as if the line the bot had just written had nothing to do with the question.
//! It has everything to do with it: the bot meant the first thing it said, or - when its own line
//! ended on a question - the question it asked.
//!
//! So: a bare "what do you mean", pointed at the sentence the bot meant, with a lead-in that hands
//! the bit over ("Just this: ...").
//!
//! The rule is narrow on purpose:
//! * the line is only that question and nothing else, so "what do you mean about the deposit" - a
//!   question with a thing of its own - never comes here;
//! * there has to be a bot turn in the last turn or two to point at, so an opening "what do you mean
//!   by that" (nothing has been meant yet) keeps the honest hedge;
//! * a hedge is never cited back at itself: where the bot had no answer, the question still gets none;
//! * one sentence of the answer, cut at its first clause boundary, never the paragraph again, and
//!   never the line this rule already gave.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 334;
const K: u32 = 59025;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26633;
    pub const G_pick: u32 = 26634;
    pub const G_again: u32 = 26635;
    pub const G_repeat: u32 = 26636;
    pub const G_topics: u32 = 26637;
    pub const G_quoted: u32 = 26638;
    pub const G_OPENERS: u32 = 26639;
    pub const G_MEAN: u32 = 26640;
    pub const G_ASKS_SOMETHING: u32 = 26641;
    pub const G_REPEAT: u32 = 26642;
    pub const G_REPEAT_LEADS: u32 = 26643;
    pub const G_LEADS: u32 = 26644;
    pub const G_PERSONAL: u32 = 26645;
    pub const G_FOR_MINE: u32 = 26646;
    pub const G_PERSONAL_LEADS: u32 = 26647;
    pub const G_FOLLOW_UP_WORDS: u32 = 26648;
    pub const G_PUT_IT_PLAINER: u32 = 26649;
    pub const G_NOT_LETTERS: u32 = 26650;
    pub const G_TELLS: u32 = 26651;
    pub const G_WHAT_YOU_ARE: u32 = 26652;
    pub const G_ASKING_ABOUT_DOING: u32 = 26653;
    pub const G__asked_plainly: u32 = 26654;
    pub const G_ABOUT_MINE: u32 = 26655;
    pub const G_SOMEONE_ELSE: u32 = 26656;
    pub const G_SOMEONE_LEADS: u32 = 26657;
    pub const G__PERSONAL_HEADS: u32 = 26658;
    pub const G__personal: u32 = 26659;
    pub const G__their_subject: u32 = 26660;
    pub const G__on_the_table: u32 = 26661;
    pub const G__under_the_lead: u32 = 26662;
    pub const G_SENTENCE: u32 = 26663;
    pub const G_RECEIPT: u32 = 26664;
    pub const G_NOTHING_WRITTEN: u32 = 26665;
    pub const G_NO_ANSWER_OF_MINE: u32 = 26666;
    pub const G_SAID_TWICE: u32 = 26667;
    pub const G_CLAUSE: u32 = 26668;
    pub const G_MOST: u32 = 26669;
    pub const G_LEAST: u32 = 26670;
    pub const G_ANSWERED: u32 = 26671;
    pub const G_LOOK_BACK: u32 = 26672;
    pub const G_LOOK_BACK_FAR: u32 = 26673;
    pub const G__sentences: u32 = 26674;
    pub const G_DEFINES: u32 = 26675;
    pub const G__gist: u32 = 26676;
    pub const G_NOT_TO_REPEAT: u32 = 26677;
    pub const G_CONDOLENCE: u32 = 26678;
    pub const G__answers: u32 = 26679;
    pub const G__thick_enough: u32 = 26680;
    pub const G__HERE: u32 = 26681;
    pub const G__framed: u32 = 26682;
    pub const G__a_figure: u32 = 26683;
    pub const G__a_question: u32 = 26684;
    pub const G__worth_handing_over: u32 = 26685;
    pub const G__cite: u32 = 26686;
    pub const G__meant: u32 = 26687;
    pub const G_CONDOLENCE_SENTENCE: u32 = 26688;
    pub const G__after_the_condolence: u32 = 26689;
    pub const G__same_bit: u32 = 26690;
    pub const G__already: u32 = 26691;
    pub const G__carried: u32 = 26692;
    pub const G__applied_to_the_person: u32 = 26693;
    pub const G_answer_for: u32 = 26694;
    pub const G_reads_it: u32 = 26695;
}


/// True when the whole line is a pointer back at the last line or a word for plainer words.
///
/// Read by the words rather than by the shape: no word in the line can name anything, and at
/// least one of them has to ask for the thing in other words. See `FOLLOW_UP_WORDS`.
pub fn _asked_plainly(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::method(&rt::method(&rt::lower(&rt::str(&{ let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 1 /* ’ */).clone(), rt::k(K + 2 /* ' */).clone()], &[])?, "strip", &[rt::k(K + 3 /*  ?.!, */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_LETTERS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), v_said.clone()], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(9))?) {
        return Ok(V::Bool(false));
    }
    if !rt::le(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_FOLLOW_UP_WORDS))? {
        return Ok(V::Bool(false));
    }
    if !rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_PUT_IT_PLAINER))? {
        return Ok(V::Bool(false));
    }
    if ((rt::contains(&v_words, rt::k(K + 5 /* tell */))? || rt::contains(&v_words, rt::k(K + 6 /* telling */))?) && !rt::truthy(&rt::method(&rt::g(n::G_TELLS), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_YOU_ARE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_ASKING_ABOUT_DOING), &rt::index(&v_words, &V::Int(-1))?)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__asked_plainly: rt::Sig = rt::Sig { name: "_asked_plainly", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when this line already hands the answer over as it applies to the person.
pub fn _personal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(rt::method(&rt::strip(&{ let o2 = v_said.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } })?, "startswith", &[rt::g(n::G__PERSONAL_HEADS)], &[])?);
}
static SIG__personal: rt::Sig = rt::Sig { name: "_personal", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The thing a line names for itself in "what does that mean for my pay", or "".
pub fn _their_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_FOR_MINE), "search", &[{ let o3 = v_said.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)?], &[])? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__their_subject: rt::Sig = rt::Sig { name: "_their_subject", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when `noun` is already what the last turn or two is about.
///
/// "so what does that mean for my pay" after a card about an emergency tax code is the same ask
/// as "what does that mean for me": the card is about their pay and the word is in their own
/// line. "what does that mean for my mortgage" after a card about savings rates names a subject
/// nothing has said, so it is a question about that subject and not a follow-up on the bot's own
/// line - and the bot's sentence, handed back as it applies to a mortgage, would be a guess.
/// Read on the words of the last two turns both ways about, so the compound the person used
/// ("payslip" for "pay", "boiler pressure" for "boiler") counts.
pub fn _on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_noun = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_head = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_head = rt::split(&{ let o4 = v_noun.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_head = if rt::truthy(&v_head) { rt::index(&v_head, &V::Int(0))? } else { rt::k(K + 0 /*  */).clone() };
    if (!rt::truthy(&v_head) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    v_said = rt::k(K + 0 /*  */).clone();
    'l7: for x5 in rt::iter(&rt::slice(&{ let o6 = rt::get(&v_memory, rt::k(K + 8 /* turns */))?; if rt::truthy(&o6) { o6 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x5;
        if rt::isa(&v_turn, &[B::dict]) {
            let z8 = rt::rem(rt::k(K + 9 /*  %s %s */), &V::tuple(vec![{ let o9 = rt::get(&v_turn, rt::k(K + 10 /* user */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } }, { let o10 = rt::get(&v_turn, rt::k(K + 11 /* bot */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }]))?;
            rt::iadd(&mut v_said, &z8)?;
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 12 /* \\b%s */), &rt::b(B::re_escape, &[v_head.clone()], &[])?)?, rt::lower(&v_said)?], &[])?)));
}
static SIG__on_the_table: rt::Sig = rt::Sig { name: "_on_the_table", params: &["noun", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer a hand-back is carrying, whichever module wrote the lead-in.
///
/// `_carried` reads the frames of the module that hands short forms back (`again.unframed`); this
/// module's own leads ("I mean this: ...", "For you, that means: ...") are not among them, so a
/// personal ask after one of those found nothing to apply to the person.
pub fn _under_the_lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_head = V::Undef;
    v_text = rt::strip(&{ let o11 = v_said.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } })?;
    'l13: for x12 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G__HERE)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_head = x12;
        if rt::truthy(&rt::method(&rt::lower(&v_text)?, "startswith", &[rt::lower(&v_head)?], &[])?) {
            return Ok(rt::strip(&rt::slice(&v_text, &V::int(rt::len(&v_head)?), &V::None, &V::None)?)?);
        }
    }
    return Ok(self::_carried(&[v_text.clone()])?);
}
static SIG__under_the_lead: rt::Sig = rt::Sig { name: "_under_the_lead", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The sentences of an answer, with a quotation kept in one piece.
///
/// The split cuts at a full stop and a space, and the words an answer hands over to say have
/// full stops of their own: "say this: "I'm not going to do this justice by Friday. Could I have
/// until Tuesday?"" is one sentence to a person and three to the splitter. Read as three, the
/// first of them - half a letter, quote left open - was handed back as the sentence the bot
/// meant, which is what "say that again" after the essay answer printed.
pub fn _sentences(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(crate::memory::quotes::sentences(&[v_said.clone(), rt::g(n::G_SENTENCE)])?);
}
static SIG__sentences: rt::Sig = rt::Sig { name: "_sentences", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The first clause of a sentence: the bit that carries what the bot meant.
///
/// "Most back pain is muscular and settles in two to six weeks, and staying active is what helps
/// most: keep walking..." is about the two to six weeks; handing the whole thing back (and
/// cutting it off with an ellipsis) says less than the gist does.
///
/// The exception is a sentence that says how the news lands and puts the explanation after a
/// colon: what was meant is on the right of it, so "That is good news, and there is nothing to do
/// about it: a clear result means nothing was found" hands over the second half. The test is the
/// same one `_meant` uses - the half on the right has to say what the thing means - so "Grinding
/// means the pads are down to metal: stop driving and get them changed" still keeps the left.
pub fn _gist(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_cut = V::Undef;
    let mut v_after_a_colon = V::Undef;
    let mut v_match = V::Undef;
    let mut v_explained = V::Undef;
    v_sentence = rt::strip(&{ let o14 = v_sentence.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_cut = V::None;
    v_after_a_colon = V::Bool(false);
    'l16: for x15 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE), "finditer", &[v_sentence.clone()], &[])?)? {
        v_match = x15;
        if rt::ge(&rt::method(&v_match, "start", &[], &[])?, &rt::g(n::G_LEAST))? {
            v_cut = rt::method(&v_match, "start", &[], &[])?;
            v_after_a_colon = rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "startswith", &[rt::k(K + 13 /* : */).clone()], &[])?;
            break 'l16;
        }
    }
    if !rt::is_none(&v_cut) {
        v_explained = rt::strip(&rt::method(&rt::slice(&v_sentence, &v_cut, &V::None, &V::None)?, "lstrip", &[rt::k(K + 14 /* :;-  */).clone()], &[])?)?;
        if (rt::truthy(&v_after_a_colon) && rt::ge(&V::int(rt::len(&v_explained)?), &rt::g(n::G_LEAST))? && rt::truthy(&rt::method(&rt::g(n::G_DEFINES), "search", &[v_explained.clone()], &[])?)) {
            v_sentence = rt::add(&rt::method(&rt::slice(&v_explained, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_explained, &V::Int(1), &V::None, &V::None)?)?;
        } else {
            v_sentence = rt::slice(&v_sentence, &V::None, &v_cut, &V::None)?;
        }
    }
    v_sentence = rt::method(&rt::strip(&v_sentence)?, "rstrip", &[rt::k(K + 15 /* ,;:-  */).clone()], &[])?;
    if rt::gt(&V::int(rt::len(&v_sentence)?), &rt::g(n::G_MOST))? {
        v_sentence = rt::method(&rt::index(&rt::method(&rt::slice(&v_sentence, &V::None, &rt::g(n::G_MOST), &V::None)?, "rsplit", &[rt::k(K + 7 /*   */).clone(), V::Int(1)], &[])?, &V::Int(0))?, "rstrip", &[rt::k(K + 15 /* ,;:-  */).clone()], &[])?;
    }
    if (rt::truthy(&v_sentence) && !rt::contains(rt::k(K + 16 /* .!? */), &rt::index(&v_sentence, &V::Int(-1))?)?) {
        let z17 = rt::k(K + 17 /* . */).clone();
        rt::iadd(&mut v_sentence, &z17)?;
    }
    return Ok(v_sentence.clone());
}
static SIG__gist: rt::Sig = rt::Sig { name: "_gist", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The bot's own lines in the last turn or two, newest first, each with the line it answered.
pub fn _answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_back = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_out = V::list(vec![]);
    'l20: for x18 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o19 = rt::get(&v_memory, rt::k(K + 8 /* turns */))?; if rt::truthy(&o19) { o19 } else { V::list(vec![]) } }, &rt::neg(&v_back)?, &V::None, &V::None)?], &[])?)? {
        v_turn = x18;
        if !rt::isa(&v_turn, &[B::dict]) {
            break 'l20;
        }
        v_said = rt::strip(&rt::str(&{ let o21 = rt::get(&v_turn, rt::k(K + 11 /* bot */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if !rt::truthy(&v_said) {
            continue 'l20;
        }
        if rt::contains(&rt::g(n::G_NOT_TO_REPEAT), &rt::str(&{ let o22 = rt::get(&v_turn, rt::k(K + 18 /* module */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 0 /*  */).clone() } }))? {
            break 'l20;
        }
        let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_said.clone(), rt::strip(&rt::str(&{ let o23 = rt::get(&v_turn, rt::k(K + 10 /* user */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 0 /*  */).clone() } }))?])], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__answers: rt::Sig = rt::Sig { name: "_answers", params: &["memory", "back"], positional: 2, vararg: false, kwarg: false };

/// True when the bot's line could be explaining something, rather than saying how the news lands.
///
/// "Ugh, that's annoying." is the right reply to "my rent went up by 200", and it is not an
/// explanation of anything: handing it back as "I said: Ugh, that's annoying." tells a person who
/// asked what the bot meant that they missed something they had in front of them. A line says
/// something in the person's own subject when it is long enough to, or when it takes a word of
/// what they said into it; a short line that shares nothing with their line is a comment on it.
pub fn _thick_enough(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_asked = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_theirs = V::Undef;
    v_words = V::list({ let mut l24: Vec<V> = Vec::new();
    for x25 in rt::iter(&crate::memory::topics::words(&[v_said.clone()])?)? {
    let v_w = x25;
    if !(!rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)? && rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))?) { continue; }
    l24.push(v_w.clone());
    }
l24 });
    if rt::ge(&V::int(rt::len(&v_words)?), &V::Int(5))? {
        return Ok(V::Bool(true));
    }
    v_theirs = V::set({ let mut t26 = rt::Set::default();
    for x27 in rt::iter(&crate::memory::topics::words(&[v_asked.clone()])?)? {
    let v_w = x27;
    if !(!rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)? && rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))?) { continue; }
    let y26 = v_w.clone();
    rt::set_put(&mut t26, y26)?;
    }
t26 });
    return Ok(V::Bool(rt::truthy(&rt::method(&v_theirs, "intersection", &[v_words.clone()], &[])?)));
}
static SIG__thick_enough: rt::Sig = rt::Sig { name: "_thick_enough", params: &["said", "asked"], positional: 2, vararg: false, kwarg: false };

/// True when this line already has a hand-back lead on it, from this module or from repeat.
pub fn _framed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok({ let o29 = crate::memory::repeat::framed(&[v_said.clone()])?; if rt::truthy(&o29) { o29 } else { rt::method(&rt::strip(&{ let o28 = v_said.clone(); if rt::truthy(&o28) { o28 } else { rt::k(K + 0 /*  */).clone() } })?, "startswith", &[rt::g(n::G__HERE)], &[])? } });
}
static SIG__framed: rt::Sig = rt::Sig { name: "_framed", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the line states a figure, which is an answer however short it is.
///
/// "180°C is 356°F." is sixteen characters and it is the whole of the answer to "what is
/// 180c in fahrenheit", but it is under the length a line needs before it counts as an
/// explanation, so a person who said "im confused" or "what?" after it was told "Nothing of mine
/// to go back over yet" - as if the bot had said nothing at all. A comment on how the news lands
/// ("Ugh, that's annoying.") is short in the same way and answers nothing, and the figure is what
/// tells the two apart: a line that gives one has answered something, whatever its length.
pub fn _a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 19 /* \\d */).clone(), rt::str(&{ let o30 = v_said.clone(); if rt::truthy(&o30) { o30 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__a_figure: rt::Sig = rt::Sig { name: "_a_figure", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the sentence the bot would hand over is its own question.
pub fn _a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    return Ok(rt::method(&rt::strip(&rt::str(&{ let o31 = v_sentence.clone(); if rt::truthy(&o31) { o31 } else { rt::k(K + 0 /*  */).clone() } }))?, "endswith", &[rt::k(K + 20 /* ? */).clone()], &[])?);
}
static SIG__a_question: rt::Sig = rt::Sig { name: "_a_question", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// Whether what would come back is an answer rather than a way of saying how the news lands.
///
/// A long line can be a comment with a question after it ("Ugh, that's a lot to carry. What would
/// make today a bit lighter?"). Handing the comment over says the bot explained the subject when
/// all it did was say how the news lands, so the sentence itself has to be an answer: it states a
/// figure, it is the bot's own question (which is what "what do you mean" is asking about), or it
/// says enough in the person's own subject. The whole line still has to hold something - a
/// greeting that only asks "what are we working on?" has nothing to go over.
pub fn _worth_handing_over(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = a[1].clone();
    let mut v_asked = a[2].clone();
    if !(rt::truthy(&self::_thick_enough(&[v_said.clone(), v_asked.clone()])?) || rt::truthy(&self::_a_figure(&[v_said.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o33 = self::_a_figure(&[v_said.clone()])?; if rt::truthy(&o33) { o33 } else { { let o32 = self::_a_question(&[v_sentence.clone()])?; if rt::truthy(&o32) { o32 } else { self::_thick_enough(&[v_sentence.clone(), v_asked.clone()])? } } } });
}
static SIG__worth_handing_over: rt::Sig = rt::Sig { name: "_worth_handing_over", params: &["said", "sentence", "asked"], positional: 3, vararg: false, kwarg: false };

/// The sentence to hand over, or None when there is nothing to cite: the bot's own line was a
/// hedge (so it had no answer), a receipt for the person's line, a comment on how the news lands,
/// or a hand-back that already has a lead on it.
pub fn _cite(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = a[1].clone();
    let mut v_asked = a[2].clone();
    let mut v_memory = a[3].clone();
    if rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_HEDGE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CONDOLENCE), "match", &[v_said.clone()], &[])?) {
        v_said = self::_after_the_condolence(&[v_said.clone()])?;
        if !rt::truthy(&v_said) {
            return Ok(V::None);
        }
        if (rt::truthy(&v_sentence) && !rt::contains(&v_said, &v_sentence)?) {
            v_sentence = self::_meant(&[v_said.clone(), rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 20 /* ? */).clone()], &[])?])?;
        }
    }
    if (rt::lt(&V::int(rt::len(&v_sentence)?), &rt::g(n::G_ANSWERED))? && !rt::truthy(&self::_a_figure(&[v_said.clone()])?) && !rt::truthy(&self::_thick_enough(&[v_said.clone(), v_asked.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_RECEIPT), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_RECEIPT), "search", &[v_sentence.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_framed(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    if rt::contains(&{ let o34 = rt::get(&{ let o36 = v_memory.clone(); if rt::truthy(&o36) { o36 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 21 /* repeated */))?; if rt::truthy(&o34) { o34 } else { V::list(vec![]) } }, &v_said)? {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_worth_handing_over(&[v_said.clone(), v_sentence.clone(), v_asked.clone()])?) {
        return Ok(V::None);
    }
    return Ok(self::_gist(&[v_sentence.clone()])?);
}
static SIG__cite: rt::Sig = rt::Sig { name: "_cite", params: &["said", "sentence", "asked", "memory"], positional: 4, vararg: false, kwarg: false };

/// The sentence the bot meant: its question when its own line ended on one, otherwise the
/// first thing it said that is not a hedge - or, when that first thing only tells the person
/// where to look or what to do, the sentence further on that says what the thing means.
///
/// Which one depends on the ask. "What do you mean" asks what the bot was getting at, and a line
/// that ended on the bot's own question was getting at the answer to that question. "I don't
/// follow" asks for the same content in plainer words, so where the line said something and then
/// asked, the something is what went past them: "Then start with the smallest version of it.
/// What would the first step be?" handed back as the question tells them nothing they did not
/// just read.
pub fn _meant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_asked_what_it_meant = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_first = V::Undef;
    let mut v_sentence = V::Undef;
    v_parts = self::_sentences(&[v_said.clone()])?;
    if !rt::truthy(&v_parts) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 20 /* ? */).clone()], &[])?) && (rt::truthy(&v_asked_what_it_meant) || rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(1)))) {
        return Ok(rt::index(&v_parts, &V::Int(-1))?);
    }
    v_first = rt::k(K + 0 /*  */).clone();
    'l38: for x37 in rt::iter(&v_parts)? {
        v_sentence = x37;
        if (!rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_HEDGE), "search", &[v_sentence.clone()], &[])?) && rt::ge(&V::int(rt::len(&v_sentence)?), &rt::g(n::G_ANSWERED))?) {
            v_first = v_sentence.clone();
            break 'l38;
        }
    }
    if !rt::truthy(&v_first) {
        return Ok(rt::index(&v_parts, &V::Int(0))?);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_DEFINES), "search", &[v_first.clone()], &[])?) {
        'l40: for x39 in rt::iter(&v_parts)? {
            v_sentence = x39;
            if (rt::eq(&v_sentence, &v_first) || rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_HEDGE), "search", &[v_sentence.clone()], &[])?)) {
                continue 'l40;
            }
            if (rt::ge(&V::int(rt::len(&v_sentence)?), &rt::g(n::G_ANSWERED))? && rt::truthy(&rt::method(&rt::g(n::G_DEFINES), "search", &[v_sentence.clone()], &[])?)) {
                return Ok(v_sentence.clone());
            }
        }
    }
    return Ok(v_first.clone());
}
static SIG__meant: rt::Sig = rt::Sig { name: "_meant", params: &["said", "asked_what_it_meant"], positional: 2, vararg: false, kwarg: false };

/// What the bot said after it said how the news lands, or "" when it only said that.
///
/// The condolence is the opener, not the whole line: "Sorry to hear it. Give it a day before
/// deciding anything, then look at what you can control next time." has an answer in it, and a
/// person asking for plainer words wants that bit, without being told the bot explained the
/// subject.
pub fn _after_the_condolence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_cut = V::Undef;
    let mut v_rest = V::Undef;
    v_cut = rt::method(&rt::g(n::G_CONDOLENCE_SENTENCE), "match", &[{ let o41 = v_said.clone(); if rt::truthy(&o41) { o41 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_cut) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_rest = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::slice(&{ let o42 = v_said.clone(); if rt::truthy(&o42) { o42 } else { rt::k(K + 0 /*  */).clone() } }, &rt::method(&v_cut, "end", &[], &[])?, &V::None, &V::None)?)?], &[])?;
    return Ok(v_rest.clone());
}
static SIG__after_the_condolence: rt::Sig = rt::Sig { name: "_after_the_condolence", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether two lines hand over the same bit, even when one is cut shorter than the other:
/// "Most back pain is muscular" and "Most back pain is muscular and settles in two weeks" are
/// the same answer to the same question.
pub fn _same_bit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_lead = V::Undef;
    let mut v_head = V::Undef;
    let mut v_short = V::Undef;
    let mut v_long = V::Undef;
    v_one = rt::lower(&rt::method(&rt::strip(&{ let o43 = v_one.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 0 /*  */).clone() } })?, "rstrip", &[rt::k(K + 22 /* .?!  */).clone()], &[])?)?;
    v_other = rt::lower(&rt::method(&rt::strip(&{ let o44 = v_other.clone(); if rt::truthy(&o44) { o44 } else { rt::k(K + 0 /*  */).clone() } })?, "rstrip", &[rt::k(K + 22 /* .?!  */).clone()], &[])?)?;
    'l46: for x45 in rt::iter(&rt::add(&rt::g(n::G_LEADS), &rt::g(n::G_REPEAT_LEADS))?)? {
        v_lead = x45;
        v_head = rt::lower(&rt::index(&rt::method(&v_lead, "split", &[rt::k(K + 23 /* { */).clone()], &[])?, &V::Int(0))?)?;
        if rt::truthy(&rt::method(&v_other, "startswith", &[v_head.clone()], &[])?) {
            v_other = rt::strip(&rt::slice(&v_other, &V::int(rt::len(&v_head)?), &V::None, &V::None)?)?;
        }
    }
    if (!rt::truthy(&v_one) || !rt::truthy(&v_other)) {
        return Ok(V::Bool(false));
    }
    let w47 = if rt::le(&V::int(rt::len(&v_one)?), &V::int(rt::len(&v_other)?))? { V::tuple(vec![v_one.clone(), v_other.clone()]) } else { V::tuple(vec![v_other.clone(), v_one.clone()]) };
    let u47 = rt::unpack(&w47, 2)?;
    v_short = u47[0].clone();
    v_long = u47[1].clone();
    return Ok({ let o48 = rt::method(&v_long, "startswith", &[v_short.clone()], &[])?; if rt::truthy(&o48) { o48 } else { V::Bool(rt::contains(&v_long, &v_short)?) } });
}
static SIG__same_bit: rt::Sig = rt::Sig { name: "_same_bit", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// The same bit twice reads worse than moving on: once it has been handed over, the question
/// has had its answer.
pub fn _already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_cited = a[0].clone();
    let mut v_said_since = a[1].clone();
    return Ok(V::Bool({ let mut r49 = false;
    'g49: for x50 in rt::iter(&v_said_since)? {
    let v_line = x50;
    if rt::truthy(&self::_same_bit(&[v_cited.clone(), v_line.clone()])?) { r49 = true; break 'g49; }
    }
r49 }));
}
static SIG__already: rt::Sig = rt::Sig { name: "_already", params: &["cited", "said_since"], positional: 2, vararg: false, kwarg: false };

/// The answer a hand-back is carrying, or "" when the line above is not one.
///
/// Shared with the module that writes the frames (`again.unframed`), so every lead-in the codebase
/// puts in front of an answer is read through: "my knee hurts when i run" twice, then "say that
/// again", was answered out of the line "Same as before: Cut the distance and the speed for a week
/// or two" - that is the frame's answer, and handing it back under a second frame put two lead-ins
/// on one sentence.
pub fn _carried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok({ let o51 = crate::memory::again::unframed(&[v_said.clone()])?; if rt::truthy(&o51) { o51 } else { rt::k(K + 0 /*  */).clone() } });
}
static SIG__carried: rt::Sig = rt::Sig { name: "_carried", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The last answer handed back as it applies to the person asked about, or None.
///
/// "what does that mean for me" after a hand-back is the same sentence applied to them, not a
/// repeat of the sentence, and "for him" names the person it is applied to. This is read as soon
/// as the nearest answer is a hand-back, before the window widens: the sentence under the last
/// hand-back is the one the person is asking about, and reaching further back for a sentence that
/// `_cite` will take got "For him, that means: 4, 6 and 11 add to 21, and 21 ÷ 3 = 7, so the mean
/// is 7" after a chat that had also asked what an average is - the maths card, three turns back.
pub fn _applied_to_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_asked = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_what_it_meant = a[4].clone();
    let mut v_carried = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_cited = V::Undef;
    let mut v_someone = V::Undef;
    let mut v_lead = V::Undef;
    if !(rt::truthy(&v_what_it_meant) && rt::truthy(&rt::method(&rt::g(n::G_PERSONAL), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_carried = self::_under_the_lead(&[v_said.clone()])?;
    if (!rt::truthy(&v_carried) || rt::truthy(&self::_personal(&[v_said.clone()])?)) {
        return Ok(V::None);
    }
    v_noun = self::_their_subject(&[v_clean.clone()])?;
    if (rt::truthy(&v_noun) && !rt::truthy(&self::_on_the_table(&[v_noun.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_cited = { let o52 = self::_cite(&[v_carried.clone(), self::_meant(&[v_carried.clone(), v_what_it_meant.clone()])?, v_asked.clone(), v_memory.clone()])?; if rt::truthy(&o52) { o52 } else { v_carried.clone() } };
    if !rt::truthy(&v_cited) {
        return Ok(V::None);
    }
    v_someone = rt::method(&rt::g(n::G_SOMEONE_ELSE), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_someone) {
        v_lead = rt::method(&rt::g(n::G_SOMEONE_LEADS), "format", &[], &[("who", rt::lower(&rt::method(&v_someone, "group", &[V::Int(1)], &[])?)?), ("said", v_cited.clone())])?;
    } else {
        v_lead = rt::method(&crate::compose::pick(&[rt::g(n::G_PERSONAL_LEADS), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("said", v_cited.clone())])?;
    }
    return Ok(rt::call(&rt::g(crate::memory::repeat::n::G_handed_back), &[v_memory.clone(), v_lead.clone()], &[])?);
}
static SIG__applied_to_the_person: rt::Sig = rt::Sig { name: "_applied_to_the_person", params: &["clean", "said", "asked", "memory", "what_it_meant"], positional: 5, vararg: false, kwarg: false };

/// The bit the bot meant, or None when this is not that turn.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_repaired = V::Undef;
    let mut v_leads = V::Undef;
    let mut v_what_it_meant = V::Undef;
    let mut v_about = V::Undef;
    let mut v_said_since = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_applied_once = V::Undef;
    let mut v_back = V::Undef;
    let mut v_said = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_applied = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_cited = V::Undef;
    let mut v_noun = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_clean = rt::strip(&{ let o54 = rt::get(&{ let o56 = rt::get(&v_memory, rt::k(K + 24 /* understood */))?; if rt::truthy(&o56) { o56 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 25 /* clean */))?; if rt::truthy(&o54) { o54 } else { { let o53 = v_text.clone(); if rt::truthy(&o53) { o53 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    v_repaired = rt::strip(&{ let o57 = rt::get(&{ let o59 = rt::get(&v_memory, rt::k(K + 24 /* understood */))?; if rt::truthy(&o59) { o59 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 26 /* plain */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 0 /*  */).clone() } })?;
    if (rt::truthy(&v_repaired) && !rt::eq(&v_repaired, &v_clean) && !(rt::truthy(&rt::method(&rt::g(n::G_MEAN), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_REPEAT), "match", &[v_clean.clone()], &[])?))) {
        if (rt::truthy(&rt::method(&rt::g(n::G_MEAN), "match", &[v_repaired.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_REPEAT), "match", &[v_repaired.clone()], &[])?)) {
            v_clean = v_repaired.clone();
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MEAN), "match", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_ASKS_SOMETHING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MEAN), "match", &[v_clean.clone()], &[])?) {
        v_leads = rt::g(n::G_LEADS);
        v_what_it_meant = V::Bool(true);
        if (rt::truthy(&self::_their_subject(&[v_clean.clone()])?) && !rt::truthy(&self::_on_the_table(&[self::_their_subject(&[v_clean.clone()])?, v_memory.clone()])?)) {
            return Ok(V::None);
        }
        v_about = rt::method(&rt::g(n::G_ABOUT_MINE), "search", &[v_clean.clone()], &[])?;
        if (rt::truthy(&v_about) && !rt::truthy(&self::_on_the_table(&[rt::method(&v_about, "group", &[V::Int(1)], &[])?, v_memory.clone()])?)) {
            return Ok(V::None);
        }
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G_REPEAT), "match", &[v_clean.clone()], &[])?) {
            v_leads = rt::g(n::G_REPEAT_LEADS);
            v_what_it_meant = V::Bool(false);
        } else {
            if rt::truthy(&self::_asked_plainly(&[v_clean.clone()])?) {
                v_leads = rt::g(n::G_REPEAT_LEADS);
                v_what_it_meant = V::Bool(false);
            } else {
                return Ok(V::None);
            }
        }
    }
    v_said_since = V::list(vec![]);
    v_lines = V::list(vec![]);
    v_applied_once = V::Bool(false);
    'l61: for x60 in rt::iter(&V::tuple(vec![rt::g(n::G_LOOK_BACK), rt::g(n::G_LOOK_BACK_FAR)]))? {
        v_back = x60;
        'l63: for x62 in rt::iter(&self::_answers(&[v_memory.clone(), v_back.clone()])?)? {
            let w64 = x62;
            let u64 = rt::unpack(&w64, 2)?;
            v_said = u64[0].clone();
            v_asked = u64[1].clone();
            if rt::contains(&v_said_since, &v_said)? {
                continue 'l63;
            }
            if (!rt::truthy(&v_applied_once) && (rt::truthy(&v_what_it_meant) && rt::truthy(&rt::method(&rt::g(n::G_PERSONAL), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_personal(&[v_said.clone()])?))) {
                v_applied_once = V::Bool(true);
            }
            if !rt::truthy(&v_applied_once) {
                v_applied = self::_applied_to_the_person(&[v_clean.clone(), v_said.clone(), v_asked.clone(), v_memory.clone(), v_what_it_meant.clone()])?;
                if rt::truthy(&v_applied) {
                    return Ok(v_applied.clone());
                }
            }
            v_carried = self::_carried(&[v_said.clone()])?;
            if rt::truthy(&v_carried) {
                v_cited = self::_cite(&[v_carried.clone(), self::_meant(&[v_carried.clone(), v_what_it_meant.clone()])?, v_asked.clone(), v_memory.clone()])?;
                if (rt::truthy(&v_cited) && !rt::truthy(&self::_already(&[v_cited.clone(), v_said_since.clone()])?)) {
                    return Ok(rt::method(&crate::compose::pick(&[v_leads.clone(), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("said", v_cited.clone())])?);
                }
                let _ = rt::method(&v_said_since, "append", &[v_said.clone()], &[])?;
                let _ = rt::method(&v_lines, "append", &[V::tuple(vec![v_said.clone(), v_asked.clone()])], &[])?;
                continue 'l63;
            }
            v_cited = self::_cite(&[v_said.clone(), self::_meant(&[v_said.clone(), v_what_it_meant.clone()])?, v_asked.clone(), v_memory.clone()])?;
            if (rt::truthy(&v_cited) && !rt::truthy(&self::_already(&[v_cited.clone(), v_said_since.clone()])?)) {
                return Ok(rt::method(&crate::compose::pick(&[v_leads.clone(), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("said", v_cited.clone())])?);
            }
            let _ = rt::method(&v_said_since, "append", &[v_said.clone()], &[])?;
            let _ = rt::method(&v_lines, "append", &[V::tuple(vec![v_said.clone(), v_asked.clone()])], &[])?;
        }
    }
    if (rt::truthy(&v_lines) && rt::truthy(&self::_framed(&[rt::index(&rt::index(&v_lines, &V::Int(0))?, &V::Int(0))?])?)) {
        v_carried = self::_under_the_lead(&[rt::index(&rt::index(&v_lines, &V::Int(0))?, &V::Int(0))?])?;
        v_noun = self::_their_subject(&[v_clean.clone()])?;
        if (rt::truthy(&v_what_it_meant) && rt::truthy(&v_carried) && rt::truthy(&rt::method(&rt::g(n::G_PERSONAL), "search", &[v_clean.clone()], &[])?) && (!rt::truthy(&v_noun) || rt::truthy(&self::_on_the_table(&[v_noun.clone(), v_memory.clone()])?)) && !rt::truthy(&self::_personal(&[rt::index(&rt::index(&v_lines, &V::Int(0))?, &V::Int(0))?])?)) {
            v_applied = self::_applied_to_the_person(&[v_clean.clone(), rt::index(&rt::index(&v_lines, &V::Int(0))?, &V::Int(0))?, rt::index(&rt::index(&v_lines, &V::Int(0))?, &V::Int(1))?, v_memory.clone(), v_what_it_meant.clone()])?;
            if rt::truthy(&v_applied) {
                return Ok(v_applied.clone());
            }
        }
        return Ok(rt::call(&rt::g(crate::memory::repeat::n::G_handed_back), &[v_memory.clone(), crate::compose::pick(&[rt::g(n::G_SAID_TWICE), v_memory.clone(), v_clean.clone()])?], &[])?);
    }
    if (rt::truthy(&v_lines) && rt::truthy(&rt::method(&rt::g(n::G_CONDOLENCE), "match", &[rt::index(&rt::index(&v_lines, &V::Int(0))?, &V::Int(0))?], &[])?)) {
        return Ok(rt::call(&rt::g(crate::memory::repeat::n::G_handed_back), &[v_memory.clone(), crate::compose::pick(&[rt::g(n::G_NOTHING_WRITTEN), v_memory.clone(), v_clean.clone()])?], &[])?);
    }
    if (rt::truthy(&v_lines) && rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_HEDGE), "search", &[rt::index(&rt::index(&v_lines, &V::Int(0))?, &V::Int(0))?], &[])?)) {
        return Ok(rt::call(&rt::g(crate::memory::repeat::n::G_handed_back), &[v_memory.clone(), crate::compose::pick(&[rt::g(n::G_NO_ANSWER_OF_MINE), v_memory.clone(), v_clean.clone()])?], &[])?);
    }
    if (rt::truthy(&v_lines) && (rt::truthy(&rt::method(&rt::g(n::G_RECEIPT), "search", &[rt::index(&rt::index(&v_lines, &V::Int(0))?, &V::Int(0))?], &[])?) || (!rt::truthy(&self::_a_figure(&[rt::index(&rt::index(&v_lines, &V::Int(0))?, &V::Int(0))?])?) && (!rt::truthy(&self::_thick_enough(&[rt::index(&rt::index(&v_lines, &V::Int(0))?, &V::Int(0))?, rt::index(&rt::index(&v_lines, &V::Int(0))?, &V::Int(1))?])?) || rt::lt(&V::int(rt::len(&self::_meant(&[rt::index(&rt::index(&v_lines, &V::Int(0))?, &V::Int(0))?, V::Bool(false)])?)?), &rt::g(n::G_ANSWERED))?)))) {
        return Ok(rt::call(&rt::g(crate::memory::repeat::n::G_handed_back), &[v_memory.clone(), crate::compose::pick(&[rt::g(n::G_NOTHING_WRITTEN), v_memory.clone(), v_clean.clone()])?], &[])?);
    }
    return Ok(V::None);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks for the last answer again - the one ask that repeats on purpose.
///
/// The hand-back this module writes is the answer just given with a lead in front of it, so the
/// module that owns the turn has to know the repeat was asked for and not a card read out twice.
pub fn reads_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o65 = v_text.clone(); if rt::truthy(&o65) { o65 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_MEAN), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_REPEAT), "match", &[v_clean.clone()], &[])?) || rt::truthy(&self::_asked_plainly(&[v_clean.clone()])?))));
}
static SIG_reads_it: rt::Sig = rt::Sig { name: "reads_it", params: &["text"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_again, rt::import_from(crate::memory::ID, "again")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_quoted, rt::import_from(crate::memory::ID, "quotes")?);
    rt::gset(n::G_OPENERS, rt::k(K + 27).clone());
    rt::gset(n::G_MEAN, rt::pattern(&rt::add(&rt::add(rt::k(K + 28 /* ^\\s* */), &rt::g_checked(n::G_OPENERS, "OPENERS")?)?, rt::k(K + 29))?, &V::Int(2))?);
    rt::gset(n::G_ASKS_SOMETHING, rt::pattern(rt::k(K + 30), &V::Int(2))?);
    rt::gset(n::G_REPEAT, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_REPEAT_LEADS, rt::k(K + 32).clone());
    rt::gset(n::G_LEADS, rt::k(K + 33).clone());
    rt::gset(n::G_PERSONAL, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_FOR_MINE, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_PERSONAL_LEADS, rt::k(K + 36).clone());
    rt::gset(n::G_FOLLOW_UP_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 37))?], &[])?);
    rt::gset(n::G_PUT_IT_PLAINER, rt::b(B::frozenset, &[rt::split(rt::k(K + 38))?], &[])?);
    rt::gset(n::G_NOT_LETTERS, rt::pattern(rt::k(K + 39 /* [^a-z'\\s] */), &V::Int(0))?);
    rt::gset(n::G_TELLS, rt::pattern(rt::k(K + 40 /* \\b(?:that|this|it|those|these)\\b[^.?!]{0,20}\\btell */), &V::Int(2))?);
    rt::gset(n::G_WHAT_YOU_ARE, rt::pattern(rt::k(K + 41), &V::Int(2))?);
    rt::gset(n::G_ASKING_ABOUT_DOING, rt::b(B::frozenset, &[rt::split(rt::k(K + 42))?], &[])?);
    rt::gset(n::G__asked_plainly, rt::def(&SIG__asked_plainly, vec![], self::_asked_plainly));
    rt::gset(n::G_ABOUT_MINE, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_ELSE, rt::pattern(rt::k(K + 44 /* \\bfor\\s+(him|her|them)\\b */), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_LEADS, rt::k(K + 45 /* For {who}, that means: {said} */).clone());
    rt::gset(n::G__PERSONAL_HEADS, rt::add(&V::tuple({ let mut l66: Vec<V> = Vec::new();
    for x67 in rt::iter(&rt::g_checked(n::G_PERSONAL_LEADS, "PERSONAL_LEADS")?)? {
    let v_lead = x67;
    l66.push(rt::index(&rt::method(&v_lead, "split", &[rt::k(K + 23 /* { */).clone()], &[])?, &V::Int(0))?);
    }
l66 }), rt::k(K + 46))?);
    rt::gset(n::G__personal, rt::def(&SIG__personal, vec![], self::_personal));
    rt::gset(n::G__their_subject, rt::def(&SIG__their_subject, vec![], self::_their_subject));
    rt::gset(n::G__on_the_table, rt::def(&SIG__on_the_table, vec![], self::_on_the_table));
    rt::gset(n::G__under_the_lead, rt::def(&SIG__under_the_lead, vec![], self::_under_the_lead));
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 47 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_RECEIPT, rt::pattern(rt::k(K + 48), &V::Int(2))?);
    rt::gset(n::G_NOTHING_WRITTEN, rt::k(K + 49).clone());
    rt::gset(n::G_NO_ANSWER_OF_MINE, rt::k(K + 50).clone());
    rt::gset(n::G_SAID_TWICE, rt::k(K + 51).clone());
    rt::gset(n::G_CLAUSE, rt::pattern(rt::k(K + 52), &V::Int(2))?);
    rt::gset(n::G_MOST, V::Int(150));
    rt::gset(n::G_LEAST, V::Int(30));
    rt::gset(n::G_ANSWERED, V::Int(20));
    rt::gset(n::G_LOOK_BACK, V::Int(3));
    rt::gset(n::G_LOOK_BACK_FAR, V::Int(7));
    rt::gset(n::G__sentences, rt::def(&SIG__sentences, vec![], self::_sentences));
    rt::gset(n::G_DEFINES, rt::pattern(rt::k(K + 53), &V::Int(2))?);
    rt::gset(n::G__gist, rt::def(&SIG__gist, vec![], self::_gist));
    rt::gset(n::G_NOT_TO_REPEAT, rt::b(B::frozenset, &[rt::k(K + 54).clone()], &[])?);
    rt::gset(n::G_CONDOLENCE, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G__answers, rt::def(&SIG__answers, vec![V::Undef, rt::g_checked(n::G_LOOK_BACK, "LOOK_BACK")?], self::_answers));
    rt::gset(n::G__thick_enough, rt::def(&SIG__thick_enough, vec![], self::_thick_enough));
    rt::gset(n::G__HERE, V::tuple({ let mut l68: Vec<V> = Vec::new();
    for x69 in rt::iter(&rt::add(&rt::add(&rt::g_checked(n::G_LEADS, "LEADS")?, &rt::g_checked(n::G_REPEAT_LEADS, "REPEAT_LEADS")?)?, &rt::g_checked(n::G_PERSONAL_LEADS, "PERSONAL_LEADS")?)?)? {
    let v_lead = x69;
    l68.push(rt::index(&rt::method(&v_lead, "split", &[rt::k(K + 23 /* { */).clone()], &[])?, &V::Int(0))?);
    }
l68 }));
    rt::gset(n::G__framed, rt::def(&SIG__framed, vec![], self::_framed));
    rt::gset(n::G__a_figure, rt::def(&SIG__a_figure, vec![], self::_a_figure));
    rt::gset(n::G__a_question, rt::def(&SIG__a_question, vec![], self::_a_question));
    rt::gset(n::G__worth_handing_over, rt::def(&SIG__worth_handing_over, vec![], self::_worth_handing_over));
    rt::gset(n::G__cite, rt::def(&SIG__cite, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone(), V::None], self::_cite));
    rt::gset(n::G__meant, rt::def(&SIG__meant, vec![V::Undef, V::Bool(false)], self::_meant));
    rt::gset(n::G_CONDOLENCE_SENTENCE, rt::pattern(rt::k(K + 56), &V::Int(2))?);
    rt::gset(n::G__after_the_condolence, rt::def(&SIG__after_the_condolence, vec![], self::_after_the_condolence));
    rt::gset(n::G__same_bit, rt::def(&SIG__same_bit, vec![], self::_same_bit));
    rt::gset(n::G__already, rt::def(&SIG__already, vec![], self::_already));
    rt::gset(n::G__carried, rt::def(&SIG__carried, vec![], self::_carried));
    rt::gset(n::G__applied_to_the_person, rt::def(&SIG__applied_to_the_person, vec![], self::_applied_to_the_person));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    rt::gset(n::G_reads_it, rt::def(&SIG_reads_it, vec![], self::reads_it));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
