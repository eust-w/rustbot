//! Generated from `bot/knowledge/notable.py` by tools/py2rs.py.
//!
//! The people and numbers in the news: who holds an office, who plays a part, how big a city is.
//!
//! These are the questions whose answer is a name or a figure rather than a method, and nobody in the
//! tree answered them. Asked on main, every one of these got a shrug or a card about something else:
//!
//!     who is the prime minister      -> "I'm not sure about that one, sorry"
//!     who is the king                -> the same
//!     who plays iron man             -> the same
//!     who plays harry potter         -> "Harry Potter is by JK Rowling" (the author's answer)
//!     who plays sherlock holmes      -> "Sherlock Holmes is by Arthur Conan Doyle" (the same)
//!     how many people live in manchester  -> "That's beyond what I know well"
//!
//! So there are three tables here, and each is keyed by meaning rather than by wording: the office
//! (`uk-prime-minister`, `us-president`), the part (`plays-iron-man`, `plays-batman`), the city
//! (`population-london`, `population-paris`). The words that ask the question - "who", "plays", "how
//! many people" - are shared by every row in their table, so one row answers "who is the prime
//! minister", "who's the PM" and "is starmer still prime minister" without three keys.
//!
//! Two things make this safe to have. **Dated facts are written as the appointment, not as "now".**
//! "Keir Starmer, in office since July 2024" stays true after the next election in a way that "the
//! current prime minister" does not; every reply that can change says when it started and, where it
//! is known, when it must change next. And **the neighbouring rows are held out.** A king on a
//! chessboard, a B&B, a burger, a lion and a prom are not the monarch; the vice president is not the
//! president; "who wrote Harry Potter" is the author's answer and this domain answers only the
//! playing of the part. Each `avoid` list is the specific letter-shaped line the entry would
//! otherwise take, and the bare words are kept out of them, because a bare `avoid` word vetoes the
//! whole row and has to be judged by the commonest line that contains it.
//!
//! `ANSWERS` names the three topic ids these lines are read as, all of them ids another domain
//! already declares, so the union answers.py publishes does not change.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 229;
const K: u32 = 39572;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 19439;
    pub const G_ANSWERS: u32 = 19440;
    pub const G_ENTRIES: u32 = 19441;
    pub const G__row: u32 = 19442;
    pub const G_WHO: u32 = 19443;
    pub const G_CAST: u32 = 19444;
    pub const G_OTHER_PLACES: u32 = 19445;
    pub const G_CROWD: u32 = 19446;
    pub const G_CITIES: u32 = 19447;
    pub const G__city: u32 = 19448;
    pub const G__fact: u32 = 19449;
    pub const G_LEADER_WORDS: u32 = 19450;
    pub const G_LEADERS: u32 = 19451;
    pub const G__LEADER_AVOID: u32 = 19452;
    pub const G__place: u32 = 19453;
    pub const G__row_data: u32 = 19454;
    pub const G__words: u32 = 19455;
    pub const G__reply: u32 = 19456;
    pub const G__extra: u32 = 19457;
    pub const G_LEADERS_SECOND: u32 = 19458;
    pub const G__name: u32 = 19459;
    pub const G__offices: u32 = 19460;
}


/// Keep one entry. `entry()` builds it and returns it; the domain needs the list.
pub fn _row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_args = a[0].clone();
    let mut v_kwargs = a[1].clone();
    let _ = rt::method(&rt::g(n::G_ENTRIES), "append", &[rt::call(&rt::g(crate::knowledge::lookup::n::G_entry), &{ let mut i1: Vec<V> = Vec::new();
i1.extend(rt::collect(&v_args)?); i1 }, &{ let mut w2: Vec<(&'static str, V)> = Vec::new(); w2.extend(rt::keywords(&v_kwargs)?); w2 })?], &[])?;
    Ok(V::None)
}
static SIG__row: rt::Sig = rt::Sig { name: "_row", params: &[], positional: 0, vararg: true, kwarg: true };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![]));
    rt::gset(n::G__row, rt::def(&SIG__row, vec![], self::_row));
    rt::gset(n::G_WHO, rt::k(K + 1).clone());
    rt::gset(n::G_CAST, rt::k(K + 2).clone());
    rt::gset(n::G_OTHER_PLACES, rt::b(B::tuple, &[rt::split(rt::k(K + 3))?], &[])?);
    rt::gset(n::G_CROWD, rt::k(K + 4).clone());
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 5 /* uk-prime-minister */).clone(), V::tuple(vec![rt::k(K + 6).clone(), rt::g_checked(n::G_WHO, "WHO")?]), rt::k(K + 7).clone()], &[("bias", V::Int(2)), ("avoid", rt::add(rt::k(K + 8), &rt::g_checked(n::G_OTHER_PLACES, "OTHER_PLACES")?)?)])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 9 /* uk-monarch */).clone(), V::tuple(vec![rt::k(K + 10).clone(), rt::g_checked(n::G_WHO, "WHO")?]), rt::k(K + 11).clone()], &[("bias", V::Int(2)), ("avoid", rt::add(rt::k(K + 12), &rt::g_checked(n::G_OTHER_PLACES, "OTHER_PLACES")?)?)])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 13 /* us-president */).clone(), V::tuple(vec![rt::k(K + 14).clone(), rt::g_checked(n::G_WHO, "WHO")?]), rt::k(K + 15).clone()], &[("bias", V::Int(1)), ("avoid", rt::add(rt::k(K + 16), &rt::g_checked(n::G_OTHER_PLACES, "OTHER_PLACES")?)?)])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 17 /* us-vice-president */).clone(), V::tuple(vec![rt::k(K + 18).clone(), rt::g_checked(n::G_WHO, "WHO")?]), rt::k(K + 19).clone()], &[("bias", V::Int(3)), ("avoid", rt::g_checked(n::G_OTHER_PLACES, "OTHER_PLACES")?)])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 20 /* uk-chancellor */).clone(), V::tuple(vec![rt::k(K + 21).clone(), rt::g_checked(n::G_WHO, "WHO")?]), rt::k(K + 22).clone()], &[("bias", V::Int(2)), ("avoid", rt::add(rt::k(K + 23), &rt::g_checked(n::G_OTHER_PLACES, "OTHER_PLACES")?)?)])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 24 /* scotland-first-minister */).clone(), rt::k(K + 25).clone(), rt::k(K + 26).clone()], &[("bias", V::Int(2)), ("avoid", rt::add(rt::k(K + 27), &rt::g_checked(n::G_OTHER_PLACES, "OTHER_PLACES")?)?)])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 28 /* wales-first-minister */).clone(), rt::k(K + 29).clone(), rt::k(K + 30).clone()], &[("bias", V::Int(2)), ("avoid", rt::g_checked(n::G_OTHER_PLACES, "OTHER_PLACES")?)])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 31 /* ni-first-minister */).clone(), rt::k(K + 32).clone(), rt::k(K + 33).clone()], &[("bias", V::Int(2)), ("avoid", V::tuple({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&rt::g_checked(n::G_OTHER_PLACES, "OTHER_PLACES")?)? {
    let v_word = x4;
    if !!rt::contains(rt::k(K + 34), &v_word)? { continue; }
    l3.push(v_word.clone());
    }
l3 }))])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 35 /* first-minister-which */).clone(), V::tuple(vec![rt::k(K + 36).clone(), rt::g_checked(n::G_WHO, "WHO")?])], &[("bias", V::Int(0)), ("ask", rt::k(K + 37).clone()), ("reply", rt::k(K + 38).clone()), ("avoid", rt::k(K + 39).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 40 /* home-secretary */).clone(), V::tuple(vec![rt::k(K + 41).clone(), rt::g_checked(n::G_WHO, "WHO")?]), rt::k(K + 42).clone()], &[("bias", V::Int(2)), ("avoid", rt::g_checked(n::G_OTHER_PLACES, "OTHER_PLACES")?)])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 43 /* london-mayor */).clone(), V::tuple(vec![rt::k(K + 44).clone(), rt::g_checked(n::G_WHO, "WHO")?]), rt::k(K + 45).clone()], &[("bias", V::Int(3)), ("avoid", rt::g_checked(n::G_OTHER_PLACES, "OTHER_PLACES")?)])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 46 /* pope */).clone(), V::tuple(vec![rt::k(K + 47).clone(), rt::g_checked(n::G_WHO, "WHO")?]), rt::k(K + 48).clone()], &[("bias", V::Int(2)), ("avoid", rt::k(K + 49).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 50 /* plays-iron-man */).clone(), V::tuple(vec![rt::k(K + 51).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 52).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 53).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 54 /* plays-batman */).clone(), V::tuple(vec![rt::k(K + 55).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 56).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 57).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 58 /* plays-batman-dark-knight */).clone(), rt::k(K + 59).clone(), rt::k(K + 60).clone()], &[("bias", V::Int(6)), ("ask", rt::k(K + 61).clone()), ("avoid", rt::k(K + 62).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 63 /* plays-thor */).clone(), V::tuple(vec![rt::k(K + 64).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 65).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 66).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 67 /* plays-captain-america */).clone(), V::tuple(vec![rt::k(K + 68).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 69).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 70).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 71 /* plays-spider-man */).clone(), V::tuple(vec![rt::k(K + 72).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 73).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 74).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 75 /* plays-wonder-woman */).clone(), V::tuple(vec![rt::k(K + 76).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 77).clone()], &[("bias", V::Int(3))])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 78 /* plays-harry-potter */).clone(), V::tuple(vec![rt::k(K + 79).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 80).clone()], &[("bias", V::Int(4)), ("avoid", rt::k(K + 81).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 82 /* plays-sherlock */).clone(), V::tuple(vec![rt::k(K + 83).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 84).clone()], &[("bias", V::Int(4)), ("avoid", rt::k(K + 85).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 86 /* plays-james-bond */).clone(), V::tuple(vec![rt::k(K + 87).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 88).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 89).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 90 /* plays-dumbledore */).clone(), V::tuple(vec![rt::k(K + 91).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 92).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 93).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 94 /* plays-doctor-who */).clone(), V::tuple(vec![rt::k(K + 95).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 96).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 97).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 98 /* plays-shrek */).clone(), V::tuple(vec![rt::k(K + 99).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 100).clone()], &[("bias", V::Int(3))])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 101 /* plays-joker */).clone(), V::tuple(vec![rt::k(K + 102).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 103).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 104).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 105 /* plays-wednesday */).clone(), V::tuple(vec![rt::k(K + 106).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 107).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 108).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 109 /* plays-eleven */).clone(), V::tuple(vec![rt::k(K + 110).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 111).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 112).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 113 /* plays-gollum */).clone(), V::tuple(vec![rt::k(K + 114).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 115).clone()], &[("bias", V::Int(2)), ("avoid", rt::k(K + 116).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 117 /* plays-jack-sparrow */).clone(), V::tuple(vec![rt::k(K + 118).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 119).clone()], &[("bias", V::Int(3))])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 120 /* plays-katniss */).clone(), V::tuple(vec![rt::k(K + 121).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 122).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 123).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 124 /* plays-neo */).clone(), V::tuple(vec![rt::k(K + 125).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 126).clone()], &[("bias", V::Int(3))])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 127 /* plays-harley-quinn */).clone(), V::tuple(vec![rt::k(K + 128).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 129).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 130).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 131 /* plays-john-wick */).clone(), V::tuple(vec![rt::k(K + 132).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 133 /* Keanu Reeves plays John Wick, in all four films (2014-2023). */).clone()], &[("bias", V::Int(3))])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 134 /* plays-elsa */).clone(), V::tuple(vec![rt::k(K + 135).clone(), rt::add(&rt::g_checked(n::G_CAST, "CAST")?, rt::k(K + 136))?]), rt::k(K + 137).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 138).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 139 /* plays-hermione */).clone(), V::tuple(vec![rt::k(K + 140).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 141).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 142).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 143 /* plays-ron */).clone(), V::tuple(vec![rt::k(K + 144).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 145).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 146).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 147 /* plays-snape */).clone(), V::tuple(vec![rt::k(K + 148).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 149).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 142).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 150 /* plays-homer-simpson */).clone(), V::tuple(vec![rt::k(K + 151).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 152).clone()], &[("bias", V::Int(4)), ("avoid", rt::k(K + 153).clone())])?;
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 154 /* plays-geralt */).clone(), V::tuple(vec![rt::k(K + 155).clone(), rt::g_checked(n::G_CAST, "CAST")?]), rt::k(K + 156).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 157).clone())])?;
    rt::gset(n::G_CITIES, rt::k(K + 158).clone());
    'l6: for x5 in rt::iter(&rt::method(&rt::g_checked(n::G_CITIES, "CITIES")?, "items", &[], &[])?)? {
        let w7 = x5;
        let u7 = rt::unpack(&w7, 2)?;
        rt::gset(n::G__city, u7[0].clone());
        rt::gset(n::G__fact, u7[1].clone());
        let _ = rt::call(&rt::g(n::G__row), &[{ let mut s8 = String::new(); s8.push_str("population-"); rt::push_str(&mut s8, &rt::method(&rt::g_checked(n::G__city, "_city")?, "replace", &[rt::k(K + 159 /*   */).clone(), rt::k(K + 160 /* - */).clone()], &[])?); V::from(s8) }, V::tuple(vec![rt::g_checked(n::G__city, "_city")?, rt::g_checked(n::G_CROWD, "CROWD")?]), rt::g_checked(n::G__fact, "_fact")?], &[("avoid", rt::k(K + 161).clone())])?;
    }
    rt::gset(n::G__city, V::Undef);
    rt::gset(n::G__fact, V::Undef);
    let _ = rt::call(&rt::g(n::G__row), &[rt::k(K + 162 /* eu-commission-president */).clone(), V::tuple(vec![rt::k(K + 163).clone(), rt::g_checked(n::G_WHO, "WHO")?]), rt::k(K + 164).clone()], &[("bias", V::Int(2)), ("avoid", rt::k(K + 165).clone())])?;
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_LEADER_WORDS, rt::k(K + 166).clone());
    rt::gset(n::G_LEADERS, rt::k(K + 167).clone());
    rt::gset(n::G__LEADER_AVOID, rt::k(K + 168).clone());
    'l10: for x9 in rt::iter(&rt::method(&rt::g_checked(n::G_LEADERS, "LEADERS")?, "items", &[], &[])?)? {
        let w11 = x9;
        let u11 = rt::unpack(&w11, 2)?;
        rt::gset(n::G__place, u11[0].clone());
        rt::gset(n::G__row_data, u11[1].clone());
        let p12_0 = rt::index(&rt::g_checked(n::G__row_data, "_row_data")?, &V::Int(0))?;
        let p12_1 = rt::index(&rt::g_checked(n::G__row_data, "_row_data")?, &V::Int(1))?;
        rt::gset(n::G__words, p12_0);
        rt::gset(n::G__reply, p12_1);
        rt::gset(n::G__extra, if rt::gt(&V::int(rt::len(&rt::g_checked(n::G__row_data, "_row_data")?)?), &V::Int(2))? { rt::index(&rt::g_checked(n::G__row_data, "_row_data")?, &V::Int(2))? } else { rt::k(K + 169).clone() });
        let _ = rt::call(&rt::g(n::G__row), &[rt::add(rt::k(K + 170 /* leader- */), &rt::method(&rt::g_checked(n::G__place, "_place")?, "replace", &[rt::k(K + 159 /*   */).clone(), rt::k(K + 160 /* - */).clone()], &[])?)?, V::tuple(vec![rt::g_checked(n::G__words, "_words")?, rt::g_checked(n::G_LEADER_WORDS, "LEADER_WORDS")?]), rt::g_checked(n::G__reply, "_reply")?], &[("avoid", rt::add(&rt::g_checked(n::G__LEADER_AVOID, "_LEADER_AVOID")?, &rt::b(B::tuple, &[rt::g_checked(n::G__extra, "_extra")?], &[])?)?)])?;
    }
    rt::gset(n::G__place, V::Undef);
    rt::gset(n::G__row_data, V::Undef);
    rt::gset(n::G__words, V::Undef);
    rt::gset(n::G__reply, V::Undef);
    rt::gset(n::G__extra, V::Undef);
    rt::gset(n::G_LEADERS_SECOND, rt::k(K + 171).clone());
    'l14: for x13 in rt::iter(&rt::method(&rt::g_checked(n::G_LEADERS_SECOND, "LEADERS_SECOND")?, "items", &[], &[])?)? {
        let w15 = x13;
        let u15 = rt::unpack(&w15, 2)?;
        rt::gset(n::G__name, u15[0].clone());
        rt::gset(n::G__row_data, u15[1].clone());
        let p16_0 = rt::index(&rt::g_checked(n::G__row_data, "_row_data")?, &V::Int(0))?;
        let p16_1 = rt::index(&rt::g_checked(n::G__row_data, "_row_data")?, &V::Int(1))?;
        let p16_2 = rt::index(&rt::g_checked(n::G__row_data, "_row_data")?, &V::Int(2))?;
        rt::gset(n::G__words, p16_0);
        rt::gset(n::G__offices, p16_1);
        rt::gset(n::G__reply, p16_2);
        rt::gset(n::G__extra, if rt::gt(&V::int(rt::len(&rt::g_checked(n::G__row_data, "_row_data")?)?), &V::Int(3))? { rt::index(&rt::g_checked(n::G__row_data, "_row_data")?, &V::Int(3))? } else { rt::k(K + 169).clone() });
        let _ = rt::call(&rt::g(n::G__row), &[rt::g_checked(n::G__name, "_name")?, V::tuple(vec![rt::g_checked(n::G__words, "_words")?, rt::g_checked(n::G__offices, "_offices")?]), rt::g_checked(n::G__reply, "_reply")?], &[("bias", V::Int(1)), ("avoid", rt::add(&rt::g_checked(n::G__LEADER_AVOID, "_LEADER_AVOID")?, &rt::b(B::tuple, &[rt::g_checked(n::G__extra, "_extra")?], &[])?)?)])?;
    }
    rt::gset(n::G__name, V::Undef);
    rt::gset(n::G__row_data, V::Undef);
    rt::gset(n::G__words, V::Undef);
    rt::gset(n::G__offices, V::Undef);
    rt::gset(n::G__reply, V::Undef);
    rt::gset(n::G__extra, V::Undef);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
