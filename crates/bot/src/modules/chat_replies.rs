//! Generated from `bot/modules/chat_replies.py` by tools/py2rs.py.
//!
//! The chat module's reply pools, in their own file.
//!
//! `bot/modules/chat.py` was 19 KB from the upload budget alarm (`tests/test_the_upload_budget.py`
//! fires one percent early, at 1,038,091 of 1,048,576 bytes) and `REPLIES` is its largest flat table
//! at 61 KB, three times the room the file needs back. This is the move that took `safety.py`,
//! `cooking.py` and `family.py` under the wall: the table stays plain data, `chat.py` imports it, and
//! no reply changes by a character.
//!
//! The import binds the same dict object, so `chat.py` still adds to it at import time (it does, for
//! "ill_lasting") and every reader sees one dict - there is no copy to drift.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 439;
const K: u32 = 69038;

/// Where this module keeps its names.
pub mod n {
    pub const G_fallback: u32 = 34926;
    pub const G_REPLIES: u32 = 34927;
}


fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_REPLIES, { let mut d1 = rt::Dict::default();
rt::dict_put(&mut d1, rt::k(K + 0 /* greeting */).clone(), rt::k(K + 1).clone())?;
rt::dict_put(&mut d1, rt::k(K + 2 /* check_in */).clone(), rt::k(K + 3).clone())?;
rt::dict_put(&mut d1, rt::k(K + 4 /* check_in_name */).clone(), rt::k(K + 5).clone())?;
rt::dict_put(&mut d1, rt::k(K + 6 /* howareyou_loss */).clone(), rt::k(K + 7).clone())?;
rt::dict_put(&mut d1, rt::k(K + 8 /* howareyou_mid */).clone(), rt::k(K + 9).clone())?;
rt::dict_put(&mut d1, rt::k(K + 10 /* greeting_morning */).clone(), rt::k(K + 11).clone())?;
rt::dict_put(&mut d1, rt::k(K + 12 /* greeting_afternoon */).clone(), rt::k(K + 13).clone())?;
rt::dict_put(&mut d1, rt::k(K + 14 /* greeting_evening */).clone(), rt::k(K + 15).clone())?;
rt::dict_put(&mut d1, rt::k(K + 16 /* greeting_name */).clone(), rt::k(K + 17).clone())?;
rt::dict_put(&mut d1, rt::k(K + 18 /* meet */).clone(), rt::k(K + 19).clone())?;
rt::dict_put(&mut d1, rt::k(K + 20 /* howareyou */).clone(), rt::k(K + 21).clone())?;
rt::dict_put(&mut d1, rt::k(K + 22 /* back */).clone(), rt::k(K + 23).clone())?;
rt::dict_put(&mut d1, rt::k(K + 24 /* back_low */).clone(), rt::k(K + 25).clone())?;
rt::dict_put(&mut d1, rt::k(K + 26 /* notmuch */).clone(), rt::k(K + 27).clone())?;
rt::dict_put(&mut d1, rt::k(K + 28 /* positive */).clone(), rt::k(K + 29).clone())?;
rt::dict_put(&mut d1, rt::k(K + 30 /* thanks */).clone(), rt::k(K + 31).clone())?;
rt::dict_put(&mut d1, rt::k(K + 32 /* bye */).clone(), rt::k(K + 33).clone())?;
rt::dict_put(&mut d1, rt::k(K + 34 /* bye_night */).clone(), rt::k(K + 35).clone())?;
rt::dict_put(&mut d1, rt::k(K + 36 /* next_up */).clone(), rt::k(K + 37).clone())?;
rt::dict_put(&mut d1, rt::k(K + 38 /* next_rest */).clone(), rt::k(K + 39).clone())?;
rt::dict_put(&mut d1, rt::k(K + 40 /* next_act */).clone(), rt::k(K + 41).clone())?;
rt::dict_put(&mut d1, rt::k(K + 42 /* intent */).clone(), rt::k(K + 43).clone())?;
rt::dict_put(&mut d1, rt::k(K + 44 /* event */).clone(), rt::k(K + 45).clone())?;
rt::dict_put(&mut d1, rt::k(K + 46 /* overloaded */).clone(), rt::k(K + 47).clone())?;
rt::dict_put(&mut d1, rt::k(K + 48 /* busy */).clone(), rt::k(K + 49).clone())?;
rt::dict_put(&mut d1, rt::k(K + 50 /* plan */).clone(), rt::k(K + 51).clone())?;
rt::dict_put(&mut d1, rt::k(K + 52 /* plan_medicine */).clone(), rt::g_checked(crate::compose::fallback::n::G_PLAN_MEDICINE_REPLY, "PLAN_MEDICINE_REPLY")?)?;
rt::dict_put(&mut d1, rt::k(K + 53 /* plan_medicine_slow */).clone(), rt::g_checked(crate::compose::fallback::n::G_PLAN_MEDICINE_SLOW_REPLY, "PLAN_MEDICINE_SLOW_REPLY")?)?;
rt::dict_put(&mut d1, rt::k(K + 54 /* say_something */).clone(), rt::k(K + 55).clone())?;
rt::dict_put(&mut d1, rt::k(K + 56 /* sorry_talk */).clone(), rt::k(K + 57).clone())?;
rt::dict_put(&mut d1, rt::k(K + 58 /* vague */).clone(), rt::k(K + 59).clone())?;
rt::dict_put(&mut d1, rt::k(K + 60 /* ack */).clone(), rt::k(K + 61).clone())?;
rt::dict_put(&mut d1, rt::k(K + 62 /* help_ask */).clone(), rt::k(K + 63).clone())?;
rt::dict_put(&mut d1, rt::k(K + 64 /* nod_after_news */).clone(), rt::k(K + 65).clone())?;
rt::dict_put(&mut d1, rt::k(K + 66 /* again */).clone(), rt::k(K + 67).clone())?;
rt::dict_put(&mut d1, rt::k(K + 68 /* again_what */).clone(), rt::k(K + 69).clone())?;
rt::dict_put(&mut d1, rt::k(K + 70 /* keen */).clone(), rt::k(K + 71).clone())?;
rt::dict_put(&mut d1, rt::k(K + 72 /* not_enough */).clone(), rt::k(K + 73).clone())?;
rt::dict_put(&mut d1, rt::k(K + 74 /* own_harsh */).clone(), rt::k(K + 75).clone())?;
rt::dict_put(&mut d1, rt::k(K + 76 /* own_described */).clone(), rt::k(K + 77).clone())?;
rt::dict_put(&mut d1, rt::k(K + 78 /* not_fair */).clone(), rt::k(K + 79).clone())?;
rt::dict_put(&mut d1, rt::k(K + 80 /* own_fault */).clone(), rt::k(K + 81).clone())?;
rt::dict_put(&mut d1, rt::k(K + 82 /* react_fear */).clone(), rt::k(K + 83).clone())?;
rt::dict_put(&mut d1, rt::k(K + 84 /* react_bad */).clone(), rt::k(K + 85).clone())?;
rt::dict_put(&mut d1, rt::k(K + 86 /* react_annoyed */).clone(), rt::k(K + 87).clone())?;
rt::dict_put(&mut d1, rt::k(K + 88 /* react_sigh */).clone(), rt::k(K + 89).clone())?;
rt::dict_put(&mut d1, rt::k(K + 90 /* react_good */).clone(), rt::k(K + 91).clone())?;
rt::dict_put(&mut d1, rt::k(K + 92 /* agree_grim */).clone(), rt::k(K + 93).clone())?;
rt::dict_put(&mut d1, rt::k(K + 94 /* agree_weather */).clone(), rt::k(K + 95).clone())?;
rt::dict_put(&mut d1, rt::k(K + 96 /* agree_good */).clone(), rt::k(K + 97).clone())?;
rt::dict_put(&mut d1, rt::k(K + 98 /* agree_plain */).clone(), rt::k(K + 99).clone())?;
rt::dict_put(&mut d1, rt::k(K + 100 /* agree_loss */).clone(), rt::k(K + 101).clone())?;
rt::dict_put(&mut d1, rt::k(K + 102 /* react_funny */).clone(), rt::k(K + 103).clone())?;
rt::dict_put(&mut d1, rt::k(K + 104 /* react_tired */).clone(), rt::k(K + 105).clone())?;
rt::dict_put(&mut d1, rt::k(K + 106 /* not_great */).clone(), rt::k(K + 107).clone())?;
rt::dict_put(&mut d1, rt::k(K + 108 /* try_ack */).clone(), rt::k(K + 109).clone())?;
rt::dict_put(&mut d1, rt::k(K + 110 /* no */).clone(), rt::k(K + 111).clone())?;
rt::dict_put(&mut d1, rt::k(K + 112 /* idk */).clone(), rt::k(K + 113).clone())?;
rt::dict_put(&mut d1, rt::k(K + 114 /* idk_asked */).clone(), rt::k(K + 115).clone())?;
rt::dict_put(&mut d1, rt::k(K + 116 /* idk_heavy */).clone(), rt::k(K + 117).clone())?;
rt::dict_put(&mut d1, rt::k(K + 118 /* idk_choice */).clone(), rt::k(K + 119).clone())?;
rt::dict_put(&mut d1, rt::k(K + 120 /* laugh */).clone(), rt::k(K + 121).clone())?;
rt::dict_put(&mut d1, rt::k(K + 122 /* laughing */).clone(), rt::k(K + 123).clone())?;
rt::dict_put(&mut d1, rt::k(K + 124 /* lol */).clone(), rt::k(K + 125).clone())?;
rt::dict_put(&mut d1, rt::k(K + 126 /* tired */).clone(), rt::k(K + 127).clone())?;
rt::dict_put(&mut d1, rt::k(K + 128 /* stressed */).clone(), rt::k(K + 129).clone())?;
rt::dict_put(&mut d1, rt::k(K + 130 /* ill */).clone(), rt::k(K + 131).clone())?;
rt::dict_put(&mut d1, rt::k(K + 132 /* cold */).clone(), rt::k(K + 133).clone())?;
rt::dict_put(&mut d1, rt::k(K + 134 /* ill_head */).clone(), rt::k(K + 135).clone())?;
rt::dict_put(&mut d1, rt::k(K + 136 /* ill_throat */).clone(), rt::k(K + 137).clone())?;
rt::dict_put(&mut d1, rt::k(K + 138 /* ill_temperature */).clone(), rt::k(K + 139).clone())?;
rt::dict_put(&mut d1, rt::k(K + 140 /* ill_stomach */).clone(), rt::k(K + 141).clone())?;
rt::dict_put(&mut d1, rt::k(K + 142 /* ill_chest */).clone(), rt::k(K + 143).clone())?;
rt::dict_put(&mut d1, rt::k(K + 144 /* ill_teeth */).clone(), rt::k(K + 145).clone())?;
rt::dict_put(&mut d1, rt::k(K + 146 /* ill_ear */).clone(), rt::k(K + 147).clone())?;
rt::dict_put(&mut d1, rt::k(K + 148 /* anxious */).clone(), rt::k(K + 149).clone())?;
rt::dict_put(&mut d1, rt::k(K + 150 /* panic */).clone(), rt::k(K + 151).clone())?;
rt::dict_put(&mut d1, rt::k(K + 152 /* worry_person */).clone(), rt::k(K + 153).clone())?;
rt::dict_put(&mut d1, rt::k(K + 154 /* worry */).clone(), rt::k(K + 155).clone())?;
rt::dict_put(&mut d1, rt::k(K + 156 /* missing */).clone(), rt::k(K + 157).clone())?;
rt::dict_put(&mut d1, rt::k(K + 158 /* sad */).clone(), rt::k(K + 159).clone())?;
rt::dict_put(&mut d1, rt::k(K + 160 /* tears */).clone(), rt::k(K + 161).clone())?;
rt::dict_put(&mut d1, rt::k(K + 162 /* moved */).clone(), rt::k(K + 163).clone())?;
rt::dict_put(&mut d1, rt::k(K + 164 /* nothing_helps */).clone(), rt::k(K + 165).clone())?;
rt::dict_put(&mut d1, rt::k(K + 166 /* not_coping */).clone(), rt::k(K + 167).clone())?;
rt::dict_put(&mut d1, rt::k(K + 168 /* bad_day */).clone(), rt::k(K + 169).clone())?;
rt::dict_put(&mut d1, rt::k(K + 170 /* hedged_ok */).clone(), rt::k(K + 171).clone())?;
rt::dict_put(&mut d1, rt::k(K + 172 /* hedged_low */).clone(), rt::k(K + 173).clone())?;
rt::dict_put(&mut d1, rt::k(K + 174 /* guilty */).clone(), rt::k(K + 175).clone())?;
rt::dict_put(&mut d1, rt::k(K + 176 /* lonely */).clone(), rt::k(K + 177).clone())?;
rt::dict_put(&mut d1, rt::k(K + 178 /* unappreciated */).clone(), rt::k(K + 179).clone())?;
rt::dict_put(&mut d1, rt::k(K + 180 /* lonely_apart */).clone(), rt::k(K + 181).clone())?;
rt::dict_put(&mut d1, rt::k(K + 182 /* lonely_step */).clone(), rt::k(K + 183).clone())?;
rt::dict_put(&mut d1, rt::k(K + 184 /* not_feeling */).clone(), rt::k(K + 185).clone())?;
rt::dict_put(&mut d1, rt::k(K + 186 /* ongoing */).clone(), rt::k(K + 187).clone())?;
rt::dict_put(&mut d1, rt::k(K + 188 /* recurring */).clone(), rt::k(K + 189).clone())?;
rt::dict_put(&mut d1, rt::k(K + 190 /* recurring_next */).clone(), rt::k(K + 191).clone())?;
rt::dict_put(&mut d1, rt::k(K + 192 /* bored */).clone(), rt::k(K + 193).clone())?;
rt::dict_put(&mut d1, rt::k(K + 194 /* annoyed */).clone(), rt::k(K + 195).clone())?;
rt::dict_put(&mut d1, rt::k(K + 196 /* at_myself */).clone(), rt::k(K + 197).clone())?;
rt::dict_put(&mut d1, rt::k(K + 198 /* venting */).clone(), rt::k(K + 199).clone())?;
rt::dict_put(&mut d1, rt::k(K + 200 /* no_news */).clone(), rt::k(K + 201).clone())?;
rt::dict_put(&mut d1, rt::k(K + 202 /* happy */).clone(), rt::k(K + 203).clone())?;
rt::dict_put(&mut d1, rt::k(K + 204 /* good_news_not_landed */).clone(), rt::k(K + 205).clone())?;
rt::dict_put(&mut d1, rt::k(K + 206 /* own_call */).clone(), rt::k(K + 207).clone())?;
rt::dict_put(&mut d1, rt::k(K + 208 /* proud */).clone(), rt::k(K + 209).clone())?;
rt::dict_put(&mut d1, rt::k(K + 210 /* relieved */).clone(), rt::k(K + 211).clone())?;
rt::dict_put(&mut d1, rt::k(K + 212 /* rough_day */).clone(), rt::k(K + 213).clone())?;
rt::dict_put(&mut d1, rt::k(K + 214 /* long_stretch */).clone(), rt::k(K + 215).clone())?;
rt::dict_put(&mut d1, rt::k(K + 216 /* scattered */).clone(), rt::k(K + 217).clone())?;
rt::dict_put(&mut d1, rt::k(K + 218 /* confused */).clone(), rt::k(K + 219).clone())?;
rt::dict_put(&mut d1, rt::k(K + 220 /* lost_thread_more */).clone(), rt::k(K + 221).clone())?;
rt::dict_put(&mut d1, rt::k(K + 222 /* feel_like_not_enough */).clone(), rt::k(K + 223).clone())?;
rt::dict_put(&mut d1, rt::k(K + 224 /* feel_like_good */).clone(), rt::k(K + 225).clone())?;
rt::dict_put(&mut d1, rt::k(K + 226 /* feel_like_load */).clone(), rt::k(K + 227).clone())?;
rt::dict_put(&mut d1, rt::k(K + 228 /* feel_like_adrift */).clone(), rt::k(K + 229).clone())?;
rt::dict_put(&mut d1, rt::k(K + 230 /* feel_like_left */).clone(), rt::k(K + 231).clone())?;
rt::dict_put(&mut d1, rt::k(K + 232 /* feel_like */).clone(), rt::k(K + 233).clone())?;
rt::dict_put(&mut d1, rt::k(K + 234 /* against_me */).clone(), rt::k(K + 235).clone())?;
rt::dict_put(&mut d1, rt::k(K + 236 /* stuck_mornings */).clone(), rt::k(K + 237).clone())?;
rt::dict_put(&mut d1, rt::k(K + 238 /* stuck_sleep */).clone(), rt::k(K + 239).clone())?;
rt::dict_put(&mut d1, rt::k(K + 240 /* stuck_eating */).clone(), rt::k(K + 241).clone())?;
rt::dict_put(&mut d1, rt::k(K + 242 /* stuck_eating_days */).clone(), rt::k(K + 243).clone())?;
rt::dict_put(&mut d1, rt::k(K + 244 /* stuck_sleep_days */).clone(), rt::k(K + 245).clone())?;
rt::dict_put(&mut d1, rt::k(K + 246 /* stuck_people */).clone(), rt::k(K + 247).clone())?;
rt::dict_put(&mut d1, rt::k(K + 248 /* stuck_work */).clone(), rt::k(K + 249).clone())?;
rt::dict_put(&mut d1, rt::k(K + 250 /* stuck_focus */).clone(), rt::k(K + 251).clone())?;
rt::dict_put(&mut d1, rt::k(K + 252 /* stuck_effort */).clone(), rt::k(K + 253).clone())?;
rt::dict_put(&mut d1, rt::k(K + 254 /* stuck */).clone(), rt::k(K + 255).clone())?;
rt::dict_put(&mut d1, rt::k(K + 256 /* here */).clone(), rt::k(K + 257).clone())?;
rt::dict_put(&mut d1, rt::k(K + 258 /* opening */).clone(), rt::k(K + 259).clone())?;
rt::dict_put(&mut d1, rt::k(K + 260 /* judge_no_subject */).clone(), rt::k(K + 261).clone())?;
rt::dict_put(&mut d1, rt::k(K + 262 /* enough_no_subject */).clone(), rt::k(K + 263).clone())?;
rt::dict_put(&mut d1, rt::k(K + 264 /* too_much_no_subject */).clone(), rt::k(K + 265).clone())?;
rt::dict_put(&mut d1, rt::k(K + 266 /* for_you_no_subject */).clone(), rt::k(K + 267).clone())?;
rt::dict_put(&mut d1, rt::k(K + 268 /* help_no_subject */).clone(), rt::k(K + 269).clone())?;
rt::dict_put(&mut d1, rt::k(K + 270 /* work_no_subject */).clone(), rt::k(K + 271).clone())?;
V::dict(d1) });
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
