//! Generated from `bot/knowledge/devices.py` by tools/py2rs.py.
//!
//! Storage on a computer: a Mac and a Windows PC are emptied in different places.
//!
//! `technology`'s storage rows keyed on the bare words "storage", "space" and "free up" and
//! answered with Settings > General > iPhone Storage. That screen does not exist on a Mac or a
//! PC, so the commonest laptop question of all -
//!
//!     how do i free up space on my mac      -> Settings > General > iPhone Storage ...
//!
//! got a phone answer, and "i need to make room on my mac" got nothing at all. A Mac and a PC
//! are also not the same job: a Mac hides photos, iPhone backups and the Bin behind one Storage
//! pane, while Windows puts its leftovers under Temporary files and Storage Sense.
//!
//! So this domain answers one question per machine, and reads the machine out of the line. It
//! passes on a line that names no computer, which leaves the phone rows and everything else in
//! `technology` exactly as they were.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 166;
const K: u32 = 20482;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 14007;
    pub const G_entry: u32 = 14008;
    pub const G_ANSWERS: u32 = 14009;
    pub const G_MAC: u32 = 14010;
    pub const G_PC: u32 = 14011;
    pub const G_ROOM: u32 = 14012;
    pub const G_ASK: u32 = 14013;
    pub const G_PC_ASK: u32 = 14014;
    pub const G_CHECK: u32 = 14015;
    pub const G_HOW_MUCH: u32 = 14016;
    pub const G_NOT_STORAGE: u32 = 14017;
    pub const G_GLASS: u32 = 14018;
    pub const G_HOUSE: u32 = 14019;
    pub const G_PHONE: u32 = 14020;
    pub const G_OTHER: u32 = 14021;
    pub const G_MAC_SPACE: u32 = 14022;
    pub const G_PC_SPACE: u32 = 14023;
    pub const G_BOTH_SPACE: u32 = 14024;
    pub const G_BOTH_CHECK: u32 = 14025;
    pub const G_MAC_CHECK: u32 = 14026;
    pub const G_PC_CHECK: u32 = 14027;
    pub const G_SD_CARD_COPY: u32 = 14028;
    pub const G_SD_CARD_BUY: u32 = 14029;
    pub const G__BUYING_A_CARD: u32 = 14030;
    pub const G__CARD_INTO_A_DEVICE: u32 = 14031;
    pub const G__A_CARD_BEING_CHOSEN: u32 = 14032;
    pub const G__A_CARD_ASK: u32 = 14033;
    pub const G__CARD_IN_IPHONE: u32 = 14034;
    pub const G__CARD_IN_ANDROID: u32 = 14035;
    pub const G__CARD_IN_TABLET: u32 = 14036;
    pub const G__CARD_IN_SWITCH: u32 = 14037;
    pub const G__CARD_IN_LAPTOP: u32 = 14038;
    pub const G__DEVICE_OF_THE_CARD: u32 = 14039;
    pub const G__CARD_IN_DEVICE: u32 = 14040;
    pub const G__CARD_NOT_READ: u32 = 14041;
    pub const G__CARD_NOT_READING: u32 = 14042;
    pub const G__CARD_FULL_IN_A_PHONE: u32 = 14043;
    pub const G__NO_SLOT: u32 = 14044;
    pub const G__NO_CARD_SLOT: u32 = 14045;
    pub const G__the_device_of_the_card: u32 = 14046;
    pub const G__sd_card: u32 = 14047;
    pub const G__text: u32 = 14048;
    pub const G__names_mac: u32 = 14049;
    pub const G__names_pc: u32 = 14050;
    pub const G__DISK_WORDS: u32 = 14051;
    pub const G__names_a_disk: u32 = 14052;
    pub const G__asking_how_much: u32 = 14053;
    pub const G__mac_space: u32 = 14054;
    pub const G__pc_space: u32 = 14055;
    pub const G_SD_CARD: u32 = 14056;
    pub const G_SIM_CARD: u32 = 14057;
    pub const G_CARD_ROOM: u32 = 14058;
    pub const G_SIM_NOT_THIS: u32 = 14059;
    pub const G__FOOD_NOT_A_MACHINE: u32 = 14060;
    pub const G__stands_down_for_food: u32 = 14061;
    pub const G_WHERE_I_AM: u32 = 14062;
    pub const G_SHARE_IT: u32 = 14063;
    pub const G_NOT_WHERE_I_AM: u32 = 14064;
    pub const G__ASKS_TO_STOP_SHARING: u32 = 14065;
    pub const G__not_asking_to_stop: u32 = 14066;
    pub const G__ASKS_HOW_IT_WORKS: u32 = 14067;
    pub const G_WHO_KNOWS: u32 = 14068;
    pub const G__ASKS_HOW_THEY_KNOW: u32 = 14069;
    pub const G__ASKS_WHETHER_TO_SHARE: u32 = 14070;
    pub const G_SHARE_STEPS: u32 = 14071;
    pub const G__the_said: u32 = 14072;
    pub const G__asks_whether_to_share: u32 = 14073;
    pub const G_HOW_THEY_KNOW: u32 = 14074;
    pub const G__ASKS_WHO_CAN_SEE: u32 = 14075;
    pub const G__ASKS_FOR_THE_STEPS: u32 = 14076;
    pub const G__asks_who_can_see: u32 = 14077;
    pub const G__format_sharing_where_i_am: u32 = 14078;
    pub const G__not_asking_whether_to_share: u32 = 14079;
    pub const G__not_asking_how_they_know: u32 = 14080;
    pub const G__asks_how_they_know: u32 = 14081;
    pub const G__not_asking_how_it_works: u32 = 14082;
    pub const G__not_a_sharing_ask: u32 = 14083;
    pub const G_SOCIAL: u32 = 14084;
    pub const G_NOT_SOCIAL: u32 = 14085;
    pub const G__unfriend_or_block: u32 = 14086;
    pub const G_ENTRIES: u32 = 14087;
}


/// Which device the card is going into, or None when the line names no device.
pub fn _the_device_of_the_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_words = V::Undef;
    'l2: for x1 in rt::iter(&rt::b(B::enumerate, &[rt::g(n::G__DEVICE_OF_THE_CARD)], &[])?)? {
        let w3 = x1;
        let u3 = rt::unpack(&w3, 2)?;
        v_index = u3[0].clone();
        v_words = u3[1].clone();
        if { let mut r4 = false;
        'g4: for x5 in rt::iter(&v_words)? {
        let v_word = x5;
        if rt::contains(&v_text, &v_word)? { r4 = true; break 'g4; }
        }
r4 } {
            return Ok(rt::index(&rt::g(n::G__CARD_IN_DEVICE), &v_index)?);
        }
    }
    return Ok(V::None);
}
static SIG__the_device_of_the_card: rt::Sig = rt::Sig { name: "_the_device_of_the_card", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A full card wants its photos copied off; a card being chosen wants a size and a speed.
pub fn _sd_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_in_a_device = V::Undef;
    v_text = self::_text(&[v_understood.clone()])?;
    if { let mut r6 = false;
    'g6: for x7 in rt::iter(&rt::g(n::G__NO_SLOT))? {
    let v_word = x7;
    if rt::contains(&v_text, &v_word)? { r6 = true; break 'g6; }
    }
r6 } {
        return Ok(rt::g(n::G__NO_CARD_SLOT));
    }
    if { let mut r8 = false;
    'g8: for x9 in rt::iter(&rt::g(n::G__CARD_NOT_READ))? {
    let v_word = x9;
    if rt::contains(&v_text, &v_word)? { r8 = true; break 'g8; }
    }
r8 } {
        return Ok(rt::g(n::G__CARD_NOT_READING));
    }
    v_in_a_device = self::_the_device_of_the_card(&[v_text.clone()])?;
    if rt::truthy(&v_in_a_device) {
        if ({ let mut r10 = false;
        'g10: for x11 in rt::iter(rt::k(K + 0))? {
        let v_word = x11;
        if rt::contains(&v_text, &v_word)? { r10 = true; break 'g10; }
        }
r10 } && (rt::contains(&v_text, rt::k(K + 1 /* phone */))? || rt::contains(&v_text, rt::k(K + 2 /* android */))? || rt::contains(&v_text, rt::k(K + 3 /* samsung */))? || rt::contains(&v_text, rt::k(K + 4 /* tablet */))? || rt::contains(&v_text, rt::k(K + 5 /* galaxy */))? || rt::contains(&v_text, rt::k(K + 6 /* pixel */))?)) {
            return Ok(rt::g(n::G__CARD_FULL_IN_A_PHONE));
        }
        return Ok(v_in_a_device.clone());
    }
    if ({ let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::g(n::G__BUYING_A_CARD))? {
    let v_word = x13;
    if rt::contains(&v_text, &v_word)? { r12 = true; break 'g12; }
    }
r12 } && !{ let mut r14 = false;
    'g14: for x15 in rt::iter(rt::k(K + 7))? {
    let v_word = x15;
    if rt::contains(&v_text, &v_word)? { r14 = true; break 'g14; }
    }
r14 }) {
        return Ok(rt::g(n::G_SD_CARD_BUY));
    }
    return Ok(rt::g(n::G_SD_CARD_COPY));
}
static SIG__sd_card: rt::Sig = rt::Sig { name: "_sd_card", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(rt::lower(&rt::join(rt::k(K + 8 /*   */), { let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&V::tuple(vec![rt::get(&v_understood, rt::k(K + 9 /* text */))?, rt::get(&v_understood, rt::k(K + 10 /* clean */))?]))? {
    let v_part = x17;
    l16.push(rt::str(&{ let o18 = v_part.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 11 /*  */).clone() } }));
    }
l16 })?)?);
}
static SIG__text: rt::Sig = rt::Sig { name: "_text", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _names_mac(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = self::_text(&[v_understood.clone()])?;
    return Ok(V::Bool({ let mut r19 = false;
    'g19: for x20 in rt::iter(&rt::g(n::G_MAC))? {
    let v_word = x20;
    if (rt::contains(&rt::add(rt::k(K + 8 /*   */), &v_text)?, &rt::add(rt::k(K + 8 /*   */), &v_word)?)? || rt::truthy(&rt::method(&v_text, "startswith", &[v_word.clone()], &[])?)) { r19 = true; break 'g19; }
    }
r19 }));
}
static SIG__names_mac: rt::Sig = rt::Sig { name: "_names_mac", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _names_pc(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = self::_text(&[v_understood.clone()])?;
    return Ok(V::Bool({ let mut r21 = false;
    'g21: for x22 in rt::iter(&rt::g(n::G_PC))? {
    let v_word = x22;
    if !!rt::eq_str(&v_word, "disk") { continue; }
    if (rt::contains(&rt::add(rt::k(K + 8 /*   */), &v_text)?, &rt::add(rt::k(K + 8 /*   */), &v_word)?)? || rt::truthy(&rt::method(&v_text, "startswith", &[v_word.clone()], &[])?)) { r21 = true; break 'g21; }
    }
r21 }));
}
static SIG__names_pc: rt::Sig = rt::Sig { name: "_names_pc", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _names_a_disk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = self::_text(&[v_understood.clone()])?;
    return Ok(V::Bool({ let mut r23 = false;
    'g23: for x24 in rt::iter(&rt::g(n::G__DISK_WORDS))? {
    let v_word = x24;
    if rt::contains(&v_text, &v_word)? { r23 = true; break 'g23; }
    }
r23 }));
}
static SIG__names_a_disk: rt::Sig = rt::Sig { name: "_names_a_disk", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _asking_how_much(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = self::_text(&[v_understood.clone()])?;
    return Ok(V::Bool({ let mut r25 = false;
    'g25: for x26 in rt::iter(&rt::g(n::G_CHECK))? {
    let v_word = x26;
    if rt::contains(&v_text, &v_word)? { r25 = true; break 'g25; }
    }
r25 }));
}
static SIG__asking_how_much: rt::Sig = rt::Sig { name: "_asking_how_much", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _mac_space(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if !rt::truthy(&self::_names_mac(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    return Ok(if rt::truthy(&self::_asking_how_much(&[v_understood.clone()])?) { rt::g(n::G_MAC_CHECK) } else { rt::g(n::G_MAC_SPACE) });
}
static SIG__mac_space: rt::Sig = rt::Sig { name: "_mac_space", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _pc_space(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_how_much = V::Undef;
    if !(rt::truthy(&self::_names_pc(&[v_understood.clone()])?) || rt::truthy(&self::_names_mac(&[v_understood.clone()])?) || rt::truthy(&self::_names_a_disk(&[v_understood.clone()])?)) {
        return Ok(V::None);
    }
    v_how_much = self::_asking_how_much(&[v_understood.clone()])?;
    if (rt::truthy(&self::_names_mac(&[v_understood.clone()])?) && !rt::truthy(&self::_names_pc(&[v_understood.clone()])?)) {
        return Ok(if rt::truthy(&v_how_much) { rt::g(n::G_MAC_CHECK) } else { rt::g(n::G_MAC_SPACE) });
    }
    if !rt::truthy(&self::_names_pc(&[v_understood.clone()])?) {
        return Ok(if rt::truthy(&v_how_much) { rt::g(n::G_BOTH_CHECK) } else { rt::g(n::G_BOTH_SPACE) });
    }
    return Ok(if rt::truthy(&v_how_much) { rt::g(n::G_PC_CHECK) } else { rt::g(n::G_PC_SPACE) });
}
static SIG__pc_space: rt::Sig = rt::Sig { name: "_pc_space", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A Mac entry, with the food words added to its stay-away list.
pub fn _stands_down_for_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    if !{ let mut r27 = false;
    'g27: for x28 in rt::iter(&rt::getattr(&v_one, "key")?)? {
    let v_part = x28;
    if (rt::isa(&v_part, &[B::tuple]) && rt::contains(&v_part, rt::k(K + 13 /* mac */))?) { r27 = true; break 'g27; }
    }
r27 } {
        return Ok(v_one.clone());
    }
    let w31 = rt::add(&rt::getattr(&v_one, "avoid")?, &V::tuple({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&rt::g(n::G__FOOD_NOT_A_MACHINE))? {
    let v_word = x30;
    if !!rt::contains(&rt::getattr(&v_one, "avoid")?, &v_word)? { continue; }
    l29.push(v_word.clone());
    }
l29 }))?;
    rt::setattr(&v_one, "avoid", w31)?;
    return Ok(v_one.clone());
}
static SIG__stands_down_for_food: rt::Sig = rt::Sig { name: "_stands_down_for_food", params: &["one"], positional: 1, vararg: false, kwarg: false };

/// True unless the line asks for sharing to stop, which the turn-off row answers.
pub fn _not_asking_to_stop(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o33 = rt::get(&v_understood, rt::k(K + 9 /* text */))?; if rt::truthy(&o33) { o33 } else { { let o32 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 11 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 8 /*   */), "join", &[{ let o34 = rt::get(&v_understood, rt::k(K + 15 /* words */))?; if rt::truthy(&o34) { o34 } else { rt::k(K + 14).clone() } }], &[])?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ASKS_TO_STOP_SHARING), "search", &[rt::str(&v_said)], &[])?)));
}
static SIG__not_asking_to_stop: rt::Sig = rt::Sig { name: "_not_asking_to_stop", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line's own words, from whichever reading a callable is handed.
pub fn _the_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_said = V::Undef;
    if rt::is_none(&v_understood) {
        return Ok(rt::k(K + 11 /*  */).clone());
    }
    if rt::isa(&v_understood, &[B::dict]) {
        'l36: for x35 in rt::iter(rt::k(K + 16))? {
            v_key = x35;
            if rt::truthy(&rt::get(&v_understood, &v_key)?) {
                return Ok(rt::str(&rt::index(&v_understood, &v_key)?));
            }
        }
        return Ok(rt::join(rt::k(K + 8 /*   */), { let mut l37: Vec<V> = Vec::new();
        for x38 in rt::iter(&{ let o39 = rt::get(&v_understood, rt::k(K + 15 /* words */))?; if rt::truthy(&o39) { o39 } else { rt::k(K + 14).clone() } })? {
        let v_w = x38;
        l37.push(rt::str(&v_w));
        }
l37 })?);
    }
    'l41: for x40 in rt::iter(rt::k(K + 17))? {
        v_key = x40;
        v_said = rt::b(B::getattr_, &[v_understood.clone(), v_key.clone(), rt::k(K + 11 /*  */).clone()], &[])?;
        if rt::truthy(&v_said) {
            return Ok(rt::str(&v_said));
        }
    }
    return Ok(rt::str(&v_understood));
}
static SIG__the_said: rt::Sig = rt::Sig { name: "_the_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks whether to share rather than how.
pub fn _asks_whether_to_share(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ASKS_WHETHER_TO_SHARE), "search", &[self::_the_said(&[v_understood.clone()])?], &[])?)));
}
static SIG__asks_whether_to_share: rt::Sig = rt::Sig { name: "_asks_whether_to_share", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks who can already see where the person is.
pub fn _asks_who_can_see(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_said(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_FOR_THE_STEPS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ASKS_WHO_CAN_SEE), "search", &[v_said.clone()], &[])?)));
}
static SIG__asks_who_can_see: rt::Sig = rt::Sig { name: "_asks_who_can_see", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The steps for sharing where you are, or what the shape of the share is when the line asks
/// whether to. "should i share my location on a dating app" is a judgement, and it used to reach
/// a dating-invitation card, and "is it safe to share my location with someone i met online" a
/// one-off virtual card, both of them other rows reading the word "share": a how-to does not
/// answer a whether-to. The setting decides how much a person sees, not whether to trust them,
/// so say that much and leave the weighing to them.
pub fn _format_sharing_where_i_am(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_asks_who_can_see(&[v_understood.clone()])?) {
        return Ok(rt::g(n::G_HOW_THEY_KNOW));
    }
    if rt::truthy(&self::_asks_whether_to_share(&[v_understood.clone()])?) {
        return Ok(rt::k(K + 18).clone());
    }
    return Ok(rt::g(n::G_SHARE_STEPS));
}
static SIG__format_sharing_where_i_am: rt::Sig = rt::Sig { name: "_format_sharing_where_i_am", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless the line asks whether to share rather than how.
pub fn _not_asking_whether_to_share(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o43 = rt::get(&v_understood, rt::k(K + 9 /* text */))?; if rt::truthy(&o43) { o43 } else { { let o42 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o42) { o42 } else { rt::k(K + 11 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 8 /*   */), "join", &[{ let o44 = rt::get(&v_understood, rt::k(K + 15 /* words */))?; if rt::truthy(&o44) { o44 } else { rt::k(K + 14).clone() } }], &[])?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ASKS_WHETHER_TO_SHARE), "search", &[rt::str(&v_said)], &[])?)));
}
static SIG__not_asking_whether_to_share: rt::Sig = rt::Sig { name: "_not_asking_whether_to_share", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line asks how somebody came to know where the person is.
pub fn _not_asking_how_they_know(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o46 = rt::get(&v_understood, rt::k(K + 9 /* text */))?; if rt::truthy(&o46) { o46 } else { { let o45 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o45) { o45 } else { rt::k(K + 11 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 8 /*   */), "join", &[{ let o47 = rt::get(&v_understood, rt::k(K + 15 /* words */))?; if rt::truthy(&o47) { o47 } else { rt::k(K + 14).clone() } }], &[])?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ASKS_HOW_THEY_KNOW), "search", &[rt::str(&v_said)], &[])?)));
}
static SIG__not_asking_how_they_know: rt::Sig = rt::Sig { name: "_not_asking_how_they_know", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True only when the line asks how somebody came to know where the person is.
pub fn _asks_how_they_know(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::_not_asking_how_they_know(&[v_understood.clone()])?)));
}
static SIG__asks_how_they_know: rt::Sig = rt::Sig { name: "_asks_how_they_know", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line asks how the phone knows, which the satellites card answers.
pub fn _not_asking_how_it_works(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o49 = rt::get(&v_understood, rt::k(K + 9 /* text */))?; if rt::truthy(&o49) { o49 } else { { let o48 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o48) { o48 } else { rt::k(K + 11 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 8 /*   */), "join", &[{ let o50 = rt::get(&v_understood, rt::k(K + 15 /* words */))?; if rt::truthy(&o50) { o50 } else { rt::k(K + 14).clone() } }], &[])?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ASKS_HOW_IT_WORKS), "search", &[rt::str(&v_said)], &[])?)));
}
static SIG__not_asking_how_it_works: rt::Sig = rt::Sig { name: "_not_asking_how_it_works", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The stand-downs the sharing row needs: not the opposite ask, not a how-do-they-know,
/// and not the how-it-works one.
///
/// "who can see my location" is the one exception to the first: it says nothing about turning
/// anything on, and the card that answers it is the one that lists who can already see and how
/// to take each name off, which is the same help the turn-off row gives from the other end.
pub fn _not_a_sharing_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if rt::truthy(&self::_asks_who_can_see(&[v_understood.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o52 = self::_not_asking_to_stop(&[v_understood.clone()])?; if !rt::truthy(&o52) { o52 } else { { let o51 = self::_not_asking_how_they_know(&[v_understood.clone()])?; if !rt::truthy(&o51) { o51 } else { self::_not_asking_how_it_works(&[v_understood.clone()])? } } } });
}
static SIG__not_a_sharing_ask: rt::Sig = rt::Sig { name: "_not_a_sharing_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The button that was asked for first, then the other one, then how far it goes.
///
/// "how do i unfollow my ex" was led with Unfriend, which is one step further than the
/// question and ends the friendship, so the verb the person used decides the order.
pub fn _unfriend_or_block(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_unfollow = V::Undef;
    let mut v_block = V::Undef;
    let mut v_unfriend = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = { let o54 = rt::get(&v_understood, rt::k(K + 9 /* text */))?; if rt::truthy(&o54) { o54 } else { { let o53 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o53) { o53 } else { rt::k(K + 11 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::join(rt::k(K + 8 /*   */), { let mut l55: Vec<V> = Vec::new();
        for x56 in rt::iter(&{ let o57 = rt::get(&v_understood, rt::k(K + 15 /* words */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 14).clone() } })? {
        let v_w = x56;
        l55.push(rt::str(&v_w));
        }
l55 })?;
    }
    v_line = rt::lower(&rt::str(&v_said))?;
    v_unfollow = rt::b(B::re_search, &[rt::k(K + 19 /* \\bunfollow */).clone(), v_line.clone()], &[])?;
    v_block = rt::b(B::re_search, &[rt::k(K + 20 /* \\bblock(?:ed|ing)?\\b */).clone(), v_line.clone()], &[])?;
    v_unfriend = rt::b(B::re_search, &[rt::k(K + 21 /* \\b(?:unfriend|defriend|remove (?:a )?friend) */).clone(), v_line.clone()], &[])?;
    if (rt::truthy(&v_unfollow) && !rt::truthy(&v_unfriend)) {
        return Ok(rt::k(K + 22).clone());
    }
    if (rt::truthy(&v_block) && !rt::truthy(&v_unfriend)) {
        return Ok(rt::k(K + 23).clone());
    }
    return Ok(rt::k(K + 24).clone());
}
static SIG__unfriend_or_block: rt::Sig = rt::Sig { name: "_unfriend_or_block", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 25).clone());
    rt::gset(n::G_MAC, rt::k(K + 26).clone());
    rt::gset(n::G_PC, rt::k(K + 27).clone());
    rt::gset(n::G_ROOM, rt::k(K + 28).clone());
    rt::gset(n::G_ASK, rt::k(K + 29).clone());
    rt::gset(n::G_PC_ASK, rt::k(K + 30).clone());
    rt::gset(n::G_CHECK, rt::k(K + 31).clone());
    rt::gset(n::G_HOW_MUCH, rt::k(K + 32).clone());
    rt::gset(n::G_NOT_STORAGE, rt::k(K + 33).clone());
    rt::gset(n::G_GLASS, rt::k(K + 34).clone());
    rt::gset(n::G_HOUSE, rt::add(rt::k(K + 35), &rt::g_checked(n::G_GLASS, "GLASS")?)?);
    rt::gset(n::G_PHONE, rt::k(K + 36).clone());
    rt::gset(n::G_OTHER, rt::k(K + 37).clone());
    rt::gset(n::G_MAC_SPACE, rt::k(K + 38).clone());
    rt::gset(n::G_PC_SPACE, rt::k(K + 39).clone());
    rt::gset(n::G_BOTH_SPACE, rt::k(K + 40).clone());
    rt::gset(n::G_BOTH_CHECK, rt::k(K + 41).clone());
    rt::gset(n::G_MAC_CHECK, rt::k(K + 42).clone());
    rt::gset(n::G_PC_CHECK, rt::k(K + 43).clone());
    rt::gset(n::G_SD_CARD_COPY, rt::k(K + 44).clone());
    rt::gset(n::G_SD_CARD_BUY, rt::k(K + 45).clone());
    rt::gset(n::G__BUYING_A_CARD, rt::k(K + 46).clone());
    rt::gset(n::G__CARD_INTO_A_DEVICE, rt::k(K + 47).clone());
    rt::gset(n::G__A_CARD_BEING_CHOSEN, rt::k(K + 48).clone());
    rt::gset(n::G__A_CARD_ASK, rt::k(K + 49).clone());
    rt::gset(n::G__CARD_IN_IPHONE, rt::k(K + 50).clone());
    rt::gset(n::G__CARD_IN_ANDROID, rt::k(K + 51).clone());
    rt::gset(n::G__CARD_IN_TABLET, rt::k(K + 52).clone());
    rt::gset(n::G__CARD_IN_SWITCH, rt::k(K + 53).clone());
    rt::gset(n::G__CARD_IN_LAPTOP, rt::k(K + 54).clone());
    rt::gset(n::G__DEVICE_OF_THE_CARD, rt::k(K + 55).clone());
    rt::gset(n::G__CARD_IN_DEVICE, { let mut d58 = rt::Dict::default();
rt::dict_put(&mut d58, V::Int(0), rt::g_checked(n::G__CARD_IN_SWITCH, "_CARD_IN_SWITCH")?)?;
rt::dict_put(&mut d58, V::Int(1), rt::g_checked(n::G__CARD_IN_IPHONE, "_CARD_IN_IPHONE")?)?;
rt::dict_put(&mut d58, V::Int(2), rt::g_checked(n::G__CARD_IN_LAPTOP, "_CARD_IN_LAPTOP")?)?;
rt::dict_put(&mut d58, V::Int(3), rt::g_checked(n::G__CARD_IN_TABLET, "_CARD_IN_TABLET")?)?;
rt::dict_put(&mut d58, V::Int(4), rt::g_checked(n::G__CARD_IN_ANDROID, "_CARD_IN_ANDROID")?)?;
V::dict(d58) });
    rt::gset(n::G__CARD_NOT_READ, rt::k(K + 56).clone());
    rt::gset(n::G__CARD_NOT_READING, rt::k(K + 57).clone());
    rt::gset(n::G__CARD_FULL_IN_A_PHONE, rt::k(K + 58).clone());
    rt::gset(n::G__NO_SLOT, rt::k(K + 59).clone());
    rt::gset(n::G__NO_CARD_SLOT, rt::k(K + 60).clone());
    rt::gset(n::G__the_device_of_the_card, rt::def(&SIG__the_device_of_the_card, vec![], self::_the_device_of_the_card));
    rt::gset(n::G__sd_card, rt::def(&SIG__sd_card, vec![], self::_sd_card));
    rt::gset(n::G__text, rt::def(&SIG__text, vec![], self::_text));
    rt::gset(n::G__names_mac, rt::def(&SIG__names_mac, vec![], self::_names_mac));
    rt::gset(n::G__names_pc, rt::def(&SIG__names_pc, vec![], self::_names_pc));
    rt::gset(n::G__DISK_WORDS, rt::k(K + 61).clone());
    rt::gset(n::G__names_a_disk, rt::def(&SIG__names_a_disk, vec![], self::_names_a_disk));
    rt::gset(n::G__asking_how_much, rt::def(&SIG__asking_how_much, vec![], self::_asking_how_much));
    rt::gset(n::G__mac_space, rt::def(&SIG__mac_space, vec![], self::_mac_space));
    rt::gset(n::G__pc_space, rt::def(&SIG__pc_space, vec![], self::_pc_space));
    rt::gset(n::G_SD_CARD, rt::k(K + 62).clone());
    rt::gset(n::G_SIM_CARD, rt::k(K + 63).clone());
    rt::gset(n::G_CARD_ROOM, rt::k(K + 64).clone());
    rt::gset(n::G_SIM_NOT_THIS, rt::k(K + 65).clone());
    rt::gset(n::G__FOOD_NOT_A_MACHINE, rt::k(K + 66).clone());
    rt::gset(n::G__stands_down_for_food, rt::def(&SIG__stands_down_for_food, vec![], self::_stands_down_for_food));
    rt::gset(n::G_WHERE_I_AM, rt::k(K + 67).clone());
    rt::gset(n::G_SHARE_IT, rt::k(K + 68).clone());
    rt::gset(n::G_NOT_WHERE_I_AM, rt::k(K + 69).clone());
    rt::gset(n::G__ASKS_TO_STOP_SHARING, rt::pattern(rt::k(K + 70), &V::Int(2))?);
    rt::gset(n::G__not_asking_to_stop, rt::def(&SIG__not_asking_to_stop, vec![], self::_not_asking_to_stop));
    rt::gset(n::G__ASKS_HOW_IT_WORKS, rt::pattern(rt::k(K + 71), &V::Int(2))?);
    rt::gset(n::G_WHO_KNOWS, rt::k(K + 72).clone());
    rt::gset(n::G__ASKS_HOW_THEY_KNOW, rt::pattern(&rt::add(&rt::add(rt::k(K + 73), &rt::method(rt::k(K + 74 /* | */), "join", &[rt::g_checked(n::G_WHO_KNOWS, "WHO_KNOWS")?], &[])?)?, rt::k(K + 75))?, &V::Int(2))?);
    rt::gset(n::G__ASKS_WHETHER_TO_SHARE, rt::pattern(rt::k(K + 76), &V::Int(2))?);
    rt::gset(n::G_SHARE_STEPS, rt::k(K + 77).clone());
    rt::gset(n::G__the_said, rt::def(&SIG__the_said, vec![], self::_the_said));
    rt::gset(n::G__asks_whether_to_share, rt::def(&SIG__asks_whether_to_share, vec![], self::_asks_whether_to_share));
    rt::gset(n::G_HOW_THEY_KNOW, rt::k(K + 78).clone());
    rt::gset(n::G__ASKS_WHO_CAN_SEE, rt::pattern(rt::k(K + 79), &V::Int(2))?);
    rt::gset(n::G__ASKS_FOR_THE_STEPS, rt::pattern(rt::k(K + 80), &V::Int(2))?);
    rt::gset(n::G__asks_who_can_see, rt::def(&SIG__asks_who_can_see, vec![], self::_asks_who_can_see));
    rt::gset(n::G__format_sharing_where_i_am, rt::def(&SIG__format_sharing_where_i_am, vec![], self::_format_sharing_where_i_am));
    rt::gset(n::G__not_asking_whether_to_share, rt::def(&SIG__not_asking_whether_to_share, vec![], self::_not_asking_whether_to_share));
    rt::gset(n::G__not_asking_how_they_know, rt::def(&SIG__not_asking_how_they_know, vec![], self::_not_asking_how_they_know));
    rt::gset(n::G__asks_how_they_know, rt::def(&SIG__asks_how_they_know, vec![], self::_asks_how_they_know));
    rt::gset(n::G__not_asking_how_it_works, rt::def(&SIG__not_asking_how_it_works, vec![], self::_not_asking_how_it_works));
    rt::gset(n::G__not_a_sharing_ask, rt::def(&SIG__not_a_sharing_ask, vec![], self::_not_a_sharing_ask));
    rt::gset(n::G_SOCIAL, rt::k(K + 81).clone());
    rt::gset(n::G_NOT_SOCIAL, rt::k(K + 82).clone());
    rt::gset(n::G__unfriend_or_block, rt::def(&SIG__unfriend_or_block, vec![], self::_unfriend_or_block));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 83 /* share-where-i-am */).clone(), V::tuple(vec![rt::g_checked(n::G_WHERE_I_AM, "WHERE_I_AM")?, rt::g_checked(n::G_SHARE_IT, "SHARE_IT")?]), rt::g(n::G__format_sharing_where_i_am), rt::g_checked(n::G_NOT_WHERE_I_AM, "NOT_WHERE_I_AM")?, V::Int(1), rt::g_checked(n::G_SHARE_IT, "SHARE_IT")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_sharing_ask), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 84 /* how-they-know-where-i-am */).clone(), V::tuple(vec![rt::g_checked(n::G_WHERE_I_AM, "WHERE_I_AM")?, rt::add(&rt::g_checked(n::G_SHARE_IT, "SHARE_IT")?, rt::k(K + 85))?]), rt::g_checked(n::G_HOW_THEY_KNOW, "HOW_THEY_KNOW")?, rt::add(&rt::g_checked(n::G_NOT_WHERE_I_AM, "NOT_WHERE_I_AM")?, rt::k(K + 86))?, V::Int(1), rt::k(K + 87).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_how_they_know), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 88 /* unfriend-or-block-on-social */).clone(), V::tuple(vec![rt::k(K + 89).clone(), rt::g_checked(n::G_SOCIAL, "SOCIAL")?]), rt::g(n::G__unfriend_or_block), rt::g_checked(n::G_NOT_SOCIAL, "NOT_SOCIAL")?, V::Int(1), rt::k(K + 90).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 91 /* mac-storage-full */).clone(), V::tuple(vec![rt::g_checked(n::G_MAC, "MAC")?, rt::g_checked(n::G_ROOM, "ROOM")?, rt::g_checked(n::G_HOW_MUCH, "HOW_MUCH")?]), rt::g(n::G__mac_space), rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_PHONE, "PHONE")?, &rt::g_checked(n::G_OTHER, "OTHER")?)?, &rt::g_checked(n::G_HOUSE, "HOUSE")?)?, rt::k(K + 92))?, &rt::g_checked(n::G_NOT_STORAGE, "NOT_STORAGE")?)?, V::Int(2), rt::g_checked(n::G_MAC, "MAC")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 93 /* pc-storage-full */).clone(), V::tuple(vec![rt::g_checked(n::G_PC, "PC")?, rt::g_checked(n::G_ROOM, "ROOM")?, rt::g_checked(n::G_HOW_MUCH, "HOW_MUCH")?]), rt::g(n::G__pc_space), rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_PHONE, "PHONE")?, &rt::g_checked(n::G_OTHER, "OTHER")?)?, &rt::g_checked(n::G_HOUSE, "HOUSE")?)?, &rt::g_checked(n::G_MAC, "MAC")?)?, &rt::g_checked(n::G_NOT_STORAGE, "NOT_STORAGE")?)?, V::Int(1), rt::g_checked(n::G_PC_ASK, "PC_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 94 /* ssd-vs-hdd */).clone(), rt::k(K + 95).clone(), rt::k(K + 96).clone(), rt::k(K + 97).clone(), V::Int(0), rt::k(K + 98).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 99 /* sd-card-full */).clone(), V::tuple(vec![rt::g_checked(n::G_SD_CARD, "SD_CARD")?, rt::add(&rt::add(&rt::g_checked(n::G_CARD_ROOM, "CARD_ROOM")?, &rt::g_checked(n::G__CARD_INTO_A_DEVICE, "_CARD_INTO_A_DEVICE")?)?, &rt::g_checked(n::G__A_CARD_BEING_CHOSEN, "_A_CARD_BEING_CHOSEN")?)?]), rt::g(n::G__sd_card), rt::k(K + 100).clone(), V::Int(3), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_CARD_ROOM, "CARD_ROOM")?, &rt::g_checked(n::G__CARD_INTO_A_DEVICE, "_CARD_INTO_A_DEVICE")?)?, &rt::g_checked(n::G__A_CARD_BEING_CHOSEN, "_A_CARD_BEING_CHOSEN")?)?, &rt::g_checked(n::G__A_CARD_ASK, "_A_CARD_ASK")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 101 /* sim-card-full */).clone(), V::tuple(vec![rt::g_checked(n::G_SIM_CARD, "SIM_CARD")?, rt::add(&rt::g_checked(n::G_CARD_ROOM, "CARD_ROOM")?, rt::k(K + 102))?]), rt::k(K + 103).clone(), rt::add(&rt::g_checked(n::G_SIM_NOT_THIS, "SIM_NOT_THIS")?, rt::k(K + 104))?, V::Int(2), rt::add(&rt::g_checked(n::G_CARD_ROOM, "CARD_ROOM")?, rt::k(K + 102))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    rt::gset(n::G_ENTRIES, V::list({ let mut l59: Vec<V> = Vec::new();
    for x60 in rt::iter(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?)? {
    let v_one = x60;
    l59.push(self::_stands_down_for_food(&[v_one.clone()])?);
    }
l59 }));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
