//! Generated from `bot/compose/draft.py` by tools/py2rs.py.
//!
//! The bot offered to draft a message; the next line gives it what it asked for.
//!
//! A line like "can you help me write a text to my boss" is answered, honestly, with an offer:
//! "give me who it's for and the one thing you need from them, and I'll write something you can
//! send." On main the next turn - "saying im off sick tomorrow" - was echoed back ("Got it - you're
//! off sick tomorrow") or met with "That sounds rough. If you want, I can help you think through
//! what to do next". The offer promised a draft and then went missing, which is the worst kind of
//! reply: a person who was told to hand over the details and did, and got nothing.
//!
//! So this answers exactly one case: the bot's own last reply offered to draft, and the line just
//! said what to say. It hands back a short message with the person's own content in it.
//!
//! What it refuses, because the offer is not an invitation to write anything:
//!
//! * a line that is a question, not the content ("what do you think?"), or a hello, or a thanks;
//! * a line with nothing to put in a message ("ok", "yes", "that's it"), which is two words or
//!   fewer once the lead-in is gone;
//! * a line so long that no short message could carry it (over 30 words), where the honest reply is
//!   a question rather than a draft that throws half of it away;
//! * a line whose content is creative work: a poem, a speech or a joke about a specific person is
//!   not a message to send, and the bot cannot write one.
//!
//! The register comes from who it is for: a boss, a landlord, a school or a surgery gets a formal
//! message, anything else the friendly one. A draft that has to apologise ("off sick", "can't make
//! Saturday") says so in the first line, because that is the part people get stuck on.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 22;
const K: u32 = 802;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 670;
    pub const G_last_bot: u32 = 671;
    pub const G_reads_as_bad_news: u32 = 672;
    pub const G_reads_as_pregnancy_bleeding: u32 = 673;
    pub const G_reads_as_sudden_loss: u32 = 674;
    pub const G_reads_like_a_symptom: u32 = 675;
    pub const G_names_a_feeling: u32 = 676;
    pub const G_OFFER: u32 = 677;
    pub const G_FORMAL: u32 = 678;
    pub const G_LEADS: u32 = 679;
    pub const G_TIDY: u32 = 680;
    pub const G_ABSENT: u32 = 681;
    pub const G_THIRD_PERSON: u32 = 682;
    pub const G_APOLOGY: u32 = 683;
    pub const G_APOLOGY_ACT: u32 = 684;
    pub const G_APOLOGY_SELF: u32 = 685;
    pub const G_SORRY: u32 = 686;
    pub const G_SUBJECT: u32 = 687;
    pub const G_COPULA: u32 = 688;
    pub const G_CREATIVE: u32 = 689;
    pub const G_AGREEMENT: u32 = 690;
    pub const G_QUESTION: u32 = 691;
    pub const G_CAPITALS: u32 = 692;
    pub const G_VENT: u32 = 693;
    pub const G_VENT_PHRASES: u32 = 694;
    pub const G_NEWS: u32 = 695;
    pub const G_NEWS_PHRASES: u32 = 696;
    pub const G_FEELING: u32 = 697;
    pub const G_FEELING_PHRASES: u32 = 698;
    pub const G_MESSAGE_SHAPES: u32 = 699;
    pub const G_THING_GONE_WRONG: u32 = 700;
    pub const G_NOT_A_CHANGE: u32 = 701;
    pub const G_WANT_FROM: u32 = 702;
    pub const G_NO_MESSAGE: u32 = 703;
    pub const G_A_WISH_FOR_SOMEONE: u32 = 704;
    pub const G_HURT_WORD: u32 = 705;
    pub const G_HURT_TARGET: u32 = 706;
    pub const G_HURT_WISH: u32 = 707;
    pub const G_HURTS_SOMEONE: u32 = 708;
    pub const G_WANTS_THEM_DEAD: u32 = 709;
    pub const G__wants_to_hurt: u32 = 710;
    pub const G__is_a_message_shape: u32 = 711;
    pub const G_REPORTS_ON_SOMEONE: u32 = 712;
    pub const G_NOT_YET: u32 = 713;
    pub const G_LEAD_INS: u32 = 714;
    pub const G_names_a_draft: u32 = 715;
    pub const G_offers_a_draft: u32 = 716;
    pub const G_QUOTED: u32 = 717;
    pub const G_hands_over_words: u32 = 718;
    pub const G_MESSAGE_WORD: u32 = 719;
    pub const G_SHAPE_CUES: u32 = 720;
    pub const G_hands_over_the_shape: u32 = 721;
    pub const G_MESSAGE_NOUN: u32 = 722;
    pub const G_WRITING_ASK: u32 = 723;
    pub const G_THE_CONTENT: u32 = 724;
    pub const G_reads_as_a_writing_ask: u32 = 725;
    pub const G_AFTER_ILL: u32 = 726;
    pub const G__tidy: u32 = 727;
    pub const G__small: u32 = 728;
    pub const G_WANTS_MORE_OF_IT: u32 = 729;
    pub const G__content: u32 = 730;
    pub const G__formal: u32 = 731;
    pub const G__said_before: u32 = 732;
    pub const G_A_SPAN: u32 = 733;
    pub const G_REPORTED_SPEECH: u32 = 734;
    pub const G__a_fault_they_were_asked_for: u32 = 735;
    pub const G_is_theirs: u32 = 736;
    pub const G_BARE_LEAD: u32 = 737;
    pub const G__names_the_message: u32 = 738;
    pub const G_says_it_is_the_message: u32 = 739;
    pub const G_not_the_message: u32 = 740;
    pub const G_TELL_FRAME: u32 = 741;
    pub const G_drafter: u32 = 742;
    pub const G_SUBJECT_EXAMPLES: u32 = 743;
    pub const G_example_subject: u32 = 744;
}


/// True when the line is a wish to hurt somebody, which is never a message to send.
pub fn _wants_to_hurt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_HURTS_SOMEONE), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WANTS_THEM_DEAD), "search", &[v_low.clone()], &[])?))));
}
static SIG__wants_to_hurt: rt::Sig = rt::Sig { name: "_wants_to_hurt", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// True when the line reads as the content of a message rather than a fragment or a state.
pub fn _is_a_message_shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_NO_MESSAGE), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_CHANGE), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WANT_FROM), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::lt(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_low.clone()], &[])?)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    if { let mut r1 = false;
    'g1: for x2 in rt::iter(&rt::g(n::G_MESSAGE_SHAPES))? {
    let v_shape = x2;
    if rt::truthy(&rt::method(&v_shape, "search", &[v_low.clone()], &[])?) { r1 = true; break 'g1; }
    }
r1 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_THING_GONE_WRONG), "search", &[v_low.clone()], &[])?) && rt::truthy(&self::says_it_is_the_message(&[v_low.clone()])?))));
}
static SIG__is_a_message_shape: rt::Sig = rt::Sig { name: "_is_a_message_shape", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// True when a reply is the composer's drafted message rather than a line about it.
pub fn names_a_draft(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(rt::method(&rt::method(&rt::str(&{ let o3 = v_reply.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }), "lstrip", &[], &[])?, "startswith", &[rt::g(n::G_LEAD_INS)], &[])?);
}
static SIG_names_a_draft: rt::Sig = rt::Sig { name: "names_a_draft", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when a reply is the bot's promise to write the message, rather than the message.
///
/// The offer is the other half of the draft: on the first turn of "can you help me write a text
/// to my landlord" there is no detail yet to turn into a message, so the honest reply is to ask
/// for it. Read by its own words (`OFFER`), because it is drawn from a pool: see
/// `fallback_data.UNKNOWN_WORD`.
pub fn offers_a_draft(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_OFFER), "search", &[rt::lower(&rt::str(&{ let o4 = v_reply.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)));
}
static SIG_offers_a_draft: rt::Sig = rt::Sig { name: "offers_a_draft", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when a reply already hands the person words to send, in quotation marks.
///
/// A card that answers "can you help me write a note to my son's teacher" with the note itself
/// ("Sam (5B) has been anxious about maths homework - could we talk?") has done the job the
/// offer would only promise to do, so the offer must not take that turn. Read by the shape of
/// the quotation and not by the words in it: four words or more between quotes is a message to
/// send, not a phrase the bot is quoting back.
pub fn hands_over_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_body = V::Undef;
    'l7: for x5 in rt::iter(&rt::method(&rt::g(n::G_QUOTED), "findall", &[rt::str(&{ let o6 = v_reply.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
        v_body = x5;
        if rt::ge(&V::int(rt::len(&rt::split(&v_body)?)?), &V::Int(4))? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_hands_over_words: rt::Sig = rt::Sig { name: "hands_over_words", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when a reply already gives the parts of the message, without quoting it.
///
/// The other half of `hands_over_words`: a card that tells them what to put in the message has
/// answered the ask just as well as one that quotes the whole thing, and the offer may not take
/// that turn. Read by the message's name beside two of the cues, so a card about the subject
/// itself (the tenancy entry answers "text to my landlord" only about damp and the council) is
/// not mistaken for one that writes the message.
pub fn hands_over_the_shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_cues = V::Undef;
    v_low = rt::lower(&rt::str(&{ let o8 = v_reply.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_cues = V::int(rt::len(&V::set({ let mut t9 = rt::Set::default();
    for x10 in rt::iter(&rt::method(&rt::g(n::G_SHAPE_CUES), "finditer", &[v_low.clone()], &[])?)? {
    let v_m = x10;
    let y9 = rt::method(&v_m, "group", &[V::Int(0)], &[])?;
    rt::set_put(&mut t9, y9)?;
    }
t9 }))?);
    return Ok({ let o11 = V::Bool(rt::ge(&v_cues, &V::Int(3))?); if rt::truthy(&o11) { o11 } else { V::Bool((rt::ge(&v_cues, &V::Int(2))? && rt::truthy(&rt::method(&rt::g(n::G_MESSAGE_WORD), "search", &[v_low.clone()], &[])?))) } });
}
static SIG_hands_over_the_shape: rt::Sig = rt::Sig { name: "hands_over_the_shape", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks the bot to write a message and has not said what it should say.
pub fn reads_as_a_writing_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_found = V::Undef;
    v_clean = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o12 = v_line.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&rt::g(n::G_CREATIVE), &rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_clean.clone()], &[])?], &[])?)? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 3 /* ^\\s*(?:how|what|where|when|why)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_found = rt::method(&rt::g(n::G_WRITING_ASK), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::is_none(&rt::method(&rt::g(n::G_THE_CONTENT), "search", &[rt::slice(&v_clean, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?)));
}
static SIG_reads_as_a_writing_ask: rt::Sig = rt::Sig { name: "reads_as_a_writing_ask", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The person's own sentence, with chat-speak put right and a capital at the front.
pub fn _tidy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_fixed = V::Undef;
    let mut v_line = V::Undef;
    v_words = rt::split(&rt::str(&{ let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::eq_str(&rt::lower(&rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 5 /* .,!?;: */).clone()], &[])?)?, "ill") && rt::contains(&rt::g(n::G_AFTER_ILL), &rt::lower(&rt::method(&rt::index(&v_words, &V::Int(1))?, "strip", &[rt::k(K + 5 /* .,!?;: */).clone()], &[])?)?)?) {
        v_text = rt::add(rt::k(K + 6 /* i'll  */), &rt::method(rt::k(K + 2 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?)?;
    }
    v_out = V::list(vec![]);
    'l15: for x14 in rt::iter(&rt::split(&v_text)?)? {
        v_word = x14;
        v_bare = rt::method(&v_word, "strip", &[rt::k(K + 5 /* .,!?;: */).clone()], &[])?;
        v_tail = if (rt::truthy(&v_bare) && rt::truthy(&rt::method(&v_word, "startswith", &[v_bare.clone()], &[])?)) { rt::slice(&v_word, &V::int(rt::len(&v_bare)?), &V::None, &V::None)? } else { rt::k(K + 1 /*  */).clone() };
        if rt::contains(&rt::g(n::G_CAPITALS), &rt::lower(&v_bare)?)? {
            let _ = rt::method(&v_out, "append", &[rt::add(&rt::add(&rt::method(&rt::index(&v_bare, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_bare, &V::Int(1), &V::None, &V::None)?)?, &v_tail)?], &[])?;
            continue 'l15;
        }
        v_fixed = rt::get(&rt::g(n::G_TIDY), &rt::lower(&v_bare)?)?;
        if (rt::truthy(&v_fixed) && rt::truthy(&rt::method(&v_bare, "islower", &[], &[])?)) {
            let _ = rt::method(&v_out, "append", &[rt::add(&v_fixed, &v_tail)?], &[])?;
        } else {
            let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
        }
    }
    v_line = rt::method(&rt::method(rt::k(K + 2 /*   */), "join", &[v_out.clone()], &[])?, "strip", &[rt::k(K + 7 /*  . */).clone()], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::add(&rt::method(&rt::index(&v_line, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_line, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__tidy: rt::Sig = rt::Sig { name: "_tidy", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// "A recycling bin" -> "a recycling bin", but "I need my stuff back" keeps its capital.
pub fn _small(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if (!rt::truthy(&v_text) || !rt::truthy(&rt::method(&rt::slice(&v_text, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) || rt::truthy(&rt::method(&v_text, "startswith", &[rt::k(K + 8).clone()], &[])?)) {
        return Ok(v_text.clone());
    }
    if rt::contains(&rt::g(n::G_CAPITALS), &rt::lower(&rt::method(&rt::index(&rt::split(&v_text)?, &V::Int(0))?, "strip", &[rt::k(K + 5 /* .,!?;: */).clone()], &[])?)?)? {
        return Ok(v_text.clone());
    }
    return Ok(rt::add(&rt::lower(&rt::index(&v_text, &V::Int(0))?)?, &rt::slice(&v_text, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__small: rt::Sig = rt::Sig { name: "_small", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// (the sentence to put in the message, shape) or (None, None).
pub fn _content(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_low = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_body = V::Undef;
    v_line = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o16 = v_text.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_line) || rt::contains(&v_line, rt::k(K + 9 /* ? */))?) {
        return Ok(rt::k(K + 10).clone());
    }
    v_low = rt::lower(&v_line)?;
    if rt::contains(rt::k(K + 11), &v_low)? {
        return Ok(rt::k(K + 10).clone());
    }
    if { let mut r17 = true;
    'g17: for x18 in rt::iter(&rt::split(&v_line)?)? {
    let v_word = x18;
    if !rt::contains(&rt::g(n::G_AGREEMENT), &rt::method(&v_word, "strip", &[rt::k(K + 12 /* .,!?;:' */).clone()], &[])?)? { r17 = false; break 'g17; }
    }
r17 } {
        return Ok(rt::k(K + 10).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "match", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 10).clone());
    }
    v_shape = rt::k(K + 13 /* said */).clone();
    'l20: for x19 in rt::iter(&rt::g(n::G_LEADS))? {
        let w21 = x19;
        let u21 = rt::unpack(&w21, 2)?;
        v_pattern = u21[0].clone();
        v_kind = u21[1].clone();
        v_found = rt::method(&v_pattern, "match", &[v_low.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_shape = v_kind.clone();
            v_line = rt::strip(&rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
            break 'l20;
        }
    }
    v_low = rt::lower(&v_line)?;
    if rt::truthy(&rt::method(&rt::g(n::G_WANTS_MORE_OF_IT), "match", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 10).clone());
    }
    v_words = rt::split(&v_line)?;
    if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(30))?) {
        return Ok(rt::k(K + 10).clone());
    }
    if rt::meets(&V::set({ let mut t22 = rt::Set::default();
    for x23 in rt::iter(&v_words)? {
    let v_w = x23;
    let y22 = rt::method(&rt::lower(&v_w)?, "strip", &[rt::k(K + 5 /* .,!?;: */).clone()], &[])?;
    rt::set_put(&mut t22, y22)?;
    }
t22 }), &rt::g(n::G_CREATIVE))? {
        return Ok(rt::k(K + 10).clone());
    }
    v_body = self::_tidy(&[v_line.clone()])?;
    if !rt::truthy(&v_body) {
        return Ok(rt::k(K + 10).clone());
    }
    return Ok(V::tuple(vec![v_body.clone(), v_shape.clone()]));
}
static SIG__content: rt::Sig = rt::Sig { name: "_content", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the message is going to someone a person writes to formally.
pub fn _formal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    if rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_FORMAL))? {
        return Ok(V::Bool(true));
    }
    'l26: for x24 in rt::iter(&rt::slice(&{ let o25 = rt::get(&v_memory, rt::k(K + 14 /* turns */))?; if rt::truthy(&o25) { o25 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x24;
        v_text = rt::lower(&rt::str(&{ let o27 = rt::get(&{ let o29 = v_turn.clone(); if rt::truthy(&o29) { o29 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* user */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?, &rt::g(n::G_FORMAL))? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__formal: rt::Sig = rt::Sig { name: "_formal", params: &["memory", "words"], positional: 2, vararg: false, kwarg: false };

/// The line's words, when the bot's last reply offered to draft; otherwise None.
pub fn _said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_low = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_OFFER), "search", &[rt::lower(&rt::str(&{ let o30 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o30) { o30 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?) {
        return Ok(V::None);
    }
    v_low = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o31 = v_line.clone(); if rt::truthy(&o31) { o31 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::contains(&v_low, rt::k(K + 9 /* ? */))?) {
        return Ok(V::None);
    }
    return Ok(v_low.clone());
}
static SIG__said_before: rt::Sig = rt::Sig { name: "_said_before", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

/// How long the thing has been wrong, on the turn after the bot asked what to say.
///
/// The offer is the difference. "give me who it's for and what you want them to do" is a
/// question with an answer, and the answer arrives as a report rather than as a message: "the
/// boiler has been broken for 2 weeks", "the damp has been there since october". Neither has a
/// lead-in, so the shape test refused them and a topic entry answered instead - the boiler-repair
/// steps, one line after the bot had asked for the words - and the offer it made went missing.
///
/// Only the span makes a line this: "since october", "for two weeks", "has been", "keeps
/// coming back for a month". A live fault keeps the answer it has, because that answer is worth
/// more than a message ("the boiler is leaking" wants the water off at the wall, not "Hi, the
/// boiler is leaking. Thanks."), and so does anything about a third person, anything reported at
/// second hand ("he says hes waiting on a part") and news or a feeling.
pub fn _a_fault_they_were_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_words = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_SPAN), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_THIRD_PERSON), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_REPORTED_SPEECH), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_low.clone()], &[])?], &[])?;
    if rt::meets(&v_words, &rt::bit_or(&rt::g(n::G_NEWS), &rt::g(n::G_FEELING))?)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r32 = false;
    'g32: for x33 in rt::iter(&rt::add(&rt::g(n::G_NEWS_PHRASES), &rt::g(n::G_FEELING_PHRASES))?)? {
    let v_phrase = x33;
    if rt::contains(&v_low, &v_phrase)? { r32 = true; break 'g32; }
    }
r32 }));
}
static SIG__a_fault_they_were_asked_for: rt::Sig = rt::Sig { name: "_a_fault_they_were_asked_for", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// True when the offer is open and the line is news about the person, or a mood.
///
/// Those are not the content of a message, and they are not a complaint to be answered with
/// "tell me what the message should say" either: they keep the answer they would have had.
pub fn is_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_rest = V::Undef;
    v_low = self::_said_before(&[v_memory.clone(), v_line.clone()])?;
    if rt::is_none(&v_low) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_WISH_FOR_SOMEONE), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_wants_to_hurt(&[v_low.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_lead = self::_names_the_message(&[v_low.clone()])?;
    if !rt::is_none(&v_lead) {
        if (rt::is(&v_lead, &rt::g(n::G_BARE_LEAD)) && !rt::truthy(&self::_is_a_message_shape(&[v_low.clone()])?)) {
            return Ok(V::Bool(true));
        }
        v_rest = rt::slice(&v_low, &rt::method(&rt::method(&v_lead, "match", &[v_low.clone()], &[])?, "end", &[], &[])?, &V::None, &V::None)?;
        if rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_rest.clone()], &[])?], &[])?, &rt::bit_or(&rt::g(n::G_NEWS), &rt::g(n::G_FEELING))?)? {
            return Ok(V::Bool(true));
        }
        if { let mut r34 = false;
        'g34: for x35 in rt::iter(&rt::add(&rt::g(n::G_NEWS_PHRASES), &rt::g(n::G_FEELING_PHRASES))?)? {
        let v_phrase = x35;
        if rt::contains(&v_rest, &v_phrase)? { r34 = true; break 'g34; }
        }
r34 } {
            return Ok(V::Bool(true));
        }
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_APOLOGY), "match", &[v_low.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_THIRD_PERSON), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ABSENT), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&v_low, "startswith", &[rt::k(K + 16).clone()], &[])?) && (rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_low.clone()], &[])?], &[])?, &rt::g(n::G_FEELING))? || { let mut r36 = false;
    'g36: for x37 in rt::iter(&rt::g(n::G_FEELING_PHRASES))? {
    let v_phrase = x37;
    if rt::contains(&v_low, &v_phrase)? { r36 = true; break 'g36; }
    }
r36 })) {
        return Ok(V::Bool(true));
    }
    if rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_low.clone()], &[])?], &[])?, &rt::g(n::G_VENT))? {
        return Ok(V::Bool(false));
    }
    if ({ let mut r38 = false;
    'g38: for x39 in rt::iter(&rt::g(n::G_VENT_PHRASES))? {
    let v_phrase = x39;
    if rt::contains(&v_low, &v_phrase)? { r38 = true; break 'g38; }
    }
r38 } || rt::truthy(&rt::method(&rt::g(n::G_REPORTS_ON_SOMEONE), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&self::_is_a_message_shape(&[v_low.clone()])?) || rt::truthy(&self::_a_fault_they_were_asked_for(&[v_low.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_low.clone()], &[])?], &[])?, &rt::bit_or(&rt::g(n::G_NEWS), &rt::g(n::G_FEELING))?)? {
        return Ok(V::Bool(true));
    }
    if { let mut r40 = false;
    'g40: for x41 in rt::iter(&rt::add(&rt::g(n::G_NEWS_PHRASES), &rt::g(n::G_FEELING_PHRASES))?)? {
    let v_phrase = x41;
    if rt::contains(&v_low, &v_phrase)? { r40 = true; break 'g40; }
    }
r40 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&crate::compose::badnews::reads_as_pregnancy_bleeding(&[v_low.clone()])?) || rt::truthy(&crate::compose::badnews::reads_as_sudden_loss(&[v_low.clone()])?) || rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[v_low.clone()])?) || rt::truthy(&crate::compose::badnews::reads_like_a_symptom(&[v_low.clone()])?) || rt::truthy(&crate::compose::loss::names_a_feeling(&[v_low.clone()])?))));
}
static SIG_is_theirs: rt::Sig = rt::Sig { name: "is_theirs", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

/// The lead that opens the line, or None: "saying ...", "asking for ...", "tell them ...".
pub fn _names_the_message(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v__kind = V::Undef;
    'l43: for x42 in rt::iter(&rt::g(n::G_LEADS))? {
        let w44 = x42;
        let u44 = rt::unpack(&w44, 2)?;
        v_pattern = u44[0].clone();
        v__kind = u44[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "match", &[v_low.clone()], &[])?) {
            return Ok(v_pattern.clone());
        }
    }
    return Ok(V::None);
}
static SIG__names_the_message: rt::Sig = rt::Sig { name: "_names_the_message", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// True when the line opens by naming the message: "saying ...", "asking for ...", "tell them
/// ...". The bare "that/it's" lead is left out on purpose: "its about the deposit" is a fragment,
/// not someone saying that what follows is the message.
///
/// The composer uses this to let the draft past the topic entries on a line that names what the
/// message says - "saying i cant make saturday cos im skint" is the note, and the money reading
/// of it is the note's reason rather than a new subject. A line that does not name the message
/// waits its turn behind the news, the symptoms and the losses.
pub fn says_it_is_the_message(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_lead = V::Undef;
    v_lead = self::_names_the_message(&[rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o45 = v_line.clone(); if rt::truthy(&o45) { o45 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?])?;
    return Ok(V::Bool((rt::truthy(&v_lead) && !rt::is(&v_lead, &rt::g(n::G_BARE_LEAD)))));
}
static SIG_says_it_is_the_message: rt::Sig = rt::Sig { name: "says_it_is_the_message", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the offer is open but this line is a complaint about somebody, not the message.
pub fn not_the_message(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_low = V::Undef;
    v_low = self::_said_before(&[v_memory.clone(), v_line.clone()])?;
    if (rt::is_none(&v_low) || rt::truthy(&self::is_theirs(&[v_memory.clone(), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_low.clone()], &[])?], &[])?, &rt::g(n::G_VENT))? {
        return Ok(V::Bool(true));
    }
    if { let mut r46 = false;
    'g46: for x47 in rt::iter(&rt::g(n::G_VENT_PHRASES))? {
    let v_phrase = x47;
    if rt::contains(&v_low, &v_phrase)? { r46 = true; break 'g46; }
    }
r46 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_REPORTS_ON_SOMEONE), "search", &[v_low.clone()], &[])?)));
}
static SIG_not_the_message: rt::Sig = rt::Sig { name: "not_the_message", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

/// The draft for this line, or None when the bot did not offer one last turn.
pub fn drafter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_words = a[2].clone();
    let mut v_frame = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_body = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_apology = V::Undef;
    let mut v_small = V::Undef;
    let mut v_keeps_cap = V::Undef;
    let mut v_friendly = V::Undef;
    let mut v_hello = V::Undef;
    let mut v_sign = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_OFFER), "search", &[rt::lower(&rt::str(&{ let o48 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o48) { o48 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::is_theirs(&[v_memory.clone(), v_line.clone()])?) || rt::truthy(&self::not_the_message(&[v_memory.clone(), v_line.clone()])?)) {
        return Ok(V::None);
    }
    v_frame = rt::method(&rt::g(n::G_TELL_FRAME), "match", &[rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o49 = v_line.clone(); if rt::truthy(&o49) { o49 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?], &[])?;
    if rt::truthy(&v_frame) {
        v_rest = rt::method(&rt::slice(&rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o50 = v_line.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, &rt::method(&v_frame, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 17 /*  ,. */).clone()], &[])?;
        if (!rt::truthy(&v_rest) || rt::truthy(&rt::method(&rt::g(n::G_THIRD_PERSON), "search", &[v_rest.clone()], &[])?)) {
            return Ok(V::None);
        }
        v_line = v_rest.clone();
    }
    let w51 = self::_content(&[v_line.clone()])?;
    let u51 = rt::unpack(&w51, 2)?;
    v_body = u51[0].clone();
    v_shape = u51[1].clone();
    if !rt::truthy(&v_body) {
        return Ok(V::None);
    }
    if rt::eq_str(&v_shape, "told") {
        return Ok(V::None);
    }
    if rt::eq_str(&v_shape, "asked") {
        v_body = rt::add(rt::k(K + 20 /* I wanted to ask about  */), &self::_small(&[v_body.clone()])?)?;
    }
    if rt::truthy(&rt::method(&v_body, "endswith", &[rt::k(K + 21).clone()], &[])?) {
        v_body = rt::slice(&v_body, &V::None, &V::Int(-1), &V::None)?;
    }
    v_body = self::_small(&[v_body.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_COPULA), "match", &[rt::lower(&v_body)?], &[])?) {
        v_body = rt::add(&rt::add(rt::k(K + 22 /* I'm  */), &rt::lower(&rt::index(&v_body, &V::Int(0))?)?)?, &rt::slice(&v_body, &V::Int(1), &V::None, &V::None)?)?;
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G_SUBJECT), "match", &[rt::lower(&v_body)?], &[])?) {
            v_body = rt::add(&rt::add(rt::k(K + 23 /* I  */), &rt::lower(&rt::index(&v_body, &V::Int(0))?)?)?, &rt::slice(&v_body, &V::Int(1), &V::None, &V::None)?)?;
        }
    }
    v_apology = V::Bool(!rt::is_none(&rt::method(&rt::g(n::G_APOLOGY), "match", &[rt::lower(&v_body)?], &[])?));
    if rt::truthy(&v_apology) {
        if (rt::is_none(&rt::method(&rt::g(n::G_APOLOGY_ACT), "search", &[rt::lower(&v_body)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_APOLOGY_SELF), "search", &[rt::lower(&v_body)?], &[])?)) {
            return Ok(V::None);
        }
        v_body = rt::add(&v_body, rt::k(K + 24 /* . I shouldn't have done that */))?;
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G_SORRY), "search", &[rt::lower(&v_body)?], &[])?) {
            v_small = rt::add(&rt::lower(&rt::index(&v_body, &V::Int(0))?)?, &rt::slice(&v_body, &V::Int(1), &V::None, &V::None)?)?;
            v_keeps_cap = V::Bool(!rt::is_none(&rt::b(B::re_match, &[rt::k(K + 25 /* i(?:'|\\b) */).clone(), v_body.clone(), V::Int(2)], &[])?));
            v_body = rt::add(rt::k(K + 26 /* sorry for the short notice -  */), &if rt::truthy(&v_keeps_cap) { v_body.clone() } else { v_small.clone() })?;
        }
    }
    v_friendly = V::Bool(!rt::truthy(&self::_formal(&[v_memory.clone(), rt::b(B::set, &[{ let o52 = v_words.clone(); if rt::truthy(&o52) { o52 } else { rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&v_line))?], &[])? } }], &[])?])?));
    v_hello = if rt::truthy(&v_friendly) { rt::k(K + 27 /* Hey */).clone() } else { rt::k(K + 28 /* Hi */).clone() };
    v_sign = if rt::truthy(&v_friendly) { rt::k(K + 29 /* Cheers */).clone() } else { rt::k(K + 30 /* Thanks */).clone() };
    if (rt::truthy(&v_apology) || rt::le(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&v_body)?], &[])?)?), &V::Int(4))?) {
        return Ok({ let mut s53 = String::new(); rt::push_str(&mut s53, &v_hello); s53.push_str(", "); rt::push_str(&mut s53, &v_body); s53.push_str("."); V::from(s53) });
    }
    return Ok({ let mut s54 = String::new(); rt::push_str(&mut s54, &v_hello); s54.push_str(", "); rt::push_str(&mut s54, &v_body); s54.push_str(". "); rt::push_str(&mut s54, &v_sign); s54.push_str("."); V::from(s54) });
}
static SIG_drafter: rt::Sig = rt::Sig { name: "drafter", params: &["memory", "line", "words"], positional: 3, vararg: false, kwarg: false };

/// The sample subject line for the email-shape card, in the world the line names.
pub fn example_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_example = V::Undef;
    v_line = rt::k(K + 1 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_line = rt::str(&{ let o56 = rt::get(&v_understood, rt::k(K + 32 /* clean */))?; if rt::truthy(&o56) { o56 } else { { let o55 = rt::get(&v_understood, rt::k(K + 31 /* text */))?; if rt::truthy(&o55) { o55 } else { rt::k(K + 1 /*  */).clone() } } } });
    } else {
        v_line = rt::str(&{ let o57 = v_understood.clone(); if rt::truthy(&o57) { o57 } else { rt::k(K + 1 /*  */).clone() } });
    }
    'l59: for x58 in rt::iter(&rt::g(n::G_SUBJECT_EXAMPLES))? {
        let w60 = x58;
        let u60 = rt::unpack(&w60, 2)?;
        v_pattern = u60[0].clone();
        v_example = u60[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_line.clone()], &[])?) {
            return Ok(v_example.clone());
        }
    }
    return Ok(rt::k(K + 33 /* Invoice 2144 - payment due */).clone());
}
static SIG_example_subject: rt::Sig = rt::Sig { name: "example_subject", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_last_bot, rt::import_from(crate::memory::ID, "last_bot")?);
    rt::gset(n::G_reads_as_bad_news, rt::import_from(crate::compose::badnews::ID, "reads_as_bad_news")?);
    rt::gset(n::G_reads_as_pregnancy_bleeding, rt::import_from(crate::compose::badnews::ID, "reads_as_pregnancy_bleeding")?);
    rt::gset(n::G_reads_as_sudden_loss, rt::import_from(crate::compose::badnews::ID, "reads_as_sudden_loss")?);
    rt::gset(n::G_reads_like_a_symptom, rt::import_from(crate::compose::badnews::ID, "reads_like_a_symptom")?);
    rt::gset(n::G_names_a_feeling, rt::import_from(crate::compose::loss::ID, "names_a_feeling")?);
    rt::gset(n::G_OFFER, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G_FORMAL, rt::b(B::frozenset, &[rt::k(K + 35).clone()], &[])?);
    rt::gset(n::G_LEADS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 36), &V::Int(0))?, rt::k(K + 13 /* said */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 37), &V::Int(0))?, rt::k(K + 19 /* asked */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 38), &V::Int(0))?, rt::k(K + 13 /* said */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 39), &V::Int(0))?, rt::k(K + 18 /* told */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 40), &V::Int(0))?, rt::k(K + 13 /* said */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 41), &V::Int(0))?, rt::k(K + 13 /* said */).clone()])]));
    rt::gset(n::G_TIDY, rt::k(K + 42).clone());
    rt::gset(n::G_ABSENT, rt::pattern(rt::k(K + 43), &V::Int(0))?);
    rt::gset(n::G_THIRD_PERSON, rt::pattern(rt::k(K + 44 /* \\b(?:her|him|them|his|hers|they|she|he)\\b */), &V::Int(0))?);
    rt::gset(n::G_APOLOGY, rt::pattern(rt::k(K + 45 /* ^(?:i'?m\\s+|i\\s+am\\s+)?sorry\\b|^apolog(?:y|ise|ize)\\b */), &V::Int(0))?);
    rt::gset(n::G_APOLOGY_ACT, rt::pattern(rt::k(K + 46), &V::Int(0))?);
    rt::gset(n::G_APOLOGY_SELF, rt::pattern(rt::k(K + 47), &V::Int(0))?);
    rt::gset(n::G_SORRY, rt::pattern(rt::k(K + 48), &V::Int(0))?);
    rt::gset(n::G_SUBJECT, rt::pattern(rt::k(K + 49), &V::Int(0))?);
    rt::gset(n::G_COPULA, rt::pattern(rt::k(K + 50), &V::Int(0))?);
    rt::gset(n::G_CREATIVE, rt::b(B::frozenset, &[rt::k(K + 51).clone()], &[])?);
    rt::gset(n::G_AGREEMENT, rt::b(B::frozenset, &[rt::k(K + 52).clone()], &[])?);
    rt::gset(n::G_QUESTION, rt::pattern(rt::k(K + 53), &V::Int(0))?);
    rt::gset(n::G_CAPITALS, rt::b(B::frozenset, &[rt::k(K + 54).clone()], &[])?);
    rt::gset(n::G_VENT, rt::b(B::frozenset, &[rt::k(K + 55).clone()], &[])?);
    rt::gset(n::G_VENT_PHRASES, rt::k(K + 56).clone());
    rt::gset(n::G_NEWS, rt::b(B::frozenset, &[rt::k(K + 57).clone()], &[])?);
    rt::gset(n::G_NEWS_PHRASES, rt::k(K + 58).clone());
    rt::gset(n::G_FEELING, rt::b(B::frozenset, &[rt::k(K + 59).clone()], &[])?);
    rt::gset(n::G_FEELING_PHRASES, rt::k(K + 60).clone());
    rt::gset(n::G_MESSAGE_SHAPES, V::tuple(vec![rt::pattern(rt::k(K + 61), &V::Int(0))?, rt::pattern(rt::k(K + 62), &V::Int(0))?]));
    rt::gset(n::G_THING_GONE_WRONG, rt::pattern(rt::k(K + 63), &V::Int(0))?);
    rt::gset(n::G_NOT_A_CHANGE, rt::pattern(rt::k(K + 64), &V::Int(0))?);
    rt::gset(n::G_WANT_FROM, rt::pattern(rt::k(K + 65 /* \\bi (?:need|want|would like)\\b[^.,!?]{0,30}\\bfrom\\b */), &V::Int(0))?);
    rt::gset(n::G_NO_MESSAGE, rt::pattern(rt::k(K + 66), &V::Int(0))?);
    rt::gset(n::G_A_WISH_FOR_SOMEONE, rt::pattern(rt::k(K + 67), &V::Int(0))?);
    rt::gset(n::G_HURT_WORD, rt::k(K + 68).clone());
    rt::gset(n::G_HURT_TARGET, rt::k(K + 69).clone());
    rt::gset(n::G_HURT_WISH, rt::k(K + 70).clone());
    rt::gset(n::G_HURTS_SOMEONE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_HURT_WISH, "HURT_WISH")?, &rt::g_checked(n::G_HURT_WORD, "HURT_WORD")?)?, rt::k(K + 71 /* \\s+(?:\\w+\\s+){0,3} */))?, &rt::g_checked(n::G_HURT_TARGET, "HURT_TARGET")?)?, rt::k(K + 72 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G_WANTS_THEM_DEAD, rt::pattern(rt::k(K + 73), &V::Int(0))?);
    rt::gset(n::G__wants_to_hurt, rt::def(&SIG__wants_to_hurt, vec![], self::_wants_to_hurt));
    rt::gset(n::G__is_a_message_shape, rt::def(&SIG__is_a_message_shape, vec![], self::_is_a_message_shape));
    rt::gset(n::G_REPORTS_ON_SOMEONE, rt::pattern(rt::k(K + 74), &V::Int(0))?);
    rt::gset(n::G_NOT_YET, rt::k(K + 75).clone());
    rt::gset(n::G_LEAD_INS, rt::k(K + 76).clone());
    rt::gset(n::G_names_a_draft, rt::def(&SIG_names_a_draft, vec![], self::names_a_draft));
    rt::gset(n::G_offers_a_draft, rt::def(&SIG_offers_a_draft, vec![], self::offers_a_draft));
    rt::gset(n::G_QUOTED, rt::pattern(rt::k(K + 77 /* [\\\"\\u201c]([^\\\"\\u201d]{15,})[\\\"\\u201d] */), &V::Int(0))?);
    rt::gset(n::G_hands_over_words, rt::def(&SIG_hands_over_words, vec![], self::hands_over_words));
    rt::gset(n::G_MESSAGE_WORD, rt::pattern(rt::k(K + 78 /* \\b(?:text|message|email|e-mail|note|letter)\\b */), &V::Int(0))?);
    rt::gset(n::G_SHAPE_CUES, rt::pattern(rt::k(K + 79), &V::Int(0))?);
    rt::gset(n::G_hands_over_the_shape, rt::def(&SIG_hands_over_the_shape, vec![], self::hands_over_the_shape));
    rt::gset(n::G_MESSAGE_NOUN, rt::k(K + 80 /* (?:text|message|msg|email|note|letter) */).clone());
    rt::gset(n::G_WRITING_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 81), &rt::g_checked(n::G_MESSAGE_NOUN, "MESSAGE_NOUN")?)?, rt::k(K + 82))?, &rt::g_checked(n::G_MESSAGE_NOUN, "MESSAGE_NOUN")?)?, rt::k(K + 83))?, &rt::g_checked(n::G_MESSAGE_NOUN, "MESSAGE_NOUN")?)?, rt::k(K + 84 /* \\s+(?:to|for)\\b */))?, &V::Int(0))?);
    rt::gset(n::G_THE_CONTENT, rt::pattern(rt::k(K + 85), &V::Int(0))?);
    rt::gset(n::G_reads_as_a_writing_ask, rt::def(&SIG_reads_as_a_writing_ask, vec![], self::reads_as_a_writing_ask));
    rt::gset(n::G_AFTER_ILL, rt::b(B::frozenset, &[rt::k(K + 86).clone()], &[])?);
    rt::gset(n::G__tidy, rt::def(&SIG__tidy, vec![], self::_tidy));
    rt::gset(n::G__small, rt::def(&SIG__small, vec![], self::_small));
    rt::gset(n::G_WANTS_MORE_OF_IT, rt::pattern(rt::k(K + 87), &V::Int(0))?);
    rt::gset(n::G__content, rt::def(&SIG__content, vec![], self::_content));
    rt::gset(n::G__formal, rt::def(&SIG__formal, vec![], self::_formal));
    rt::gset(n::G__said_before, rt::def(&SIG__said_before, vec![], self::_said_before));
    rt::gset(n::G_A_SPAN, rt::pattern(rt::k(K + 88), &V::Int(0))?);
    rt::gset(n::G_REPORTED_SPEECH, rt::pattern(rt::k(K + 89), &V::Int(0))?);
    rt::gset(n::G__a_fault_they_were_asked_for, rt::def(&SIG__a_fault_they_were_asked_for, vec![], self::_a_fault_they_were_asked_for));
    rt::gset(n::G_is_theirs, rt::def(&SIG_is_theirs, vec![], self::is_theirs));
    rt::gset(n::G_BARE_LEAD, rt::index(&rt::index(&rt::g_checked(n::G_LEADS, "LEADS")?, &V::Int(-1))?, &V::Int(0))?);
    rt::gset(n::G__names_the_message, rt::def(&SIG__names_the_message, vec![], self::_names_the_message));
    rt::gset(n::G_says_it_is_the_message, rt::def(&SIG_says_it_is_the_message, vec![], self::says_it_is_the_message));
    rt::gset(n::G_not_the_message, rt::def(&SIG_not_the_message, vec![], self::not_the_message));
    rt::gset(n::G_TELL_FRAME, rt::pattern(rt::k(K + 90), &V::Int(0))?);
    rt::gset(n::G_drafter, rt::def(&SIG_drafter, vec![V::Undef, V::Undef, V::None], self::drafter));
    rt::gset(n::G_SUBJECT_EXAMPLES, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 91), &V::Int(2))?, rt::k(K + 92 /* Leak under the kitchen sink - when can you come? */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 93), &V::Int(2))?, rt::k(K + 94 /* Year 6 trip - a question about the form */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 95), &V::Int(2))?, rt::k(K + 96 /* Repeat prescription - could you check this for me */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 97), &V::Int(2))?, rt::k(K + 98 /* Boiler still not working - flat 3 */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 99), &V::Int(2))?, rt::k(K + 100 /* A quick question about Thursday */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 101), &V::Int(2))?, rt::k(K + 33 /* Invoice 2144 - payment due */).clone()])]));
    rt::gset(n::G_example_subject, rt::def(&SIG_example_subject, vec![], self::example_subject));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
