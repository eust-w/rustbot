//! Generated from `bot/knowledge/eithers.py` by tools/py2rs.py.
//!
//! A choice between two everyday things: which one, and why.
//!
//! The answers lane owns this domain. "brown or white bread", "tumble dryer or airer", "should I
//! get the LED bulbs or the halogens" and "which is better, an air fryer or a slow cooker" are
//! questions people send all the time, and the knowledge base had no answer for most of them: the
//! composer was left to pick a side on its own, and it picked badly or shrugged ("Halogen", "White
//! bread. I wouldn't spend another minute on it - both work", "Premium petrol").
//!
//! None of these is a matter of taste. For most pairs one side is cheaper to run, quicker, kinder
//! on the joints or does a job the other cannot, and a friend answers with the pick and the reason.
//! So this domain is one table of picks, keyed on both halves of the pair (never on "or" alone, so
//! a line that merely mentions two things is left to the domain that knows them) plus a choice word.
//!
//! It is a domain of its own rather than a part of bot/knowledge/opinions.py because the rarity
//! bonus the lookup gives a key word counts the entries in its own domain: with these rows inside
//! opinions.py, "tea" and "coffee" stopped being rare words there and "tea or coffee, which is
//! better for you" lost its own comparison to a card about roast dates. One table of pairs, apart
//! from the tables of single things.
//!
//! A pair that already had a good, longer answer is not here on purpose - fresh against frozen
//! vegetables, gas against induction, tap water against bottled, dried against fresh herbs, iPhone
//! against Samsung, cats against dogs. Those answers say more than a pick and a reason, and a row
//! here would take the line off them.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 171;
const K: u32 = 21134;

/// Where this module keeps its names.
pub mod n {
    pub const G__either: u32 = 14481;
    pub const G_ANSWERS: u32 = 14482;
    pub const G_TREE_WORDS: u32 = 14483;
    pub const G__a_christmas_tree: u32 = 14484;
    pub const G_ENTRIES: u32 = 14485;
}


/// The real-or-fake Christmas tree answer, for a line that is about the tree.
pub fn _a_christmas_tree(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_words = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 0 /* words */))? } else { V::None };
    v_text = rt::add(&rt::add(rt::k(K + 1 /*   */), &rt::lower(&rt::method(rt::k(K + 1 /*   */), "join", &[{ let o1 = v_words.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 2).clone() } }], &[])?)?)?, rt::k(K + 1 /*   */))?;
    if !{ let mut r2 = false;
    'g2: for x3 in rt::iter(&rt::g(n::G_TREE_WORDS))? {
    let v_word = x3;
    if rt::contains(&v_text, &rt::add(rt::k(K + 1 /*   */), &v_word)?)? { r2 = true; break 'g2; }
    }
r2 } {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 3).clone());
}
static SIG__a_christmas_tree: rt::Sig = rt::Sig { name: "_a_christmas_tree", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__either, rt::import_from(crate::knowledge::opinions::ID, "_either")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 4).clone());
    rt::gset(n::G_TREE_WORDS, rt::k(K + 5).clone());
    rt::gset(n::G__a_christmas_tree, rt::def(&SIG__a_christmas_tree, vec![], self::_a_christmas_tree));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i4: Vec<V> = Vec::new();
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 6 /* white-or-wholemeal-bread */).clone(), rt::k(K + 7).clone(), rt::k(K + 8).clone(), rt::k(K + 9).clone(), rt::k(K + 10).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 11 /* hardback-or-paperback */).clone(), rt::k(K + 12).clone(), rt::k(K + 13).clone(), rt::k(K + 14).clone(), rt::k(K + 15).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 16 /* gym-or-swimming */).clone(), rt::k(K + 17).clone(), rt::k(K + 18).clone(), rt::k(K + 19).clone(), rt::k(K + 20).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 21 /* audiobook-or-paperback */).clone(), rt::k(K + 22).clone(), rt::k(K + 23).clone(), rt::k(K + 24).clone(), rt::k(K + 25).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 26 /* duvet-or-blankets */).clone(), rt::k(K + 27).clone(), rt::k(K + 28).clone(), rt::k(K + 29).clone(), rt::k(K + 30).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 31 /* fitted-or-flat-sheet */).clone(), rt::k(K + 32).clone(), rt::k(K + 33).clone(), rt::k(K + 34).clone(), rt::k(K + 35).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 36 /* white-or-wholemeal-pasta */).clone(), rt::k(K + 37).clone(), rt::k(K + 38).clone(), rt::k(K + 39).clone(), rt::k(K + 40).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 41 /* powder-or-liquid-detergent */).clone(), rt::k(K + 42).clone(), rt::k(K + 43).clone(), rt::k(K + 44).clone(), rt::k(K + 45).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 46 /* kitchen-roll-or-cloth */).clone(), rt::k(K + 47).clone(), rt::k(K + 48).clone(), rt::k(K + 49).clone(), rt::k(K + 50).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 51 /* paper-or-plastic-bag */).clone(), rt::k(K + 52).clone(), rt::k(K + 53).clone(), rt::k(K + 54).clone(), rt::k(K + 55).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 56 /* black-or-green-tea */).clone(), rt::k(K + 57).clone(), rt::k(K + 58).clone(), rt::k(K + 59).clone(), rt::k(K + 60).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 61 /* rice-cooker-or-pan */).clone(), rt::k(K + 62).clone(), rt::k(K + 63).clone(), rt::k(K + 64).clone(), rt::k(K + 65).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 66 /* toaster-or-grill */).clone(), rt::k(K + 67).clone(), rt::k(K + 68).clone(), rt::k(K + 69).clone(), rt::k(K + 70).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 71 /* slow-or-pressure-cooker */).clone(), rt::k(K + 72).clone(), rt::k(K + 73).clone(), rt::k(K + 74).clone(), rt::k(K + 75).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 76 /* air-fryer-or-slow-cooker */).clone(), rt::k(K + 77).clone(), rt::k(K + 72).clone(), rt::k(K + 78).clone(), rt::k(K + 79).clone(), V::Int(3)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 80 /* dishwasher-or-by-hand */).clone(), rt::k(K + 81).clone(), rt::k(K + 82).clone(), rt::k(K + 83).clone(), rt::k(K + 84).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 85 /* tumble-dryer-or-airer */).clone(), rt::k(K + 86).clone(), rt::k(K + 87).clone(), rt::k(K + 88).clone(), rt::k(K + 89).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 90 /* led-or-halogen */).clone(), rt::k(K + 91).clone(), rt::k(K + 92).clone(), rt::k(K + 93).clone(), rt::k(K + 94).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 95 /* regular-or-premium-petrol */).clone(), rt::k(K + 96).clone(), rt::k(K + 97).clone(), rt::k(K + 98).clone(), rt::k(K + 99).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 100 /* real-or-fake-tree */).clone(), rt::k(K + 101).clone(), rt::k(K + 102).clone(), rt::g(n::G__a_christmas_tree), rt::k(K + 103).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 104 /* laminate-or-wood-flooring */).clone(), rt::k(K + 105).clone(), rt::k(K + 106).clone(), rt::k(K + 107).clone(), rt::k(K + 108).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 109 /* push-or-electric-mower */).clone(), rt::k(K + 110).clone(), rt::k(K + 111).clone(), rt::k(K + 112).clone(), rt::k(K + 113).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 114 /* netflix-or-prime */).clone(), rt::k(K + 115).clone(), rt::k(K + 116).clone(), rt::k(K + 117).clone(), rt::k(K + 118).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 119 /* pram-or-carrier */).clone(), rt::k(K + 120).clone(), rt::k(K + 121).clone(), rt::k(K + 122).clone(), rt::k(K + 123).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 124 /* cream-or-milk-in-coffee */).clone(), rt::k(K + 125).clone(), rt::k(K + 126).clone(), rt::k(K + 127).clone(), rt::k(K + 128).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 129 /* milk-or-dark-chocolate */).clone(), rt::k(K + 130).clone(), rt::k(K + 131).clone(), rt::k(K + 132).clone(), rt::k(K + 133).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 134 /* ketchup-or-brown-sauce */).clone(), rt::k(K + 135).clone(), rt::k(K + 136).clone(), rt::k(K + 137).clone(), rt::k(K + 138).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 139 /* microwave-or-oven */).clone(), rt::k(K + 140).clone(), rt::k(K + 141).clone(), rt::k(K + 142).clone(), rt::k(K + 143).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 144 /* dishwasher-tablets-or-powder */).clone(), rt::k(K + 145).clone(), rt::k(K + 146).clone(), rt::k(K + 147).clone(), rt::k(K + 148).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 149 /* bus-or-train-for-a-commute */).clone(), rt::k(K + 150).clone(), rt::k(K + 151).clone(), rt::k(K + 152).clone(), rt::k(K + 153).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 154 /* cloth-nappies-or-disposable */).clone(), rt::k(K + 155).clone(), rt::k(K + 156).clone(), rt::k(K + 157).clone(), rt::k(K + 158).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 159 /* own-brand-or-branded-paracetamol */).clone(), rt::k(K + 160).clone(), rt::k(K + 161).clone(), rt::k(K + 162).clone(), rt::k(K + 163).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 164 /* hedge-trimmer-or-shears */).clone(), rt::k(K + 165).clone(), rt::k(K + 166).clone(), rt::k(K + 167).clone(), rt::k(K + 168).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 169 /* a-coat-or-a-jacket-for-spring */).clone(), rt::k(K + 170).clone(), rt::k(K + 171).clone(), rt::k(K + 172).clone(), rt::k(K + 173).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 174 /* sourdough-or-wholemeal-bread */).clone(), rt::k(K + 175).clone(), rt::k(K + 176).clone(), rt::k(K + 177).clone(), rt::k(K + 178).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 179 /* hot-water-bottle-or-electric-blanket */).clone(), rt::k(K + 180).clone(), rt::k(K + 181).clone(), rt::k(K + 182).clone(), rt::k(K + 183).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 184 /* a-dehumidifier-or-the-windows-open */).clone(), rt::k(K + 185).clone(), rt::k(K + 186).clone(), rt::k(K + 187).clone(), rt::k(K + 188).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 189 /* a-fan-or-air-conditioning */).clone(), rt::k(K + 190).clone(), rt::k(K + 191).clone(), rt::k(K + 192).clone(), rt::k(K + 193).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 194 /* an-induction-hob-or-a-ceramic-one */).clone(), rt::k(K + 195).clone(), rt::k(K + 196).clone(), rt::k(K + 197).clone(), rt::k(K + 198).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 199 /* fresh-chicken-or-frozen */).clone(), rt::k(K + 200).clone(), rt::k(K + 201).clone(), rt::k(K + 202).clone(), rt::k(K + 203).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 204 /* matt-or-gloss-on-the-skirting */).clone(), rt::k(K + 205).clone(), rt::k(K + 206).clone(), rt::k(K + 207).clone(), rt::k(K + 208).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 209 /* lawn-seed-or-turf */).clone(), rt::k(K + 210).clone(), rt::k(K + 211).clone(), rt::k(K + 212).clone(), rt::k(K + 213).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 214 /* a-roller-or-a-brush */).clone(), rt::k(K + 215).clone(), rt::k(K + 216).clone(), rt::k(K + 217).clone(), rt::k(K + 218).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 219 /* walking-boots-or-trail-shoes */).clone(), rt::k(K + 220).clone(), rt::k(K + 221).clone(), rt::k(K + 222).clone(), rt::k(K + 223).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 224 /* instant-coffee-or-ground */).clone(), rt::k(K + 225).clone(), rt::k(K + 226).clone(), rt::k(K + 227).clone(), rt::k(K + 228).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 229 /* butter-or-margarine-in-a-cake */).clone(), rt::k(K + 230).clone(), rt::k(K + 231).clone(), rt::k(K + 232).clone(), rt::k(K + 233).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 234 /* make-bread-or-buy-it */).clone(), rt::k(K + 235).clone(), rt::k(K + 236).clone(), rt::k(K + 237).clone(), rt::k(K + 238).clone(), V::Int(0)])?);
i4.push(crate::knowledge::opinions::_either(&[rt::k(K + 239 /* book-now-or-wait */).clone(), rt::k(K + 240).clone(), rt::k(K + 241).clone(), rt::k(K + 242).clone(), rt::k(K + 243).clone(), V::Int(0)])?); i4 }));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
