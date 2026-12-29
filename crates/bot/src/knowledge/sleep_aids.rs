//! Generated from `bot/knowledge/sleep_aids.py` by tools/py2rs.py.
//!
//! A sleep that depends on a thing in the room is a question about that thing.
//!
//! People say the aid and the sleep in one line: "i cant fall asleep without the telly on",
//! "i need the fan on to get to sleep", "i cant sleep, the light is too bright". The chat
//! module read the first of those as "i can't sleep" and offered the bad-week sympathy pool,
//! and the answers module had no row that named the telly, the fan or the lamp. This domain
//! holds the rows, keyed by the aid, the sleep, the dependence and the complaint.
//!
//! A line that asks about the habit is not the same question: "is it bad to sleep with the tv
//! on" keeps the older `tv-sleep` card, and "how do i get to sleep without my phone" keeps the
//! sleep-hygiene advice, because it asks for a way to stop rather than reporting a dependence.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 265;
const K: u32 = 47136;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 21338;
    pub const G_entry: u32 = 21339;
    pub const G_ANSWERS: u32 = 21340;
    pub const G_SLEEP_AID_SCREENS: u32 = 21341;
    pub const G_SLEEP_AID_SOUNDS: u32 = 21342;
    pub const G_SLEEP_AID_LIGHTS: u32 = 21343;
    pub const G_SLEEP_AID_TELEVISIONS: u32 = 21344;
    pub const G_SLEEP_AID_SLEEP: u32 = 21345;
    pub const G_SLEEP_AID_DEPENDS: u32 = 21346;
    pub const G_SLEEP_AID_NOISES: u32 = 21347;
    pub const G_SLEEP_AID_OUTSIDE: u32 = 21348;
    pub const G_SLEEP_AID_WALL: u32 = 21349;
    pub const G_SLEEP_AID_THROUGH_A_WALL: u32 = 21350;
    pub const G_SLEEP_AID_COMPLAINT: u32 = 21351;
    pub const G_SCREEN_REPLY: u32 = 21352;
    pub const G_TELLY_REPLY: u32 = 21353;
    pub const G_SOUND_REPLY: u32 = 21354;
    pub const G_NOISE_REPLY: u32 = 21355;
    pub const G_LIGHT_REPLY: u32 = 21356;
    pub const G_WALL_REPLY: u32 = 21357;
    pub const G__words: u32 = 21358;
    pub const G__A_SCREEN: u32 = 21359;
    pub const G__A_SOUND: u32 = 21360;
    pub const G__A_LIGHT: u32 = 21361;
    pub const G__A_TELLY: u32 = 21362;
    pub const G__A_SLEEP: u32 = 21363;
    pub const G__A_DEPENDS: u32 = 21364;
    pub const G__A_COMPLAINT: u32 = 21365;
    pub const G__A_NOISE: u32 = 21366;
    pub const G__A_OUTSIDE: u32 = 21367;
    pub const G__A_SOMEONE_ELSES: u32 = 21368;
    pub const G__A_WALL: u32 = 21369;
    pub const G__A_THROUGH_A_WALL: u32 = 21370;
    pub const G_a_sleep_that_needs_a_thing: u32 = 21371;
    pub const G_a_sleep_broken_by_a_noise: u32 = 21372;
    pub const G_a_sleep_broken_by_a_thing_next_door: u32 = 21373;
    pub const G_which_aid: u32 = 21374;
    pub const G_answer_for: u32 = 21375;
    pub const G__the_line_itself: u32 = 21376;
    pub const G__the_noise_line: u32 = 21377;
    pub const G__the_wall_line: u32 = 21378;
    pub const G__the_telly_line: u32 = 21379;
    pub const G_ENTRIES: u32 = 21380;
}


pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    return Ok(rt::b(B::re_compile, &[rt::rem(rt::k(K + 0 /* \\b(?:%s)\\b */), &rt::join(rt::k(K + 1 /* | */), { let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&v_names)? {
    let v_name = x2;
    l1.push(rt::b(B::re_escape, &[v_name.clone()], &[])?);
    }
l1 })?)?, V::Int(2)], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["names"], positional: 1, vararg: false, kwarg: false };

/// True when the line names an aid, the sleep, the dependence and the complaint.
pub fn a_sleep_that_needs_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G__A_SOMEONE_ELSES), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(((rt::truthy(&rt::method(&rt::g(n::G__A_SCREEN), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_SOUND), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_LIGHT), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_TELLY), "search", &[v_said.clone()], &[])?)) && rt::truthy(&rt::method(&rt::g(n::G__A_SLEEP), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_DEPENDS), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_COMPLAINT), "search", &[v_said.clone()], &[])?))));
}
static SIG_a_sleep_that_needs_a_thing: rt::Sig = rt::Sig { name: "a_sleep_that_needs_a_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for a sleep broken by a noise from somewhere else, when no aid is in the room.
pub fn a_sleep_broken_by_a_noise(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o4 = v_text.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 2 /*  */).clone() } });
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_SLEEP), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_COMPLAINT), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_NOISE), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_OUTSIDE), "search", &[v_said.clone()], &[])?))));
}
static SIG_a_sleep_broken_by_a_noise: rt::Sig = rt::Sig { name: "a_sleep_broken_by_a_noise", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when an aid named with the sleep is on the other side of a wall, not in the room.
///
/// "i cant sleep because the tv is on in the next room" names the telly, the sleep and the
/// complaint, but the telly is not theirs to turn off: the answer is about sound through a wall,
/// not about the light and the story keeping their own brain alert.
pub fn a_sleep_broken_by_a_thing_next_door(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 2 /*  */).clone() } });
    return Ok(V::Bool(((rt::truthy(&rt::method(&rt::g(n::G__A_TELLY), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_SCREEN), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_SOUND), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_THROUGH_A_WALL), "search", &[v_said.clone()], &[])?)) && rt::truthy(&rt::method(&rt::g(n::G__A_SLEEP), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_COMPLAINT), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_WALL), "search", &[v_said.clone()], &[])?))));
}
static SIG_a_sleep_broken_by_a_thing_next_door: rt::Sig = rt::Sig { name: "a_sleep_broken_by_a_thing_next_door", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The aid the sleep depends on, or None when the line is not that complaint.
pub fn which_aid(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::truthy(&self::a_sleep_that_needs_a_thing(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_said = rt::str(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 2 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G__A_TELLY), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 3 /* telly */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_SCREEN), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 4 /* screen */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_SOUND), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 5 /* sound */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_LIGHT), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 6 /* light */).clone());
    }
    return Ok(V::None);
}
static SIG_which_aid: rt::Sig = rt::Sig { name: "which_aid", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The card for a sleep that depends on a thing, or None for every other line.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_aid = V::Undef;
    v_reading = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o8 = v_memory.clone(); if rt::truthy(&o8) { o8 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* understood */))? } else { V::None };
    v_said = rt::k(K + 2 /*  */).clone();
    if rt::isa(&v_reading, &[B::dict]) {
        v_said = rt::str(&{ let o10 = rt::get(&v_reading, rt::k(K + 9 /* text */))?; if rt::truthy(&o10) { o10 } else { { let o9 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 2 /*  */).clone() } } } });
    }
    v_aid = self::which_aid(&[{ let o11 = v_said.clone(); if rt::truthy(&o11) { o11 } else { v_text.clone() } }])?;
    if rt::is_none(&v_aid) {
        if rt::truthy(&self::a_sleep_broken_by_a_thing_next_door(&[{ let o12 = v_said.clone(); if rt::truthy(&o12) { o12 } else { v_text.clone() } }])?) {
            return Ok(rt::g(n::G_WALL_REPLY));
        }
        if rt::truthy(&self::a_sleep_broken_by_a_noise(&[{ let o13 = v_said.clone(); if rt::truthy(&o13) { o13 } else { v_text.clone() } }])?) {
            return Ok(rt::g(n::G_NOISE_REPLY));
        }
        return Ok(V::None);
    }
    return Ok(rt::index(&{ let mut d14 = rt::Dict::default();
rt::dict_put(&mut d14, rt::k(K + 3 /* telly */).clone(), rt::g(n::G_TELLY_REPLY))?;
rt::dict_put(&mut d14, rt::k(K + 4 /* screen */).clone(), rt::g(n::G_SCREEN_REPLY))?;
rt::dict_put(&mut d14, rt::k(K + 5 /* sound */).clone(), rt::g(n::G_SOUND_REPLY))?;
rt::dict_put(&mut d14, rt::k(K + 6 /* light */).clone(), rt::g(n::G_LIGHT_REPLY))?;
V::dict(d14) }, &v_aid)?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _the_line_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o18 = rt::get(&{ let o20 = v_understood.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o18) { o18 } else { { let o15 = rt::get(&{ let o17 = v_understood.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 2 /*  */).clone() } } } });
    return Ok(self::a_sleep_that_needs_a_thing(&[v_said.clone()])?);
}
static SIG__the_line_itself: rt::Sig = rt::Sig { name: "_the_line_itself", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _the_noise_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o24 = rt::get(&{ let o26 = v_understood.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o24) { o24 } else { { let o21 = rt::get(&{ let o23 = v_understood.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 2 /*  */).clone() } } } });
    return Ok({ let o27 = self::a_sleep_broken_by_a_noise(&[v_said.clone()])?; if !rt::truthy(&o27) { o27 } else { V::Bool(rt::is_none(&self::which_aid(&[v_said.clone()])?)) } });
}
static SIG__the_noise_line: rt::Sig = rt::Sig { name: "_the_noise_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _the_wall_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o31 = rt::get(&{ let o33 = v_understood.clone(); if rt::truthy(&o33) { o33 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o31) { o31 } else { { let o28 = rt::get(&{ let o30 = v_understood.clone(); if rt::truthy(&o30) { o30 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 2 /*  */).clone() } } } });
    return Ok(self::a_sleep_broken_by_a_thing_next_door(&[v_said.clone()])?);
}
static SIG__the_wall_line: rt::Sig = rt::Sig { name: "_the_wall_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _the_telly_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o37 = rt::get(&{ let o39 = v_understood.clone(); if rt::truthy(&o39) { o39 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o37) { o37 } else { { let o34 = rt::get(&{ let o36 = v_understood.clone(); if rt::truthy(&o36) { o36 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o34) { o34 } else { rt::k(K + 2 /*  */).clone() } } } });
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_TELLY), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_SLEEP), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_DEPENDS), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_COMPLAINT), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_SOMEONE_ELSES), "search", &[v_said.clone()], &[])?))));
}
static SIG__the_telly_line: rt::Sig = rt::Sig { name: "_the_telly_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 10).clone());
    rt::gset(n::G_SLEEP_AID_SCREENS, rt::k(K + 11).clone());
    rt::gset(n::G_SLEEP_AID_SOUNDS, rt::k(K + 12).clone());
    rt::gset(n::G_SLEEP_AID_LIGHTS, rt::k(K + 13).clone());
    rt::gset(n::G_SLEEP_AID_TELEVISIONS, rt::k(K + 14).clone());
    rt::gset(n::G_SLEEP_AID_SLEEP, rt::k(K + 15).clone());
    rt::gset(n::G_SLEEP_AID_DEPENDS, rt::k(K + 16).clone());
    rt::gset(n::G_SLEEP_AID_NOISES, rt::k(K + 17).clone());
    rt::gset(n::G_SLEEP_AID_OUTSIDE, rt::k(K + 18).clone());
    rt::gset(n::G_SLEEP_AID_WALL, rt::k(K + 19).clone());
    rt::gset(n::G_SLEEP_AID_THROUGH_A_WALL, rt::k(K + 20).clone());
    rt::gset(n::G_SLEEP_AID_COMPLAINT, rt::k(K + 21).clone());
    rt::gset(n::G_SCREEN_REPLY, rt::k(K + 22).clone());
    rt::gset(n::G_TELLY_REPLY, rt::k(K + 23).clone());
    rt::gset(n::G_SOUND_REPLY, rt::k(K + 24).clone());
    rt::gset(n::G_NOISE_REPLY, rt::k(K + 25).clone());
    rt::gset(n::G_LIGHT_REPLY, rt::k(K + 26).clone());
    rt::gset(n::G_WALL_REPLY, rt::k(K + 27).clone());
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__A_SCREEN, self::_words(&[rt::g_checked(n::G_SLEEP_AID_SCREENS, "SLEEP_AID_SCREENS")?])?);
    rt::gset(n::G__A_SOUND, self::_words(&[rt::g_checked(n::G_SLEEP_AID_SOUNDS, "SLEEP_AID_SOUNDS")?])?);
    rt::gset(n::G__A_LIGHT, self::_words(&[rt::g_checked(n::G_SLEEP_AID_LIGHTS, "SLEEP_AID_LIGHTS")?])?);
    rt::gset(n::G__A_TELLY, self::_words(&[rt::g_checked(n::G_SLEEP_AID_TELEVISIONS, "SLEEP_AID_TELEVISIONS")?])?);
    rt::gset(n::G__A_SLEEP, self::_words(&[rt::g_checked(n::G_SLEEP_AID_SLEEP, "SLEEP_AID_SLEEP")?])?);
    rt::gset(n::G__A_DEPENDS, self::_words(&[rt::g_checked(n::G_SLEEP_AID_DEPENDS, "SLEEP_AID_DEPENDS")?])?);
    rt::gset(n::G__A_COMPLAINT, self::_words(&[rt::g_checked(n::G_SLEEP_AID_COMPLAINT, "SLEEP_AID_COMPLAINT")?])?);
    rt::gset(n::G__A_NOISE, self::_words(&[rt::g_checked(n::G_SLEEP_AID_NOISES, "SLEEP_AID_NOISES")?])?);
    rt::gset(n::G__A_OUTSIDE, self::_words(&[rt::g_checked(n::G_SLEEP_AID_OUTSIDE, "SLEEP_AID_OUTSIDE")?])?);
    rt::gset(n::G__A_SOMEONE_ELSES, self::_words(&[rt::k(K + 28).clone()])?);
    rt::gset(n::G__A_WALL, self::_words(&[rt::g_checked(n::G_SLEEP_AID_WALL, "SLEEP_AID_WALL")?])?);
    rt::gset(n::G__A_THROUGH_A_WALL, self::_words(&[rt::g_checked(n::G_SLEEP_AID_THROUGH_A_WALL, "SLEEP_AID_THROUGH_A_WALL")?])?);
    rt::gset(n::G_a_sleep_that_needs_a_thing, rt::def(&SIG_a_sleep_that_needs_a_thing, vec![], self::a_sleep_that_needs_a_thing));
    rt::gset(n::G_a_sleep_broken_by_a_noise, rt::def(&SIG_a_sleep_broken_by_a_noise, vec![], self::a_sleep_broken_by_a_noise));
    rt::gset(n::G_a_sleep_broken_by_a_thing_next_door, rt::def(&SIG_a_sleep_broken_by_a_thing_next_door, vec![], self::a_sleep_broken_by_a_thing_next_door));
    rt::gset(n::G_which_aid, rt::def(&SIG_which_aid, vec![], self::which_aid));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    rt::gset(n::G__the_line_itself, rt::def(&SIG__the_line_itself, vec![], self::_the_line_itself));
    rt::gset(n::G__the_noise_line, rt::def(&SIG__the_noise_line, vec![], self::_the_noise_line));
    rt::gset(n::G__the_wall_line, rt::def(&SIG__the_wall_line, vec![], self::_the_wall_line));
    rt::gset(n::G__the_telly_line, rt::def(&SIG__the_telly_line, vec![], self::_the_telly_line));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 29 /* a-sleep-that-needs-a-screen */).clone(), V::tuple(vec![rt::g_checked(n::G_SLEEP_AID_SCREENS, "SLEEP_AID_SCREENS")?, rt::g_checked(n::G_SLEEP_AID_SLEEP, "SLEEP_AID_SLEEP")?, rt::g_checked(n::G_SLEEP_AID_DEPENDS, "SLEEP_AID_DEPENDS")?]), rt::g_checked(n::G_SCREEN_REPLY, "SCREEN_REPLY")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::g_checked(n::G_SLEEP_AID_COMPLAINT, "SLEEP_AID_COMPLAINT")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_line_itself), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 30 /* a-sleep-that-needs-the-telly */).clone(), V::tuple(vec![rt::g_checked(n::G_SLEEP_AID_TELEVISIONS, "SLEEP_AID_TELEVISIONS")?, rt::g_checked(n::G_SLEEP_AID_SLEEP, "SLEEP_AID_SLEEP")?, rt::g_checked(n::G_SLEEP_AID_DEPENDS, "SLEEP_AID_DEPENDS")?]), rt::g_checked(n::G_TELLY_REPLY, "TELLY_REPLY")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_telly_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 31 /* a-sleep-that-needs-a-sound */).clone(), V::tuple(vec![rt::g_checked(n::G_SLEEP_AID_SOUNDS, "SLEEP_AID_SOUNDS")?, rt::g_checked(n::G_SLEEP_AID_SLEEP, "SLEEP_AID_SLEEP")?, rt::g_checked(n::G_SLEEP_AID_DEPENDS, "SLEEP_AID_DEPENDS")?]), rt::g_checked(n::G_SOUND_REPLY, "SOUND_REPLY")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::g_checked(n::G_SLEEP_AID_COMPLAINT, "SLEEP_AID_COMPLAINT")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_line_itself), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 32 /* a-sleep-that-needs-a-light */).clone(), V::tuple(vec![rt::g_checked(n::G_SLEEP_AID_LIGHTS, "SLEEP_AID_LIGHTS")?, rt::g_checked(n::G_SLEEP_AID_SLEEP, "SLEEP_AID_SLEEP")?, rt::g_checked(n::G_SLEEP_AID_DEPENDS, "SLEEP_AID_DEPENDS")?]), rt::g_checked(n::G_LIGHT_REPLY, "LIGHT_REPLY")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::g_checked(n::G_SLEEP_AID_COMPLAINT, "SLEEP_AID_COMPLAINT")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_line_itself), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 33 /* a-sleep-broken-by-a-thing-next-door */).clone(), V::tuple(vec![rt::g_checked(n::G_SLEEP_AID_WALL, "SLEEP_AID_WALL")?, rt::g_checked(n::G_SLEEP_AID_SLEEP, "SLEEP_AID_SLEEP")?, rt::g_checked(n::G_SLEEP_AID_COMPLAINT, "SLEEP_AID_COMPLAINT")?]), rt::g_checked(n::G_WALL_REPLY, "WALL_REPLY")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_wall_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 34 /* a-sleep-broken-by-a-noise */).clone(), V::tuple(vec![rt::g_checked(n::G_SLEEP_AID_NOISES, "SLEEP_AID_NOISES")?, rt::g_checked(n::G_SLEEP_AID_SLEEP, "SLEEP_AID_SLEEP")?, rt::g_checked(n::G_SLEEP_AID_COMPLAINT, "SLEEP_AID_COMPLAINT")?, rt::g_checked(n::G_SLEEP_AID_OUTSIDE, "SLEEP_AID_OUTSIDE")?]), rt::g_checked(n::G_NOISE_REPLY, "NOISE_REPLY")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_noise_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
