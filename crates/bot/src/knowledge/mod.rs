//! Generated from `bot/knowledge/__init__.py` by tools/py2rs.py.
//!
//! The knowledge base: facts about the world, kept as data. The answers lane owns it.
//!
//! One module per domain (bot/knowledge/cooking.py, bot/knowledge/travel.py, ...) holds plain data
//! keyed by meaning (a dish, a city, a symptom), not by how a question is worded. A domain lists
//! its knowledge as ENTRIES, built with bot.knowledge.lookup.entry(), so the shared matcher in
//! bot/knowledge/lookup.py can answer every way of asking for it. Answer modules in bot/modules/
//! find the entry here and compose the reply. The bot cannot read files, so the data lives in .py
//! files.
//!
//! Adding a domain is adding one file with ENTRIES; nothing else needs to change.
//!
//! A domain also says which topics it can answer, so the arbiter knows this is the specialist
//! for them: `ANSWERS = ("cooking", "food-and-drink")`, the same attribute name a reply module
//! declares, with the topic ids from bot/understanding/topics.py. bot/modules/answers.py declares
//! the union as its own ANSWERS, so adding a domain never means editing a list somewhere else.
//!
//! The shared tables are not domains: bot/knowledge/lookup.py matches keys to lines and
//! bot/knowledge/units.py converts measures, both used by every domain, so they are kept out
//! of the registry in _INTERNAL.

use pyrt::rt::{self, B, R, V};

pub mod a_plain_noise_word_on_a_machine;
pub mod affording;
pub mod animals;
pub mod appointments;
pub mod babyfood;
pub mod bake_faults;
pub mod bikes;
pub mod body;
pub mod body_energy;
pub mod build_jobs;
pub mod business;
pub mod cakes;
pub mod caring;
pub mod cars;
pub mod child_work;
pub mod chilli;
pub mod cleaning;
pub mod clothing;
pub mod coats;
pub mod comeback;
pub mod complaints;
pub mod conditions;
pub mod consumer;
pub mod containers_frost;
pub mod cook_kit;
pub mod cooking;
pub mod cooking_entries;
pub mod cooking_fats;
pub mod cooking_gaps;
pub mod cooking_more;
pub mod cooking_tables;
pub mod cooling;
pub mod costs;
pub mod creative;
pub mod crisis_replies;
pub mod dates;
pub mod decorating;
pub mod desk_setup;
pub mod devices;
pub mod differences;
pub mod dish_verdicts;
pub mod dishes;
pub mod drinks;
pub mod eithers;
pub mod entertainment;
pub mod everyday_lines;
pub mod explains;
pub mod fabrics;
pub mod family;
pub mod family_more;
pub mod fears;
pub mod fitness;
pub mod fitweek;
pub mod food_left_out;
pub mod freshness;
pub mod friends;
pub mod fruit;
pub mod fun;
pub mod garden;
pub mod garden_tools;
pub mod geography;
pub mod habits;
pub mod health;
pub mod history;
pub mod home;
pub mod home_craft;
pub mod house_odds;
pub mod how_it_works;
pub mod icing;
pub mod idioms;
pub mod income_periods;
pub mod ingredient_swaps;
pub mod job_times;
pub mod joint_time;
pub mod joints;
pub mod keeping;
pub mod keeping_cooked;
pub mod kept_animals;
pub mod kit_lists;
pub mod kitchen;
pub mod kitchen_odds;
pub mod kitchen_prep;
pub mod kits_and_claims;
pub mod land;
pub mod language;
pub mod left_on;
pub mod lifeadmin;
pub mod lookup;
pub mod machine_door;
pub mod materials;
pub mod maths;
pub mod meals;
pub mod measures;
pub mod meat_in_a_card;
pub mod microwave_methods;
pub mod money;
pub mod money_words;
pub mod music;
pub mod nature;
pub mod newborn;
pub mod no_kit;
pub mod notable;
pub mod nursing;
pub mod nutrition;
pub mod occasions;
pub mod odours;
pub mod opinions;
pub mod painting_faults;
pub mod panic_talk;
pub mod parking;
pub mod pasta;
pub mod pay;
pub mod pensions;
pub mod pets;
pub mod pets_health;
pub mod pharmacy;
pub mod phone_use;
pub mod photography;
pub mod picking;
pub mod picks;
pub mod plans;
pub mod power_heat;
pub mod pregnancy;
pub mod prices;
pub mod procedures;
pub mod quantity;
pub mod rice;
pub mod routines;
pub mod rubbish;
pub mod sauces;
pub mod school_day;
pub mod school_days;
pub mod schoolmaths;
pub mod science;
pub mod seasoning;
pub mod shopping;
pub mod sleep;
pub mod sleep_aids;
pub mod spice_heat;
pub mod sport;
pub mod still_ok;
pub mod study;
pub mod swaps;
pub mod takes;
pub mod technology;
pub mod tenancy;
pub mod trades;
pub mod travel;
pub mod travel_health;
pub mod units;
pub mod vaccines;
pub mod vegetables;
pub mod warm_food;
pub mod water_out;
pub mod what_damages_what;
pub mod whenbuy;
pub mod wording;
pub mod work;

pub const ID: u16 = 127;
const K: u32 = 9898;

/// Where this module keeps its names.
pub mod n {
    pub const G_importlib: u32 = 10826;
    pub const G_pkgutil: u32 = 10827;
    pub const G__INTERNAL: u32 = 10828;
    pub const G_TOPIC_ALIASES: u32 = 10829;
    pub const G__cache: u32 = 10830;
    pub const G_domains: u32 = 10831;
    pub const G_by_topic: u32 = 10832;
    pub const G_topics: u32 = 10833;
    pub const G__with_one_more_test: u32 = 10834;
    pub const G_entries: u32 = 10835;
}


/// {domain name: module} for every knowledge domain in this package, by name.
pub fn domains(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_cached = V::Undef;
    let mut v_found = V::Undef;
    let mut v_item = V::Undef;
    v_cached = rt::get(&rt::g(n::G__cache), rt::k(K + 0 /* domains */))?;
    if !rt::is_none(&v_cached) {
        return Ok(v_cached.clone());
    }
    v_found = V::dict(rt::Dict::default());
    'l3: for x2 in rt::iter(&rt::module_infos(ID))? {
        v_item = x2;
        if rt::contains(&rt::g(n::G__INTERNAL), &rt::getattr(&v_item, "name")?)? {
            continue 'l3;
        }
        let r4: Result<(), rt::Exc> = 't4: {
            let w6 = rt::tr!('t4, rt::import_module(&{ let mut s5 = String::new(); rt::push_str(&mut s5, &rt::k(K + 1 /* bot.knowledge */).clone()); s5.push_str("."); rt::push_str(&mut s5, &rt::tr!('t4, rt::getattr(&v_item, "name"))); V::from(s5) }, "bot.knowledge"));
            rt::tr!('t4, rt::set_index(&v_found, &rt::tr!('t4, rt::getattr(&v_item, "name")), w6));
            Ok(())
        };
        if let Err(e4) = r4 {
            {
                continue 'l3;
            }
        }
    }
    let w7 = v_found.clone();
    rt::set_index(&rt::g(n::G__cache), rt::k(K + 0 /* domains */), w7)?;
    return Ok(v_found.clone());
}
static SIG_domains: rt::Sig = rt::Sig { name: "domains", params: &[], positional: 0, vararg: false, kwarg: false };

/// {domain name: the topic ids its own entries answer}, so one domain can be judged.
///
/// Worked out exactly as topics() does it, one domain at a time. A reader that already has
/// an entry in hand uses this to ask whether that entry belongs in a conversation about a
/// given topic at all. `found` is domains(), for tests.
pub fn by_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_remembered = V::Undef;
    let mut v_cached = V::Undef;
    let mut v_out = V::Undef;
    let mut v_name = V::Undef;
    let mut v_module = V::Undef;
    let mut v_declared = V::Undef;
    let mut v_flat = V::Undef;
    v_remembered = V::Bool(rt::is_none(&v_found));
    v_cached = if rt::truthy(&v_remembered) { rt::get(&rt::g(n::G__cache), rt::k(K + 2 /* by_topic */))? } else { V::None };
    if !rt::is_none(&v_cached) {
        return Ok(v_cached.clone());
    }
    if rt::truthy(&v_remembered) {
        v_found = self::domains(&[])?;
    }
    v_out = V::dict(rt::Dict::default());
    'l10: for x9 in rt::iter(&rt::method(&v_found, "items", &[], &[])?)? {
        let w11 = x9;
        let u11 = rt::unpack(&w11, 2)?;
        v_name = u11[0].clone();
        v_module = u11[1].clone();
        v_declared = rt::b(B::getattr_, &[v_module.clone(), rt::k(K + 3 /* ANSWERS */).clone(), rt::k(K + 4).clone()], &[])?;
        if rt::isa(&v_declared, &[B::str]) {
            v_declared = V::tuple(vec![v_declared.clone()]);
        }
        let r12: Result<(), rt::Exc> = 't12: {
            v_declared = V::list({ let mut l13: Vec<V> = Vec::new();
            for x14 in rt::tr!('t12, rt::iter(&v_declared)) {
            let v_item = x14;
            if !rt::truthy(&rt::tr!('t12, rt::strip(&rt::str(&v_item)))) { continue; }
            l13.push(rt::tr!('t12, rt::lower(&rt::tr!('t12, rt::strip(&rt::str(&v_item))))));
            }
l13 });
            Ok(())
        };
        if let Err(e12) = r12 {
            if e12.is(&[rt::Kind::TypeError]) {
                v_declared = V::list(vec![]);
            } else
            {
            return Err(e12);
            }
        }
        if !rt::truthy(&v_declared) {
            v_flat = rt::method(&rt::lower(&rt::strip(&rt::str(&v_name))?)?, "replace", &[rt::k(K + 5 /* _ */).clone(), rt::k(K + 6 /* - */).clone()], &[])?;
            v_declared = V::list(vec![rt::method(&rt::g(n::G_TOPIC_ALIASES), "get", &[v_flat.clone(), v_flat.clone()], &[])?]);
        }
        let w17 = rt::b(B::tuple, &[rt::b(B::sorted, &[rt::generator({ let mut l15: Vec<V> = Vec::new();
        for x16 in rt::iter(&v_declared)? {
        let v_topic = x16;
        if !rt::truthy(&v_topic) { continue; }
        l15.push(v_topic.clone());
        }
l15 })], &[])?], &[])?;
        rt::set_index(&v_out, &rt::str(&v_name), w17)?;
    }
    if rt::truthy(&v_remembered) {
        let w18 = v_out.clone();
        rt::set_index(&rt::g(n::G__cache), rt::k(K + 2 /* by_topic */), w18)?;
    }
    return Ok(v_out.clone());
}
static SIG_by_topic: rt::Sig = rt::Sig { name: "by_topic", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// The topic ids (bot/understanding/topics.py) this knowledge base can answer, sorted.
///
/// A domain's declared ANSWERS wins; otherwise its name stands for one topic, through
/// TOPIC_ALIASES when the name is not already an id. So a domain that forgets to declare
/// is still routed, and a new domain needs no edit here. `found` is domains(), for tests.
pub fn topics(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_answered = V::Undef;
    let mut v_declared = V::Undef;
    v_answered = rt::b(B::set, &[], &[])?;
    'l20: for x19 in rt::iter(&rt::method(&self::by_topic(&[v_found.clone()])?, "values", &[], &[])?)? {
        v_declared = x19;
        let _ = rt::method(&v_answered, "update", &[v_declared.clone()], &[])?;
    }
    let _ = rt::method(&v_answered, "discard", &[rt::k(K + 7 /*  */).clone()], &[])?;
    return Ok(rt::b(B::tuple, &[rt::b(B::sorted, &[v_answered.clone()], &[])?], &[])?);
}
static SIG_topics: rt::Sig = rt::Sig { name: "topics", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// A row's guard with one more condition folded in, either side allowed to be missing.
///
/// A guard says whether the row may answer, so two conditions are an `and`: the row answers
/// only when both agree it should. The row keeps whatever guard it already had, so this cannot
/// take a test away, and a row with none simply takes the new one.
pub fn _with_one_more_test(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_guard = a[0].clone();
    let mut v_extra = a[1].clone();
    let mut v_guard_and_extra = V::Undef;
    if rt::is_none(&v_guard) {
        return Ok(v_extra.clone());
    }
    v_guard_and_extra = { static SIG: rt::Sig = rt::Sig { name: "guard_and_extra", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_extra = v_extra.clone(); let v_guard = v_guard.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::call(&v_guard.clone(), &[v_understood.clone()], &[])?) && rt::truthy(&rt::call(&v_extra.clone(), &[v_understood.clone()], &[])?))));
}) };
    return Ok(v_guard_and_extra.clone());
}
static SIG__with_one_more_test: rt::Sig = rt::Sig { name: "_with_one_more_test", params: &["guard", "extra"], positional: 2, vararg: false, kwarg: false };

/// Every Entry in every domain, in a stable order (cached after the first call).
///
/// Each entry carries the name of the domain it came from, so the matcher can weigh a key
/// word by how rare it is inside that domain rather than across the whole knowledge base:
/// a new domain then cannot take a point away from an entry somewhere else.
pub fn entries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    let mut v_module = V::Undef;
    let mut v_stands_aside = V::Undef;
    let mut v_guard_folds = V::Undef;
    let mut v_item = V::Undef;
    let mut v_extra = V::Undef;
    if !rt::contains(&rt::g(n::G__cache), rt::k(K + 8 /* all */))? {
        v_found = V::list(vec![]);
        'l22: for x21 in rt::iter(&rt::b(B::sorted, &[rt::method(&self::domains(&[])?, "items", &[], &[])?], &[])?)? {
            let w23 = x21;
            let u23 = rt::unpack(&w23, 2)?;
            v_name = u23[0].clone();
            v_module = u23[1].clone();
            v_stands_aside = rt::b(B::getattr_, &[v_module.clone(), rt::k(K + 9 /* STANDS_ASIDE */).clone(), V::None], &[])?;
            v_guard_folds = { let o25 = rt::b(B::getattr_, &[v_module.clone(), rt::k(K + 10 /* GUARD_FOLDS */).clone(), V::None], &[])?; if rt::truthy(&o25) { o25 } else { V::dict(rt::Dict::default()) } };
            'l28: for x26 in rt::iter(&{ let o27 = rt::b(B::getattr_, &[v_module.clone(), rt::k(K + 11 /* ENTRIES */).clone(), rt::k(K + 4).clone()], &[])?; if rt::truthy(&o27) { o27 } else { rt::k(K + 4).clone() } })? {
                v_item = x26;
                let r29: Result<(), rt::Exc> = 't29: {
                    let w30 = v_name.clone();
                    rt::tr!('t29, rt::setattr(&v_item, "domain", w30));
                    if (!rt::is_none(&v_stands_aside) && rt::is_none(&rt::tr!('t29, rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 12 /* guard */).clone(), V::None], &[])))) {
                        let w31 = v_stands_aside.clone();
                        rt::tr!('t29, rt::setattr(&v_item, "guard", w31));
                    }
                    v_extra = rt::tr!('t29, rt::get(&v_guard_folds, &rt::tr!('t29, rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 13 /* id */).clone(), rt::k(K + 7 /*  */).clone()], &[]))));
                    if !rt::is_none(&v_extra) {
                        let w32 = rt::tr!('t29, self::_with_one_more_test(&[rt::tr!('t29, rt::getattr(&v_item, "guard")), v_extra.clone()]));
                        rt::tr!('t29, rt::setattr(&v_item, "guard", w32));
                    }
                    Ok(())
                };
                if let Err(e29) = r29 {
                    if e29.is(&[rt::Kind::AttributeError]) {
                    } else
                    {
                    return Err(e29);
                    }
                }
                let _ = rt::method(&v_found, "append", &[v_item.clone()], &[])?;
            }
        }
        let w33 = v_found.clone();
        rt::set_index(&rt::g(n::G__cache), rt::k(K + 8 /* all */), w33)?;
    }
    return Ok(rt::index(&rt::g(n::G__cache), rt::k(K + 8 /* all */))?);
}
static SIG_entries: rt::Sig = rt::Sig { name: "entries", params: &[], positional: 0, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__INTERNAL, rt::const_set(rt::k(K + 14), true));
    rt::gset(n::G_TOPIC_ALIASES, rt::k(K + 15).clone());
    rt::gset(n::G__cache, V::dict(rt::Dict::default()));
    rt::gset(n::G_domains, rt::def(&SIG_domains, vec![], self::domains));
    rt::gset(n::G_by_topic, rt::def(&SIG_by_topic, vec![V::None], self::by_topic));
    rt::gset(n::G_topics, rt::def(&SIG_topics, vec![V::None], self::topics));
    rt::gset(n::G__with_one_more_test, rt::def(&SIG__with_one_more_test, vec![], self::_with_one_more_test));
    rt::gset(n::G_entries, rt::def(&SIG_entries, vec![], self::entries));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
