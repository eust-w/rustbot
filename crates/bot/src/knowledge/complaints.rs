//! Generated from `bot/knowledge/complaints.py` by tools/py2rs.py.
//!
//! Everyday complaints: the small things people ask "what can I do about" and get a shrug.
//!
//! A pharmacist answers most of these in a minute, and that is what the reply is: the one thing
//! that works, how long it takes, and the line where it stops being a self-help question. The
//! subject names the entry and the ask is the second signal, so "what can i do about my mouth
//! ulcer", "mouth ulcer wont heal" and "how do i get rid of a verruca" all reach the same answer,
//! while "dog bite" and "my son keeps biting" stay with the entries that own them.
//!
//! The subjects here are the ones the knowledge base had no entry for at all (mouth ulcer,
//! athlete's foot, eczema, head lice, insect bites, a wart, toothache, nausea). The complaints it
//! already answered - dandruff, bloating, hiccups, hair loss, a bruise, flu, a cough that will not
//! go - needed only the ask words in their own keys, which they take from ASK_ABOUT in
//! bot/knowledge/lookup.py, so "what can i do about my dandruff" reaches the dandruff answer too.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 148;
const K: u32 = 13982;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 11968;
    pub const G_ASK_ABOUT: u32 = 11969;
    pub const G_TOOTH_OR_GUM: u32 = 11970;
    pub const G_TOOTH_OUT: u32 = 11971;
    pub const G_entry: u32 = 11972;
    pub const G_URGENT: u32 = 11973;
    pub const G__FILLING_FOOD: u32 = 11974;
    pub const G__SOCKET: u32 = 11975;
    pub const G__WART_SPORT_WORDS: u32 = 11976;
    pub const G__WART_CATCHING_WORDS: u32 = 11977;
    pub const G__WART_CHANGED_WORDS: u32 = 11978;
    pub const G__WART_PREGNANT_WORDS: u32 = 11979;
    pub const G__warts_verrucas: u32 = 11980;
    pub const G__A_MOUTH_ABOUT_IT: u32 = 11981;
    pub const G__a_socket_in_a_mouth: u32 = 11982;
    pub const G__after_a_tooth_out: u32 = 11983;
    pub const G__VULVAL_ITCH_CARD: u32 = 11984;
    pub const G__WHITE_SKIN: u32 = 11985;
    pub const G__LICHEN_CARD: u32 = 11986;
    pub const G__vulval_skin: u32 = 11987;
    pub const G__FILLING_EATING: u32 = 11988;
    pub const G__FILLING_WHEN: u32 = 11989;
    pub const G_FILLING_APPOINTMENT: u32 = 11990;
    pub const G_FILLING_EATING_FIRST: u32 = 11991;
    pub const G__filling_reply: u32 = 11992;
    pub const G__A_TIME_NAMED: u32 = 11993;
    pub const G__STILL_TO_GET_THERE: u32 = 11994;
    pub const G__the_visit_is_not_arranged: u32 = 11995;
    pub const G_CHILDHOOD_ILLNESSES: u32 = 11996;
    pub const G__ILLNESS_ASK: u32 = 11997;
    pub const G__ILLNESS_AVOID: u32 = 11998;
    pub const G__first_named: u32 = 11999;
    pub const G__childhood_illness: u32 = 12000;
    pub const G__ABSCESS_CARD: u32 = 12001;
    pub const G__abscess_reply: u32 = 12002;
    pub const G__TOOTHACHE_CARD: u32 = 12003;
    pub const G__toothache_reply: u32 = 12004;
    pub const G_ENTRIES: u32 = 12005;
    pub const G_ANSWERS: u32 = 12006;
}


/// The catching answer or the pool answer, whichever was asked, and the treatment after.
pub fn _warts_verrucas(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[{ let o1 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o1) { o1 } else { V::list(vec![]) } }], &[])?)?;
    if { let mut r2 = false;
    'g2: for x3 in rt::iter(&rt::g(n::G__WART_CHANGED_WORDS))? {
    let v_word = x3;
    if rt::contains(&v_words, &v_word)? { r2 = true; break 'g2; }
    }
r2 } {
        return Ok(rt::k(K + 2).clone());
    }
    if { let mut r4 = false;
    'g4: for x5 in rt::iter(&rt::g(n::G__WART_PREGNANT_WORDS))? {
    let v_word = x5;
    if rt::contains(&v_words, &v_word)? { r4 = true; break 'g4; }
    }
r4 } {
        return Ok(rt::k(K + 3).clone());
    }
    if { let mut r6 = false;
    'g6: for x7 in rt::iter(&rt::g(n::G__WART_CATCHING_WORDS))? {
    let v_word = x7;
    if rt::contains(&v_words, &v_word)? { r6 = true; break 'g6; }
    }
r6 } {
        return Ok(rt::k(K + 4).clone());
    }
    if { let mut r8 = false;
    'g8: for x9 in rt::iter(&rt::g(n::G__WART_SPORT_WORDS))? {
    let v_word = x9;
    if rt::contains(&v_words, &v_word)? { r8 = true; break 'g8; }
    }
r8 } {
        return Ok(rt::k(K + 5).clone());
    }
    return Ok(rt::k(K + 6).clone());
}
static SIG__warts_verrucas: rt::Sig = rt::Sig { name: "_warts_verrucas", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the socket in the line is the wall's, not the one a tooth leaves.
pub fn _a_socket_in_a_mouth(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o13 = rt::get(&{ let o15 = v_understood.clone(); if rt::truthy(&o15) { o15 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o13) { o13 } else { { let o10 = rt::get(&{ let o12 = v_understood.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 7 /*  */).clone() } } } }))?)?], &[])?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l16: Vec<V> = Vec::new();
        for x17 in rt::iter(&{ let o18 = rt::get(&{ let o20 = v_understood.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 10).clone() } })? {
        let v_word = x17;
        l16.push(rt::str(&v_word));
        }
l16 })?)?;
    }
    if !rt::contains(&v_text, rt::k(K + 11 /* socket */))? {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 12 /* \\beyes?\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r21 = false;
    'g21: for x22 in rt::iter(&rt::g(n::G__A_MOUTH_ABOUT_IT))? {
    let v_word = x22;
    if rt::contains(&rt::add(&rt::add(rt::k(K + 0 /*   */), &v_text)?, rt::k(K + 0 /*   */))?, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r21 = true; break 'g21; }
    }
r21 }));
}
static SIG__a_socket_in_a_mouth: rt::Sig = rt::Sig { name: "_a_socket_in_a_mouth", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The one thing to do about the thing they asked about, after a tooth has come out.
pub fn _after_a_tooth_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_says = V::Undef;
    v_text = rt::lower(&{ let o23 = rt::get(&{ let o25 = v_understood.clone(); if rt::truthy(&o25) { o25 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 7 /*  */).clone() } })?;
    v_words = rt::b(B::set, &[rt::split(&rt::method(&rt::method(&rt::method(&v_text, "replace", &[rt::k(K + 13 /* ? */).clone(), rt::k(K + 0 /*   */).clone()], &[])?, "replace", &[rt::k(K + 14 /* , */).clone(), rt::k(K + 0 /*   */).clone()], &[])?, "replace", &[rt::k(K + 15 /* . */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?], &[])?;
    v_says = { static SIG: rt::Sig = rt::Sig { name: "says", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_text = v_text.clone(); let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    return Ok(V::Bool({ let mut r26 = false;
    'g26: for x27 in rt::iter(&v_options)? {
    let v_option = x27;
    if rt::truthy(&if (rt::contains(&v_option, rt::k(K + 0 /*   */))? || rt::contains(&v_option, rt::k(K + 16 /* - */))?) { V::Bool(rt::contains(&v_text, &v_option)?) } else { V::Bool({ let mut r28 = false;
    'g28: for x29 in rt::iter(&v_words)? {
    let v_word = x29;
    if rt::truthy(&rt::method(&v_word, "startswith", &[v_option.clone()], &[])?) { r28 = true; break 'g28; }
    }
r28 }) }) { r26 = true; break 'g26; }
    }
r26 }));
}) };
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 17 /* smok */).clone(), rt::k(K + 18 /* vape */).clone(), rt::k(K + 19 /* vaping */).clone(), rt::k(K + 20 /* e-cigarette */).clone(), rt::k(K + 21 /* ecigarette */).clone(), rt::k(K + 22 /* cigarette */).clone(), rt::k(K + 23 /* weed */).clone(), rt::k(K + 24 /* joint */).clone()], &[])?) {
        return Ok(rt::k(K + 25).clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 26 /* rins */).clone(), rt::k(K + 27 /* mouthwash */).clone(), rt::k(K + 28 /* salt water */).clone(), rt::k(K + 29 /* saltwater */).clone(), rt::k(K + 30 /* salt-water */).clone(), rt::k(K + 31 /* swill */).clone(), rt::k(K + 32 /* gargl */).clone()], &[])?) {
        return Ok(rt::k(K + 33).clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 34 /* exercis */).clone(), rt::k(K + 35 /* gym */).clone(), rt::k(K + 36 /* run */).clone(), rt::k(K + 37 /* runn */).clone(), rt::k(K + 38 /* lift */).clone(), rt::k(K + 39 /* weights */).clone(), rt::k(K + 40 /* swim */).clone(), rt::k(K + 41 /* football */).clone(), rt::k(K + 42 /* cycl */).clone(), rt::k(K + 43 /* training */).clone(), rt::k(K + 44 /* workout */).clone(), rt::k(K + 45 /* work out */).clone(), rt::k(K + 46 /* sport */).clone()], &[])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 47), &rt::g(n::G__SOCKET))?, rt::k(K + 48))?);
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 49 /* collects food */).clone(), rt::k(K + 50 /* collect food */).clone(), rt::k(K + 51 /* food gets stuck */).clone(), rt::k(K + 52 /* gets stuck */).clone(), rt::k(K + 53 /* traps food */).clone(), rt::k(K + 54 /* trapped food */).clone(), rt::k(K + 55 /* bit of food */).clone(), rt::k(K + 56 /* bits of food */).clone(), rt::k(K + 57 /* food stuck */).clone()], &[])?) {
        return Ok(rt::k(K + 58).clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 59 /* after a week */).clone(), rt::k(K + 60 /* a week after */).clone(), rt::k(K + 61 /* a week later */).clone(), rt::k(K + 62 /* week later */).clone(), rt::k(K + 63 /* for a week */).clone(), rt::k(K + 64 /* weeks after */).clone(), rt::k(K + 65 /* two weeks */).clone(), rt::k(K + 66 /* ten days */).clone(), rt::k(K + 67 /* 10 days */).clone(), rt::k(K + 68 /* fortnight */).clone(), rt::k(K + 69 /* last week */).clone(), rt::k(K + 70 /* last month */).clone(), rt::k(K + 71 /* not healing */).clone(), rt::k(K + 72 /* not healed */).clone(), rt::k(K + 73 /* hasnt healed */).clone(), rt::k(K + 74 /* hasn't healed */).clone(), rt::k(K + 75 /* not getting better */).clone(), rt::k(K + 76 /* getting worse */).clone(), rt::k(K + 77 /* worse not better */).clone()], &[])?) {
        return Ok(rt::k(K + 78).clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 79 /* alcohol */).clone(), rt::k(K + 80 /* beer */).clone(), rt::k(K + 81 /* wine */).clone(), rt::k(K + 82 /* pint */).clone(), rt::k(K + 83 /* vodka */).clone(), rt::k(K + 84 /* spirits */).clone(), rt::k(K + 85 /* get drunk */).clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 86), &rt::g(n::G__SOCKET))?);
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 87 /* eat */).clone(), rt::k(K + 88 /* ate */).clone(), rt::k(K + 89 /* eating */).clone(), rt::k(K + 90 /* food */).clone(), rt::k(K + 91 /* chew */).clone(), rt::k(K + 92 /* chewing */).clone(), rt::k(K + 93 /* what can i drink */).clone(), rt::k(K + 94 /* can i drink */).clone(), rt::k(K + 95 /* coffee */).clone(), rt::k(K + 96 /* tea */).clone(), rt::k(K + 97 /* fizzy */).clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 98), &rt::g(n::G__SOCKET))?);
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 99 /* bleed */).clone(), rt::k(K + 100 /* bled */).clone(), rt::k(K + 101 /* blood */).clone()], &[])?) {
        return Ok(rt::k(K + 102).clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 103 /* dry socket */).clone(), rt::k(K + 104 /* tastes bad */).clone(), rt::k(K + 105 /* taste bad */).clone(), rt::k(K + 106 /* bad taste */).clone(), rt::k(K + 107 /* foul taste */).clone(), rt::k(K + 108 /* tastes foul */).clone(), rt::k(K + 109 /* tastes horrible */).clone(), rt::k(K + 110 /* tastes awful */).clone(), rt::k(K + 111 /* smells bad */).clone(), rt::k(K + 112 /* smell bad */).clone(), rt::k(K + 113 /* throbbing */).clone(), rt::k(K + 114 /* throb */).clone(), rt::k(K + 77 /* worse not better */).clone(), rt::k(K + 76 /* getting worse */).clone(), rt::k(K + 115 /* more painful */).clone()], &[])?) {
        return Ok(rt::k(K + 116).clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 117 /* cant taste */).clone(), rt::k(K + 118 /* can't taste */).clone(), rt::k(K + 119 /* cannot taste */).clone(), rt::k(K + 120 /* no taste */).clone(), rt::k(K + 121 /* lost my taste */).clone(), rt::k(K + 122 /* numb */).clone(), rt::k(K + 123 /* numbness */).clone(), rt::k(K + 124 /* tingling */).clone(), rt::k(K + 125 /* tingles */).clone(), rt::k(K + 126 /* still asleep */).clone()], &[])?) {
        return Ok(rt::k(K + 127).clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 128 /* stiff */).clone(), rt::k(K + 129 /* cant open */).clone(), rt::k(K + 130 /* can't open */).clone(), rt::k(K + 131 /* cannot open */).clone(), rt::k(K + 132 /* lockjaw */).clone(), rt::k(K + 133 /* lock jaw */).clone(), rt::k(K + 134 /* sore jaw */).clone(), rt::k(K + 135 /* jaw ache */).clone(), rt::k(K + 136 /* jaw aches */).clone(), rt::k(K + 137 /* jaw hurts */).clone(), rt::k(K + 138 /* jaw is */).clone()], &[])?) {
        return Ok(rt::k(K + 139).clone());
    }
    if (rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 140 /* how long */).clone(), rt::k(K + 141 /* how soon */).clone(), rt::k(K + 142 /* how much time */).clone()], &[])?) && rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 143 /* take */).clone(), rt::k(K + 144 /* takes */).clone(), rt::k(K + 145 /* last */).clone(), rt::k(K + 146 /* lasts */).clone(), rt::k(K + 147 /* appointment */).clone(), rt::k(K + 148 /* procedure */).clone(), rt::k(K + 149 /* surgery */).clone(), rt::k(K + 150 /* in the chair */).clone()], &[])?) && !rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 151 /* heal */).clone(), rt::k(K + 152 /* healing */).clone(), rt::k(K + 153 /* healed */).clone(), rt::k(K + 154 /* ache */).clone(), rt::k(K + 155 /* aches */).clone(), rt::k(K + 156 /* pain */).clone(), rt::k(K + 157 /* sore */).clone(), rt::k(K + 158 /* swell */).clone(), rt::k(K + 159 /* swelling */).clone(), rt::k(K + 160 /* bruis */).clone(), rt::k(K + 122 /* numb */).clone()], &[])?)) {
        return Ok(rt::add(rt::k(K + 161), &rt::g(n::G__SOCKET))?);
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 151 /* heal */).clone(), rt::k(K + 140 /* how long */).clone(), rt::k(K + 162 /* normal */).clone(), rt::k(K + 163 /* days */).clone(), rt::k(K + 164 /* weeks */).clone(), rt::k(K + 165 /* week */).clone(), rt::k(K + 166 /* still */).clone()], &[])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 167), &rt::g(n::G__SOCKET))?, rt::k(K + 168))?);
    }
    return Ok(rt::add(&rt::g(n::G__SOCKET), rt::k(K + 169))?);
}
static SIG__after_a_tooth_out: rt::Sig = rt::Sig { name: "_after_a_tooth_out", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The skin-that-tears card, or the itch card, chosen from the line typed.
pub fn _vulval_skin(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 170 /* [^a-z0-9' -]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o30 = rt::get(&v_understood, rt::k(K + 8 /* text */))?; if rt::truthy(&o30) { o30 } else { rt::k(K + 7 /*  */).clone() } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G__WHITE_SKIN), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__LICHEN_CARD));
    }
    return Ok(rt::g(n::G__VULVAL_ITCH_CARD));
}
static SIG__vulval_skin: rt::Sig = rt::Sig { name: "_vulval_skin", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The appointment answer, or the same answer with the eating time in front of it.
pub fn _filling_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o31 = rt::get(&{ let o33 = v_reading.clone(); if rt::truthy(&o33) { o33 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 7 /*  */).clone() } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__FILLING_WHEN), "search", &[v_said.clone()], &[])?) || rt::contains(&v_said, rt::k(K + 171 /* something to eat */))?) {
        return Ok(rt::add(&rt::g(n::G_FILLING_EATING_FIRST), &rt::g(n::G_FILLING_APPOINTMENT))?);
    }
    return Ok(rt::g(n::G_FILLING_APPOINTMENT));
}
static SIG__filling_reply: rt::Sig = rt::Sig { name: "_filling_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True unless the line names a time for a visit it does not say it still has to arrange.
pub fn _the_visit_is_not_arranged(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o35 = rt::get(&v_understood, rt::k(K + 9 /* clean */))?; if rt::truthy(&o35) { o35 } else { { let o34 = rt::get(&v_understood, rt::k(K + 8 /* text */))?; if rt::truthy(&o34) { o34 } else { rt::k(K + 7 /*  */).clone() } } } });
    if !rt::truthy(&rt::method(&rt::g(n::G__A_TIME_NAMED), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__STILL_TO_GET_THERE), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_visit_is_not_arranged: rt::Sig = rt::Sig { name: "_the_visit_is_not_arranged", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The row whose name comes earliest in the line, or None.
pub fn _first_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_table = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_name = V::Undef;
    let mut v_at = V::Undef;
    v_best = V::None;
    'l37: for x36 in rt::iter(&v_table)? {
        let w38 = x36;
        let u38 = rt::unpack(&w38, 2)?;
        v_names = u38[0].clone();
        v_reply = u38[1].clone();
        'l40: for x39 in rt::iter(&v_names)? {
            v_name = x39;
            v_at = rt::method(&v_said, "find", &[v_name.clone()], &[])?;
            if (rt::ge(&v_at, &V::Int(0))? && (rt::is_none(&v_best) || rt::lt(&v_at, &rt::index(&v_best, &V::Int(0))?)?)) {
                v_best = V::tuple(vec![v_at.clone(), v_reply.clone()]);
            }
        }
    }
    return Ok(if rt::truthy(&v_best) { rt::index(&v_best, &V::Int(1))? } else { V::None });
}
static SIG__first_named: rt::Sig = rt::Sig { name: "_first_named", params: &["table", "said"], positional: 2, vararg: false, kwarg: false };

pub fn _childhood_illness(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o44 = rt::get(&{ let o46 = v_understood.clone(); if rt::truthy(&o46) { o46 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o44) { o44 } else { { let o41 = rt::get(&{ let o43 = v_understood.clone(); if rt::truthy(&o43) { o43 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o41) { o41 } else { rt::k(K + 7 /*  */).clone() } } } }))?;
    return Ok(self::_first_named(&[rt::g(n::G_CHILDHOOD_ILLNESSES), v_said.clone()])?);
}
static SIG__childhood_illness: rt::Sig = rt::Sig { name: "_childhood_illness", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _abscess_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let _ = rt::import_from(crate::knowledge::health::ID, "tablets_for_a_pregnancy")?;
    return Ok(crate::knowledge::health::tablets_for_a_pregnancy(&[rt::g(n::G__ABSCESS_CARD), v_understood.clone()])?);
}
static SIG__abscess_reply: rt::Sig = rt::Sig { name: "_abscess_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _toothache_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let _ = rt::import_from(crate::knowledge::health::ID, "tablets_for_a_pregnancy")?;
    return Ok(crate::knowledge::health::tablets_for_a_pregnancy(&[rt::g(n::G__TOOTHACHE_CARD), v_understood.clone()])?);
}
static SIG__toothache_reply: rt::Sig = rt::Sig { name: "_toothache_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ASK_ABOUT, rt::import_from(crate::knowledge::lookup::ID, "ASK_ABOUT")?);
    rt::gset(n::G_TOOTH_OR_GUM, rt::import_from(crate::knowledge::lookup::ID, "TOOTH_OR_GUM")?);
    rt::gset(n::G_TOOTH_OUT, rt::import_from(crate::knowledge::lookup::ID, "TOOTH_OUT")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_URGENT, rt::k(K + 172).clone());
    rt::gset(n::G__FILLING_FOOD, rt::k(K + 173).clone());
    rt::gset(n::G__SOCKET, rt::k(K + 174).clone());
    rt::gset(n::G__WART_SPORT_WORDS, rt::k(K + 175).clone());
    rt::gset(n::G__WART_CATCHING_WORDS, rt::k(K + 176).clone());
    rt::gset(n::G__WART_CHANGED_WORDS, rt::k(K + 177).clone());
    rt::gset(n::G__WART_PREGNANT_WORDS, rt::k(K + 178).clone());
    rt::gset(n::G__warts_verrucas, rt::def(&SIG__warts_verrucas, vec![], self::_warts_verrucas));
    rt::gset(n::G__A_MOUTH_ABOUT_IT, rt::add(&rt::g_checked(n::G_TOOTH_OR_GUM, "TOOTH_OR_GUM")?, rt::k(K + 179))?);
    rt::gset(n::G__a_socket_in_a_mouth, rt::def(&SIG__a_socket_in_a_mouth, vec![], self::_a_socket_in_a_mouth));
    rt::gset(n::G__after_a_tooth_out, rt::def(&SIG__after_a_tooth_out, vec![], self::_after_a_tooth_out));
    rt::gset(n::G__VULVAL_ITCH_CARD, rt::k(K + 180).clone());
    rt::gset(n::G__WHITE_SKIN, rt::pattern(rt::k(K + 181), &V::Int(0))?);
    rt::gset(n::G__LICHEN_CARD, rt::k(K + 182).clone());
    rt::gset(n::G__vulval_skin, rt::def(&SIG__vulval_skin, vec![], self::_vulval_skin));
    rt::gset(n::G__FILLING_EATING, rt::k(K + 183).clone());
    rt::gset(n::G__FILLING_WHEN, rt::pattern(rt::k(K + 184), &V::Int(2))?);
    rt::gset(n::G_FILLING_APPOINTMENT, rt::k(K + 185).clone());
    rt::gset(n::G_FILLING_EATING_FIRST, rt::k(K + 186).clone());
    rt::gset(n::G__filling_reply, rt::def(&SIG__filling_reply, vec![], self::_filling_reply));
    rt::gset(n::G__A_TIME_NAMED, rt::pattern(rt::k(K + 187), &V::Int(2))?);
    rt::gset(n::G__STILL_TO_GET_THERE, rt::pattern(rt::k(K + 188), &V::Int(2))?);
    rt::gset(n::G__the_visit_is_not_arranged, rt::def(&SIG__the_visit_is_not_arranged, vec![], self::_the_visit_is_not_arranged));
    rt::gset(n::G_CHILDHOOD_ILLNESSES, rt::k(K + 189).clone());
    rt::gset(n::G__ILLNESS_ASK, rt::k(K + 190).clone());
    rt::gset(n::G__ILLNESS_AVOID, rt::k(K + 191).clone());
    rt::gset(n::G__first_named, rt::def(&SIG__first_named, vec![], self::_first_named));
    rt::gset(n::G__childhood_illness, rt::def(&SIG__childhood_illness, vec![], self::_childhood_illness));
    rt::gset(n::G__ABSCESS_CARD, rt::k(K + 192).clone());
    rt::gset(n::G__abscess_reply, rt::def(&SIG__abscess_reply, vec![], self::_abscess_reply));
    rt::gset(n::G__TOOTHACHE_CARD, rt::k(K + 193).clone());
    rt::gset(n::G__toothache_reply, rt::def(&SIG__toothache_reply, vec![], self::_toothache_reply));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i47: Vec<V> = Vec::new();
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 194 /* mouth-ulcers */).clone(), V::tuple(vec![rt::k(K + 195).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 196))?]), rt::k(K + 197).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 198))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 199 /* athletes-foot */).clone(), V::tuple(vec![rt::k(K + 200).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 201))?]), rt::k(K + 202).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 203))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 204 /* eczema */).clone(), V::tuple(vec![rt::k(K + 205).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 206))?]), rt::k(K + 207).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 208))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 209 /* head-lice */).clone(), V::tuple(vec![rt::k(K + 210).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 211))?]), rt::k(K + 212).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 213))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 214 /* insect-bites */).clone(), V::tuple(vec![rt::k(K + 215).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 216))?]), rt::k(K + 217).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 218))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 219 /* warts-verrucas */).clone(), V::tuple(vec![rt::k(K + 220).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 221))?]), rt::g(n::G__warts_verrucas), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 222))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 223 /* toothache */).clone(), V::tuple(vec![rt::k(K + 224).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 225))?]), rt::g(n::G__toothache_reply), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 226))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 227 /* bleeding-gums */).clone(), V::tuple(vec![rt::k(K + 228).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 229))?]), rt::k(K + 230).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 231))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 232 /* dental-infection */).clone(), rt::k(K + 233).clone(), rt::g(n::G__abscess_reply), rt::k(K + 234).clone(), V::Int(3), rt::k(K + 235).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 236 /* dental-filling-lost */).clone(), rt::k(K + 237).clone(), rt::k(K + 238).clone(), rt::add(&rt::g_checked(n::G__FILLING_FOOD, "_FILLING_FOOD")?, rt::k(K + 239))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 240 /* dental-filling-needed */).clone(), rt::k(K + 241).clone(), rt::k(K + 242).clone(), rt::g_checked(n::G__FILLING_FOOD, "_FILLING_FOOD")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 243 /* dental-filling-cost */).clone(), rt::k(K + 244).clone(), rt::k(K + 245).clone(), rt::g_checked(n::G__FILLING_FOOD, "_FILLING_FOOD")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 246 /* dental-filling-lifespan */).clone(), rt::k(K + 247).clone(), rt::k(K + 248).clone(), rt::add(&rt::g_checked(n::G__FILLING_FOOD, "_FILLING_FOOD")?, rt::k(K + 249))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 250 /* dental-filling-question */).clone(), rt::k(K + 251).clone(), rt::g(n::G__filling_reply), rt::g_checked(n::G__FILLING_FOOD, "_FILLING_FOOD")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 252 /* dental-dentures-loose */).clone(), rt::k(K + 253).clone(), rt::k(K + 254).clone(), rt::k(K + 255).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 256 /* dental-crown-cost */).clone(), rt::k(K + 257).clone(), rt::k(K + 258).clone(), rt::k(K + 259).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 260 /* hair-loss-minoxidil */).clone(), V::tuple(vec![rt::k(K + 261).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 262))?]), rt::k(K + 263).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 264))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 265 /* flu-at-home */).clone(), V::tuple(vec![rt::k(K + 266).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 267))?]), rt::k(K + 268).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 269))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 270 /* nausea */).clone(), V::tuple(vec![rt::k(K + 271).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 272))?]), rt::k(K + 273).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 274))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 275 /* cystitis */).clone(), V::tuple(vec![rt::k(K + 276).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 277))?]), rt::k(K + 278).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 279))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 280 /* burning-when-peeing */).clone(), rt::k(K + 281).clone(), rt::k(K + 282).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 283))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 284 /* threadworms */).clone(), V::tuple(vec![rt::k(K + 285).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 286))?]), rt::k(K + 287).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 288))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 289 /* vulval-itch */).clone(), rt::k(K + 290).clone(), rt::g(n::G__vulval_skin), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 291))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 292 /* thrush */).clone(), V::tuple(vec![rt::k(K + 293).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 294))?]), rt::k(K + 295).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 296))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 297 /* sensitive-teeth */).clone(), V::tuple(vec![rt::k(K + 298).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 299))?]), rt::k(K + 300).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 301))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 302 /* bad-breath */).clone(), V::tuple(vec![rt::k(K + 303).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 304))?]), rt::k(K + 305).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 306))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 307 /* garlic-breath */).clone(), rt::k(K + 308).clone(), rt::k(K + 309).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 310))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 311 /* wisdom-tooth */).clone(), V::tuple(vec![rt::k(K + 312).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 313))?]), rt::k(K + 314).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 315))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 316 /* after-a-tooth-out */).clone(), rt::k(K + 317).clone(), rt::g(n::G__after_a_tooth_out), rt::k(K + 318).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_socket_in_a_mouth), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 319 /* dentist-avoidance */).clone(), rt::k(K + 320).clone(), rt::k(K + 321).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 322))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_visit_is_not_arranged), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 323 /* jock-itch */).clone(), V::tuple(vec![rt::k(K + 324).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 325))?]), rt::k(K + 326).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 327))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 328 /* prickly-heat */).clone(), V::tuple(vec![rt::k(K + 329).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 330))?]), rt::k(K + 331).clone(), rt::add(&rt::g_checked(n::G_URGENT, "URGENT")?, rt::k(K + 332))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i47.push(crate::knowledge::lookup::entry(&[rt::k(K + 333 /* childhood-illness */).clone(), V::tuple(vec![V::tuple({ let mut l48: Vec<V> = Vec::new();
    for x49 in rt::iter(&rt::g_checked(n::G_CHILDHOOD_ILLNESSES, "CHILDHOOD_ILLNESSES")?)? {
    let u50 = rt::unpack(&x49, 2)?;
    let v_names = u50[0].clone();
    let v__ = u50[1].clone();
    for x51 in rt::iter(&v_names)? {
    let v_name = x51;
    l48.push(v_name.clone());
    }
    }
l48 }), rt::k(K + 334).clone()]), rt::g(n::G__childhood_illness), rt::g_checked(n::G__ILLNESS_AVOID, "_ILLNESS_AVOID")?, V::Int(2), rt::g_checked(n::G__ILLNESS_ASK, "_ILLNESS_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i47 }));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ANSWERS, rt::k(K + 335).clone());
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
