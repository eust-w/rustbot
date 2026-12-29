//! Generated from `bot/knowledge/technology.py` by tools/py2rs.py.
//!
//! Technology: phones, laptops, wifi, passwords and the everyday fixes people ask for.
//!
//! The answers lane owns this domain. Entries are keyed by the device and the symptom
//! (phone + battery + drains, laptop + fan + loud) rather than by wording, so the same
//! advice answers "my phone dies by lunchtime" and "why does my battery drain so fast".
//! Each reply answers in its first sentence and gives the one or two things worth doing
//! first; the flat "turn it off and on" advice is only given when it really is the first
//! step.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 272;
const K: u32 = 49468;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 21773;
    pub const G_the_bin_is_on_a_machine: u32 = 21774;
    pub const G_entry: u32 = 21775;
    pub const G_not_a_sleepy_body: u32 = 21776;
    pub const G_ANSWERS: u32 = 21777;
    pub const G__SPECTACLES_IN_THE_LINE: u32 = 21778;
    pub const G__PRICE_ASKED: u32 = 21779;
    pub const G__A_DAMAGE_IN_THE_LINE: u32 = 21780;
    pub const G__A_PHONE_WORD: u32 = 21781;
    pub const G_PHONE_KINDS: u32 = 21782;
    pub const G__GLASS_IN_SOMETHING_ELSE: u32 = 21783;
    pub const G__the_line: u32 = 21784;
    pub const G__not_a_charging_ask: u32 = 21785;
    pub const G__A_SCRATCH_IN_THE_LINE: u32 = 21786;
    pub const G__A_BREAK_IN_THE_LINE: u32 = 21787;
    pub const G__the_glass_in_a_phone: u32 = 21788;
    pub const G_PLATFORM_MAC: u32 = 21789;
    pub const G_PLATFORM_WINDOWS: u32 = 21790;
    pub const G__platform_named: u32 = 21791;
    pub const G_COMPUTER_WORDS: u32 = 21792;
    pub const G_FAN_WORDS: u32 = 21793;
    pub const G__a_fan_is_the_computers: u32 = 21794;
    pub const G__mac_first: u32 = 21795;
    pub const G_BATTERY_HEALTH_MAC: u32 = 21796;
    pub const G_BATTERY_HEALTH_WINDOWS: u32 = 21797;
    pub const G_BATTERY_HEALTH_TAIL: u32 = 21798;
    pub const G__wifi_drops: u32 = 21799;
    pub const G__battery_health: u32 = 21800;
    pub const G__empty_trash: u32 = 21801;
    pub const G__force_quit: u32 = 21802;
    pub const G__default_browser: u32 = 21803;
    pub const G_UNINSTALL_PROGRAM_MAC: u32 = 21804;
    pub const G_UNINSTALL_PROGRAM_WINDOWS: u32 = 21805;
    pub const G_UNINSTALL_PROGRAM_TAIL: u32 = 21806;
    pub const G__uninstall_program: u32 = 21807;
    pub const G_UNINSTALL_APP_MAC: u32 = 21808;
    pub const G_UNINSTALL_APP_WINDOWS: u32 = 21809;
    pub const G_UNINSTALL_APP_PHONE: u32 = 21810;
    pub const G_UNINSTALL_APP_TAIL: u32 = 21811;
    pub const G__uninstall_app: u32 = 21812;
    pub const G_SOCIAL_DELETE: u32 = 21813;
    pub const G_SERVICE_ACCOUNTS: u32 = 21814;
    pub const G_SERVICE_ACCOUNT_NAMES: u32 = 21815;
    pub const G__service_delete_reply: u32 = 21816;
    pub const G__social_delete_reply: u32 = 21817;
    pub const G__SYMBOLS: u32 = 21818;
    pub const G_METER_READING: u32 = 21819;
    pub const G_METER_TOP_UP: u32 = 21820;
    pub const G__SIM_HOW_TO: u32 = 21821;
    pub const G__SIM_FAULT: u32 = 21822;
    pub const G__SIM_HOW_TO_REPLY: u32 = 21823;
    pub const G__SIM_FAULT_REPLY: u32 = 21824;
    pub const G__sim_reply: u32 = 21825;
    pub const G__JUNK_SAID: u32 = 21826;
    pub const G__A_FULL_BOX: u32 = 21827;
    pub const G__junk_or_a_full_box: u32 = 21828;
    pub const G__meter_reply: u32 = 21829;
    pub const G_WIFI_STICKER: u32 = 21830;
    pub const G_WIFI_CHANGE: u32 = 21831;
    pub const G_WIFI_RESET: u32 = 21832;
    pub const G_ROUTER_FACTORY: u32 = 21833;
    pub const G__ROUTER_WHERE: u32 = 21834;
    pub const G__router_place: u32 = 21835;
    pub const G__WIFI_WORD: u32 = 21836;
    pub const G__wifi_is_what_it_is_about: u32 = 21837;
    pub const G__wifi_password_reply: u32 = 21838;
    pub const G_WIFI_LOCKED_SHORT: u32 = 21839;
    pub const G_ROUTER_WIPED: u32 = 21840;
    pub const G__WIPE_ASKS: u32 = 21841;
    pub const G__router_factory_reply: u32 = 21842;
    pub const G__admin_locked_reply: u32 = 21843;
    pub const G__DESKTOP_WORDS: u32 = 21844;
    pub const G__MAC_WORDS: u32 = 21845;
    pub const G__DARK_MODE_PHONE: u32 = 21846;
    pub const G__ADD_TO_WALLET: u32 = 21847;
    pub const G__TAP_PROBLEM: u32 = 21848;
    pub const G__TAP_REPLY: u32 = 21849;
    pub const G_DEBT_SHAPE: u32 = 21850;
    pub const G_WALLET_NAMED: u32 = 21851;
    pub const G_SCREEN_NAMED: u32 = 21852;
    pub const G__SCREEN_NAMED_RE: u32 = 21853;
    pub const G__a_screen_is_named: u32 = 21854;
    pub const G__A_PAPER_APPLICATION: u32 = 21855;
    pub const G__ON_A_DEVICE: u32 = 21856;
    pub const G__an_app_not_a_paper: u32 = 21857;
    pub const G_CABLE_PREVENT_ASK: u32 = 21858;
    pub const G_CABLE_DAMAGE_NOW: u32 = 21859;
    pub const G__cable_fault_not_the_care_question: u32 = 21860;
    pub const G__A_PHONE_IN_THE_LINE: u32 = 21861;
    pub const G__the_block_is_the_phones: u32 = 21862;
    pub const G__a_wallet_is_named: u32 = 21863;
    pub const G__card_on_a_phone: u32 = 21864;
    pub const G__dark_mode_reply: u32 = 21865;
    pub const G_FIRST_PHONE_SPEND: u32 = 21866;
    pub const G_FIRST_PHONE_BUYING: u32 = 21867;
    pub const G_FIRST_PHONE_AGE: u32 = 21868;
    pub const G_FIRST_PHONE_TIGHT: u32 = 21869;
    pub const G_FIRST_PHONE_BUDGET: u32 = 21870;
    pub const G_FIRST_PHONE_TIME: u32 = 21871;
    pub const G__first_phone: u32 = 21872;
    pub const G__symbol_on_the_keyboard: u32 = 21873;
    pub const G__to_the_tv: u32 = 21874;
    pub const G_PERSON_WHO_RINGS: u32 = 21875;
    pub const G_RINGING_ME: u32 = 21876;
    pub const G_MARKETING_CALL: u32 = 21877;
    pub const G_COLD_CALLS: u32 = 21878;
    pub const G__cold_calls: u32 = 21879;
    pub const G_ABROAD_PLACES: u32 = 21880;
    pub const G_ABROAD: u32 = 21881;
    pub const G__STICKY: u32 = 21882;
    pub const G__PREVENTION: u32 = 21883;
    pub const G__THE_PHONE_CASE: u32 = 21884;
    pub const G__A_DURATION_ASK: u32 = 21885;
    pub const G__SOMETHING_TO_CANCEL: u32 = 21886;
    pub const G__a_renewal_that_takes_time: u32 = 21887;
    pub const G__the_phone_screen: u32 = 21888;
    pub const G__laptop_water: u32 = 21889;
    pub const G__running_out_of_charge: u32 = 21890;
    pub const G_APP_ACCOUNT_WORDS: u32 = 21891;
    pub const G_PAID_SERVICES: u32 = 21892;
    pub const G_FILTER_MACHINES: u32 = 21893;
    pub const G_VACUUM_NAMES: u32 = 21894;
    pub const G_VACUUM_FILTER: u32 = 21895;
    pub const G__vacuum_filter_reply: u32 = 21896;
    pub const G_WAKING_IS_HAPPENING: u32 = 21897;
    pub const G_ASKING_ABOUT_WAKING: u32 = 21898;
    pub const G_ALARM_ITSELF: u32 = 21899;
    pub const G__a_request_to_be_woken: u32 = 21900;
    pub const G_FREE_PLATFORM_NAMES: u32 = 21901;
    pub const G__free_app_reply: u32 = 21902;
    pub const G__A_STICK_OR_CARD: u32 = 21903;
    pub const G__A_HARD_DISK: u32 = 21904;
    pub const G__FORMAT_ASKS: u32 = 21905;
    pub const G__FORMATTED_BY_MISTAKE: u32 = 21906;
    pub const G__format_a_drive: u32 = 21907;
    pub const G__the_bin_is_the_one_on_the_computer: u32 = 21908;
    pub const G__A_SIGNAL_WORDS: u32 = 21909;
    pub const G__A_COUNTED_BAR: u32 = 21910;
    pub const G__a_signal_reading: u32 = 21911;
    pub const G_NOWHERE_TO_KEEP_STILL: u32 = 21912;
    pub const G_IN_A_FOLDER: u32 = 21913;
    pub const G_RECOVER_IN_A_BIN: u32 = 21914;
    pub const G_RECOVER_ON_A_DRIVE: u32 = 21915;
    pub const G_A_CARD: u32 = 21916;
    pub const G_A_DRIVE: u32 = 21917;
    pub const G__recover_deleted: u32 = 21918;
    pub const G_ENTRIES: u32 = 21919;
    pub const G__DEFINE: u32 = 21920;
    pub const G__TECH_WORDS: u32 = 21921;
    pub const G_TECH_DEFINITION_ASKS: u32 = 21922;
    pub const G__tech_word: u32 = 21923;
    pub const G_TOO_MANY_TABS: u32 = 21924;
    pub const G__the_watch_is_marked: u32 = 21925;
}


/// The words of this line as typed, for a guard on the whole reading.
pub fn _the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = { let o3 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o3) { o3 } else { { let o2 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_understood, rt::k(K + 1 /* raw */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::join(rt::k(K + 4 /*   */), { let mut l4: Vec<V> = Vec::new();
        for x5 in rt::iter(&{ let o6 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 5).clone() } })? {
        let v_one = x5;
        l4.push(rt::str(&v_one));
        }
l4 })?;
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_said))?)?], &[])?);
}
static SIG__the_line: rt::Sig = rt::Sig { name: "_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A laptop on the charger is the charging row's question, not the sleep choice.
///
/// `sleep-or-shutdown` keys laptop and overnight, so "is it safe to leave my laptop charging
/// overnight" was told when to shut the machine down before the laptop's own row could answer.
pub fn _not_a_charging_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    if !rt::contains(&v_said, rt::k(K + 7 /* charg */))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 8 /* \\b(?:laptop|macbook|notebook)\\b */).clone(), v_said.clone()], &[])?)));
}
static SIG__not_a_charging_ask: rt::Sig = rt::Sig { name: "_not_a_charging_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether this line is about the glass in a phone.
///
/// False for a pair of spectacles, for a price asked about a phone with no fault in the line,
/// for a scratch or a mark with nothing broken in the line (the screen-scratch row is written
/// for that, and it is the one that says the polish ruins the glass), and for another glass
/// thing in the house that has no phone word in the line with it.
pub fn _the_glass_in_a_phone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__SPECTACLES_IN_THE_LINE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PRICE_ASKED), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_DAMAGE_IN_THE_LINE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_SCRATCH_IN_THE_LINE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_BREAK_IN_THE_LINE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__GLASS_IN_SOMETHING_ELSE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_PHONE_WORD), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__the_glass_in_a_phone: rt::Sig = rt::Sig { name: "_the_glass_in_a_phone", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// "mac", "windows" or "" - the machine the line named, if it named one.
pub fn _platform_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    v_said = { let o10 = rt::get(&{ let o12 = v_reading.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o10) { o10 } else { { let o7 = rt::get(&{ let o9 = v_reading.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } } } };
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_said))?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_PLATFORM_MAC), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 9 /* mac */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PLATFORM_WINDOWS), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 10 /* windows */).clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__platform_named: rt::Sig = rt::Sig { name: "_platform_named", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// True when a fan the line names is a computer's, the only fan this row can answer for.
pub fn _a_fan_is_the_computers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    v_said = { let o16 = rt::get(&{ let o18 = v_reading.clone(); if rt::truthy(&o18) { o18 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o16) { o16 } else { { let o13 = rt::get(&{ let o15 = v_reading.clone(); if rt::truthy(&o15) { o15 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 0 /*  */).clone() } } } };
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_said))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_FAN_WORDS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_COMPUTER_WORDS), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_fan_is_the_computers: rt::Sig = rt::Sig { name: "_a_fan_is_the_computers", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The steps for the machine the line named first, the other one after them.
pub fn _mac_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mac_steps = a[0].clone();
    let mut v_windows_steps = a[1].clone();
    let mut v_reading = a[2].clone();
    if rt::eq_str(&self::_platform_named(&[v_reading.clone()])?, "mac") {
        return Ok(rt::add(&rt::add(&v_mac_steps, rt::k(K + 4 /*   */))?, &v_windows_steps)?);
    }
    return Ok(rt::add(&rt::add(&v_windows_steps, rt::k(K + 4 /*   */))?, &v_mac_steps)?);
}
static SIG__mac_first: rt::Sig = rt::Sig { name: "_mac_first", params: &["mac_steps", "windows_steps", "reading"], positional: 3, vararg: false, kwarg: false };

/// The wifi answer only for a line that names the wifi.
///
/// Two words of this key are enough for `lookup.score`, and the phone word is already the
/// gate, so "my phone loses charge really quickly" matched on "phone" and "loses" alone and
/// was told to forget the network: the charge answer that line wants lost the tie. The wifi
/// word is the other half of the question, so the answer asks for it here.
pub fn _wifi_drops(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o19 = rt::get(&{ let o21 = v_reading.clone(); if rt::truthy(&o21) { o21 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !{ let mut r22 = false;
    'g22: for x23 in rt::iter(rt::k(K + 11))? {
    let v_word = x23;
    if rt::contains(&v_said, &v_word)? { r22 = true; break 'g22; }
    }
r22 } {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 12).clone());
}
static SIG__wifi_drops: rt::Sig = rt::Sig { name: "_wifi_drops", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The battery-health check for the machine the line names, that machine's way first.
pub fn _battery_health(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    return Ok(rt::add(&self::_mac_first(&[rt::g(n::G_BATTERY_HEALTH_MAC), rt::g(n::G_BATTERY_HEALTH_WINDOWS), v_reading.clone()])?, &rt::g(n::G_BATTERY_HEALTH_TAIL))?);
}
static SIG__battery_health: rt::Sig = rt::Sig { name: "_battery_health", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Emptying the bin, on the machine the line named.
pub fn _empty_trash(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_mac = V::Undef;
    let mut v_windows = V::Undef;
    v_mac = rt::k(K + 13).clone();
    v_windows = rt::k(K + 14).clone();
    return Ok(self::_mac_first(&[v_mac.clone(), v_windows.clone(), v_reading.clone()])?);
}
static SIG__empty_trash: rt::Sig = rt::Sig { name: "_empty_trash", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Closing one stuck app, on the machine the line named.
pub fn _force_quit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_mac = V::Undef;
    let mut v_windows = V::Undef;
    v_mac = rt::k(K + 15).clone();
    v_windows = rt::k(K + 16).clone();
    return Ok(self::_mac_first(&[v_mac.clone(), v_windows.clone(), v_reading.clone()])?);
}
static SIG__force_quit: rt::Sig = rt::Sig { name: "_force_quit", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Setting the browser that opens links, on the machine the line named.
pub fn _default_browser(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_mac = V::Undef;
    let mut v_windows = V::Undef;
    v_mac = rt::k(K + 17).clone();
    v_windows = rt::k(K + 18).clone();
    return Ok(self::_mac_first(&[v_mac.clone(), v_windows.clone(), v_reading.clone()])?);
}
static SIG__default_browser: rt::Sig = rt::Sig { name: "_default_browser", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Uninstalling software, for the machine the line names.
pub fn _uninstall_program(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    return Ok(rt::add(&self::_mac_first(&[rt::g(n::G_UNINSTALL_PROGRAM_MAC), rt::g(n::G_UNINSTALL_PROGRAM_WINDOWS), v_reading.clone()])?, &rt::g(n::G_UNINSTALL_PROGRAM_TAIL))?);
}
static SIG__uninstall_program: rt::Sig = rt::Sig { name: "_uninstall_program", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Deleting an app on the machine the line names: a Mac and a PC are not phones.
pub fn _uninstall_app(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_named = V::Undef;
    v_named = self::_platform_named(&[v_reading.clone()])?;
    if rt::eq_str(&v_named, "mac") {
        return Ok(rt::add(&rt::g(n::G_UNINSTALL_APP_MAC), &rt::g(n::G_UNINSTALL_APP_TAIL))?);
    }
    if rt::eq_str(&v_named, "windows") {
        return Ok(rt::add(&rt::g(n::G_UNINSTALL_APP_WINDOWS), &rt::g(n::G_UNINSTALL_APP_TAIL))?);
    }
    return Ok(rt::add(&rt::g(n::G_UNINSTALL_APP_PHONE), &rt::g(n::G_UNINSTALL_APP_TAIL))?);
}
static SIG__uninstall_app: rt::Sig = rt::Sig { name: "_uninstall_app", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Which service is being closed decides the page; the rest is one shape of advice.
pub fn _service_delete_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_line = V::Undef;
    v_said = rt::lower(&{ let o25 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o25) { o25 } else { { let o24 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    'l27: for x26 in rt::iter(&rt::method(&rt::g(n::G_SERVICE_ACCOUNTS), "items", &[], &[])?)? {
        let w28 = x26;
        let u28 = rt::unpack(&w28, 2)?;
        v_name = u28[0].clone();
        v_line = u28[1].clone();
        if rt::contains(&v_said, &v_name)? {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::k(K + 19).clone());
}
static SIG__service_delete_reply: rt::Sig = rt::Sig { name: "_service_delete_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Which account is being deleted decides which settings path to give.
pub fn _social_delete_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_line = V::Undef;
    v_said = rt::lower(&{ let o30 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o30) { o30 } else { { let o29 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o29) { o29 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    'l32: for x31 in rt::iter(&rt::method(&rt::g(n::G_SOCIAL_DELETE), "items", &[], &[])?)? {
        let w33 = x31;
        let u33 = rt::unpack(&w33, 2)?;
        v_name = u33[0].clone();
        v_line = u33[1].clone();
        if rt::contains(&v_said, &v_name)? {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::k(K + 20).clone());
}
static SIG__social_delete_reply: rt::Sig = rt::Sig { name: "_social_delete_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _sim_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o35 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o35) { o35 } else { { let o34 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o34) { o34 } else { rt::k(K + 0 /*  */).clone() } } } });
    if rt::truthy(&rt::method(&rt::g(n::G__SIM_FAULT), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G__SIM_FAULT_REPLY));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SIM_HOW_TO), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G__SIM_HOW_TO_REPLY));
    }
    return Ok(rt::g(n::G__SIM_FAULT_REPLY));
}
static SIG__sim_reply: rt::Sig = rt::Sig { name: "_sim_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The spam row answers a box full of junk; a box that is merely full belongs to storage.
pub fn _junk_or_a_full_box(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o37 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o37) { o37 } else { { let o36 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 0 /*  */).clone() } } } });
    if rt::truthy(&rt::method(&rt::g(n::G__A_FULL_BOX), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__JUNK_SAID), "search", &[v_line.clone()], &[])?)));
    }
    return Ok(V::Bool(true));
}
static SIG__junk_or_a_full_box: rt::Sig = rt::Sig { name: "_junk_or_a_full_box", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The smart meter answer the line asked for: a top-up, or a reading and a blank display.
pub fn _meter_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&{ let o41 = rt::get(&{ let o43 = v_understood.clone(); if rt::truthy(&o43) { o43 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o41) { o41 } else { { let o38 = rt::get(&{ let o40 = v_understood.clone(); if rt::truthy(&o40) { o40 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o38) { o38 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    if { let mut r44 = false;
    'g44: for x45 in rt::iter(rt::k(K + 21))? {
    let v_word = x45;
    if rt::contains(&v_said, &v_word)? { r44 = true; break 'g44; }
    }
r44 } {
        return Ok(rt::g(n::G_METER_TOP_UP));
    }
    return Ok(rt::g(n::G_METER_READING));
}
static SIG__meter_reply: rt::Sig = rt::Sig { name: "_meter_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Where the router goes, with the verdict first when the line asks whether to move it.
///
/// "Where should i put my router" wants the place in the first sentence. "Should i move the
/// router" is a yes or no, and answering it with a place leaves the person to work out whether
/// that means yes - so the line that asks whether gets the yes with its condition, and the
/// place still follows.
pub fn _router_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::join(rt::k(K + 4 /*   */), { let mut l47: Vec<V> = Vec::new();
    for x48 in rt::iter(&{ let o49 = rt::get(&v_reading, rt::k(K + 6 /* words */))?; if rt::truthy(&o49) { o49 } else { V::list(vec![]) } })? {
    let v_word = x48;
    l47.push(rt::lower(&rt::str(&v_word))?);
    }
l47 })?)?, rt::k(K + 4 /*   */))?;
    if (!rt::contains(&v_said, rt::k(K + 22 /*  where  */))? && (rt::contains(&v_said, rt::k(K + 23 /*  move  */))? || rt::contains(&v_said, rt::k(K + 24 /*  moving  */))?)) {
        return Ok(rt::add(rt::k(K + 25), &rt::g(n::G__ROUTER_WHERE))?);
    }
    return Ok(rt::g(n::G__ROUTER_WHERE));
}
static SIG__router_place: rt::Sig = rt::Sig { name: "_router_place", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A wifi part has a wifi word in the line, or in the line it follows.
pub fn _wifi_is_what_it_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_lean = V::Undef;
    v_line = rt::join(rt::k(K + 4 /*   */), { let mut l50: Vec<V> = Vec::new();
    for x51 in rt::iter(&{ let o52 = rt::get(&{ let o54 = v_understood.clone(); if rt::truthy(&o54) { o54 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* words */))?; if rt::truthy(&o52) { o52 } else { rt::k(K + 5).clone() } })? {
    let v_word = x51;
    l50.push(rt::str(&v_word));
    }
l50 })?;
    if rt::truthy(&rt::method(&rt::g(n::G__WIFI_WORD), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_lean = { let o56 = rt::get(&{ let o58 = v_understood.clone(); if rt::truthy(&o58) { o58 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 26 /* leans_on */))?; if rt::truthy(&o56) { o56 } else { V::dict(rt::Dict::default()) } };
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__WIFI_WORD), "search", &[rt::join(rt::k(K + 4 /*   */), { let mut l59: Vec<V> = Vec::new();
    for x60 in rt::iter(&{ let o61 = rt::get(&v_lean, rt::k(K + 6 /* words */))?; if rt::truthy(&o61) { o61 } else { rt::k(K + 5).clone() } })? {
    let v_word = x60;
    l59.push(rt::str(&v_word));
    }
l59 })?], &[])?)));
}
static SIG__wifi_is_what_it_is_about: rt::Sig = rt::Sig { name: "_wifi_is_what_it_is_about", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Finding the wifi password, changing it, and getting back in are three different jobs.
pub fn _wifi_password_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&{ let o65 = rt::get(&{ let o67 = v_understood.clone(); if rt::truthy(&o67) { o67 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o65) { o65 } else { { let o62 = rt::get(&{ let o64 = v_understood.clone(); if rt::truthy(&o64) { o64 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o62) { o62 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    if { let mut r68 = false;
    'g68: for x69 in rt::iter(rt::k(K + 27))? {
    let v_word = x69;
    if rt::contains(&v_said, &v_word)? { r68 = true; break 'g68; }
    }
r68 } {
        return Ok(rt::g(n::G_WIFI_CHANGE));
    }
    return Ok(rt::g(n::G_WIFI_STICKER));
}
static SIG__wifi_password_reply: rt::Sig = rt::Sig { name: "_wifi_password_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The reset how-to, or what the reset costs when that is what is asked.
pub fn _router_factory_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&{ let o73 = rt::get(&{ let o75 = v_understood.clone(); if rt::truthy(&o75) { o75 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o73) { o73 } else { { let o70 = rt::get(&{ let o72 = v_understood.clone(); if rt::truthy(&o72) { o72 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o70) { o70 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    if { let mut r76 = false;
    'g76: for x77 in rt::iter(&rt::g(n::G__WIPE_ASKS))? {
    let v_word = x77;
    if rt::contains(&v_said, &v_word)? { r76 = true; break 'g76; }
    }
r76 } {
        return Ok(rt::g(n::G_ROUTER_WIPED));
    }
    return Ok(rt::g(n::G_ROUTER_FACTORY));
}
static SIG__router_factory_reply: rt::Sig = rt::Sig { name: "_router_factory_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The reset hole in full for a how-to, and the short of it for a statement.
pub fn _admin_locked_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::eq_str(&rt::get(&{ let o79 = v_understood.clone(); if rt::truthy(&o79) { o79 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 29 /* kind */))?, "question") {
        return Ok(rt::g(n::G_WIFI_RESET));
    }
    return Ok(rt::g(n::G_WIFI_LOCKED_SHORT));
}
static SIG__admin_locked_reply: rt::Sig = rt::Sig { name: "_admin_locked_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a screen, a page or a device the size card can be about.
pub fn _a_screen_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_understood = { let o81 = v_understood.clone(); if rt::truthy(&o81) { o81 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::join(rt::k(K + 4 /*   */), { let mut l82: Vec<V> = Vec::new();
    for x83 in rt::iter(rt::k(K + 30))? {
    let v_key = x83;
    l82.push(rt::str(&{ let o84 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o84) { o84 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l82 })?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SCREEN_NAMED_RE), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_screen_is_named: rt::Sig = rt::Sig { name: "_a_screen_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the application the line names is one somebody fills in.
pub fn _an_app_not_a_paper(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_understood = { let o86 = v_understood.clone(); if rt::truthy(&o86) { o86 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::join(rt::k(K + 4 /*   */), { let mut l87: Vec<V> = Vec::new();
    for x88 in rt::iter(rt::k(K + 30))? {
    let v_key = x88;
    l87.push(rt::str(&{ let o89 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o89) { o89 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l87 })?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_PAPER_APPLICATION), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ON_A_DEVICE), "search", &[v_said.clone()], &[])?)));
}
static SIG__an_app_not_a_paper: rt::Sig = rt::Sig { name: "_an_app_not_a_paper", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line asks how to stop a cable fraying, which the care answer owns.
pub fn _cable_fault_not_the_care_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_understood = { let o91 = v_understood.clone(); if rt::truthy(&o91) { o91 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::join(rt::k(K + 4 /*   */), { let mut l92: Vec<V> = Vec::new();
    for x93 in rt::iter(rt::k(K + 30))? {
    let v_key = x93;
    l92.push(rt::str(&{ let o94 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o94) { o94 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l92 })?;
    if !rt::truthy(&rt::method(&rt::g(n::G_CABLE_PREVENT_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CABLE_DAMAGE_NOW), "search", &[v_said.clone()], &[])?)));
}
static SIG__cable_fault_not_the_care_question: rt::Sig = rt::Sig { name: "_cable_fault_not_the_care_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about the phone's own block list, not about a person's habit.
pub fn _the_block_is_the_phones(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_understood = { let o96 = v_understood.clone(); if rt::truthy(&o96) { o96 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::join(rt::k(K + 4 /*   */), { let mut l97: Vec<V> = Vec::new();
    for x98 in rt::iter(rt::k(K + 30))? {
    let v_key = x98;
    l97.push(rt::lower(&rt::str(&{ let o99 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o99) { o99 } else { rt::k(K + 0 /*  */).clone() } }))?);
    }
l97 })?)?, rt::k(K + 4 /*   */))?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_PHONE_IN_THE_LINE), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_block_is_the_phones: rt::Sig = rt::Sig { name: "_the_block_is_the_phones", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is about money owed, so the tap answer stands down and the debt's row
/// answers it instead.
pub fn _a_wallet_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_understood = { let o101 = v_understood.clone(); if rt::truthy(&o101) { o101 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::join(rt::k(K + 4 /*   */), { let mut l102: Vec<V> = Vec::new();
    for x103 in rt::iter(rt::k(K + 30))? {
    let v_key = x103;
    l102.push(rt::lower(&rt::str(&{ let o104 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o104) { o104 } else { rt::k(K + 0 /*  */).clone() } }))?);
    }
l102 })?)?, rt::k(K + 4 /*   */))?;
    if { let mut r105 = false;
    'g105: for x106 in rt::iter(&rt::g(n::G_WALLET_NAMED))? {
    let v_word = x106;
    if rt::contains(&v_said, &rt::add(rt::k(K + 4 /*   */), &v_word)?)? { r105 = true; break 'g105; }
    }
r105 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r107 = false;
    'g107: for x108 in rt::iter(&rt::g(n::G_DEBT_SHAPE))? {
    let v_word = x108;
    if rt::contains(&v_said, &rt::add(rt::k(K + 4 /*   */), &v_word)?)? { r107 = true; break 'g107; }
    }
r107 }));
}
static SIG__a_wallet_is_named: rt::Sig = rt::Sig { name: "_a_wallet_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _card_on_a_phone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 4 /*   */), { let mut l109: Vec<V> = Vec::new();
    for x110 in rt::iter(rt::k(K + 31))? {
    let v_key = x110;
    l109.push(rt::lower(&rt::str(&{ let o111 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o111) { o111 } else { rt::k(K + 0 /*  */).clone() } }))?);
    }
l109 })?;
    if { let mut r112 = false;
    'g112: for x113 in rt::iter(&rt::g(n::G__TAP_PROBLEM))? {
    let v_phrase = x113;
    if rt::contains(&v_said, &v_phrase)? { r112 = true; break 'g112; }
    }
r112 } {
        return Ok(rt::g(n::G__TAP_REPLY));
    }
    return Ok(rt::g(n::G__ADD_TO_WALLET));
}
static SIG__card_on_a_phone: rt::Sig = rt::Sig { name: "_card_on_a_phone", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _dark_mode_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::lower(&{ let o115 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o115) { o115 } else { { let o114 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o114) { o114 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    v_words = rt::b(B::set, &[rt::split(&rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 32 /* ? */).clone(), rt::k(K + 4 /*   */).clone()], &[])?, "replace", &[rt::k(K + 33 /* , */).clone(), rt::k(K + 4 /*   */).clone()], &[])?)?], &[])?;
    if (rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__MAC_WORDS)], &[])?)? || rt::contains(&v_line, rt::k(K + 34 /* macbook */))?) {
        return Ok(rt::k(K + 35).clone());
    }
    if ({ let mut r116 = false;
    'g116: for x117 in rt::iter(&rt::g(n::G__DESKTOP_WORDS))? {
    let v_w = x117;
    if rt::contains(&v_words, &v_w)? { r116 = true; break 'g116; }
    }
r116 } || rt::contains(&v_line, rt::k(K + 36 /* laptop */))?) {
        return Ok(rt::k(K + 37).clone());
    }
    return Ok(rt::g(n::G__DARK_MODE_PHONE));
}
static SIG__dark_mode_reply: rt::Sig = rt::Sig { name: "_dark_mode_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The money for a first phone, and the age if that is what was asked.
pub fn _first_phone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o121 = rt::get(&{ let o123 = v_understood.clone(); if rt::truthy(&o123) { o123 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o121) { o121 } else { { let o118 = rt::get(&{ let o120 = v_understood.clone(); if rt::truthy(&o120) { o120 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o118) { o118 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G_FIRST_PHONE_TIME), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FIRST_PHONE_TIGHT), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_FIRST_PHONE_BUDGET));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FIRST_PHONE_SPEND), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_FIRST_PHONE_BUYING));
    }
    return Ok(rt::g(n::G_FIRST_PHONE_AGE));
}
static SIG__first_phone: rt::Sig = rt::Sig { name: "_first_phone", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The line of the answer for the symbol the person actually asked about.
pub fn _symbol_on_the_keyboard(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_names = V::Undef;
    let mut v_line = V::Undef;
    v_said = { let o127 = rt::get(&{ let o129 = v_understood.clone(); if rt::truthy(&o129) { o129 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o127) { o127 } else { { let o124 = rt::get(&{ let o126 = v_understood.clone(); if rt::truthy(&o126) { o126 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o124) { o124 } else { rt::k(K + 0 /*  */).clone() } } } };
    v_said = rt::lower(&v_said)?;
    let mut else131 = true;
    'l131: for x130 in rt::iter(&rt::g(n::G__SYMBOLS))? {
        let w132 = x130;
        let u132 = rt::unpack(&w132, 2)?;
        v_names = u132[0].clone();
        v_line = u132[1].clone();
        if { let mut r133 = false;
        'g133: for x134 in rt::iter(&v_names)? {
        let v_name = x134;
        if rt::contains(&v_said, &v_name)? { r133 = true; break 'g133; }
        }
r133 } {
            else131 = false;
            break 'l131;
        }
    }
    if else131 {
        return Ok(V::None);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 38 /* On a UK keyboard  */), &rt::bound(&v_line, "line")?)?, rt::k(K + 39))?);
}
static SIG__symbol_on_the_keyboard: rt::Sig = rt::Sig { name: "_symbol_on_the_keyboard", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A laptop to a TV is a cable; a phone is a cast. Which one was named decides the answer.
pub fn _to_the_tv(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_phone = V::Undef;
    v_clean = rt::lower(&{ let o135 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o135) { o135 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_phone = V::Bool({ let mut r136 = false;
    'g136: for x137 in rt::iter(rt::k(K + 40))? {
    let v_word = x137;
    if rt::contains(&v_clean, &v_word)? { r136 = true; break 'g136; }
    }
r136 });
    if rt::truthy(&v_phone) {
        return Ok(rt::k(K + 41).clone());
    }
    return Ok(rt::k(K + 42).clone());
}
static SIG__to_the_tv: rt::Sig = rt::Sig { name: "_to_the_tv", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The nuisance-calls card, or None when the ringing in the line is a person they know.
///
/// "my mum keeps ringing me", "my boss keeps calling me at the weekend" and "my neighbour keeps
/// ringing me about the fence" are relationship questions, and the Telephone Preference Service
/// is no use against them. A word list cannot make the call: a relation word is in both "my mum
/// keeps ringing me" and "my mum keeps getting calls from a scammer", and the second is exactly
/// the line the card is for. So this reads the shape instead - somebody the person knows, doing
/// the ringing - and stands the entry down only then.
pub fn _cold_calls(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o139 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o139) { o139 } else { { let o138 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o138) { o138 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?], &[])?)?, rt::k(K + 4 /*   */))?;
    if (rt::truthy(&rt::method(&rt::g(n::G_RINGING_ME), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_PERSON_WHO_RINGS), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_MARKETING_CALL), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_COLD_CALLS));
}
static SIG__cold_calls: rt::Sig = rt::Sig { name: "_cold_calls", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// False when the line asks how long a renewal takes and names nothing to cancel.
pub fn _a_renewal_that_takes_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o143 = rt::get(&{ let o145 = v_reading.clone(); if rt::truthy(&o145) { o145 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o143) { o143 } else { { let o140 = rt::get(&{ let o142 = v_reading.clone(); if rt::truthy(&o142) { o142 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o140) { o140 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?, rt::k(K + 4 /*   */))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__A_DURATION_ASK), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__SOMETHING_TO_CANCEL), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_renewal_that_takes_time: rt::Sig = rt::Sig { name: "_a_renewal_that_takes_time", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// A phone screen: one that is already cracked, or one the person wants kept whole.
///
/// "How do i stop my phone screen from cracking again" and "how do i protect my phone screen" ask
/// the question before the glass breaks, and were answered "put a protector and a case on it now,
/// so the crack does not spread" - advice about a crack they have not got. It is the same screen
/// and the same few pounds, so it is one row, and the line says which half of it is being asked.
pub fn _the_phone_screen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o146 = rt::get(&{ let o148 = v_reading.clone(); if rt::truthy(&o148) { o148 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o146) { o146 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 4 /*   */))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__THE_PHONE_CASE), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_BREAK_IN_THE_LINE), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 43).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__PREVENTION), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 44).clone());
    }
    return Ok(rt::k(K + 45).clone());
}
static SIG__the_phone_screen: rt::Sig = rt::Sig { name: "_the_phone_screen", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// A laptop or a desktop that got drink, rain or a spill in it.
///
/// The one thing that must be said first, and in the first sentence, is that the power stays
/// off: a wet board with current through it is what turns a drying job into a dead machine.
pub fn _laptop_water(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&{ let o152 = rt::get(&{ let o154 = v_reading.clone(); if rt::truthy(&o154) { o154 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o152) { o152 } else { { let o149 = rt::get(&{ let o151 = v_reading.clone(); if rt::truthy(&o151) { o151 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o149) { o149 } else { rt::k(K + 0 /*  */).clone() } } } })?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__STICKY), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 46).clone());
    }
    return Ok(rt::k(K + 47).clone());
}
static SIG__laptop_water: rt::Sig = rt::Sig { name: "_laptop_water", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line holds a charge level low enough that the phone needs saving.
///
/// A phone's charge is said as a percentage, and every number between 1 and 20 is the same
/// advice: switch Low Power Mode on now. The keys of `phone-nearly-flat` can only hold the few
/// figures somebody typed, so the figure is read as a shape. It is capped at twenty because
/// "my phone is on 80%" is a full battery, and the row already turns that line down.
pub fn _running_out_of_charge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_figure = V::Undef;
    'l157: for x155 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 48 /* \\b(\\d{1,3})\\s*(?:%|percent) */).clone(), { let o156 = v_line.clone(); if rt::truthy(&o156) { o156 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)? {
        v_figure = x155;
        if rt::le(&rt::b(B::int, &[v_figure.clone()], &[])?, &V::Int(20))? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__running_out_of_charge: rt::Sig = rt::Sig { name: "_running_out_of_charge", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The vacuum's filter, unless the filter in the room is another machine's.
///
/// A vacuum named in the line settles it. Otherwise the line has to be the conversation's first
/// mention of a filter: once the last turns are about a washer, a dryer or an extractor, "the
/// filter" is that machine's and the vacuum's monthly rinse is no answer to it.
pub fn _vacuum_filter_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_heard = V::Undef;
    v_said = rt::lower(&{ let o161 = rt::get(&{ let o163 = v_understood.clone(); if rt::truthy(&o163) { o163 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o161) { o161 } else { { let o158 = rt::get(&{ let o160 = v_understood.clone(); if rt::truthy(&o160) { o160 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o158) { o158 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    if { let mut r164 = false;
    'g164: for x165 in rt::iter(&rt::g(n::G_VACUUM_NAMES))? {
    let v_word = x165;
    if rt::contains(&v_said, &v_word)? { r164 = true; break 'g164; }
    }
r164 } {
        return Ok(rt::g(n::G_VACUUM_FILTER));
    }
    let r166: Result<(), rt::Exc> = 't166: {
        let _ = rt::tr!('t166, rt::import_from(crate::memory::ID, "topics"));
        v_heard = rt::tr!('t166, rt::lower(&rt::tr!('t166, rt::method(rt::k(K + 4 /*   */), "join", &[rt::tr!('t166, crate::memory::topics::context(&[v_memory.clone(), V::Int(3)]))], &[]))));
        let z167 = rt::tr!('t166, rt::add(rt::k(K + 4 /*   */), &rt::str(&if rt::isa(&v_memory, &[B::dict]) { rt::tr!('t166, rt::get(&{ let o169 = v_memory.clone(); if rt::truthy(&o169) { o169 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 49 /* topic */))) } else { rt::k(K + 0 /*  */).clone() })));
        rt::tr!('t166, rt::iadd(&mut v_heard, &z167));
        Ok(())
    };
    if let Err(e166) = r166 {
        {
            v_heard = rt::k(K + 0 /*  */).clone();
        }
    }
    if { let mut r170 = false;
    'g170: for x171 in rt::iter(&rt::g(n::G_FILTER_MACHINES))? {
    let v_word = x171;
    if rt::contains(&v_heard, &v_word)? { r170 = true; break 'g170; }
    }
r170 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::g(n::G_VACUUM_FILTER));
}
static SIG__vacuum_filter_reply: rt::Sig = rt::Sig { name: "_vacuum_filter_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about the alarm or asks to be woken, false when it reports waking.
pub fn _a_request_to_be_woken(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o173 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o173) { o173 } else { { let o172 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o172) { o172 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G_ALARM_ITSELF), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WAKING_IS_HAPPENING), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKING_ABOUT_WAKING), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_request_to_be_woken: rt::Sig = rt::Sig { name: "_a_request_to_be_woken", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Name the app, say it is free, and give the steps for a payment that is not the app's.
pub fn _free_app_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_word = V::Undef;
    let mut v_pretty = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l174: Vec<V> = Vec::new();
    for x175 in rt::iter(rt::k(K + 50))? {
    let v_key = x175;
    l174.push(rt::str(&{ let o176 = rt::get(&{ let o178 = v_understood.clone(); if rt::truthy(&o178) { o178 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o176) { o176 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l174 })?)?;
    v_name = rt::k(K + 51 /* That app */).clone();
    'l180: for x179 in rt::iter(&rt::g(n::G_FREE_PLATFORM_NAMES))? {
        let w181 = x179;
        let u181 = rt::unpack(&w181, 2)?;
        v_word = u181[0].clone();
        v_pretty = u181[1].clone();
        if rt::contains(&v_said, &v_word)? {
            v_name = v_pretty.clone();
            break 'l180;
        }
    }
    return Ok(rt::method(rt::k(K + 52), "format", &[v_name.clone()], &[])?);
}
static SIG__free_app_reply: rt::Sig = rt::Sig { name: "_free_app_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A stick or card wants exFAT; a disk being sold wants the files over-written, not just
/// the index taken out. A whole machine wiped clean is the factory-reset row's question.
pub fn _format_a_drive(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o185 = rt::get(&{ let o187 = v_understood.clone(); if rt::truthy(&o187) { o187 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o185) { o185 } else { { let o182 = rt::get(&{ let o184 = v_understood.clone(); if rt::truthy(&o184) { o184 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o182) { o182 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__FORMATTED_BY_MISTAKE), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G__A_STICK_OR_CARD), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_HARD_DISK), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 53).clone());
    }
    return Ok(rt::k(K + 54).clone());
}
static SIG__format_a_drive: rt::Sig = rt::Sig { name: "_format_a_drive", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The bin in the sentence, read from the whole sentence rather than from the word.
///
/// "the bin needs emptying" got "right-click the Recycle Bin on the desktop": the word `bin` was
/// the whole reading, and the bin in that sentence is the one under the sink. A bin is a
/// computer's only when the sentence says so - a recycle bin, a trash can, a laptop, a desktop, a
/// disk, files - which is what `topics.the_bin_is_on_a_machine` reads from the line's own words.
/// This row owns the computer's bin, so it stands down when the sentence names no machine, and
/// the kitchen bin's row owns that line.
pub fn _the_bin_is_the_one_on_the_computer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o188 = rt::get(&{ let o190 = v_understood.clone(); if rt::truthy(&o190) { o190 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* words */))?; if rt::truthy(&o188) { o188 } else { rt::k(K + 5).clone() } }], &[])?;
    if !rt::meets(&v_words, &rt::const_set(rt::k(K + 55), false))? {
        return Ok(V::Bool(true));
    }
    return Ok(crate::understanding::topics::the_bin_is_on_a_machine(&[v_understood.clone()])?);
}
static SIG__the_bin_is_the_one_on_the_computer: rt::Sig = rt::Sig { name: "_the_bin_is_the_one_on_the_computer", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a bare "bar" that is not a phone signal.
pub fn _a_signal_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_reading = { let o192 = v_understood.clone(); if rt::truthy(&o192) { o192 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::lower(&rt::str(&{ let o194 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o194) { o194 } else { { let o193 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o193) { o193 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_words = V::set({ let mut t195 = rt::Set::default();
    for x196 in rt::iter(&{ let o197 = rt::get(&v_reading, rt::k(K + 6 /* words */))?; if rt::truthy(&o197) { o197 } else { rt::k(K + 5).clone() } })? {
    let v_one = x196;
    let y195 = rt::lower(&rt::str(&v_one))?;
    rt::set_put(&mut t195, y195)?;
    }
t195 });
    if rt::meets(&v_words, &rt::g(n::G__A_SIGNAL_WORDS))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::is_none(&rt::method(&rt::g(n::G__A_COUNTED_BAR), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_signal_reading: rt::Sig = rt::Sig { name: "_a_signal_reading", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The bin and the version history, or - on a stick or a card - stop writing to the drive.
pub fn _recover_deleted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_thing = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o201 = rt::get(&{ let o203 = v_understood.clone(); if rt::truthy(&o203) { o203 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o201) { o201 } else { { let o198 = rt::get(&{ let o200 = v_understood.clone(); if rt::truthy(&o200) { o200 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o198) { o198 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G_NOWHERE_TO_KEEP_STILL), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_IN_A_FOLDER), "search", &[v_clean.clone()], &[])?)) {
        v_thing = if rt::truthy(&rt::method(&rt::g(n::G_A_CARD), "search", &[v_clean.clone()], &[])?) { rt::k(K + 56 /* card */).clone() } else { if rt::truthy(&rt::method(&rt::g(n::G_A_DRIVE), "search", &[v_clean.clone()], &[])?) { rt::k(K + 57 /* drive */).clone() } else { rt::k(K + 58 /* stick */).clone() } };
        return Ok(rt::method(&rt::g(n::G_RECOVER_ON_A_DRIVE), "format", &[], &[("thing", v_thing.clone())])?);
    }
    return Ok(rt::g(n::G_RECOVER_IN_A_BIN));
}
static SIG__recover_deleted: rt::Sig = rt::Sig { name: "_recover_deleted", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _tech_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_avoid = V::Undef;
    v_text = { let o204 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o204) { o204 } else { rt::k(K + 0 /*  */).clone() } };
    v_words = { let o205 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o205) { o205 } else { V::list(vec![]) } };
    'l207: for x206 in rt::iter(&rt::g(n::G__TECH_WORDS))? {
        let w208 = x206;
        let u208 = rt::unpack(&w208, 3)?;
        v_keys = u208[0].clone();
        v_reply = u208[1].clone();
        v_avoid = u208[2].clone();
        if !{ let mut r209 = false;
        'g209: for x210 in rt::iter(&v_keys)? {
        let v_key = x210;
        if (rt::contains(&v_text, &v_key)? || rt::contains(&v_words, &v_key)?) { r209 = true; break 'g209; }
        }
r209 } {
            continue 'l207;
        }
        if { let mut r211 = false;
        'g211: for x212 in rt::iter(&v_avoid)? {
        let v_word = x212;
        if (rt::contains(&v_text, &v_word)? || rt::contains(&v_words, &v_word)?) { r211 = true; break 'g211; }
        }
r211 } {
            continue 'l207;
        }
        return Ok(v_reply.clone());
    }
    return Ok(V::None);
}
static SIG__tech_word: rt::Sig = rt::Sig { name: "_tech_word", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A watch line is this card's only when the line is about a mark on the glass.
pub fn _the_watch_is_marked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::set({ let mut t213 = rt::Set::default();
    for x214 in rt::iter(&{ let o215 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o215) { o215 } else { rt::k(K + 5).clone() } })? {
    let v_w = x214;
    let y213 = rt::lower(&v_w)?;
    rt::set_put(&mut t213, y213)?;
    }
t213 });
    return Ok(V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 59), true))?));
}
static SIG__the_watch_is_marked: rt::Sig = rt::Sig { name: "_the_watch_is_marked", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_the_bin_is_on_a_machine, rt::import_from(crate::understanding::topics::ID, "the_bin_is_on_a_machine")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_not_a_sleepy_body, rt::import_from(crate::knowledge::lookup::ID, "not_a_sleepy_body")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 60).clone());
    rt::gset(n::G__SPECTACLES_IN_THE_LINE, rt::pattern(rt::k(K + 61), &V::Int(2))?);
    rt::gset(n::G__PRICE_ASKED, rt::pattern(rt::k(K + 62), &V::Int(2))?);
    rt::gset(n::G__A_DAMAGE_IN_THE_LINE, rt::pattern(rt::k(K + 63), &V::Int(2))?);
    rt::gset(n::G__A_PHONE_WORD, rt::pattern(rt::k(K + 64), &V::Int(2))?);
    rt::gset(n::G_PHONE_KINDS, rt::k(K + 65).clone());
    rt::gset(n::G__GLASS_IN_SOMETHING_ELSE, rt::pattern(rt::k(K + 66), &V::Int(2))?);
    rt::gset(n::G__the_line, rt::def(&SIG__the_line, vec![], self::_the_line));
    rt::gset(n::G__not_a_charging_ask, rt::def(&SIG__not_a_charging_ask, vec![], self::_not_a_charging_ask));
    rt::gset(n::G__A_SCRATCH_IN_THE_LINE, rt::pattern(rt::k(K + 67), &V::Int(2))?);
    rt::gset(n::G__A_BREAK_IN_THE_LINE, rt::pattern(rt::k(K + 68), &V::Int(2))?);
    rt::gset(n::G__the_glass_in_a_phone, rt::def(&SIG__the_glass_in_a_phone, vec![], self::_the_glass_in_a_phone));
    rt::gset(n::G_PLATFORM_MAC, rt::pattern(rt::k(K + 69), &V::Int(2))?);
    rt::gset(n::G_PLATFORM_WINDOWS, rt::pattern(rt::k(K + 70 /* \\b(?:windows|pc|surface|chromebook)\\b */), &V::Int(2))?);
    rt::gset(n::G__platform_named, rt::def(&SIG__platform_named, vec![], self::_platform_named));
    rt::gset(n::G_COMPUTER_WORDS, rt::pattern(rt::k(K + 71), &V::Int(2))?);
    rt::gset(n::G_FAN_WORDS, rt::pattern(rt::k(K + 72 /* \\b(?:fan|fans)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_fan_is_the_computers, rt::def(&SIG__a_fan_is_the_computers, vec![], self::_a_fan_is_the_computers));
    rt::gset(n::G__mac_first, rt::def(&SIG__mac_first, vec![], self::_mac_first));
    rt::gset(n::G_BATTERY_HEALTH_MAC, rt::k(K + 73).clone());
    rt::gset(n::G_BATTERY_HEALTH_WINDOWS, rt::k(K + 74).clone());
    rt::gset(n::G_BATTERY_HEALTH_TAIL, rt::k(K + 75).clone());
    rt::gset(n::G__wifi_drops, rt::def(&SIG__wifi_drops, vec![], self::_wifi_drops));
    rt::gset(n::G__battery_health, rt::def(&SIG__battery_health, vec![], self::_battery_health));
    rt::gset(n::G__empty_trash, rt::def(&SIG__empty_trash, vec![], self::_empty_trash));
    rt::gset(n::G__force_quit, rt::def(&SIG__force_quit, vec![], self::_force_quit));
    rt::gset(n::G__default_browser, rt::def(&SIG__default_browser, vec![], self::_default_browser));
    rt::gset(n::G_UNINSTALL_PROGRAM_MAC, rt::k(K + 76).clone());
    rt::gset(n::G_UNINSTALL_PROGRAM_WINDOWS, rt::k(K + 77).clone());
    rt::gset(n::G_UNINSTALL_PROGRAM_TAIL, rt::k(K + 78).clone());
    rt::gset(n::G__uninstall_program, rt::def(&SIG__uninstall_program, vec![], self::_uninstall_program));
    rt::gset(n::G_UNINSTALL_APP_MAC, rt::k(K + 79).clone());
    rt::gset(n::G_UNINSTALL_APP_WINDOWS, rt::k(K + 80).clone());
    rt::gset(n::G_UNINSTALL_APP_PHONE, rt::k(K + 81).clone());
    rt::gset(n::G_UNINSTALL_APP_TAIL, rt::k(K + 82).clone());
    rt::gset(n::G__uninstall_app, rt::def(&SIG__uninstall_app, vec![], self::_uninstall_app));
    rt::gset(n::G_SOCIAL_DELETE, rt::k(K + 83).clone());
    rt::gset(n::G_SERVICE_ACCOUNTS, rt::k(K + 84).clone());
    rt::gset(n::G_SERVICE_ACCOUNT_NAMES, rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_SERVICE_ACCOUNTS, "SERVICE_ACCOUNTS")?], &[])?, rt::k(K + 85))?);
    rt::gset(n::G__service_delete_reply, rt::def(&SIG__service_delete_reply, vec![], self::_service_delete_reply));
    rt::gset(n::G__social_delete_reply, rt::def(&SIG__social_delete_reply, vec![], self::_social_delete_reply));
    rt::gset(n::G__SYMBOLS, rt::k(K + 86).clone());
    rt::gset(n::G_METER_READING, rt::k(K + 87).clone());
    rt::gset(n::G_METER_TOP_UP, rt::k(K + 88).clone());
    rt::gset(n::G__SIM_HOW_TO, rt::pattern(rt::k(K + 89), &V::Int(2))?);
    rt::gset(n::G__SIM_FAULT, rt::pattern(rt::k(K + 90), &V::Int(2))?);
    rt::gset(n::G__SIM_HOW_TO_REPLY, rt::k(K + 91).clone());
    rt::gset(n::G__SIM_FAULT_REPLY, rt::k(K + 92).clone());
    rt::gset(n::G__sim_reply, rt::def(&SIG__sim_reply, vec![], self::_sim_reply));
    rt::gset(n::G__JUNK_SAID, rt::pattern(rt::k(K + 93), &V::Int(2))?);
    rt::gset(n::G__A_FULL_BOX, rt::pattern(rt::k(K + 94), &V::Int(2))?);
    rt::gset(n::G__junk_or_a_full_box, rt::def(&SIG__junk_or_a_full_box, vec![], self::_junk_or_a_full_box));
    rt::gset(n::G__meter_reply, rt::def(&SIG__meter_reply, vec![], self::_meter_reply));
    rt::gset(n::G_WIFI_STICKER, rt::k(K + 95).clone());
    rt::gset(n::G_WIFI_CHANGE, rt::k(K + 96).clone());
    rt::gset(n::G_WIFI_RESET, rt::k(K + 97).clone());
    rt::gset(n::G_ROUTER_FACTORY, rt::k(K + 98).clone());
    rt::gset(n::G__ROUTER_WHERE, rt::k(K + 99).clone());
    rt::gset(n::G__router_place, rt::def(&SIG__router_place, vec![], self::_router_place));
    rt::gset(n::G__WIFI_WORD, rt::pattern(rt::k(K + 100), &V::Int(0))?);
    rt::gset(n::G__wifi_is_what_it_is_about, rt::def(&SIG__wifi_is_what_it_is_about, vec![], self::_wifi_is_what_it_is_about));
    rt::gset(n::G__wifi_password_reply, rt::def(&SIG__wifi_password_reply, vec![], self::_wifi_password_reply));
    rt::gset(n::G_WIFI_LOCKED_SHORT, rt::k(K + 101).clone());
    rt::gset(n::G_ROUTER_WIPED, rt::k(K + 102).clone());
    rt::gset(n::G__WIPE_ASKS, rt::k(K + 103).clone());
    rt::gset(n::G__router_factory_reply, rt::def(&SIG__router_factory_reply, vec![], self::_router_factory_reply));
    rt::gset(n::G__admin_locked_reply, rt::def(&SIG__admin_locked_reply, vec![], self::_admin_locked_reply));
    rt::gset(n::G__DESKTOP_WORDS, rt::k(K + 104).clone());
    rt::gset(n::G__MAC_WORDS, rt::k(K + 105).clone());
    rt::gset(n::G__DARK_MODE_PHONE, rt::k(K + 106).clone());
    rt::gset(n::G__ADD_TO_WALLET, rt::k(K + 107).clone());
    rt::gset(n::G__TAP_PROBLEM, rt::k(K + 108).clone());
    rt::gset(n::G__TAP_REPLY, rt::k(K + 109).clone());
    rt::gset(n::G_DEBT_SHAPE, rt::k(K + 110).clone());
    rt::gset(n::G_WALLET_NAMED, rt::k(K + 111).clone());
    rt::gset(n::G_SCREEN_NAMED, rt::k(K + 112).clone());
    rt::gset(n::G__SCREEN_NAMED_RE, rt::pattern(&rt::rem(rt::k(K + 113 /* \\b(?:%s)\\b */), &rt::method(rt::k(K + 114 /* | */), "join", &[rt::g_checked(n::G_SCREEN_NAMED, "SCREEN_NAMED")?], &[])?)?, &V::Int(2))?);
    rt::gset(n::G__a_screen_is_named, rt::def(&SIG__a_screen_is_named, vec![], self::_a_screen_is_named));
    rt::gset(n::G__A_PAPER_APPLICATION, rt::pattern(rt::k(K + 115), &V::Int(2))?);
    rt::gset(n::G__ON_A_DEVICE, rt::pattern(rt::k(K + 116), &V::Int(2))?);
    rt::gset(n::G__an_app_not_a_paper, rt::def(&SIG__an_app_not_a_paper, vec![], self::_an_app_not_a_paper));
    rt::gset(n::G_CABLE_PREVENT_ASK, rt::pattern(rt::k(K + 117), &V::Int(2))?);
    rt::gset(n::G_CABLE_DAMAGE_NOW, rt::pattern(rt::k(K + 118), &V::Int(2))?);
    rt::gset(n::G__cable_fault_not_the_care_question, rt::def(&SIG__cable_fault_not_the_care_question, vec![], self::_cable_fault_not_the_care_question));
    rt::gset(n::G__A_PHONE_IN_THE_LINE, rt::pattern(rt::k(K + 119), &V::Int(0))?);
    rt::gset(n::G__the_block_is_the_phones, rt::def(&SIG__the_block_is_the_phones, vec![], self::_the_block_is_the_phones));
    rt::gset(n::G__a_wallet_is_named, rt::def(&SIG__a_wallet_is_named, vec![], self::_a_wallet_is_named));
    rt::gset(n::G__card_on_a_phone, rt::def(&SIG__card_on_a_phone, vec![], self::_card_on_a_phone));
    rt::gset(n::G__dark_mode_reply, rt::def(&SIG__dark_mode_reply, vec![], self::_dark_mode_reply));
    rt::gset(n::G_FIRST_PHONE_SPEND, rt::pattern(rt::k(K + 120), &V::Int(0))?);
    rt::gset(n::G_FIRST_PHONE_BUYING, rt::k(K + 121).clone());
    rt::gset(n::G_FIRST_PHONE_AGE, rt::k(K + 122).clone());
    rt::gset(n::G_FIRST_PHONE_TIGHT, rt::pattern(rt::k(K + 123), &V::Int(0))?);
    rt::gset(n::G_FIRST_PHONE_BUDGET, rt::k(K + 124).clone());
    rt::gset(n::G_FIRST_PHONE_TIME, rt::pattern(rt::k(K + 125), &V::Int(0))?);
    rt::gset(n::G__first_phone, rt::def(&SIG__first_phone, vec![], self::_first_phone));
    rt::gset(n::G__symbol_on_the_keyboard, rt::def(&SIG__symbol_on_the_keyboard, vec![], self::_symbol_on_the_keyboard));
    rt::gset(n::G__to_the_tv, rt::def(&SIG__to_the_tv, vec![], self::_to_the_tv));
    rt::gset(n::G_PERSON_WHO_RINGS, rt::pattern(rt::k(K + 126), &V::Int(0))?);
    rt::gset(n::G_RINGING_ME, rt::pattern(rt::k(K + 127), &V::Int(0))?);
    rt::gset(n::G_MARKETING_CALL, rt::pattern(rt::k(K + 128), &V::Int(0))?);
    rt::gset(n::G_COLD_CALLS, rt::k(K + 129).clone());
    rt::gset(n::G__cold_calls, rt::def(&SIG__cold_calls, vec![], self::_cold_calls));
    rt::gset(n::G_ABROAD_PLACES, rt::k(K + 130).clone());
    rt::gset(n::G_ABROAD, rt::add(rt::k(K + 131), &rt::g_checked(n::G_ABROAD_PLACES, "ABROAD_PLACES")?)?);
    rt::gset(n::G__STICKY, rt::pattern(rt::k(K + 132), &V::Int(0))?);
    rt::gset(n::G__PREVENTION, rt::pattern(rt::k(K + 133), &V::Int(0))?);
    rt::gset(n::G__THE_PHONE_CASE, rt::pattern(rt::k(K + 134), &V::Int(2))?);
    rt::gset(n::G__A_DURATION_ASK, rt::pattern(rt::k(K + 135), &V::Int(2))?);
    rt::gset(n::G__SOMETHING_TO_CANCEL, rt::pattern(rt::k(K + 136), &V::Int(2))?);
    rt::gset(n::G__a_renewal_that_takes_time, rt::def(&SIG__a_renewal_that_takes_time, vec![], self::_a_renewal_that_takes_time));
    rt::gset(n::G__the_phone_screen, rt::def(&SIG__the_phone_screen, vec![], self::_the_phone_screen));
    rt::gset(n::G__laptop_water, rt::def(&SIG__laptop_water, vec![], self::_laptop_water));
    rt::gset(n::G__running_out_of_charge, rt::def(&SIG__running_out_of_charge, vec![], self::_running_out_of_charge));
    rt::gset(n::G_APP_ACCOUNT_WORDS, rt::k(K + 137).clone());
    rt::gset(n::G_PAID_SERVICES, rt::k(K + 138).clone());
    rt::gset(n::G_FILTER_MACHINES, rt::k(K + 139).clone());
    rt::gset(n::G_VACUUM_NAMES, rt::k(K + 140).clone());
    rt::gset(n::G_VACUUM_FILTER, rt::k(K + 141).clone());
    rt::gset(n::G__vacuum_filter_reply, rt::def(&SIG__vacuum_filter_reply, vec![], self::_vacuum_filter_reply));
    rt::gset(n::G_WAKING_IS_HAPPENING, rt::pattern(rt::k(K + 142), &V::Int(2))?);
    rt::gset(n::G_ASKING_ABOUT_WAKING, rt::pattern(rt::k(K + 143), &V::Int(2))?);
    rt::gset(n::G_ALARM_ITSELF, rt::pattern(rt::k(K + 144 /* \\b(?:alarm|alarms|snooze|snoozed|clock app)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_request_to_be_woken, rt::def(&SIG__a_request_to_be_woken, vec![], self::_a_request_to_be_woken));
    rt::gset(n::G_FREE_PLATFORM_NAMES, rt::k(K + 145).clone());
    rt::gset(n::G__free_app_reply, rt::def(&SIG__free_app_reply, vec![], self::_free_app_reply));
    rt::gset(n::G__A_STICK_OR_CARD, rt::pattern(rt::k(K + 146), &V::Int(2))?);
    rt::gset(n::G__A_HARD_DISK, rt::pattern(rt::k(K + 147), &V::Int(2))?);
    rt::gset(n::G__FORMAT_ASKS, rt::k(K + 148).clone());
    rt::gset(n::G__FORMATTED_BY_MISTAKE, rt::pattern(rt::k(K + 149), &V::Int(2))?);
    rt::gset(n::G__format_a_drive, rt::def(&SIG__format_a_drive, vec![], self::_format_a_drive));
    rt::gset(n::G__the_bin_is_the_one_on_the_computer, rt::def(&SIG__the_bin_is_the_one_on_the_computer, vec![], self::_the_bin_is_the_one_on_the_computer));
    rt::gset(n::G__A_SIGNAL_WORDS, rt::b(B::frozenset, &[rt::k(K + 150).clone()], &[])?);
    rt::gset(n::G__A_COUNTED_BAR, rt::pattern(rt::k(K + 151 /* \\b(?:one|two|no|zero|single|any)\\s+bars?\\b */), &V::Int(0))?);
    rt::gset(n::G__a_signal_reading, rt::def(&SIG__a_signal_reading, vec![], self::_a_signal_reading));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_NOWHERE_TO_KEEP_STILL, rt::pattern(rt::k(K + 152), &V::Int(2))?);
    rt::gset(n::G_IN_A_FOLDER, rt::pattern(rt::k(K + 153), &V::Int(2))?);
    rt::gset(n::G_RECOVER_IN_A_BIN, rt::k(K + 154).clone());
    rt::gset(n::G_RECOVER_ON_A_DRIVE, rt::k(K + 155).clone());
    rt::gset(n::G_A_CARD, rt::pattern(rt::k(K + 156 /* \\b(?:sd card|memory card|micro sd|card|cards)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_DRIVE, rt::pattern(rt::k(K + 157), &V::Int(2))?);
    rt::gset(n::G__recover_deleted, rt::def(&SIG__recover_deleted, vec![], self::_recover_deleted));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i216: Vec<V> = Vec::new();
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 158 /* type-an-accent */).clone(), rt::k(K + 159).clone(), rt::k(K + 160).clone(), rt::k(K + 161).clone(), V::Int(0), rt::k(K + 162).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 163 /* phone-battery-replace */).clone(), rt::k(K + 164).clone(), rt::k(K + 165).clone(), rt::k(K + 166).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 167 /* phone-battery-drain */).clone(), rt::k(K + 168).clone(), rt::k(K + 169).clone(), rt::k(K + 170).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 171 /* phone-battery-health */).clone(), rt::k(K + 172).clone(), rt::k(K + 173).clone(), rt::k(K + 174).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 175 /* phone-battery-cycles */).clone(), rt::k(K + 176).clone(), rt::k(K + 177).clone(), rt::k(K + 178).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 179 /* phone-battery-care */).clone(), rt::k(K + 180).clone(), rt::k(K + 181).clone(), rt::k(K + 182).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 183 /* phone-not-charging */).clone(), rt::k(K + 184).clone(), rt::k(K + 185).clone(), rt::k(K + 186).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 187 /* phone-charge-time */).clone(), rt::k(K + 188).clone(), rt::k(K + 189).clone(), rt::k(K + 190).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 191 /* phone-overnight-charge */).clone(), rt::k(K + 192).clone(), rt::k(K + 193).clone(), rt::k(K + 194).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 195 /* phone-hot */).clone(), rt::k(K + 196).clone(), rt::k(K + 197).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 198 /* phone-screen-dim */).clone(), rt::k(K + 199).clone(), rt::k(K + 200).clone(), rt::k(K + 201).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 202 /* phone-screen-damage */).clone(), rt::k(K + 203).clone(), rt::k(K + 204).clone(), rt::k(K + 205).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 206 /* dust-out-of-laptop */).clone(), rt::k(K + 207).clone(), rt::k(K + 208).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 209 /* delete-social-account */).clone(), rt::k(K + 210).clone(), rt::g(n::G__social_delete_reply), rt::k(K + 211).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 212 /* close-a-service-account */).clone(), V::tuple(vec![rt::g_checked(n::G_SERVICE_ACCOUNT_NAMES, "SERVICE_ACCOUNT_NAMES")?, rt::k(K + 213).clone(), rt::k(K + 214).clone()]), rt::g(n::G__service_delete_reply), rt::k(K + 215).clone(), V::Int(0), rt::k(K + 214).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 216 /* block-number */).clone(), rt::k(K + 217).clone(), rt::k(K + 218).clone(), rt::k(K + 219).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_block_is_the_phones), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 220 /* earbud-quiet */).clone(), rt::k(K + 221).clone(), rt::k(K + 222).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 223 /* headphones-tangle */).clone(), rt::k(K + 224).clone(), rt::k(K + 225).clone(), rt::k(K + 226).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 227 /* headphones-fit */).clone(), rt::k(K + 228).clone(), rt::k(K + 229).clone(), rt::k(K + 230).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 231 /* video-call-sound */).clone(), rt::k(K + 232).clone(), rt::k(K + 233).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 234 /* mobile-data-abroad */).clone(), V::tuple(vec![rt::add(rt::k(K + 235), &rt::g_checked(n::G_ABROAD, "ABROAD")?)?, rt::k(K + 236).clone()]), rt::k(K + 237).clone(), rt::k(K + 238).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 239 /* phone-slow */).clone(), rt::k(K + 240).clone(), rt::k(K + 241).clone(), rt::k(K + 242).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 243 /* laptop-storage-full */).clone(), rt::k(K + 244).clone(), rt::k(K + 245).clone(), rt::k(K + 246).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 247 /* mailbox-full */).clone(), rt::k(K + 248).clone(), rt::k(K + 249).clone(), rt::k(K + 250).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 251 /* phone-no-sim */).clone(), rt::k(K + 252).clone(), rt::g(n::G__sim_reply), rt::k(K + 253).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 254 /* email-not-syncing */).clone(), rt::k(K + 255).clone(), rt::k(K + 256).clone(), rt::k(K + 257).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 258 /* tv-remote-dead */).clone(), rt::k(K + 259).clone(), rt::k(K + 260).clone(), rt::k(K + 261).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 262 /* touch-screen-dead */).clone(), rt::k(K + 263).clone(), rt::k(K + 264).clone(), rt::k(K + 265).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 266 /* laptop-battery-drain */).clone(), rt::k(K + 267).clone(), rt::k(K + 268).clone(), rt::k(K + 269).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 270 /* laptop-not-charging */).clone(), rt::k(K + 271).clone(), rt::k(K + 272).clone(), rt::k(K + 273).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 274 /* phone-wont-turn-on */).clone(), V::tuple(vec![rt::k(K + 275).clone(), rt::add(&rt::g_checked(n::G_PHONE_KINDS, "PHONE_KINDS")?, rt::k(K + 276))?]), rt::k(K + 277).clone(), rt::k(K + 278).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 279 /* phone-cracked-screen */).clone(), rt::k(K + 280).clone(), rt::g(n::G__the_phone_screen), rt::k(K + 281).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_glass_in_a_phone), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 282 /* phone-broken */).clone(), rt::k(K + 283).clone(), rt::k(K + 284).clone(), rt::k(K + 285).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 286 /* power-bank */).clone(), rt::k(K + 287).clone(), rt::k(K + 288).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 289 /* power-bank-use */).clone(), rt::k(K + 290).clone(), rt::k(K + 291).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 292).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 293 /* phone-lost */).clone(), rt::k(K + 294).clone(), rt::k(K + 295).clone(), rt::k(K + 296).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 297 /* new-phone-transfer */).clone(), rt::k(K + 298).clone(), rt::k(K + 299).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 300 /* tv-screen-cracked */).clone(), rt::k(K + 301).clone(), rt::k(K + 302).clone(), rt::k(K + 303).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 304 /* screen-blank */).clone(), rt::k(K + 305).clone(), rt::k(K + 306).clone(), rt::k(K + 307).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 308 /* phone-water-resistant */).clone(), rt::k(K + 309).clone(), rt::k(K + 310).clone(), rt::k(K + 311).clone(), V::Int(2), rt::k(K + 312).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 313 /* watch-water-resistant */).clone(), rt::k(K + 314).clone(), rt::k(K + 315).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 316 /* phone-water */).clone(), rt::k(K + 317).clone(), rt::k(K + 318).clone(), rt::k(K + 319).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::k(K + 320).clone()])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 321 /* wet-gadget */).clone(), rt::k(K + 322).clone(), rt::k(K + 323).clone(), rt::k(K + 324).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::k(K + 325).clone()])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 326 /* laptop-shuts-down */).clone(), rt::k(K + 327).clone(), rt::k(K + 328).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 329 /* laptop-battery-not-holding */).clone(), rt::k(K + 330).clone(), rt::k(K + 331).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 332 /* laptop-screen-cracked */).clone(), rt::k(K + 333).clone(), rt::k(K + 334).clone(), rt::k(K + 335).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 336 /* laptop-restart-request */).clone(), rt::k(K + 337).clone(), rt::k(K + 338).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 339 /* laptop-fan-loud */).clone(), rt::k(K + 340).clone(), rt::k(K + 341).clone(), rt::k(K + 342).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 343 /* share-a-file */).clone(), rt::k(K + 344).clone(), rt::k(K + 345).clone(), rt::k(K + 346).clone(), V::Int(1), rt::k(K + 347).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 348 /* laptop-not-responding */).clone(), rt::k(K + 349).clone(), rt::k(K + 350).clone(), rt::k(K + 351).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 352 /* laptop-slow */).clone(), rt::k(K + 353).clone(), rt::k(K + 354).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 355 /* mac-slow */).clone(), rt::k(K + 356).clone(), rt::k(K + 357).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 358 /* mac-empty-trash */).clone(), rt::k(K + 359).clone(), rt::g(n::G__empty_trash), rt::k(K + 360).clone(), V::Int(0), rt::k(K + 361).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_bin_is_the_one_on_the_computer), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 362 /* mac-force-quit */).clone(), rt::k(K + 363).clone(), rt::g(n::G__force_quit), rt::k(K + 364).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 365 /* default-browser-change */).clone(), rt::k(K + 366).clone(), rt::g(n::G__default_browser), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 367 /* laptop-battery-health */).clone(), rt::k(K + 368).clone(), rt::g(n::G__battery_health), rt::k(K + 369).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 370 /* laptop-battery-cost */).clone(), rt::k(K + 371).clone(), rt::k(K + 372).clone(), rt::k(K + 373).clone(), V::Int(2), rt::k(K + 374).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 375 /* laptop-battery-care */).clone(), rt::k(K + 376).clone(), rt::k(K + 377).clone(), rt::k(K + 378).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 379 /* device-lifespan */).clone(), rt::k(K + 380).clone(), rt::k(K + 381).clone(), rt::k(K + 382).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 383 /* laptop-repair-or-replace */).clone(), rt::k(K + 384).clone(), rt::k(K + 385).clone(), rt::k(K + 386).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 387 /* phone-how-long */).clone(), rt::k(K + 388).clone(), rt::k(K + 389).clone(), rt::k(K + 390).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 391 /* phone-contract-length */).clone(), rt::k(K + 392).clone(), rt::k(K + 393).clone(), rt::k(K + 394).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 395 /* phone-repair-or-replace */).clone(), rt::k(K + 396).clone(), rt::k(K + 397).clone(), rt::k(K + 398).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 399 /* laptop-overheating */).clone(), rt::k(K + 400).clone(), rt::k(K + 401).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 402 /* print-from-phone */).clone(), rt::k(K + 403).clone(), rt::k(K + 404).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 405 /* printer-not-printing */).clone(), rt::k(K + 406).clone(), rt::k(K + 407).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 408 /* printer-slow */).clone(), rt::k(K + 409).clone(), rt::k(K + 410).clone(), rt::k(K + 411).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 412 /* change-printer-ink */).clone(), rt::k(K + 413).clone(), rt::k(K + 414).clone(), rt::k(K + 415).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 416 /* printer-wifi */).clone(), rt::k(K + 417).clone(), rt::k(K + 418).clone(), rt::k(K + 419).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 420 /* print-both-sides */).clone(), rt::k(K + 421).clone(), rt::k(K + 422).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 423 /* parcel-address */).clone(), rt::k(K + 424).clone(), rt::k(K + 425).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 426 /* browser-slow */).clone(), rt::k(K + 427).clone(), rt::k(K + 428).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 429 /* wifi-signin */).clone(), rt::k(K + 430).clone(), rt::k(K + 431).clone(), rt::k(K + 432).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 433 /* wifi-dropping */).clone(), rt::k(K + 434).clone(), rt::k(K + 435).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 436 /* broadband-cheapest */).clone(), rt::k(K + 437).clone(), rt::k(K + 438).clone(), rt::k(K + 439).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 440 /* wifi-slow */).clone(), rt::k(K + 441).clone(), rt::k(K + 442).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 443 /* broadband-speed-to-buy */).clone(), rt::k(K + 444).clone(), rt::k(K + 445).clone(), rt::k(K + 446).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 447 /* wifi-booster */).clone(), rt::k(K + 448).clone(), rt::k(K + 449).clone(), rt::k(K + 450).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__wifi_is_what_it_is_about), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 451 /* wifi-mesh */).clone(), rt::k(K + 452).clone(), rt::k(K + 453).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 454 /* wifi-password */).clone(), rt::k(K + 455).clone(), rt::g(n::G__wifi_password_reply), rt::k(K + 456).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 457 /* router-buy */).clone(), rt::k(K + 458).clone(), rt::k(K + 459).clone(), rt::k(K + 460).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 461 /* where-the-router-goes */).clone(), rt::k(K + 462).clone(), rt::g(n::G__router_place), rt::k(K + 463).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 464 /* router-restart */).clone(), rt::k(K + 465).clone(), rt::k(K + 466).clone(), rt::k(K + 467).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 468 /* router-factory-reset */).clone(), rt::k(K + 469).clone(), rt::g(n::G__router_factory_reply), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 470 /* router-admin-password */).clone(), rt::k(K + 471).clone(), rt::g(n::G__admin_locked_reply), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 472 /* wifi-vs-internet */).clone(), rt::k(K + 473).clone(), rt::k(K + 474).clone(), rt::k(K + 475).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 476 /* home-broadband-price */).clone(), rt::k(K + 477).clone(), rt::k(K + 478).clone(), rt::k(K + 479).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 480 /* home-broadband-choice */).clone(), rt::k(K + 481).clone(), rt::k(K + 482).clone(), rt::k(K + 483).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 484 /* home-landline */).clone(), rt::k(K + 485).clone(), rt::k(K + 486).clone(), rt::k(K + 487).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 488 /* app-wont-open */).clone(), rt::k(K + 489).clone(), rt::k(K + 490).clone(), rt::k(K + 491).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_app_not_a_paper), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 492 /* phone-nearly-flat */).clone(), rt::k(K + 493).clone(), rt::k(K + 494).clone(), rt::k(K + 495).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, V::tuple(vec![rt::g(n::G__running_out_of_charge)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 496 /* charger-hot */).clone(), rt::k(K + 497).clone(), rt::k(K + 498).clone(), rt::k(K + 499).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 500 /* cable-frayed */).clone(), rt::k(K + 501).clone(), rt::k(K + 502).clone(), rt::k(K + 503).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__cable_fault_not_the_care_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 504 /* found-phone-ransom */).clone(), rt::k(K + 505).clone(), rt::k(K + 506).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 507).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 508 /* password-manager */).clone(), rt::k(K + 509).clone(), rt::k(K + 510).clone(), rt::k(K + 511).clone(), V::Int(0), rt::k(K + 512).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 513 /* forgot-apple-id */).clone(), rt::k(K + 514).clone(), rt::k(K + 515).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 516 /* parcel-scam */).clone(), rt::k(K + 517).clone(), rt::k(K + 518).clone(), rt::k(K + 519).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 520 /* password-reset */).clone(), rt::k(K + 521).clone(), rt::k(K + 522).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 523 /* strong-password */).clone(), rt::k(K + 524).clone(), rt::k(K + 525).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 526 /* two-factor */).clone(), rt::k(K + 527).clone(), rt::k(K + 528).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 529 /* phishing-email */).clone(), rt::k(K + 530).clone(), rt::k(K + 531).clone(), rt::k(K + 532).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 533 /* scam-text */).clone(), rt::k(K + 534).clone(), rt::k(K + 535).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 536 /* email-hacked */).clone(), rt::k(K + 537).clone(), rt::k(K + 538).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 539 /* public-wifi-banking */).clone(), rt::k(K + 540).clone(), rt::k(K + 541).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 542 /* spam-email */).clone(), rt::k(K + 543).clone(), rt::k(K + 544).clone(), rt::k(K + 545).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__junk_or_a_full_box), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 546 /* landline-dead */).clone(), rt::k(K + 547).clone(), rt::k(K + 548).clone(), rt::k(K + 549).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 550 /* spam-calls */).clone(), rt::k(K + 551).clone(), rt::k(K + 552).clone(), rt::k(K + 553).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 554 /* unknown-calls */).clone(), rt::k(K + 555).clone(), rt::k(K + 556).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 557 /* unasked-security-codes */).clone(), rt::k(K + 558).clone(), rt::k(K + 559).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 560 /* bank-call-scam */).clone(), rt::k(K + 561).clone(), rt::k(K + 562).clone(), rt::k(K + 563).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 564 /* computer-virus */).clone(), rt::k(K + 565).clone(), rt::k(K + 566).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 567 /* vpn */).clone(), rt::k(K + 568).clone(), rt::k(K + 569).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 570 /* backup-photos */).clone(), rt::k(K + 571).clone(), rt::k(K + 572).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 573 /* cloud-storage */).clone(), rt::k(K + 574).clone(), rt::k(K + 575).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 576 /* cloud-price */).clone(), rt::k(K + 577).clone(), rt::k(K + 578).clone(), rt::k(K + 579).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 580 /* notifications-night */).clone(), rt::k(K + 581).clone(), rt::k(K + 582).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 583).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 584 /* passkey */).clone(), rt::k(K + 585).clone(), rt::k(K + 586).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 587 /* screenshot-windows */).clone(), rt::k(K + 588).clone(), rt::k(K + 589).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 590 /* screenshot-mac */).clone(), rt::k(K + 591).clone(), rt::k(K + 592).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 593 /* screenshot-phone */).clone(), rt::k(K + 594).clone(), rt::k(K + 595).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 596 /* screenshot-chromebook */).clone(), rt::k(K + 597).clone(), rt::k(K + 598).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 599 /* screenshot-kindle */).clone(), rt::k(K + 600).clone(), rt::k(K + 601).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 602 /* bluetooth-car */).clone(), rt::k(K + 603).clone(), rt::k(K + 604).clone(), rt::k(K + 605).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 606 /* bluetooth-pair */).clone(), rt::k(K + 607).clone(), rt::k(K + 608).clone(), rt::k(K + 609).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 610 /* cast-to-tv */).clone(), rt::k(K + 611).clone(), rt::k(K + 612).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 613 /* group-chat-setup */).clone(), rt::k(K + 614).clone(), rt::k(K + 615).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 616 /* screen-eyes */).clone(), rt::k(K + 617).clone(), rt::k(K + 618).clone(), rt::k(K + 619).clone(), V::Int(0), rt::k(K + 620).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_not_a_sleepy_body), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 621 /* ram-needed */).clone(), rt::k(K + 622).clone(), rt::k(K + 623).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 624 /* screen-time-limits */).clone(), rt::k(K + 625).clone(), rt::k(K + 626).clone(), rt::k(K + 627).clone(), V::Int(0), rt::k(K + 628).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 629 /* laptop-plugged-in */).clone(), rt::k(K + 630).clone(), rt::k(K + 631).clone(), rt::k(K + 632).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 633 /* laptop-to-tv */).clone(), rt::k(K + 634).clone(), rt::g(n::G__to_the_tv), rt::k(K + 635).clone(), V::Int(1), rt::k(K + 636).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 637 /* tv-no-power */).clone(), rt::k(K + 638).clone(), rt::k(K + 639).clone(), rt::k(K + 640).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 641 /* tv-not-online */).clone(), rt::k(K + 642).clone(), rt::k(K + 643).clone(), rt::k(K + 644).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 645 /* tv-no-signal */).clone(), rt::k(K + 646).clone(), rt::k(K + 647).clone(), rt::k(K + 648).clone(), V::Int(1), rt::k(K + 649).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 650 /* link-safe */).clone(), rt::k(K + 651).clone(), rt::k(K + 652).clone(), rt::k(K + 653).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 654 /* order-not-arrived */).clone(), rt::k(K + 655).clone(), rt::k(K + 656).clone(), rt::k(K + 657).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 658 /* free-app-nothing-to-pay */).clone(), rt::k(K + 659).clone(), rt::g(n::G__free_app_reply), rt::k(K + 660).clone(), V::Int(3), rt::k(K + 661).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 662 /* cancel-subscription */).clone(), V::tuple(vec![rt::add(rt::k(K + 663), &rt::g_checked(n::G_PAID_SERVICES, "PAID_SERVICES")?)?, rt::k(K + 664).clone()]), rt::k(K + 665).clone(), rt::k(K + 666).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_renewal_that_takes_time), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 667 /* clear-cache */).clone(), rt::k(K + 668).clone(), rt::k(K + 669).clone(), rt::k(K + 670).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 671 /* internet-down */).clone(), rt::k(K + 672).clone(), rt::k(K + 673).clone(), rt::add(rt::k(K + 674), &rt::g_checked(n::G_ABROAD, "ABROAD")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 675 /* printer-ink */).clone(), rt::k(K + 676).clone(), rt::k(K + 677).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 678).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 679 /* kid-first-phone */).clone(), rt::k(K + 680).clone(), rt::g(n::G__first_phone), rt::k(K + 681).clone(), V::Int(1), rt::k(K + 682).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 683 /* save-as-pdf */).clone(), rt::k(K + 684).clone(), rt::k(K + 685).clone(), rt::k(K + 686).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 687 /* scan-document */).clone(), rt::k(K + 688).clone(), rt::k(K + 689).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 690 /* clean-screen */).clone(), rt::k(K + 691).clone(), rt::k(K + 692).clone(), rt::k(K + 693).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 694 /* cheap-phone-deal */).clone(), rt::k(K + 695).clone(), rt::k(K + 696).clone(), rt::k(K + 697).clone(), V::Int(2), rt::k(K + 698).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 699 /* which-console-for-a-child */).clone(), rt::k(K + 700).clone(), rt::k(K + 701).clone(), rt::k(K + 702).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 703 /* new-phone-worth-it */).clone(), rt::k(K + 704).clone(), rt::k(K + 705).clone(), rt::k(K + 706).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 707 /* phone-price */).clone(), rt::k(K + 708).clone(), rt::k(K + 709).clone(), rt::k(K + 710).clone(), V::Int(1), rt::k(K + 711).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 712 /* laptop-no-power */).clone(), rt::k(K + 713).clone(), rt::k(K + 714).clone(), rt::k(K + 715).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 716 /* laptop-wifi */).clone(), rt::k(K + 717).clone(), rt::k(K + 718).clone(), rt::k(K + 719).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 720 /* video-call-freezing */).clone(), rt::k(K + 721).clone(), rt::k(K + 722).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 723 /* phone-data-usage */).clone(), rt::k(K + 724).clone(), rt::k(K + 725).clone(), rt::k(K + 726).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 727 /* saved-passwords */).clone(), rt::k(K + 728).clone(), rt::k(K + 729).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 730 /* phone-no-service */).clone(), rt::k(K + 731).clone(), rt::k(K + 732).clone(), rt::k(K + 733).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 734 /* phone-screen-on-a-call */).clone(), rt::k(K + 735).clone(), rt::k(K + 736).clone(), rt::k(K + 737).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 738 /* phone-calls-cutting-out */).clone(), rt::k(K + 739).clone(), rt::k(K + 740).clone(), rt::k(K + 741).clone(), V::Int(1), rt::k(K + 742).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 743 /* phone-on-but-screen-black */).clone(), rt::k(K + 744).clone(), rt::k(K + 745).clone(), rt::k(K + 746).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 747 /* phone-black-now-and-then */).clone(), rt::k(K + 748).clone(), rt::k(K + 749).clone(), rt::k(K + 750).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 751 /* phone-black-in-a-call */).clone(), rt::k(K + 752).clone(), rt::k(K + 753).clone(), rt::k(K + 754).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 755 /* phone-wifi-drops */).clone(), rt::k(K + 756).clone(), rt::g(n::G__wifi_drops), rt::k(K + 757).clone(), V::Int(1), rt::k(K + 758).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 759 /* spam-texts */).clone(), rt::k(K + 760).clone(), rt::k(K + 761).clone(), rt::k(K + 762).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 763 /* laptop-keyboard-dead */).clone(), rt::k(K + 764).clone(), rt::k(K + 765).clone(), rt::k(K + 766).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 767 /* clean-keyboard */).clone(), rt::k(K + 768).clone(), rt::k(K + 769).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 770 /* transfer-photos */).clone(), rt::k(K + 771).clone(), rt::k(K + 772).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 773 /* popups-phone */).clone(), rt::k(K + 774).clone(), rt::k(K + 775).clone(), rt::k(K + 776).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 777 /* webcam-not-working */).clone(), rt::k(K + 778).clone(), rt::k(K + 779).clone(), rt::k(K + 780).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 781 /* uninstall-apps */).clone(), rt::k(K + 782).clone(), rt::g(n::G__uninstall_app), rt::k(K + 783).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 784 /* uninstall-programs */).clone(), rt::k(K + 785).clone(), rt::g(n::G__uninstall_program), rt::k(K + 786).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 787 /* screen-scratch */).clone(), rt::k(K + 788).clone(), rt::k(K + 789).clone(), rt::k(K + 790).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 791 /* screen-brightness */).clone(), rt::k(K + 792).clone(), rt::k(K + 793).clone(), rt::k(K + 794).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 795 /* mobile-signal-home */).clone(), rt::k(K + 796).clone(), rt::k(K + 797).clone(), rt::k(K + 798).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_signal_reading), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 799 /* free-up-cloud-storage */).clone(), rt::k(K + 800).clone(), rt::k(K + 801).clone(), rt::k(K + 802).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 803 /* backup-laptop */).clone(), rt::k(K + 804).clone(), rt::k(K + 805).clone(), rt::k(K + 806).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 807 /* factory-reset */).clone(), rt::k(K + 808).clone(), rt::k(K + 809).clone(), rt::k(K + 810).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 811 /* phone-storage-full */).clone(), rt::k(K + 812).clone(), rt::k(K + 813).clone(), rt::k(K + 814).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 815 /* bigger-text */).clone(), rt::k(K + 816).clone(), rt::k(K + 817).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 818 /* screen-recording */).clone(), rt::k(K + 819).clone(), rt::k(K + 820).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 821 /* phone-value */).clone(), rt::k(K + 822).clone(), rt::k(K + 823).clone(), rt::k(K + 824).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 825 /* extended-warranty */).clone(), rt::k(K + 826).clone(), rt::k(K + 827).clone(), rt::k(K + 828).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 829 /* video-call-setup */).clone(), rt::k(K + 830).clone(), rt::k(K + 831).clone(), rt::k(K + 832).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 833 /* share-photos */).clone(), rt::k(K + 834).clone(), rt::k(K + 835).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 836 /* phone-passcode */).clone(), rt::k(K + 837).clone(), rt::k(K + 838).clone(), rt::k(K + 839).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 840 /* phone-network-unlock */).clone(), rt::k(K + 841).clone(), rt::k(K + 842).clone(), rt::k(K + 843).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 844 /* ipad-passcode */).clone(), rt::k(K + 845).clone(), rt::k(K + 846).clone(), rt::k(K + 847).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 848 /* phone-listening */).clone(), rt::k(K + 849).clone(), rt::k(K + 850).clone(), rt::k(K + 851).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 852 /* phone-tracking */).clone(), rt::k(K + 853).clone(), rt::k(K + 854).clone(), rt::k(K + 855).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 856 /* phone-camera-hacked */).clone(), rt::k(K + 857).clone(), rt::k(K + 858).clone(), rt::k(K + 859).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 860 /* clean-charging-port */).clone(), rt::k(K + 861).clone(), rt::k(K + 862).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 863 /* charge-limit-80 */).clone(), rt::k(K + 864).clone(), rt::k(K + 865).clone(), rt::k(K + 866).clone(), V::Int(0), rt::k(K + 867).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 868 /* airplane-mode */).clone(), rt::k(K + 869).clone(), rt::k(K + 870).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 871 /* laptop-stuck-on-logo */).clone(), rt::k(K + 872).clone(), rt::k(K + 873).clone(), rt::k(K + 874).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 875 /* recover-deleted-photos */).clone(), rt::k(K + 876).clone(), rt::k(K + 877).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 878 /* smart-plug */).clone(), rt::k(K + 879).clone(), rt::k(K + 880).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 881 /* phone-timer */).clone(), rt::k(K + 882).clone(), rt::k(K + 883).clone(), rt::k(K + 884).clone(), V::Int(0), rt::k(K + 885).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 886 /* app-refund */).clone(), rt::k(K + 887).clone(), rt::k(K + 888).clone(), rt::k(K + 889).clone(), V::Int(5), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 890 /* sleep-or-shutdown */).clone(), rt::k(K + 891).clone(), rt::k(K + 892).clone(), rt::k(K + 893).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_charging_ask), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 894 /* touchpad-dead */).clone(), rt::k(K + 895).clone(), rt::k(K + 896).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 897 /* mouse-not-working */).clone(), rt::k(K + 898).clone(), rt::k(K + 899).clone(), rt::k(K + 900).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 901 /* laptop-sleep-timer */).clone(), rt::k(K + 902).clone(), rt::k(K + 903).clone(), rt::k(K + 904).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_not_a_sleepy_body), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 905 /* laptop-waking-up */).clone(), rt::k(K + 906).clone(), rt::k(K + 907).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::k(K + 908).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 909 /* phone-wifi-wont-connect */).clone(), rt::k(K + 910).clone(), rt::k(K + 911).clone(), rt::k(K + 912).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 913 /* read-receipts */).clone(), rt::k(K + 914).clone(), rt::k(K + 915).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 916 /* email-to-spam */).clone(), rt::k(K + 917).clone(), rt::k(K + 918).clone(), rt::k(K + 919).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 920 /* storage-space-check */).clone(), rt::k(K + 921).clone(), rt::k(K + 922).clone(), rt::k(K + 923).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 924 /* volume-button-stuck */).clone(), rt::k(K + 925).clone(), rt::k(K + 926).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 927 /* screen-timeout */).clone(), rt::k(K + 928).clone(), rt::k(K + 929).clone(), rt::k(K + 930).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 931 /* mobile-data-off */).clone(), rt::k(K + 932).clone(), rt::k(K + 933).clone(), rt::k(K + 934).clone(), V::Int(0), rt::k(K + 935).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 936 /* phone-switching-off */).clone(), V::tuple(vec![rt::k(K + 937).clone(), rt::add(&rt::add(rt::k(K + 938), &rt::g_checked(n::G_PHONE_KINDS, "PHONE_KINDS")?)?, rt::k(K + 939))?]), rt::k(K + 940).clone(), rt::k(K + 941).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 942 /* texts-not-sending */).clone(), rt::k(K + 943).clone(), rt::k(K + 944).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 945 /* find-lost-file */).clone(), rt::k(K + 946).clone(), rt::k(K + 947).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 948 /* leave-group-chat */).clone(), rt::k(K + 949).clone(), rt::k(K + 950).clone(), rt::k(K + 951).clone(), V::Int(1), rt::k(K + 952).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 953 /* unsend-email */).clone(), rt::k(K + 954).clone(), rt::k(K + 955).clone(), rt::k(K + 956).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 957 /* autoplay-off */).clone(), rt::k(K + 958).clone(), rt::k(K + 959).clone(), rt::k(K + 960).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 961 /* streaming-buffering */).clone(), rt::k(K + 962).clone(), rt::k(K + 963).clone(), rt::k(K + 964).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 965 /* pair-tv-remote */).clone(), rt::k(K + 966).clone(), rt::k(K + 967).clone(), rt::k(K + 968).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 969 /* change-streaming-password */).clone(), rt::k(K + 970).clone(), rt::k(K + 971).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 972 /* password-compromised */).clone(), rt::k(K + 973).clone(), rt::k(K + 974).clone(), rt::k(K + 975).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 976 /* tv-turning-off */).clone(), rt::k(K + 977).clone(), rt::k(K + 978).clone(), rt::k(K + 979).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 980 /* webcam-blurry */).clone(), rt::k(K + 981).clone(), rt::k(K + 982).clone(), rt::k(K + 983).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 984 /* phone-update */).clone(), rt::k(K + 985).clone(), rt::k(K + 986).clone(), rt::k(K + 987).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 988 /* laptop-cost */).clone(), rt::k(K + 989).clone(), rt::k(K + 990).clone(), rt::k(K + 991).clone(), V::Int(1), rt::k(K + 992).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 993 /* keyboard-wrong-letters */).clone(), rt::k(K + 994).clone(), rt::k(K + 995).clone(), rt::k(K + 996).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 997 /* turn-off-location */).clone(), rt::k(K + 998).clone(), rt::k(K + 999).clone(), rt::k(K + 1000).clone(), V::Int(0), rt::k(K + 1001).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1002 /* monitor-turning-off */).clone(), rt::k(K + 1003).clone(), rt::k(K + 1004).clone(), rt::k(K + 1005).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1006 /* hide-number */).clone(), rt::k(K + 1007).clone(), rt::k(K + 1008).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1009).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1010 /* keyboard-sounds-off */).clone(), rt::k(K + 1011).clone(), rt::k(K + 1012).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1013).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1014 /* hotspot */).clone(), rt::k(K + 1015).clone(), rt::k(K + 1016).clone(), rt::k(K + 1017).clone(), V::Int(0), rt::k(K + 1018).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1019 /* parental-controls */).clone(), rt::k(K + 1020).clone(), rt::k(K + 1021).clone(), rt::k(K + 1022).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1023 /* too-many-emails */).clone(), rt::k(K + 1024).clone(), rt::k(K + 1025).clone(), rt::k(K + 1026).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1027 /* phone-bill-too-high */).clone(), rt::k(K + 1028).clone(), rt::k(K + 1029).clone(), rt::k(K + 1030).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1031 /* swollen-battery */).clone(), rt::k(K + 1032).clone(), rt::k(K + 1033).clone(), rt::k(K + 1034).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1035 /* mac-antivirus */).clone(), rt::k(K + 1036).clone(), rt::k(K + 1037).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1038 /* free-antivirus */).clone(), rt::k(K + 1039).clone(), rt::k(K + 1040).clone(), rt::k(K + 1041).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1042 /* clear-browser-history */).clone(), rt::k(K + 1043).clone(), rt::k(K + 1044).clone(), rt::k(K + 1045).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1046 /* autocorrect-off */).clone(), rt::k(K + 1047).clone(), rt::k(K + 1048).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1049 /* email-new-phone */).clone(), rt::k(K + 1050).clone(), rt::k(K + 1051).clone(), rt::k(K + 1052).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1053 /* screen-protector */).clone(), rt::k(K + 1054).clone(), rt::k(K + 1055).clone(), rt::k(K + 1056).clone(), V::Int(0), rt::k(K + 1057).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1058 /* laptop-grinding */).clone(), rt::k(K + 1059).clone(), rt::k(K + 1060).clone(), rt::k(K + 1061).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_fan_is_the_computers), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1062 /* phone-night-photos */).clone(), rt::k(K + 1063).clone(), rt::k(K + 1064).clone(), rt::k(K + 1065).clone(), V::Int(0), rt::k(K + 1066).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1067 /* smart-watch */).clone(), rt::k(K + 1068).clone(), rt::k(K + 1069).clone(), rt::k(K + 1070).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1071 /* in-app-purchases */).clone(), rt::k(K + 1072).clone(), rt::k(K + 1073).clone(), rt::k(K + 1074).clone(), V::Int(1), rt::k(K + 1075).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1076 /* iphone-or-android */).clone(), rt::k(K + 1077).clone(), rt::k(K + 1078).clone(), rt::k(K + 1079).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1080 /* laptop-or-tablet */).clone(), rt::k(K + 1081).clone(), rt::k(K + 1082).clone(), rt::k(K + 1083).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1084 /* headphone-volume */).clone(), rt::k(K + 1085).clone(), rt::k(K + 1086).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1087).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1088 /* restart-computer */).clone(), rt::k(K + 1089).clone(), rt::k(K + 1090).clone(), rt::k(K + 1091).clone(), V::Int(0), rt::k(K + 1092).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1093 /* delete-text-message */).clone(), rt::k(K + 1094).clone(), rt::k(K + 1095).clone(), rt::k(K + 1096).clone(), V::Int(0), rt::k(K + 1097).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1098 /* stop-app-updates */).clone(), rt::k(K + 1099).clone(), rt::k(K + 1100).clone(), rt::k(K + 1101).clone(), V::Int(0), rt::k(K + 1102).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1103 /* delete-email */).clone(), rt::k(K + 1104).clone(), rt::k(K + 1105).clone(), rt::k(K + 1106).clone(), V::Int(0), rt::k(K + 1107).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1108 /* send-big-file */).clone(), rt::k(K + 1109).clone(), rt::k(K + 1110).clone(), rt::k(K + 1111).clone(), V::Int(0), rt::k(K + 1112).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1113 /* laptop-black-screen */).clone(), rt::k(K + 1114).clone(), rt::k(K + 1115).clone(), rt::k(K + 1116).clone(), V::Int(0), rt::k(K + 1117).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1118 /* screen-flickering */).clone(), rt::k(K + 1119).clone(), rt::k(K + 1120).clone(), rt::k(K + 1121).clone(), V::Int(2), rt::k(K + 1122).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1123 /* earbuds-disconnecting */).clone(), rt::k(K + 1124).clone(), rt::k(K + 1125).clone(), rt::k(K + 1126).clone(), V::Int(0), rt::k(K + 1127).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1128 /* laptop-updates */).clone(), rt::k(K + 1129).clone(), rt::k(K + 1130).clone(), rt::k(K + 1131).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1132 /* background-apps */).clone(), rt::k(K + 1133).clone(), rt::k(K + 1134).clone(), rt::k(K + 1135).clone(), V::Int(1), rt::k(K + 1136).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1137 /* phone-louder */).clone(), rt::k(K + 1138).clone(), rt::k(K + 1139).clone(), rt::k(K + 1140).clone(), V::Int(0), rt::k(K + 1141).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1142 /* phone-charging-habit */).clone(), rt::k(K + 1143).clone(), rt::k(K + 1144).clone(), rt::k(K + 1145).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1146 /* ipad-not-charging */).clone(), rt::k(K + 1147).clone(), rt::k(K + 1148).clone(), rt::k(K + 1149).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1150 /* photos-off-icloud */).clone(), rt::k(K + 1151).clone(), rt::k(K + 1152).clone(), rt::k(K + 1153).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1154 /* typing-a-symbol */).clone(), rt::k(K + 1155).clone(), rt::g(n::G__symbol_on_the_keyboard), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1156 /* mouse-jumping */).clone(), rt::k(K + 1157).clone(), rt::k(K + 1158).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1159 /* choosing-printer */).clone(), rt::k(K + 1160).clone(), rt::k(K + 1161).clone(), rt::k(K + 1162).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1163 /* pdf-to-word */).clone(), rt::k(K + 1164).clone(), rt::k(K + 1165).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1166 /* laptop-asks-password */).clone(), rt::k(K + 1167).clone(), rt::k(K + 1168).clone(), rt::k(K + 1169).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1170 /* laptop-camera-off */).clone(), rt::k(K + 1171).clone(), rt::k(K + 1172).clone(), rt::k(K + 1173).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1174 /* wifi-name */).clone(), rt::k(K + 1175).clone(), rt::k(K + 1176).clone(), rt::k(K + 1177).clone(), V::Int(1), rt::k(K + 1178).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1179 /* print-a-pdf */).clone(), rt::k(K + 1180).clone(), rt::k(K + 1181).clone(), rt::k(K + 1182).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1183 /* phone-backup */).clone(), rt::k(K + 1184).clone(), rt::k(K + 1185).clone(), rt::k(K + 1186).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1187 /* share-phone-screen */).clone(), rt::k(K + 1188).clone(), rt::k(K + 1189).clone(), rt::k(K + 1190).clone(), V::Int(1), rt::k(K + 1191).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1192 /* make-things-bigger */).clone(), rt::k(K + 1193).clone(), rt::k(K + 1194).clone(), rt::k(K + 1195).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_screen_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1196 /* tv-sound-out-of-sync */).clone(), rt::k(K + 1197).clone(), rt::k(K + 1198).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1199 /* smoke-alarm-battery */).clone(), rt::k(K + 1200).clone(), rt::k(K + 1201).clone(), rt::k(K + 1202).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1203 /* tv-slow-to-change */).clone(), rt::k(K + 1204).clone(), rt::k(K + 1205).clone(), rt::k(K + 1206).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1207 /* tv-picture */).clone(), rt::k(K + 1208).clone(), rt::k(K + 1209).clone(), rt::k(K + 1210).clone(), V::Int(1), rt::k(K + 1211).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1212 /* tv-retune */).clone(), rt::k(K + 1213).clone(), rt::k(K + 1214).clone(), rt::k(K + 1215).clone(), V::Int(2), rt::k(K + 1216).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1217 /* ipad-slow */).clone(), rt::k(K + 1218).clone(), rt::k(K + 1219).clone(), rt::k(K + 1220).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1221 /* thermostat-schedule */).clone(), rt::k(K + 1222).clone(), rt::k(K + 1223).clone(), rt::k(K + 1224).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1225 /* vacuum-filter */).clone(), rt::k(K + 1226).clone(), rt::g(n::G__vacuum_filter_reply), rt::k(K + 1227).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1228 /* recover-photos */).clone(), rt::k(K + 1229).clone(), rt::k(K + 1230).clone(), rt::k(K + 1231).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1232 /* forgot-device-passcode */).clone(), rt::k(K + 1233).clone(), rt::k(K + 1234).clone(), rt::k(K + 1235).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1236 /* watch-battery */).clone(), rt::k(K + 1237).clone(), rt::k(K + 1238).clone(), rt::k(K + 1239).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1240 /* card-on-a-phone */).clone(), rt::k(K + 1241).clone(), rt::g(n::G__card_on_a_phone), rt::k(K + 1242).clone(), V::Int(1), rt::k(K + 1243).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_wallet_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1244 /* boarding-pass */).clone(), rt::k(K + 1245).clone(), rt::k(K + 1246).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1247 /* ev-charging-home */).clone(), rt::k(K + 1248).clone(), rt::k(K + 1249).clone(), rt::k(K + 1250).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1251 /* doorbell-camera-dead */).clone(), rt::k(K + 1252).clone(), rt::k(K + 1253).clone(), rt::k(K + 1254).clone(), V::Int(1), rt::k(K + 1255).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1256 /* phone-ringtone */).clone(), rt::k(K + 1257).clone(), rt::k(K + 1258).clone(), rt::k(K + 1259).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1260 /* alarm-sound */).clone(), rt::k(K + 1261).clone(), rt::k(K + 1262).clone(), rt::k(K + 1263).clone(), V::Int(1), rt::k(K + 1264).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1265 /* set-alarm */).clone(), rt::k(K + 1266).clone(), rt::k(K + 1267).clone(), rt::k(K + 1268).clone(), V::Int(1), rt::k(K + 1269).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_request_to_be_woken), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1270 /* alarm-on-silent */).clone(), rt::k(K + 1271).clone(), rt::k(K + 1272).clone(), rt::k(K + 1273).clone(), V::Int(0), rt::k(K + 1274).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1275 /* zip-file */).clone(), rt::k(K + 1276).clone(), rt::k(K + 1277).clone(), rt::k(K + 1278).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1279 /* zip-a-folder */).clone(), rt::k(K + 1280).clone(), rt::k(K + 1281).clone(), rt::k(K + 1282).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1283 /* qr-code */).clone(), rt::k(K + 1284).clone(), rt::k(K + 1285).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1286 /* second-monitor */).clone(), rt::k(K + 1287).clone(), rt::k(K + 1288).clone(), rt::k(K + 1289).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1290 /* mac-right-click */).clone(), rt::k(K + 1291).clone(), rt::k(K + 1292).clone(), rt::k(K + 1293).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1294 /* mac-copy-paste */).clone(), rt::k(K + 1295).clone(), rt::k(K + 1296).clone(), rt::k(K + 1297).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1298 /* block-website */).clone(), rt::k(K + 1299).clone(), rt::k(K + 1300).clone(), rt::k(K + 1301).clone(), V::Int(1), rt::k(K + 1302).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1303 /* screenshot-any */).clone(), rt::k(K + 1304).clone(), rt::k(K + 1305).clone(), rt::k(K + 1306).clone(), V::Int(0), rt::k(K + 1307).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1308 /* copy-paste-windows */).clone(), rt::k(K + 1309).clone(), rt::k(K + 1310).clone(), rt::k(K + 1311).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1312 /* usb-c-port */).clone(), rt::k(K + 1313).clone(), rt::k(K + 1314).clone(), rt::k(K + 1315).clone(), V::Int(0), rt::k(K + 1316).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1317 /* microwave-clock */).clone(), rt::k(K + 1318).clone(), rt::k(K + 1319).clone(), rt::k(K + 1320).clone(), V::Int(0), rt::k(K + 1321).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1322 /* oven-clock */).clone(), rt::k(K + 1323).clone(), rt::k(K + 1324).clone(), rt::k(K + 1325).clone(), V::Int(0), rt::k(K + 1321).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1326 /* descale-coffee-machine */).clone(), rt::k(K + 1327).clone(), rt::k(K + 1328).clone(), rt::k(K + 1329).clone(), V::Int(0), rt::k(K + 1330).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1331 /* private-account */).clone(), rt::k(K + 1332).clone(), rt::k(K + 1333).clone(), rt::k(K + 1334).clone(), V::Int(0), rt::k(K + 1335).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1336 /* tv-volume */).clone(), rt::k(K + 1337).clone(), rt::k(K + 1338).clone(), rt::k(K + 1339).clone(), V::Int(0), rt::k(K + 1340).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1341 /* monitor-wakes */).clone(), rt::k(K + 1342).clone(), rt::k(K + 1343).clone(), rt::k(K + 1344).clone(), V::Int(0), rt::k(K + 1345).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1346 /* keep-number */).clone(), rt::k(K + 1347).clone(), rt::k(K + 1348).clone(), rt::k(K + 1349).clone(), V::Int(0), rt::k(K + 1350).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1351 /* leave-phone-contract */).clone(), rt::k(K + 1352).clone(), rt::k(K + 1353).clone(), rt::k(K + 1354).clone(), V::Int(0), rt::k(K + 1355).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1356 /* use-alexa */).clone(), rt::k(K + 1357).clone(), rt::k(K + 1358).clone(), rt::k(K + 1359).clone(), V::Int(0), rt::k(K + 1360).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1361 /* console-parental-controls */).clone(), rt::k(K + 1362).clone(), rt::k(K + 1363).clone(), rt::k(K + 1364).clone(), V::Int(2), rt::k(K + 1365).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1366 /* move-files-old-laptop */).clone(), rt::k(K + 1367).clone(), rt::k(K + 1368).clone(), rt::k(K + 1369).clone(), V::Int(0), rt::k(K + 1370).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1371 /* email-signature */).clone(), rt::k(K + 1372).clone(), rt::k(K + 1373).clone(), rt::k(K + 1374).clone(), V::Int(2), rt::k(K + 1375).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1376 /* smart-meter */).clone(), rt::k(K + 1377).clone(), rt::g(n::G__meter_reply), rt::k(K + 1378).clone(), V::Int(0), rt::k(K + 1379).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1380 /* recover-deleted-file */).clone(), rt::k(K + 1381).clone(), rt::g(n::G__recover_deleted), rt::k(K + 1382).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1383 /* spreadsheet-first */).clone(), rt::k(K + 1384).clone(), rt::k(K + 1385).clone(), rt::k(K + 1386).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1387 /* vlookup-how */).clone(), rt::k(K + 1388).clone(), rt::k(K + 1389).clone(), rt::k(K + 1390).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1391 /* spreadsheet-sum */).clone(), rt::k(K + 1392).clone(), rt::k(K + 1393).clone(), rt::k(K + 1394).clone(), V::Int(0), rt::k(K + 1395).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1396 /* make-a-chart */).clone(), rt::k(K + 1397).clone(), rt::k(K + 1398).clone(), rt::k(K + 1399).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1400 /* sign-a-pdf */).clone(), rt::k(K + 1401).clone(), rt::k(K + 1402).clone(), rt::k(K + 1403).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1404 /* merge-pdfs */).clone(), rt::k(K + 1405).clone(), rt::k(K + 1406).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1407 /* tv-subtitles */).clone(), rt::k(K + 1408).clone(), rt::k(K + 1409).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1410 /* tv-slow-and-clunky */).clone(), rt::k(K + 1411).clone(), rt::k(K + 1412).clone(), rt::k(K + 1413).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1414 /* who-is-on-my-wifi */).clone(), rt::k(K + 1415).clone(), rt::k(K + 1416).clone(), rt::k(K + 1417).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1418 /* office-phone */).clone(), rt::k(K + 1419).clone(), rt::k(K + 1420).clone(), rt::k(K + 1421).clone(), V::Int(1), rt::k(K + 1422).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1423 /* nuisance-calls */).clone(), rt::k(K + 1424).clone(), rt::g(n::G__cold_calls), rt::k(K + 1425).clone(), V::Int(0), rt::k(K + 1426).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1427 /* remind-me */).clone(), rt::k(K + 1428).clone(), rt::k(K + 1429).clone(), rt::k(K + 1430).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1431 /* forward-text */).clone(), rt::k(K + 1432).clone(), rt::k(K + 1433).clone(), rt::k(K + 1434).clone(), V::Int(0), rt::k(K + 1435).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1436 /* tv-turns-on */).clone(), rt::k(K + 1437).clone(), rt::k(K + 1438).clone(), rt::k(K + 1439).clone(), V::Int(0), rt::k(K + 1440).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1441 /* tv-wont-turn-on */).clone(), rt::k(K + 1442).clone(), rt::k(K + 1443).clone(), rt::k(K + 1444).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1445 /* tv-lifespan */).clone(), rt::k(K + 1446).clone(), rt::k(K + 1447).clone(), rt::k(K + 1448).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1449 /* dishwasher-cycle-time */).clone(), rt::k(K + 1450).clone(), rt::k(K + 1451).clone(), rt::k(K + 1452).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1453 /* washing-machine-cycle-time */).clone(), rt::k(K + 1454).clone(), rt::k(K + 1455).clone(), rt::k(K + 1456).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1457 /* phone-not-ringing */).clone(), rt::k(K + 1458).clone(), rt::k(K + 1459).clone(), rt::k(K + 1460).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1461 /* type-emoji */).clone(), rt::k(K + 1462).clone(), rt::k(K + 1463).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1464).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1465 /* self-checkout */).clone(), rt::k(K + 1466).clone(), rt::k(K + 1467).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1468).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1469 /* mute-smart-speaker */).clone(), rt::k(K + 1470).clone(), rt::k(K + 1471).clone(), rt::k(K + 1472).clone(), V::Int(0), rt::k(K + 1473).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1474 /* change-email-address */).clone(), rt::k(K + 1475).clone(), rt::k(K + 1476).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1477).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1478 /* headphones-to-tv */).clone(), rt::k(K + 1479).clone(), rt::k(K + 1480).clone(), rt::k(K + 1481).clone(), V::Int(0), rt::k(K + 1482).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1483 /* photo-black-and-white */).clone(), rt::k(K + 1484).clone(), rt::k(K + 1485).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1486).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1487 /* return-label */).clone(), rt::k(K + 1488).clone(), rt::k(K + 1489).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 1490).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1491 /* turn-off-phone */).clone(), rt::k(K + 1492).clone(), rt::k(K + 1493).clone(), rt::k(K + 1494).clone(), V::Int(2), rt::k(K + 1495).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1496 /* format-a-drive */).clone(), V::tuple(vec![rt::k(K + 1497).clone(), rt::g_checked(n::G__FORMAT_ASKS, "_FORMAT_ASKS")?]), rt::g(n::G__format_a_drive), rt::k(K + 1498).clone(), V::Int(2), rt::g_checked(n::G__FORMAT_ASKS, "_FORMAT_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1499 /* usb-stick */).clone(), rt::k(K + 1500).clone(), rt::k(K + 1501).clone(), rt::k(K + 1502).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1503 /* a-drive-still-works */).clone(), rt::k(K + 1504).clone(), rt::k(K + 1505).clone(), rt::k(K + 1506).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1507 /* email-a-photo */).clone(), rt::k(K + 1508).clone(), rt::k(K + 1509).clone(), rt::k(K + 1510).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1511 /* keyboard-language */).clone(), rt::k(K + 1512).clone(), rt::k(K + 1513).clone(), rt::k(K + 1514).clone(), V::Int(1), rt::k(K + 1515).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1516 /* maps-offline */).clone(), rt::k(K + 1517).clone(), rt::k(K + 1518).clone(), rt::k(K + 1519).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1520 /* new-folder */).clone(), rt::k(K + 1521).clone(), rt::k(K + 1522).clone(), rt::k(K + 1523).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1524 /* remove-virus */).clone(), rt::k(K + 1525).clone(), rt::k(K + 1526).clone(), rt::k(K + 1527).clone(), V::Int(1), rt::k(K + 1528).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1529 /* dark-mode */).clone(), rt::k(K + 1530).clone(), rt::g(n::G__dark_mode_reply), rt::k(K + 1531).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1532 /* read-pdf-phone */).clone(), rt::k(K + 1533).clone(), rt::k(K + 1534).clone(), rt::k(K + 1535).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1536 /* learn-to-code */).clone(), rt::k(K + 1537).clone(), rt::k(K + 1538).clone(), rt::k(K + 1539).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1540 /* laptop-water */).clone(), rt::k(K + 1541).clone(), rt::g(n::G__laptop_water), rt::k(K + 1542).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::k(K + 1543).clone()])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1544 /* laptop-slow-start */).clone(), rt::k(K + 1545).clone(), rt::k(K + 1546).clone(), rt::k(K + 1547).clone(), V::Int(0), rt::k(K + 1548).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1549 /* headphones-no-sound */).clone(), rt::k(K + 1550).clone(), rt::k(K + 1551).clone(), rt::k(K + 1552).clone(), V::Int(0), rt::k(K + 1553).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1554 /* laptop-no-sound */).clone(), rt::k(K + 1555).clone(), rt::k(K + 1556).clone(), rt::k(K + 1557).clone(), V::Int(0), rt::k(K + 1558).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1559 /* subscription-on-a-bill */).clone(), rt::k(K + 1560).clone(), rt::k(K + 1561).clone(), rt::k(K + 1562).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i216.push(crate::knowledge::lookup::entry(&[rt::k(K + 1563 /* smart-speaker-setup */).clone(), rt::k(K + 1564).clone(), rt::k(K + 1565).clone(), rt::k(K + 1566).clone(), V::Int(0), rt::k(K + 1567).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i216 }));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G__DEFINE, rt::k(K + 1568).clone());
    rt::gset(n::G__TECH_WORDS, rt::k(K + 1569).clone());
    rt::gset(n::G_TECH_DEFINITION_ASKS, rt::g_checked(n::G__DEFINE, "_DEFINE")?);
    rt::gset(n::G__tech_word, rt::def(&SIG__tech_word, vec![], self::_tech_word));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1570 /* tech-word */).clone(), V::tuple(vec![V::tuple({ let mut l217: Vec<V> = Vec::new();
    for x218 in rt::iter(&rt::g_checked(n::G__TECH_WORDS, "_TECH_WORDS")?)? {
    let u219 = rt::unpack(&x218, 3)?;
    let v_keys = u219[0].clone();
    let v__ = u219[1].clone();
    let v__ = u219[2].clone();
    for x220 in rt::iter(&v_keys)? {
    let v_key = x220;
    l217.push(v_key.clone());
    }
    }
l217 }), rt::g_checked(n::G_TECH_DEFINITION_ASKS, "TECH_DEFINITION_ASKS")?]), rt::g(n::G__tech_word), rt::k(K + 1571).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_TOO_MANY_TABS, rt::k(K + 1572).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1573 /* too-many-tabs */).clone(), rt::k(K + 1574).clone(), rt::g_checked(n::G_TOO_MANY_TABS, "TOO_MANY_TABS")?, rt::k(K + 1575).clone(), V::Int(2), rt::k(K + 1576).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1577 /* usb-stick-full */).clone(), rt::k(K + 1578).clone(), rt::k(K + 1579).clone(), rt::k(K + 1580).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__the_watch_is_marked, rt::def(&SIG__the_watch_is_marked, vec![], self::_the_watch_is_marked));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1581 /* watch-glass-scratch */).clone(), rt::k(K + 1582).clone(), rt::k(K + 1583).clone(), rt::k(K + 1584).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_watch_is_marked), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1585 /* buying-a-screen */).clone(), rt::k(K + 1586).clone(), rt::k(K + 1587).clone(), rt::k(K + 1588).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1589 /* phone-as-tv-remote */).clone(), rt::k(K + 1590).clone(), rt::k(K + 1591).clone(), rt::k(K + 1592).clone(), V::Int(0), rt::k(K + 1593).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1594 /* keyboard-not-typing */).clone(), rt::k(K + 1595).clone(), rt::k(K + 1596).clone(), rt::k(K + 1597).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1598 /* laptop-keeps-sleeping */).clone(), rt::k(K + 1599).clone(), rt::k(K + 1600).clone(), rt::k(K + 1601).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_not_a_sleepy_body), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1602 /* wifi-signal-weak */).clone(), rt::k(K + 1603).clone(), rt::k(K + 1604).clone(), rt::k(K + 1605).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1606 /* projector-connect */).clone(), rt::k(K + 1607).clone(), rt::k(K + 1608).clone(), rt::k(K + 1609).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1610 /* earbuds-not-showing */).clone(), rt::k(K + 1611).clone(), rt::k(K + 1612).clone(), rt::k(K + 1613).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1614 /* smart-bulb-wont-connect */).clone(), rt::k(K + 1615).clone(), rt::k(K + 1616).clone(), rt::k(K + 1617).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1618 /* console-noisy */).clone(), rt::k(K + 1619).clone(), rt::k(K + 1620).clone(), rt::k(K + 1621).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    Ok(())
}
