//! The runtime against what CPython 3.13 prints with `PYTHONHASHSEED=0`.

use pyrt::rt::{self, B, V};
use pyrt::value::{hash, repr};

fn set(words: &str) -> V {
    rt::b(B::set, &[rt::split(&words.into()).expect("a list")], &[]).expect("a set")
}

fn listed(v: &V) -> String {
    repr(&V::list(rt::collect(v).expect("iterable")))
}

#[test]
fn sets_iterate_in_cpythons_order() {
    let s = set("the quick brown fox jumps over a lazy dog and then some more words come");
    let all =
        "['more', 'and', 'brown', 'come', 'fox', 'then', 'some', 'words', 'the', 'over', 'a', 'quick', 'jumps', 'lazy', 'dog']";
    assert_eq!(listed(&s), all);
    let less = "['more', 'and', 'brown', 'come', 'then', 'some', 'words', 'the', 'over', 'a', 'quick', 'jumps', 'lazy']";
    assert_eq!(listed(&rt::sub(&s, &set("fox dog")).expect("a set")), less);
    assert_eq!(listed(&rt::bit_and(&s, &set("fox dog cat a over")).expect("a set")), "['fox', 'a', 'over', 'dog']");
}

#[test]
fn hashes_are_cpythons() {
    let of = |v: V| hash(&v).expect("hashable");
    assert_eq!(of("abc".into()), -4594863902769663758);
    assert_eq!(of("é".into()), 6047309291227476195);
    assert_eq!(of("日本".into()), 6243316497235261705);
    assert_eq!(of(V::tuple(vec![V::Int(1), "a".into()])), 3906047847676358913);
    assert_eq!(of(V::Float(2.5)), 1152921504606846978);
}

#[test]
fn a_seed_gives_cpythons_choices() {
    let mut r = pyrt::random::Random::from_int(1);
    assert_eq!(r.below(100), 17);
    assert_eq!(r.random(), 0.5692038748222122);
    assert_eq!(r.sample(50, 4), [48, 4, 16, 7]);
}

fn find(pattern: &str, text: &str, group: i64) -> String {
    let p = rt::pattern(&pattern.into(), &V::Int(0)).expect("a pattern");
    let m = rt::method(&p, "search", &[text.into()], &[]).expect("a pattern that compiles");
    if rt::is_none(&m) {
        return "no match".into();
    }
    repr(&rt::method(&m, "group", &[V::Int(group)], &[]).expect("a group"))
}

#[test]
fn patterns_match_as_sre_does() {
    assert_eq!(find(r"(\w+) \1", "it was was not", 1), "'was'");
    assert_eq!(find(r"(?<=no )cat|(?<!no )dog", "no dog, no cat", 0), "'cat'");
    assert_eq!(find(r"(?i)straße", "STRAßE", 0), "'STRAßE'");
    assert_eq!(find(r"(a|ab)(c|bcd)(d*)", "abcd", 2), "'bcd'");
}

#[test]
fn possessive_repeats_give_nothing_back() {
    assert_eq!(find(r"dead(?!\s*+,)", "dead  , then", 0), "no match");
    assert_eq!(find(r"a\s*+ b", "a  b", 0), "no match");
    assert_eq!(find(r"a\s* b", "a  b", 0), "'a  b'");
}

#[test]
fn the_end_position_bounds_an_iteration() {
    let p = rt::pattern(&"but|so".into(), &V::Int(0)).expect("a pattern");
    let args = ["so i love it but no".into(), V::Int(0), V::Int(12)];
    let found = rt::method(&p, "finditer", &args, &[]).expect("matches");
    assert_eq!(rt::collect(&found).expect("iterable").len(), 1);
}

#[test]
fn calls_stop_at_pythons_depth() {
    fn deeper() -> rt::R<()> {
        let _depth = rt::enter()?;
        deeper()
    }
    assert!(deeper().is_err());
    assert!(rt::enter().is_ok());
}
