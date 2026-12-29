//! Generated from `bot/knowledge/entertainment.py` by tools/py2rs.py.
//!
//! Films, TV, books, podcasts and games: what to watch, read or play next.
//!
//! The answers lane owns this domain. One Entry per taste, keyed by the thing someone is
//! looking for (a funny family film, something like The Martian, a short-rule board game),
//! and named works in the reply so there is always something concrete to pick up.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 172;
const K: u32 = 21378;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 14486;
    pub const G_owns_the_deed: u32 = 14487;
    pub const G_asks_for_one_more: u32 = 14488;
    pub const G_entry: u32 = 14489;
    pub const G__AMBIGUOUS_CITY_WORDS: u32 = 14490;
    pub const G__a_chess_line: u32 = 14491;
    pub const G__CHESS_WORDS: u32 = 14492;
    pub const G__CASTLING_VERB: u32 = 14493;
    pub const G__no_city_is_named: u32 = 14494;
    pub const G_ANSWERS: u32 = 14495;
    pub const G_WATCHING: u32 = 14496;
    pub const G_CHILD: u32 = 14497;
    pub const G_SCREEN_TIME: u32 = 14498;
    pub const G_SPORT: u32 = 14499;
    pub const G_WORKS: u32 = 14500;
    pub const G_WHO_MAKERS: u32 = 14501;
    pub const G_VIEWS: u32 = 14502;
    pub const G_JUDGE_ASKS: u32 = 14503;
    pub const G_JUDGE_WORDS: u32 = 14504;
    pub const G_VERDICT_ASKS: u32 = 14505;
    pub const G_A_PLACE_NOT_A_WORK: u32 = 14506;
    pub const G__THE_OFFICE_IS: u32 = 14507;
    pub const G_WANT_ASKS: u32 = 14508;
    pub const G_ANY_MOOD_ASKS: u32 = 14509;
    pub const G_NOT_A_MOOD_PICK: u32 = 14510;
    pub const G_PICK_ASKS: u32 = 14511;
    pub const G_UNNAMED_ASKS: u32 = 14512;
    pub const G_HABIT_ASKS: u32 = 14513;
    pub const G_NOT_A_VERDICT: u32 = 14514;
    pub const G_SEEN_ALREADY: u32 = 14515;
    pub const G_AGE_ASK: u32 = 14516;
    pub const G_ASKING_FIRST: u32 = 14517;
    pub const G__SMALL: u32 = 14518;
    pub const G__title: u32 = 14519;
    pub const G_who_made: u32 = 14520;
    pub const G_BOOK_AUTHORS: u32 = 14521;
    pub const G_TITLE_SPELLING: u32 = 14522;
    pub const G_AUTHOR_KEYS: u32 = 14523;
    pub const G_AUTHOR_ALSO: u32 = 14524;
    pub const G_ASKED_WROTE: u32 = 14525;
    pub const G__author_key: u32 = 14526;
    pub const G__titles_of: u32 = 14527;
    pub const G__title_in: u32 = 14528;
    pub const G__author_in: u32 = 14529;
    pub const G_TITLE_AS: u32 = 14530;
    pub const G_TITLE_SMALL: u32 = 14531;
    pub const G__display: u32 = 14532;
    pub const G__said: u32 = 14533;
    pub const G__list_words: u32 = 14534;
    pub const G__who_wrote: u32 = 14535;
    pub const G_BOOK_MATCHES: u32 = 14536;
    pub const G_BOOK_LIKE_ASKS: u32 = 14537;
    pub const G_BOOK_LIKE_THINGS: u32 = 14538;
    pub const G_LIKE_A_NAMED_BOOK: u32 = 14539;
    pub const G__book_title_named: u32 = 14540;
    pub const G__book_like: u32 = 14541;
    pub const G_CHILD_WORDS: u32 = 14542;
    pub const G__AGE_SHAPES: u32 = 14543;
    pub const G__PARTY_TINY: u32 = 14544;
    pub const G__PARTY_MIDDLE: u32 = 14545;
    pub const G__PARTY_OLDER: u32 = 14546;
    pub const G__PARTY_ANY: u32 = 14547;
    pub const G__age_in: u32 = 14548;
    pub const G__party_games_for_kids: u32 = 14549;
    pub const G__indoors: u32 = 14550;
    pub const G__listen_when: u32 = 14551;
    pub const G__family_film: u32 = 14552;
    pub const G_FILM_MATCHES: u32 = 14553;
    pub const G_AFTER_TITLE_WORDS: u32 = 14554;
    pub const G_PLAIN_TITLES: u32 = 14555;
    pub const G_PLAIN_SENSE: u32 = 14556;
    pub const G_WORK_EVIDENCE: u32 = 14557;
    pub const G_NEXT_EVIDENCE: u32 = 14558;
    pub const G_MAKING_UP: u32 = 14559;
    pub const G_EASY_FILM_LIST: u32 = 14560;
    pub const G__ASKS_FOR_A_FILM: u32 = 14561;
    pub const G_GENTLE_LIST: u32 = 14562;
    pub const G__the_gentle_list: u32 = 14563;
    pub const G__the_chat_turned_down: u32 = 14564;
    pub const G__the_mood_the_chat_turned_down: u32 = 14565;
    pub const G__the_mood_the_chat_holds: u32 = 14566;
    pub const G__film_like: u32 = 14567;
    pub const G_SCARE_WORDS: u32 = 14568;
    pub const G_SCARE_TURNED_DOWN: u32 = 14569;
    pub const G_SCARE_REFUSED_AFTER: u32 = 14570;
    pub const G_NOT_A_TURN_DOWN: u32 = 14571;
    pub const G_TURNED_DOWN_WANT: u32 = 14572;
    pub const G_TURNS_BACK: u32 = 14573;
    pub const G__a_word_is_turned_down: u32 = 14574;
    pub const G__own_texts: u32 = 14575;
    pub const G__the_scare_is_refused: u32 = 14576;
    pub const G_FILM_ASK_WORDS: u32 = 14577;
    pub const G__a_film_ask: u32 = 14578;
    pub const G__the_scare_is_wanted: u32 = 14579;
    pub const G__work_named: u32 = 14580;
    pub const G__FRESH_LIST: u32 = 14581;
    pub const G__the_liked_thing_is_asked_about: u32 = 14582;
    pub const G_A_PERSON_TO_CONSULT: u32 = 14583;
    pub const G__about_a_person: u32 = 14584;
    pub const G__a_place_not_a_work: u32 = 14585;
    pub const G_GENRE_START: u32 = 14586;
    pub const G_MUSIC_START_ASKS: u32 = 14587;
    pub const G_MUSIC_PAIRS: u32 = 14588;
    pub const G_CARD_GAMES: u32 = 14589;
    pub const G_CARD_ASKS: u32 = 14590;
    pub const G_IN_TUNE: u32 = 14591;
    pub const G_TUNE_ASKS: u32 = 14592;
    pub const G_BUZZ_ASKS: u32 = 14593;
    pub const G_ACTIVITY_START: u32 = 14594;
    pub const G_ACTIVITY_ASKS: u32 = 14595;
    pub const G__PAINTED_SURFACES: u32 = 14596;
    pub const G__PAINTED_FAULTS: u32 = 14597;
    pub const G__PAINTED_PHRASES: u32 = 14598;
    pub const G__PAINT_VERBS: u32 = 14599;
    pub const G__A_THING_IS_BEING_BAKED: u32 = 14600;
    pub const G__NOTHING_TO_BAKE: u32 = 14601;
    pub const G__a_thing_is_being_baked: u32 = 14602;
    pub const G__a_surface_is_being_painted: u32 = 14603;
    pub const G__activity_start: u32 = 14604;
    pub const G__FISH_VERBS: u32 = 14605;
    pub const G__FISH_IS_DINNER: u32 = 14606;
    pub const G__PAINTED_THINGS: u32 = 14607;
    pub const G__PAINT_AS_A_THING: u32 = 14608;
    pub const G__PAINT_COLOURS: u32 = 14609;
    pub const G__paints_a_thing: u32 = 14610;
    pub const G_ACTIVITY_VERBS: u32 = 14611;
    pub const G_ACTIVITY_OTHER_NAMES: u32 = 14612;
    pub const G_ORDINARY_GENRES: u32 = 14613;
    pub const G_MUSIC_KINDS_AFTER: u32 = 14614;
    pub const G_GENRE_WORDS_AFTER: u32 = 14615;
    pub const G_GENRE_NAMES_BEFORE: u32 = 14616;
    pub const G_GENRE_NOT_DESCRIBED_BY: u32 = 14617;
    pub const G__an_ordinary_word: u32 = 14618;
    pub const G__genre_start: u32 = 14619;
    pub const G__card_game: u32 = 14620;
    pub const G__in_tune: u32 = 14621;
    pub const G__buzz: u32 = 14622;
    pub const G__worth_it: u32 = 14623;
    pub const G__worth_it_unnamed: u32 = 14624;
    pub const G__named_work: u32 = 14625;
    pub const G__table_pick: u32 = 14626;
    pub const G__after_named: u32 = 14627;
    pub const G_SUBJECT_BOOKS: u32 = 14628;
    pub const G_SUBJECT_BOOK_NAMES: u32 = 14629;
    pub const G_SUBJECT_BOOK_UNCOVERED: u32 = 14630;
    pub const G__SUBJECT_BOOK_ORDER: u32 = 14631;
    pub const G__SUBJECT_UNCOVERED_ORDER: u32 = 14632;
    pub const G__BOOK_ANCHOR: u32 = 14633;
    pub const G__says: u32 = 14634;
    pub const G__BOOK_SUBJECT_BEFORE: u32 = 14635;
    pub const G__book_subject: u32 = 14636;
    pub const G__book_thriller: u32 = 14637;
    pub const G__book_about: u32 = 14638;
    pub const G__RESERVING_PHRASES: u32 = 14639;
    pub const G__BOOK_VERB_BEFORE: u32 = 14640;
    pub const G__BOOK_VERB_AFTER: u32 = 14641;
    pub const G__A_DETERMINER_JUST_BEFORE: u32 = 14642;
    pub const G__not_a_reservation: u32 = 14643;
    pub const G__a_judged_work_named: u32 = 14644;
    pub const G_the_book_is_a_reservation: u32 = 14645;
    pub const G__a_reservation: u32 = 14646;
    pub const G__NEAR_ME: u32 = 14647;
    pub const G__SAYS_WHAT_IS_ON: u32 = 14648;
    pub const G__ASKS_IF_OPEN: u32 = 14649;
    pub const G__a_listings_ask_near_me: u32 = 14650;
    pub const G__A_BOOK_I_AM_NOT_ENJOYING: u32 = 14651;
    pub const G__ASKS_FOR_A_PICK: u32 = 14652;
    pub const G__book_recommend: u32 = 14653;
    pub const G_MOODS: u32 = 14654;
    pub const G_MOOD_ORDER: u32 = 14655;
    pub const G_NEGATORS: u32 = 14656;
    pub const G_CONTRACTIONS: u32 = 14657;
    pub const G_SOFT: u32 = 14658;
    pub const G_WANTING: u32 = 14659;
    pub const G_FILM_MOODS: u32 = 14660;
    pub const G_BOOK_MOODS: u32 = 14661;
    pub const G_TV_MOODS: u32 = 14662;
    pub const G_PODCAST_FUNNY: u32 = 14663;
    pub const G_PODCAST_CRIME: u32 = 14664;
    pub const G_PODCAST_MOODS: u32 = 14665;
    pub const G_MOOD_TABLES: u32 = 14666;
    pub const G_ANY_MOODS: u32 = 14667;
    pub const G_MEDIUM_WORDS: u32 = 14668;
    pub const G_MOOD_GLUE: u32 = 14669;
    pub const G__mood_key_words: u32 = 14670;
    pub const G_MOOD_WORDS: u32 = 14671;
    pub const G_MOOD_BY_WORD: u32 = 14672;
    pub const G_MOOD_SIGNAL_SET: u32 = 14673;
    pub const G__mood_signals: u32 = 14674;
    pub const G__negated: u32 = 14675;
    pub const G__WET_WORDS: u32 = 14676;
    pub const G__WET_PHRASES: u32 = 14677;
    pub const G__EVENING_WORDS: u32 = 14678;
    pub const G__typed_line: u32 = 14679;
    pub const G__names_the_weather: u32 = 14680;
    pub const G__names_the_evening: u32 = 14681;
    pub const G__plain_words: u32 = 14682;
    pub const G__mood_of: u32 = 14683;
    pub const G_MOOD_SIGNALS: u32 = 14684;
    pub const G__mood: u32 = 14685;
    pub const G__word: u32 = 14686;
    pub const G__no_named_mood: u32 = 14687;
    pub const G_FILM_MINUTES: u32 = 14688;
    pub const G__films_within: u32 = 14689;
    pub const G__mood_pick: u32 = 14690;
    pub const G__medium_named: u32 = 14691;
    pub const G__the_medium: u32 = 14692;
    pub const G__picks_by_title: u32 = 14693;
    pub const G_PICK_TITLES: u32 = 14694;
    pub const G__title_medium: u32 = 14695;
    pub const G__chat_is_about_a_pick: u32 = 14696;
    pub const G_TURNS_IT_DOWN: u32 = 14697;
    pub const G_TURNED_DOWN_KEEPS_ITS_OWN: u32 = 14698;
    pub const G__a_pick_of_the_other_mood: u32 = 14699;
    pub const G_A_LENGTH_MOOD: u32 = 14700;
    pub const G__a_pick_in_any_medium: u32 = 14701;
    pub const G_NOT_WATCHING: u32 = 14702;
    pub const G_VIEWING: u32 = 14703;
    pub const G_ASKING_TO_WATCH_FOR: u32 = 14704;
    pub const G_not_asking_what_to_watch_for: u32 = 14705;
    pub const G_HAIKU: u32 = 14706;
    pub const G_POEMS: u32 = 14707;
    pub const G_LIMERICKS: u32 = 14708;
    pub const G_GENERIC_LIMERICK: u32 = 14709;
    pub const G_GENERIC_POEM_TWO: u32 = 14710;
    pub const G_GENERIC_POEM: u32 = 14711;
    pub const G_PEOPLE: u32 = 14712;
    pub const G_WARM_POEM: u32 = 14713;
    pub const G_CARD_OCCASIONS: u32 = 14714;
    pub const G_CARD: u32 = 14715;
    pub const G_ABSTRACT: u32 = 14716;
    pub const G_STORY_OPENINGS: u32 = 14717;
    pub const G_POSSESSIVE: u32 = 14718;
    pub const G_NO_THING_IN_A_VERSE: u32 = 14719;
    pub const G__the_possessive_phrase: u32 = 14720;
    pub const G__article_for: u32 = 14721;
    pub const G_STORY_LONGER: u32 = 14722;
    pub const G_VERSE_LONGER: u32 = 14723;
    pub const G_OCCASION: u32 = 14724;
    pub const G_PICK_WORDS: u32 = 14725;
    pub const G_STORY_LEADING: u32 = 14726;
    pub const G_NO_SUBJECT_LEADING: u32 = 14727;
    pub const G_GENERIC_RAP: u32 = 14728;
    pub const G_GENERIC_SONG: u32 = 14729;
    pub const G_GENERIC_STORY_THING: u32 = 14730;
    pub const G_NICK_FIRST: u32 = 14731;
    pub const G_NICK_LAST: u32 = 14732;
    pub const G_RHYMES_BY_ENDING: u32 = 14733;
    pub const G_NO_RHYME: u32 = 14734;
    pub const G_STORY_IDEAS: u32 = 14735;
    pub const G_QUIZ_NAMES: u32 = 14736;
    pub const G_TEAM_NAMES: u32 = 14737;
    pub const G_GRAVE: u32 = 14738;
    pub const G_CONNECTORS: u32 = 14739;
    pub const G_SUBJECT_STOP: u32 = 14740;
    pub const G_SUBJECT_TAIL: u32 = 14741;
    pub const G_SUBJECT_END: u32 = 14742;
    pub const G_EMPTY_SUBJECT: u32 = 14743;
    pub const G_ING_NOUNS: u32 = 14744;
    pub const G__subject_words: u32 = 14745;
    pub const G_NO_SUBJECT_VERSE: u32 = 14746;
    pub const G__no_subject_verse: u32 = 14747;
    pub const G_VERSE_FORM_WORDS: u32 = 14748;
    pub const G__OTHER_FORM_WORDS: u32 = 14749;
    pub const G__names_another_form: u32 = 14750;
    pub const G__asks_for_a_verse: u32 = 14751;
    pub const G_WHOM_IT_IS_FOR: u32 = 14752;
    pub const G__subject: u32 = 14753;
    pub const G_S_FINAL_SINGULARS: u32 = 14754;
    pub const G__thing: u32 = 14755;
    pub const G__named_nothing: u32 = 14756;
    pub const G__lines: u32 = 14757;
    pub const G__haiku: u32 = 14758;
    pub const G__limerick: u32 = 14759;
    pub const G__poem: u32 = 14760;
    pub const G__rhyme: u32 = 14761;
    pub const G__story_idea: u32 = 14762;
    pub const G_BRIGHT: u32 = 14763;
    pub const G_CALM: u32 = 14764;
    pub const G_FORMS: u32 = 14765;
    pub const G__A_VERSE_LEAD: u32 = 14766;
    pub const G__the_form_last_time: u32 = 14767;
    pub const G__lead: u32 = 14768;
    pub const G__offer: u32 = 14769;
    pub const G__say: u32 = 14770;
    pub const G__picked: u32 = 14771;
    pub const G__A_LISTENER_IS_NAMED: u32 = 14772;
    pub const G_CHILD_STORIES: u32 = 14773;
    pub const G_CHILD_STORY_OPENINGS: u32 = 14774;
    pub const G__the_listener_lead: u32 = 14775;
    pub const G__a_story_for_the_listener: u32 = 14776;
    pub const G__a_child_story_about: u32 = 14777;
    pub const G__ASKS_ABOUT_A_STORY: u32 = 14778;
    pub const G_ASKS_FOR_A_STORY: u32 = 14779;
    pub const G_A_STORY_ALREADY_TOLD: u32 = 14780;
    pub const G_A_NEW_ONE_ASKED_FOR: u32 = 14781;
    pub const G_ASKS_THE_BOT: u32 = 14782;
    pub const G_A_STORY_ALREADY_HEARD: u32 = 14783;
    pub const G_HEARD_IT_ALREADY: u32 = 14784;
    pub const G__a_story_is_asked_for: u32 = 14785;
    pub const G__SECOND_STORY: u32 = 14786;
    pub const G__A_STORY_WORD: u32 = 14787;
    pub const G__the_line_to_read_for_a_story: u32 = 14788;
    pub const G__the_story_was_just_told: u32 = 14789;
    pub const G__PLACEHOLDER_SUBJECT: u32 = 14790;
    pub const G__a_placeholder_word: u32 = 14791;
    pub const G_REPORTS_ON_A_FORM: u32 = 14792;
    pub const G_ASKS_FOR_ONE: u32 = 14793;
    pub const G__a_report_of_the_habit: u32 = 14794;
    pub const G__the_last_line_reported_a_form: u32 = 14795;
    pub const G_REPORT_BACK: u32 = 14796;
    pub const G_A_REPEATED_REPORT: u32 = 14797;
    pub const G_REPORT_ONCE_BACK: u32 = 14798;
    pub const G_REPORT_ONCE_GENERIC: u32 = 14799;
    pub const G__A_FORM_IN_THE_REPORT: u32 = 14800;
    pub const G_A_READING_ROUTINE: u32 = 14801;
    pub const G_A_MAKING_UP: u32 = 14802;
    pub const G_A_QUESTION_BESIDE_THE_REPORT: u32 = 14803;
    pub const G__a_report_answered: u32 = 14804;
    pub const G__story: u32 = 14805;
    pub const G__the_opening_not_said_yet: u32 = 14806;
    pub const G__rap: u32 = 14807;
    pub const G__song: u32 = 14808;
    pub const G_CHARACTER_NAME_RULES: u32 = 14809;
    pub const G__character_name: u32 = 14810;
    pub const G__nickname: u32 = 14811;
    pub const G__A_SECOND_ONE: u32 = 14812;
    pub const G__NOT_A_VERSE_ASK: u32 = 14813;
    pub const G__ANOTHER_FORM: u32 = 14814;
    pub const G__the_second_one_asked_for: u32 = 14815;
    pub const G__another_one: u32 = 14816;
    pub const G__quiz_name: u32 = 14817;
    pub const G__ALL_ABSTRACT: u32 = 14818;
    pub const G__GLIB: u32 = 14819;
    pub const G__OFFERED: u32 = 14820;
    pub const G__OFFER_TAIL: u32 = 14821;
    pub const G__asked_for_what_they_already_tried: u32 = 14822;
    pub const G__THE_FORM_NAMED: u32 = 14823;
    pub const G__with_the_detail_asked_for: u32 = 14824;
    pub const G__a_second_one_read_first: u32 = 14825;
    pub const G__form_name: u32 = 14826;
    pub const G__form_word: u32 = 14827;
    pub const G_PICK_MEDIUM: u32 = 14828;
    pub const G_PICK_ASK: u32 = 14829;
    pub const G_PICK_WHO: u32 = 14830;
    pub const G_FREE_TELLS: u32 = 14831;
    pub const G_SUBS_TELLS: u32 = 14832;
    pub const G_CINEMA: u32 = 14833;
    pub const G_CINEMA_WORDS: u32 = 14834;
    pub const G__COUNTRY_AFTER_A_LITTLE_WORD: u32 = 14835;
    pub const G__COUNTRY_BEFORE_A_THING: u32 = 14836;
    pub const G__a_country_is_a_country: u32 = 14837;
    pub const G_NATIONAL_CINEMA: u32 = 14838;
    pub const G_FILM_KINDS: u32 = 14839;
    pub const G_ANIMATION_ROWS: u32 = 14840;
    pub const G_FILM_KIND_WORDS: u32 = 14841;
    pub const G__kind_words: u32 = 14842;
    pub const G_KIND_REFUSED_AFTER: u32 = 14843;
    pub const G__the_subject_is_wanted: u32 = 14844;
    pub const G_DOCUMENTARY_WORDS: u32 = 14845;
    pub const G__a_documentary_is_wanted: u32 = 14846;
    pub const G_KIND_AVOID: u32 = 14847;
    pub const G_FILM_GENRE_WORDS: u32 = 14848;
    pub const G__names_a_film_genre: u32 = 14849;
    pub const G_LIMIT_WORDS: u32 = 14850;
    pub const G_FILM_RUNTIME: u32 = 14851;
    pub const G_PICKS: u32 = 14852;
    pub const G_PICK_MOODS: u32 = 14853;
    pub const G__PICK_AVOID: u32 = 14854;
    pub const G_PICK_OTHER_MEDIUM: u32 = 14855;
    pub const G_PICK_SUBJECT: u32 = 14856;
    pub const G_SHOW_SUBJECTS: u32 = 14857;
    pub const G_SHOW_SUBJECT_NAMES: u32 = 14858;
    pub const G_SHOW_MEDIUM_WORDS: u32 = 14859;
    pub const G_SHOW_DOC_ASK_WORDS: u32 = 14860;
    pub const G_SHOW_SUBJECT_AVOID: u32 = 14861;
    pub const G__PLAYING_NOT_WATCHING: u32 = 14862;
    pub const G__a_programme_is_wanted: u32 = 14863;
    pub const G__show_subject: u32 = 14864;
    pub const G__SHOW_YES_OR_NO: u32 = 14865;
    pub const G__SHOW_SUBJECT_LEAD: u32 = 14866;
    pub const G__show_about: u32 = 14867;
    pub const G__pick_kind: u32 = 14868;
    pub const G__REFUSED_KIND: u32 = 14869;
    pub const G__pick_refused: u32 = 14870;
    pub const G__pick_who: u32 = 14871;
    pub const G__pick_limit: u32 = 14872;
    pub const G_SUBS_WANT: u32 = 14873;
    pub const G_SUBS_KEY: u32 = 14874;
    pub const G_SUBS_TURNED_DOWN: u32 = 14875;
    pub const G_SUBS_WANT_IF_WATCHING: u32 = 14876;
    pub const G_WATCHES_SOMETHING: u32 = 14877;
    pub const G__wants_subtitles: u32 = 14878;
    pub const G__cinema_of: u32 = 14879;
    pub const G__rows_from_cinema: u32 = 14880;
    pub const G__pick_rows: u32 = 14881;
    pub const G__pick_list: u32 = 14882;
    pub const G__PICK_PARENT_VERB: u32 = 14883;
    pub const G__subs_sentence: u32 = 14884;
    pub const G__pick_reply: u32 = 14885;
    pub const G_PICK_REACT: u32 = 14886;
    pub const G__LENGTH_AVOID: u32 = 14887;
    pub const G__pick_carry: u32 = 14888;
    pub const G_BOOK_AS_VERB: u32 = 14889;
    pub const G__pick_stands_down: u32 = 14890;
    pub const G_OTHER_SUBJECT: u32 = 14891;
    pub const G_FILM_SAID: u32 = 14892;
    pub const G__another_subject: u32 = 14893;
    pub const G__pick_line: u32 = 14894;
    pub const G__film_kind: u32 = 14895;
    pub const G__MINUTES: u32 = 14896;
    pub const G__LIMIT_CUE: u32 = 14897;
    pub const G__UNDER: u32 = 14898;
    pub const G_STRICT_LIMIT: u32 = 14899;
    pub const G__HOUR_WORDS: u32 = 14900;
    pub const G__HOUR_MINUTES: u32 = 14901;
    pub const G__limit_wanted: u32 = 14902;
    pub const G__minutes_wanted: u32 = 14903;
    pub const G__film_under: u32 = 14904;
    pub const G__shelf_within: u32 = 14905;
    pub const G__kind_carry: u32 = 14906;
    pub const G_SHORTEST_WORDS: u32 = 14907;
    pub const G__shortest_wanted: u32 = 14908;
    pub const G__film_kind_reply: u32 = 14909;
    pub const G__pick_plain: u32 = 14910;
    pub const G__pick_limit_reply: u32 = 14911;
    pub const G__AGE_BANDS: u32 = 14912;
    pub const G__WORD_AGES: u32 = 14913;
    pub const G__the_reader_age: u32 = 14914;
    pub const G__book_for_the_age: u32 = 14915;
    pub const G__A_SHORT_TIME: u32 = 14916;
    pub const G__AN_HOUR: u32 = 14917;
    pub const G__A_DAY: u32 = 14918;
    pub const G__an_hour_or_a_day: u32 = 14919;
    pub const G__COMIC_FOR_A_CHILD: u32 = 14920;
    pub const G__COMIC_FOR_A_TEEN: u32 = 14921;
    pub const G__TEEN_WORDS: u32 = 14922;
    pub const G__CHILD_OF_THEIRS: u32 = 14923;
    pub const G__LIKING: u32 = 14924;
    pub const G__ASKS_FOR_A_PICK_WORDS: u32 = 14925;
    pub const G__a_child_who_reads_already: u32 = 14926;
    pub const G__COMIC_SUITABILITY: u32 = 14927;
    pub const G__SUITABILITY_ASK: u32 = 14928;
    pub const G__asks_if_a_comic_suits_an_age: u32 = 14929;
    pub const G__COMIC_FOR_A_GROWN_UP: u32 = 14930;
    pub const G__COMIC_MANGA: u32 = 14931;
    pub const G__COMIC_MARVEL: u32 = 14932;
    pub const G__COMIC_DC: u32 = 14933;
    pub const G__COMIC_BEGINNER: u32 = 14934;
    pub const G__COMIC_MEANING: u32 = 14935;
    pub const G__COMIC_MEANING_ASK: u32 = 14936;
    pub const G__KIND_WORDS: u32 = 14937;
    pub const G__BEGINNER_WORDS: u32 = 14938;
    pub const G__KIND_ASKS: u32 = 14939;
    pub const G__the_kind_named: u32 = 14940;
    pub const G__reader_named: u32 = 14941;
    pub const G__comic_pick: u32 = 14942;
    pub const G_BOOK_GENRES: u32 = 14943;
    pub const G__LIKE_A_GENRE: u32 = 14944;
    pub const G__a_genre_is_the_taste: u32 = 14945;
    pub const G__LONGER_ASK: u32 = 14946;
    pub const G__LONGER_NOT_THIS: u32 = 14947;
    pub const G__FIXED_COUNT_FORM: u32 = 14948;
    pub const G__POEM_FORM: u32 = 14949;
    pub const G__VERSE_IN_THE_LAST_TURN: u32 = 14950;
    pub const G_the_verse_longer: u32 = 14951;
    pub const G__SECOND_VERSE_ABOUT: u32 = 14952;
    pub const G__THE_SUBJECT_IN_A_LEAD: u32 = 14953;
    pub const G__THE_COUNT_AGAIN: u32 = 14954;
    pub const G__THE_COUNT_WORDS: u32 = 14955;
    pub const G__THE_FORM_AFTER_THE_COUNT: u32 = 14956;
    pub const G__BARE_COUNT_AGAIN: u32 = 14957;
    pub const G__a_second_verse_is_asked_for: u32 = 14958;
    pub const G__ASK_POLITENESS: u32 = 14959;
    pub const G__NO_SUBJECT: u32 = 14960;
    pub const G__the_subject_from_the_ask: u32 = 14961;
    pub const G__the_second_one_short: u32 = 14962;
    pub const G__a_child_story_lead: u32 = 14963;
    pub const G__FORM_OF_A_WORD: u32 = 14964;
    pub const G__the_form_a_repeat_ask_names: u32 = 14965;
    pub const G__the_form_of_the_lead: u32 = 14966;
    pub const G_the_next_verse: u32 = 14967;
    pub const G_ENTRIES: u32 = 14968;
    pub const G__film_list: u32 = 14969;
    pub const G__e: u32 = 14970;
    pub const G_MUSIC_TERMS: u32 = 14971;
    pub const G__MUSIC_ASKS: u32 = 14972;
    pub const G__MUSIC_WORD_BESIDE: u32 = 14973;
    pub const G__MUSIC_ALL: u32 = 14974;
    pub const G__MUSIC_GEAR: u32 = 14975;
    pub const G__MUSIC_ELSEWHERE: u32 = 14976;
    pub const G__A_MUSIC_WORD: u32 = 14977;
    pub const G__NEEDS_A_MUSIC_WORD: u32 = 14978;
    pub const G__POSSESSIVE: u32 = 14979;
    pub const G__A_THING_OF_THEIRS: u32 = 14980;
    pub const G__LOOKING_FOR_THE_THING: u32 = 14981;
    pub const G__somebodys_own_thing: u32 = 14982;
    pub const G__music_elsewhere: u32 = 14983;
    pub const G__music_term: u32 = 14984;
    pub const G__MUSIC_TERM_KEY: u32 = 14985;
    pub const G__a_bridge_in_music: u32 = 14986;
    pub const G__INSTRUMENT_COUNTS: u32 = 14987;
    pub const G__COUNT_ASKS: u32 = 14988;
    pub const G__instrument_count: u32 = 14989;
    pub const G__PRACTICE_INSTRUMENTS: u32 = 14990;
    pub const G__PRACTICE_ASKS: u32 = 14991;
    pub const G__PRACTICE_READ_MUSIC: u32 = 14992;
    pub const G__PRACTICE_CORE: u32 = 14993;
    pub const G__READ_MUSIC_WORDS: u32 = 14994;
    pub const G__music_practice: u32 = 14995;
    pub const G__PODCAST_SUBJECTS: u32 = 14996;
    pub const G__PODCAST_FOR_KIDS: u32 = 14997;
    pub const G__PODCAST_NOT_THIS: u32 = 14998;
    pub const G__podcast_subject: u32 = 14999;
    pub const G__podcast_words: u32 = 15000;
    pub const G__podcast_reply: u32 = 15001;
    pub const G_GAME_KINDS: u32 = 15002;
    pub const G_GAME_ASKS: u32 = 15003;
    pub const G_NOT_A_GAME_PICK: u32 = 15004;
    pub const G_GAME_PICKS: u32 = 15005;
    pub const G__not_a_crowd: u32 = 15006;
    pub const G__A_CROWD: u32 = 15007;
    pub const G__CHILD_WORDS: u32 = 15008;
    pub const G__a_child_in_the_chat: u32 = 15009;
    pub const G__the_game_pick: u32 = 15010;
    pub const G_NAMED_GAME_TITLES: u32 = 15011;
    pub const G_GAME_JUDGED: u32 = 15012;
    pub const G__PLATFORMS: u32 = 15013;
    pub const G__BUYING_THE_MACHINE: u32 = 15014;
    pub const G__MACHINE_SHAPES: u32 = 15015;
    pub const G__a_hardware_decision: u32 = 15016;
    pub const G__a_game_pick_line: u32 = 15017;
    pub const G_GAME_SOLO_WORDS: u32 = 15018;
    pub const G_GAME_SOLO_ASKS: u32 = 15019;
    pub const G__the_solo_game: u32 = 15020;
}


/// True when "castle" means the chess move, not the building you visit.
///
/// "what is a castle" is history, and it was the castling card because the row keys the noun.
/// A chess word in the line settles it, and so does the verb: "how do i castle", "when should i
/// castle" are the move even though they name no piece.
pub fn _a_chess_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(rt::k(K + 1))? {
    let v_key = x2;
    l1.push(rt::str(&{ let o3 = rt::get(&{ let o5 = v_understood.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l1 })?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__CHESS_WORDS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__CASTLING_VERB), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_chess_line: rt::Sig = rt::Sig { name: "_a_chess_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line names a city a guide answers for: that is where the weekend is.
pub fn _no_city_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_city = V::Undef;
    let _ = rt::import_from(crate::knowledge::travel::ID, "CITIES")?;
    v_clean = rt::rem(rt::k(K + 3 /*  %s  */), &rt::method(&rt::lower(&rt::str(&{ let o6 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 5 /* - */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?;
    'l8: for x7 in rt::iter(&rt::g(crate::knowledge::travel::n::G_CITIES))? {
        v_city = x7;
        if rt::contains(&rt::g(n::G__AMBIGUOUS_CITY_WORDS), &v_city)? {
            continue 'l8;
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 6 /* (?<![a-z])%s(?![a-z]) */), &rt::b(B::re_escape, &[v_city.clone()], &[])?)?, v_clean.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__no_city_is_named: rt::Sig = rt::Sig { name: "_no_city_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The work the way it is written on a shelf: Mona Lisa, Pride and Prejudice, 1984.
pub fn _title(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_work = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&v_work)?;
    if (rt::truthy(&v_words) && rt::truthy(&rt::method(&rt::index(&v_words, &V::Int(0))?, "isdigit", &[], &[])?)) {
        return Ok(v_work.clone());
    }
    return Ok(rt::join(rt::k(K + 0 /*   */), { let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u11 = rt::unpack(&x10, 2)?;
    let v_i = u11[0].clone();
    let v_word = u11[1].clone();
    l9.push(if (rt::truthy(&v_i) && rt::contains(&rt::g(n::G__SMALL), &v_word)?) { v_word.clone() } else { rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)? });
    }
l9 })?);
}
static SIG__title: rt::Sig = rt::Sig { name: "_title", params: &["work"], positional: 1, vararg: false, kwarg: false };

/// The maker of the work the line names, or None so another entry can answer.
pub fn who_made(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_best = V::Undef;
    let mut v_work = V::Undef;
    let mut v_maker = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_name = V::Undef;
    let mut v_article = V::Undef;
    v_clean = { let o15 = rt::get(&{ let o17 = v_understood.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o15) { o15 } else { { let o12 = rt::get(&{ let o14 = v_understood.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 2 /*  */).clone() } } } };
    v_clean = rt::method(&rt::method(&rt::lower(&v_clean)?, "replace", &[rt::k(K + 8 /* ' */).clone(), rt::k(K + 2 /*  */).clone()], &[])?, "replace", &[rt::k(K + 9 /* ’ */).clone(), rt::k(K + 2 /*  */).clone()], &[])?;
    v_best = V::None;
    'l19: for x18 in rt::iter(&rt::g(n::G_WORKS))? {
        v_work = x18;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 10 /* \\b */), &rt::b(B::re_escape, &[v_work.clone()], &[])?)?, rt::k(K + 10 /* \\b */))?, v_clean.clone()], &[])?) {
            if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_work)?), &V::int(rt::len(&v_best)?))?) {
                v_best = v_work.clone();
            }
        }
    }
    if rt::is_none(&v_best) {
        return Ok(V::None);
    }
    let w20 = rt::index(&rt::g(n::G_WORKS), &v_best)?;
    let u20 = rt::unpack(&w20, 3)?;
    v_maker = u20[0].clone();
    v_detail = u20[1].clone();
    v_kind = u20[2].clone();
    v_name = self::_title(&[v_best.clone()])?;
    v_article = if rt::contains(rt::k(K + 11 /* aeiou */), &rt::slice(&v_kind, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 12 /* an */).clone() } else { rt::k(K + 13 /* a */).clone() };
    return Ok({ let mut s21 = String::new(); rt::push_str(&mut s21, &v_name); s21.push_str(" is "); rt::push_str(&mut s21, &v_article); s21.push_str(" "); rt::push_str(&mut s21, &v_kind); s21.push_str(" by "); rt::push_str(&mut s21, &v_maker); s21.push_str(", "); rt::push_str(&mut s21, &v_detail); s21.push_str("."); V::from(s21) });
}
static SIG_who_made: rt::Sig = rt::Sig { name: "who_made", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The word a person is known by: the surname, without the initials.
pub fn _author_key(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_author = a[0].clone();
    return Ok(rt::lower(&rt::index(&rt::split(&v_author)?, &V::Int(-1))?)?);
}
static SIG__author_key: rt::Sig = rt::Sig { name: "_author_key", params: &["author"], positional: 1, vararg: false, kwarg: false };

pub fn _titles_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_author = a[0].clone();
    return Ok(V::list({ let mut l22: Vec<V> = Vec::new();
    for x23 in rt::iter(&rt::g(n::G_BOOK_AUTHORS))? {
    let u24 = rt::unpack(&x23, 2)?;
    let v_title = u24[0].clone();
    let v_writer = u24[1].clone();
    if !rt::eq(&v_writer, &v_author) { continue; }
    l22.push(v_title.clone());
    }
l22 }));
}
static SIG__titles_of: rt::Sig = rt::Sig { name: "_titles_of", params: &["author"], positional: 1, vararg: false, kwarg: false };

/// The longest title the line names, with its author: (title, author) or None.
pub fn _title_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_title = V::Undef;
    let mut v_author = V::Undef;
    v_best = V::None;
    'l26: for x25 in rt::iter(&rt::g(n::G_BOOK_AUTHORS))? {
        let w27 = x25;
        let u27 = rt::unpack(&w27, 2)?;
        v_title = u27[0].clone();
        v_author = u27[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 14 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_title.clone()], &[])?)?, rt::k(K + 15 /* (?![a-z0-9]) */))?, v_clean.clone()], &[])?) {
            if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_title)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?) {
                v_best = V::tuple(vec![v_title.clone(), v_author.clone()]);
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__title_in: rt::Sig = rt::Sig { name: "_title_in", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The author the line names, by surname or by the surname people say with it.
///
/// A surname inside the title does not name anyone: "who wrote harry potter" names a
/// book, not Beatrix Potter.
pub fn _author_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_title = a[1].clone();
    let mut v_author = V::Undef;
    let mut v_key = V::Undef;
    let mut v_words = V::Undef;
    let mut v_also = V::Undef;
    let mut v_word = V::Undef;
    'l32: for x28 in rt::iter(&rt::b(B::dict_fromkeys, &[rt::generator({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&rt::g(n::G_BOOK_AUTHORS))? {
    let u31 = rt::unpack(&x30, 2)?;
    let v__title = u31[0].clone();
    let v_writer = u31[1].clone();
    l29.push(v_writer.clone());
    }
l29 })], &[])?)? {
        v_author = x28;
        v_key = self::_author_key(&[v_author.clone()])?;
        v_words = V::list(vec![v_key.clone()]);
        v_also = rt::get(&rt::g(n::G_AUTHOR_ALSO), &v_key)?;
        if rt::truthy(&v_also) {
            let _ = rt::method(&v_words, "append", &[v_also.clone()], &[])?;
        }
        'l34: for x33 in rt::iter(&v_words)? {
            v_word = x33;
            if (rt::truthy(&v_title) && rt::contains(&v_title, &v_word)?) {
                continue 'l34;
            }
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 14 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 15 /* (?![a-z0-9]) */))?, v_clean.clone()], &[])?) {
                return Ok(v_author.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__author_in: rt::Sig = rt::Sig { name: "_author_in", params: &["clean", "title"], positional: 2, vararg: false, kwarg: false };

/// "pride and prejudice" as a title someone would write: Pride and Prejudice.
pub fn _display(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    if rt::contains(&rt::g(n::G_TITLE_AS), &v_text)? {
        return Ok(rt::index(&rt::g(n::G_TITLE_AS), &v_text)?);
    }
    v_words = rt::split(&v_text)?;
    v_out = V::list(vec![rt::add(&rt::method(&rt::slice(&rt::index(&v_words, &V::Int(0))?, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&rt::index(&v_words, &V::Int(0))?, &V::Int(1), &V::None, &V::None)?)?]);
    'l36: for x35 in rt::iter(&rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?)? {
        v_word = x35;
        let _ = rt::method(&v_out, "append", &[if rt::contains(&rt::g(n::G_TITLE_SMALL), &v_word)? { v_word.clone() } else { rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)? }], &[])?;
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_out.clone()], &[])?);
}
static SIG__display: rt::Sig = rt::Sig { name: "_display", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// "J.K. Rowling" without the full stops, which are read back as letters otherwise.
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&v_text, "replace", &[rt::k(K + 16 /* . */).clone(), rt::k(K + 2 /*  */).clone()], &[])?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _list_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_items = a[0].clone();
    v_items = rt::b(B::list, &[v_items.clone()], &[])?;
    if rt::eq(&V::int(rt::len(&v_items)?), &V::Int(1)) {
        return Ok(rt::index(&v_items, &V::Int(0))?);
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 17 /* ,  */), "join", &[rt::slice(&v_items, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 18 /*  and  */))?, &rt::index(&v_items, &V::Int(-1))?)?);
}
static SIG__list_words: rt::Sig = rt::Sig { name: "_list_words", params: &["items"], positional: 1, vararg: false, kwarg: false };

/// Who wrote a book, whether a name is right, or what else an author wrote.
///
/// Every answer is a lookup in BOOK_AUTHORS: a title names its author, an author names
/// their titles, and a title with a wrong author is corrected. Without a title or an
/// author in the table there is nothing to say, and the line falls through to the pick.
pub fn _who_wrote(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_spelling = V::Undef;
    let mut v_standard = V::Undef;
    let mut v_found = V::Undef;
    let mut v_named = V::Undef;
    let mut v_title = V::Undef;
    let mut v_author = V::Undef;
    let mut v_others = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_titles = V::Undef;
    let mut v_said = V::Undef;
    let mut v_more = V::Undef;
    v_clean = rt::method(&{ let o37 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o37) { o37 } else { rt::k(K + 2 /*  */).clone() } }, "replace", &[rt::k(K + 19 /*  &  */).clone(), rt::k(K + 18 /*  and  */).clone()], &[])?;
    'l39: for x38 in rt::iter(&rt::method(&rt::g(n::G_TITLE_SPELLING), "items", &[], &[])?)? {
        let w40 = x38;
        let u40 = rt::unpack(&w40, 2)?;
        v_spelling = u40[0].clone();
        v_standard = u40[1].clone();
        v_clean = rt::method(&v_clean, "replace", &[v_spelling.clone(), v_standard.clone()], &[])?;
    }
    v_found = self::_title_in(&[v_clean.clone()])?;
    v_named = self::_author_in(&[v_clean.clone(), if rt::truthy(&v_found) { rt::index(&v_found, &V::Int(0))? } else { V::None }])?;
    if rt::truthy(&v_found) {
        let w41 = v_found.clone();
        let u41 = rt::unpack(&w41, 2)?;
        v_title = u41[0].clone();
        v_author = u41[1].clone();
        v_others = V::list({ let mut l42: Vec<V> = Vec::new();
        for x43 in rt::iter(&self::_titles_of(&[v_author.clone()])?)? {
        let v_t = x43;
        if !(!rt::eq(&v_t, &v_title) && !rt::contains(&v_t, &v_title)? && !rt::truthy(&rt::method(&v_t, "startswith", &[v_title.clone()], &[])?) && !rt::truthy(&rt::method(&v_title, "startswith", &[v_t.clone()], &[])?)) { continue; }
        l42.push(v_t.clone());
        }
l42 });
        v_rest = if rt::truthy(&v_others) { { let mut s44 = String::new(); s44.push_str(" Other books by "); rt::push_str(&mut s44, &self::_said(&[v_author.clone()])?); s44.push_str(": "); rt::push_str(&mut s44, &self::_list_words(&[rt::generator({ let mut l45: Vec<V> = Vec::new();
        for x46 in rt::iter(&rt::slice(&v_others, &V::None, &V::Int(3), &V::None)?)? {
        let v_t = x46;
        l45.push(self::_display(&[v_t.clone()])?);
        }
l45 })])?); s44.push_str("."); V::from(s44) } } else { rt::k(K + 2 /*  */).clone() };
        if (rt::truthy(&v_named) && !rt::eq(&v_named, &v_author)) {
            return Ok({ let mut s47 = String::new(); s47.push_str("Not quite - "); rt::push_str(&mut s47, &self::_display(&[v_title.clone()])?); s47.push_str(" is by "); rt::push_str(&mut s47, &self::_said(&[v_author.clone()])?); s47.push_str(", not "); rt::push_str(&mut s47, &self::_said(&[v_named.clone()])?); s47.push_str("."); rt::push_str(&mut s47, &v_rest); V::from(s47) });
        }
        if rt::truthy(&v_named) {
            return Ok({ let mut s48 = String::new(); s48.push_str("Yes - "); rt::push_str(&mut s48, &self::_display(&[v_title.clone()])?); s48.push_str(" is by "); rt::push_str(&mut s48, &self::_said(&[v_author.clone()])?); s48.push_str("."); rt::push_str(&mut s48, &v_rest); V::from(s48) });
        }
        return Ok({ let mut s49 = String::new(); rt::push_str(&mut s49, &self::_display(&[v_title.clone()])?); s49.push_str(" is by "); rt::push_str(&mut s49, &self::_said(&[v_author.clone()])?); s49.push_str("."); rt::push_str(&mut s49, &v_rest); V::from(s49) });
    }
    if !rt::truthy(&v_named) {
        return Ok(V::None);
    }
    v_titles = self::_titles_of(&[v_named.clone()])?;
    if !rt::truthy(&v_titles) {
        return Ok(V::None);
    }
    v_said = self::_list_words(&[rt::generator({ let mut l50: Vec<V> = Vec::new();
    for x51 in rt::iter(&rt::slice(&v_titles, &V::None, &V::Int(5), &V::None)?)? {
    let v_t = x51;
    l50.push(self::_display(&[v_t.clone()])?);
    }
l50 })])?;
    v_more = if rt::le(&V::int(rt::len(&v_titles)?), &V::Int(5))? { rt::k(K + 2 /*  */).clone() } else { rt::k(K + 20 /* , among others */).clone() };
    return Ok({ let mut s52 = String::new(); rt::push_str(&mut s52, &self::_said(&[v_named.clone()])?); s52.push_str(" wrote "); rt::push_str(&mut s52, &v_said); rt::push_str(&mut s52, &v_more); s52.push_str("."); V::from(s52) });
}
static SIG__who_wrote: rt::Sig = rt::Sig { name: "_who_wrote", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The longest title of the table the line names, or "" for a line naming none of ours.
pub fn _book_title_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_title = V::Undef;
    let mut v__reply = V::Undef;
    v_best = rt::k(K + 2 /*  */).clone();
    'l54: for x53 in rt::iter(&rt::g(n::G_BOOK_MATCHES))? {
        let w55 = x53;
        let u55 = rt::unpack(&w55, 2)?;
        v_title = u55[0].clone();
        v__reply = u55[1].clone();
        if (rt::gt(&V::int(rt::len(&v_title)?), &V::int(rt::len(&v_best)?))? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 14 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_title.clone()], &[])?)?, rt::k(K + 15 /* (?![a-z0-9]) */))?, v_text.clone()], &[])?)) {
            v_best = v_title.clone();
        }
    }
    return Ok(v_best.clone());
}
static SIG__book_title_named: rt::Sig = rt::Sig { name: "_book_title_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The book that follows the one the line names, or an honest question about that one.
///
/// The same dozen titles are named over and over, so they have a pick prepared. One nobody here
/// knows is answered honestly where the line reaches this row at all: a made-up match is worse
/// than asking, and asking what they liked about it is the step that gets to a book that fits.
pub fn _book_like(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    let mut v_scan = V::Undef;
    let mut v_title = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    v_text = rt::lower(&{ let o57 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o57) { o57 } else { { let o56 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o56) { o56 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    v_named = self::_book_title_named(&[v_text.clone()])?;
    v_scan = if rt::truthy(&v_named) { rt::method(&v_text, "replace", &[v_named.clone(), rt::k(K + 0 /*   */).clone()], &[])? } else { v_text.clone() };
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 22).clone(), v_scan.clone()], &[])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l59: for x58 in rt::iter(&rt::g(n::G_BOOK_MATCHES))? {
        let w60 = x58;
        let u60 = rt::unpack(&w60, 2)?;
        v_title = u60[0].clone();
        v_reply = u60[1].clone();
        if rt::eq(&v_title, &v_named) {
            return Ok(v_reply.clone());
        }
    }
    v_found = rt::method(&rt::g(n::G_LIKE_A_NAMED_BOOK), "search", &[v_text.clone()], &[])?;
    v_said = rt::k(K + 2 /*  */).clone();
    if rt::truthy(&v_found) {
        v_said = rt::method(&{ let o62 = rt::method(&v_found, "group", &[V::Int(1)], &[])?; if rt::truthy(&o62) { o62 } else { { let o61 = rt::method(&v_found, "group", &[V::Int(2)], &[])?; if rt::truthy(&o61) { o61 } else { rt::k(K + 2 /*  */).clone() } } } }, "strip", &[rt::k(K + 23 /*  .?! */).clone()], &[])?;
        v_said = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 24 /* \\b(?:but|that|which|without|and|because)\\b */).clone(), v_said.clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 23 /*  .?! */).clone()], &[])?;
    }
    if rt::truthy(&v_said) {
        return Ok(rt::rem(rt::k(K + 25), &rt::method(&v_said, "title", &[], &[])?)?);
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__book_like: rt::Sig = rt::Sig { name: "_book_like", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The child's age the line gives, or None.
pub fn _age_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_shape = V::Undef;
    let mut v_found = V::Undef;
    let mut v_years = V::Undef;
    'l64: for x63 in rt::iter(&rt::g(n::G__AGE_SHAPES))? {
        v_shape = x63;
        v_found = rt::b(B::re_search, &[v_shape.clone(), v_line.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_years = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
            if { let c65_0 = V::Int(1); let c65_1 = v_years.clone(); rt::le(&c65_0, &c65_1)? && { let c65_2 = V::Int(16); rt::le(&c65_1, &c65_2)? } } {
                return Ok(v_years.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__age_in: rt::Sig = rt::Sig { name: "_age_in", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The party games for a child, or "" when the line names no child and no age.
pub fn _party_games_for_kids(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_years = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::lower(&{ let o67 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o67) { o67 } else { { let o66 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o66) { o66 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    if !{ let mut r68 = false;
    'g68: for x69 in rt::iter(&rt::g(n::G_CHILD_WORDS))? {
    let v_word = x69;
    if rt::contains(&v_line, &v_word)? { r68 = true; break 'g68; }
    }
r68 } {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::contains(&v_line, rt::k(K + 26 /* adult */))? || rt::contains(&v_line, rt::k(K + 27 /* grown up */))? || rt::contains(&v_line, rt::k(K + 28 /* grown-up */))?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_years = self::_age_in(&[v_line.clone()])?;
    if rt::is_none(&v_years) {
        if { let mut r70 = false;
        'g70: for x71 in rt::iter(rt::k(K + 29))? {
        let v_word = x71;
        if rt::contains(&v_line, &v_word)? { r70 = true; break 'g70; }
        }
r70 } {
            v_years = V::Int(2);
        } else {
            v_said = rt::g(n::G__PARTY_ANY);
            return Ok(if rt::contains(&v_line, rt::k(K + 30 /* indoor */))? { self::_indoors(&[v_said.clone(), v_line.clone()])? } else { v_said.clone() });
        }
    }
    if rt::le(&v_years, &V::Int(4))? {
        v_said = rt::g(n::G__PARTY_TINY);
    } else {
        if rt::le(&v_years, &V::Int(7))? {
            v_said = rt::g(n::G__PARTY_MIDDLE);
        } else {
            v_said = rt::g(n::G__PARTY_OLDER);
        }
    }
    return Ok(self::_indoors(&[v_said.clone(), v_line.clone()])?);
}
static SIG__party_games_for_kids: rt::Sig = rt::Sig { name: "_party_games_for_kids", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// An indoor party is not a treasure hunt round the garden.
pub fn _indoors(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_line = a[1].clone();
    if (rt::contains(&v_line, rt::k(K + 30 /* indoor */))? || rt::contains(&v_line, rt::k(K + 31 /* indoors */))? || rt::contains(&v_line, rt::k(K + 32 /* inside */))? || rt::contains(&v_line, rt::k(K + 33 /* flat */))?) {
        return Ok(rt::method(&v_said, "replace", &[rt::k(K + 34 /* round the garden */).clone(), rt::k(K + 35 /* round the house */).clone()], &[])?);
    }
    return Ok(v_said.clone());
}
static SIG__indoors: rt::Sig = rt::Sig { name: "_indoors", params: &["said", "line"], positional: 2, vararg: false, kwarg: false };

/// A pick for the moment the line names: a long drive, cooking, a run.
pub fn _listen_when(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::lower(&{ let o73 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o73) { o73 } else { { let o72 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o72) { o72 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    if (rt::contains(&v_line, rt::k(K + 36 /* podcast */))? || rt::contains(&v_line, rt::k(K + 37 /* podcasts */))?) {
        v_said = rt::rem(rt::k(K + 3 /*  %s  */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_line)?], &[])?)?;
        if (rt::contains(&v_said, rt::k(K + 38 /*  about  */))? || rt::contains(&v_said, rt::k(K + 39 /*  on  */))?) {
            return Ok(V::None);
        }
    }
    if { let mut r74 = false;
    'g74: for x75 in rt::iter(rt::k(K + 40))? {
    let v_word = x75;
    if rt::contains(&v_line, &v_word)? { r74 = true; break 'g74; }
    }
r74 } {
        return Ok(rt::k(K + 41).clone());
    }
    if { let mut r76 = false;
    'g76: for x77 in rt::iter(rt::k(K + 42))? {
    let v_word = x77;
    if rt::contains(&v_line, &v_word)? { r76 = true; break 'g76; }
    }
r76 } {
        return Ok(rt::k(K + 43).clone());
    }
    if ({ let mut r78 = false;
    'g78: for x79 in rt::iter(rt::k(K + 44))? {
    let v_word = x79;
    if rt::contains(&v_line, &v_word)? { r78 = true; break 'g78; }
    }
r78 } && !rt::contains(&v_line, rt::k(K + 45 /* first dance */))?) {
        return Ok(rt::k(K + 46).clone());
    }
    if { let mut r80 = false;
    'g80: for x81 in rt::iter(rt::k(K + 47))? {
    let v_word = x81;
    if rt::contains(&v_line, &v_word)? { r80 = true; break 'g80; }
    }
r80 } {
        return Ok(rt::k(K + 48).clone());
    }
    if rt::contains(&v_line, rt::k(K + 45 /* first dance */))? {
        return Ok(rt::k(K + 49).clone());
    }
    if { let mut r82 = false;
    'g82: for x83 in rt::iter(rt::k(K + 50))? {
    let v_word = x83;
    if rt::contains(&v_line, &v_word)? { r82 = true; break 'g82; }
    }
r82 } {
        return Ok(rt::k(K + 51).clone());
    }
    if ((rt::contains(&v_line, rt::k(K + 52 /* wedding */))? || rt::contains(&v_line, rt::k(K + 53 /* marrying */))?) && { let mut r84 = false;
    'g84: for x85 in rt::iter(rt::k(K + 54))? {
    let v_word = x85;
    if rt::contains(&v_line, &v_word)? { r84 = true; break 'g84; }
    }
r84 }) {
        return Ok(rt::k(K + 55).clone());
    }
    if { let mut r86 = false;
    'g86: for x87 in rt::iter(rt::k(K + 56))? {
    let v_word = x87;
    if rt::contains(&v_line, &v_word)? { r86 = true; break 'g86; }
    }
r86 } {
        return Ok(rt::k(K + 55).clone());
    }
    if { let mut r88 = false;
    'g88: for x89 in rt::iter(rt::k(K + 57))? {
    let v_word = x89;
    if rt::contains(&v_line, &v_word)? { r88 = true; break 'g88; }
    }
r88 } {
        return Ok(rt::k(K + 58).clone());
    }
    if { let mut r90 = false;
    'g90: for x91 in rt::iter(rt::k(K + 59))? {
    let v_word = x91;
    if rt::contains(&v_line, &v_word)? { r90 = true; break 'g90; }
    }
r90 } {
        return Ok(rt::k(K + 60).clone());
    }
    if (!rt::contains(&v_line, rt::k(K + 36 /* podcast */))? && { let mut r92 = false;
    'g92: for x93 in rt::iter(rt::k(K + 61))? {
    let v_word = x93;
    if rt::contains(&v_line, &v_word)? { r92 = true; break 'g92; }
    }
r92 }) {
        return Ok(rt::k(K + 62).clone());
    }
    if { let mut r94 = false;
    'g94: for x95 in rt::iter(rt::k(K + 63))? {
    let v_word = x95;
    if rt::contains(&v_line, &v_word)? { r94 = true; break 'g94; }
    }
r94 } {
        return Ok(rt::k(K + 64).clone());
    }
    if { let mut r96 = false;
    'g96: for x97 in rt::iter(rt::k(K + 65))? {
    let v_word = x97;
    if rt::contains(&v_line, &v_word)? { r96 = true; break 'g96; }
    }
r96 } {
        return Ok(rt::k(K + 66).clone());
    }
    if { let mut r98 = false;
    'g98: for x99 in rt::iter(rt::k(K + 67))? {
    let v_word = x99;
    if rt::contains(&v_line, &v_word)? { r98 = true; break 'g98; }
    }
r98 } {
        return Ok(rt::k(K + 68).clone());
    }
    return Ok(rt::k(K + 69).clone());
}
static SIG__listen_when: rt::Sig = rt::Sig { name: "_listen_when", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A funny film, child-shaped only when a child is actually in the line.
pub fn _family_film(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_years = V::Undef;
    v_clean = { let o100 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o100) { o100 } else { rt::k(K + 2 /*  */).clone() } };
    v_said = rt::join(rt::k(K + 0 /*   */), { let mut l101: Vec<V> = Vec::new();
    for x102 in rt::iter(rt::k(K + 70))? {
    let v_key = x102;
    l101.push(rt::str(&{ let o103 = rt::get(&{ let o105 = v_understood.clone(); if rt::truthy(&o105) { o105 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o103) { o103 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l101 })?;
    if !{ let mut r106 = false;
    'g106: for x107 in rt::iter(&rt::add(&rt::g(n::G_CHILD), rt::k(K + 71))?)? {
    let v_word = x107;
    if rt::contains(&v_said, &v_word)? { r106 = true; break 'g106; }
    }
r106 } {
        return Ok(self::_films_within(&[rt::k(K + 72).clone(), v_said.clone()])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 73).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 74).clone());
    }
    v_ages = V::list({ let mut l108: Vec<V> = Vec::new();
    for x109 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 75).clone(), v_clean.clone()], &[])?)? {
    let u110 = rt::unpack(&x109, 3)?;
    let v_a = u110[0].clone();
    let v_b = u110[1].clone();
    let v_c = u110[2].clone();
    l108.push(rt::b(B::int, &[{ let o112 = v_a.clone(); if rt::truthy(&o112) { o112 } else { { let o111 = v_b.clone(); if rt::truthy(&o111) { o111 } else { v_c.clone() } } } }], &[])?);
    }
l108 });
    v_ages = rt::b(B::sorted, &[V::set({ let mut t113 = rt::Set::default();
    for x114 in rt::iter(&v_ages)? {
    let v_n = x114;
    if !{ let c115_0 = V::Int(1); let c115_1 = v_n.clone(); rt::le(&c115_0, &c115_1)? && { let c115_2 = V::Int(16); rt::le(&c115_1, &c115_2)? } } { continue; }
    let y113 = v_n.clone();
    rt::set_put(&mut t113, y113)?;
    }
t113 })], &[])?;
    if rt::truthy(&v_ages) {
        v_years = rt::index(&v_ages, &V::Int(0))?;
        if rt::le(&v_years, &V::Int(4))? {
            return Ok(rt::k(K + 76).clone());
        }
        if rt::le(&v_years, &V::Int(7))? {
            return Ok(rt::k(K + 77).clone());
        }
    }
    return Ok(rt::k(K + 78).clone());
}
static SIG__family_film: rt::Sig = rt::Sig { name: "_family_film", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The gentle list, or the lighter shelf when that is the answer the chat already has.
///
/// "what else is good" after this answer is somebody who wants another shelf, not the same one
/// read out again: the composer catches the repeat and answers with a shrug, which is the one
/// reply that ignores the question. The lighter table is a different list of titles, so it is a
/// real second answer.
pub fn _the_gentle_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_other = V::Undef;
    v_last = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 79 /* last_answer */))? } else { V::None };
    v_said = if rt::isa(&v_last, &[B::dict]) { rt::str(&{ let o116 = rt::get(&{ let o118 = v_last.clone(); if rt::truthy(&o118) { o118 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 80 /* reply */))?; if rt::truthy(&o116) { o116 } else { rt::k(K + 2 /*  */).clone() } }) } else { rt::k(K + 2 /*  */).clone() };
    if (rt::truthy(&v_said) && rt::eq(&self::_plain_words(&[v_said.clone()])?, &self::_plain_words(&[rt::g(n::G_GENTLE_LIST)])?)) {
        if !rt::contains(rt::k(K + 81), &self::_pick_kind(&[rt::method(rt::k(K + 0 /*   */), "join", &[self::_own_texts(&[v_understood.clone()])?], &[])?])?)? {
            return Ok(rt::g(n::G_GENTLE_LIST));
        }
        v_other = { let o119 = rt::get(&rt::g(n::G_FILM_MOODS), rt::k(K + 82 /* funny */))?; if rt::truthy(&o119) { o119 } else { rt::k(K + 2 /*  */).clone() } };
        if (rt::truthy(&v_other) && !rt::eq(&self::_plain_words(&[v_other.clone()])?, &self::_plain_words(&[rt::g(n::G_GENTLE_LIST)])?)) {
            return Ok(v_other.clone());
        }
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_GENTLE_LIST));
}
static SIG__the_gentle_list: rt::Sig = rt::Sig { name: "_the_gentle_list", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether a recent turn named one of `names` only to turn it down.
///
/// A follow-up does not keep the words it was written in. "i dont want to watch a musical" then
/// "what else" reaches a row as "what else what else watch musical", so no refusal is left beside
/// the word and a reader that only looks at the line has to guess: the musical shelf answered a
/// person who had just said no to musicals with three of them. The turns themselves are kept, so
/// the refusal is read there.
///
/// The newest turn that names the thing decides: a chat that turned musicals down and then asked
/// about one positively is asking about it.
pub fn _the_chat_turned_down(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_after = a[2].clone();
    let mut v_topics = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_text = V::Undef;
    v_topics = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 83 /* topics */))? } else { V::None };
    if !rt::isa(&v_topics, &[B::list]) {
        return Ok(V::Bool(false));
    }
    v_names = rt::b(B::frozenset, &[v_names.clone()], &[])?;
    'l121: for x120 in rt::iter(&rt::b(B::reversed, &[v_topics.clone()], &[])?)? {
        v_topic = x120;
        v_text = if rt::isa(&v_topic, &[B::dict]) { rt::str(&{ let o122 = rt::get(&v_topic, rt::k(K + 7 /* text */))?; if rt::truthy(&o122) { o122 } else { rt::k(K + 2 /*  */).clone() } }) } else { rt::k(K + 2 /*  */).clone() };
        if !rt::truthy(&v_text) {
            continue 'l121;
        }
        if !rt::meets(&v_names, &rt::b(B::frozenset, &[rt::split(&self::_plain_words(&[v_text.clone()])?)?], &[])?)? {
            continue 'l121;
        }
        return Ok(self::_a_word_is_turned_down(&[v_text.clone(), v_names.clone(), v_after.clone()])?);
    }
    return Ok(V::Bool(false));
}
static SIG__the_chat_turned_down: rt::Sig = rt::Sig { name: "_the_chat_turned_down", params: &["names", "memory", "after"], positional: 3, vararg: false, kwarg: false };

/// Whether a recent turn turned a mood down, newest first.
///
/// The other end of `_the_mood_the_chat_holds`: "i dont want a scary film" then "anything a bit
/// lighter" has no mood in its own words, and the mood it wants is the one at the far end of the
/// one that was refused. Without this the follow-up got the scare list, and once the scare list
/// stopped being read off the glued line it got a shrug instead.
pub fn _the_mood_the_chat_turned_down(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_topics = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_text = V::Undef;
    let mut v_got = V::Undef;
    v_topics = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 83 /* topics */))? } else { V::None };
    if !rt::isa(&v_topics, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l124: for x123 in rt::iter(&rt::b(B::reversed, &[v_topics.clone()], &[])?)? {
        v_topic = x123;
        v_text = if rt::isa(&v_topic, &[B::dict]) { rt::str(&{ let o125 = rt::get(&v_topic, rt::k(K + 7 /* text */))?; if rt::truthy(&o125) { o125 } else { rt::k(K + 2 /*  */).clone() } }) } else { rt::k(K + 2 /*  */).clone() };
        if !rt::truthy(&v_text) {
            continue 'l124;
        }
        v_got = self::_mood_of(&[v_text.clone()])?;
        if rt::truthy(&v_got) {
            return Ok(V::Bool(rt::truthy(&rt::index(&v_got, &V::Int(1))?)));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_mood_the_chat_turned_down: rt::Sig = rt::Sig { name: "_the_mood_the_chat_turned_down", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The mood a recent turn named, or None.
///
/// "any films for the flight" comes after "something funny rather than crime", and the mood is
/// still the best clue there is about what to offer: the list it gets should be the funny one,
/// not the general one. Only what the person said is looked at, newest first, and a mood they
/// turned down does not count as one they want.
pub fn _the_mood_the_chat_holds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_topics = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_text = V::Undef;
    let mut v_got = V::Undef;
    v_topics = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 83 /* topics */))? } else { V::None };
    if !rt::isa(&v_topics, &[B::list]) {
        return Ok(V::None);
    }
    'l127: for x126 in rt::iter(&rt::b(B::reversed, &[v_topics.clone()], &[])?)? {
        v_topic = x126;
        v_text = if rt::isa(&v_topic, &[B::dict]) { rt::str(&{ let o128 = rt::get(&v_topic, rt::k(K + 7 /* text */))?; if rt::truthy(&o128) { o128 } else { rt::k(K + 2 /*  */).clone() } }) } else { rt::k(K + 2 /*  */).clone() };
        if !rt::truthy(&v_text) {
            continue 'l127;
        }
        v_got = self::_mood_of(&[v_text.clone()])?;
        if (rt::truthy(&v_got) && !rt::truthy(&rt::index(&v_got, &V::Int(1))?)) {
            return Ok(rt::index(&v_got, &V::Int(0))?);
        }
    }
    return Ok(V::None);
}
static SIG__the_mood_the_chat_holds: rt::Sig = rt::Sig { name: "_the_mood_the_chat_holds", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A pick that follows the named film, or an honest question when it is not one we know.
pub fn _film_like(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_texts = V::Undef;
    let mut v_held = V::Undef;
    let mut v_picks = V::Undef;
    let mut v_text = V::Undef;
    let mut v_pick = V::Undef;
    let mut v_named = V::Undef;
    let mut v_title = V::Undef;
    let mut v_own = V::Undef;
    v_texts = V::list({ let mut l129: Vec<V> = Vec::new();
    for x130 in rt::iter(&V::tuple(vec![{ let o131 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o131) { o131 } else { rt::k(K + 2 /*  */).clone() } }, { let o132 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o132) { o132 } else { rt::k(K + 2 /*  */).clone() } }]))? {
    let v_one = x130;
    if !rt::truthy(&v_one) { continue; }
    l129.push(rt::lower(&v_one)?);
    }
l129 });
    if !rt::truthy(&self::_the_liked_thing_is_asked_about(&[v_understood.clone()])?) {
        v_held = self::_the_mood_the_chat_holds(&[v_memory.clone()])?;
        if rt::truthy(&v_held) {
            v_picks = rt::get(&rt::g(n::G_FILM_MOODS), &v_held)?;
            if rt::truthy(&v_picks) {
                return Ok(self::_films_within(&[v_picks.clone(), rt::str(&{ let o133 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o133) { o133 } else { rt::k(K + 2 /*  */).clone() } })])?);
            }
        }
        return Ok(rt::g(n::G_EASY_FILM_LIST));
    }
    'l135: for x134 in rt::iter(&v_texts)? {
        v_text = x134;
        v_pick = self::_table_pick(&[v_text.clone()])?;
        if rt::truthy(&v_pick) {
            return Ok(v_pick.clone());
        }
    }
    'l137: for x136 in rt::iter(&v_texts)? {
        v_text = x136;
        v_named = rt::b(B::re_search, &[rt::k(K + 84).clone(), v_text.clone()], &[])?;
        if rt::truthy(&v_named) {
            v_title = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 85).clone(), rt::method(&v_named, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 23 /*  .?! */).clone()], &[])?;
            if rt::truthy(&v_title) {
                return Ok(rt::rem(rt::k(K + 86), &rt::method(&v_title, "title", &[], &[])?)?);
            }
        }
    }
    v_own = rt::lower(&rt::str(&{ let o141 = rt::get(&{ let o143 = v_understood.clone(); if rt::truthy(&o143) { o143 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o141) { o141 } else { { let o138 = rt::get(&{ let o140 = v_understood.clone(); if rt::truthy(&o140) { o140 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o138) { o138 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    if !(rt::truthy(&rt::method(&rt::g(n::G__ASKS_FOR_A_FILM), "search", &[v_own.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 87 /* \\b(?:films?|movies?)\\b */).clone(), v_own.clone()], &[])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::k(K + 88).clone());
}
static SIG__film_like: rt::Sig = rt::Sig { name: "_film_like", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line names one of `names` only to turn it down.
///
/// The same reading answers every "not that" in this module. The word is found first, then a
/// refusal in the four words before it, or one of the phrases in `after` in the eight words
/// following. *"i fancy a film but not a scary one"* and *"scary films are not for me"* both
/// name the scare only to leave it out, and *"i dont want a musical"* names the musical.
pub fn _a_word_is_turned_down(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_after = a[2].clone();
    let mut v_plain = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    let mut v_cut = V::Undef;
    v_names = rt::b(B::frozenset, &[v_names.clone()], &[])?;
    if (!rt::truthy(&v_names) || !rt::isa(&v_text, &[B::str]) || !rt::truthy(&v_text)) {
        return Ok(V::Bool(false));
    }
    v_plain = rt::method(&rt::g(n::G_NOT_A_TURN_DOWN), "sub", &[rt::k(K + 0 /*   */).clone(), self::_plain_words(&[v_text.clone()])?], &[])?;
    'l145: for x144 in rt::iter(&rt::g(n::G_TURNED_DOWN_WANT))? {
        v_phrase = x144;
        v_plain = rt::method(&v_plain, "replace", &[v_phrase.clone(), rt::k(K + 89 /*  not  */).clone()], &[])?;
    }
    v_words = rt::split(&v_plain)?;
    'l147: for x146 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w148 = x146;
        let u148 = rt::unpack(&w148, 2)?;
        v_at = u148[0].clone();
        v_word = u148[1].clone();
        if (!rt::contains(&v_names, &v_word)? && !rt::contains(&v_names, &rt::method(&v_word, "rstrip", &[rt::k(K + 90 /* s */).clone()], &[])?)?) {
            continue 'l147;
        }
        v_before = rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(8))?], &[])?, &v_at, &V::None)?;
        'l150: for x149 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_before)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
            v_cut = x149;
            if rt::contains(&rt::g(n::G_TURNS_BACK), &rt::index(&v_before, &v_cut)?)? {
                v_before = rt::slice(&v_before, &rt::add(&v_cut, &V::Int(1))?, &V::None, &V::None)?;
                break 'l150;
            }
        }
        if { let mut r151 = false;
        'g151: for x152 in rt::iter(&v_before)? {
        let v_one = x152;
        if (rt::contains(&rt::g(n::G_NEGATORS), &v_one)? || rt::contains(&rt::g(n::G_SCARE_TURNED_DOWN), &v_one)?) { r151 = true; break 'g151; }
        }
r151 } {
            return Ok(V::Bool(true));
        }
        if (!rt::is_none(&v_after) && rt::truthy(&rt::method(&v_after, "search", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &rt::add(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(9))?, &V::None)?], &[])?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_word_is_turned_down: rt::Sig = rt::Sig { name: "_a_word_is_turned_down", params: &["text", "names", "after"], positional: 3, vararg: false, kwarg: false };

/// The line's own words, without the context a follow-up carries.
///
/// A follow-up reaches the tables with the turn before it glued on the end of `clean`:
/// *"he has never done anything to it"* arrives as "he has never done anything to it dog scared",
/// and a refusal read off that is a refusal of the turn before, not of this one. `text` and
/// `norm_text` are the line itself.
pub fn _own_texts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_texts = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    v_understood = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::get(&v_understood, rt::k(K + 7 /* text */))?;
    if (rt::isa(&v_text, &[B::str]) && rt::truthy(&rt::strip(&v_text)?)) {
        return Ok(V::list(vec![v_text.clone()]));
    }
    v_texts = V::list(vec![]);
    'l155: for x154 in rt::iter(rt::k(K + 91))? {
        v_key = x154;
        v_value = rt::get(&v_understood, &v_key)?;
        if (rt::isa(&v_value, &[B::str]) && rt::truthy(&v_value) && !rt::contains(&v_texts, &v_value)?) {
            let _ = rt::method(&v_texts, "append", &[v_value.clone()], &[])?;
        }
    }
    return Ok(v_texts.clone());
}
static SIG__own_texts: rt::Sig = rt::Sig { name: "_own_texts", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a scare only to turn one down.
///
/// *"i fancy a film but not a scary one"* and *"scary films are not for me"* are both asks for a
/// film; the scare word in them is the thing to leave out, not the thing to fetch.
pub fn _the_scare_is_refused(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    'l157: for x156 in rt::iter(&self::_own_texts(&[v_understood.clone()])?)? {
        v_text = x156;
        if rt::truthy(&self::_a_word_is_turned_down(&[v_text.clone(), rt::g(n::G_SCARE_WORDS), rt::g(n::G_SCARE_REFUSED_AFTER)])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_scare_is_refused: rt::Sig = rt::Sig { name: "_the_scare_is_refused", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The guard on the gentle list: the line has to name a medium, or turn a scare down itself.
pub fn _a_film_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_plain = V::Undef;
    'l159: for x158 in rt::iter(&self::_own_texts(&[v_understood.clone()])?)? {
        v_text = x158;
        v_plain = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_plain_words(&[v_text.clone()])?)?, rt::k(K + 0 /*   */))?;
        if { let mut r160 = false;
        'g160: for x161 in rt::iter(&rt::g(n::G_FILM_ASK_WORDS))? {
        let v_word = x161;
        if rt::contains(&v_plain, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r160 = true; break 'g160; }
        }
r160 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(self::_the_scare_is_refused(&[v_understood.clone()])?);
}
static SIG__a_film_ask: rt::Sig = rt::Sig { name: "_a_film_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The guard on the scary picks: a line that turns a scare down is asking the other row.
pub fn _the_scare_is_wanted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::_the_scare_is_refused(&[v_understood.clone()])?)));
}
static SIG__the_scare_is_wanted: rt::Sig = rt::Sig { name: "_the_scare_is_wanted", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The longest title of the table the line names, or "" for a line that names none.
pub fn _work_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_title = V::Undef;
    v_best = rt::k(K + 2 /*  */).clone();
    'l163: for x162 in rt::iter(&rt::g(n::G_VIEWS))? {
        v_title = x162;
        if (rt::gt(&V::int(rt::len(&v_title)?), &V::int(rt::len(&v_best)?))? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 14 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_title.clone()], &[])?)?, rt::k(K + 15 /* (?![a-z0-9]) */))?, v_text.clone()], &[])?)) {
            v_best = v_title.clone();
        }
    }
    return Ok(v_best.clone());
}
static SIG__work_named: rt::Sig = rt::Sig { name: "_work_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// False for a fresh ask for a list, which is not a follow-up on the work the chat liked.
///
/// The guard keeps the good half of the row - "i loved it, what next", "she liked the one with
/// the hotel in it", a named title - and stands it down only where the line asks for the list
/// itself: a plural medium word with no like verb and no title in it.
///
/// The line as typed, not `clean`: the reading glues the word the chat is holding onto the end
/// of it, so "any films for the flight" arrives as "any films for the flight liked" and every
/// guard read off it would be a guard about the turn before.
pub fn _the_liked_thing_is_asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_own = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_own = rt::lower(&rt::str(&{ let o166 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o166) { o166 } else { { let o165 = rt::get(&v_reading, rt::k(K + 4 /* clean */))?; if rt::truthy(&o165) { o165 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__FRESH_LIST), "search", &[v_own.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 92 /* \\b(?:like|likes|liked|loves?|loved|enjoyed|similar)\\b */).clone(), v_own.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&self::_book_title_named(&[v_own.clone()])?) || rt::truthy(&self::_work_named(&[v_own.clone()])?))));
}
static SIG__the_liked_thing_is_asked_about: rt::Sig = rt::Sig { name: "_the_liked_thing_is_asked_about", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True for a line asking what suits somebody else, which is not a verdict on a work.
pub fn _about_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_AGE_ASK), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((!rt::truthy(&rt::method(&rt::g(n::G_ASKING_FIRST), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_SEEN_ALREADY), "search", &[v_text.clone()], &[])?))));
}
static SIG__about_a_person: rt::Sig = rt::Sig { name: "_about_a_person", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about going to work rather than about watching or reading.
///
/// Two works in the table have an everyday meaning as well, and one of them is a place: *The
/// Office*. A line that names a commute, a boss or a set of office days is about the job, and a
/// verdict on the series answers a question nobody asked, so this hands it back.
pub fn _a_place_not_a_work(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__THE_OFFICE_IS), "search", &[v_text.clone()], &[])?) || { let mut r167 = false;
    'g167: for x168 in rt::iter(&rt::g(n::G_A_PLACE_NOT_A_WORK))? {
    let v_phrase = x168;
    if rt::contains(&v_text, &v_phrase)? { r167 = true; break 'g167; }
    }
r167 })));
}
static SIG__a_place_not_a_work: rt::Sig = rt::Sig { name: "_a_place_not_a_work", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line puts a thing in the oven rather than asking how to take baking up.
pub fn _a_thing_is_being_baked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_hit = V::Undef;
    'l170: for x169 in rt::iter(&rt::method(&rt::g(n::G__A_THING_IS_BEING_BAKED), "finditer", &[v_text.clone()], &[])?)? {
        v_hit = x169;
        if !rt::contains(&rt::g(n::G__NOTHING_TO_BAKE), &rt::method(&v_hit, "group", &[V::Int(1)], &[])?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_thing_is_being_baked: rt::Sig = rt::Sig { name: "_a_thing_is_being_baked", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the painting in the line is a job on a thing rather than taking the hobby up.
pub fn _a_surface_is_being_painted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_padded = a[1].clone();
    if !rt::meets(&v_words, &rt::g(n::G__PAINT_VERBS))? {
        return Ok(V::Bool(false));
    }
    if (rt::meets(&v_words, &rt::g(n::G__PAINTED_SURFACES))? || rt::meets(&v_words, &rt::g(n::G__PAINTED_FAULTS))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r171 = false;
    'g171: for x172 in rt::iter(&rt::g(n::G__PAINTED_PHRASES))? {
    let v_phrase = x172;
    if rt::contains(&v_padded, &v_phrase)? { r171 = true; break 'g171; }
    }
r171 }));
}
static SIG__a_surface_is_being_painted: rt::Sig = rt::Sig { name: "_a_surface_is_being_painted", params: &["words", "padded"], positional: 2, vararg: false, kwarg: false };

/// The first practical step into the one activity the line names.
pub fn _activity_start(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_padded = V::Undef;
    let mut v_name = V::Undef;
    let mut v_real = V::Undef;
    let _ = rt::import_from(crate::knowledge::cooking::ID, "names_a_dish")?;
    if rt::truthy(&crate::knowledge::cooking::names_a_dish(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_text = rt::lower(&rt::add(&rt::add(&{ let o173 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o173) { o173 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 0 /*   */))?, &{ let o174 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o174) { o174 } else { rt::k(K + 2 /*  */).clone() } })?)?;
    if rt::truthy(&self::_a_thing_is_being_baked(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 93 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    v_padded = rt::rem(rt::k(K + 3 /*  %s  */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::b(B::re_findall, &[rt::k(K + 93 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?)?;
    if rt::truthy(&self::_a_surface_is_being_painted(&[v_words.clone(), v_padded.clone()])?) {
        return Ok(V::None);
    }
    'l176: for x175 in rt::iter(&rt::g(n::G_ACTIVITY_START))? {
        v_name = x175;
        if rt::contains(&v_padded, &rt::rem(rt::k(K + 3 /*  %s  */), &v_name)?)? {
            return Ok(rt::index(&rt::g(n::G_ACTIVITY_START), &v_name)?);
        }
    }
    'l178: for x177 in rt::iter(&rt::g(n::G_ACTIVITY_VERBS))? {
        v_name = x177;
        if rt::contains(&v_words, &v_name)? {
            if (rt::contains(&rt::g(n::G__FISH_VERBS), &v_name)? && rt::truthy(&rt::method(&rt::g(n::G__FISH_IS_DINNER), "search", &[v_text.clone()], &[])?)) {
                return Ok(V::None);
            }
            if (rt::contains(&rt::g(n::G__PAINT_VERBS), &v_name)? && rt::truthy(&self::_paints_a_thing(&[v_text.clone()])?)) {
                return Ok(V::None);
            }
            return Ok(rt::index(&rt::g(n::G_ACTIVITY_START), &rt::index(&rt::g(n::G_ACTIVITY_VERBS), &v_name)?)?);
        }
    }
    'l180: for x179 in rt::iter(&rt::method(&rt::g(n::G_ACTIVITY_OTHER_NAMES), "items", &[], &[])?)? {
        let w181 = x179;
        let u181 = rt::unpack(&w181, 2)?;
        v_name = u181[0].clone();
        v_real = u181[1].clone();
        if rt::contains(&v_padded, &rt::rem(rt::k(K + 3 /*  %s  */), &v_name)?)? {
            return Ok(rt::index(&rt::g(n::G_ACTIVITY_START), &v_real)?);
        }
    }
    return Ok(V::None);
}
static SIG__activity_start: rt::Sig = rt::Sig { name: "_activity_start", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the paint verb is being applied to a thing, names the paint in the tin, or is
/// the decorating question about a colour.
pub fn _paints_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__PAINTED_THINGS), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PAINT_AS_A_THING), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PAINT_COLOURS), "search", &[v_text.clone()], &[])?))));
}
static SIG__paints_a_thing: rt::Sig = rt::Sig { name: "_paints_a_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Is this the everyday word, and not the kind of music?
pub fn _an_ordinary_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_hit = V::Undef;
    let mut v_after = V::Undef;
    let mut v_follows = V::Undef;
    let mut v_before = V::Undef;
    if !rt::contains(&rt::g(n::G_ORDINARY_GENRES), &v_name)? {
        return Ok(V::Bool(false));
    }
    'l183: for x182 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 10 /* \\b */), &v_name)?, rt::k(K + 10 /* \\b */))?, v_text.clone()], &[])?)? {
        v_hit = x182;
        v_after = rt::split(&rt::slice(&v_text, &rt::method(&v_hit, "end", &[], &[])?, &V::None, &V::None)?)?;
        v_follows = if rt::truthy(&v_after) { rt::method(&rt::index(&v_after, &V::Int(0))?, "strip", &[rt::k(K + 94 /* ,.!?;: */).clone()], &[])? } else { rt::k(K + 2 /*  */).clone() };
        v_before = rt::split(&rt::slice(&v_text, &V::None, &rt::method(&v_hit, "start", &[], &[])?, &V::None)?)?;
        if rt::contains(&rt::g(n::G_GENRE_WORDS_AFTER), &v_follows)? {
            continue 'l183;
        }
        if (rt::truthy(&v_before) && rt::contains(&rt::g(n::G_GENRE_NAMES_BEFORE), &rt::method(&rt::index(&v_before, &V::Int(-1))?, "strip", &[rt::k(K + 94 /* ,.!?;: */).clone()], &[])?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::contains(rt::k(K + 95), &v_follows)? || rt::contains(&rt::g(n::G_GENRE_NOT_DESCRIBED_BY), &v_follows)?) {
            continue 'l183;
        }
        if rt::truthy(&v_follows) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__an_ordinary_word: rt::Sig = rt::Sig { name: "_an_ordinary_word", params: &["name", "text"], positional: 2, vararg: false, kwarg: false };

/// Where to start with the one kind of music the line names.
pub fn _genre_start(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_comparing = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_difference = V::Undef;
    let mut v_name = V::Undef;
    let mut v_typed = V::Undef;
    v_text = rt::lower(&rt::add(&rt::add(&{ let o184 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o184) { o184 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 0 /*   */))?, &{ let o185 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o185) { o185 } else { rt::k(K + 2 /*  */).clone() } })?)?;
    if (rt::contains(&v_text, rt::k(K + 96 /* countryside */))? || rt::contains(&v_text, rt::k(K + 97 /* village */))? || rt::contains(&v_text, rt::k(K + 98 /* walk in the country */))?) {
        return Ok(V::None);
    }
    v_comparing = V::Bool({ let mut r186 = false;
    'g186: for x187 in rt::iter(rt::k(K + 99))? {
    let v_w = x187;
    if rt::contains(&v_text, &v_w)? { r186 = true; break 'g186; }
    }
r186 });
    if rt::truthy(&v_comparing) {
        'l189: for x188 in rt::iter(&rt::g(n::G_MUSIC_PAIRS))? {
            let w190 = x188;
            let u190 = rt::unpack(&w190, 2)?;
            v_pair = u190[0].clone();
            v_difference = u190[1].clone();
            if { let mut r191 = true;
            'g191: for x192 in rt::iter(&v_pair)? {
            let v_name = x192;
            if !rt::contains(&v_text, &v_name)? { r191 = false; break 'g191; }
            }
r191 } {
                return Ok(v_difference.clone());
            }
        }
    }
    'l194: for x193 in rt::iter(rt::k(K + 100))? {
        v_name = x193;
        if (rt::contains(&rt::g(n::G_GENRE_START), &v_name)? && rt::contains(&v_text, &v_name)?) {
            v_typed = rt::lower(&{ let o196 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o196) { o196 } else { { let o195 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o195) { o195 } else { v_text.clone() } } } })?;
            if rt::truthy(&self::_an_ordinary_word(&[v_name.clone(), v_typed.clone()])?) {
                return Ok(V::None);
            }
            return Ok(rt::index(&rt::g(n::G_GENRE_START), &v_name)?);
        }
    }
    return Ok(V::None);
}
static SIG__genre_start: rt::Sig = rt::Sig { name: "_genre_start", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The rules of the one card game the line names.
pub fn _card_game(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_name = V::Undef;
    let mut v_game = V::Undef;
    v_text = rt::lower(&rt::add(&rt::add(&{ let o197 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o197) { o197 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 0 /*   */))?, &{ let o198 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o198) { o198 } else { rt::k(K + 2 /*  */).clone() } })?)?;
    'l200: for x199 in rt::iter(rt::k(K + 101))? {
        let w201 = x199;
        let u201 = rt::unpack(&w201, 2)?;
        v_name = u201[0].clone();
        v_game = u201[1].clone();
        if rt::contains(&v_text, &v_name)? {
            return Ok(rt::get(&rt::g(n::G_CARD_GAMES), &v_game)?);
        }
    }
    return Ok(V::None);
}
static SIG__card_game: rt::Sig = rt::Sig { name: "_card_game", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How to tune the instrument the line names, or what to do when it will not hold.
pub fn _in_tune(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_name = V::Undef;
    v_text = rt::lower(&rt::add(&rt::add(&{ let o202 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o202) { o202 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 0 /*   */))?, &{ let o203 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o203) { o203 } else { rt::k(K + 2 /*  */).clone() } })?)?;
    if (rt::contains(&v_text, rt::k(K + 102 /* piano */))? || rt::contains(&v_text, rt::k(K + 103 /* keyboard */))?) {
        return Ok(rt::index(&rt::g(n::G_IN_TUNE), rt::k(K + 102 /* piano */))?);
    }
    'l205: for x204 in rt::iter(rt::k(K + 104))? {
        v_name = x204;
        if rt::contains(&v_text, &v_name)? {
            if rt::contains(rt::k(K + 105), &v_name)? {
                return Ok(rt::index(&rt::g(n::G_IN_TUNE), rt::k(K + 106 /* bass */))?);
            }
            if rt::contains(rt::k(K + 107), &v_name)? {
                return Ok(rt::index(&rt::g(n::G_IN_TUNE), rt::k(K + 108 /* violin */))?);
            }
            return Ok(rt::index(&rt::g(n::G_IN_TUNE), &if rt::contains(rt::k(K + 109), &v_name)? { rt::k(K + 110 /* guitar */).clone() } else { v_name.clone() })?);
        }
    }
    return Ok(V::None);
}
static SIG__in_tune: rt::Sig = rt::Sig { name: "_in_tune", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A string that buzzes, in the order of the things a person can check at home.
pub fn _buzz(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::add(&rt::add(&{ let o206 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o206) { o206 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 0 /*   */))?, &{ let o207 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o207) { o207 } else { rt::k(K + 2 /*  */).clone() } })?)?;
    return Ok(rt::k(K + 111).clone());
}
static SIG__buzz: rt::Sig = rt::Sig { name: "_buzz", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A view on the one work the line names.
///
/// People ask this about something they are about to spend an evening on, so the answer is a
/// yes or a no with the reason, never a list of other things: "is it worth watching the wire"
/// is not "what should I watch". Only a work in the table gets here; one nobody here knows is
/// the other entry's business, and a report of something already seen wants to talk.
pub fn _worth_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_title = V::Undef;
    v_text = rt::lower(&{ let o209 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o209) { o209 } else { { let o208 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o208) { o208 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    if (rt::truthy(&self::_about_a_person(&[v_text.clone()])?) || rt::truthy(&self::_a_place_not_a_work(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    v_title = self::_work_named(&[v_text.clone()])?;
    return Ok(if rt::truthy(&v_title) { rt::index(&rt::g(n::G_VIEWS), &v_title)? } else { V::None });
}
static SIG__worth_it: rt::Sig = rt::Sig { name: "_worth_it", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// An honest line about a work the table does not know, or about one only called "it".
///
/// The table cannot hold every film and book, and inventing a verdict is worse than saying
/// which of the two this is, so the line names the work when the ask named it and always
/// offers a way to judge it. A pick of anything ("whats a good film"), a gift, tonight's
/// telly and a question about whether reading is good for you all have their own entries.
pub fn _worth_it_unnamed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    v_text = rt::lower(&{ let o211 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o211) { o211 } else { { let o210 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o210) { o210 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    if (rt::truthy(&self::_about_a_person(&[v_text.clone()])?) || rt::truthy(&self::_work_named(&[v_text.clone()])?) || rt::truthy(&self::_a_place_not_a_work(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    if { let mut r212 = false;
    'g212: for x213 in rt::iter(&rt::g(n::G_NOT_A_VERDICT))? {
    let v_word = x213;
    if rt::contains(&v_text, &v_word)? { r212 = true; break 'g212; }
    }
r212 } {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_TO_CONSULT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if !{ let mut r214 = false;
    'g214: for x215 in rt::iter(&rt::g(n::G_JUDGE_ASKS))? {
    let v_phrase = x215;
    if rt::contains(&v_text, &v_phrase)? { r214 = true; break 'g214; }
    }
r214 } {
        return Ok(V::None);
    }
    v_named = self::_named_work(&[v_text.clone()])?;
    if rt::truthy(&v_named) {
        return Ok(rt::rem(rt::k(K + 112), &v_named)?);
    }
    return Ok(rt::k(K + 113).clone());
}
static SIG__worth_it_unnamed: rt::Sig = rt::Sig { name: "_worth_it_unnamed", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The work a judging line names, as it should be written, or "".
///
/// The title sits before the ask in one shape ("is oppenheimer worth watching") and after the
/// verb in the other ("should i watch the wire"), so both are read; the words that make the
/// line an ask (worth, good, any good) and the place and time words are cut off, because
/// "is oppenheimer worth watching" would otherwise name a film called *Is Oppenheimer Worth
/// Watching*.
pub fn _named_work(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_cuts = V::Undef;
    let mut v_patterns = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_title = V::Undef;
    let mut v_cut = V::Undef;
    v_cuts = rt::k(K + 114).clone();
    v_patterns = rt::k(K + 115).clone();
    'l217: for x216 in rt::iter(&v_patterns)? {
        v_pattern = x216;
        v_found = rt::b(B::re_search, &[v_pattern.clone(), v_text.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l217;
        }
        v_title = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
        'l219: for x218 in rt::iter(&v_cuts)? {
            v_cut = x218;
            v_title = rt::index(&rt::b(B::re_split, &[rt::add(&rt::add(rt::k(K + 10 /* \\b */), &rt::b(B::re_escape, &[v_cut.clone()], &[])?)?, rt::k(K + 10 /* \\b */))?, v_title.clone()], &[])?, &V::Int(0))?;
        }
        v_title = rt::method(&v_title, "strip", &[rt::k(K + 116 /*  .?!,-\t */).clone()], &[])?;
        if (!rt::truthy(&v_title) || rt::contains(rt::k(K + 117), &v_title)?) {
            continue 'l217;
        }
        return Ok(self::_display(&[v_title.clone()])?);
    }
    Ok(V::None)
}
static SIG__named_work: rt::Sig = rt::Sig { name: "_named_work", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The pick for the title this line really names, or "" for a line that names none of ours.
///
/// Both the pick-that-follows row and the film-like row read the same table, so both ask this
/// one question: a title that is also a plain phrase has to be a work in the line as well.
pub fn _table_pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_about_a_work = V::Undef;
    let mut v_title = V::Undef;
    let mut v_reply = V::Undef;
    v_about_a_work = V::Bool(({ let mut r222 = false;
    'g222: for x223 in rt::iter(&rt::g(n::G_WORK_EVIDENCE))? {
    let v_word = x223;
    if rt::contains(&v_text, &v_word)? { r222 = true; break 'g222; }
    }
r222 } || { let mut r224 = false;
    'g224: for x225 in rt::iter(&rt::g(n::G_NEXT_EVIDENCE))? {
    let v_phrase = x225;
    if rt::contains(&v_text, &v_phrase)? { r224 = true; break 'g224; }
    }
r224 }));
    'l227: for x226 in rt::iter(&rt::g(n::G_FILM_MATCHES))? {
        let w228 = x226;
        let u228 = rt::unpack(&w228, 2)?;
        v_title = u228[0].clone();
        v_reply = u228[1].clone();
        if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 10 /* \\b */), &rt::b(B::re_escape, &[v_title.clone()], &[])?)?, rt::k(K + 10 /* \\b */))?, v_text.clone()], &[])?) {
            continue 'l227;
        }
        if rt::contains(&rt::g(n::G_PLAIN_TITLES), &v_title)? {
            if { let mut r229 = false;
            'g229: for x230 in rt::iter(&rt::index(&rt::g(n::G_PLAIN_SENSE), &v_title)?)? {
            let v_phrase = x230;
            if rt::contains(&v_text, &v_phrase)? { r229 = true; break 'g229; }
            }
r229 } {
                continue 'l227;
            }
            if !rt::truthy(&v_about_a_work) {
                continue 'l227;
            }
        }
        return Ok(v_reply.clone());
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__table_pick: rt::Sig = rt::Sig { name: "_table_pick", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The pick that follows a title the line names, or "" so a lower entry gets the turn.
pub fn _after_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::add(&rt::add(&{ let o231 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o231) { o231 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 0 /*   */))?, &{ let o232 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o232) { o232 } else { rt::k(K + 2 /*  */).clone() } })?)?;
    return Ok(self::_table_pick(&[v_text.clone()])?);
}
static SIG__after_named: rt::Sig = rt::Sig { name: "_after_named", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The phrase as whole words in the text, so "car" does not answer "carpet".
pub fn _says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_text = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 118 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 119 /* (?![a-z]) */))?, v_text.clone()], &[])?)));
}
static SIG__says: rt::Sig = rt::Sig { name: "_says", params: &["phrase", "text"], positional: 2, vararg: false, kwarg: false };

/// (the pick, True) when the line asks for a book about a subject, (None, True) when the
/// subject is one we have no pick for, and (None, False) when no subject is named.
pub fn _book_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_before = V::Undef;
    let mut v_phrase = V::Undef;
    v_match = rt::method(&rt::g(n::G__BOOK_ANCHOR), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_tail = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    } else {
        v_before = rt::method(&rt::g(n::G__BOOK_SUBJECT_BEFORE), "search", &[v_text.clone()], &[])?;
        if !rt::truthy(&v_before) {
            return Ok(rt::k(K + 120).clone());
        }
        v_tail = rt::method(&v_before, "group", &[V::Int(1)], &[])?;
    }
    'l234: for x233 in rt::iter(&rt::g(n::G__SUBJECT_BOOK_ORDER))? {
        v_phrase = x233;
        if rt::truthy(&self::_says(&[v_phrase.clone(), v_tail.clone()])?) {
            return Ok(V::tuple(vec![rt::index(&rt::g(n::G_SUBJECT_BOOKS), &rt::index(&rt::g(n::G_SUBJECT_BOOK_NAMES), &v_phrase)?)?, V::Bool(true)]));
        }
    }
    'l236: for x235 in rt::iter(&rt::g(n::G__SUBJECT_UNCOVERED_ORDER))? {
        v_phrase = x235;
        if rt::truthy(&self::_says(&[v_phrase.clone(), v_tail.clone()])?) {
            return Ok(rt::k(K + 121).clone());
        }
    }
    return Ok(rt::k(K + 120).clone());
}
static SIG__book_subject: rt::Sig = rt::Sig { name: "_book_subject", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A thriller pick that does not recommend the book the line says they just finished.
pub fn _book_thriller(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::add(&rt::add(&{ let o237 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o237) { o237 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 0 /*   */))?, &{ let o238 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o238) { o238 } else { rt::k(K + 2 /*  */).clone() } })?)?;
    if rt::contains(&v_text, rt::k(K + 122 /* thursday murder club */))? {
        return Ok(rt::k(K + 123).clone());
    }
    return Ok(rt::k(K + 124).clone());
}
static SIG__book_thriller: rt::Sig = rt::Sig { name: "_book_thriller", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The first book on the subject the line names, or None so the line is passed on.
pub fn _book_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_pick = V::Undef;
    let mut v__named = V::Undef;
    if !rt::truthy(&self::_a_genre_is_the_taste(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_text = rt::lower(&rt::add(&rt::add(&{ let o239 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o239) { o239 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 0 /*   */))?, &{ let o240 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o240) { o240 } else { rt::k(K + 2 /*  */).clone() } })?)?;
    let w241 = self::_book_subject(&[v_text.clone()])?;
    let u241 = rt::unpack(&w241, 2)?;
    v_pick = u241[0].clone();
    v__named = u241[1].clone();
    return Ok(v_pick.clone());
}
static SIG__book_about: rt::Sig = rt::Sig { name: "_book_about", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is not reserving something, for the row that answers book subjects.
pub fn _not_a_reservation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if rt::truthy(&self::_a_judged_work_named(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::the_book_is_a_reservation(&[v_understood.clone()])?)));
}
static SIG__not_a_reservation: rt::Sig = rt::Sig { name: "_not_a_reservation", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a work of the table and asks for a view on it.
///
/// "is dune a good book" names *Dune* and carries a judgement, so it is a question about that
/// book and the verdict row answers it. The subject row matched it as well - "book" plus "good"
/// - and won on its bias, so `lookup.find` handed back a row whose reply then stood down for
/// want of a subject, and the answer underneath was correct while the row that gave it was not.
/// A line that names a work *and* judges it is never a request for a book on a subject, so this
/// row stands down instead. "recommend a book about the office" carries no judgement word and
/// is not touched.
pub fn _a_judged_work_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::add(&rt::add(&{ let o242 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o242) { o242 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 0 /*   */))?, &{ let o243 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o243) { o243 } else { rt::k(K + 2 /*  */).clone() } })?)?;
    if !rt::truthy(&self::_work_named(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r244 = false;
    'g244: for x245 in rt::iter(&rt::g(n::G_JUDGE_WORDS))? {
    let v_word = x245;
    if rt::truthy(&self::_says(&[v_word.clone(), v_text.clone()])?) { r244 = true; break 'g244; }
    }
r244 }));
}
static SIG__a_judged_work_named: rt::Sig = rt::Sig { name: "_a_judged_work_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is reserving something, which is the booking rows' question.
///
/// The word "book" is a thing you read and a thing you do, and the two readings of a line are
/// searched one at a time, never joined: put end to end, the last word of one is followed by the
/// first of the other, and `the film first or the book` read as `book the film` - a reservation
/// that is not in the line at all.
pub fn the_book_is_a_reservation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    'l247: for x246 in rt::iter(&V::tuple(vec![rt::get(&v_understood, rt::k(K + 4 /* clean */))?, rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?]))? {
        v_reading = x246;
        if rt::truthy(&self::_a_reservation(&[rt::lower(&rt::str(&{ let o248 = v_reading.clone(); if rt::truthy(&o248) { o248 } else { rt::k(K + 2 /*  */).clone() } }))?])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_the_book_is_a_reservation: rt::Sig = rt::Sig { name: "the_book_is_a_reservation", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether this one reading of the line is reserving something.
pub fn _a_reservation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    if !rt::truthy(&rt::strip(&v_text)?) {
        return Ok(V::Bool(false));
    }
    if { let mut r249 = false;
    'g249: for x250 in rt::iter(&rt::g(n::G__RESERVING_PHRASES))? {
    let v_phrase = x250;
    if rt::truthy(&self::_says(&[v_phrase.clone(), v_text.clone()])?) { r249 = true; break 'g249; }
    }
r249 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__BOOK_VERB_BEFORE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    'l252: for x251 in rt::iter(&rt::method(&rt::g(n::G__BOOK_VERB_AFTER), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x251;
        v_before = rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
        if !rt::truthy(&rt::method(&rt::g(n::G__A_DETERMINER_JUST_BEFORE), "search", &[v_before.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_reservation: rt::Sig = rt::Sig { name: "_a_reservation", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether a line that says "near me" is asking what is on rather than where a place is.
pub fn _a_listings_ask_near_me(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o253 = rt::get(&{ let o255 = v_understood.clone(); if rt::truthy(&o255) { o255 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o253) { o253 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__NEAR_ME), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_IF_OPEN), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SAYS_WHAT_IS_ON), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_listings_ask_near_me: rt::Sig = rt::Sig { name: "_a_listings_ask_near_me", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A generic pick, unless the line asks about a subject or a child's reading.
pub fn _book_recommend(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_earlier = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pick = V::Undef;
    let mut v_named = V::Undef;
    let mut v_context = V::Undef;
    v_earlier = rt::join(rt::k(K + 0 /*   */), { let mut l256: Vec<V> = Vec::new();
    for x257 in rt::iter(&rt::slice(&{ let o258 = rt::get(&v_memory, rt::k(K + 125 /* turns */))?; if rt::truthy(&o258) { o258 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
    let v_turn = x257;
    l256.push(rt::str(&{ let o259 = rt::get(&v_turn, rt::k(K + 126 /* user */))?; if rt::truthy(&o259) { o259 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l256 })?;
    v_said = rt::lower(&rt::add(&rt::add(&{ let o260 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o260) { o260 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 0 /*   */))?, &{ let o261 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o261) { o261 } else { rt::k(K + 2 /*  */).clone() } })?)?;
    let w262 = self::_book_subject(&[v_said.clone()])?;
    let u262 = rt::unpack(&w262, 2)?;
    v_pick = u262[0].clone();
    v_named = u262[1].clone();
    if rt::truthy(&v_named) {
        return Ok(v_pick.clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_BOOK_I_AM_NOT_ENJOYING), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__ASKS_FOR_A_PICK), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 127).clone());
    }
    v_context = rt::lower(&rt::add(&rt::add(&{ let o263 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o263) { o263 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 0 /*   */))?, &v_earlier)?)?;
    v_named = self::_book_title_named(&[v_context.clone()])?;
    if rt::truthy(&v_named) {
        v_context = rt::method(&v_context, "replace", &[v_named.clone(), rt::k(K + 0 /*   */).clone()], &[])?;
        if !{ let mut r264 = false;
        'g264: for x265 in rt::iter(rt::k(K + 128))? {
        let v_word = x265;
        if rt::contains(&v_context, &v_word)? { r264 = true; break 'g264; }
        }
r264 } {
            return Ok(self::_book_like(&[v_memory.clone(), v_understood.clone()])?);
        }
    }
    if { let mut r266 = false;
    'g266: for x267 in rt::iter(rt::k(K + 129))? {
    let v_word = x267;
    if rt::contains(&v_context, &v_word)? { r266 = true; break 'g266; }
    }
r266 } {
        return Ok(rt::k(K + 130).clone());
    }
    if { let mut r268 = false;
    'g268: for x269 in rt::iter(rt::k(K + 131))? {
    let v_word = x269;
    if rt::contains(&v_context, &v_word)? { r268 = true; break 'g268; }
    }
r268 } {
        return Ok(rt::k(K + 132).clone());
    }
    if { let mut r270 = false;
    'g270: for x271 in rt::iter(rt::k(K + 133))? {
    let v_word = x271;
    if rt::contains(&v_context, &v_word)? { r270 = true; break 'g270; }
    }
r270 } {
        return Ok(rt::k(K + 134).clone());
    }
    return Ok(rt::k(K + 135).clone());
}
static SIG__book_recommend: rt::Sig = rt::Sig { name: "_book_recommend", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The words an entry is keyed on, so a line naming a mood of this kind reaches it.
///
/// Only the words that carry the mood: "nothing heavy" is keyed as "heavy", because a key is
/// read word by word and "nothing" in a key is a word another entry may be the only one to
/// use. A key word's weight falls as more entries share it, so taking "nothing" here took the
/// weight off the easy-watching answer and "nothing on tv tonight" changed its mind about what
/// it was asking. The phrases themselves are read whole by `_mood_of`, which is where "nothing
/// heavy" means what it says.
pub fn _mood_key_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_moods = a[0].clone();
    let mut v_drop = a[1].clone();
    let mut v_shut = V::Undef;
    let mut v_found = V::Undef;
    let mut v_mood = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_word = V::Undef;
    v_shut = V::set({ let mut t272 = rt::Set::default();
    for x273 in rt::iter(&v_drop)? {
    let v_phrase = x273;
    for x274 in rt::iter(&rt::split(&rt::str(&v_phrase))?)? {
    let v_word = x274;
    let y272 = v_word.clone();
    rt::set_put(&mut t272, y272)?;
    }
    }
t272 });
    v_found = V::list(vec![]);
    'l276: for x275 in rt::iter(&rt::g(n::G_MOOD_ORDER))? {
        v_mood = x275;
        if !rt::contains(&v_moods, &v_mood)? {
            continue 'l276;
        }
        'l278: for x277 in rt::iter(&rt::index(&v_moods, &v_mood)?)? {
            v_phrase = x277;
            'l280: for x279 in rt::iter(&rt::split(&rt::str(&v_phrase))?)? {
                v_word = x279;
                if (rt::contains(&rt::g(n::G_MOOD_GLUE), &v_word)? || rt::contains(&v_found, &v_word)? || rt::contains(&v_shut, &v_word)?) {
                    continue 'l280;
                }
                let _ = rt::method(&v_found, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    return Ok(rt::b(B::tuple, &[v_found.clone()], &[])?);
}
static SIG__mood_key_words: rt::Sig = rt::Sig { name: "_mood_key_words", params: &["moods", "drop"], positional: 2, vararg: false, kwarg: false };

/// The words that name a mood on their own.
///
/// `MOOD_WORDS` lifts single words out of phrases, so "turn my brain off" contributes "turn" and
/// "keep me on the edge of my seat" contributes "edge". That is harmless where the entry also
/// needs a medium ("a series to turn on"), and wrong where the mood is the whole question: "my
/// son is turning 7 and i have no idea what to get him" is a present, not a pick. A word that
/// answers as a mood by itself is one `_mood_of` recognises alone, so the test is the reader
/// itself rather than a list kept by hand.
pub fn _mood_signals(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::tuple({ let mut l281: Vec<V> = Vec::new();
    for x282 in rt::iter(&v_words)? {
    let v_word = x282;
    if !(rt::truthy(&self::_mood_of(&[v_word.clone()])?) || rt::truthy(&self::_mood_of(&[rt::add(rt::k(K + 136 /* not too  */), &v_word)?])?) || rt::truthy(&self::_mood_of(&[rt::add(rt::k(K + 137 /* nothing  */), &v_word)?])?)) { continue; }
    l281.push(v_word.clone());
    }
l281 }));
}
static SIG__mood_signals: rt::Sig = rt::Sig { name: "_mood_signals", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the words just before this phrase turn it down ("not too scary", "isn't sad").
///
/// A phrase that carries its own negation is a positive ask - "not too long" is a request for
/// something short - so only what comes before it counts.
pub fn _negated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_phrase = a[2].clone();
    let mut v_back = V::Undef;
    if (!rt::truthy(&v_start) || rt::contains(&rt::g(n::G_NEGATORS), &rt::index(&v_phrase, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_NEGATORS), &rt::index(&v_tokens, &rt::sub(&v_start, &V::Int(1))?)?)? {
        return Ok(V::Bool(true));
    }
    if (rt::gt(&v_start, &V::Int(1))? && rt::contains(&rt::g(n::G_NEGATORS), &rt::index(&v_tokens, &rt::sub(&v_start, &V::Int(2))?)?)? && rt::contains(&rt::g(n::G_SOFT), &rt::index(&v_tokens, &rt::sub(&v_start, &V::Int(1))?)?)?) {
        return Ok(V::Bool(true));
    }
    'l284: for x283 in rt::iter(rt::k(K + 138))? {
        v_back = x283;
        if (rt::gt(&v_start, &v_back)? && rt::contains(&rt::g(n::G_WANTING), &rt::index(&v_tokens, &rt::sub(&v_start, &v_back)?)?)? && rt::contains(&rt::g(n::G_NEGATORS), &rt::index(&v_tokens, &rt::sub(&rt::sub(&v_start, &v_back)?, &V::Int(1))?)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__negated: rt::Sig = rt::Sig { name: "_negated", params: &["tokens", "start", "phrase"], positional: 3, vararg: false, kwarg: false };

/// The line as the person typed it, lower case, one space either side.
pub fn _typed_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 0 /*   */).clone());
    }
    v_said = { let o286 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o286) { o286 } else { { let o285 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o285) { o285 } else { rt::k(K + 2 /*  */).clone() } } } };
    return Ok(rt::rem(rt::k(K + 3 /*  %s  */), &self::_plain_words(&[v_said.clone()])?)?);
}
static SIG__typed_line: rt::Sig = rt::Sig { name: "_typed_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when this line says the weather, not when a topic from earlier turns does.
pub fn _names_the_weather(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = self::_typed_line(&[v_understood.clone()])?;
    return Ok(V::Bool(({ let mut r289 = false;
    'g289: for x290 in rt::iter(&rt::g(n::G__WET_WORDS))? {
    let v_word = x290;
    if rt::contains(&v_line, &rt::rem(rt::k(K + 3 /*  %s  */), &v_word)?)? { r289 = true; break 'g289; }
    }
r289 } || { let mut r291 = false;
    'g291: for x292 in rt::iter(&rt::g(n::G__WET_PHRASES))? {
    let v_phrase = x292;
    if rt::contains(&v_line, &v_phrase)? { r291 = true; break 'g291; }
    }
r291 })));
}
static SIG__names_the_weather: rt::Sig = rt::Sig { name: "_names_the_weather", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when this line says the evening, not when a topic from earlier turns does.
pub fn _names_the_evening(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = self::_typed_line(&[v_understood.clone()])?;
    return Ok(V::Bool({ let mut r293 = false;
    'g293: for x294 in rt::iter(&rt::g(n::G__EVENING_WORDS))? {
    let v_word = x294;
    if rt::contains(&v_line, &rt::rem(rt::k(K + 3 /*  %s  */), &v_word)?)? { r293 = true; break 'g293; }
    }
r293 }));
}
static SIG__names_the_evening: rt::Sig = rt::Sig { name: "_names_the_evening", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A line as plain words, with every contraction written out ("isn't" -> "is not").
pub fn _plain_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_plain = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_plain = rt::method(&rt::method(&rt::lower(&rt::str(&{ let o295 = v_line.clone(); if rt::truthy(&o295) { o295 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 9 /* ’ */).clone(), rt::k(K + 8 /* ' */).clone()], &[])?, "replace", &[rt::k(K + 5 /* - */).clone(), rt::k(K + 0 /*   */).clone()], &[])?;
    v_plain = rt::b(B::re_sub, &[rt::k(K + 139 /* n'\\s*t\\b */).clone(), rt::k(K + 140 /* nt */).clone(), v_plain.clone()], &[])?;
    v_plain = rt::method(&v_plain, "replace", &[rt::k(K + 8 /* ' */).clone(), rt::k(K + 2 /*  */).clone()], &[])?;
    v_words = V::list(vec![]);
    'l297: for x296 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 141 /* [a-z0-9]+ */).clone(), v_plain.clone()], &[])?)? {
        v_word = x296;
        let _ = rt::method(&v_words, "extend", &[rt::split(&rt::method(&rt::g(n::G_CONTRACTIONS), "get", &[v_word.clone(), v_word.clone()], &[])?)?], &[])?;
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__plain_words: rt::Sig = rt::Sig { name: "_plain_words", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The mood a line asks for, or None: (mood, turned down).
///
/// A mood the line turns down ("not too sad", "nothing scary") is answered with the light list
/// rather than with the mood it refused - a friend who hears "nothing heavy tonight" offers
/// something easy, not silence. A medium with no light row is left to its own entries.
pub fn _mood_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_plain = V::Undef;
    let mut v_tokens = V::Undef;
    let mut v_refused = V::Undef;
    let mut v_mood = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    let mut v_start = V::Undef;
    let mut v_at = V::Undef;
    let mut v_token = V::Undef;
    v_plain = self::_plain_words(&[v_line.clone()])?;
    v_tokens = rt::split(&v_plain)?;
    if !rt::truthy(&v_tokens) {
        return Ok(V::None);
    }
    v_refused = V::None;
    'l299: for x298 in rt::iter(&rt::g(n::G_MOOD_ORDER))? {
        v_mood = x298;
        'l301: for x300 in rt::iter(&rt::index(&rt::g(n::G_MOODS), &v_mood)?)? {
            v_phrase = x300;
            v_words = rt::b(B::re_findall, &[rt::k(K + 141 /* [a-z0-9]+ */).clone(), rt::b(B::re_sub, &[rt::k(K + 142 /* [-'] */).clone(), rt::k(K + 0 /*   */).clone(), v_phrase.clone()], &[])?], &[])?;
            if !rt::truthy(&v_words) {
                continue 'l301;
            }
            'l303: for x302 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_tokens)?), &V::int(rt::len(&v_words)?))?, &V::Int(1))?], &[])?)? {
                v_start = x302;
                if !rt::eq(&rt::slice(&v_tokens, &v_start, &rt::add(&v_start, &V::int(rt::len(&v_words)?))?, &V::None)?, &v_words) {
                    continue 'l303;
                }
                if rt::truthy(&self::_negated(&[v_tokens.clone(), v_start.clone(), v_words.clone()])?) {
                    v_refused = { let o304 = v_refused.clone(); if rt::truthy(&o304) { o304 } else { v_mood.clone() } };
                    continue 'l303;
                }
                return Ok(V::tuple(vec![v_mood.clone(), V::Bool(false)]));
            }
        }
    }
    'l306: for x305 in rt::iter(&rt::b(B::enumerate, &[v_tokens.clone()], &[])?)? {
        let w307 = x305;
        let u307 = rt::unpack(&w307, 2)?;
        v_at = u307[0].clone();
        v_token = u307[1].clone();
        if !rt::contains(&rt::g(n::G_MOOD_SIGNAL_SET), &v_token)? {
            continue 'l306;
        }
        v_mood = rt::get(&rt::g(n::G_MOOD_BY_WORD), &v_token)?;
        if rt::truthy(&self::_negated(&[v_tokens.clone(), v_at.clone(), V::list(vec![v_token.clone()])])?) {
            v_refused = { let o309 = v_refused.clone(); if rt::truthy(&o309) { o309 } else { { let o308 = v_mood.clone(); if rt::truthy(&o308) { o308 } else { v_token.clone() } } } };
            continue 'l306;
        }
        if !rt::is_none(&v_mood) {
            return Ok(V::tuple(vec![v_mood.clone(), V::Bool(false)]));
        }
    }
    if rt::truthy(&v_refused) {
        return Ok(rt::k(K + 143).clone());
    }
    return Ok(V::None);
}
static SIG__mood_of: rt::Sig = rt::Sig { name: "_mood_of", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// False when the line names a mood, so the general pick is not the answer.
///
/// "give me a film that will make me cry" was the easy-tonight list, because "give me" is a
/// key word of the general row and the mood row only ties with it: the want is read as the
/// whole ask and the mood was the part that said what to pick. A line that names a mood - said
/// out ("something sad") or turned down ("nothing too heavy") - belongs to the mood entries,
/// and this row is only for the line that names none.
pub fn _no_named_mood(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 0 /*   */), { let mut l310: Vec<V> = Vec::new();
    for x311 in rt::iter(&{ let o312 = rt::get(&v_understood, rt::k(K + 145 /* words */))?; if rt::truthy(&o312) { o312 } else { rt::k(K + 144).clone() } })? {
    let v_word = x311;
    l310.push(rt::str(&v_word));
    }
l310 })?;
    return Ok(V::Bool(rt::is_none(&self::_mood_of(&[v_said.clone()])?)));
}
static SIG__no_named_mood: rt::Sig = rt::Sig { name: "_no_named_mood", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A reply that names films, cut to the ones that fit the minutes the line states.
///
/// The films a row names are its answer, so the whole list is kept when every one of them fits,
/// and a reply that names a book, a series or a film with no runtime here is left alone. What
/// changes is only this: a film longer than the limit is dropped and named as longer, and when
/// none of them fits the shortest is named with its runtime rather than a list that overruns.
pub fn _films_within(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_limit = V::Undef;
    let mut v_strict = V::Undef;
    let mut v_named = V::Undef;
    let mut v_title = V::Undef;
    let mut v_fit = V::Undef;
    let mut v_over = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_has_lead = V::Undef;
    let mut v_short = V::Undef;
    let mut v_said_fit = V::Undef;
    let mut v_body = V::Undef;
    if (!rt::truthy(&v_text) || !rt::isa(&v_line, &[B::str])) {
        return Ok(v_text.clone());
    }
    let w313 = self::_limit_wanted(&[v_line.clone()])?;
    let u313 = rt::unpack(&w313, 2)?;
    v_limit = u313[0].clone();
    v_strict = u313[1].clone();
    if !rt::truthy(&v_limit) {
        return Ok(v_text.clone());
    }
    v_named = V::list(vec![]);
    'l315: for x314 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 146 /* \\*([^*]{2,60})\\* */).clone(), v_text.clone()], &[])?)? {
        v_title = x314;
        if !rt::contains(&v_named, &v_title)? {
            let _ = rt::method(&v_named, "append", &[v_title.clone()], &[])?;
        }
    }
    if (!rt::truthy(&v_named) || { let mut r316 = false;
    'g316: for x317 in rt::iter(&v_named)? {
    let v_title = x317;
    if !rt::contains(&rt::g(n::G_FILM_MINUTES), &v_title)? { r316 = true; break 'g316; }
    }
r316 }) {
        return Ok(v_text.clone());
    }
    v_fit = V::list({ let mut l318: Vec<V> = Vec::new();
    for x319 in rt::iter(&v_named)? {
    let v_title = x319;
    if !rt::truthy(&if rt::truthy(&v_strict) { V::Bool(rt::lt(&rt::index(&rt::g(n::G_FILM_MINUTES), &v_title)?, &v_limit)?) } else { V::Bool(rt::le(&rt::index(&rt::g(n::G_FILM_MINUTES), &v_title)?, &v_limit)?) }) { continue; }
    l318.push(v_title.clone());
    }
l318 });
    if rt::eq(&V::int(rt::len(&v_fit)?), &V::int(rt::len(&v_named)?)) {
        return Ok(v_text.clone());
    }
    v_over = rt::sub(&V::int(rt::len(&v_named)?), &V::int(rt::len(&v_fit)?))?;
    v_lead = rt::strip(&rt::index(&rt::method(&v_text, "split", &[rt::k(K + 147 /* : */).clone()], &[])?, &V::Int(0))?)?;
    v_has_lead = V::Bool((rt::contains(&v_text, rt::k(K + 147 /* : */))? && { let c320_0 = V::Int(0); let c320_1 = V::int(rt::len(&v_lead)?); rt::lt(&c320_0, &c320_1)? && { let c320_2 = V::Int(40); rt::le(&c320_1, &c320_2)? } } && !rt::contains(&v_lead, rt::k(K + 148 /* * */))?));
    v_short = rt::b(B::min, &[v_named.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["title"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_title = a[0].clone();
    Ok(rt::index(&rt::g(n::G_FILM_MINUTES), &v_title)?)
}) })])?;
    if !rt::truthy(&v_fit) {
        if rt::truthy(&v_has_lead) {
            return Ok(rt::rem(rt::k(K + 149), &V::tuple(vec![v_lead.clone(), if rt::truthy(&v_strict) { rt::k(K + 150 /* under */).clone() } else { rt::k(K + 151 /* at */).clone() }, v_limit.clone(), v_short.clone(), rt::index(&rt::g(n::G_FILM_MINUTES), &v_short)?]))?);
        }
        return Ok(rt::rem(rt::k(K + 152), &V::tuple(vec![if rt::truthy(&v_strict) { rt::k(K + 150 /* under */).clone() } else { rt::k(K + 151 /* at */).clone() }, v_limit.clone(), v_short.clone(), rt::index(&rt::g(n::G_FILM_MINUTES), &v_short)?]))?);
    }
    v_said_fit = V::list({ let mut l321: Vec<V> = Vec::new();
    for x322 in rt::iter(&v_fit)? {
    let v_title = x322;
    l321.push(rt::rem(rt::k(K + 153 /* *%s* (%d minutes) */), &V::tuple(vec![v_title.clone(), rt::index(&rt::g(n::G_FILM_MINUTES), &v_title)?]))?);
    }
l321 });
    v_body = if rt::eq(&V::int(rt::len(&v_said_fit)?), &V::Int(1)) { rt::index(&v_said_fit, &V::Int(0))? } else { rt::add(&rt::add(&rt::method(rt::k(K + 17 /* ,  */), "join", &[rt::slice(&v_said_fit, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 154 /*  or  */))?, &rt::index(&v_said_fit, &V::Int(-1))?)? };
    if rt::truthy(&v_has_lead) {
        return Ok(rt::rem(rt::k(K + 155), &V::tuple(vec![v_lead.clone(), if rt::truthy(&v_strict) { rt::k(K + 150 /* under */).clone() } else { rt::k(K + 156 /* up to */).clone() }, v_limit.clone(), v_body.clone(), if rt::eq(&v_over, &V::Int(1)) { rt::k(K + 157 /* one */).clone() } else { rt::k(K + 158 /* two */).clone() }, if rt::eq(&v_over, &V::Int(1)) { rt::k(K + 90 /* s */).clone() } else { rt::k(K + 2 /*  */).clone() }]))?);
    }
    return Ok(rt::rem(rt::k(K + 159), &V::tuple(vec![if rt::truthy(&v_strict) { rt::k(K + 150 /* under */).clone() } else { rt::k(K + 156 /* up to */).clone() }, v_limit.clone(), v_body.clone(), if rt::eq(&v_over, &V::Int(1)) { rt::k(K + 90 /* s */).clone() } else { rt::k(K + 2 /*  */).clone() }]))?);
}
static SIG__films_within: rt::Sig = rt::Sig { name: "_films_within", params: &["text", "line"], positional: 2, vararg: false, kwarg: false };

/// An entry reply that answers the mood the line names from one medium's table.
pub fn _mood_pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_picks = a[0].clone();
    let mut v_pick = V::Undef;
    v_pick = { static SIG: rt::Sig = rt::Sig { name: "pick", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_picks = v_picks.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_got = V::Undef;
    let mut v_mood = V::Undef;
    v_line = rt::add(&rt::add(&{ let o323 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o323) { o323 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 0 /*   */))?, &{ let o324 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o324) { o324 } else { rt::k(K + 2 /*  */).clone() } })?;
    v_got = self::_mood_of(&[v_line.clone()])?;
    if !rt::truthy(&v_got) {
        return Ok(V::None);
    }
    v_mood = if rt::truthy(&rt::index(&v_got, &V::Int(1))?) { rt::k(K + 160 /* light */).clone() } else { rt::index(&v_got, &V::Int(0))? };
    return Ok(if rt::truthy(&v_mood) { self::_films_within(&[rt::get(&v_picks, &v_mood)?, v_line.clone()])? } else { V::None });
}) };
    return Ok(v_pick.clone());
}
static SIG__mood_pick: rt::Sig = rt::Sig { name: "_mood_pick", params: &["picks"], positional: 1, vararg: false, kwarg: false };

/// Which medium a line names, or None.
///
/// A reply that names several ("*Get Out* on film, *Hill House* as a series or the novel") is
/// about the one it leads with, so the medium that comes first in the line is the one it is
/// about, not the first one in the table below.
pub fn _medium_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    let mut v_where = V::Undef;
    let mut v_medium = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_at = V::Undef;
    v_said = rt::rem(rt::k(K + 3 /*  %s  */), &self::_plain_words(&[v_text.clone()])?)?;
    let p325_0 = V::None;
    let p325_1 = rt::add(&V::int(rt::len(&v_said)?), &V::Int(1))?;
    v_best = p325_0;
    v_where = p325_1;
    'l327: for x326 in rt::iter(&rt::g(n::G_MEDIUM_WORDS))? {
        let w328 = x326;
        let u328 = rt::unpack(&w328, 2)?;
        v_medium = u328[0].clone();
        v_words = u328[1].clone();
        'l330: for x329 in rt::iter(&v_words)? {
            v_word = x329;
            v_at = rt::method(&v_said, "find", &[rt::rem(rt::k(K + 3 /*  %s  */), &v_word)?], &[])?;
            if (rt::ge(&v_at, &V::Int(0))? && rt::lt(&v_at, &v_where)?) {
                let p331_0 = v_medium.clone();
                let p331_1 = v_at.clone();
                v_best = p331_0;
                v_where = p331_1;
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__medium_named: rt::Sig = rt::Sig { name: "_medium_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The medium an ask about a mood is about: this line, or what the chat was already on.
pub fn _the_medium(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_order = V::Undef;
    let mut v_lean = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_text = V::Undef;
    let mut v_medium = V::Undef;
    let mut v_last = V::Undef;
    let mut v_named = V::Undef;
    let mut v_words = V::Undef;
    v_understood = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_order = V::list(vec![rt::rem(rt::k(K + 161 /* %s %s */), &V::tuple(vec![{ let o333 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o333) { o333 } else { rt::k(K + 2 /*  */).clone() } }, { let o334 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o334) { o334 } else { rt::k(K + 2 /*  */).clone() } }]))?]);
    v_lean = if rt::isa(&rt::get(&v_understood, rt::k(K + 162 /* leans_on */))?, &[B::dict]) { rt::get(&v_understood, rt::k(K + 162 /* leans_on */))? } else { V::dict(rt::Dict::default()) };
    if rt::truthy(&rt::get(&v_lean, rt::k(K + 7 /* text */))?) {
        let _ = rt::method(&v_order, "append", &[rt::str(&{ let o336 = rt::get(&v_lean, rt::k(K + 7 /* text */))?; if rt::truthy(&o336) { o336 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 125 /* turns */))? } else { V::None };
    if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        let _ = rt::method(&v_order, "append", &[rt::str(&{ let o337 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 126 /* user */))?; if rt::truthy(&o337) { o337 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
        let _ = rt::method(&v_order, "append", &[rt::str(&{ let o338 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 163 /* bot */))?; if rt::truthy(&o338) { o338 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
    }
    'l340: for x339 in rt::iter(&v_order)? {
        v_text = x339;
        v_medium = self::_medium_named(&[v_text.clone()])?;
        if rt::truthy(&v_medium) {
            return Ok(v_medium.clone());
        }
    }
    'l342: for x341 in rt::iter(&v_order)? {
        v_text = x341;
        v_medium = self::_title_medium(&[v_text.clone()])?;
        if rt::truthy(&v_medium) {
            return Ok(v_medium.clone());
        }
    }
    v_last = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 79 /* last_answer */))? } else { V::None };
    v_last = if rt::isa(&v_last, &[B::dict]) { v_last.clone() } else { V::dict(rt::Dict::default()) };
    v_named = rt::index(&rt::method(&rt::str(&{ let o344 = rt::get(&v_last, rt::k(K + 164 /* id */))?; if rt::truthy(&o344) { o344 } else { rt::k(K + 2 /*  */).clone() } }), "split", &[rt::k(K + 5 /* - */).clone()], &[])?, &V::Int(0))?;
    'l346: for x345 in rt::iter(&rt::g(n::G_MEDIUM_WORDS))? {
        let w347 = x345;
        let u347 = rt::unpack(&w347, 2)?;
        v_medium = u347[0].clone();
        v_words = u347[1].clone();
        if (rt::truthy(&v_named) && rt::contains(&V::list({ let mut l348: Vec<V> = Vec::new();
        for x349 in rt::iter(&v_words)? {
        let v_word = x349;
        l348.push(rt::index(&rt::split(&v_word)?, &V::Int(0))?);
        }
l348 }), &v_named)?) {
            return Ok(v_medium.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_medium: rt::Sig = rt::Sig { name: "_the_medium", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _picks_by_title(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = V::Undef;
    let mut v_medium = V::Undef;
    let mut v_table = V::Undef;
    let mut v_moods = V::Undef;
    let mut v_title = V::Undef;
    v_found = V::dict(rt::Dict::default());
    'l352: for x351 in rt::iter(&rt::method(&rt::g(n::G_MOOD_TABLES), "items", &[], &[])?)? {
        let w353 = x351;
        let u353 = rt::unpack(&w353, 2)?;
        v_medium = u353[0].clone();
        v_table = u353[1].clone();
        'l355: for x354 in rt::iter(&rt::method(&v_table, "values", &[], &[])?)? {
            v_moods = x354;
            'l357: for x356 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 146 /* \\*([^*]{2,60})\\* */).clone(), v_moods.clone()], &[])?)? {
                v_title = x356;
                if rt::ge(&V::int(rt::len(&v_title)?), &V::Int(6))? {
                    let _ = rt::method(&v_found, "setdefault", &[self::_plain_words(&[v_title.clone()])?, v_medium.clone()], &[])?;
                }
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__picks_by_title: rt::Sig = rt::Sig { name: "_picks_by_title", params: &[], positional: 0, vararg: false, kwarg: false };

/// Which medium a reply is about, by the picks it names.
///
/// An answer that says "*Schitt's Creek* starts daft..." never says "series", and the follow-up
/// ("which one first") is about that medium. Every pick in the tables above is scanned once, so
/// a new pick in a table is known to its medium without another line of code.
pub fn _title_medium(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    let mut v_where = V::Undef;
    let mut v_title = V::Undef;
    let mut v_medium = V::Undef;
    let mut v_at = V::Undef;
    v_said = rt::rem(rt::k(K + 3 /*  %s  */), &self::_plain_words(&[v_text.clone()])?)?;
    let p358_0 = V::None;
    let p358_1 = rt::add(&V::int(rt::len(&v_said)?), &V::Int(1))?;
    v_best = p358_0;
    v_where = p358_1;
    'l360: for x359 in rt::iter(&rt::method(&rt::g(n::G_PICK_TITLES), "items", &[], &[])?)? {
        let w361 = x359;
        let u361 = rt::unpack(&w361, 2)?;
        v_title = u361[0].clone();
        v_medium = u361[1].clone();
        v_at = rt::method(&v_said, "find", &[rt::rem(rt::k(K + 3 /*  %s  */), &v_title)?], &[])?;
        if (rt::ge(&v_at, &V::Int(0))? && rt::lt(&v_at, &v_where)?) {
            let p362_0 = v_medium.clone();
            let p362_1 = v_at.clone();
            v_best = p362_0;
            v_where = p362_1;
        }
    }
    return Ok(v_best.clone());
}
static SIG__title_medium: rt::Sig = rt::Sig { name: "_title_medium", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether what has been talked about so far was something to watch, read or listen to.
///
/// A mood word on its own ("something quick") is a request in a chat about films and a
/// recipe ask in a chat about cooking, so the chat decides. An answer from another domain
/// is another domain's conversation, and a line that reads as a feeling is not a mood word
/// that went wrong.
pub fn _chat_is_about_a_pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_domain = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_lean = V::Undef;
    v_understood = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_last = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 79 /* last_answer */))? } else { V::None };
    v_last = if rt::isa(&v_last, &[B::dict]) { v_last.clone() } else { V::dict(rt::Dict::default()) };
    v_domain = rt::str(&{ let o365 = rt::get(&v_last, rt::k(K + 165 /* domain */))?; if rt::truthy(&o365) { o365 } else { rt::k(K + 2 /*  */).clone() } });
    v_topic = rt::str(&{ let o366 = rt::get(&v_understood, rt::k(K + 166 /* topic */))?; if rt::truthy(&o366) { o366 } else { rt::k(K + 2 /*  */).clone() } });
    if !rt::truthy(&v_topic) {
        v_lean = if rt::isa(&rt::get(&v_understood, rt::k(K + 162 /* leans_on */))?, &[B::dict]) { rt::get(&v_understood, rt::k(K + 162 /* leans_on */))? } else { V::dict(rt::Dict::default()) };
        v_topic = rt::str(&{ let o368 = rt::get(&v_lean, rt::k(K + 166 /* topic */))?; if rt::truthy(&o368) { o368 } else { rt::k(K + 2 /*  */).clone() } });
    }
    if (rt::eq_str(&v_domain, "entertainment") || rt::eq_str(&v_topic, "entertainment")) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((!rt::truthy(&v_domain) && rt::contains(rt::k(K + 168), &v_topic)?)));
}
static SIG__chat_is_about_a_pick: rt::Sig = rt::Sig { name: "_chat_is_about_a_pick", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The picks at the far end of a mood the line turns down: "no not too scary" after a scare.
pub fn _a_pick_of_the_other_mood(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_got = V::Undef;
    v_understood = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::rem(rt::k(K + 161 /* %s %s */), &V::tuple(vec![{ let o370 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o370) { o370 } else { rt::k(K + 2 /*  */).clone() } }, { let o371 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o371) { o371 } else { rt::k(K + 2 /*  */).clone() } }]))?;
    v_got = self::_mood_of(&[v_line.clone()])?;
    if (!rt::truthy(&v_got) || !rt::truthy(&rt::index(&v_got, &V::Int(1))?)) {
        return Ok(V::None);
    }
    return Ok(self::_a_pick_in_any_medium(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__a_pick_of_the_other_mood: rt::Sig = rt::Sig { name: "_a_pick_of_the_other_mood", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Something in the mood they named, in whichever medium the chat was already on.
pub fn _a_pick_in_any_medium(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_got = V::Undef;
    let mut v_own = V::Undef;
    let mut v_mood = V::Undef;
    let mut v_picks = V::Undef;
    let mut v_said = V::Undef;
    let mut v_last = V::Undef;
    let mut v_first = V::Undef;
    v_understood = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::rem(rt::k(K + 161 /* %s %s */), &V::tuple(vec![{ let o373 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o373) { o373 } else { rt::k(K + 2 /*  */).clone() } }, { let o374 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o374) { o374 } else { rt::k(K + 2 /*  */).clone() } }]))?;
    v_got = self::_mood_of(&[v_line.clone()])?;
    if (!rt::truthy(&v_got) || !rt::truthy(&self::_chat_is_about_a_pick(&[v_understood.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_A_LENGTH_MOOD), &rt::index(&v_got, &V::Int(0))?)? && !(rt::truthy(&self::_pick_kind(&[v_line.clone()])?) || rt::truthy(&self::_pick_carry(&[v_memory.clone(), v_line.clone()])?))) {
        return Ok(V::None);
    }
    v_own = self::_mood_of(&[rt::method(rt::k(K + 0 /*   */), "join", &[self::_own_texts(&[v_understood.clone()])?], &[])?])?;
    if (rt::truthy(&v_own) && rt::truthy(&rt::index(&v_own, &V::Int(1))?)) {
        v_mood = rt::k(K + 160 /* light */).clone();
    } else {
        if rt::truthy(&v_own) {
            v_mood = rt::index(&v_own, &V::Int(0))?;
        } else {
            v_mood = self::_the_mood_the_chat_holds(&[v_memory.clone()])?;
            if !rt::truthy(&v_mood) {
                if !rt::truthy(&self::_the_mood_the_chat_turned_down(&[v_memory.clone()])?) {
                    return Ok(V::None);
                }
                v_mood = rt::k(K + 160 /* light */).clone();
            }
        }
    }
    if (rt::truthy(&rt::index(&self::_limit_wanted(&[v_line.clone()])?, &V::Int(0))?) && !rt::truthy(&self::_pick_kind(&[v_line.clone()])?) && !rt::truthy(&self::_pick_carry(&[v_memory.clone(), v_line.clone()])?)) {
        v_picks = { let o376 = rt::get(&rt::g(n::G_MOOD_TABLES), rt::k(K + 169 /* film */))?; if rt::truthy(&o376) { o376 } else { V::dict(rt::Dict::default()) } };
    } else {
        v_picks = { let o378 = rt::get(&rt::g(n::G_MOOD_TABLES), &self::_the_medium(&[v_understood.clone(), v_memory.clone()])?)?; if rt::truthy(&o378) { o378 } else { V::dict(rt::Dict::default()) } };
    }
    v_said = { let o379 = rt::get(&v_picks, &v_mood)?; if rt::truthy(&o379) { o379 } else { rt::get(&rt::g(n::G_ANY_MOODS), &v_mood)? } };
    v_last = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 79 /* last_answer */))? } else { V::None };
    v_last = if rt::isa(&v_last, &[B::dict]) { v_last.clone() } else { V::dict(rt::Dict::default()) };
    v_said = self::_films_within(&[v_said.clone(), v_line.clone()])?;
    if (rt::truthy(&v_said) && rt::eq(&self::_plain_words(&[v_said.clone()])?, &self::_plain_words(&[rt::str(&{ let o381 = rt::get(&v_last, rt::k(K + 80 /* reply */))?; if rt::truthy(&o381) { o381 } else { rt::k(K + 2 /*  */).clone() } })])?)) {
        v_first = rt::b(B::re_search, &[rt::k(K + 146 /* \\*([^*]{2,60})\\* */).clone(), v_said.clone()], &[])?;
        if rt::truthy(&v_first) {
            return Ok(rt::rem(rt::k(K + 170 /* Of those, I'd start with *%s*. */), &rt::method(&v_first, "group", &[V::Int(1)], &[])?)?);
        }
        return Ok(V::None);
    }
    return Ok(v_said.clone());
}
static SIG__a_pick_in_any_medium: rt::Sig = rt::Sig { name: "_a_pick_in_any_medium", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless the line asks what to be alert to and names nothing to watch.
pub fn not_asking_what_to_watch_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = rt::lower(&rt::str(&{ let o385 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o385) { o385 } else { { let o384 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o384) { o384 } else { { let o383 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o383) { o383 } else { rt::method(rt::k(K + 0 /*   */), "join", &[{ let o382 = rt::get(&v_understood, rt::k(K + 145 /* words */))?; if rt::truthy(&o382) { o382 } else { rt::k(K + 144).clone() } }], &[])? } } } } } }))?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    if { let mut r386 = false;
    'g386: for x387 in rt::iter(&rt::g(n::G_VIEWING))? {
    let v_word = x387;
    if rt::contains(&v_said, &v_word)? { r386 = true; break 'g386; }
    }
r386 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r388 = false;
    'g388: for x389 in rt::iter(&rt::g(n::G_ASKING_TO_WATCH_FOR))? {
    let v_asked = x389;
    if rt::contains(&v_said, &v_asked)? { r388 = true; break 'g388; }
    }
r388 }));
}
static SIG_not_asking_what_to_watch_for: rt::Sig = rt::Sig { name: "not_asking_what_to_watch_for", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// "my nan", "his nurse", "my little brother" - the phrase as the person wrote it.
///
/// The possessive has to be theirs and it has to be attached: "write a story about my little
/// brother" is "my little brother" and not "the brother", while "my friend wants a rap about a
/// bike" is still "a bike", because two words are all that may sit between the possessive and
/// the thing.
pub fn _the_possessive_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_start = V::Undef;
    let mut v_at = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_spot = V::Undef;
    let mut v_end = V::Undef;
    if (!rt::truthy(&v_said) || !rt::truthy(&v_thing)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l391: for x390 in rt::iter(&rt::g(n::G_POSSESSIVE))? {
        v_word = x390;
        v_start = V::Int(0);
        'l392: loop {
            v_at = rt::method(&v_said, "find", &[v_word.clone(), v_start.clone()], &[])?;
            if rt::lt(&v_at, &V::Int(0))? {
                break 'l392;
            }
            v_rest = rt::slice(&v_said, &rt::add(&v_at, &V::int(rt::len(&v_word)?))?, &V::None, &V::None)?;
            v_spot = rt::method(&v_rest, "find", &[v_thing.clone()], &[])?;
            if (rt::ge(&v_spot, &V::Int(0))? && rt::le(&V::int(rt::len(&rt::split(&rt::slice(&v_rest, &V::None, &v_spot, &V::None)?)?)?), &V::Int(2))?) {
                v_end = rt::add(&rt::add(&rt::add(&v_at, &V::int(rt::len(&v_word)?))?, &v_spot)?, &V::int(rt::len(&v_thing)?))?;
                return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::slice(&v_said, &v_at, &v_end, &V::None)?)?], &[])?);
            }
            v_start = rt::add(&v_at, &V::Int(1))?;
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_possessive_phrase: rt::Sig = rt::Sig { name: "_the_possessive_phrase", params: &["thing", "said"], positional: 2, vararg: false, kwarg: false };

/// The article a thing takes in these templates, as both a mid-sentence and a lead word.
///
/// The person's own possessive, when the line has one - "my nan", "his nurse", "mum's garden" -
/// and otherwise the article the template asked for, so "the sea", "a bike", "a baby" and "the
/// wedding" read as they did. Returned as a dict of the phrases the templates interpolate,
/// because "My nan arrived" at the start of a line needs the capital and "with my nan" in the
/// middle does not.
pub fn _article_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_article = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_their = V::Undef;
    v_said = rt::lower(&{ let o393 = v_clean.clone(); if rt::truthy(&o393) { o393 } else { rt::k(K + 2 /*  */).clone() } })?;
    v_theirs = self::_the_possessive_phrase(&[v_thing.clone(), v_said.clone()])?;
    if rt::truthy(&v_theirs) {
        return Ok({ let mut d394 = rt::Dict::default();
rt::dict_put(&mut d394, rt::k(K + 171 /* a_thing */).clone(), v_theirs.clone())?;
rt::dict_put(&mut d394, rt::k(K + 172 /* the_thing */).clone(), v_theirs.clone())?;
rt::dict_put(&mut d394, rt::k(K + 173 /* The_thing */).clone(), rt::add(&rt::method(&rt::slice(&v_theirs, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_theirs, &V::Int(1), &V::None, &V::None)?)?)?;
V::dict(d394) });
    }
    v_their = rt::add(&v_article, rt::k(K + 0 /*   */))?;
    return Ok({ let mut d395 = rt::Dict::default();
rt::dict_put(&mut d395, rt::k(K + 171 /* a_thing */).clone(), rt::add(rt::k(K + 174 /* a  */), &v_thing)?)?;
rt::dict_put(&mut d395, rt::k(K + 172 /* the_thing */).clone(), rt::add(&v_their, &v_thing)?)?;
rt::dict_put(&mut d395, rt::k(K + 173 /* The_thing */).clone(), rt::add(&rt::method(&rt::slice(&rt::add(&v_their, &v_thing)?, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&rt::add(&v_their, &v_thing)?, &V::Int(1), &V::None, &V::None)?)?)?;
V::dict(d395) });
}
static SIG__article_for: rt::Sig = rt::Sig { name: "_article_for", params: &["thing", "article", "clean"], positional: 3, vararg: false, kwarg: false };

/// The words of a subject, stopped at the first word that starts the rest of the question.
pub fn _subject_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_place = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 93 /* [a-z']+ */).clone(), v_text.clone()], &[])?;
    'l397: for x396 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w398 = x396;
        let u398 = rt::unpack(&w398, 2)?;
        v_place = u398[0].clone();
        v_word = u398[1].clone();
        if rt::contains(&rt::g(n::G_SUBJECT_END), &v_word)? {
            v_words = rt::slice(&v_words, &V::None, &v_place, &V::None)?;
            break 'l397;
        }
    }
    'l400: for x399 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w401 = x399;
        let u401 = rt::unpack(&w401, 2)?;
        v_place = u401[0].clone();
        v_word = u401[1].clone();
        if (rt::truthy(&v_place) && rt::contains(&rt::g(n::G_CONNECTORS), &v_word)?) {
            v_words = rt::slice(&v_words, &V::None, &v_place, &V::None)?;
            break 'l400;
        }
    }
    v_words = rt::slice(&v_words, &V::None, &V::Int(3), &V::None)?;
    'l402: loop {
        if !(rt::truthy(&v_words) && (rt::contains(&rt::g(n::G_SUBJECT_TAIL), &rt::index(&v_words, &V::Int(-1))?)? || rt::contains(&rt::g(n::G_CONNECTORS), &rt::index(&v_words, &V::Int(-1))?)?)) { break 'l402; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::truthy(&rt::method(&rt::index(&v_words, &V::Int(-1))?, "endswith", &[rt::k(K + 175 /* ing */).clone()], &[])?) && rt::gt(&V::int(rt::len(&rt::index(&v_words, &V::Int(-1))?)?), &V::Int(4))? && !rt::contains(&rt::g(n::G_ING_NOUNS), &rt::index(&v_words, &V::Int(-1))?)?) {
        if { let mut r403 = false;
        'g403: for x404 in rt::iter(&rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?)? {
        let v_word = x404;
        if (!rt::contains(&rt::g(n::G_SUBJECT_STOP), &v_word)? && !rt::contains(&rt::g(n::G_EMPTY_SUBJECT), &v_word)?) { r403 = true; break 'g403; }
        }
r403 } {
            let _ = rt::method(&v_words, "pop", &[], &[])?;
        }
    }
    return Ok(v_words.clone());
}
static SIG__subject_words: rt::Sig = rt::Sig { name: "_subject_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The verse for a form whose line named no subject, or None for a form with none.
pub fn _no_subject_verse(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_form = a[0].clone();
    let mut v_noun = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_lead = V::Undef;
    v_lines = rt::get(&rt::g(n::G_NO_SUBJECT_VERSE), &v_form)?;
    if !rt::truthy(&v_lines) {
        return Ok(V::None);
    }
    v_lead = rt::method(&{ let mut d405 = rt::Dict::default();
rt::dict_put(&mut d405, rt::k(K + 176 /* haiku */).clone(), rt::k(K + 177 /* A haiku, then: */).clone())?;
rt::dict_put(&mut d405, rt::k(K + 178 /* limerick */).clone(), rt::k(K + 179 /* A limerick, then: */).clone())?;
V::dict(d405) }, "get", &[v_form.clone(), rt::k(K + 180 /* A short poem, then: */).clone()], &[])?;
    if rt::eq_str(&v_noun, "rhyme") {
        v_lead = rt::k(K + 182 /* A rhyme, then: */).clone();
    }
    return Ok(self::_lines(&[v_lines.clone(), v_lead.clone()])?);
}
static SIG__no_subject_verse: rt::Sig = rt::Sig { name: "_no_subject_verse", params: &["form", "noun"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a verse form that is not `form`.
pub fn _names_another_form(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_form = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_others = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 93 /* [a-z']+ */).clone(), { let o406 = v_clean.clone(); if rt::truthy(&o406) { o406 } else { rt::k(K + 2 /*  */).clone() } }], &[])?;
    v_mine = if rt::eq_str(&v_form, "poem") { rt::bit_or(&rt::b(B::set, &[rt::method(&rt::g(n::G_VERSE_FORM_WORDS), "get", &[v_form.clone(), rt::k(K + 144).clone()], &[])?], &[])?, &rt::b(B::set, &[rt::method(&rt::g(n::G_VERSE_FORM_WORDS), "get", &[rt::k(K + 183 /* poem */).clone(), rt::k(K + 144).clone()], &[])?], &[])?)? } else { rt::b(B::set, &[rt::method(&rt::g(n::G_VERSE_FORM_WORDS), "get", &[v_form.clone(), rt::k(K + 144).clone()], &[])?], &[])? };
    'l408: for x407 in rt::iter(&v_words)? {
        v_word = x407;
        if rt::contains(&v_mine, &v_word)? {
            continue 'l408;
        }
        if rt::contains(&rt::g(n::G__OTHER_FORM_WORDS), &v_word)? {
            return Ok(V::Bool(true));
        }
        'l410: for x409 in rt::iter(&rt::method(&rt::g(n::G_VERSE_FORM_WORDS), "items", &[], &[])?)? {
            let w411 = x409;
            let u411 = rt::unpack(&w411, 2)?;
            v_name = u411[0].clone();
            v_others = u411[1].clone();
            if (!rt::eq(&v_name, &v_form) && rt::contains(&v_others, &v_word)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_another_form: rt::Sig = rt::Sig { name: "_names_another_form", params: &["clean", "form"], positional: 2, vararg: false, kwarg: false };

/// The no-subject verse when the line asks for the form and names nothing else.
///
/// "write a poem about my" names a possessive and stops: a verse that fills the gap with
/// nothing ("A short poem about my") is worse than the shrug, so a half-named subject gets
/// none. "write a poem for me" and "give me a haiku" name nobody and get the verse.
///
/// Three kinds of line hold a form word and still want no verse: a how-to ("how do i write a
/// poem" is the advice row's, and the verse took it from them), a remark about somebody
/// else's verse ("my sister writes limericks" - one-slip repair reads "writes" as "write",
/// so the row fires on it), and a half-named subject.
pub fn _asks_for_a_verse(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_form = a[1].clone();
    let mut v_noun = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    if rt::truthy(&self::_names_another_form(&[v_clean.clone(), v_form.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 184).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_found = rt::b(B::re_search, &[rt::k(K + 185).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_words = self::_subject_words(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
        if (rt::truthy(&v_words) && !(rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) && rt::contains(&rt::g(n::G_WHOM_IT_IS_FOR), &rt::index(&v_words, &V::Int(0))?)?)) {
            return Ok(V::None);
        }
    }
    return Ok(self::_no_subject_verse(&[v_form.clone(), v_noun.clone()])?);
}
static SIG__asks_for_a_verse: rt::Sig = rt::Sig { name: "_asks_for_a_verse", params: &["clean", "form", "noun"], positional: 3, vararg: false, kwarg: false };

/// The thing a poem is about, as the person said it: "my cat", "the sea", "autumn".
///
/// Their own words go back in the lead ("A poem about the sea:"), because a poem about "sea"
/// reads like a form letter.
pub fn _subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    v_found = rt::b(B::re_search, &[rt::k(K + 186).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_words = self::_subject_words(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
    if (rt::truthy(&v_words) && { let mut r412 = true;
    'g412: for x413 in rt::iter(&v_words)? {
    let v_word = x413;
    if !rt::contains(&rt::g(n::G_EMPTY_SUBJECT), &v_word)? { r412 = false; break 'g412; }
    }
r412 }) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__subject: rt::Sig = rt::Sig { name: "_subject", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The subject as one bare noun, which is what the form tables are keyed by.
pub fn _thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_found = rt::b(B::re_search, &[rt::k(K + 186).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_words = self::_subject_words(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_word = rt::index(&v_words, &V::Int(-1))?;
    'l414: loop {
        if !(rt::contains(&rt::g(n::G_CONNECTORS), &v_word)? && rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))?) { break 'l414; }
        v_words = rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?;
        v_word = rt::index(&v_words, &V::Int(-1))?;
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 187 /* 's */).clone()], &[])?) {
        v_word = rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?;
    }
    'l415: loop {
        if !(rt::contains(&rt::g(n::G_SUBJECT_STOP), &v_word)? && rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))?) { break 'l415; }
        v_words = rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?;
        v_word = rt::index(&v_words, &V::Int(-1))?;
        if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 187 /* 's */).clone()], &[])?) {
            v_word = rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?;
        }
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 188 /* ies */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 189 /* y */))?);
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 90 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 190).clone()], &[])?) && !rt::contains(&rt::g(n::G_S_FINAL_SINGULARS), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))?) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(v_word.clone());
}
static SIG__thing: rt::Sig = rt::Sig { name: "_thing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a thing with about/for and that thing is only a possessive.
///
/// "write a rap for my card" names the card, not "my": the subject comes out empty, and a form
/// that falls back to the bare word then writes "A rap about my". So the form stands down and
/// the line gets the same honest answer it got before the card phrases were narrowed.
pub fn _named_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    v_found = rt::b(B::re_search, &[rt::k(K + 186).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_words = self::_subject_words(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r418 = true;
    'g418: for x419 in rt::iter(&v_words)? {
    let v_word = x419;
    if !rt::contains(&rt::g(n::G_EMPTY_SUBJECT), &v_word)? { r418 = false; break 'g418; }
    }
r418 })));
}
static SIG__named_nothing: rt::Sig = rt::Sig { name: "_named_nothing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A poem as one line of reply: the form on the first line, then the lines themselves.
pub fn _lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_lead = a[1].clone();
    return Ok(rt::add(&if rt::truthy(&v_lead) { rt::add(&v_lead, rt::k(K + 191 /* \n */))? } else { rt::k(K + 2 /*  */).clone() }, &rt::method(rt::k(K + 191 /* \n */), "join", &[v_lines.clone()], &[])?)?);
}
static SIG__lines: rt::Sig = rt::Sig { name: "_lines", params: &["lines", "lead"], positional: 2, vararg: false, kwarg: false };

/// A haiku about the thing named, counted 5-7-5.
pub fn _haiku(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_subject = V::Undef;
    v_clean = { let o420 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o420) { o420 } else { rt::k(K + 2 /*  */).clone() } };
    if rt::truthy(&self::_a_report_of_the_habit(&[v_clean.clone()])?) {
        return Ok(self::_a_report_answered(&[v_clean.clone(), v_understood.clone()])?);
    }
    v_subject = self::_subject(&[v_clean.clone()])?;
    if !rt::truthy(&v_subject) {
        return Ok(self::_asks_for_a_verse(&[v_clean.clone(), rt::k(K + 176 /* haiku */).clone(), V::None])?);
    }
    return Ok(self::_say(&[rt::k(K + 176 /* haiku */).clone(), self::_thing(&[v_clean.clone()])?, v_subject.clone(), V::None])?);
}
static SIG__haiku: rt::Sig = rt::Sig { name: "_haiku", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A limerick about the thing named, and one that scans for anything else.
pub fn _limerick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_subject = V::Undef;
    v_clean = { let o421 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o421) { o421 } else { rt::k(K + 2 /*  */).clone() } };
    if rt::truthy(&self::_a_report_of_the_habit(&[v_clean.clone()])?) {
        return Ok(self::_a_report_answered(&[v_clean.clone(), v_understood.clone()])?);
    }
    v_subject = self::_subject(&[v_clean.clone()])?;
    if !rt::truthy(&v_subject) {
        return Ok(self::_asks_for_a_verse(&[v_clean.clone(), rt::k(K + 178 /* limerick */).clone(), V::None])?);
    }
    return Ok(self::_say(&[rt::k(K + 178 /* limerick */).clone(), self::_thing(&[v_clean.clone()])?, v_subject.clone(), V::None])?);
}
static SIG__limerick: rt::Sig = rt::Sig { name: "_limerick", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A short rhymed poem about the thing named.
pub fn _poem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_subject = V::Undef;
    v_clean = { let o422 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o422) { o422 } else { rt::k(K + 2 /*  */).clone() } };
    if rt::truthy(&self::_a_report_of_the_habit(&[v_clean.clone()])?) {
        return Ok(self::_a_report_answered(&[v_clean.clone(), v_understood.clone()])?);
    }
    v_subject = self::_subject(&[v_clean.clone()])?;
    if !rt::truthy(&v_subject) {
        return Ok(self::_asks_for_a_verse(&[v_clean.clone(), rt::k(K + 183 /* poem */).clone(), if rt::contains(&v_clean, rt::k(K + 181 /* rhyme */))? { rt::k(K + 181 /* rhyme */).clone() } else { rt::k(K + 183 /* poem */).clone() }])?);
    }
    return Ok(self::_say(&[rt::k(K + 183 /* poem */).clone(), self::_thing(&[v_clean.clone()])?, v_subject.clone(), if rt::contains(&v_clean, rt::k(K + 181 /* rhyme */))? { rt::k(K + 181 /* rhyme */).clone() } else { rt::k(K + 183 /* poem */).clone() }])?);
}
static SIG__poem: rt::Sig = rt::Sig { name: "_poem", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What rhymes with a word, by its ending.
pub fn _rhyme(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_ending = V::Undef;
    let mut v_picks = V::Undef;
    v_clean = { let o423 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o423) { o423 } else { rt::k(K + 2 /*  */).clone() } };
    v_found = rt::b(B::re_search, &[rt::k(K + 192 /* rhyme\\w*\\s+(?:with|for|to)\\s+([a-z']+) */).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_word = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
    if rt::contains(&rt::g(n::G_NO_RHYME), &v_word)? {
        return Ok(rt::index(&rt::g(n::G_NO_RHYME), &v_word)?);
    }
    v_bare = if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 193 /* e */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))?) { rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)? } else { v_word.clone() };
    'l425: for x424 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_RHYMES_BY_ENDING)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_ending = x424;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?) || rt::truthy(&rt::method(&v_bare, "endswith", &[v_ending.clone()], &[])?)) {
            v_picks = rt::slice(&V::list({ let mut l426: Vec<V> = Vec::new();
            for x427 in rt::iter(&rt::index(&rt::g(n::G_RHYMES_BY_ENDING), &v_ending)?)? {
            let v_one = x427;
            if !!rt::eq(&v_one, &v_word) { continue; }
            l426.push(v_one.clone());
            }
l426 }), &V::None, &V::Int(5), &V::None)?;
            if rt::truthy(&v_picks) {
                return Ok(rt::rem(rt::k(K + 194), &V::tuple(vec![v_word.clone(), self::_list_words(&[v_picks.clone()])?, v_word.clone()]))?);
            }
        }
    }
    return Ok(V::None);
}
static SIG__rhyme: rt::Sig = rt::Sig { name: "_rhyme", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Two story ideas, picked by the line so the same question gets the same answer.
pub fn _story_idea(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_seed = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    v_clean = { let o428 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o428) { o428 } else { rt::k(K + 2 /*  */).clone() } };
    v_seed = { let o429 = rt::b(B::sum, &[rt::generator({ let mut l430: Vec<V> = Vec::new();
    for x431 in rt::iter(&v_clean)? {
    let v_one = x431;
    l430.push(rt::b(B::ord, &[v_one.clone()], &[])?);
    }
l430 })], &[])?; if rt::truthy(&o429) { o429 } else { V::Int(1) } };
    v_first = rt::index(&rt::g(n::G_STORY_IDEAS), &rt::rem(&v_seed, &V::int(rt::len(&rt::g(n::G_STORY_IDEAS))?))?)?;
    v_second = rt::index(&rt::g(n::G_STORY_IDEAS), &rt::rem(&rt::add(&v_seed, &V::Int(7))?, &V::int(rt::len(&rt::g(n::G_STORY_IDEAS))?))?)?;
    return Ok(rt::rem(rt::k(K + 195), &V::tuple(vec![v_first.clone(), v_second.clone()]))?);
}
static SIG__story_idea: rt::Sig = rt::Sig { name: "_story_idea", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The form of the verse the last exchange was about, if it was about one.
pub fn _the_form_last_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_bot = V::Undef;
    let mut v_written = V::Undef;
    let mut v_said = V::Undef;
    let mut v_form = V::Undef;
    v_turns = V::list({ let mut l432: Vec<V> = Vec::new();
    for x433 in rt::iter(&rt::slice(&{ let o434 = rt::get(&v_memory, rt::k(K + 125 /* turns */))?; if rt::truthy(&o434) { o434 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
    let v_one = x433;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l432.push(v_one.clone());
    }
l432 });
    'l436: for x435 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x435;
        v_bot = rt::str(&{ let o437 = rt::get(&v_turn, rt::k(K + 163 /* bot */))?; if rt::truthy(&o437) { o437 } else { rt::k(K + 2 /*  */).clone() } });
        v_written = rt::method(&rt::g(n::G__A_VERSE_LEAD), "match", &[v_bot.clone()], &[])?;
        if rt::truthy(&v_written) {
            return Ok(rt::lower(&rt::method(&v_written, "group", &[V::Int(1)], &[])?)?);
        }
        v_said = rt::lower(&rt::add(&rt::add(&rt::str(&{ let o438 = rt::get(&v_turn, rt::k(K + 126 /* user */))?; if rt::truthy(&o438) { o438 } else { rt::k(K + 2 /*  */).clone() } }), rt::k(K + 0 /*   */))?, &v_bot)?)?;
        'l440: for x439 in rt::iter(rt::k(K + 196))? {
            v_form = x439;
            if rt::contains(&v_said, &v_form)? {
                return Ok(v_form.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_form_last_time: rt::Sig = rt::Sig { name: "_the_form_last_time", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_form = a[0].clone();
    let mut v_subject = a[1].clone();
    if rt::eq_str(&v_form, "haiku") {
        return Ok(rt::rem(rt::k(K + 197 /* A haiku about %s, 5-7-5: */), &v_subject)?);
    }
    if rt::eq_str(&v_form, "limerick") {
        return Ok(rt::rem(rt::k(K + 198 /* A limerick about %s: */), &v_subject)?);
    }
    return Ok(rt::rem(rt::k(K + 199 /* A short poem about %s: */), &v_subject)?);
}
static SIG__lead: rt::Sig = rt::Sig { name: "_lead", params: &["form", "subject"], positional: 2, vararg: false, kwarg: false };

/// The one detail the verse needs, for a subject a fixed-rhyme form cannot carry.
pub fn _offer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_form = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_name = V::Undef;
    v_name = rt::method(&{ let mut d441 = rt::Dict::default();
rt::dict_put(&mut d441, rt::k(K + 176 /* haiku */).clone(), rt::k(K + 176 /* haiku */).clone())?;
rt::dict_put(&mut d441, rt::k(K + 178 /* limerick */).clone(), rt::k(K + 178 /* limerick */).clone())?;
rt::dict_put(&mut d441, rt::k(K + 200 /* rap */).clone(), rt::k(K + 200 /* rap */).clone())?;
rt::dict_put(&mut d441, rt::k(K + 201 /* song */).clone(), rt::k(K + 201 /* song */).clone())?;
rt::dict_put(&mut d441, rt::k(K + 202 /* story */).clone(), rt::k(K + 202 /* story */).clone())?;
V::dict(d441) }, "get", &[v_form.clone(), rt::k(K + 183 /* poem */).clone()], &[])?;
    return Ok(rt::rem(rt::k(K + 203), &V::tuple(vec![v_name.clone(), v_subject.clone(), v_name.clone()]))?);
}
static SIG__offer: rt::Sig = rt::Sig { name: "_offer", params: &["form", "subject"], positional: 2, vararg: false, kwarg: false };

/// The form's own answer about a thing, or None when the form has nothing for it.
pub fn _say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_form = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_subject = a[2].clone();
    let mut v_noun = a[3].clone();
    let mut v_known = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing_line = V::Undef;
    let mut v_lead = V::Undef;
    v_form = { let o442 = v_noun.clone(); if rt::truthy(&o442) { o442 } else { v_form.clone() } };
    v_known = { let o444 = V::Bool((rt::contains(&rt::g(n::G_FORMS), &v_form)? && rt::contains(&rt::index(&rt::g(n::G_FORMS), &v_form)?, &v_thing)?)); if rt::truthy(&o444) { o444 } else { { let o443 = V::Bool(rt::contains(&rt::g(n::G_POEMS), &v_thing)?); if rt::truthy(&o443) { o443 } else { V::Bool(rt::contains(&rt::g(n::G_PEOPLE), &v_thing)?) } } } };
    if (!rt::truthy(&v_known) && (rt::contains(&rt::g(n::G_ABSTRACT), &v_thing)? || (rt::truthy(&rt::slice(&rt::split(&v_subject)?, &V::Int(-1), &V::None, &V::None)?) && rt::contains(&rt::g(n::G_ABSTRACT), &rt::index(&rt::split(&v_subject)?, &V::Int(-1))?)?))) {
        return Ok(self::_offer(&[v_form.clone(), v_subject.clone()])?);
    }
    if rt::eq_str(&v_form, "haiku") {
        v_found = rt::get(&rt::g(n::G_HAIKU), &v_thing)?;
        return Ok(if rt::truthy(&v_found) { self::_lines(&[v_found.clone(), self::_lead(&[v_form.clone(), v_subject.clone()])?])? } else { V::None });
    }
    if !rt::contains(&rt::g(n::G_FORMS), &v_form)? {
        v_thing_line = rt::get(&rt::g(n::G_POEMS), &v_thing)?;
        v_lead = rt::rem(rt::k(K + 204 /* A rhyme about %s: */), &v_subject)?;
        if rt::truthy(&v_thing_line) {
            return Ok(self::_lines(&[v_thing_line.clone(), v_lead.clone()])?);
        }
        if rt::contains(&rt::g(n::G_PEOPLE), &v_thing)? {
            return Ok(self::_lines(&[rt::g(n::G_WARM_POEM), v_lead.clone()])?);
        }
        return Ok(self::_lines(&[V::list({ let mut l445: Vec<V> = Vec::new();
        for x446 in rt::iter(&rt::g(n::G_GENERIC_POEM))? {
        let v_one = x446;
        l445.push(rt::method(&v_one, "format", &[], &[("thing", v_thing.clone())])?);
        }
l445 }), v_lead.clone()])?);
    }
    if rt::contains(&rt::index(&rt::g(n::G_FORMS), &v_form)?, &v_thing)? {
        return Ok(self::_lines(&[rt::index(&rt::index(&rt::g(n::G_FORMS), &v_form)?, &v_thing)?, self::_lead(&[v_form.clone(), v_subject.clone()])?])?);
    }
    if (!rt::eq_str(&v_form, "limerick") && rt::contains(&rt::g(n::G_PEOPLE), &v_thing)?) {
        return Ok(self::_lines(&[rt::g(n::G_WARM_POEM), self::_lead(&[v_form.clone(), v_subject.clone()])?])?);
    }
    if rt::eq_str(&v_form, "limerick") {
        return Ok(self::_lines(&[V::list({ let mut l447: Vec<V> = Vec::new();
        for x448 in rt::iter(&rt::g(n::G_GENERIC_LIMERICK))? {
        let v_one = x448;
        l447.push(rt::method(&v_one, "format", &[], &[("thing", v_thing.clone())])?);
        }
l447 }), self::_lead(&[v_form.clone(), v_subject.clone()])?])?);
    }
    return Ok(self::_lines(&[V::list({ let mut l449: Vec<V> = Vec::new();
    for x450 in rt::iter(&rt::g(n::G_GENERIC_POEM))? {
    let v_one = x450;
    l449.push(rt::method(&v_one, "format", &[], &[("thing", v_thing.clone())])?);
    }
l449 }), self::_lead(&[v_form.clone(), v_subject.clone()])?])?);
}
static SIG__say: rt::Sig = rt::Sig { name: "_say", params: &["form", "thing", "subject", "noun"], positional: 4, vararg: false, kwarg: false };

/// The same line gets the same answer, and a different line gets a different one.
pub fn _picked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_choices = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_place = V::Undef;
    v_place = if rt::truthy(&v_clean) { rt::rem(&rt::b(B::sum, &[rt::generator({ let mut l451: Vec<V> = Vec::new();
    for x452 in rt::iter(&v_clean)? {
    let v_one = x452;
    l451.push(rt::b(B::ord, &[v_one.clone()], &[])?);
    }
l451 })], &[])?, &V::int(rt::len(&v_choices)?))? } else { V::Int(0) };
    return Ok(rt::index(&v_choices, &v_place)?);
}
static SIG__picked: rt::Sig = rt::Sig { name: "_picked", params: &["choices", "clean"], positional: 2, vararg: false, kwarg: false };

/// How a story for the child in the line is introduced.
pub fn _the_listener_lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_age = V::Undef;
    v_age = rt::b(B::re_search, &[rt::k(K + 205 /* \\b(\\d+|one|two|three|four|five|six|seven|eight|nine|ten)\\b */).clone(), v_clean.clone()], &[])?;
    return Ok(if !rt::truthy(&v_age) { rt::k(K + 206 /* A short one for a child */).clone() } else { rt::rem(rt::k(K + 207 /* A short one for a %s year old */), &rt::method(&v_age, "group", &[V::Int(1)], &[])?)? });
}
static SIG__the_listener_lead: rt::Sig = rt::Sig { name: "_the_listener_lead", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A story for the child named in the line, seeded by the line's own words.
pub fn _a_story_for_the_listener(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(rt::add(&rt::add(&self::_the_listener_lead(&[v_clean.clone()])?, rt::k(K + 208 /* :  */))?, &self::_picked(&[rt::g(n::G_CHILD_STORIES), v_clean.clone()])?)?);
}
static SIG__a_story_for_the_listener: rt::Sig = rt::Sig { name: "_a_story_for_the_listener", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A story for the child named in the line, about the thing that is also named.
pub fn _a_child_story_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_opening = V::Undef;
    v_opening = self::_picked(&[rt::g(n::G_CHILD_STORY_OPENINGS), rt::add(&v_clean, &v_thing)?])?;
    return Ok(rt::add(&rt::add(&self::_the_listener_lead(&[v_clean.clone()])?, rt::k(K + 208 /* :  */))?, &rt::method(&v_opening, "format", &[], &[("thing", v_thing.clone())])?)?);
}
static SIG__a_child_story_about: rt::Sig = rt::Sig { name: "_a_child_story_about", params: &["clean", "thing"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks for a story rather than reporting one.
pub fn _a_story_is_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_A_STORY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_THE_BOT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_STORY_ALREADY_HEARD), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NEW_ONE_ASKED_FOR), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_STORY_ALREADY_TOLD), "search", &[v_clean.clone()], &[])?)));
}
static SIG__a_story_is_asked_for: rt::Sig = rt::Sig { name: "_a_story_is_asked_for", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The words to take the subject from, which are not always the reading's own.
///
/// A follow-up is understood with the line it leans on folded in, and for "another one about a
/// ship" after "tell me a story about a lighthouse" the reading comes back as "another one about
/// a ship tell story": honest about what the chat is on, useless as a subject. The typed line is
/// the one that names the ship, so when the line asks for a second story the typed words are the
/// ones read - "A short story about a ship", not "A short story about a ship tell".
pub fn _the_line_to_read_for_a_story(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_typed = V::Undef;
    let mut v_clean = V::Undef;
    v_typed = rt::strip(&rt::str(&{ let o453 = rt::get(&{ let o455 = v_understood.clone(); if rt::truthy(&o455) { o455 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o453) { o453 } else { rt::k(K + 2 /*  */).clone() } }))?;
    v_clean = rt::str(&{ let o456 = rt::get(&{ let o458 = v_understood.clone(); if rt::truthy(&o458) { o458 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o456) { o456 } else { rt::k(K + 2 /*  */).clone() } });
    if (rt::truthy(&v_typed) && !rt::eq(&v_typed, &v_clean) && rt::truthy(&rt::method(&rt::g(n::G__SECOND_STORY), "search", &[rt::lower(&v_typed)?], &[])?)) {
        return Ok(v_typed.clone());
    }
    return Ok(v_clean.clone());
}
static SIG__the_line_to_read_for_a_story: rt::Sig = rt::Sig { name: "_the_line_to_read_for_a_story", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the last thing the bot said was a story, which is what "one more" points at.
pub fn _the_story_was_just_told(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    'l463: for x459 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o460 = rt::get(&{ let o462 = v_memory.clone(); if rt::truthy(&o462) { o462 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 125 /* turns */))?; if rt::truthy(&o460) { o460 } else { V::list(vec![]) } }], &[])?], &[])?)? {
        v_turn = x459;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l463;
        }
        v_said = rt::str(&{ let o464 = rt::get(&v_turn, rt::k(K + 163 /* bot */))?; if rt::truthy(&o464) { o464 } else { rt::k(K + 2 /*  */).clone() } });
        if rt::truthy(&v_said) {
            return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 209 /* \\bstory\\b */).clone(), v_said.clone(), V::Int(2)], &[])?)));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_story_was_just_told: rt::Sig = rt::Sig { name: "_the_story_was_just_told", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when what follows "about" is a placeholder rather than a thing.
pub fn _a_placeholder_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&v_subject)?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G__PLACEHOLDER_SUBJECT), &rt::lower(&rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 210 /* .,!?;:'\" */).clone()], &[])?)?)?));
}
static SIG__a_placeholder_word: rt::Sig = rt::Sig { name: "_a_placeholder_word", params: &["subject"], positional: 1, vararg: false, kwarg: false };

/// True for a line that reports the form rather than asking for one.
pub fn _a_report_of_the_habit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o465 = v_clean.clone(); if rt::truthy(&o465) { o465 } else { rt::k(K + 2 /*  */).clone() } });
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_REPORTS_ON_A_FORM), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_ONE), "search", &[v_line.clone()], &[])?))));
}
static SIG__a_report_of_the_habit: rt::Sig = rt::Sig { name: "_a_report_of_the_habit", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the person's own last line reported a form rather than asking for one.
pub fn _the_last_line_reported_a_form(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = V::list({ let mut l466: Vec<V> = Vec::new();
    for x467 in rt::iter(&{ let o468 = rt::get(&{ let o470 = v_memory.clone(); if rt::truthy(&o470) { o470 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 125 /* turns */))?; if rt::truthy(&o468) { o468 } else { V::list(vec![]) } })? {
    let v_one = x467;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l466.push(v_one.clone());
    }
l466 });
    'l472: for x471 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x471;
        v_said = rt::str(&{ let o473 = rt::get(&v_turn, rt::k(K + 126 /* user */))?; if rt::truthy(&o473) { o473 } else { rt::k(K + 2 /*  */).clone() } });
        if !rt::truthy(&v_said) {
            continue 'l472;
        }
        if (!rt::truthy(&rt::strip(&rt::str(&{ let o474 = rt::get(&v_turn, rt::k(K + 163 /* bot */))?; if rt::truthy(&o474) { o474 } else { rt::k(K + 2 /*  */).clone() } }))?) && rt::is(&v_turn, &rt::index(&v_turns, &V::Int(-1))?)) {
            continue 'l472;
        }
        return Ok(self::_a_report_of_the_habit(&[v_said.clone()])?);
    }
    return Ok(V::Bool(false));
}
static SIG__the_last_line_reported_a_form: rt::Sig = rt::Sig { name: "_the_last_line_reported_a_form", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What the form's own module says to a line that reports the habit, or None.
pub fn _a_report_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_form = V::Undef;
    let mut v_name = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_once = V::Undef;
    if !rt::truthy(&self::_a_report_of_the_habit(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_line = rt::str(&{ let o475 = v_clean.clone(); if rt::truthy(&o475) { o475 } else { rt::k(K + 2 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_BESIDE_THE_REPORT), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_READING_ROUTINE), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_MAKING_UP), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_form = rt::k(K + 202 /* story */).clone();
    'l477: for x476 in rt::iter(&rt::g(n::G__A_FORM_IN_THE_REPORT))? {
        let w478 = x476;
        let u478 = rt::unpack(&w478, 2)?;
        v_name = u478[0].clone();
        v_shape = u478[1].clone();
        if rt::truthy(&rt::method(&v_shape, "search", &[v_line.clone()], &[])?) {
            v_form = v_name.clone();
            break 'l477;
        }
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_REPEATED_REPORT), "search", &[v_line.clone()], &[])?) {
        v_once = rt::get(&rt::g(n::G_REPORT_ONCE_BACK), &v_form)?;
        if rt::truthy(&v_once) {
            return Ok(self::_picked(&[v_once.clone(), v_line.clone()])?);
        }
        return Ok(rt::rem(&self::_picked(&[rt::g(n::G_REPORT_ONCE_GENERIC), v_line.clone()])?, &v_form)?);
    }
    return Ok(self::_picked(&[rt::index(&rt::g(n::G_REPORT_BACK), &v_form)?, v_line.clone()])?);
}
static SIG__a_report_answered: rt::Sig = rt::Sig { name: "_a_report_answered", params: &["clean", "understood"], positional: 2, vararg: false, kwarg: false };

/// A very short story about the thing named, or about a small thing if none is named.
pub fn _story(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_named = V::Undef;
    let mut v_child_thing = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_opening = V::Undef;
    v_clean = self::_the_line_to_read_for_a_story(&[v_understood.clone()])?;
    if rt::truthy(&self::_a_report_of_the_habit(&[v_clean.clone()])?) {
        return Ok(self::_a_report_answered(&[v_clean.clone(), v_understood.clone()])?);
    }
    if (rt::truthy(&self::_the_last_line_reported_a_form(&[v_memory.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_ONE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__SECOND_STORY), "match", &[rt::strip(&rt::str(&{ let o479 = rt::get(&{ let o481 = v_understood.clone(); if rt::truthy(&o481) { o481 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 211 /* plain */))?; if rt::truthy(&o479) { o479 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)) {
        return Ok(V::None);
    }
    v_typed = rt::str(&{ let o485 = rt::get(&{ let o487 = v_understood.clone(); if rt::truthy(&o487) { o487 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 211 /* plain */))?; if rt::truthy(&o485) { o485 } else { { let o482 = rt::get(&{ let o484 = v_understood.clone(); if rt::truthy(&o484) { o484 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o482) { o482 } else { rt::k(K + 2 /*  */).clone() } } } });
    if (rt::truthy(&v_typed) && !rt::eq(&v_typed, &v_clean) && !rt::truthy(&rt::method(&rt::g(n::G__A_STORY_WORD), "search", &[v_typed.clone()], &[])?)) {
        if (!rt::truthy(&rt::method(&rt::g(n::G__SECOND_STORY), "match", &[rt::strip(&v_typed)?], &[])?) || !rt::truthy(&self::_the_story_was_just_told(&[v_memory.clone()])?)) {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_STORY_WORD), "search", &[v_clean.clone()], &[])?) {
        if !rt::truthy(&rt::method(&rt::g(n::G__SECOND_STORY), "match", &[rt::strip(&v_clean)?], &[])?) {
            return Ok(V::None);
        }
        if !rt::truthy(&self::_the_story_was_just_told(&[v_memory.clone()])?) {
            return Ok(V::None);
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_ABOUT_A_STORY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_STORY_ALREADY_HEARD), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_A_STORY), "search", &[v_clean.clone()], &[])?)) {
        return Ok(self::_picked(&[rt::g(n::G_HEARD_IT_ALREADY), v_clean.clone()])?);
    }
    if !rt::truthy(&self::_a_story_is_asked_for(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_LISTENER_IS_NAMED), "search", &[v_clean.clone()], &[])?) {
        v_named = rt::b(B::re_search, &[rt::k(K + 212 /* \\b(?:about|of|on|regarding)\\s+(?P<subject>\\S.*)$ */).clone(), v_clean.clone()], &[])?;
        if (!rt::truthy(&v_named) || rt::truthy(&self::_a_placeholder_word(&[rt::method(&v_named, "group", &[rt::k(K + 213 /* subject */).clone()], &[])?])?)) {
            return Ok(self::_a_story_for_the_listener(&[v_clean.clone()])?);
        }
        v_child_thing = self::_thing(&[rt::method(&v_named, "group", &[V::Int(0)], &[])?])?;
        if (rt::truthy(&v_child_thing) && !rt::truthy(&self::_a_placeholder_word(&[v_child_thing.clone()])?)) {
            return Ok(self::_a_child_story_about(&[v_clean.clone(), v_child_thing.clone()])?);
        }
        return Ok(self::_a_story_for_the_listener(&[v_clean.clone()])?);
    }
    v_thing = { let o488 = self::_thing(&[v_clean.clone()])?; if rt::truthy(&o488) { o488 } else { rt::g(n::G_GENERIC_STORY_THING) } };
    if rt::truthy(&self::_a_placeholder_word(&[v_thing.clone()])?) {
        v_thing = rt::g(n::G_GENERIC_STORY_THING);
    }
    v_subject = self::_subject(&[v_clean.clone()])?;
    if (rt::truthy(&v_subject) && rt::truthy(&self::_a_placeholder_word(&[v_subject.clone()])?)) {
        v_subject = V::None;
    }
    if (rt::contains(&rt::g(n::G_ABSTRACT), &v_thing)? && rt::truthy(&v_subject)) {
        return Ok(self::_offer(&[rt::k(K + 202 /* story */).clone(), v_subject.clone()])?);
    }
    v_lead = if rt::truthy(&v_subject) { rt::method(&rt::index(&rt::g(n::G_STORY_LEADING), rt::k(K + 202 /* story */))?, "format", &[], &[("subject", v_subject.clone())])? } else { rt::k(K + 214 /* Here is one, made up on the spot: */).clone() };
    v_opening = self::_the_opening_not_said_yet(&[v_thing.clone(), v_memory.clone(), v_clean.clone()])?;
    return Ok(rt::add(&rt::add(&v_lead, rt::k(K + 191 /* \n */))?, &v_opening)?);
}
static SIG__story: rt::Sig = rt::Sig { name: "_story", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The opening for `thing`, unless it is already on the screen: then the next one.
///
/// "tell me a story about a cat" then "another one about a cat" was the same story twice,
/// and the composer framed the second one "Same answer, and it covers this" - which is what
/// a machine says. A second story is another story, so the openings rotate past the ones this
/// chat has already been told, and only come back round when all of them have been used.
pub fn _the_opening_not_said_yet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_start = V::Undef;
    let mut v_told = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_step = V::Undef;
    let mut v_one = V::Undef;
    v_start = if rt::truthy(&v_thing) { rt::rem(&rt::b(B::sum, &[rt::generator({ let mut l489: Vec<V> = Vec::new();
    for x490 in rt::iter(&v_thing)? {
    let v_one = x490;
    l489.push(rt::b(B::ord, &[v_one.clone()], &[])?);
    }
l489 })], &[])?, &V::int(rt::len(&rt::g(n::G_STORY_OPENINGS))?))? } else { V::Int(0) };
    v_told = rt::join(rt::k(K + 0 /*   */), { let mut l491: Vec<V> = Vec::new();
    for x492 in rt::iter(&{ let o493 = rt::get(&{ let o495 = v_memory.clone(); if rt::truthy(&o495) { o495 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 125 /* turns */))?; if rt::truthy(&o493) { o493 } else { V::list(vec![]) } })? {
    let v_turn = x492;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l491.push(rt::str(&{ let o496 = rt::get(&v_turn, rt::k(K + 163 /* bot */))?; if rt::truthy(&o496) { o496 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l491 })?;
    v_filled = rt::b(B::dict, &[], &{ let mut w497: Vec<(&'static str, V)> = Vec::new(); w497.push(("thing", v_thing.clone())); w497.extend(rt::keywords(&self::_article_for(&[v_thing.clone(), rt::default(n::G__article_for, 1), v_clean.clone()])?)?); w497 })?;
    'l499: for x498 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&rt::g(n::G_STORY_OPENINGS))?)], &[])?)? {
        v_step = x498;
        v_one = rt::method(&rt::index(&rt::g(n::G_STORY_OPENINGS), &rt::rem(&rt::add(&v_start, &v_step)?, &V::int(rt::len(&rt::g(n::G_STORY_OPENINGS))?))?)?, "format", &[], &{ let mut w500: Vec<(&'static str, V)> = Vec::new(); w500.extend(rt::keywords(&v_filled)?); w500 })?;
        if !rt::contains(&v_told, &rt::index(&rt::method(&v_one, "split", &[rt::k(K + 191 /* \n */).clone(), V::Int(1)], &[])?, &V::Int(0))?)? {
            return Ok(v_one.clone());
        }
    }
    return Ok(rt::method(&rt::index(&rt::g(n::G_STORY_OPENINGS), &v_start)?, "format", &[], &{ let mut w501: Vec<(&'static str, V)> = Vec::new(); w501.extend(rt::keywords(&v_filled)?); w501 })?);
}
static SIG__the_opening_not_said_yet: rt::Sig = rt::Sig { name: "_the_opening_not_said_yet", params: &["thing", "memory", "clean"], positional: 3, vararg: false, kwarg: false };

/// Four lines of rap about the thing named, with the rhyme words fixed in the template.
pub fn _rap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_lead = V::Undef;
    v_clean = { let o502 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o502) { o502 } else { rt::k(K + 2 /*  */).clone() } };
    if rt::truthy(&self::_a_report_of_the_habit(&[v_clean.clone()])?) {
        return Ok(self::_a_report_answered(&[v_clean.clone(), v_understood.clone()])?);
    }
    if rt::truthy(&self::_named_nothing(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_thing = { let o503 = self::_thing(&[v_clean.clone()])?; if rt::truthy(&o503) { o503 } else { rt::index(&rt::g(n::G_NO_THING_IN_A_VERSE), rt::k(K + 200 /* rap */))? } };
    v_subject = { let o504 = self::_subject(&[v_clean.clone()])?; if rt::truthy(&o504) { o504 } else { v_thing.clone() } };
    if rt::contains(&rt::g(n::G_ABSTRACT), &v_thing)? {
        return Ok(self::_offer(&[rt::k(K + 200 /* rap */).clone(), v_subject.clone()])?);
    }
    v_lines = V::list({ let mut l505: Vec<V> = Vec::new();
    for x506 in rt::iter(&rt::g(n::G_GENERIC_RAP))? {
    let v_one = x506;
    l505.push(rt::method(&v_one, "format", &[], &{ let mut w507: Vec<(&'static str, V)> = Vec::new(); w507.push(("thing", v_thing.clone())); w507.extend(rt::keywords(&self::_article_for(&[v_thing.clone(), rt::default(n::G__article_for, 1), v_clean.clone()])?)?); w507 })?);
    }
l505 });
    v_lead = if rt::truthy(&self::_subject(&[v_clean.clone()])?) { rt::method(&rt::index(&rt::g(n::G_STORY_LEADING), rt::k(K + 200 /* rap */))?, "format", &[], &[("subject", v_subject.clone())])? } else { rt::index(&rt::g(n::G_NO_SUBJECT_LEADING), rt::k(K + 200 /* rap */))? };
    return Ok(self::_lines(&[v_lines.clone(), v_lead.clone()])?);
}
static SIG__rap: rt::Sig = rt::Sig { name: "_rap", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A verse and a chorus about the thing named.
pub fn _song(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_lead = V::Undef;
    v_clean = { let o508 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o508) { o508 } else { rt::k(K + 2 /*  */).clone() } };
    if rt::truthy(&self::_a_report_of_the_habit(&[v_clean.clone()])?) {
        return Ok(self::_a_report_answered(&[v_clean.clone(), v_understood.clone()])?);
    }
    if rt::truthy(&self::_named_nothing(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_thing = { let o509 = self::_thing(&[v_clean.clone()])?; if rt::truthy(&o509) { o509 } else { rt::index(&rt::g(n::G_NO_THING_IN_A_VERSE), rt::k(K + 201 /* song */))? } };
    v_subject = { let o510 = self::_subject(&[v_clean.clone()])?; if rt::truthy(&o510) { o510 } else { v_thing.clone() } };
    if rt::contains(&rt::g(n::G_ABSTRACT), &v_thing)? {
        return Ok(self::_offer(&[rt::k(K + 201 /* song */).clone(), v_subject.clone()])?);
    }
    v_lead = if rt::truthy(&self::_subject(&[v_clean.clone()])?) { rt::method(&rt::index(&rt::g(n::G_STORY_LEADING), rt::k(K + 201 /* song */))?, "format", &[], &[("subject", v_subject.clone())])? } else { rt::index(&rt::g(n::G_NO_SUBJECT_LEADING), rt::k(K + 201 /* song */))? };
    return Ok(rt::add(&rt::add(&v_lead, rt::k(K + 191 /* \n */))?, &rt::method(&rt::g(n::G_GENERIC_SONG), "format", &[], &{ let mut w511: Vec<(&'static str, V)> = Vec::new(); w511.push(("thing", v_thing.clone())); w511.extend(rt::keywords(&self::_article_for(&[v_thing.clone(), rt::default(n::G__article_for, 1), v_clean.clone()])?)?); w511 })?)?);
}
static SIG__song: rt::Sig = rt::Sig { name: "_song", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A name to put in a story, with the rule that makes one easy to choose.
pub fn _character_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::str(&{ let o512 = rt::get(&{ let o514 = v_understood.clone(); if rt::truthy(&o514) { o514 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o512) { o512 } else { rt::k(K + 2 /*  */).clone() } });
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 215 /* \\b(?:villain|villainess|baddie|antagonist|hero|heroine)\\b */).clone(), v_clean.clone(), V::Int(2)], &[])?) {
        return Ok(rt::index(&rt::g(n::G_CHARACTER_NAME_RULES), &V::Int(1))?);
    }
    return Ok(self::_picked(&[rt::g(n::G_CHARACTER_NAME_RULES), v_clean.clone()])?);
}
static SIG__character_name: rt::Sig = rt::Sig { name: "_character_name", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Three nicknames, two words each, in the same order every time for the same line.
pub fn _nickname(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_picks = V::Undef;
    let mut v_step = V::Undef;
    let mut v_first = V::Undef;
    let mut v_last = V::Undef;
    v_clean = { let o515 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o515) { o515 } else { rt::k(K + 2 /*  */).clone() } };
    v_picks = V::list(vec![]);
    'l517: for x516 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v_step = x516;
        v_first = rt::index(&rt::g(n::G_NICK_FIRST), &rt::rem(&rt::add(&rt::b(B::sum, &[rt::generator({ let mut l518: Vec<V> = Vec::new();
        for x519 in rt::iter(&v_clean)? {
        let v_one = x519;
        l518.push(rt::b(B::ord, &[v_one.clone()], &[])?);
        }
l518 })], &[])?, &rt::mul(&v_step, &V::Int(3))?)?, &V::int(rt::len(&rt::g(n::G_NICK_FIRST))?))?)?;
        v_last = rt::index(&rt::g(n::G_NICK_LAST), &rt::rem(&rt::add(&rt::floor_div(&rt::b(B::sum, &[rt::generator({ let mut l520: Vec<V> = Vec::new();
        for x521 in rt::iter(&v_clean)? {
        let v_one = x521;
        l520.push(rt::b(B::ord, &[v_one.clone()], &[])?);
        }
l520 })], &[])?, &V::Int(7))?, &rt::mul(&v_step, &V::Int(5))?)?, &V::int(rt::len(&rt::g(n::G_NICK_LAST))?))?)?;
        let _ = rt::method(&v_picks, "append", &[rt::rem(rt::k(K + 161 /* %s %s */), &V::tuple(vec![v_first.clone(), v_last.clone()]))?], &[])?;
    }
    return Ok(rt::rem(rt::k(K + 216), &V::tuple(vec![rt::index(&v_picks, &V::Int(0))?, rt::index(&v_picks, &V::Int(1))?, rt::index(&v_picks, &V::Int(2))?]))?);
}
static SIG__nickname: rt::Sig = rt::Sig { name: "_nickname", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The subject of a "one more about X" ask: "" when the line is not one, None for a bare one.
///
/// A bare "one more" is a second one with no subject, so it comes back as None and the caller
/// writes the same form again about something of its own choosing. The typed line is `plain` on
/// most turns, but a follow-up the reading has rewritten keeps its own words in `text` and the
/// folded line in `plain` ("write me a limerick about a one more about a dog"), and the folded
/// line cannot match a pattern anchored at both ends; every field is tried until one is the line.
pub fn _the_second_one_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_field = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_found = V::Undef;
    'l523: for x522 in rt::iter(rt::k(K + 217))? {
        v_field = x522;
        v_typed = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o524 = rt::get(&{ let o526 = v_understood.clone(); if rt::truthy(&o526) { o526 } else { V::dict(rt::Dict::default()) } }, &v_field)?; if rt::truthy(&o524) { o524 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
        if (!rt::truthy(&v_typed) || rt::truthy(&rt::method(&rt::g(n::G__NOT_A_VERSE_ASK), "search", &[v_typed.clone()], &[])?)) {
            continue 'l523;
        }
        v_found = rt::method(&rt::g(n::G__A_SECOND_ONE), "match", &[v_typed.clone()], &[])?;
        if rt::truthy(&v_found) {
            return Ok({ let o527 = rt::method(&{ let o528 = rt::method(&v_found, "group", &[V::Int(1)], &[])?; if rt::truthy(&o528) { o528 } else { rt::k(K + 2 /*  */).clone() } }, "strip", &[rt::k(K + 218 /*  .,!? */).clone()], &[])?; if rt::truthy(&o527) { o527 } else { V::None } });
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_second_one_asked_for: rt::Sig = rt::Sig { name: "_the_second_one_asked_for", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// "Another one", or "do one about the sea", after a poem: the same form, a new subject.
///
/// A follow-up like this carries no form word of its own ("can you do one about the sea"), so
/// the form has to come from the last exchange, which is the one thing the poem had that the
/// question does not. A story, a rap and a song are written the same way: "one more about a dog"
/// after a story is another story, and it used to be read as "one more" and handed the words
/// "more tell story" as its subject.
pub fn _another_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_form = V::Undef;
    let mut v_second = V::Undef;
    let mut v_writer = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_brighter = V::Undef;
    let mut v_calmer = V::Undef;
    let mut v_key = V::Undef;
    let mut v_lead = V::Undef;
    v_form = self::_the_form_last_time(&[v_memory.clone()])?;
    if !rt::truthy(&v_form) {
        return Ok(V::None);
    }
    v_second = self::_the_second_one_asked_for(&[v_understood.clone()])?;
    v_writer = rt::get(&rt::namespace(ID)?, &rt::method(&rt::g(n::G__ANOTHER_FORM), "get", &[v_form.clone(), rt::k(K + 2 /*  */).clone()], &[])?)?;
    if (!rt::eq_str(&v_second, "") && rt::truthy(&v_writer)) {
        v_asked = if rt::truthy(&v_second) { rt::rem(rt::k(K + 219 /* a %s about %s */), &V::tuple(vec![v_form.clone(), v_second.clone()]))? } else { rt::rem(rt::k(K + 220 /* a %s */), &v_form)? };
        v_said = rt::call(&v_writer.clone(), &[v_memory.clone(), { let mut d529 = rt::Dict::default();
rt::dict_put(&mut d529, rt::k(K + 4 /* clean */).clone(), v_asked.clone())?;
rt::dict_put(&mut d529, rt::k(K + 7 /* text */).clone(), v_asked.clone())?;
V::dict(d529) }], &[])?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    v_clean = { let o530 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o530) { o530 } else { rt::k(K + 2 /*  */).clone() } };
    v_thing = self::_thing(&[v_clean.clone()])?;
    if rt::truthy(&v_thing) {
        return Ok(self::_say(&[v_form.clone(), v_thing.clone(), self::_subject(&[v_clean.clone()])?, V::None])?);
    }
    v_brighter = rt::b(B::re_search, &[rt::k(K + 221 /* happ|bright|cheer|funny|nicer|lighter|lift */).clone(), v_clean.clone()], &[])?;
    v_calmer = { let o531 = v_brighter.clone(); if rt::truthy(&o531) { o531 } else { rt::b(B::re_search, &[rt::k(K + 222 /* calm|quiet|sooth|gentl|soft|slower|easier */).clone(), v_clean.clone()], &[])? } };
    if !rt::truthy(&v_calmer) {
        return Ok(V::None);
    }
    'l533: for x532 in rt::iter(&if rt::truthy(&v_brighter) { rt::g(n::G_BRIGHT) } else { rt::g(n::G_CALM) })? {
        v_key = x532;
        if rt::contains(&rt::method(&rt::g(n::G_FORMS), "get", &[v_form.clone(), V::dict(rt::Dict::default())], &[])?, &v_key)? {
            v_lead = if rt::truthy(&v_brighter) { rt::k(K + 223 /* Something brighter, then. */).clone() } else { rt::k(K + 224 /* Something quieter, then. */).clone() };
            return Ok(self::_lines(&[rt::index(&rt::index(&rt::g(n::G_FORMS), &v_form)?, &v_key)?, v_lead.clone()])?);
        }
    }
    return Ok(V::None);
}
static SIG__another_one: rt::Sig = rt::Sig { name: "_another_one", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Something to write on the team sheet, with the joke only when the team is a quiz team.
pub fn _quiz_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_seed = V::Undef;
    let mut v_names = V::Undef;
    let mut v_picks = V::Undef;
    v_clean = { let o535 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o535) { o535 } else { rt::k(K + 2 /*  */).clone() } };
    v_seed = { let o536 = rt::b(B::sum, &[rt::generator({ let mut l537: Vec<V> = Vec::new();
    for x538 in rt::iter(&v_clean)? {
    let v_one = x538;
    l537.push(rt::b(B::ord, &[v_one.clone()], &[])?);
    }
l537 })], &[])?; if rt::truthy(&o536) { o536 } else { V::Int(1) } };
    v_names = if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 225 /* \\b(?:quiz|trivia)\\b */).clone(), v_clean.clone()], &[])?) { rt::g(n::G_QUIZ_NAMES) } else { rt::g(n::G_TEAM_NAMES) };
    v_picks = V::list({ let mut l539: Vec<V> = Vec::new();
    for x540 in rt::iter(rt::k(K + 226))? {
    let v_step = x540;
    l539.push(rt::index(&v_names, &rt::rem(&rt::add(&v_seed, &v_step)?, &V::int(rt::len(&v_names)?))?)?);
    }
l539 });
    return Ok(rt::rem(rt::k(K + 227), &V::tuple(vec![rt::index(&v_picks, &V::Int(0))?, rt::index(&v_picks, &V::Int(1))?, rt::index(&v_picks, &V::Int(2))?]))?);
}
static SIG__quiz_name: rt::Sig = rt::Sig { name: "_quiz_name", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the thing a verse would be about is a thing the line says was already tried.
///
/// "we tried a bath n a story" at bedtime came back as a story made up on the spot: the word
/// "story" is a request to every reader that offers one, and the one line where it is not is the
/// line that says the story was already tried. The reading hands over the words of the attempt
/// (understanding/attempts.py), so an offer of one of them can stand down and let the line be
/// answered as a report.
pub fn _asked_for_what_they_already_tried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_things = a[1].clone();
    let mut v_tried = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_word = V::Undef;
    v_tried = rt::get(&v_understood, rt::k(K + 228 /* tried */))?;
    if (!rt::isa(&v_tried, &[B::list]) || !rt::truthy(&v_tried)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::understanding::attempts::asks_for_one_more(&[rt::get(&v_understood, rt::k(K + 229 /* norm */))?])?) {
        return Ok(V::Bool(false));
    }
    v_tried = V::set({ let mut t541 = rt::Set::default();
    for x542 in rt::iter(&v_tried)? {
    let v_word = x542;
    let y541 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t541, y541)?;
    }
t541 });
    'l544: for x543 in rt::iter(&v_things)? {
        v_thing = x543;
        'l547: for x545 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 93 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o546 = v_thing.clone(); if rt::truthy(&o546) { o546 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)? {
            v_word = x545;
            if rt::contains(&v_tried, &v_word)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asked_for_what_they_already_tried: rt::Sig = rt::Sig { name: "_asked_for_what_they_already_tried", params: &["understood"], positional: 1, vararg: true, kwarg: false };

/// The verse, then the one thing the template cannot know, asked for by name.
pub fn _with_the_detail_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_build = a[0].clone();
    let mut v_form = a[1].clone();
    let mut v_names = V::Undef;
    let mut v_answer = V::Undef;
    v_names = if rt::contains(&rt::g(n::G__THE_FORM_NAMED), &v_form)? { rt::index(&rt::g(n::G__THE_FORM_NAMED), &v_form)? } else { V::tuple(vec![v_form.clone(), rt::add(&v_form, rt::k(K + 90 /* s */))?]) };
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_build = v_build.clone(); let v_form = v_form.clone(); let v_names = v_names.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reply = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_words = V::Undef;
    if rt::truthy(&rt::call(&rt::g(n::G__asked_for_what_they_already_tried), &{ let mut i548: Vec<V> = Vec::new();
i548.push(v_understood.clone());
i548.extend(rt::collect(&v_names)?); i548 }, &[])?) {
        return Ok(V::None);
    }
    v_reply = rt::call(&v_build.clone(), &[v_memory.clone(), v_understood.clone()], &[])?;
    if !rt::truthy(&v_reply) {
        return Ok(v_reply.clone());
    }
    v_clean = { let o549 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o549) { o549 } else { rt::k(K + 2 /*  */).clone() } };
    if rt::truthy(&self::_a_report_of_the_habit(&[v_clean.clone()])?) {
        return Ok(v_reply.clone());
    }
    v_subject = { let o550 = self::_subject(&[v_clean.clone()])?; if rt::truthy(&o550) { o550 } else { rt::k(K + 2 /*  */).clone() } };
    v_thing = { let o551 = self::_thing(&[v_clean.clone()])?; if rt::truthy(&o551) { o551 } else { rt::k(K + 2 /*  */).clone() } };
    v_words = rt::slice(&rt::split(&v_subject)?, &V::Int(-1), &V::None, &V::None)?;
    if (rt::contains(&rt::g(n::G__OFFERED), &v_thing)? || (rt::truthy(&v_words) && rt::contains(&rt::g(n::G__OFFERED), &rt::index(&v_words, &V::Int(0))?)?)) {
        v_reply = rt::add(&v_reply, &rt::method(&rt::g(n::G__OFFER_TAIL), "format", &[], &[("form", v_form.clone())])?)?;
    }
    return Ok(v_reply.clone());
}) };
    return Ok(v_answer.clone());
}
static SIG__with_the_detail_asked_for: rt::Sig = rt::Sig { name: "_with_the_detail_asked_for", params: &["build", "form"], positional: 2, vararg: false, kwarg: false };

/// The form's own writer, with a second-one ask ("one more about a dog") read first.
///
/// Which entry a second-one line reaches first is not what decides the form: the row for a
/// limerick answers "one more about a dog" after a limerick from the folded reading and makes it
/// "A limerick about a one more", while the row for a story answers a second haiku as readily as
/// a second story. The form read off the last reply is the one that answers, and a bare "one
/// more" is written the same way about something the writer chooses.
pub fn _a_second_one_read_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_writer = a[0].clone();
    let mut v_form = a[1].clone();
    let mut v_write = V::Undef;
    v_write = { static SIG: rt::Sig = rt::Sig { name: "write", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_form = v_form.clone(); let v_writer = v_writer.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_second = V::Undef;
    let mut v_chosen = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    v_second = self::_the_second_one_asked_for(&[v_understood.clone()])?;
    if !rt::eq_str(&v_second, "") {
        v_chosen = self::_the_form_last_time(&[v_memory.clone()])?;
        if (rt::truthy(&v_chosen) && !rt::eq(&v_chosen, &v_form) && rt::contains(&rt::g(n::G__ANOTHER_FORM), &v_chosen)?) {
            v_asked = if rt::truthy(&v_second) { rt::rem(rt::k(K + 219 /* a %s about %s */), &V::tuple(vec![v_chosen.clone(), v_second.clone()]))? } else { rt::rem(rt::k(K + 220 /* a %s */), &v_chosen)? };
            return Ok(rt::call(&rt::index(&rt::namespace(ID)?, &rt::index(&rt::g(n::G__ANOTHER_FORM), &v_chosen)?)?, &[v_memory.clone(), { let mut d552 = rt::Dict::default();
rt::dict_put(&mut d552, rt::k(K + 4 /* clean */).clone(), v_asked.clone())?;
rt::dict_put(&mut d552, rt::k(K + 7 /* text */).clone(), v_asked.clone())?;
V::dict(d552) }], &[])?);
        }
        v_asked = if rt::truthy(&v_second) { rt::rem(rt::k(K + 219 /* a %s about %s */), &V::tuple(vec![v_form.clone(), v_second.clone()]))? } else { rt::rem(rt::k(K + 220 /* a %s */), &v_form)? };
        v_said = rt::call(&v_writer.clone(), &[v_memory.clone(), { let mut d553 = rt::Dict::default();
rt::dict_put(&mut d553, rt::k(K + 4 /* clean */).clone(), v_asked.clone())?;
rt::dict_put(&mut d553, rt::k(K + 7 /* text */).clone(), v_asked.clone())?;
V::dict(d553) }], &[])?;
        return Ok(if rt::truthy(&v_said) { v_said.clone() } else { if rt::is_none(&v_second) { V::None } else { rt::call(&v_writer.clone(), &[v_memory.clone(), v_understood.clone()], &[])? } });
    }
    return Ok(rt::call(&v_writer.clone(), &[v_memory.clone(), v_understood.clone()], &[])?);
}) };
    return Ok(v_write.clone());
}
static SIG__a_second_one_read_first: rt::Sig = rt::Sig { name: "_a_second_one_read_first", params: &["writer", "form"], positional: 2, vararg: false, kwarg: false };

/// False when the country word in the line is a verb, a modifier or a thing.
pub fn _a_country_is_a_country(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    v_words = V::list({ let mut l554: Vec<V> = Vec::new();
    for x555 in rt::iter(&{ let o556 = rt::get(&v_understood, rt::k(K + 145 /* words */))?; if rt::truthy(&o556) { o556 } else { rt::k(K + 144).clone() } })? {
    let v_w = x555;
    l554.push(rt::lower(&v_w)?);
    }
l554 });
    'l558: for x557 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?], &[])?)? {
        let w559 = x557;
        let u559 = rt::unpack(&w559, 2)?;
        v_i = u559[0].clone();
        v_word = u559[1].clone();
        if !rt::contains(&rt::g(n::G_CINEMA), &v_word)? {
            continue 'l558;
        }
        v_after = rt::index(&v_words, &rt::add(&v_i, &V::Int(1))?)?;
        if rt::contains(&rt::g(n::G__COUNTRY_AFTER_A_LITTLE_WORD), &v_after)? {
            return Ok(V::Bool(false));
        }
        if rt::contains(&rt::g(n::G__COUNTRY_BEFORE_A_THING), &v_after)? {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__a_country_is_a_country: rt::Sig = rt::Sig { name: "_a_country_is_a_country", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Every way a line can name this shelf: the key, its plural, and how the shelf says it.
pub fn _kind_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_label = V::Undef;
    let mut v_said_as = V::Undef;
    let mut v__rows = V::Undef;
    let mut v_words = V::Undef;
    let w560 = rt::method(&rt::g(n::G_FILM_KINDS), "get", &[v_kind.clone(), rt::k(K + 230).clone()], &[])?;
    let u560 = rt::unpack(&w560, 3)?;
    v_label = u560[0].clone();
    v_said_as = u560[1].clone();
    v__rows = u560[2].clone();
    v_words = rt::set(vec![v_kind.clone(), rt::add(&v_kind, rt::k(K + 90 /* s */))?, v_label.clone(), rt::add(&v_label, rt::k(K + 90 /* s */))?, v_said_as.clone()])?;
    return Ok(rt::freeze({ let mut t561 = rt::Set::default();
    for x562 in rt::iter(&v_words)? {
    let v_word = x562;
    if !rt::truthy(&v_word) { continue; }
    let y561 = v_word.clone();
    rt::set_put(&mut t561, y561)?;
    }
t561 }));
}
static SIG__kind_words: rt::Sig = rt::Sig { name: "_kind_words", params: &["kind"], positional: 1, vararg: false, kwarg: false };

/// The guard on the subject picks: a subject turned down is asking the other row.
pub fn _the_subject_is_wanted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    'l564: for x563 in rt::iter(&self::_own_texts(&[v_understood.clone()])?)? {
        v_text = x563;
        if rt::truthy(&self::_a_word_is_turned_down(&[v_text.clone(), rt::b(B::tuple, &[rt::g(n::G_SHOW_SUBJECT_NAMES)], &[])?, rt::g(n::G_KIND_REFUSED_AFTER)])?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__the_subject_is_wanted: rt::Sig = rt::Sig { name: "_the_subject_is_wanted", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The guard on the documentary shelf: a documentary turned down is asking the other row.
///
/// "documentary" is a medium and not one of SHOW_SUBJECT_NAMES, so the shared guard above never
/// read it as a subject: "i dont want to watch a documentary" was answered with three
/// documentaries. The word is turned down in the same shapes as any other subject, so it is read
/// with the same reader.
pub fn _a_documentary_is_wanted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    'l566: for x565 in rt::iter(&self::_own_texts(&[v_understood.clone()])?)? {
        v_text = x565;
        if rt::truthy(&self::_a_word_is_turned_down(&[v_text.clone(), rt::g(n::G_DOCUMENTARY_WORDS), rt::g(n::G_KIND_REFUSED_AFTER)])?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__a_documentary_is_wanted: rt::Sig = rt::Sig { name: "_a_documentary_is_wanted", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a film genre that has picks of its own (see film-space).
pub fn _names_a_film_genre(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_plain_words(&[v_line.clone()])?)?, rt::k(K + 0 /*   */))?;
    return Ok(V::Bool({ let mut r567 = false;
    'g567: for x568 in rt::iter(&rt::g(n::G_FILM_GENRE_WORDS))? {
    let v_word = x568;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 14 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 15 /* (?![a-z0-9]) */))?, v_words.clone()], &[])?) { r567 = true; break 'g567; }
    }
r567 }));
}
static SIG__names_a_film_genre: rt::Sig = rt::Sig { name: "_names_a_film_genre", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// False when the line is about taking part, or says nobody is watching: not a show to pick.
pub fn _a_programme_is_wanted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o572 = rt::get(&{ let o574 = v_understood.clone(); if rt::truthy(&o574) { o574 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o572) { o572 } else { { let o569 = rt::get(&{ let o571 = v_understood.clone(); if rt::truthy(&o571) { o571 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o569) { o569 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__PLAYING_NOT_WATCHING), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_programme_is_wanted: rt::Sig = rt::Sig { name: "_a_programme_is_wanted", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The subject the line names, or "" if it names none we have picks for.
pub fn _show_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 231 /* [a-z0-9']+ */).clone(), self::_plain_words(&[v_line.clone()])?], &[])?;
    'l576: for x575 in rt::iter(&v_words)? {
        v_word = x575;
        if (rt::contains(&rt::g(n::G_SHOW_SUBJECT_NAMES), &v_word)? && !rt::contains(&rt::g(n::G_SHOW_MEDIUM_WORDS), &v_word)?) {
            return Ok(rt::index(&rt::g(n::G_SHOW_SUBJECT_NAMES), &v_word)?);
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__show_subject: rt::Sig = rt::Sig { name: "_show_subject", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _show_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_subject = V::Undef;
    let mut v_pick = V::Undef;
    let mut v_said = V::Undef;
    v_subject = self::_show_subject(&[v_reading.clone()])?;
    if !rt::truthy(&v_subject) {
        return Ok(V::None);
    }
    v_pick = rt::get(&rt::g(n::G_SHOW_SUBJECTS), &v_subject)?;
    if !rt::truthy(&v_pick) {
        return Ok(V::None);
    }
    v_said = if rt::isa(&v_reading, &[B::dict]) { { let o578 = rt::get(&v_reading, rt::k(K + 4 /* clean */))?; if rt::truthy(&o578) { o578 } else { { let o577 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o577) { o577 } else { rt::k(K + 2 /*  */).clone() } } } } } else { rt::k(K + 2 /*  */).clone() };
    if rt::truthy(&rt::method(&rt::g(n::G__SHOW_YES_OR_NO), "search", &[rt::str(&v_said)], &[])?) {
        return Ok(rt::add(rt::k(K + 232 /* Yes -  */), &rt::method(&rt::g(n::G__SHOW_SUBJECT_LEAD), "sub", &[rt::k(K + 2 /*  */).clone(), v_pick.clone()], &[])?)?);
    }
    return Ok(v_pick.clone());
}
static SIG__show_about: rt::Sig = rt::Sig { name: "_show_about", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Film, series or book: whichever the line asks about first.
pub fn _pick_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_word = V::Undef;
    'l580: for x579 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 231 /* [a-z0-9']+ */).clone(), self::_plain_words(&[v_line.clone()])?], &[])?)? {
        v_word = x579;
        if rt::contains(rt::k(K + 233), &v_word)? {
            return Ok(rt::k(K + 234 /* book */).clone());
        }
        if rt::contains(rt::k(K + 235), &v_word)? {
            return Ok(rt::k(K + 236 /* series */).clone());
        }
        if rt::contains(rt::k(K + 237), &v_word)? {
            return Ok(rt::k(K + 36 /* podcast */).clone());
        }
        if rt::contains(rt::k(K + 238), &v_word)? {
            return Ok(rt::k(K + 169 /* film */).clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__pick_kind: rt::Sig = rt::Sig { name: "_pick_kind", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The medium the line rules out, or "" - "not a series" is not a request for a series.
pub fn _pick_refused(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G__REFUSED_KIND), "search", &[rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_plain_words(&[v_line.clone()])?)?, rt::k(K + 0 /*   */))?], &[])?;
    return Ok(if rt::truthy(&v_found) { self::_pick_kind(&[rt::method(&v_found, "group", &[rt::k(K + 239 /* kind */).clone()], &[])?])? } else { rt::k(K + 2 /*  */).clone() });
}
static SIG__pick_refused: rt::Sig = rt::Sig { name: "_pick_refused", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Who the evening is for, read off the line: parents, partner, friends, or "" for no one.
///
/// "The family" is not here on purpose: with children in the house it means the children are in
/// the room, and there is a row that knows what will not scare an eight-year-old, so a family line
/// is left to it rather than answered with a pick for a parent.
pub fn _pick_who(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_plain_words(&[v_line.clone()])?)?, rt::k(K + 0 /*   */))?;
    if { let mut r581 = false;
    'g581: for x582 in rt::iter(rt::k(K + 240))? {
    let v_tell = x582;
    if rt::contains(&v_said, &v_tell)? { r581 = true; break 'g581; }
    }
r581 } {
        return Ok(rt::k(K + 241 /* parents */).clone());
    }
    if { let mut r583 = false;
    'g583: for x584 in rt::iter(rt::k(K + 242))? {
    let v_tell = x584;
    if rt::contains(&v_said, &v_tell)? { r583 = true; break 'g583; }
    }
r583 } {
        return Ok(rt::k(K + 243 /* partner */).clone());
    }
    if { let mut r585 = false;
    'g585: for x586 in rt::iter(rt::k(K + 244))? {
    let v_tell = x586;
    if rt::contains(&v_said, &v_tell)? { r585 = true; break 'g585; }
    }
r585 } {
        return Ok(rt::k(K + 245 /* friends */).clone());
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__pick_who: rt::Sig = rt::Sig { name: "_pick_who", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The limit the line, or a turn just before it, puts on what can be watched.
///
/// "we only have bbc and itv" and "my mum doesnt like subtitles" are the same kind of line: a
/// constraint, not a request. A pick made a turn later still has to respect it, so the last two
/// things the person typed are read too.
pub fn _pick_limit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_user = V::Undef;
    v_said = rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(&rt::lower(&rt::str(&v_line))?, "replace", &[rt::k(K + 9 /* ’ */).clone(), rt::k(K + 8 /* ' */).clone()], &[])?)?, rt::k(K + 0 /*   */))?, &self::_plain_words(&[v_line.clone()])?)?, rt::k(K + 0 /*   */))?;
    if { let mut r587 = false;
    'g587: for x588 in rt::iter(&rt::g(n::G_SUBS_TELLS))? {
    let v_tell = x588;
    if rt::contains(&v_said, &v_tell)? { r587 = true; break 'g587; }
    }
r587 } {
        return Ok(rt::k(K + 246 /* nosubs */).clone());
    }
    if { let mut r589 = false;
    'g589: for x590 in rt::iter(&rt::g(n::G_FREE_TELLS))? {
    let v_tell = x590;
    if rt::contains(&v_said, &v_tell)? { r589 = true; break 'g589; }
    }
r589 } {
        return Ok(rt::k(K + 247 /* free */).clone());
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 125 /* turns */))? } else { V::None };
    v_mine = rt::strip(&self::_plain_words(&[v_line.clone()])?)?;
    'l593: for x591 in rt::iter(&rt::slice(&{ let o592 = v_turns.clone(); if rt::truthy(&o592) { o592 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x591;
        v_user = rt::str(&{ let o594 = rt::get(&{ let o596 = v_turn.clone(); if rt::truthy(&o596) { o596 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 126 /* user */))?; if rt::truthy(&o594) { o594 } else { rt::k(K + 2 /*  */).clone() } });
        if rt::eq(&rt::strip(&self::_plain_words(&[v_user.clone()])?)?, &v_mine) {
            continue 'l593;
        }
        v_said = rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(&rt::lower(&v_user)?, "replace", &[rt::k(K + 9 /* ’ */).clone(), rt::k(K + 8 /* ' */).clone()], &[])?)?, rt::k(K + 0 /*   */))?, &self::_plain_words(&[v_user.clone()])?)?, rt::k(K + 0 /*   */))?;
        if { let mut r597 = false;
        'g597: for x598 in rt::iter(&rt::g(n::G_SUBS_TELLS))? {
        let v_tell = x598;
        if rt::contains(&v_said, &v_tell)? { r597 = true; break 'g597; }
        }
r597 } {
            return Ok(rt::k(K + 246 /* nosubs */).clone());
        }
        if { let mut r599 = false;
        'g599: for x600 in rt::iter(&rt::g(n::G_FREE_TELLS))? {
        let v_tell = x600;
        if rt::contains(&v_said, &v_tell)? { r599 = true; break 'g599; }
        }
r599 } {
            return Ok(rt::k(K + 247 /* free */).clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__pick_limit: rt::Sig = rt::Sig { name: "_pick_limit", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks for a subtitled film rather than turning one down.
pub fn _wants_subtitles(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_plain_words(&[v_line.clone()])?)?, rt::k(K + 0 /*   */))?;
    if ({ let mut r601 = false;
    'g601: for x602 in rt::iter(&rt::g(n::G_SUBS_TELLS))? {
    let v_tell = x602;
    if rt::contains(&v_words, &v_tell)? { r601 = true; break 'g601; }
    }
r601 } || rt::truthy(&rt::method(&rt::g(n::G_SUBS_TURNED_DOWN), "search", &[v_words.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if { let mut r603 = false;
    'g603: for x604 in rt::iter(&rt::g(n::G_SUBS_WANT))? {
    let v_tell = x604;
    if rt::contains(&v_words, &v_tell)? { r603 = true; break 'g603; }
    }
r603 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_WATCHES_SOMETHING), "search", &[v_words.clone()], &[])?) && { let mut r605 = false;
    'g605: for x606 in rt::iter(&rt::g(n::G_SUBS_WANT_IF_WATCHING))? {
    let v_tell = x606;
    if rt::contains(&v_words, &v_tell)? { r605 = true; break 'g605; }
    }
r605 })));
}
static SIG__wants_subtitles: rt::Sig = rt::Sig { name: "_wants_subtitles", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The country whose films the line names, or None: "good french films" names France.
///
/// A country the person turned down is not a request for it - "no french films tonight" - so a
/// negator in front of the word passes the line to whatever else can answer it.
pub fn _cinema_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    let mut v_at = V::Undef;
    let mut v_before = V::Undef;
    v_words = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_plain_words(&[v_line.clone()])?)?, rt::k(K + 0 /*   */))?;
    'l608: for x607 in rt::iter(&rt::method(&rt::g(n::G_CINEMA), "items", &[], &[])?)? {
        let w609 = x607;
        let u609 = rt::unpack(&w609, 2)?;
        v_word = u609[0].clone();
        v_said = u609[1].clone();
        v_at = rt::method(&v_words, "find", &[rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?], &[])?;
        if rt::lt(&v_at, &V::Int(0))? {
            continue 'l608;
        }
        v_before = rt::slice(&rt::split(&rt::slice(&v_words, &V::None, &v_at, &V::None)?)?, &V::Int(-2), &V::None, &V::None)?;
        if { let mut r610 = false;
        'g610: for x611 in rt::iter(&v_before)? {
        let v_one = x611;
        if rt::contains(&rt::g(n::G_NEGATORS), &v_one)? { r610 = true; break 'g610; }
        }
r610 } {
            continue 'l608;
        }
        return Ok(v_said.clone());
    }
    return Ok(V::None);
}
static SIG__cinema_of: rt::Sig = rt::Sig { name: "_cinema_of", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The national films of one country, in the same shape as a PICKS row.
pub fn _rows_from_cinema(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_country = a[0].clone();
    return Ok(V::list({ let mut l612: Vec<V> = Vec::new();
    for x613 in rt::iter(&rt::g(n::G_NATIONAL_CINEMA))? {
    let u614 = rt::unpack(&x613, 3)?;
    let v_title = u614[0].clone();
    let v_of = u614[1].clone();
    let v_reason = u614[2].clone();
    if !rt::eq(&v_of, &v_country) { continue; }
    l612.push(V::tuple(vec![v_title.clone(), rt::k(K + 169 /* film */).clone(), rt::k(K + 144).clone(), V::Bool(false), V::Bool(false), v_reason.clone()]));
    }
l612 }));
}
static SIG__rows_from_cinema: rt::Sig = rt::Sig { name: "_rows_from_cinema", params: &["country"], positional: 1, vararg: false, kwarg: false };

/// The three rows that fit the medium, the company and the limit, wordiest first row last.
///
/// A limit is about watching, so it is read for films and series only: a book has no channel in
/// the way of it, and telling someone a paperback is free-to-air because it says so on iPlayer
/// would be a plain mistake.
pub fn _pick_rows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_limit = a[2].clone();
    let mut v_count = a[3].clone();
    let mut v_country = a[4].clone();
    let mut v_rows = V::Undef;
    let mut v_free = V::Undef;
    let mut v_suited = V::Undef;
    if rt::truthy(&v_country) {
        return Ok(rt::slice(&self::_rows_from_cinema(&[v_country.clone()])?, &V::None, &v_count, &V::None)?);
    }
    v_rows = V::list({ let mut l615: Vec<V> = Vec::new();
    for x616 in rt::iter(&rt::g(n::G_PICKS))? {
    let v_row = x616;
    if !rt::eq(&rt::index(&v_row, &V::Int(1))?, &v_kind) { continue; }
    l615.push(v_row.clone());
    }
l615 });
    if !rt::contains(rt::k(K + 248), &v_kind)? {
        v_limit = rt::k(K + 2 /*  */).clone();
    }
    if rt::eq_str(&v_limit, "free") {
        v_free = V::list({ let mut l617: Vec<V> = Vec::new();
        for x618 in rt::iter(&v_rows)? {
        let v_row = x618;
        if !rt::truthy(&rt::index(&v_row, &V::Int(3))?) { continue; }
        l617.push(v_row.clone());
        }
l617 });
        v_rows = { let o619 = v_free.clone(); if rt::truthy(&o619) { o619 } else { v_rows.clone() } };
    }
    if rt::eq_str(&v_limit, "nosubs") {
        v_rows = { let o620 = V::list({ let mut l621: Vec<V> = Vec::new();
        for x622 in rt::iter(&v_rows)? {
        let v_row = x622;
        if !rt::truthy(&rt::index(&v_row, &V::Int(4))?) { continue; }
        l621.push(v_row.clone());
        }
l621 }); if rt::truthy(&o620) { o620 } else { v_rows.clone() } };
    }
    if rt::truthy(&v_who) {
        v_suited = V::list({ let mut l623: Vec<V> = Vec::new();
        for x624 in rt::iter(&v_rows)? {
        let v_row = x624;
        if !rt::contains(&rt::index(&v_row, &V::Int(2))?, &v_who)? { continue; }
        l623.push(v_row.clone());
        }
l623 });
        v_rows = rt::add(&v_suited, &V::list({ let mut l625: Vec<V> = Vec::new();
        for x626 in rt::iter(&v_rows)? {
        let v_row = x626;
        if !!rt::contains(&v_suited, &v_row)? { continue; }
        l625.push(v_row.clone());
        }
l625 }))?;
    }
    return Ok(rt::slice(&v_rows, &V::None, &v_count, &V::None)?);
}
static SIG__pick_rows: rt::Sig = rt::Sig { name: "_pick_rows", params: &["kind", "who", "limit", "count", "country"], positional: 5, vararg: false, kwarg: false };

/// Three picks as one sentence: the title, then the reason it is there.
pub fn _pick_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rows = a[0].clone();
    let mut v_said = V::Undef;
    v_said = V::list({ let mut l627: Vec<V> = Vec::new();
    for x628 in rt::iter(&v_rows)? {
    let v_row = x628;
    l627.push(rt::rem(rt::k(K + 249 /* *%s* (%s) */), &V::tuple(vec![rt::index(&v_row, &V::Int(0))?, rt::index(&v_row, &V::Int(5))?]))?);
    }
l627 });
    if rt::lt(&V::int(rt::len(&v_said)?), &V::Int(2))? {
        return Ok(if rt::truthy(&v_said) { rt::index(&v_said, &V::Int(0))? } else { rt::k(K + 2 /*  */).clone() });
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 17 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 154 /*  or  */))?, &rt::index(&v_said, &V::Int(-1))?)?);
}
static SIG__pick_list: rt::Sig = rt::Sig { name: "_pick_list", params: &["rows"], positional: 1, vararg: false, kwarg: false };

/// How many of them there are, and that they are subtitled, in one sentence.
pub fn _subs_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    let mut v_language = a[1].clone();
    if rt::eq(&v_count, &V::Int(1)) {
        return Ok(rt::rem(rt::k(K + 250 /* It is in %s with subtitles. */), &v_language)?);
    }
    if rt::eq(&v_count, &V::Int(2)) {
        return Ok(rt::rem(rt::k(K + 251 /* Both are in %s with subtitles. */), &v_language)?);
    }
    return Ok(rt::rem(rt::k(K + 252 /* All three are in %s with subtitles. */), &v_language)?);
}
static SIG__subs_sentence: rt::Sig = rt::Sig { name: "_subs_sentence", params: &["count", "language"], positional: 2, vararg: false, kwarg: false };

/// The pick, in the shape the line asks for: the answer first, then one line to narrow it.
pub fn _pick_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_limit = a[2].clone();
    let mut v_rows = a[3].clone();
    let mut v_country = a[4].clone();
    let mut v_language = a[5].clone();
    let mut v_head = V::Undef;
    let mut v_said = V::Undef;
    if rt::eq_str(&v_kind, "series") {
        v_head = rt::k(K + 253 /* For a series */).clone();
    } else {
        if rt::eq_str(&v_kind, "book") {
            v_head = rt::k(K + 254 /* For a book */).clone();
        } else {
            if rt::eq_str(&v_kind, "podcast") {
                v_head = rt::k(K + 255 /* For a podcast */).clone();
            } else {
                v_head = rt::k(K + 256 /* For a film */).clone();
            }
        }
    }
    if rt::eq_str(&v_who, "parents") {
        let z629 = rt::k(K + 257 /*  with your parents */).clone();
        rt::iadd(&mut v_head, &z629)?;
    } else {
        if rt::eq_str(&v_who, "partner") {
            let z630 = rt::k(K + 258 /*  for the two of you */).clone();
            rt::iadd(&mut v_head, &z630)?;
        } else {
            if rt::eq_str(&v_who, "friends") {
                let z631 = rt::k(K + 259 /*  with friends */).clone();
                rt::iadd(&mut v_head, &z631)?;
            }
        }
    }
    if rt::truthy(&v_country) {
        v_head = rt::rem(rt::k(K + 260 /* For %s %s film */), &V::tuple(vec![if rt::contains(rt::k(K + 11 /* aeiou */), &rt::lower(&rt::slice(&v_country, &V::None, &V::Int(1), &V::None)?)?)? { rt::k(K + 12 /* an */).clone() } else { rt::k(K + 13 /* a */).clone() }, v_country.clone()]))?;
    }
    v_said = rt::add(&rt::add(&rt::add(&v_head, rt::k(K + 208 /* :  */))?, &self::_pick_list(&[v_rows.clone()])?)?, rt::k(K + 16 /* . */))?;
    if rt::truthy(&v_country) {
        let z632 = rt::add(rt::k(K + 0 /*   */), &self::_subs_sentence(&[V::int(rt::len(&v_rows)?), v_language.clone()])?)?;
        rt::iadd(&mut v_said, &z632)?;
    }
    if (rt::eq_str(&v_limit, "free") && rt::contains(rt::k(K + 248), &v_kind)?) {
        let z633 = rt::k(K + 261).clone();
        rt::iadd(&mut v_said, &z633)?;
    } else {
        if (rt::eq_str(&v_limit, "nosubs") && rt::contains(rt::k(K + 248), &v_kind)?) {
            let z634 = rt::k(K + 262).clone();
            rt::iadd(&mut v_said, &z634)?;
        } else {
            if rt::eq_str(&v_who, "parents") {
                let z635 = rt::rem(rt::k(K + 263 /*  All of them are safe to %s, and none needs any explaining. */), &rt::index(&rt::g(n::G__PICK_PARENT_VERB), &v_kind)?)?;
                rt::iadd(&mut v_said, &z635)?;
            } else {
                if rt::eq_str(&v_kind, "book") {
                    let z636 = rt::k(K + 264 /*  Tell me the last one you enjoyed and I'll match the next. */).clone();
                    rt::iadd(&mut v_said, &z636)?;
                } else {
                    let z637 = rt::k(K + 265 /*  Say the mood and I'll narrow it down. */).clone();
                    rt::iadd(&mut v_said, &z637)?;
                }
            }
        }
    }
    return Ok(v_said.clone());
}
static SIG__pick_reply: rt::Sig = rt::Sig { name: "_pick_reply", params: &["kind", "who", "limit", "rows", "country", "language"], positional: 6, vararg: false, kwarg: false };

/// The medium asked about a turn ago, for a follow-up that names none of its own.
///
/// "what should i read next, something funny" then "anything shorter": the second line is a book
/// request with the noun left out, and answered as a film it is the wrong medium. The last two
/// things the person typed are read, the same way the limit is.
pub fn _pick_carry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_user = V::Undef;
    let mut v_kind = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 125 /* turns */))? } else { V::None };
    v_mine = rt::strip(&self::_plain_words(&[v_line.clone()])?)?;
    'l640: for x638 in rt::iter(&rt::slice(&{ let o639 = v_turns.clone(); if rt::truthy(&o639) { o639 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x638;
        v_user = rt::str(&{ let o641 = rt::get(&{ let o643 = v_turn.clone(); if rt::truthy(&o643) { o643 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 126 /* user */))?; if rt::truthy(&o641) { o641 } else { rt::k(K + 2 /*  */).clone() } });
        if (!rt::truthy(&v_user) || rt::eq(&rt::strip(&self::_plain_words(&[v_user.clone()])?)?, &v_mine)) {
            continue 'l640;
        }
        v_kind = self::_pick_kind(&[v_user.clone()])?;
        if rt::truthy(&v_kind) {
            return Ok(v_kind.clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__pick_carry: rt::Sig = rt::Sig { name: "_pick_carry", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the line names something the table cannot hold, so the pick keeps out of it.
///
/// Three shapes: a medium the table has no rows for, a subject ("about the war"), and children in
/// the room. Each of them has a better answer elsewhere - the row that knows what suits an
/// eight-year-old, or the entry that answers the subject itself - so the pick passes and lets
/// that one speak.
pub fn _pick_stands_down(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_plain_words(&[v_line.clone()])?)?, rt::k(K + 0 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G_BOOK_AS_VERB), "search", &[v_words.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if { let mut r644 = false;
    'g644: for x645 in rt::iter(&rt::g(n::G_PICK_OTHER_MEDIUM))? {
    let v_tell = x645;
    if rt::contains(&v_words, &v_tell)? { r644 = true; break 'g644; }
    }
r644 } {
        return Ok(V::Bool(true));
    }
    if { let mut r646 = false;
    'g646: for x647 in rt::iter(&rt::g(n::G_PICK_SUBJECT))? {
    let v_tell = x647;
    if rt::contains(&v_words, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_tell)?, rt::k(K + 0 /*   */))?)? { r646 = true; break 'g646; }
    }
r646 } {
        return Ok(V::Bool(true));
    }
    if { let mut r648 = false;
    'g648: for x649 in rt::iter(&rt::g(n::G_PICK_REACT))? {
    let v_tell = x649;
    if rt::contains(&v_words, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_tell)?, rt::k(K + 0 /*   */))?)? { r648 = true; break 'g648; }
    }
r648 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r650 = false;
    'g650: for x651 in rt::iter(rt::k(K + 266))? {
    let v_tell = x651;
    if rt::contains(&v_words, &v_tell)? { r650 = true; break 'g650; }
    }
r650 }));
}
static SIG__pick_stands_down: rt::Sig = rt::Sig { name: "_pick_stands_down", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about a length or a thing that is not a film.
pub fn _another_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::rem(rt::k(K + 3 /*  %s  */), &self::_plain_words(&[v_line.clone()])?)?;
    if { let mut r652 = false;
    'g652: for x653 in rt::iter(&rt::g(n::G_FILM_SAID))? {
    let v_word = x653;
    if rt::contains(&v_words, &rt::rem(rt::k(K + 3 /*  %s  */), &v_word)?)? { r652 = true; break 'g652; }
    }
r652 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r654 = false;
    'g654: for x655 in rt::iter(&rt::g(n::G_OTHER_SUBJECT))? {
    let v_word = x655;
    if rt::contains(&v_words, &rt::rem(rt::k(K + 3 /*  %s  */), &v_word)?)? { r654 = true; break 'g654; }
    }
r654 }));
}
static SIG__another_subject: rt::Sig = rt::Sig { name: "_another_subject", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The line as the person typed it, with the reading's own rewrites alongside.
///
/// A reader earlier in the turn can rewrite `clean` - "i dont like subtitles" comes back from one
/// as "what can i make without like subtitles" - and a tell the person did type is then gone. The
/// typed line is read first, so the words that were actually sent are the ones the limit is read
/// from.
pub fn _pick_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_said = V::list(vec![{ let o656 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o656) { o656 } else { rt::k(K + 2 /*  */).clone() } }, { let o657 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o657) { o657 } else { rt::k(K + 2 /*  */).clone() } }, { let o658 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o658) { o658 } else { rt::k(K + 2 /*  */).clone() } }]);
    return Ok(rt::join(rt::k(K + 0 /*   */), { let mut l659: Vec<V> = Vec::new();
    for x660 in rt::iter(&v_said)? {
    let v_part = x660;
    if !rt::truthy(&v_part) { continue; }
    l659.push(v_part.clone());
    }
l659 })?);
}
static SIG__pick_line: rt::Sig = rt::Sig { name: "_pick_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The kind of film the line names (a key of FILM_KINDS), or "".
///
/// A kind the person turned down is not a request for it - "not a musical", "i dont like
/// christmas films" - so a negator just before the word passes the line on, the same way the
/// country word is read.
pub fn _film_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_found = V::Undef;
    let mut v_before = V::Undef;
    v_words = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_plain_words(&[v_line.clone()])?)?, rt::k(K + 0 /*   */))?;
    'l662: for x661 in rt::iter(&rt::g(n::G_FILM_KIND_WORDS))? {
        v_kind = x661;
        v_found = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 14 /* (?<![a-z0-9]) */), &v_kind)?, rt::k(K + 267 /* (?:s|es)?(?![a-z0-9]) */))?, v_words.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l662;
        }
        v_before = rt::slice(&rt::split(&rt::slice(&v_words, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?, &V::Int(-2), &V::None, &V::None)?;
        if { let mut r663 = false;
        'g663: for x664 in rt::iter(&v_before)? {
        let v_one = x664;
        if rt::contains(&rt::g(n::G_NEGATORS), &v_one)? { r663 = true; break 'g663; }
        }
r663 } {
            continue 'l662;
        }
        return Ok(v_kind.clone());
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__film_kind: rt::Sig = rt::Sig { name: "_film_kind", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The minutes the line allows and whether that wording excludes the number itself.
///
/// A limit is said three ways - "under 100 minutes", "under two hours", "no longer than an
/// hour and a half" - and all three are the same number here. A runtime named without an "under"
/// ("a film that is 90 minutes") is not a limit, so it reads as none and the line is not this
/// entry's question. The second half of the answer is the wording: "under" and "less than" rule
/// out a film of exactly that length, "max" and "no longer than" do not.
pub fn _limit_wanted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_found = V::Undef;
    let mut v_strict = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_number = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_hours = V::Undef;
    v_words = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_plain_words(&[v_line.clone()])?)?, rt::k(K + 0 /*   */))?;
    v_found = rt::method(&rt::g(n::G__UNDER), "search", &[v_words.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_strict = V::Bool(rt::contains(&rt::g(n::G_STRICT_LIMIT), &rt::method(&v_found, "group", &[V::Int(1)], &[])?)?);
        v_tail = rt::strip(&rt::method(&v_found, "group", &[V::Int(2)], &[])?)?;
    } else {
        v_found = rt::method(&rt::g(n::G__LIMIT_CUE), "search", &[v_words.clone()], &[])?;
        if !rt::truthy(&v_found) {
            return Ok(rt::k(K + 268).clone());
        }
        v_strict = V::Bool(false);
        v_tail = rt::strip(&rt::method(&v_found, "group", &[V::Int(2)], &[])?)?;
    }
    v_number = rt::b(B::re_match, &[rt::k(K + 269 /* (\\d{2,3})\\b */).clone(), v_tail.clone()], &[])?;
    if rt::truthy(&v_number) {
        return Ok(V::tuple(vec![rt::b(B::int, &[rt::method(&v_number, "group", &[V::Int(1)], &[])?], &[])?, v_strict.clone()]));
    }
    'l666: for x665 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G__HOUR_WORDS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_phrase = x665;
        if rt::truthy(&rt::method(&v_tail, "startswith", &[v_phrase.clone()], &[])?) {
            return Ok(V::tuple(vec![rt::index(&rt::g(n::G__HOUR_WORDS), &v_phrase)?, v_strict.clone()]));
        }
    }
    v_hours = rt::method(&rt::g(n::G__HOUR_MINUTES), "match", &[v_tail.clone()], &[])?;
    if rt::truthy(&v_hours) {
        let r667: Result<(), rt::Exc> = 't667: {
            return Ok(V::tuple(vec![rt::tr!('t667, rt::b(B::int, &[rt::tr!('t667, rt::b(B::round, &[rt::tr!('t667, rt::mul(&rt::tr!('t667, rt::b(B::float, &[rt::tr!('t667, rt::method(&v_hours, "group", &[V::Int(1)], &[]))], &[])), &V::Int(60)))], &[]))], &[])), v_strict.clone()]));
            Ok(())
        };
        if let Err(e667) = r667 {
            if e667.is(&[rt::Kind::ValueError]) {
                return Ok(rt::k(K + 268).clone());
            } else
            {
            return Err(e667);
            }
        }
        unreachable!();
    }
    return Ok(rt::k(K + 268).clone());
}
static SIG__limit_wanted: rt::Sig = rt::Sig { name: "_limit_wanted", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The length limit the line states in minutes, or 0 when it states none.
pub fn _minutes_wanted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(rt::index(&self::_limit_wanted(&[v_line.clone()])?, &V::Int(0))?);
}
static SIG__minutes_wanted: rt::Sig = rt::Sig { name: "_minutes_wanted", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Films that fit the minutes the line allows, with the runtime beside each title.
///
/// The number is the answer, so a limit nothing fits says so rather than stretching the nearest
/// film over it: the shortest thing in the table is 23 minutes, and "*Toy Story* is 81" is not an
/// answer to somebody with half an hour.
pub fn _film_under(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_strict = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_within = V::Undef;
    let mut v_rows = V::Undef;
    let mut v_picked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_body = V::Undef;
    v_line = self::_pick_line(&[v_understood.clone()])?;
    if rt::truthy(&self::_pick_stands_down(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_another_subject(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    let w668 = self::_limit_wanted(&[v_line.clone()])?;
    let u668 = rt::unpack(&w668, 2)?;
    v_limit = u668[0].clone();
    v_strict = u668[1].clone();
    if !rt::truthy(&v_limit) {
        return Ok(V::None);
    }
    v_kind = self::_film_kind(&[v_line.clone()])?;
    if rt::truthy(&v_kind) {
        return Ok(self::_film_kind_reply(&[v_memory.clone(), v_understood.clone()])?);
    }
    if rt::truthy(&self::_mood_of(&[v_line.clone()])?) {
        if (rt::truthy(&self::_pick_kind(&[v_line.clone()])?) || rt::truthy(&self::_pick_carry(&[v_memory.clone(), v_line.clone()])?)) {
            return Ok(V::None);
        }
        return Ok(self::_a_pick_in_any_medium(&[v_memory.clone(), v_understood.clone()])?);
    }
    if rt::truthy(&self::_names_a_film_genre(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_carried = self::_kind_carry(&[v_memory.clone(), v_line.clone()])?;
    if rt::truthy(&v_carried) {
        v_within = self::_shelf_within(&[v_carried.clone(), v_limit.clone(), v_strict.clone()])?;
        if rt::truthy(&v_within) {
            return Ok(v_within.clone());
        }
    }
    v_rows = V::list({ let mut l669: Vec<V> = Vec::new();
    for x670 in rt::iter(&rt::g(n::G_FILM_RUNTIME))? {
    let v_row = x670;
    if !rt::truthy(&if rt::truthy(&v_strict) { V::Bool(rt::lt(&rt::index(&v_row, &V::Int(1))?, &v_limit)?) } else { V::Bool(rt::le(&rt::index(&v_row, &V::Int(1))?, &v_limit)?) }) { continue; }
    l669.push(v_row.clone());
    }
l669 });
    if !rt::truthy(&v_rows) {
        return Ok(rt::rem(rt::k(K + 270), &V::tuple(vec![if rt::truthy(&v_strict) { rt::k(K + 150 /* under */).clone() } else { rt::k(K + 151 /* at */).clone() }, v_limit.clone()]))?);
    }
    v_picked = rt::slice(&v_rows, &V::Int(-3), &V::None, &V::None)?;
    let _ = rt::method(&v_picked, "reverse", &[], &[])?;
    v_said = V::list({ let mut l671: Vec<V> = Vec::new();
    for x672 in rt::iter(&v_picked)? {
    let v_row = x672;
    l671.push(rt::rem(rt::k(K + 153 /* *%s* (%d minutes) */), &V::tuple(vec![rt::index(&v_row, &V::Int(0))?, rt::index(&v_row, &V::Int(1))?]))?);
    }
l671 });
    if rt::eq(&V::int(rt::len(&v_said)?), &V::Int(1)) {
        v_body = rt::index(&v_said, &V::Int(0))?;
    } else {
        v_body = rt::add(&rt::add(&rt::method(rt::k(K + 17 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 154 /*  or  */))?, &rt::index(&v_said, &V::Int(-1))?)?;
    }
    return Ok(rt::rem(rt::k(K + 271), &V::tuple(vec![v_body.clone(), if rt::truthy(&v_strict) { rt::k(K + 150 /* under */).clone() } else { rt::k(K + 156 /* up to */).clone() }, v_limit.clone()]))?);
}
static SIG__film_under: rt::Sig = rt::Sig { name: "_film_under", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The shelf a kind names, read for a runtime limit: the films that fit, or the shortest one.
///
/// The kind rows and a follow-up that says only the limit both want this, so it is one reply:
/// "good westerns" then "under two hours" is a western question with no kind word in it.
pub fn _shelf_within(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_limit = a[1].clone();
    let mut v_strict = a[2].clone();
    let mut v_label = V::Undef;
    let mut v_said_as = V::Undef;
    let mut v_rows = V::Undef;
    let mut v_fit = V::Undef;
    let mut v_shortest = V::Undef;
    let mut v_said = V::Undef;
    let mut v_body = V::Undef;
    let w673 = rt::index(&rt::g(n::G_FILM_KINDS), &v_kind)?;
    let u673 = rt::unpack(&w673, 3)?;
    v_label = u673[0].clone();
    v_said_as = u673[1].clone();
    v_rows = u673[2].clone();
    v_fit = V::list({ let mut l674: Vec<V> = Vec::new();
    for x675 in rt::iter(&v_rows)? {
    let v_row = x675;
    if !rt::truthy(&if rt::truthy(&v_strict) { V::Bool(rt::lt(&rt::index(&v_row, &V::Int(1))?, &v_limit)?) } else { V::Bool(rt::le(&rt::index(&v_row, &V::Int(1))?, &v_limit)?) }) { continue; }
    l674.push(v_row.clone());
    }
l674 });
    if !rt::truthy(&v_fit) {
        v_shortest = rt::b(B::min, &[v_rows.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["row"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_row = a[0].clone();
        Ok(rt::index(&v_row, &V::Int(1))?)
}) })])?;
        return Ok(rt::rem(rt::k(K + 272), &V::tuple(vec![v_label.clone(), if rt::truthy(&v_strict) { rt::k(K + 150 /* under */).clone() } else { rt::k(K + 151 /* at */).clone() }, v_limit.clone(), rt::index(&v_shortest, &V::Int(0))?, rt::index(&v_shortest, &V::Int(1))?]))?);
    }
    if rt::eq(&V::int(rt::len(&v_fit)?), &V::int(rt::len(&v_rows)?)) {
        return Ok(V::None);
    }
    v_said = V::list({ let mut l676: Vec<V> = Vec::new();
    for x677 in rt::iter(&v_fit)? {
    let u678 = rt::unpack(&x677, 3)?;
    let v_title = u678[0].clone();
    let v_minutes = u678[1].clone();
    let v_reason = u678[2].clone();
    l676.push(rt::rem(rt::k(K + 273 /* *%s* (%d minutes, %s) */), &V::tuple(vec![v_title.clone(), v_minutes.clone(), v_reason.clone()]))?);
    }
l676 });
    v_body = if rt::eq(&V::int(rt::len(&v_said)?), &V::Int(1)) { rt::index(&v_said, &V::Int(0))? } else { rt::add(&rt::add(&rt::method(rt::k(K + 17 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 154 /*  or  */))?, &rt::index(&v_said, &V::Int(-1))?)? };
    return Ok(rt::rem(rt::k(K + 274), &V::tuple(vec![v_body.clone(), rt::add(&rt::method(&rt::index(&v_said_as, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said_as, &V::Int(1), &V::None, &V::None)?)?, if rt::truthy(&v_strict) { rt::k(K + 150 /* under */).clone() } else { rt::k(K + 156 /* up to */).clone() }, v_limit.clone(), if rt::eq(&rt::sub(&V::int(rt::len(&v_rows)?), &V::int(rt::len(&v_fit)?))?, &V::Int(1)) { rt::k(K + 157 /* one */).clone() } else { rt::k(K + 158 /* two */).clone() }, if rt::eq(&rt::sub(&V::int(rt::len(&v_rows)?), &V::int(rt::len(&v_fit)?))?, &V::Int(1)) { rt::k(K + 90 /* s */).clone() } else { rt::k(K + 2 /*  */).clone() }]))?);
}
static SIG__shelf_within: rt::Sig = rt::Sig { name: "_shelf_within", params: &["kind", "limit", "strict"], positional: 3, vararg: false, kwarg: false };

/// The kind of film asked about a turn ago, for a follow-up that says only a limit.
///
/// "good westerns" then "under two hours" is a western question with the kind left out, and the
/// length table answered it with *The King's Speech*: the shelf is what the chat is about, read
/// the same way the medium and the limit already are.
pub fn _kind_carry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_user = V::Undef;
    let mut v_kind = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 125 /* turns */))? } else { V::None };
    v_mine = rt::strip(&self::_plain_words(&[v_line.clone()])?)?;
    'l681: for x679 in rt::iter(&rt::slice(&{ let o680 = v_turns.clone(); if rt::truthy(&o680) { o680 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x679;
        v_user = rt::str(&{ let o682 = rt::get(&{ let o684 = v_turn.clone(); if rt::truthy(&o684) { o684 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 126 /* user */))?; if rt::truthy(&o682) { o682 } else { rt::k(K + 2 /*  */).clone() } });
        if (!rt::truthy(&v_user) || rt::eq(&rt::strip(&self::_plain_words(&[v_user.clone()])?)?, &v_mine)) {
            continue 'l681;
        }
        v_kind = self::_film_kind(&[v_user.clone()])?;
        if rt::truthy(&v_kind) {
            return Ok(v_kind.clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__kind_carry: rt::Sig = rt::Sig { name: "_kind_carry", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks which of the films just given is the shortest.
pub fn _shortest_wanted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if !{ let mut r685 = false;
    'g685: for x686 in rt::iter(&rt::g(n::G_SHORTEST_WORDS))? {
    let v_word = x686;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 14 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 15 /* (?![a-z0-9]) */))?, v_line.clone()], &[])?) { r685 = true; break 'g685; }
    }
r685 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r687 = false;
    'g687: for x688 in rt::iter(rt::k(K + 275))? {
    let v_word = x688;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 14 /* (?<![a-z0-9]) */), &v_word)?, rt::k(K + 15 /* (?![a-z0-9]) */))?, v_line.clone()], &[])?) { r687 = true; break 'g687; }
    }
r687 }));
}
static SIG__shortest_wanted: rt::Sig = rt::Sig { name: "_shortest_wanted", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The shelf a kind names, three films from it, and how long each one runs.
pub fn _film_kind_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_label = V::Undef;
    let mut v_said_as = V::Undef;
    let mut v_rows = V::Undef;
    let mut v_shortest = V::Undef;
    let mut v_longer = V::Undef;
    let mut v_said = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_strict = V::Undef;
    let mut v_within = V::Undef;
    v_line = self::_pick_line(&[v_understood.clone()])?;
    if rt::truthy(&self::_pick_stands_down(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_another_subject(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_words = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_plain_words(&[v_line.clone()])?)?, rt::k(K + 0 /*   */))?;
    v_kind = self::_film_kind(&[v_line.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    if !rt::contains(rt::k(K + 276), &self::_pick_kind(&[v_line.clone()])?)? {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::b(B::re_match, &[rt::k(K + 277 /* \\s*(?:is|was|are|were|isnt|wasnt)\\b */).clone(), self::_plain_words(&[v_line.clone()])?], &[])?) && rt::contains(&v_words, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_kind)?, rt::k(K + 0 /*   */))?)?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_a_word_is_turned_down(&[v_line.clone(), self::_kind_words(&[v_kind.clone()])?, rt::g(n::G_KIND_REFUSED_AFTER)])?) || rt::truthy(&self::_the_chat_turned_down(&[self::_kind_words(&[v_kind.clone()])?, v_memory.clone(), rt::g(n::G_KIND_REFUSED_AFTER)])?)) {
        return Ok(V::None);
    }
    let w689 = rt::index(&rt::g(n::G_FILM_KINDS), &v_kind)?;
    let u689 = rt::unpack(&w689, 3)?;
    v_label = u689[0].clone();
    v_said_as = u689[1].clone();
    v_rows = u689[2].clone();
    if rt::truthy(&self::_shortest_wanted(&[v_words.clone()])?) {
        v_shortest = rt::b(B::min, &[v_rows.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["row"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_row = a[0].clone();
        Ok(rt::index(&v_row, &V::Int(1))?)
}) })])?;
        v_longer = V::list({ let mut l690: Vec<V> = Vec::new();
        for x691 in rt::iter(&v_rows)? {
        let v_row = x691;
        if !!rt::eq(&rt::index(&v_row, &V::Int(0))?, &rt::index(&v_shortest, &V::Int(0))?) { continue; }
        l690.push(v_row.clone());
        }
l690 });
        v_said = rt::rem(rt::k(K + 278 /* The shortest on that shelf is *%s* at %d minutes, %s */), &V::tuple(vec![rt::index(&v_shortest, &V::Int(0))?, rt::index(&v_shortest, &V::Int(1))?, rt::index(&v_shortest, &V::Int(2))?]))?;
        if rt::truthy(&v_longer) {
            let z692 = rt::rem(rt::k(K + 279 /* . *%s* runs %d if you have the time. */), &V::tuple(vec![rt::index(&rt::index(&v_longer, &V::Int(0))?, &V::Int(0))?, rt::index(&rt::index(&v_longer, &V::Int(0))?, &V::Int(1))?]))?;
            rt::iadd(&mut v_said, &z692)?;
        }
        return Ok(v_said.clone());
    }
    let w693 = self::_limit_wanted(&[v_line.clone()])?;
    let u693 = rt::unpack(&w693, 2)?;
    v_limit = u693[0].clone();
    v_strict = u693[1].clone();
    if rt::truthy(&v_limit) {
        v_within = self::_shelf_within(&[v_kind.clone(), v_limit.clone(), v_strict.clone()])?;
        if rt::truthy(&v_within) {
            return Ok(v_within.clone());
        }
    }
    v_said = V::list({ let mut l694: Vec<V> = Vec::new();
    for x695 in rt::iter(&v_rows)? {
    let u696 = rt::unpack(&x695, 3)?;
    let v_title = u696[0].clone();
    let v_minutes = u696[1].clone();
    let v_reason = u696[2].clone();
    l694.push(rt::rem(rt::k(K + 273 /* *%s* (%d minutes, %s) */), &V::tuple(vec![v_title.clone(), v_minutes.clone(), v_reason.clone()]))?);
    }
l694 });
    return Ok(rt::rem(rt::k(K + 280), &V::tuple(vec![v_said_as.clone(), rt::method(rt::k(K + 17 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::index(&v_said, &V::Int(-1))?]))?);
}
static SIG__film_kind_reply: rt::Sig = rt::Sig { name: "_film_kind_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A pick for a line that names the medium and who it is for, with no mood in it.
pub fn _pick_plain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_refused = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_cinema = V::Undef;
    let mut v_adjective = V::Undef;
    let mut v_country = V::Undef;
    let mut v_language = V::Undef;
    let mut v_rows = V::Undef;
    let mut v_have = V::Undef;
    let mut v_title = V::Undef;
    let mut v_of = V::Undef;
    let mut v_reason = V::Undef;
    let mut v_heard = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_more = V::Undef;
    let mut v_picked = V::Undef;
    let mut v_who = V::Undef;
    let mut v_limit = V::Undef;
    v_line = self::_pick_line(&[v_understood.clone()])?;
    if rt::truthy(&self::_pick_stands_down(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if !rt::is_none(&self::_mood_of(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_kind = { let o697 = self::_pick_kind(&[v_line.clone()])?; if rt::truthy(&o697) { o697 } else { self::_pick_carry(&[v_memory.clone(), v_line.clone()])? } };
    v_refused = self::_pick_refused(&[v_line.clone()])?;
    if (rt::truthy(&v_refused) && rt::eq(&v_kind, &v_refused)) {
        v_carried = self::_pick_carry(&[v_memory.clone(), v_line.clone()])?;
        if (rt::truthy(&v_carried) && !rt::eq(&v_carried, &v_refused)) {
            v_kind = v_carried.clone();
        } else {
            if rt::contains(rt::k(K + 248), &v_refused)? {
                v_kind = if rt::eq_str(&v_refused, "film") { rt::k(K + 236 /* series */).clone() } else { rt::k(K + 169 /* film */).clone() };
            } else {
                return Ok(V::None);
            }
        }
    }
    if (!rt::truthy(&v_kind) || rt::eq_str(&v_kind, "podcast")) {
        return Ok(V::None);
    }
    v_cinema = self::_cinema_of(&[v_line.clone()])?;
    if (rt::truthy(&v_cinema) && rt::eq_str(&v_kind, "film")) {
        let w698 = v_cinema.clone();
        let u698 = rt::unpack(&w698, 3)?;
        v_adjective = u698[0].clone();
        v_country = u698[1].clone();
        v_language = u698[2].clone();
        v_rows = self::_pick_rows(&[rt::k(K + 169 /* film */).clone(), rt::k(K + 2 /*  */).clone(), rt::k(K + 2 /*  */).clone(), V::Int(3), v_country.clone()])?;
        if !rt::truthy(&v_rows) {
            v_have = V::list(vec![]);
            'l700: for x699 in rt::iter(&rt::g(n::G_NATIONAL_CINEMA))? {
                let w701 = x699;
                let u701 = rt::unpack(&w701, 3)?;
                v_title = u701[0].clone();
                v_of = u701[1].clone();
                v_reason = u701[2].clone();
                if !rt::contains(&v_have, &v_of)? {
                    let _ = rt::method(&v_have, "append", &[v_of.clone()], &[])?;
                }
            }
            v_heard = rt::add(&rt::add(&rt::add(&rt::add(&rt::index(&v_have, &V::Int(0))?, rt::k(K + 17 /* ,  */))?, &rt::index(&v_have, &V::Int(1))?)?, rt::k(K + 154 /*  or  */))?, &rt::index(&v_have, &V::Int(2))?)?;
            v_rest = rt::sub(&V::int(rt::len(&v_have)?), &V::Int(3))?;
            v_more = if rt::gt(&v_rest, &V::Int(0))? { rt::rem(rt::k(K + 281 /*  and %d other countries */), &v_rest)? } else { rt::k(K + 2 /*  */).clone() };
            return Ok(rt::rem(rt::k(K + 282), &V::tuple(vec![v_adjective.clone(), v_heard.clone(), v_more.clone(), v_adjective.clone()]))?);
        }
        return Ok(self::_pick_reply(&[rt::k(K + 169 /* film */).clone(), rt::k(K + 2 /*  */).clone(), rt::k(K + 2 /*  */).clone(), v_rows.clone(), v_adjective.clone(), v_language.clone()])?);
    }
    if (rt::eq_str(&v_kind, "film") && rt::truthy(&self::_wants_subtitles(&[v_line.clone()])?)) {
        v_picked = rt::slice(&rt::g(n::G_NATIONAL_CINEMA), &V::None, &V::Int(9), &V::Int(4))?;
        v_rows = V::list({ let mut l702: Vec<V> = Vec::new();
        for x703 in rt::iter(&v_picked)? {
        let u704 = rt::unpack(&x703, 3)?;
        let v_title = u704[0].clone();
        let v_of = u704[1].clone();
        let v_reason = u704[2].clone();
        l702.push(V::tuple(vec![v_title.clone(), rt::k(K + 169 /* film */).clone(), rt::k(K + 144).clone(), V::Bool(false), V::Bool(false), rt::rem(rt::k(K + 283 /* %s: %s */), &V::tuple(vec![v_of.clone(), v_reason.clone()]))?]));
        }
l702 });
        return Ok(rt::add(&rt::add(rt::k(K + 284 /* Subtitled, then:  */), &self::_pick_list(&[v_rows.clone()])?)?, rt::k(K + 285 /* . Tell me a country and I will give you three of its films. */))?);
    }
    v_who = self::_pick_who(&[v_line.clone()])?;
    v_limit = self::_pick_limit(&[v_line.clone(), v_memory.clone()])?;
    v_rows = self::_pick_rows(&[v_kind.clone(), v_who.clone(), v_limit.clone(), V::Int(3), rt::default(n::G__pick_rows, 4)])?;
    if !rt::truthy(&v_rows) {
        return Ok(V::None);
    }
    return Ok(self::_pick_reply(&[v_kind.clone(), v_who.clone(), v_limit.clone(), v_rows.clone(), rt::default(n::G__pick_reply, 4), rt::default(n::G__pick_reply, 5)])?);
}
static SIG__pick_plain: rt::Sig = rt::Sig { name: "_pick_plain", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A limit said on its own: what is left to watch once it is respected.
///
/// No limit found means the line only looked like one (a reading rewritten by a reader earlier in
/// the turn), and the entry stands down rather than guessing: "i dont like subtitles" must never
/// be answered with what is on iPlayer and ITVX, because nobody said anything about a channel.
pub fn _pick_limit_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_rows = V::Undef;
    v_line = self::_pick_line(&[v_understood.clone()])?;
    if rt::truthy(&self::_pick_stands_down(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_limit = self::_pick_limit(&[v_line.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_limit) {
        return Ok(V::None);
    }
    v_kind = self::_pick_kind(&[v_line.clone()])?;
    if rt::eq_str(&v_kind, "book") {
        return Ok(self::_pick_reply(&[rt::k(K + 234 /* book */).clone(), rt::k(K + 2 /*  */).clone(), rt::k(K + 2 /*  */).clone(), self::_pick_rows(&[rt::k(K + 234 /* book */).clone(), rt::k(K + 2 /*  */).clone(), rt::k(K + 2 /*  */).clone(), V::Int(3), rt::default(n::G__pick_rows, 4)])?, rt::default(n::G__pick_reply, 4), rt::default(n::G__pick_reply, 5)])?);
    }
    if rt::eq_str(&v_limit, "nosubs") {
        v_rows = self::_pick_rows(&[rt::k(K + 169 /* film */).clone(), rt::k(K + 2 /*  */).clone(), rt::k(K + 246 /* nosubs */).clone(), V::Int(3), rt::default(n::G__pick_rows, 4)])?;
        return Ok(rt::add(&rt::add(rt::k(K + 286 /* Nothing that needs subtitles, then:  */), &self::_pick_list(&[rt::slice(&v_rows, &V::None, &V::Int(3), &V::None)?])?)?, rt::k(K + 287))?);
    }
    v_rows = self::_pick_rows(&[if rt::contains(rt::k(K + 248), &v_kind)? { v_kind.clone() } else { rt::k(K + 236 /* series */).clone() }, rt::k(K + 2 /*  */).clone(), rt::k(K + 247 /* free */).clone(), V::Int(3), rt::default(n::G__pick_rows, 4)])?;
    return Ok(rt::add(&rt::add(rt::k(K + 288 /* Then it is iPlayer and ITVX, and both are free.  */), &self::_pick_list(&[rt::slice(&v_rows, &V::None, &V::Int(3), &V::None)?])?)?, rt::k(K + 289))?);
}
static SIG__pick_limit_reply: rt::Sig = rt::Sig { name: "_pick_limit_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _the_reader_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_age = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 290 /* \\b(\\d{1,2})\\s*(?:-|\\s)?\\s*(?:year|years|yr)s?\\s*-?\\s*old\\b */).clone(), v_line.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok(rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?);
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 291 /* \\b(?:aged|age|who is|who's|is)\\s+(\\d{1,2})\\b */).clone(), v_line.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok(rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?);
    }
    'l706: for x705 in rt::iter(&rt::method(&rt::g(n::G__WORD_AGES), "items", &[], &[])?)? {
        let w707 = x705;
        let u707 = rt::unpack(&w707, 2)?;
        v_word = u707[0].clone();
        v_age = u707[1].clone();
        if rt::contains(&v_line, &v_word)? {
            return Ok(v_age.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_reader_age: rt::Sig = rt::Sig { name: "_the_reader_age", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _book_for_the_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_age = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_close = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::str(&{ let o710 = rt::get(&v_reading, rt::k(K + 4 /* clean */))?; if rt::truthy(&o710) { o710 } else { { let o709 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o709) { o709 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    v_age = self::_the_reader_age(&[v_line.clone()])?;
    if (!rt::truthy(&v_age) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 292 /* \\bteen(?:ager)?s?\\b */).clone(), v_line.clone()], &[])?)) {
        v_age = V::Int(13);
    }
    'l712: for x711 in rt::iter(&rt::g(n::G__AGE_BANDS))? {
        let w713 = x711;
        let u713 = rt::unpack(&w713, 3)?;
        v_low = u713[0].clone();
        v_high = u713[1].clone();
        v_lead = u713[2].clone();
        if (rt::truthy(&v_age) && { let c714_0 = v_low.clone(); let c714_1 = v_age.clone(); rt::le(&c714_0, &c714_1)? && { let c714_2 = v_high.clone(); rt::le(&c714_1, &c714_2)? } }) {
            v_close = rt::k(K + 293).clone();
            return Ok(rt::add(&v_lead, &v_close)?);
        }
    }
    return Ok(rt::k(K + 294).clone());
}
static SIG__book_for_the_age: rt::Sig = rt::Sig { name: "_book_for_the_age", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _an_hour_or_a_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::str(&{ let o717 = rt::get(&v_reading, rt::k(K + 4 /* clean */))?; if rt::truthy(&o717) { o717 } else { { let o716 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o716) { o716 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_SHORT_TIME), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G__AN_HOUR));
    }
    return Ok(rt::g(n::G__A_DAY));
}
static SIG__an_hour_or_a_day: rt::Sig = rt::Sig { name: "_an_hour_or_a_day", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a parent saying what their child reads, not asking for a pick.
pub fn _a_child_who_reads_already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l718: Vec<V> = Vec::new();
    for x719 in rt::iter(&{ let o720 = rt::get(&v_understood, rt::k(K + 145 /* words */))?; if rt::truthy(&o720) { o720 } else { V::list(vec![]) } })? {
    let v_word = x719;
    l718.push(rt::lower(&rt::str(&v_word))?);
    }
l718 });
    if !rt::truthy(&rt::method(&rt::g(n::G__CHILD_OF_THEIRS), "intersection", &[v_words.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (!rt::contains(&v_words, rt::k(K + 295 /* my */))? && !rt::contains(&v_words, rt::k(K + 296 /* our */))?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__LIKING), "intersection", &[v_words.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ASKS_FOR_A_PICK_WORDS), "intersection", &[v_words.clone()], &[])?)));
}
static SIG__a_child_who_reads_already: rt::Sig = rt::Sig { name: "_a_child_who_reads_already", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks whether the thing is right for an age, not for a pick.
pub fn _asks_if_a_comic_suits_an_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o724 = rt::get(&{ let o726 = v_understood.clone(); if rt::truthy(&o726) { o726 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o724) { o724 } else { { let o721 = rt::get(&{ let o723 = v_understood.clone(); if rt::truthy(&o723) { o723 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o721) { o721 } else { rt::k(K + 2 /*  */).clone() } } } });
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SUITABILITY_ASK), "search", &[rt::lower(&v_said)?], &[])?)));
}
static SIG__asks_if_a_comic_suits_an_age: rt::Sig = rt::Sig { name: "_asks_if_a_comic_suits_an_age", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The card for the kind of comic the line names, or "" for a line that names none.
pub fn _the_kind_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_card = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o730 = rt::get(&{ let o732 = v_understood.clone(); if rt::truthy(&o732) { o732 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o730) { o730 } else { { let o727 = rt::get(&{ let o729 = v_understood.clone(); if rt::truthy(&o729) { o729 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o727) { o727 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__COMIC_MEANING_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__COMIC_MEANING));
    }
    v_words = V::list({ let mut l733: Vec<V> = Vec::new();
    for x734 in rt::iter(&{ let o735 = rt::get(&{ let o737 = v_understood.clone(); if rt::truthy(&o737) { o737 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 145 /* words */))?; if rt::truthy(&o735) { o735 } else { V::list(vec![]) } })? {
    let v_word = x734;
    l733.push(rt::lower(&rt::str(&v_word))?);
    }
l733 });
    if !rt::truthy(&rt::method(&rt::g(n::G__KIND_ASKS), "intersection", &[v_words.clone()], &[])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l739: for x738 in rt::iter(&rt::method(&rt::g(n::G__KIND_WORDS), "items", &[], &[])?)? {
        let w740 = x738;
        let u740 = rt::unpack(&w740, 2)?;
        v_word = u740[0].clone();
        v_card = u740[1].clone();
        if rt::contains(&v_words, &v_word)? {
            return Ok(v_card.clone());
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__BEGINNER_WORDS), "intersection", &[v_words.clone()], &[])?) || rt::contains(&v_said, rt::k(K + 297 /* where do i start */))? || rt::contains(&v_said, rt::k(K + 298 /* where to start */))?) {
        return Ok(rt::g(n::G__COMIC_BEGINNER));
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_kind_named: rt::Sig = rt::Sig { name: "_the_kind_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Which young reader these words name: "teen", "child", or "" for a grown-up line.
pub fn _reader_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_numbers = a[1].clone();
    let mut v_figure = V::Undef;
    let mut v_age = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__TEEN_WORDS), "intersection", &[v_words.clone()], &[])?) {
        return Ok(rt::k(K + 299 /* teen */).clone());
    }
    'l743: for x741 in rt::iter(&{ let o742 = v_numbers.clone(); if rt::truthy(&o742) { o742 } else { rt::k(K + 144).clone() } })? {
        v_figure = x741;
        if (rt::isa(&v_figure, &[B::dict]) && rt::eq_str(&rt::get(&v_figure, rt::k(K + 301 /* unit */))?, "years")) {
            let r744: Result<(), rt::Exc> = 't744: {
                v_age = rt::tr!('t744, rt::b(B::int, &[rt::tr!('t744, rt::get(&v_figure, rt::k(K + 302 /* value */)))], &[]));
                Ok(())
            };
            if let Err(e744) = r744 {
                if e744.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                    continue 'l743;
                } else
                {
                return Err(e744);
                }
            }
            if { let c745_0 = V::Int(13); let c745_1 = v_age.clone(); rt::le(&c745_0, &c745_1)? && { let c745_2 = V::Int(19); rt::le(&c745_1, &c745_2)? } } {
                return Ok(rt::k(K + 299 /* teen */).clone());
            }
            if rt::le(&v_age, &V::Int(12))? {
                return Ok(rt::k(K + 303 /* child */).clone());
            }
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G__CHILD_OF_THEIRS), "intersection", &[v_words.clone()], &[])?) {
        return Ok(rt::k(K + 303 /* child */).clone());
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__reader_named: rt::Sig = rt::Sig { name: "_reader_named", params: &["words", "numbers"], positional: 2, vararg: false, kwarg: false };

/// The comic shelf, for the reader the line is for.
///
/// A pick for a grown-up is no use to a seven-year-old and Dog Man is an insult to a teenager,
/// so the row reads who it is for: the line first, and then the turns before it, because "my son
/// is 8 and hates reading" then "what about comics" carries the child over and the pick is still
/// for that child.
pub fn _comic_pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    let mut v_reader = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_earlier = V::Undef;
    if rt::truthy(&self::_asks_if_a_comic_suits_an_age(&[v_understood.clone()])?) {
        return Ok(rt::g(n::G__COMIC_SUITABILITY));
    }
    v_words = V::list({ let mut l746: Vec<V> = Vec::new();
    for x747 in rt::iter(&{ let o748 = rt::get(&v_understood, rt::k(K + 145 /* words */))?; if rt::truthy(&o748) { o748 } else { V::list(vec![]) } })? {
    let v_word = x747;
    l746.push(rt::lower(&rt::str(&v_word))?);
    }
l746 });
    if !rt::truthy(&self::_reader_named(&[v_words.clone(), { let o749 = rt::get(&v_understood, rt::k(K + 304 /* numbers */))?; if rt::truthy(&o749) { o749 } else { rt::k(K + 144).clone() } }])?) {
        v_named = self::_the_kind_named(&[v_understood.clone()])?;
        if rt::truthy(&v_named) {
            return Ok(v_named.clone());
        }
    }
    v_reader = self::_reader_named(&[v_words.clone(), { let o750 = rt::get(&v_understood, rt::k(K + 304 /* numbers */))?; if rt::truthy(&o750) { o750 } else { rt::k(K + 144).clone() } }])?;
    if !rt::truthy(&v_reader) {
        'l755: for x751 in rt::iter(&rt::b(B::reversed, &[{ let o752 = rt::get(&{ let o754 = v_memory.clone(); if rt::truthy(&o754) { o754 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 125 /* turns */))?; if rt::truthy(&o752) { o752 } else { V::list(vec![]) } }], &[])?)? {
            v_turn = x751;
            v_said = rt::lower(&rt::str(&{ let o756 = rt::get(&{ let o758 = v_turn.clone(); if rt::truthy(&o758) { o758 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 126 /* user */))?; if rt::truthy(&o756) { o756 } else { rt::k(K + 2 /*  */).clone() } }))?;
            v_earlier = V::list({ let mut l759: Vec<V> = Vec::new();
            for x760 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 305 /* [^a-z']+ */).clone(), v_said.clone()], &[])?)? {
            let v_word = x760;
            if !rt::truthy(&v_word) { continue; }
            l759.push(v_word.clone());
            }
l759 });
            v_reader = self::_reader_named(&[v_earlier.clone(), rt::default(n::G__reader_named, 1)])?;
            if rt::truthy(&v_reader) {
                break 'l755;
            }
        }
    }
    if rt::eq_str(&v_reader, "teen") {
        return Ok(rt::g(n::G__COMIC_FOR_A_TEEN));
    }
    if rt::eq_str(&v_reader, "child") {
        return Ok(rt::g(n::G__COMIC_FOR_A_CHILD));
    }
    return Ok(rt::g(n::G__COMIC_FOR_A_GROWN_UP));
}
static SIG__comic_pick: rt::Sig = rt::Sig { name: "_comic_pick", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the thing the line likes is a kind of book, which the genre rows answer.
pub fn _a_genre_is_the_taste(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o764 = rt::get(&{ let o766 = v_understood.clone(); if rt::truthy(&o766) { o766 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o764) { o764 } else { { let o761 = rt::get(&{ let o763 = v_understood.clone(); if rt::truthy(&o763) { o763 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o761) { o761 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__LIKE_A_GENRE), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_genre_is_the_taste: rt::Sig = rt::Sig { name: "_a_genre_is_the_taste", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The verse just given with another part on the end, or None when that is not the ask.
///
/// The verse is kept rather than replaced: "make it longer" wants more of what was read out,
/// not a different one. The extra part is picked by the thing the verse was about, so the same
/// story asked for longer twice grows the same way.
///
/// Read by `bot/modules/answers.py` before any entry does, and given the typed line rather than
/// the reading: a reading of a follow-up leans on the last ask, so "tell me a story about my
/// holiday" would put "holiday" in the line and fence off the very ask that follows it.
pub fn the_verse_longer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_more = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o767 = v_text.clone(); if rt::truthy(&o767) { o767 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__LONGER_ASK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if { let mut r768 = false;
    'g768: for x769 in rt::iter(&rt::g(n::G__LONGER_NOT_THIS))? {
    let v_one = x769;
    if rt::contains(&v_line, &v_one)? { r768 = true; break 'g768; }
    }
r768 } {
        return Ok(V::None);
    }
    v_said = rt::k(K + 2 /*  */).clone();
    v_thing = rt::k(K + 2 /*  */).clone();
    'l776: for x770 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l771: Vec<V> = Vec::new();
    for x772 in rt::iter(&{ let o773 = rt::get(&{ let o775 = v_memory.clone(); if rt::truthy(&o775) { o775 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 125 /* turns */))?; if rt::truthy(&o773) { o773 } else { V::list(vec![]) } })? {
    let v_one = x772;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l771.push(v_one.clone());
    }
l771 })], &[])?)? {
        v_turn = x770;
        v_said = rt::str(&{ let o777 = rt::get(&v_turn, rt::k(K + 163 /* bot */))?; if rt::truthy(&o777) { o777 } else { rt::k(K + 2 /*  */).clone() } });
        if rt::truthy(&v_said) {
            v_thing = self::_thing(&[rt::str(&{ let o778 = rt::get(&v_turn, rt::k(K + 126 /* user */))?; if rt::truthy(&o778) { o778 } else { rt::k(K + 2 /*  */).clone() } })])?;
            break 'l776;
        }
    }
    if (!rt::truthy(&v_said) || !rt::contains(&v_said, rt::k(K + 191 /* \n */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 306 /* Once more */).clone()], &[])?) {
        v_said = if rt::contains(&v_said, rt::k(K + 191 /* \n */))? { rt::index(&rt::method(&v_said, "split", &[rt::k(K + 191 /* \n */).clone(), V::Int(1)], &[])?, &V::Int(1))? } else { v_said.clone() };
    }
    let w779 = if rt::contains(&v_said, rt::k(K + 191 /* \n */))? { rt::slice(&rt::add(&rt::method(&v_said, "split", &[rt::k(K + 191 /* \n */).clone(), V::Int(1)], &[])?, &V::list(vec![rt::k(K + 2 /*  */).clone()]))?, &V::None, &V::Int(2), &V::None)? } else { V::tuple(vec![rt::k(K + 2 /*  */).clone(), v_said.clone()]) };
    let u779 = rt::unpack(&w779, 2)?;
    v_lead = u779[0].clone();
    v_rest = u779[1].clone();
    if !rt::truthy(&rt::method(&rt::method(&v_lead, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 147 /* : */).clone()], &[])?) {
        let p780_0 = rt::k(K + 2 /*  */).clone();
        let p780_1 = v_said.clone();
        v_lead = p780_0;
        v_rest = p780_1;
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__VERSE_IN_THE_LAST_TURN), "search", &[{ let o781 = v_lead.clone(); if rt::truthy(&o781) { o781 } else { rt::index(&rt::method(&v_rest, "split", &[rt::k(K + 191 /* \n */).clone(), V::Int(1)], &[])?, &V::Int(0))? } }], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__FIXED_COUNT_FORM), "search", &[v_lead.clone()], &[])?) {
        return Ok(V::None);
    }
    v_thing = { let o782 = v_thing.clone(); if rt::truthy(&o782) { o782 } else { rt::g(n::G_GENERIC_STORY_THING) } };
    v_pool = if rt::truthy(&rt::method(&rt::g(n::G__POEM_FORM), "search", &[v_lead.clone()], &[])?) { rt::g(n::G_VERSE_LONGER) } else { rt::g(n::G_STORY_LONGER) };
    v_more = rt::method(&self::_picked(&[v_pool.clone(), v_thing.clone()])?, "format", &[], &[("thing", v_thing.clone())])?;
    return Ok(if rt::truthy(&v_lead) { rt::add(&rt::add(&rt::add(&rt::add(&v_lead, rt::k(K + 191 /* \n */))?, &v_rest)?, rt::k(K + 191 /* \n */))?, &v_more)? } else { rt::add(&rt::add(&v_rest, rt::k(K + 191 /* \n */))?, &v_more)? });
}
static SIG_the_verse_longer: rt::Sig = rt::Sig { name: "the_verse_longer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks for another verse, about the thing it names or the last one's.
///
/// "tell me more about the moon" is a question about the moon and keeps whatever answer it had;
/// the ask has to be the count of verses ("one more", "another one"), not more of the subject.
/// A bare count names no subject, which is the same ask about the verse already on the screen,
/// and it is read first: "write me another" is the ask, not a request to be told how to write.
pub fn _a_second_verse_is_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o783 = v_text.clone(); if rt::truthy(&o783) { o783 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__BARE_COUNT_AGAIN), "match", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 307).clone(), v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SECOND_VERSE_ABOUT), "search", &[v_line.clone()], &[])?)));
}
static SIG__a_second_verse_is_asked_for: rt::Sig = rt::Sig { name: "_a_second_verse_is_asked_for", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing a second-verse ask names: "one more about rain please" names rain.
pub fn _the_subject_from_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after_the_ask = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_subject = V::Undef;
    v_words = V::list({ let mut l784: Vec<V> = Vec::new();
    for x785 in rt::iter(&rt::split(&rt::str(&{ let o786 = v_after_the_ask.clone(); if rt::truthy(&o786) { o786 } else { rt::k(K + 2 /*  */).clone() } }))?)? {
    let v_one = x785;
    if !!rt::truthy(&rt::method(&rt::g(n::G__ASK_POLITENESS), "search", &[v_one.clone()], &[])?) { continue; }
    l784.push(v_one.clone());
    }
l784 });
    v_subject = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?, "strip", &[rt::k(K + 308 /*  ,.!?;: */).clone()], &[])?;
    if (!rt::truthy(&v_subject) || rt::truthy(&rt::method(&rt::g(n::G__NO_SUBJECT), "match", &[v_subject.clone()], &[])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(v_subject.clone());
}
static SIG__the_subject_from_the_ask: rt::Sig = rt::Sig { name: "_the_subject_from_the_ask", params: &["after_the_ask"], positional: 1, vararg: false, kwarg: false };

/// The reply for a verse asked for again when its lead named nothing to be another of.
///
/// "tell me a poem" then "one more" wrote "A short poem about more:" - the ask read as a
/// subject. A verse about nothing has nothing to be another of, so the one word it needs is
/// asked for, which is what `_offer` does for a subject the form cannot carry.
pub fn _the_second_one_short(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lead = a[0].clone();
    let mut v_form = V::Undef;
    v_form = if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 309 /* \\blimerick\\b */).clone(), v_lead.clone(), V::Int(2)], &[])?) { rt::k(K + 178 /* limerick */).clone() } else { if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 310 /* \\bhaiku\\b */).clone(), v_lead.clone(), V::Int(2)], &[])?) { rt::k(K + 176 /* haiku */).clone() } else { rt::k(K + 183 /* poem */).clone() } };
    return Ok(rt::rem(rt::k(K + 311), &v_form)?);
}
static SIG__the_second_one_short: rt::Sig = rt::Sig { name: "_the_second_one_short", params: &["lead"], positional: 1, vararg: false, kwarg: false };

/// The lead of a story written for a listener ("A short one for a 5 year old: ..."), or "".
pub fn _a_child_story_lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::b(B::re_match, &[rt::k(K + 312 /* (A short one for [^:]{1,40}):\\s */).clone(), rt::str(&{ let o787 = v_said.clone(); if rt::truthy(&o787) { o787 } else { rt::k(K + 2 /*  */).clone() } }), V::Int(2)], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::add(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::k(K + 147 /* : */))? } else { rt::k(K + 2 /*  */).clone() });
}
static SIG__a_child_story_lead: rt::Sig = rt::Sig { name: "_a_child_story_lead", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The form the ask names for itself ("another poem"), or "" when it names none.
pub fn _the_form_a_repeat_ask_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    v_named = rt::k(K + 2 /*  */).clone();
    'l790: for x788 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 93 /* [a-z']+ */).clone(), rt::str(&{ let o789 = v_line.clone(); if rt::truthy(&o789) { o789 } else { rt::k(K + 2 /*  */).clone() } })], &[])?)? {
        v_word = x788;
        v_named = { let o791 = rt::get(&rt::g(n::G__FORM_OF_A_WORD), &v_word)?; if rt::truthy(&o791) { o791 } else { v_named.clone() } };
    }
    return Ok(v_named.clone());
}
static SIG__the_form_a_repeat_ask_names: rt::Sig = rt::Sig { name: "_the_form_a_repeat_ask_names", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The form the verse on the screen was written in, read out of its own lead.
pub fn _the_form_of_the_lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lead = a[0].clone();
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 310 /* \\bhaiku\\b */).clone(), v_lead.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 176 /* haiku */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 309 /* \\blimerick\\b */).clone(), v_lead.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 178 /* limerick */).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 313 /* \\bstor(?:y|ies)\\b|\\btale\\b */).clone(), v_lead.clone(), V::Int(2)], &[])?) || rt::truthy(&rt::b(B::re_match, &[rt::k(K + 314 /* here is one\\b */).clone(), v_lead.clone(), V::Int(2)], &[])?)) {
        return Ok(rt::k(K + 202 /* story */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 315 /* \\brap\\b */).clone(), v_lead.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 200 /* rap */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 316 /* \\bsong\\b */).clone(), v_lead.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 201 /* song */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 317 /* \\brhyme\\b */).clone(), v_lead.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 181 /* rhyme */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__POEM_FORM), "search", &[v_lead.clone()], &[])?) {
        return Ok(rt::k(K + 183 /* poem */).clone());
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_form_of_the_lead: rt::Sig = rt::Sig { name: "_the_form_of_the_lead", params: &["lead"], positional: 1, vararg: false, kwarg: false };

/// Another verse, in the form asked for or the form just given, or None.
///
/// A poem asked for "one more about the moon" gets a second poem about the moon and a story asked
/// the same way gets a second story, told from an opening this chat has not had yet. A bare count
/// ("one more", "again", "more please") is the same ask with the thing left out: the thing is the
/// one the verse on the screen was about, read from its own lead, because read as words "one more"
/// is a subject like any other and "A short poem about more poem:" is what that earns. The form
/// is the one the ask names ("another story" after a poem) and otherwise the one just given. A
/// haiku and a limerick are fixed counts of lines, so their second one comes from the form's own
/// list rather than from the table of things.
pub fn the_next_verse(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_told = V::Undef;
    let mut v_child = V::Undef;
    let mut v_story = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_form = V::Undef;
    let mut v_found = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_one = V::Undef;
    let mut v_named = V::Undef;
    let mut v_about_it = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_verse = V::Undef;
    let mut v_noun = V::Undef;
    if !rt::truthy(&self::_a_second_verse_is_asked_for(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o792 = v_text.clone(); if rt::truthy(&o792) { o792 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    v_said = rt::k(K + 2 /*  */).clone();
    'l799: for x793 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l794: Vec<V> = Vec::new();
    for x795 in rt::iter(&{ let o796 = rt::get(&{ let o798 = v_memory.clone(); if rt::truthy(&o798) { o798 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 125 /* turns */))?; if rt::truthy(&o796) { o796 } else { V::list(vec![]) } })? {
    let v_one = x795;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l794.push(v_one.clone());
    }
l794 })], &[])?)? {
        v_turn = x793;
        v_said = rt::str(&{ let o800 = rt::get(&v_turn, rt::k(K + 163 /* bot */))?; if rt::truthy(&o800) { o800 } else { rt::k(K + 2 /*  */).clone() } });
        if rt::truthy(&v_said) {
            break 'l799;
        }
    }
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_told = rt::join(rt::k(K + 0 /*   */), { let mut l801: Vec<V> = Vec::new();
    for x802 in rt::iter(&{ let o803 = rt::get(&{ let o805 = v_memory.clone(); if rt::truthy(&o805) { o805 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 125 /* turns */))?; if rt::truthy(&o803) { o803 } else { V::list(vec![]) } })? {
    let v_turn = x802;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l801.push(rt::str(&{ let o806 = rt::get(&v_turn, rt::k(K + 163 /* bot */))?; if rt::truthy(&o806) { o806 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l801 })?;
    v_child = self::_a_child_story_lead(&[v_said.clone()])?;
    if rt::truthy(&v_child) {
        'l808: for x807 in rt::iter(&rt::g(n::G_CHILD_STORIES))? {
            v_story = x807;
            if !rt::contains(&v_told, &rt::slice(&v_story, &V::None, &V::Int(70), &V::None)?)? {
                return Ok(rt::add(&rt::add(&v_child, rt::k(K + 0 /*   */))?, &v_story)?);
            }
        }
        return Ok(V::None);
    }
    if !rt::contains(&v_said, rt::k(K + 191 /* \n */))? {
        return Ok(V::None);
    }
    v_lead = rt::index(&rt::method(&v_said, "split", &[rt::k(K + 191 /* \n */).clone(), V::Int(1)], &[])?, &V::Int(0))?;
    if !rt::truthy(&rt::method(&rt::method(&v_lead, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 147 /* : */).clone()], &[])?) {
        return Ok(V::None);
    }
    v_form = { let o809 = self::_the_form_a_repeat_ask_names(&[v_line.clone()])?; if rt::truthy(&o809) { o809 } else { self::_the_form_of_the_lead(&[v_lead.clone()])? } };
    if !rt::truthy(&v_form) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G__SECOND_VERSE_ABOUT), "search", &[v_line.clone()], &[])?;
    v_subject = self::_the_subject_from_the_ask(&[if rt::truthy(&v_found) { rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)? } else { rt::k(K + 2 /*  */).clone() }])?;
    v_thing = if rt::truthy(&v_subject) { self::_thing(&[v_line.clone()])? } else { rt::k(K + 2 /*  */).clone() };
    if !rt::truthy(&v_subject) {
        'l817: for x810 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l811: Vec<V> = Vec::new();
        for x812 in rt::iter(&{ let o813 = rt::get(&{ let o815 = v_memory.clone(); if rt::truthy(&o815) { o815 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 125 /* turns */))?; if rt::truthy(&o813) { o813 } else { V::list(vec![]) } })? {
        let v_turn = x812;
        if !(rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 163 /* bot */))?)) { continue; }
        l811.push(rt::str(&{ let o816 = rt::get(&v_turn, rt::k(K + 163 /* bot */))?; if rt::truthy(&o816) { o816 } else { rt::k(K + 2 /*  */).clone() } }));
        }
l811 })], &[])?)? {
            v_one = x810;
            v_named = rt::method(&rt::g(n::G__THE_SUBJECT_IN_A_LEAD), "search", &[rt::index(&rt::method(&v_one, "split", &[rt::k(K + 191 /* \n */).clone(), V::Int(1)], &[])?, &V::Int(0))?], &[])?;
            if !rt::truthy(&v_named) {
                continue 'l817;
            }
            v_subject = rt::strip(&rt::index(&rt::method(&self::_the_subject_from_the_ask(&[rt::method(&v_named, "group", &[V::Int(1)], &[])?])?, "split", &[rt::k(K + 318 /* , */).clone()], &[])?, &V::Int(0))?)?;
            if rt::truthy(&v_subject) {
                break 'l817;
            }
        }
    }
    if (!rt::truthy(&v_thing) && rt::truthy(&v_subject)) {
        v_thing = self::_thing(&[rt::add(rt::k(K + 319 /* about  */), &v_subject)?])?;
    }
    if rt::contains(rt::k(K + 320), &v_form)? {
        v_about_it = if (rt::truthy(&v_subject) && rt::truthy(&v_thing)) { self::_say(&[v_form.clone(), v_thing.clone(), v_subject.clone(), V::None])? } else { V::None };
        if (rt::truthy(&v_about_it) && rt::contains(&v_about_it, rt::k(K + 191 /* \n */))? && !rt::contains(&v_told, &v_about_it)?) {
            return Ok(v_about_it.clone());
        }
        v_lines = rt::get(&rt::g(n::G_NO_SUBJECT_VERSE), &v_form)?;
        if (rt::truthy(&v_lines) && !rt::contains(&v_told, &rt::index(&v_lines, &V::Int(0))?)?) {
            return Ok(rt::add(&rt::rem(rt::k(K + 321 /* Another %s:\n */), &v_form)?, &rt::method(rt::k(K + 191 /* \n */), "join", &[v_lines.clone()], &[])?)?);
        }
        v_verse = if rt::truthy(&v_thing) { rt::get(&rt::g(n::G_POEMS), &v_thing)? } else { V::None };
        if rt::truthy(&v_verse) {
            v_lines = V::list({ let mut l818: Vec<V> = Vec::new();
            for x819 in rt::iter(&v_verse)? {
            let v_one = x819;
            l818.push(rt::method(&v_one, "format", &[], &[("thing", v_thing.clone())])?);
            }
l818 });
            if !rt::contains(&v_told, &rt::index(&v_lines, &V::Int(0))?)? {
                return Ok(rt::add(&rt::rem(rt::k(K + 322), &V::tuple(vec![v_form.clone(), v_subject.clone()]))?, &rt::method(rt::k(K + 191 /* \n */), "join", &[v_lines.clone()], &[])?)?);
            }
        }
        return Ok(self::_the_second_one_short(&[v_lead.clone()])?);
    }
    if rt::eq_str(&v_form, "story") {
        if (!rt::truthy(&v_subject) || !rt::truthy(&v_thing)) {
            return Ok(self::_the_second_one_short(&[v_lead.clone()])?);
        }
        return Ok(rt::add(&rt::add(&rt::method(&rt::index(&rt::g(n::G_STORY_LEADING), rt::k(K + 202 /* story */))?, "format", &[], &[("subject", v_subject.clone())])?, rt::k(K + 191 /* \n */))?, &self::_the_opening_not_said_yet(&[v_thing.clone(), v_memory.clone(), rt::default(n::G__the_opening_not_said_yet, 2)])?)?);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G__THE_COUNT_AGAIN), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__BARE_COUNT_AGAIN), "match", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_subject) || !rt::truthy(&v_thing)) {
        return Ok(self::_the_second_one_short(&[v_lead.clone()])?);
    }
    v_noun = v_form.clone();
    'l821: for x820 in rt::iter(&V::tuple(vec![rt::get(&rt::g(n::G_POEMS), &v_thing)?, rt::g(n::G_GENERIC_POEM), rt::g(n::G_GENERIC_POEM_TWO)]))? {
        v_verse = x820;
        if !rt::truthy(&v_verse) {
            continue 'l821;
        }
        v_lines = V::list({ let mut l822: Vec<V> = Vec::new();
        for x823 in rt::iter(&v_verse)? {
        let v_one = x823;
        l822.push(rt::method(&v_one, "format", &[], &[("thing", v_thing.clone())])?);
        }
l822 });
        if !rt::contains(&v_told, &rt::index(&v_lines, &V::Int(0))?)? {
            return Ok(rt::add(&rt::rem(rt::k(K + 323 /* Another %s about %s:\n */), &V::tuple(vec![v_noun.clone(), v_subject.clone()]))?, &rt::method(rt::k(K + 191 /* \n */), "join", &[v_lines.clone()], &[])?)?);
        }
    }
    return Ok(rt::add(&rt::rem(rt::k(K + 323 /* Another %s about %s:\n */), &V::tuple(vec![v_noun.clone(), v_subject.clone()]))?, &rt::join(rt::k(K + 191 /* \n */), { let mut l824: Vec<V> = Vec::new();
    for x825 in rt::iter(&rt::g(n::G_GENERIC_POEM_TWO))? {
    let v_one = x825;
    l824.push(rt::method(&v_one, "format", &[], &[("thing", v_thing.clone())])?);
    }
l824 })?)?);
}
static SIG_the_next_verse: rt::Sig = rt::Sig { name: "the_next_verse", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// An entry reply that keeps to a length the line states.
///
/// A row whose answer is a list of films was written without a limit in mind, and the person who
/// says "under two hours" gets a list that ignores it. One wrapper over the reply fixes every
/// such row at once, and the list is untouched on a line that states no length.
pub fn _film_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = { static SIG: rt::Sig = rt::Sig { name: "said", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::rem(rt::k(K + 161 /* %s %s */), &V::tuple(vec![if rt::isa(&v_understood, &[B::dict]) { { let o826 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o826) { o826 } else { rt::k(K + 2 /*  */).clone() } } } else { rt::k(K + 2 /*  */).clone() }, if rt::isa(&v_understood, &[B::dict]) { { let o827 = rt::get(&v_understood, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o827) { o827 } else { rt::k(K + 2 /*  */).clone() } } } else { rt::k(K + 2 /*  */).clone() }]))?;
    return Ok(self::_films_within(&[v_text.clone(), v_line.clone()])?);
}) };
    return Ok(v_said.clone());
}
static SIG__film_list: rt::Sig = rt::Sig { name: "_film_list", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the noun at `said[at]` is the person's own, so the music row is not the answer.
pub fn _somebodys_own_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_before = V::Undef;
    if !rt::truthy(&v_at) {
        return Ok(V::Bool(false));
    }
    v_before = rt::index(&v_said, &rt::sub(&v_at, &V::Int(1))?)?;
    if (!rt::contains(&rt::g(n::G__POSSESSIVE), &v_before)? && !(rt::ge(&v_at, &V::Int(2))? && rt::contains(&rt::g(n::G__POSSESSIVE), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_said, &rt::sub(&v_at, &V::Int(2))?, &v_at, &V::None)?], &[])?)?)) {
        return Ok(V::Bool(false));
    }
    if (rt::eq_str(&v_before, "your") || rt::truthy(&rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_said, &rt::sub(&v_at, &V::Int(2))?, &v_at, &V::None)?], &[])?, "endswith", &[rt::k(K + 324 /* your */).clone()], &[])?)) {
        return Ok(V::Bool({ let mut r828 = false;
        'g828: for x829 in rt::iter(&rt::g(n::G__LOOKING_FOR_THE_THING))? {
        let v_one = x829;
        if rt::contains(&v_said, &v_one)? { r828 = true; break 'g828; }
        }
r828 }));
    }
    return Ok(V::Bool(true));
}
static SIG__somebodys_own_thing: rt::Sig = rt::Sig { name: "_somebodys_own_thing", params: &["said", "at"], positional: 2, vararg: false, kwarg: false };

/// False when the line's key word is the everyday word rather than the music one.
pub fn _music_elsewhere(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_word = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_elsewhere = V::Undef;
    v_said = V::list({ let mut l830: Vec<V> = Vec::new();
    for x831 in rt::iter(&{ let o832 = rt::get(&v_understood, rt::k(K + 145 /* words */))?; if rt::truthy(&o832) { o832 } else { rt::k(K + 144).clone() } })? {
    let v_word = x831;
    l830.push(rt::lower(&rt::str(&v_word))?);
    }
l830 });
    v_flat = rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?;
    'l834: for x833 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_MUSIC_TERMS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_word = x833;
        v_forms = V::list({ let mut l835: Vec<V> = Vec::new();
        for x836 in rt::iter(&rt::b(B::enumerate, &[v_said.clone()], &[])?)? {
        let u837 = rt::unpack(&x836, 2)?;
        let v_at = u837[0].clone();
        let v_one = u837[1].clone();
        if !(rt::eq(&v_one, &v_word) || rt::eq(&v_one, &rt::add(&v_word, rt::k(K + 90 /* s */))?)) { continue; }
        l835.push(v_at.clone());
        }
l835 });
        if (rt::truthy(&v_forms) || (rt::contains(&v_word, rt::k(K + 0 /*   */))? && rt::contains(&v_flat, &v_word)?)) {
            v_elsewhere = V::list({ let mut l838: Vec<V> = Vec::new();
            for x839 in rt::iter(&rt::g(n::G__A_MUSIC_WORD))? {
            let v_one = x839;
            if !!rt::contains(&V::tuple(vec![v_word.clone(), rt::add(&v_word, rt::k(K + 90 /* s */))?]), &v_one)? { continue; }
            l838.push(v_one.clone());
            }
l838 });
            if (rt::contains(&rt::g(n::G__A_THING_OF_THEIRS), &v_word)? && { let mut r840 = false;
            'g840: for x841 in rt::iter(&v_forms)? {
            let v_at = x841;
            if rt::truthy(&self::_somebodys_own_thing(&[v_said.clone(), v_at.clone()])?) { r840 = true; break 'g840; }
            }
r840 } && !{ let mut r842 = false;
            'g842: for x843 in rt::iter(&v_elsewhere)? {
            let v_one = x843;
            if (rt::contains(&v_said, &v_one)? || rt::contains(&v_flat, &v_one)?) { r842 = true; break 'g842; }
            }
r842 }) {
                return Ok(V::Bool(false));
            }
            if (rt::contains(&rt::g(n::G__NEEDS_A_MUSIC_WORD), &v_word)? && !{ let mut r844 = false;
            'g844: for x845 in rt::iter(&rt::g(n::G__A_MUSIC_WORD))? {
            let v_one = x845;
            if (rt::contains(&v_said, &v_one)? || rt::contains(&v_flat, &v_one)?) { r844 = true; break 'g844; }
            }
r844 }) {
                return Ok(V::Bool(false));
            }
            return Ok(V::Bool(!{ let mut r846 = false;
            'g846: for x847 in rt::iter(&rt::method(&rt::g(n::G__MUSIC_ELSEWHERE), "get", &[v_word.clone(), rt::k(K + 144).clone()], &[])?)? {
            let v_one = x847;
            if (rt::contains(&v_said, &v_one)? || rt::contains(&v_flat, &v_one)?) { r846 = true; break 'g846; }
            }
r846 }));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__music_elsewhere: rt::Sig = rt::Sig { name: "_music_elsewhere", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _music_term(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_word = V::Undef;
    let mut v_beside = V::Undef;
    v_said = V::list({ let mut l848: Vec<V> = Vec::new();
    for x849 in rt::iter(&{ let o850 = rt::get(&v_understood, rt::k(K + 145 /* words */))?; if rt::truthy(&o850) { o850 } else { rt::k(K + 144).clone() } })? {
    let v_word = x849;
    l848.push(rt::lower(&rt::str(&v_word))?);
    }
l848 });
    v_flat = rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?;
    'l852: for x851 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_MUSIC_TERMS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_word = x851;
        if (rt::contains(&v_said, &v_word)? || (rt::contains(&v_word, rt::k(K + 0 /*   */))? && rt::contains(&v_flat, &v_word)?)) {
            v_beside = rt::get(&rt::g(n::G__MUSIC_WORD_BESIDE), &v_word)?;
            if (rt::truthy(&v_beside) && !{ let mut r853 = false;
            'g853: for x854 in rt::iter(&v_beside)? {
            let v_one = x854;
            if (rt::contains(&v_said, &v_one)? || rt::contains(&v_flat, &v_one)?) { r853 = true; break 'g853; }
            }
r853 }) {
                continue 'l852;
            }
            return Ok(rt::index(&rt::g(n::G_MUSIC_TERMS), &v_word)?);
        }
    }
    return Ok(rt::k(K + 325).clone());
}
static SIG__music_term: rt::Sig = rt::Sig { name: "_music_term", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// "what is a bridge" on its own is a river crossing, a card game or a dental job.
///
/// The row's second pair of words was meant to hold it back, and it did not: a one-word key
/// clears the threshold on its own, so the bare question came back as the section of a song.
/// The music word has to be somewhere in the line for this row to answer.
pub fn _a_bridge_in_music(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_low = V::Undef;
    v_clean = rt::get(&v_understood, rt::k(K + 4 /* clean */))?;
    if !rt::isa(&v_clean, &[B::str]) {
        return Ok(V::Bool(false));
    }
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&v_clean)?)?, rt::k(K + 0 /*   */))?;
    return Ok(V::Bool({ let mut r855 = false;
    'g855: for x856 in rt::iter(rt::k(K + 326))? {
    let v_word = x856;
    if (rt::contains(&v_low, &rt::rem(rt::k(K + 3 /*  %s  */), &v_word)?)? || rt::truthy(&rt::method(&rt::strip(&v_low)?, "startswith", &[rt::add(&v_word, rt::k(K + 0 /*   */))?], &[])?)) { r855 = true; break 'g855; }
    }
r855 }));
}
static SIG__a_bridge_in_music: rt::Sig = rt::Sig { name: "_a_bridge_in_music", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _instrument_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_name = V::Undef;
    v_said = V::list({ let mut l857: Vec<V> = Vec::new();
    for x858 in rt::iter(&{ let o859 = rt::get(&v_understood, rt::k(K + 145 /* words */))?; if rt::truthy(&o859) { o859 } else { rt::k(K + 144).clone() } })? {
    let v_word = x858;
    l857.push(rt::lower(&rt::str(&v_word))?);
    }
l857 });
    v_flat = rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?;
    'l861: for x860 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G__INSTRUMENT_COUNTS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x860;
        if (rt::contains(&v_said, &v_name)? || rt::contains(&v_flat, &v_name)?) {
            return Ok(rt::index(&rt::g(n::G__INSTRUMENT_COUNTS), &v_name)?);
        }
    }
    return Ok(rt::k(K + 327).clone());
}
static SIG__instrument_count: rt::Sig = rt::Sig { name: "_instrument_count", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _music_practice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 0 /*   */), { let mut l862: Vec<V> = Vec::new();
    for x863 in rt::iter(&{ let o864 = rt::get(&v_understood, rt::k(K + 145 /* words */))?; if rt::truthy(&o864) { o864 } else { rt::k(K + 144).clone() } })? {
    let v_word = x863;
    l862.push(rt::lower(&rt::str(&v_word))?);
    }
l862 })?;
    if { let mut r865 = false;
    'g865: for x866 in rt::iter(&rt::g(n::G__READ_MUSIC_WORDS))? {
    let v_word = x866;
    if rt::contains(&v_said, &v_word)? { r865 = true; break 'g865; }
    }
r865 } {
        return Ok(rt::add(&rt::add(&rt::g(n::G__PRACTICE_READ_MUSIC), rt::k(K + 0 /*   */))?, &rt::g(n::G__PRACTICE_CORE))?);
    }
    return Ok(rt::g(n::G__PRACTICE_CORE));
}
static SIG__music_practice: rt::Sig = rt::Sig { name: "_music_practice", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the conversation the line sits in is a party, friends over, or a child.
///
/// "any games" on its own is a request for a game to play, but three deck chats send it at the
/// end of one about a birthday party ("im planning a kids party" / "any games"), and a real chat
/// sends it after "weve got friends over saturday" / "five of us". A short line carries almost
/// none of that: the standing topic says family-and-parenting or friends-and-relationships for
/// those chats and entertainment for a bare "any games", and when the topic does not say it, the
/// line the question leans on still names the crowd. Those turns belong to the party, group and
/// children's rows, which answer them with games for the people in the room.
pub fn _not_a_crowd(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_leaning = V::Undef;
    let mut v_words = V::Undef;
    let mut v_flat = V::Undef;
    if rt::eq_str(&rt::str(&{ let o867 = rt::get(&v_understood, rt::k(K + 166 /* topic */))?; if rt::truthy(&o867) { o867 } else { rt::k(K + 2 /*  */).clone() } }), "family-and-parenting") {
        return Ok(V::Bool(false));
    }
    v_leaning = { let o869 = rt::get(&v_understood, rt::k(K + 162 /* leans_on */))?; if rt::truthy(&o869) { o869 } else { V::dict(rt::Dict::default()) } };
    if rt::isa(&v_leaning, &[B::dict]) {
        v_words = V::list({ let mut l870: Vec<V> = Vec::new();
        for x871 in rt::iter(&{ let o872 = rt::get(&v_leaning, rt::k(K + 145 /* words */))?; if rt::truthy(&o872) { o872 } else { rt::k(K + 144).clone() } })? {
        let v_word = x871;
        l870.push(rt::lower(&rt::str(&v_word))?);
        }
l870 });
        let _ = rt::method(&v_words, "append", &[rt::lower(&rt::str(&{ let o873 = rt::get(&v_leaning, rt::k(K + 213 /* subject */))?; if rt::truthy(&o873) { o873 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
        let _ = rt::method(&v_words, "append", &[rt::lower(&rt::str(&{ let o874 = rt::get(&v_leaning, rt::k(K + 7 /* text */))?; if rt::truthy(&o874) { o874 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
        v_flat = rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?;
        if { let mut r875 = false;
        'g875: for x876 in rt::iter(&rt::g(n::G__A_CROWD))? {
        let v_word = x876;
        if rt::contains(&v_flat, &v_word)? { r875 = true; break 'g875; }
        }
r875 } {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__not_a_crowd: rt::Sig = rt::Sig { name: "_not_a_crowd", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when a child has been named in this conversation, and not as a teenager.
///
/// "my boy is 9 and into dinosaurs" / "what should we do at the weekend" / "any games" wants
/// *Dobble* and a treasure hunt, not *Hades*: a game for a grown-up alone is the wrong pick for a
/// nine year old, and the line that named the child is two turns back.
pub fn _a_child_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_ages = V::Undef;
    'l879: for x877 in rt::iter(&rt::slice(&{ let o878 = rt::get(&v_memory, rt::k(K + 125 /* turns */))?; if rt::truthy(&o878) { o878 } else { rt::k(K + 144).clone() } }, &V::Int(-8), &V::None, &V::None)?)? {
        v_said = x877;
        v_words = rt::lower(&rt::str(&{ let o880 = rt::get(&{ let o882 = v_said.clone(); if rt::truthy(&o882) { o882 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 126 /* user */))?; if rt::truthy(&o880) { o880 } else { rt::k(K + 2 /*  */).clone() } }))?;
        if (!rt::truthy(&v_words) || !{ let mut r883 = false;
        'g883: for x884 in rt::iter(&rt::g(n::G__CHILD_WORDS))? {
        let v_word = x884;
        if rt::contains(&v_words, &v_word)? { r883 = true; break 'g883; }
        }
r883 }) {
            continue 'l879;
        }
        v_ages = V::list({ let mut l885: Vec<V> = Vec::new();
        for x886 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 329 /* \\b(\\d{1,2})\\s*(?:years? old|year old|yo)\\b */).clone(), v_words.clone()], &[])?)? {
        let v_age = x886;
        l885.push(rt::b(B::int, &[v_age.clone()], &[])?);
        }
l885 });
        if (rt::truthy(&v_ages) && rt::ge(&rt::b(B::min, &[v_ages.clone()], &[])?, &V::Int(13))?) {
            continue 'l879;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__a_child_in_the_chat: rt::Sig = rt::Sig { name: "_a_child_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A game for what the line says about it: a platform, a mood, or someone to play with.
pub fn _the_game_pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let _ = rt::import_from(crate::knowledge::kept_animals::ID, "keeping_an_animal")?;
    if rt::truthy(&crate::knowledge::kept_animals::keeping_an_animal(&[v_reading.clone()])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_line = rt::rem(rt::k(K + 161 /* %s %s */), &V::tuple(vec![{ let o887 = rt::get(&v_reading, rt::k(K + 4 /* clean */))?; if rt::truthy(&o887) { o887 } else { rt::k(K + 2 /*  */).clone() } }, { let o888 = rt::get(&v_reading, rt::k(K + 21 /* norm_text */))?; if rt::truthy(&o888) { o888 } else { rt::k(K + 2 /*  */).clone() } }]))?;
    v_line = rt::lower(&v_line)?;
    if rt::truthy(&self::_a_child_in_the_chat(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 330).clone());
    }
    'l890: for x889 in rt::iter(&rt::g(n::G_GAME_PICKS))? {
        let w891 = x889;
        let u891 = rt::unpack(&w891, 2)?;
        v_words = u891[0].clone();
        v_said = u891[1].clone();
        if { let mut r892 = false;
        'g892: for x893 in rt::iter(&v_words)? {
        let v_word = x893;
        if rt::contains(&v_line, &v_word)? { r892 = true; break 'g892; }
        }
r892 } {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 331).clone());
}
static SIG__the_game_pick: rt::Sig = rt::Sig { name: "_the_game_pick", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about which machine to buy, not which game to play.
pub fn _a_hardware_decision(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::rem(rt::k(K + 3 /*  %s  */), &rt::method(&rt::lower(&rt::str(&{ let o894 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o894) { o894 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 5 /* - */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?;
    if !{ let mut r895 = false;
    'g895: for x896 in rt::iter(&rt::g(n::G__PLATFORMS))? {
    let v_word = x896;
    if rt::contains(&v_clean, &v_word)? { r895 = true; break 'g895; }
    }
r895 } {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__BUYING_THE_MACHINE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r897 = false;
    'g897: for x898 in rt::iter(&rt::g(n::G__MACHINE_SHAPES))? {
    let v_shape = x898;
    if rt::contains(&v_clean, &v_shape)? { r897 = true; break 'g897; }
    }
r897 }));
}
static SIG__a_hardware_decision: rt::Sig = rt::Sig { name: "_a_hardware_decision", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is not asking for a pick: a crowd, a named title, or a skill question.
///
/// "what can i play on my own" was answered with loneliness advice, "is monopoly a good game"
/// with *Hades* and *Stardew Valley*, and "how do i get better at video games" with the same
/// pick list. None of the three is a request for a game to buy: the first names nobody to play
/// with, the second is a question about a game the person already knows, and the third asks how
/// to improve. All three stand down here so the row that answers them can.
pub fn _a_game_pick_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_judged = V::Undef;
    let mut v_title = V::Undef;
    if !rt::truthy(&self::_not_a_crowd(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_hardware_decision(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_clean = rt::rem(rt::k(K + 3 /*  %s  */), &rt::method(&rt::lower(&rt::str(&{ let o899 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o899) { o899 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 5 /* - */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?;
    if { let mut r900 = false;
    'g900: for x901 in rt::iter(rt::k(K + 332))? {
    let v_shape = x901;
    if rt::contains(&v_clean, &v_shape)? { r900 = true; break 'g900; }
    }
r900 } {
        return Ok(V::Bool(false));
    }
    v_judged = V::Bool({ let mut r902 = false;
    'g902: for x903 in rt::iter(&rt::g(n::G_GAME_JUDGED))? {
    let v_shape = x903;
    if rt::contains(&v_clean, &v_shape)? { r902 = true; break 'g902; }
    }
r902 });
    if rt::truthy(&v_judged) {
        'l905: for x904 in rt::iter(&rt::g(n::G_NAMED_GAME_TITLES))? {
            v_title = x904;
            if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 6 /* (?<![a-z])%s(?![a-z]) */), &rt::b(B::re_escape, &[v_title.clone()], &[])?)?, v_clean.clone()], &[])?) {
                return Ok(V::Bool(false));
            }
        }
    }
    return Ok(V::Bool(true));
}
static SIG__a_game_pick_line: rt::Sig = rt::Sig { name: "_a_game_pick_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A game one person can play tonight.
pub fn _the_solo_game(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    if rt::truthy(&self::_a_child_in_the_chat(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 333).clone());
    }
    return Ok(rt::k(K + 334).clone());
}
static SIG__the_solo_game: rt::Sig = rt::Sig { name: "_the_solo_game", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_owns_the_deed, rt::import_from(crate::compose::repair::ID, "owns_the_deed")?);
    rt::gset(n::G_asks_for_one_more, rt::import_from(crate::understanding::attempts::ID, "asks_for_one_more")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G__AMBIGUOUS_CITY_WORDS, rt::k(K + 335).clone());
    rt::gset(n::G__a_chess_line, rt::def(&SIG__a_chess_line, vec![], self::_a_chess_line));
    rt::gset(n::G__CHESS_WORDS, rt::pattern(rt::k(K + 336), &V::Int(0))?);
    rt::gset(n::G__CASTLING_VERB, rt::pattern(rt::k(K + 337), &V::Int(0))?);
    rt::gset(n::G__no_city_is_named, rt::def(&SIG__no_city_is_named, vec![], self::_no_city_is_named));
    rt::gset(n::G_ANSWERS, rt::k(K + 338).clone());
    rt::gset(n::G_WATCHING, rt::k(K + 339).clone());
    rt::gset(n::G_CHILD, rt::k(K + 340).clone());
    rt::gset(n::G_SCREEN_TIME, rt::k(K + 341).clone());
    rt::gset(n::G_SPORT, rt::k(K + 342).clone());
    rt::gset(n::G_WORKS, rt::k(K + 343).clone());
    rt::gset(n::G_WHO_MAKERS, rt::k(K + 344).clone());
    rt::gset(n::G_VIEWS, rt::k(K + 345).clone());
    rt::gset(n::G_JUDGE_ASKS, rt::k(K + 346).clone());
    rt::gset(n::G_JUDGE_WORDS, rt::k(K + 347).clone());
    rt::gset(n::G_VERDICT_ASKS, rt::k(K + 348).clone());
    rt::gset(n::G_A_PLACE_NOT_A_WORK, rt::k(K + 349).clone());
    rt::gset(n::G__THE_OFFICE_IS, rt::pattern(rt::k(K + 350), &V::Int(0))?);
    rt::gset(n::G_WANT_ASKS, rt::k(K + 351).clone());
    rt::gset(n::G_ANY_MOOD_ASKS, rt::k(K + 352).clone());
    rt::gset(n::G_NOT_A_MOOD_PICK, rt::k(K + 353).clone());
    rt::gset(n::G_PICK_ASKS, rt::k(K + 354).clone());
    rt::gset(n::G_UNNAMED_ASKS, rt::k(K + 355).clone());
    rt::gset(n::G_HABIT_ASKS, rt::k(K + 356).clone());
    rt::gset(n::G_NOT_A_VERDICT, rt::add(&rt::g_checked(n::G_HABIT_ASKS, "HABIT_ASKS")?, rt::k(K + 357))?);
    rt::gset(n::G_SEEN_ALREADY, rt::pattern(rt::k(K + 358), &V::Int(0))?);
    rt::gset(n::G_AGE_ASK, rt::pattern(rt::k(K + 359), &V::Int(0))?);
    rt::gset(n::G_ASKING_FIRST, rt::pattern(rt::k(K + 360), &V::Int(0))?);
    rt::gset(n::G__SMALL, rt::const_set(rt::k(K + 361), true));
    rt::gset(n::G__title, rt::def(&SIG__title, vec![], self::_title));
    rt::gset(n::G_who_made, rt::def(&SIG_who_made, vec![], self::who_made));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_BOOK_AUTHORS, rt::k(K + 362).clone());
    rt::gset(n::G_TITLE_SPELLING, rt::k(K + 363).clone());
    rt::gset(n::G_AUTHOR_KEYS, rt::b(B::tuple, &[rt::b(B::dict_fromkeys, &[rt::generator({ let mut l906: Vec<V> = Vec::new();
    for x907 in rt::iter(&rt::g_checked(n::G_BOOK_AUTHORS, "BOOK_AUTHORS")?)? {
    let u908 = rt::unpack(&x907, 2)?;
    let v__title = u908[0].clone();
    let v_writer = u908[1].clone();
    l906.push(rt::lower(&rt::index(&rt::split(&v_writer)?, &V::Int(-1))?)?);
    }
l906 })], &[])?], &[])?);
    rt::gset(n::G_AUTHOR_ALSO, rt::k(K + 364).clone());
    rt::gset(n::G_ASKED_WROTE, rt::k(K + 365).clone());
    rt::gset(n::G__author_key, rt::def(&SIG__author_key, vec![], self::_author_key));
    rt::gset(n::G__titles_of, rt::def(&SIG__titles_of, vec![], self::_titles_of));
    rt::gset(n::G__title_in, rt::def(&SIG__title_in, vec![], self::_title_in));
    rt::gset(n::G__author_in, rt::def(&SIG__author_in, vec![V::Undef, V::None], self::_author_in));
    rt::gset(n::G_TITLE_AS, rt::k(K + 366).clone());
    rt::gset(n::G_TITLE_SMALL, rt::k(K + 367).clone());
    rt::gset(n::G__display, rt::def(&SIG__display, vec![], self::_display));
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__list_words, rt::def(&SIG__list_words, vec![], self::_list_words));
    rt::gset(n::G__who_wrote, rt::def(&SIG__who_wrote, vec![], self::_who_wrote));
    rt::gset(n::G_BOOK_MATCHES, rt::k(K + 368).clone());
    rt::gset(n::G_BOOK_LIKE_ASKS, rt::k(K + 369).clone());
    rt::gset(n::G_BOOK_LIKE_THINGS, rt::add(rt::k(K + 233), &V::tuple({ let mut l909: Vec<V> = Vec::new();
    for x910 in rt::iter(&rt::g_checked(n::G_BOOK_MATCHES, "BOOK_MATCHES")?)? {
    let u911 = rt::unpack(&x910, 2)?;
    let v_title = u911[0].clone();
    let v__reply = u911[1].clone();
    l909.push(v_title.clone());
    }
l909 }))?);
    rt::gset(n::G_LIKE_A_NAMED_BOOK, rt::pattern(rt::k(K + 370), &V::Int(0))?);
    rt::gset(n::G__book_title_named, rt::def(&SIG__book_title_named, vec![], self::_book_title_named));
    rt::gset(n::G__book_like, rt::def(&SIG__book_like, vec![], self::_book_like));
    rt::gset(n::G_CHILD_WORDS, rt::k(K + 371).clone());
    rt::gset(n::G__AGE_SHAPES, rt::k(K + 372).clone());
    rt::gset(n::G__PARTY_TINY, rt::k(K + 373).clone());
    rt::gset(n::G__PARTY_MIDDLE, rt::k(K + 374).clone());
    rt::gset(n::G__PARTY_OLDER, rt::k(K + 375).clone());
    rt::gset(n::G__PARTY_ANY, rt::k(K + 376).clone());
    rt::gset(n::G__age_in, rt::def(&SIG__age_in, vec![], self::_age_in));
    rt::gset(n::G__party_games_for_kids, rt::def(&SIG__party_games_for_kids, vec![], self::_party_games_for_kids));
    rt::gset(n::G__indoors, rt::def(&SIG__indoors, vec![], self::_indoors));
    rt::gset(n::G__listen_when, rt::def(&SIG__listen_when, vec![], self::_listen_when));
    rt::gset(n::G__family_film, rt::def(&SIG__family_film, vec![], self::_family_film));
    rt::gset(n::G_FILM_MATCHES, rt::k(K + 377).clone());
    rt::gset(n::G_AFTER_TITLE_WORDS, V::tuple({ let mut l912: Vec<V> = Vec::new();
    for x913 in rt::iter(&rt::g_checked(n::G_FILM_MATCHES, "FILM_MATCHES")?)? {
    let u914 = rt::unpack(&x913, 2)?;
    let v_title = u914[0].clone();
    let v__ = u914[1].clone();
    l912.push(v_title.clone());
    }
l912 }));
    rt::gset(n::G_PLAIN_TITLES, rt::b(B::frozenset, &[rt::k(K + 378).clone()], &[])?);
    rt::gset(n::G_PLAIN_SENSE, rt::k(K + 379).clone());
    rt::gset(n::G_WORK_EVIDENCE, rt::k(K + 380).clone());
    rt::gset(n::G_NEXT_EVIDENCE, rt::k(K + 381).clone());
    rt::gset(n::G_MAKING_UP, rt::k(K + 382).clone());
    rt::gset(n::G_EASY_FILM_LIST, rt::k(K + 383).clone());
    rt::gset(n::G__ASKS_FOR_A_FILM, rt::pattern(rt::k(K + 384), &V::Int(0))?);
    rt::gset(n::G_GENTLE_LIST, rt::k(K + 385).clone());
    rt::gset(n::G__the_gentle_list, rt::def(&SIG__the_gentle_list, vec![], self::_the_gentle_list));
    rt::gset(n::G__the_chat_turned_down, rt::def(&SIG__the_chat_turned_down, vec![V::Undef, V::Undef, V::None], self::_the_chat_turned_down));
    rt::gset(n::G__the_mood_the_chat_turned_down, rt::def(&SIG__the_mood_the_chat_turned_down, vec![], self::_the_mood_the_chat_turned_down));
    rt::gset(n::G__the_mood_the_chat_holds, rt::def(&SIG__the_mood_the_chat_holds, vec![], self::_the_mood_the_chat_holds));
    rt::gset(n::G__film_like, rt::def(&SIG__film_like, vec![], self::_film_like));
    rt::gset(n::G_SCARE_WORDS, rt::b(B::frozenset, &[rt::k(K + 386).clone()], &[])?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_SCARE_TURNED_DOWN, rt::b(B::frozenset, &[rt::k(K + 387).clone()], &[])?);
    rt::gset(n::G_SCARE_REFUSED_AFTER, rt::pattern(rt::k(K + 388), &V::Int(2))?);
    rt::gset(n::G_NOT_A_TURN_DOWN, rt::pattern(rt::k(K + 389), &V::Int(2))?);
    rt::gset(n::G_TURNED_DOWN_WANT, rt::k(K + 390).clone());
    rt::gset(n::G_TURNS_BACK, rt::b(B::frozenset, &[rt::k(K + 391).clone()], &[])?);
    rt::gset(n::G__a_word_is_turned_down, rt::def(&SIG__a_word_is_turned_down, vec![V::Undef, V::Undef, V::None], self::_a_word_is_turned_down));
    rt::gset(n::G__own_texts, rt::def(&SIG__own_texts, vec![], self::_own_texts));
    rt::gset(n::G__the_scare_is_refused, rt::def(&SIG__the_scare_is_refused, vec![], self::_the_scare_is_refused));
    rt::gset(n::G_FILM_ASK_WORDS, rt::b(B::frozenset, &[rt::k(K + 392).clone()], &[])?);
    rt::gset(n::G__a_film_ask, rt::def(&SIG__a_film_ask, vec![], self::_a_film_ask));
    rt::gset(n::G__the_scare_is_wanted, rt::def(&SIG__the_scare_is_wanted, vec![], self::_the_scare_is_wanted));
    rt::gset(n::G__work_named, rt::def(&SIG__work_named, vec![], self::_work_named));
    rt::gset(n::G__FRESH_LIST, rt::pattern(rt::k(K + 393), &V::Int(0))?);
    rt::gset(n::G__the_liked_thing_is_asked_about, rt::def(&SIG__the_liked_thing_is_asked_about, vec![], self::_the_liked_thing_is_asked_about));
    rt::gset(n::G_A_PERSON_TO_CONSULT, rt::pattern(rt::k(K + 394), &V::Int(0))?);
    rt::gset(n::G__about_a_person, rt::def(&SIG__about_a_person, vec![], self::_about_a_person));
    rt::gset(n::G__a_place_not_a_work, rt::def(&SIG__a_place_not_a_work, vec![], self::_a_place_not_a_work));
    rt::gset(n::G_GENRE_START, rt::k(K + 395).clone());
    rt::gset(n::G_MUSIC_START_ASKS, rt::k(K + 396).clone());
    rt::gset(n::G_MUSIC_PAIRS, rt::k(K + 397).clone());
    rt::gset(n::G_CARD_GAMES, rt::k(K + 398).clone());
    rt::gset(n::G_CARD_ASKS, rt::k(K + 399).clone());
    rt::gset(n::G_IN_TUNE, rt::k(K + 400).clone());
    rt::gset(n::G_TUNE_ASKS, rt::k(K + 401).clone());
    rt::gset(n::G_BUZZ_ASKS, rt::k(K + 402).clone());
    rt::gset(n::G_ACTIVITY_START, rt::k(K + 403).clone());
    rt::gset(n::G_ACTIVITY_ASKS, rt::k(K + 404).clone());
    rt::gset(n::G__PAINTED_SURFACES, rt::b(B::frozenset, &[rt::k(K + 405).clone()], &[])?);
    rt::gset(n::G__PAINTED_FAULTS, rt::b(B::frozenset, &[rt::k(K + 406).clone()], &[])?);
    rt::gset(n::G__PAINTED_PHRASES, rt::k(K + 407).clone());
    rt::gset(n::G__PAINT_VERBS, rt::b(B::frozenset, &[rt::k(K + 408).clone()], &[])?);
    rt::gset(n::G__A_THING_IS_BEING_BAKED, rt::pattern(rt::k(K + 409), &V::Int(0))?);
    rt::gset(n::G__NOTHING_TO_BAKE, rt::b(B::frozenset, &[rt::k(K + 410).clone()], &[])?);
    rt::gset(n::G__a_thing_is_being_baked, rt::def(&SIG__a_thing_is_being_baked, vec![], self::_a_thing_is_being_baked));
    rt::gset(n::G__a_surface_is_being_painted, rt::def(&SIG__a_surface_is_being_painted, vec![], self::_a_surface_is_being_painted));
    rt::gset(n::G__activity_start, rt::def(&SIG__activity_start, vec![], self::_activity_start));
    rt::gset(n::G__FISH_VERBS, rt::b(B::frozenset, &[rt::k(K + 411).clone()], &[])?);
    rt::gset(n::G__FISH_IS_DINNER, rt::pattern(rt::k(K + 412), &V::Int(0))?);
    rt::gset(n::G__PAINT_VERBS, rt::b(B::frozenset, &[rt::k(K + 413).clone()], &[])?);
    rt::gset(n::G__PAINTED_THINGS, rt::pattern(rt::k(K + 414), &V::Int(0))?);
    rt::gset(n::G__PAINT_AS_A_THING, rt::pattern(rt::k(K + 415), &V::Int(0))?);
    rt::gset(n::G__PAINT_COLOURS, rt::pattern(rt::k(K + 416), &V::Int(0))?);
    rt::gset(n::G__paints_a_thing, rt::def(&SIG__paints_a_thing, vec![], self::_paints_a_thing));
    rt::gset(n::G_ACTIVITY_VERBS, rt::k(K + 417).clone());
    rt::gset(n::G_ACTIVITY_OTHER_NAMES, rt::k(K + 418).clone());
    rt::gset(n::G_ORDINARY_GENRES, rt::k(K + 419).clone());
    rt::gset(n::G_MUSIC_KINDS_AFTER, rt::k(K + 420).clone());
    rt::gset(n::G_GENRE_WORDS_AFTER, rt::add(&rt::g_checked(n::G_MUSIC_KINDS_AFTER, "MUSIC_KINDS_AFTER")?, rt::k(K + 421))?);
    rt::gset(n::G_GENRE_NAMES_BEFORE, rt::k(K + 422).clone());
    rt::gset(n::G_GENRE_NOT_DESCRIBED_BY, rt::k(K + 423).clone());
    rt::gset(n::G__an_ordinary_word, rt::def(&SIG__an_ordinary_word, vec![], self::_an_ordinary_word));
    rt::gset(n::G__genre_start, rt::def(&SIG__genre_start, vec![], self::_genre_start));
    rt::gset(n::G__card_game, rt::def(&SIG__card_game, vec![], self::_card_game));
    rt::gset(n::G__in_tune, rt::def(&SIG__in_tune, vec![], self::_in_tune));
    rt::gset(n::G__buzz, rt::def(&SIG__buzz, vec![], self::_buzz));
    rt::gset(n::G__worth_it, rt::def(&SIG__worth_it, vec![], self::_worth_it));
    rt::gset(n::G__worth_it_unnamed, rt::def(&SIG__worth_it_unnamed, vec![], self::_worth_it_unnamed));
    rt::gset(n::G__named_work, rt::def(&SIG__named_work, vec![], self::_named_work));
    rt::gset(n::G__table_pick, rt::def(&SIG__table_pick, vec![], self::_table_pick));
    rt::gset(n::G__after_named, rt::def(&SIG__after_named, vec![], self::_after_named));
    rt::gset(n::G_SUBJECT_BOOKS, rt::k(K + 424).clone());
    rt::gset(n::G_SUBJECT_BOOK_NAMES, rt::k(K + 425).clone());
    rt::gset(n::G_SUBJECT_BOOK_UNCOVERED, rt::k(K + 426).clone());
    rt::gset(n::G__SUBJECT_BOOK_ORDER, rt::b(B::sorted, &[rt::g_checked(n::G_SUBJECT_BOOK_NAMES, "SUBJECT_BOOK_NAMES")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?);
    rt::gset(n::G__SUBJECT_UNCOVERED_ORDER, rt::b(B::sorted, &[rt::g_checked(n::G_SUBJECT_BOOK_UNCOVERED, "SUBJECT_BOOK_UNCOVERED")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?);
    rt::gset(n::G__BOOK_ANCHOR, rt::pattern(rt::k(K + 427), &V::Int(0))?);
    rt::gset(n::G__says, rt::def(&SIG__says, vec![], self::_says));
    rt::gset(n::G__BOOK_SUBJECT_BEFORE, rt::pattern(rt::k(K + 428 /* ([a-z' ]{0,40})\\bbooks?\\b */), &V::Int(0))?);
    rt::gset(n::G__book_subject, rt::def(&SIG__book_subject, vec![], self::_book_subject));
    rt::gset(n::G__book_thriller, rt::def(&SIG__book_thriller, vec![], self::_book_thriller));
    rt::gset(n::G__book_about, rt::def(&SIG__book_about, vec![], self::_book_about));
    rt::gset(n::G__RESERVING_PHRASES, rt::k(K + 429).clone());
    rt::gset(n::G__BOOK_VERB_BEFORE, rt::pattern(rt::k(K + 430), &V::Int(0))?);
    rt::gset(n::G__BOOK_VERB_AFTER, rt::pattern(rt::k(K + 431), &V::Int(0))?);
    rt::gset(n::G__A_DETERMINER_JUST_BEFORE, rt::pattern(rt::k(K + 432), &V::Int(0))?);
    rt::gset(n::G__not_a_reservation, rt::def(&SIG__not_a_reservation, vec![], self::_not_a_reservation));
    rt::gset(n::G__a_judged_work_named, rt::def(&SIG__a_judged_work_named, vec![], self::_a_judged_work_named));
    rt::gset(n::G_the_book_is_a_reservation, rt::def(&SIG_the_book_is_a_reservation, vec![], self::the_book_is_a_reservation));
    rt::gset(n::G__a_reservation, rt::def(&SIG__a_reservation, vec![], self::_a_reservation));
    rt::gset(n::G__NEAR_ME, rt::pattern(rt::k(K + 433 /* \\bnear(?:\\s+me|\\s+here|by)\\b|\\bnear\\s+where\\s+i */), &V::Int(2))?);
    rt::gset(n::G__SAYS_WHAT_IS_ON, rt::pattern(rt::k(K + 434), &V::Int(2))?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G__ASKS_IF_OPEN, rt::pattern(rt::k(K + 435), &V::Int(2))?);
    rt::gset(n::G__a_listings_ask_near_me, rt::def(&SIG__a_listings_ask_near_me, vec![], self::_a_listings_ask_near_me));
    rt::gset(n::G__A_BOOK_I_AM_NOT_ENJOYING, rt::pattern(rt::k(K + 436), &V::Int(0))?);
    rt::gset(n::G__ASKS_FOR_A_PICK, rt::pattern(rt::k(K + 437), &V::Int(0))?);
    rt::gset(n::G__book_recommend, rt::def(&SIG__book_recommend, vec![], self::_book_recommend));
    rt::gset(n::G_MOODS, rt::k(K + 438).clone());
    rt::gset(n::G_MOOD_ORDER, rt::k(K + 439).clone());
    rt::gset(n::G_NEGATORS, rt::b(B::frozenset, &[rt::k(K + 440).clone()], &[])?);
    rt::gset(n::G_CONTRACTIONS, rt::k(K + 441).clone());
    rt::gset(n::G_SOFT, rt::b(B::frozenset, &[rt::k(K + 442).clone()], &[])?);
    rt::gset(n::G_WANTING, rt::b(B::frozenset, &[rt::k(K + 443).clone()], &[])?);
    rt::gset(n::G_FILM_MOODS, rt::k(K + 444).clone());
    rt::gset(n::G_BOOK_MOODS, rt::k(K + 445).clone());
    rt::gset(n::G_TV_MOODS, rt::k(K + 446).clone());
    rt::gset(n::G_PODCAST_FUNNY, rt::k(K + 447).clone());
    rt::gset(n::G_PODCAST_CRIME, rt::k(K + 448).clone());
    rt::gset(n::G_PODCAST_MOODS, { let mut d915 = rt::Dict::default();
rt::dict_put(&mut d915, rt::k(K + 82 /* funny */).clone(), rt::g_checked(n::G_PODCAST_FUNNY, "PODCAST_FUNNY")?)?;
rt::dict_put(&mut d915, rt::k(K + 449 /* think */).clone(), rt::k(K + 450).clone())?;
rt::dict_put(&mut d915, rt::k(K + 451 /* scary */).clone(), rt::k(K + 452).clone())?;
rt::dict_put(&mut d915, rt::k(K + 453 /* true */).clone(), rt::k(K + 454).clone())?;
rt::dict_put(&mut d915, rt::k(K + 455 /* gripping */).clone(), rt::k(K + 456).clone())?;
rt::dict_put(&mut d915, rt::k(K + 160 /* light */).clone(), rt::k(K + 457).clone())?;
rt::dict_put(&mut d915, rt::k(K + 458 /* sad */).clone(), rt::k(K + 459).clone())?;
V::dict(d915) });
    rt::gset(n::G_MOOD_TABLES, { let mut d916 = rt::Dict::default();
rt::dict_put(&mut d916, rt::k(K + 169 /* film */).clone(), rt::g_checked(n::G_FILM_MOODS, "FILM_MOODS")?)?;
rt::dict_put(&mut d916, rt::k(K + 234 /* book */).clone(), rt::g_checked(n::G_BOOK_MOODS, "BOOK_MOODS")?)?;
rt::dict_put(&mut d916, rt::k(K + 460 /* tv */).clone(), rt::g_checked(n::G_TV_MOODS, "TV_MOODS")?)?;
rt::dict_put(&mut d916, rt::k(K + 36 /* podcast */).clone(), rt::g_checked(n::G_PODCAST_MOODS, "PODCAST_MOODS")?)?;
V::dict(d916) });
    rt::gset(n::G_ANY_MOODS, rt::k(K + 461).clone());
    rt::gset(n::G_MEDIUM_WORDS, rt::k(K + 462).clone());
    rt::gset(n::G_MOOD_GLUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 463))?], &[])?);
    rt::gset(n::G__mood_key_words, rt::def(&SIG__mood_key_words, vec![V::Undef, rt::k(K + 144).clone()], self::_mood_key_words));
    rt::gset(n::G_MOOD_WORDS, self::_mood_key_words(&[rt::g_checked(n::G_MOODS, "MOODS")?, rt::default(n::G__mood_key_words, 1)])?);
    rt::gset(n::G_MOOD_BY_WORD, V::dict(rt::Dict::default()));
    rt::gset(n::G_MOOD_SIGNAL_SET, rt::b(B::set, &[], &[])?);
    rt::gset(n::G__mood_signals, rt::def(&SIG__mood_signals, vec![], self::_mood_signals));
    rt::gset(n::G__negated, rt::def(&SIG__negated, vec![], self::_negated));
    rt::gset(n::G__WET_WORDS, rt::k(K + 464).clone());
    rt::gset(n::G__WET_PHRASES, rt::k(K + 465).clone());
    rt::gset(n::G__EVENING_WORDS, rt::k(K + 466).clone());
    rt::gset(n::G__typed_line, rt::def(&SIG__typed_line, vec![], self::_typed_line));
    rt::gset(n::G__names_the_weather, rt::def(&SIG__names_the_weather, vec![], self::_names_the_weather));
    rt::gset(n::G__names_the_evening, rt::def(&SIG__names_the_evening, vec![], self::_names_the_evening));
    rt::gset(n::G__plain_words, rt::def(&SIG__plain_words, vec![], self::_plain_words));
    rt::gset(n::G__mood_of, rt::def(&SIG__mood_of, vec![], self::_mood_of));
    rt::gset(n::G_MOOD_SIGNALS, self::_mood_signals(&[rt::g_checked(n::G_MOOD_WORDS, "MOOD_WORDS")?])?);
    let _ = rt::method(&rt::g_checked(n::G_MOOD_SIGNAL_SET, "MOOD_SIGNAL_SET")?, "update", &[rt::g_checked(n::G_MOOD_SIGNALS, "MOOD_SIGNALS")?], &[])?;
    'l919: for x918 in rt::iter(&rt::g_checked(n::G_MOOD_ORDER, "MOOD_ORDER")?)? {
        rt::gset(n::G__mood, x918);
        'l921: for x920 in rt::iter(&rt::index(&rt::g_checked(n::G_MOODS, "MOODS")?, &rt::g_checked(n::G__mood, "_mood")?)?)? {
            rt::gset(n::G__word, x920);
            if (rt::isa(&rt::g_checked(n::G__word, "_word")?, &[B::str]) && !rt::contains(&rt::g_checked(n::G__word, "_word")?, rt::k(K + 0 /*   */))? && !rt::contains(&rt::g_checked(n::G_MOOD_BY_WORD, "MOOD_BY_WORD")?, &rt::g_checked(n::G__word, "_word")?)? && rt::eq(&self::_mood_of(&[rt::g_checked(n::G__word, "_word")?])?, &V::tuple(vec![rt::g_checked(n::G__mood, "_mood")?, V::Bool(false)]))) {
                let w922 = rt::g_checked(n::G__mood, "_mood")?;
                rt::set_index(&rt::g_checked(n::G_MOOD_BY_WORD, "MOOD_BY_WORD")?, &rt::g_checked(n::G__word, "_word")?, w922)?;
            }
        }
    }
    rt::gset(n::G__no_named_mood, rt::def(&SIG__no_named_mood, vec![], self::_no_named_mood));
    rt::gset(n::G_FILM_MINUTES, rt::k(K + 467).clone());
    rt::gset(n::G__films_within, rt::def(&SIG__films_within, vec![], self::_films_within));
    rt::gset(n::G__mood_pick, rt::def(&SIG__mood_pick, vec![], self::_mood_pick));
    rt::gset(n::G__medium_named, rt::def(&SIG__medium_named, vec![], self::_medium_named));
    rt::gset(n::G__the_medium, rt::def(&SIG__the_medium, vec![], self::_the_medium));
    rt::gset(n::G__picks_by_title, rt::def(&SIG__picks_by_title, vec![], self::_picks_by_title));
    rt::gset(n::G_PICK_TITLES, self::_picks_by_title(&[])?);
    rt::gset(n::G__title_medium, rt::def(&SIG__title_medium, vec![], self::_title_medium));
    rt::gset(n::G__chat_is_about_a_pick, rt::def(&SIG__chat_is_about_a_pick, vec![], self::_chat_is_about_a_pick));
    rt::gset(n::G_TURNS_IT_DOWN, rt::k(K + 468).clone());
    rt::gset(n::G_TURNED_DOWN_KEEPS_ITS_OWN, rt::add(&rt::g_checked(n::G_NOT_A_MOOD_PICK, "NOT_A_MOOD_PICK")?, rt::k(K + 469))?);
    rt::gset(n::G__a_pick_of_the_other_mood, rt::def(&SIG__a_pick_of_the_other_mood, vec![], self::_a_pick_of_the_other_mood));
    rt::gset(n::G_A_LENGTH_MOOD, rt::k(K + 470).clone());
    rt::gset(n::G__a_pick_in_any_medium, rt::def(&SIG__a_pick_in_any_medium, vec![], self::_a_pick_in_any_medium));
    rt::gset(n::G_NOT_WATCHING, rt::k(K + 471).clone());
    rt::gset(n::G_VIEWING, rt::k(K + 472).clone());
    rt::gset(n::G_ASKING_TO_WATCH_FOR, rt::k(K + 473).clone());
    rt::gset(n::G_not_asking_what_to_watch_for, rt::def(&SIG_not_asking_what_to_watch_for, vec![], self::not_asking_what_to_watch_for));
    rt::gset(n::G_HAIKU, rt::k(K + 474).clone());
    let w923 = rt::index(&rt::g_checked(n::G_HAIKU, "HAIKU")?, rt::k(K + 475 /* baby */))?;
    rt::set_index(&rt::g_checked(n::G_HAIKU, "HAIKU")?, rt::k(K + 476 /* kids */), w923)?;
    let w924 = rt::index(&rt::g_checked(n::G_HAIKU, "HAIKU")?, rt::k(K + 477 /* night */))?;
    rt::set_index(&rt::g_checked(n::G_HAIKU, "HAIKU")?, rt::k(K + 478 /* bed */), w924)?;
    let w925 = rt::index(&rt::g_checked(n::G_HAIKU, "HAIKU")?, rt::k(K + 479 /* sea */))?;
    rt::set_index(&rt::g_checked(n::G_HAIKU, "HAIKU")?, rt::k(K + 480 /* river */), w925)?;
    rt::gset(n::G_POEMS, rt::k(K + 481).clone());
    rt::gset(n::G_LIMERICKS, rt::k(K + 482).clone());
    let w926 = rt::index(&rt::g_checked(n::G_LIMERICKS, "LIMERICKS")?, rt::k(K + 483 /* work */))?;
    rt::set_index(&rt::g_checked(n::G_LIMERICKS, "LIMERICKS")?, rt::k(K + 484 /* job */), w926)?;
    let w927 = rt::index(&rt::g_checked(n::G_LIMERICKS, "LIMERICKS")?, rt::k(K + 475 /* baby */))?;
    rt::set_index(&rt::g_checked(n::G_LIMERICKS, "LIMERICKS")?, rt::k(K + 485 /* mum */), w927)?;
    rt::gset(n::G_GENERIC_LIMERICK, rt::k(K + 486).clone());
    rt::gset(n::G_GENERIC_POEM_TWO, rt::k(K + 487).clone());
    rt::gset(n::G_GENERIC_POEM, rt::k(K + 488).clone());
    rt::gset(n::G_PEOPLE, rt::k(K + 489).clone());
    rt::gset(n::G_WARM_POEM, rt::k(K + 490).clone());
    rt::gset(n::G_CARD_OCCASIONS, rt::k(K + 491).clone());
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_CARD, rt::add(&V::tuple({ let mut l928: Vec<V> = Vec::new();
    for x929 in rt::iter(&rt::g_checked(n::G_CARD_OCCASIONS, "CARD_OCCASIONS")?)? {
    let v_one = x929;
    l928.push(rt::add(&v_one, rt::k(K + 492 /*  card */))?);
    }
l928 }), rt::k(K + 493))?);
    rt::gset(n::G_ABSTRACT, rt::k(K + 494).clone());
    rt::gset(n::G_STORY_OPENINGS, rt::k(K + 495).clone());
    rt::gset(n::G_POSSESSIVE, rt::k(K + 496).clone());
    rt::gset(n::G_NO_THING_IN_A_VERSE, rt::k(K + 497).clone());
    rt::gset(n::G__the_possessive_phrase, rt::def(&SIG__the_possessive_phrase, vec![], self::_the_possessive_phrase));
    rt::gset(n::G__article_for, rt::def(&SIG__article_for, vec![V::Undef, rt::k(K + 498 /* the */).clone(), rt::k(K + 2 /*  */).clone()], self::_article_for));
    rt::gset(n::G_STORY_LONGER, rt::k(K + 499).clone());
    rt::gset(n::G_VERSE_LONGER, rt::k(K + 500).clone());
    rt::gset(n::G_OCCASION, rt::k(K + 501).clone());
    rt::gset(n::G_PICK_WORDS, rt::k(K + 502).clone());
    rt::gset(n::G_STORY_LEADING, rt::k(K + 503).clone());
    rt::gset(n::G_NO_SUBJECT_LEADING, rt::k(K + 504).clone());
    rt::gset(n::G_GENERIC_RAP, rt::k(K + 505).clone());
    rt::gset(n::G_GENERIC_SONG, rt::k(K + 506).clone());
    rt::gset(n::G_GENERIC_STORY_THING, rt::k(K + 507 /* small thing */).clone());
    rt::gset(n::G_NICK_FIRST, rt::k(K + 508).clone());
    rt::gset(n::G_NICK_LAST, rt::k(K + 509).clone());
    rt::gset(n::G_RHYMES_BY_ENDING, rt::k(K + 510).clone());
    rt::gset(n::G_NO_RHYME, rt::k(K + 511).clone());
    rt::gset(n::G_STORY_IDEAS, rt::k(K + 512).clone());
    rt::gset(n::G_QUIZ_NAMES, rt::k(K + 513).clone());
    rt::gset(n::G_TEAM_NAMES, rt::k(K + 514).clone());
    rt::gset(n::G_GRAVE, rt::k(K + 515).clone());
    rt::gset(n::G_CONNECTORS, rt::const_set(rt::k(K + 516), true));
    rt::gset(n::G_SUBJECT_STOP, rt::const_set(rt::k(K + 517), true));
    rt::gset(n::G_SUBJECT_TAIL, rt::const_set(rt::k(K + 518), true));
    rt::gset(n::G_SUBJECT_END, rt::const_set(rt::k(K + 519), true));
    rt::gset(n::G_EMPTY_SUBJECT, rt::const_set(rt::k(K + 520), true));
    rt::gset(n::G_ING_NOUNS, rt::const_set(rt::k(K + 521), true));
    rt::gset(n::G__subject_words, rt::def(&SIG__subject_words, vec![], self::_subject_words));
    rt::gset(n::G_NO_SUBJECT_VERSE, rt::k(K + 522).clone());
    rt::gset(n::G__no_subject_verse, rt::def(&SIG__no_subject_verse, vec![V::Undef, V::None], self::_no_subject_verse));
    rt::gset(n::G_VERSE_FORM_WORDS, rt::k(K + 523).clone());
    rt::gset(n::G__OTHER_FORM_WORDS, rt::k(K + 524).clone());
    rt::gset(n::G__names_another_form, rt::def(&SIG__names_another_form, vec![], self::_names_another_form));
    rt::gset(n::G__asks_for_a_verse, rt::def(&SIG__asks_for_a_verse, vec![V::Undef, V::Undef, V::None], self::_asks_for_a_verse));
    rt::gset(n::G_WHOM_IT_IS_FOR, rt::b(B::frozenset, &[rt::k(K + 525).clone()], &[])?);
    rt::gset(n::G__subject, rt::def(&SIG__subject, vec![], self::_subject));
    rt::gset(n::G_S_FINAL_SINGULARS, rt::b(B::frozenset, &[rt::k(K + 526).clone()], &[])?);
    rt::gset(n::G__thing, rt::def(&SIG__thing, vec![], self::_thing));
    rt::gset(n::G__named_nothing, rt::def(&SIG__named_nothing, vec![], self::_named_nothing));
    rt::gset(n::G__lines, rt::def(&SIG__lines, vec![V::Undef, V::None], self::_lines));
    rt::gset(n::G__haiku, rt::def(&SIG__haiku, vec![], self::_haiku));
    rt::gset(n::G__limerick, rt::def(&SIG__limerick, vec![], self::_limerick));
    rt::gset(n::G__poem, rt::def(&SIG__poem, vec![], self::_poem));
    rt::gset(n::G__rhyme, rt::def(&SIG__rhyme, vec![], self::_rhyme));
    rt::gset(n::G__story_idea, rt::def(&SIG__story_idea, vec![], self::_story_idea));
    rt::gset(n::G_BRIGHT, rt::k(K + 527).clone());
    rt::gset(n::G_CALM, rt::k(K + 528).clone());
    rt::gset(n::G_FORMS, { let mut d930 = rt::Dict::default();
rt::dict_put(&mut d930, rt::k(K + 176 /* haiku */).clone(), rt::g_checked(n::G_HAIKU, "HAIKU")?)?;
rt::dict_put(&mut d930, rt::k(K + 178 /* limerick */).clone(), rt::g_checked(n::G_LIMERICKS, "LIMERICKS")?)?;
rt::dict_put(&mut d930, rt::k(K + 183 /* poem */).clone(), rt::g_checked(n::G_POEMS, "POEMS")?)?;
V::dict(d930) });
    rt::gset(n::G__A_VERSE_LEAD, rt::pattern(rt::k(K + 529), &V::Int(2))?);
    rt::gset(n::G__the_form_last_time, rt::def(&SIG__the_form_last_time, vec![], self::_the_form_last_time));
    rt::gset(n::G__lead, rt::def(&SIG__lead, vec![], self::_lead));
    rt::gset(n::G__offer, rt::def(&SIG__offer, vec![], self::_offer));
    rt::gset(n::G__say, rt::def(&SIG__say, vec![V::Undef, V::Undef, V::Undef, V::None], self::_say));
    rt::gset(n::G__picked, rt::def(&SIG__picked, vec![], self::_picked));
    rt::gset(n::G__A_LISTENER_IS_NAMED, rt::pattern(rt::k(K + 530), &V::Int(0))?);
    rt::gset(n::G_CHILD_STORIES, rt::k(K + 531).clone());
    rt::gset(n::G_CHILD_STORY_OPENINGS, rt::k(K + 532).clone());
    rt::gset(n::G__the_listener_lead, rt::def(&SIG__the_listener_lead, vec![], self::_the_listener_lead));
    rt::gset(n::G__a_story_for_the_listener, rt::def(&SIG__a_story_for_the_listener, vec![], self::_a_story_for_the_listener));
    rt::gset(n::G__a_child_story_about, rt::def(&SIG__a_child_story_about, vec![], self::_a_child_story_about));
    rt::gset(n::G__ASKS_ABOUT_A_STORY, rt::pattern(rt::k(K + 533), &V::Int(2))?);
    rt::gset(n::G_ASKS_FOR_A_STORY, rt::pattern(rt::k(K + 534), &V::Int(0))?);
    rt::gset(n::G_A_STORY_ALREADY_TOLD, rt::pattern(rt::k(K + 535 /* \\b(?:telling|tells|told|reading|reads|read|heard|hears)\\b */), &V::Int(0))?);
    rt::gset(n::G_A_NEW_ONE_ASKED_FOR, rt::pattern(rt::k(K + 536), &V::Int(2))?);
    rt::gset(n::G_ASKS_THE_BOT, rt::pattern(rt::k(K + 537 /* \\b(?:tell|read)\\s+(?:me|us)\\b */), &V::Int(0))?);
    rt::gset(n::G_A_STORY_ALREADY_HEARD, rt::pattern(rt::k(K + 538 /* \\b(?:did|do|have|has|had) you (?:ever )?hear(?:d)?\\b */), &V::Int(0))?);
    rt::gset(n::G_HEARD_IT_ALREADY, rt::k(K + 539).clone());
    rt::gset(n::G__a_story_is_asked_for, rt::def(&SIG__a_story_is_asked_for, vec![], self::_a_story_is_asked_for));
    rt::gset(n::G__SECOND_STORY, rt::pattern(rt::k(K + 540), &V::Int(2))?);
    rt::gset(n::G__A_STORY_WORD, rt::pattern(rt::k(K + 541 /* \\b(?:story|stories|tale|tales)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_line_to_read_for_a_story, rt::def(&SIG__the_line_to_read_for_a_story, vec![], self::_the_line_to_read_for_a_story));
    rt::gset(n::G__the_story_was_just_told, rt::def(&SIG__the_story_was_just_told, vec![], self::_the_story_was_just_told));
    rt::gset(n::G__PLACEHOLDER_SUBJECT, rt::b(B::frozenset, &[rt::k(K + 542).clone()], &[])?);
    rt::gset(n::G__a_placeholder_word, rt::def(&SIG__a_placeholder_word, vec![], self::_a_placeholder_word));
    rt::gset(n::G_REPORTS_ON_A_FORM, rt::pattern(rt::k(K + 543), &V::Int(0))?);
    rt::gset(n::G_ASKS_FOR_ONE, rt::pattern(rt::k(K + 544), &V::Int(0))?);
    rt::gset(n::G__a_report_of_the_habit, rt::def(&SIG__a_report_of_the_habit, vec![], self::_a_report_of_the_habit));
    rt::gset(n::G__the_last_line_reported_a_form, rt::def(&SIG__the_last_line_reported_a_form, vec![], self::_the_last_line_reported_a_form));
    rt::gset(n::G_REPORT_BACK, rt::k(K + 545).clone());
    rt::gset(n::G_A_REPEATED_REPORT, rt::pattern(rt::k(K + 546), &V::Int(2))?);
    rt::gset(n::G_REPORT_ONCE_BACK, rt::k(K + 547).clone());
    rt::gset(n::G_REPORT_ONCE_GENERIC, rt::k(K + 548).clone());
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G__A_FORM_IN_THE_REPORT, V::tuple(vec![V::tuple(vec![rt::k(K + 176 /* haiku */).clone(), rt::pattern(rt::k(K + 549 /* \\bhaikus?\\b */), &V::Int(2))?]), V::tuple(vec![rt::k(K + 178 /* limerick */).clone(), rt::pattern(rt::k(K + 550 /* \\blimericks?\\b */), &V::Int(2))?]), V::tuple(vec![rt::k(K + 200 /* rap */).clone(), rt::pattern(rt::k(K + 551 /* \\braps?\\b|\\brapping\\b */), &V::Int(2))?]), V::tuple(vec![rt::k(K + 201 /* song */).clone(), rt::pattern(rt::k(K + 552 /* \\bsongs?\\b|\\bsing(?:ing|s|)\\b|\\bsang\\b */), &V::Int(2))?]), V::tuple(vec![rt::k(K + 181 /* rhyme */).clone(), rt::pattern(rt::k(K + 553 /* \\brhym(?:e|es|ing)\\b */), &V::Int(2))?]), V::tuple(vec![rt::k(K + 183 /* poem */).clone(), rt::pattern(rt::k(K + 554 /* \\bpoems?\\b|\\bpoetry\\b */), &V::Int(2))?]), V::tuple(vec![rt::k(K + 202 /* story */).clone(), rt::pattern(rt::k(K + 555 /* \\bstor(?:y|ies)\\b|\\btales?\\b */), &V::Int(2))?])]));
    rt::gset(n::G_A_READING_ROUTINE, rt::pattern(rt::k(K + 556 /* \\bread(?:s|ing)?\\b|\\blistened\\s+to\\b|\\bwatched\\b */), &V::Int(2))?);
    rt::gset(n::G_A_MAKING_UP, rt::pattern(rt::k(K + 557), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION_BESIDE_THE_REPORT, rt::pattern(rt::k(K + 558), &V::Int(2))?);
    rt::gset(n::G__a_report_answered, rt::def(&SIG__a_report_answered, vec![V::Undef, V::None], self::_a_report_answered));
    rt::gset(n::G__story, rt::def(&SIG__story, vec![], self::_story));
    rt::gset(n::G__the_opening_not_said_yet, rt::def(&SIG__the_opening_not_said_yet, vec![V::Undef, V::Undef, rt::k(K + 2 /*  */).clone()], self::_the_opening_not_said_yet));
    rt::gset(n::G__rap, rt::def(&SIG__rap, vec![], self::_rap));
    rt::gset(n::G__song, rt::def(&SIG__song, vec![], self::_song));
    rt::gset(n::G_CHARACTER_NAME_RULES, rt::k(K + 559).clone());
    rt::gset(n::G__character_name, rt::def(&SIG__character_name, vec![], self::_character_name));
    rt::gset(n::G__nickname, rt::def(&SIG__nickname, vec![], self::_nickname));
    rt::gset(n::G__A_SECOND_ONE, rt::pattern(rt::k(K + 560), &V::Int(2))?);
    rt::gset(n::G__NOT_A_VERSE_ASK, rt::pattern(rt::k(K + 561), &V::Int(2))?);
    rt::gset(n::G__ANOTHER_FORM, rt::k(K + 562).clone());
    rt::gset(n::G__the_second_one_asked_for, rt::def(&SIG__the_second_one_asked_for, vec![], self::_the_second_one_asked_for));
    rt::gset(n::G__another_one, rt::def(&SIG__another_one, vec![], self::_another_one));
    rt::gset(n::G__quiz_name, rt::def(&SIG__quiz_name, vec![], self::_quiz_name));
    rt::gset(n::G__ALL_ABSTRACT, rt::g_checked(n::G_ABSTRACT, "ABSTRACT")?);
    rt::gset(n::G__GLIB, rt::k(K + 563).clone());
    rt::gset(n::G_ABSTRACT, V::tuple({ let mut l931: Vec<V> = Vec::new();
    for x932 in rt::iter(&rt::g_checked(n::G__ALL_ABSTRACT, "_ALL_ABSTRACT")?)? {
    let v_word = x932;
    if !rt::contains(&rt::g_checked(n::G__GLIB, "_GLIB")?, &v_word)? { continue; }
    l931.push(v_word.clone());
    }
l931 }));
    rt::gset(n::G__OFFERED, V::tuple({ let mut l933: Vec<V> = Vec::new();
    for x934 in rt::iter(&rt::g_checked(n::G__ALL_ABSTRACT, "_ALL_ABSTRACT")?)? {
    let v_word = x934;
    if !!rt::contains(&rt::g_checked(n::G__GLIB, "_GLIB")?, &v_word)? { continue; }
    l933.push(v_word.clone());
    }
l933 }));
    rt::gset(n::G__OFFER_TAIL, rt::k(K + 564).clone());
    rt::gset(n::G__asked_for_what_they_already_tried, rt::def(&SIG__asked_for_what_they_already_tried, vec![], self::_asked_for_what_they_already_tried));
    rt::gset(n::G__THE_FORM_NAMED, rt::k(K + 565).clone());
    rt::gset(n::G__with_the_detail_asked_for, rt::def(&SIG__with_the_detail_asked_for, vec![], self::_with_the_detail_asked_for));
    rt::gset(n::G__a_second_one_read_first, rt::def(&SIG__a_second_one_read_first, vec![], self::_a_second_one_read_first));
    rt::gset(n::G__haiku, self::_with_the_detail_asked_for(&[rt::g_checked(n::G__haiku, "_haiku")?, rt::k(K + 176 /* haiku */).clone()])?);
    rt::gset(n::G__limerick, self::_with_the_detail_asked_for(&[rt::g_checked(n::G__limerick, "_limerick")?, rt::k(K + 178 /* limerick */).clone()])?);
    rt::gset(n::G__poem, self::_with_the_detail_asked_for(&[rt::g_checked(n::G__poem, "_poem")?, rt::k(K + 183 /* poem */).clone()])?);
    rt::gset(n::G__story, self::_with_the_detail_asked_for(&[rt::g_checked(n::G__story, "_story")?, rt::k(K + 202 /* story */).clone()])?);
    rt::gset(n::G__rap, self::_with_the_detail_asked_for(&[rt::g_checked(n::G__rap, "_rap")?, rt::k(K + 200 /* rap */).clone()])?);
    rt::gset(n::G__song, self::_with_the_detail_asked_for(&[rt::g_checked(n::G__song, "_song")?, rt::k(K + 201 /* song */).clone()])?);
    'l936: for x935 in rt::iter(rt::k(K + 566))? {
        let w937 = x935;
        let u937 = rt::unpack(&w937, 2)?;
        rt::gset(n::G__form_name, u937[0].clone());
        rt::gset(n::G__form_word, u937[1].clone());
        let w938 = self::_a_second_one_read_first(&[rt::index(&rt::namespace(ID)?, &rt::g_checked(n::G__form_name, "_form_name")?)?, rt::g_checked(n::G__form_word, "_form_word")?])?;
        rt::set_global(ID, &rt::g_checked(n::G__form_name, "_form_name")?, w938)?;
    }
    rt::gset(n::G__form_name, V::Undef);
    rt::gset(n::G__form_word, V::Undef);
    rt::gset(n::G_PICK_MEDIUM, rt::k(K + 567).clone());
    rt::gset(n::G_PICK_ASK, rt::k(K + 568).clone());
    rt::gset(n::G_PICK_WHO, rt::k(K + 569).clone());
    rt::gset(n::G_FREE_TELLS, rt::k(K + 570).clone());
    rt::gset(n::G_SUBS_TELLS, rt::k(K + 571).clone());
    rt::gset(n::G_CINEMA, rt::k(K + 572).clone());
    rt::gset(n::G_CINEMA_WORDS, rt::b(B::tuple, &[rt::g_checked(n::G_CINEMA, "CINEMA")?], &[])?);
    rt::gset(n::G__COUNTRY_AFTER_A_LITTLE_WORD, rt::k(K + 573).clone());
    rt::gset(n::G__COUNTRY_BEFORE_A_THING, rt::k(K + 574).clone());
    rt::gset(n::G__a_country_is_a_country, rt::def(&SIG__a_country_is_a_country, vec![], self::_a_country_is_a_country));
    rt::gset(n::G_NATIONAL_CINEMA, rt::k(K + 575).clone());
    rt::gset(n::G_FILM_KINDS, rt::k(K + 576).clone());
    rt::gset(n::G_ANIMATION_ROWS, rt::k(K + 577).clone());
    let w939 = rt::k(K + 578).clone();
    rt::set_index(&rt::g_checked(n::G_FILM_KINDS, "FILM_KINDS")?, rt::k(K + 579 /* thriller */), w939)?;
    let q940 = V::tuple(vec![rt::k(K + 580 /* animated */).clone(), rt::k(K + 581 /* an animated film */).clone(), rt::g_checked(n::G_ANIMATION_ROWS, "ANIMATION_ROWS")?]);
    let w941 = q940.clone();
    rt::set_index(&rt::g_checked(n::G_FILM_KINDS, "FILM_KINDS")?, rt::k(K + 580 /* animated */), w941)?;
    let w942 = q940.clone();
    rt::set_index(&rt::g_checked(n::G_FILM_KINDS, "FILM_KINDS")?, rt::k(K + 582 /* animation */), w942)?;
    let w943 = rt::index(&rt::g_checked(n::G_FILM_KINDS, "FILM_KINDS")?, rt::k(K + 583 /* western */))?;
    rt::set_index(&rt::g_checked(n::G_FILM_KINDS, "FILM_KINDS")?, rt::k(K + 584 /* cowboy */), w943)?;
    let w944 = rt::index(&rt::g_checked(n::G_FILM_KINDS, "FILM_KINDS")?, rt::k(K + 585 /* christmas */))?;
    rt::set_index(&rt::g_checked(n::G_FILM_KINDS, "FILM_KINDS")?, rt::k(K + 586 /* christmassy */), w944)?;
    rt::gset(n::G_FILM_KIND_WORDS, rt::b(B::tuple, &[rt::g_checked(n::G_FILM_KINDS, "FILM_KINDS")?], &[])?);
    rt::gset(n::G__kind_words, rt::def(&SIG__kind_words, vec![], self::_kind_words));
    rt::gset(n::G_KIND_REFUSED_AFTER, rt::pattern(rt::k(K + 587), &V::Int(2))?);
    rt::gset(n::G__the_subject_is_wanted, rt::def(&SIG__the_subject_is_wanted, vec![], self::_the_subject_is_wanted));
    Ok(())
}

fn init_6() -> R<()> {
    rt::gset(n::G_DOCUMENTARY_WORDS, rt::k(K + 588).clone());
    rt::gset(n::G__a_documentary_is_wanted, rt::def(&SIG__a_documentary_is_wanted, vec![], self::_a_documentary_is_wanted));
    rt::gset(n::G_KIND_AVOID, rt::k(K + 589).clone());
    rt::gset(n::G_FILM_GENRE_WORDS, rt::k(K + 590).clone());
    rt::gset(n::G__names_a_film_genre, rt::def(&SIG__names_a_film_genre, vec![], self::_names_a_film_genre));
    rt::gset(n::G_LIMIT_WORDS, rt::k(K + 591).clone());
    rt::gset(n::G_FILM_RUNTIME, rt::k(K + 592).clone());
    rt::gset(n::G_PICKS, rt::k(K + 593).clone());
    rt::gset(n::G_PICK_MOODS, rt::k(K + 594).clone());
    rt::gset(n::G__PICK_AVOID, V::tuple({ let mut l945: Vec<V> = Vec::new();
    for x946 in rt::iter(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_WATCHING, "WATCHING")?, &rt::g_checked(n::G_SPORT, "SPORT")?)?, &rt::g_checked(n::G_CHILD, "CHILD")?)?, &rt::g_checked(n::G_SCREEN_TIME, "SCREEN_TIME")?)?, &rt::g_checked(n::G_NOT_WATCHING, "NOT_WATCHING")?)?, &rt::g_checked(n::G_MAKING_UP, "MAKING_UP")?)?)? {
    let v_word = x946;
    if !!rt::eq_str(&v_word, "boxing") { continue; }
    l945.push(v_word.clone());
    }
l945 }));
    rt::gset(n::G_PICK_OTHER_MEDIUM, rt::k(K + 596).clone());
    rt::gset(n::G_PICK_SUBJECT, rt::k(K + 597).clone());
    rt::gset(n::G_SHOW_SUBJECTS, rt::k(K + 598).clone());
    rt::gset(n::G_SHOW_SUBJECT_NAMES, rt::k(K + 599).clone());
    rt::gset(n::G_SHOW_MEDIUM_WORDS, rt::k(K + 600).clone());
    rt::gset(n::G_SHOW_DOC_ASK_WORDS, rt::k(K + 601).clone());
    rt::gset(n::G_SHOW_SUBJECT_AVOID, rt::k(K + 602).clone());
    rt::gset(n::G__PLAYING_NOT_WATCHING, rt::pattern(rt::k(K + 603), &V::Int(0))?);
    rt::gset(n::G__a_programme_is_wanted, rt::def(&SIG__a_programme_is_wanted, vec![], self::_a_programme_is_wanted));
    rt::gset(n::G__show_subject, rt::def(&SIG__show_subject, vec![], self::_show_subject));
    rt::gset(n::G__SHOW_YES_OR_NO, rt::pattern(rt::k(K + 604), &V::Int(2))?);
    rt::gset(n::G__SHOW_SUBJECT_LEAD, rt::pattern(rt::k(K + 605 /* ^(?:For|On|About) [a-z]+:  */), &V::Int(2))?);
    rt::gset(n::G__show_about, rt::def(&SIG__show_about, vec![], self::_show_about));
    rt::gset(n::G__pick_kind, rt::def(&SIG__pick_kind, vec![], self::_pick_kind));
    rt::gset(n::G__REFUSED_KIND, rt::pattern(rt::k(K + 606), &V::Int(0))?);
    rt::gset(n::G__pick_refused, rt::def(&SIG__pick_refused, vec![], self::_pick_refused));
    rt::gset(n::G__pick_who, rt::def(&SIG__pick_who, vec![], self::_pick_who));
    rt::gset(n::G__pick_limit, rt::def(&SIG__pick_limit, vec![V::Undef, V::None], self::_pick_limit));
    rt::gset(n::G_SUBS_WANT, rt::k(K + 607).clone());
    rt::gset(n::G_SUBS_KEY, rt::k(K + 608).clone());
    rt::gset(n::G_SUBS_TURNED_DOWN, rt::pattern(rt::k(K + 609), &V::Int(0))?);
    rt::gset(n::G_SUBS_WANT, rt::k(K + 610).clone());
    rt::gset(n::G_SUBS_WANT_IF_WATCHING, rt::k(K + 611).clone());
    rt::gset(n::G_WATCHES_SOMETHING, rt::pattern(rt::k(K + 612), &V::Int(2))?);
    rt::gset(n::G__wants_subtitles, rt::def(&SIG__wants_subtitles, vec![], self::_wants_subtitles));
    rt::gset(n::G__cinema_of, rt::def(&SIG__cinema_of, vec![], self::_cinema_of));
    rt::gset(n::G__rows_from_cinema, rt::def(&SIG__rows_from_cinema, vec![], self::_rows_from_cinema));
    rt::gset(n::G__pick_rows, rt::def(&SIG__pick_rows, vec![V::Undef, V::Undef, V::Undef, V::Int(3), rt::k(K + 2 /*  */).clone()], self::_pick_rows));
    rt::gset(n::G__pick_list, rt::def(&SIG__pick_list, vec![], self::_pick_list));
    rt::gset(n::G__PICK_PARENT_VERB, rt::k(K + 613).clone());
    rt::gset(n::G__subs_sentence, rt::def(&SIG__subs_sentence, vec![], self::_subs_sentence));
    rt::gset(n::G__pick_reply, rt::def(&SIG__pick_reply, vec![V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 2 /*  */).clone(), rt::k(K + 2 /*  */).clone()], self::_pick_reply));
    rt::gset(n::G_PICK_REACT, rt::k(K + 614).clone());
    rt::gset(n::G__LENGTH_AVOID, V::tuple({ let mut l947: Vec<V> = Vec::new();
    for x948 in rt::iter(&rt::add(&rt::add(&rt::g_checked(n::G__PICK_AVOID, "_PICK_AVOID")?, &rt::g_checked(n::G_PICK_REACT, "PICK_REACT")?)?, &rt::g_checked(n::G_KIND_AVOID, "KIND_AVOID")?)?)? {
    let v_word = x948;
    if !!rt::contains(rt::k(K + 615), &v_word)? { continue; }
    l947.push(v_word.clone());
    }
l947 }));
    rt::gset(n::G__pick_carry, rt::def(&SIG__pick_carry, vec![], self::_pick_carry));
    rt::gset(n::G_BOOK_AS_VERB, rt::pattern(rt::k(K + 616), &V::Int(0))?);
    rt::gset(n::G__pick_stands_down, rt::def(&SIG__pick_stands_down, vec![], self::_pick_stands_down));
    rt::gset(n::G_OTHER_SUBJECT, rt::k(K + 617).clone());
    rt::gset(n::G_FILM_SAID, rt::k(K + 618).clone());
    rt::gset(n::G__another_subject, rt::def(&SIG__another_subject, vec![], self::_another_subject));
    rt::gset(n::G__pick_line, rt::def(&SIG__pick_line, vec![], self::_pick_line));
    rt::gset(n::G__film_kind, rt::def(&SIG__film_kind, vec![], self::_film_kind));
    rt::gset(n::G__MINUTES, rt::pattern(rt::k(K + 619 /* (\\d{2,3})\\s*(?:minutes|minute|mins|min)\\b */), &V::Int(0))?);
    rt::gset(n::G__LIMIT_CUE, rt::pattern(rt::k(K + 620), &V::Int(0))?);
    rt::gset(n::G__UNDER, rt::pattern(rt::k(K + 621), &V::Int(0))?);
    rt::gset(n::G_STRICT_LIMIT, rt::b(B::frozenset, &[rt::k(K + 622).clone()], &[])?);
    rt::gset(n::G__HOUR_WORDS, rt::k(K + 623).clone());
    rt::gset(n::G__HOUR_MINUTES, rt::pattern(rt::k(K + 624 /* (\\d(?:\\.\\d)?)\\s*(?:hours|hour|hrs|hr)\\b */), &V::Int(0))?);
    rt::gset(n::G__limit_wanted, rt::def(&SIG__limit_wanted, vec![], self::_limit_wanted));
    rt::gset(n::G__minutes_wanted, rt::def(&SIG__minutes_wanted, vec![], self::_minutes_wanted));
    rt::gset(n::G__film_under, rt::def(&SIG__film_under, vec![], self::_film_under));
    rt::gset(n::G__shelf_within, rt::def(&SIG__shelf_within, vec![], self::_shelf_within));
    rt::gset(n::G__kind_carry, rt::def(&SIG__kind_carry, vec![], self::_kind_carry));
    rt::gset(n::G_SHORTEST_WORDS, rt::k(K + 625).clone());
    rt::gset(n::G__shortest_wanted, rt::def(&SIG__shortest_wanted, vec![], self::_shortest_wanted));
    rt::gset(n::G__film_kind_reply, rt::def(&SIG__film_kind_reply, vec![], self::_film_kind_reply));
    rt::gset(n::G__pick_plain, rt::def(&SIG__pick_plain, vec![], self::_pick_plain));
    rt::gset(n::G__pick_limit_reply, rt::def(&SIG__pick_limit_reply, vec![], self::_pick_limit_reply));
    rt::gset(n::G__AGE_BANDS, rt::k(K + 626).clone());
    rt::gset(n::G__WORD_AGES, rt::k(K + 627).clone());
    rt::gset(n::G__the_reader_age, rt::def(&SIG__the_reader_age, vec![], self::_the_reader_age));
    Ok(())
}

fn init_7() -> R<()> {
    rt::gset(n::G__book_for_the_age, rt::def(&SIG__book_for_the_age, vec![], self::_book_for_the_age));
    rt::gset(n::G__A_SHORT_TIME, rt::pattern(rt::k(K + 628), &V::Int(0))?);
    rt::gset(n::G__AN_HOUR, rt::k(K + 629).clone());
    rt::gset(n::G__A_DAY, rt::k(K + 630).clone());
    rt::gset(n::G__an_hour_or_a_day, rt::def(&SIG__an_hour_or_a_day, vec![], self::_an_hour_or_a_day));
    rt::gset(n::G__COMIC_FOR_A_CHILD, rt::k(K + 631).clone());
    rt::gset(n::G__COMIC_FOR_A_TEEN, rt::k(K + 632).clone());
    rt::gset(n::G__TEEN_WORDS, rt::b(B::frozenset, &[rt::k(K + 633).clone()], &[])?);
    rt::gset(n::G__CHILD_OF_THEIRS, rt::b(B::frozenset, &[rt::k(K + 634).clone()], &[])?);
    rt::gset(n::G__LIKING, rt::b(B::frozenset, &[rt::k(K + 635).clone()], &[])?);
    rt::gset(n::G__ASKS_FOR_A_PICK_WORDS, rt::b(B::frozenset, &[rt::k(K + 636).clone()], &[])?);
    rt::gset(n::G__a_child_who_reads_already, rt::def(&SIG__a_child_who_reads_already, vec![], self::_a_child_who_reads_already));
    rt::gset(n::G__COMIC_SUITABILITY, rt::k(K + 637).clone());
    rt::gset(n::G__SUITABILITY_ASK, rt::pattern(rt::k(K + 638), &V::Int(0))?);
    rt::gset(n::G__asks_if_a_comic_suits_an_age, rt::def(&SIG__asks_if_a_comic_suits_an_age, vec![], self::_asks_if_a_comic_suits_an_age));
    rt::gset(n::G__COMIC_FOR_A_GROWN_UP, rt::k(K + 639).clone());
    rt::gset(n::G__COMIC_MANGA, rt::k(K + 640).clone());
    rt::gset(n::G__COMIC_MARVEL, rt::k(K + 641).clone());
    rt::gset(n::G__COMIC_DC, rt::k(K + 642).clone());
    rt::gset(n::G__COMIC_BEGINNER, rt::k(K + 643).clone());
    rt::gset(n::G__COMIC_MEANING, rt::k(K + 644).clone());
    rt::gset(n::G__COMIC_MEANING_ASK, rt::pattern(rt::k(K + 645), &V::Int(0))?);
    rt::gset(n::G__KIND_WORDS, { let mut d949 = rt::Dict::default();
rt::dict_put(&mut d949, rt::k(K + 646 /* manga */).clone(), rt::g_checked(n::G__COMIC_MANGA, "_COMIC_MANGA")?)?;
rt::dict_put(&mut d949, rt::k(K + 647 /* marvel */).clone(), rt::g_checked(n::G__COMIC_MARVEL, "_COMIC_MARVEL")?)?;
rt::dict_put(&mut d949, rt::k(K + 648 /* dc */).clone(), rt::g_checked(n::G__COMIC_DC, "_COMIC_DC")?)?;
rt::dict_put(&mut d949, rt::k(K + 649 /* batman */).clone(), rt::g_checked(n::G__COMIC_DC, "_COMIC_DC")?)?;
rt::dict_put(&mut d949, rt::k(K + 650 /* superman */).clone(), rt::g_checked(n::G__COMIC_DC, "_COMIC_DC")?)?;
V::dict(d949) });
    rt::gset(n::G__BEGINNER_WORDS, rt::b(B::frozenset, &[rt::k(K + 651).clone()], &[])?);
    rt::gset(n::G__KIND_ASKS, rt::b(B::frozenset, &[rt::k(K + 652).clone()], &[])?);
    rt::gset(n::G__the_kind_named, rt::def(&SIG__the_kind_named, vec![], self::_the_kind_named));
    rt::gset(n::G__reader_named, rt::def(&SIG__reader_named, vec![V::Undef, rt::k(K + 144).clone()], self::_reader_named));
    rt::gset(n::G__comic_pick, rt::def(&SIG__comic_pick, vec![], self::_comic_pick));
    rt::gset(n::G_BOOK_GENRES, rt::k(K + 653).clone());
    rt::gset(n::G__LIKE_A_GENRE, rt::pattern(&rt::add(&rt::add(rt::k(K + 654), &rt::join(rt::k(K + 655 /* | */), { let mut l950: Vec<V> = Vec::new();
    for x951 in rt::iter(&rt::g_checked(n::G_BOOK_GENRES, "BOOK_GENRES")?)? {
    let v_word = x951;
    l950.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l950 })?)?, rt::k(K + 656 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__a_genre_is_the_taste, rt::def(&SIG__a_genre_is_the_taste, vec![], self::_a_genre_is_the_taste));
    rt::gset(n::G__LONGER_ASK, rt::pattern(rt::k(K + 657), &V::Int(2))?);
    rt::gset(n::G__LONGER_NOT_THIS, rt::k(K + 658).clone());
    rt::gset(n::G__FIXED_COUNT_FORM, rt::pattern(rt::k(K + 659 /* \\b(haiku|limerick)\\b */), &V::Int(2))?);
    rt::gset(n::G__POEM_FORM, rt::pattern(rt::k(K + 660), &V::Int(2))?);
    rt::gset(n::G__VERSE_IN_THE_LAST_TURN, rt::pattern(rt::k(K + 661), &V::Int(2))?);
    rt::gset(n::G_the_verse_longer, rt::def(&SIG_the_verse_longer, vec![], self::the_verse_longer));
    rt::gset(n::G__SECOND_VERSE_ABOUT, rt::pattern(rt::k(K + 662), &V::Int(2))?);
    rt::gset(n::G__THE_SUBJECT_IN_A_LEAD, rt::pattern(rt::k(K + 663 /* \\b(?:about|of|on|describing|called|named)\\s+(.+?)\\s*:\\s*$ */), &V::Int(2))?);
    rt::gset(n::G__THE_COUNT_AGAIN, rt::pattern(rt::k(K + 664 /* \\b(?:one\\s+more|another\\s+one|one\\s+other|another)\\b */), &V::Int(2))?);
    rt::gset(n::G__THE_COUNT_WORDS, rt::k(K + 665).clone());
    rt::gset(n::G__THE_FORM_AFTER_THE_COUNT, rt::k(K + 666).clone());
    rt::gset(n::G__BARE_COUNT_AGAIN, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 667), &rt::g_checked(n::G__THE_COUNT_WORDS, "_THE_COUNT_WORDS")?)?, &rt::g_checked(n::G__THE_FORM_AFTER_THE_COUNT, "_THE_FORM_AFTER_THE_COUNT")?)?, rt::k(K + 668 /* (?:\\s+(?:please|then|thanks|thank\\s+you))?$ */))?, &V::Int(0))?);
    rt::gset(n::G__a_second_verse_is_asked_for, rt::def(&SIG__a_second_verse_is_asked_for, vec![], self::_a_second_verse_is_asked_for));
    rt::gset(n::G__ASK_POLITENESS, rt::pattern(rt::k(K + 669), &V::Int(2))?);
    rt::gset(n::G__NO_SUBJECT, rt::pattern(rt::k(K + 670), &V::Int(2))?);
    rt::gset(n::G__the_subject_from_the_ask, rt::def(&SIG__the_subject_from_the_ask, vec![], self::_the_subject_from_the_ask));
    rt::gset(n::G__the_second_one_short, rt::def(&SIG__the_second_one_short, vec![], self::_the_second_one_short));
    rt::gset(n::G__a_child_story_lead, rt::def(&SIG__a_child_story_lead, vec![], self::_a_child_story_lead));
    rt::gset(n::G__FORM_OF_A_WORD, rt::k(K + 671).clone());
    rt::gset(n::G__the_form_a_repeat_ask_names, rt::def(&SIG__the_form_a_repeat_ask_names, vec![], self::_the_form_a_repeat_ask_names));
    rt::gset(n::G__the_form_of_the_lead, rt::def(&SIG__the_form_of_the_lead, vec![], self::_the_form_of_the_lead));
    rt::gset(n::G_the_next_verse, rt::def(&SIG_the_next_verse, vec![], self::the_next_verse));
    Ok(())
}

fn init_8() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i952: Vec<V> = Vec::new();
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 672 /* make-a-card */).clone(), V::tuple(vec![rt::add(&V::tuple({ let mut l953: Vec<V> = Vec::new();
    for x954 in rt::iter(&rt::g_checked(n::G_CARD_OCCASIONS, "CARD_OCCASIONS")?)? {
    let v_one = x954;
    l953.push(rt::add(&v_one, rt::k(K + 492 /*  card */))?);
    }
l953 }), rt::k(K + 673))?, rt::k(K + 674).clone()]), rt::k(K + 675).clone(), rt::k(K + 676).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 677 /* film-family-funny */).clone(), V::tuple(vec![rt::k(K + 678).clone(), rt::add(&rt::add(rt::k(K + 679), &rt::g_checked(n::G_CHILD, "CHILD")?)?, rt::k(K + 680))?]), rt::g(n::G__family_film), rt::add(&rt::add(&rt::g_checked(n::G_WATCHING, "WATCHING")?, &rt::g_checked(n::G_SPORT, "SPORT")?)?, &rt::g_checked(n::G_SCREEN_TIME, "SCREEN_TIME")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_not_asking_what_to_watch_for), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 681 /* watch-family */).clone(), V::tuple(vec![rt::k(K + 682).clone(), rt::add(rt::k(K + 683), &rt::g_checked(n::G_CHILD, "CHILD")?)?]), rt::g(n::G__family_film), rt::add(&rt::add(&rt::g_checked(n::G_WATCHING, "WATCHING")?, &rt::g_checked(n::G_SPORT, "SPORT")?)?, &rt::g_checked(n::G_SCREEN_TIME, "SCREEN_TIME")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_not_asking_what_to_watch_for), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 684 /* worth-it */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_VIEWS, "VIEWS")?], &[])?, rt::g_checked(n::G_JUDGE_WORDS, "JUDGE_WORDS")?]), rt::g(n::G__worth_it), rt::k(K + 685).clone(), V::Int(2), rt::g_checked(n::G_VERDICT_ASKS, "VERDICT_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 686 /* worth-it-unnamed */).clone(), V::tuple(vec![rt::g_checked(n::G_UNNAMED_ASKS, "UNNAMED_ASKS")?, rt::k(K + 687).clone()]), rt::g(n::G__worth_it_unnamed), rt::add(&rt::add(&rt::g_checked(n::G_PICK_ASKS, "PICK_ASKS")?, &rt::g_checked(n::G_HABIT_ASKS, "HABIT_ASKS")?)?, rt::k(K + 688))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 689 /* film-tonight */).clone(), V::tuple(vec![rt::k(K + 690).clone(), rt::add(&rt::add(rt::k(K + 691), &rt::g_checked(n::G_WANT_ASKS, "WANT_ASKS")?)?, rt::k(K + 692))?]), rt::g_checked(n::G_EASY_FILM_LIST, "EASY_FILM_LIST")?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_SPORT, "SPORT")?, &rt::g_checked(n::G_CHILD, "CHILD")?)?, &rt::g_checked(n::G_NOT_WATCHING, "NOT_WATCHING")?)?, &rt::g_checked(n::G_WATCHING, "WATCHING")?)?, rt::k(K + 693))?, rt::k(K + 694))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__no_named_mood), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 695 /* tv-tonight */).clone(), rt::k(K + 696).clone(), rt::k(K + 697).clone(), rt::k(K + 698).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 699 /* listings-at-a-venue */).clone(), rt::k(K + 700).clone(), rt::k(K + 701).clone(), rt::k(K + 702).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_listings_ask_near_me), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 703 /* listings-on-a-channel */).clone(), rt::k(K + 704).clone(), rt::k(K + 705).clone(), rt::k(K + 706).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 707 /* pick-a-streaming-service */).clone(), rt::k(K + 708).clone(), rt::k(K + 709).clone(), rt::k(K + 710).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 711 /* streaming-good */).clone(), rt::k(K + 712).clone(), rt::k(K + 713).clone(), rt::add(rt::k(K + 714), &rt::g_checked(n::G_CHILD, "CHILD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 715 /* watch-tonight */).clone(), rt::k(K + 716).clone(), rt::k(K + 717).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_WATCHING, "WATCHING")?, &rt::g_checked(n::G_CHILD, "CHILD")?)?, &rt::g_checked(n::G_SPORT, "SPORT")?)?, &rt::g_checked(n::G_NOT_WATCHING, "NOT_WATCHING")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 718 /* streaming-comedy */).clone(), rt::k(K + 719).clone(), rt::k(K + 720).clone(), rt::add(rt::k(K + 721), &rt::g_checked(n::G_WATCHING, "WATCHING")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 722 /* film-like */).clone(), rt::k(K + 723).clone(), rt::g(n::G__film_like), rt::add(rt::k(K + 724), &rt::g_checked(n::G_CHILD, "CHILD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 725 /* film-want-scary */).clone(), rt::k(K + 726).clone(), rt::k(K + 727).clone(), rt::add(rt::k(K + 728), &rt::g_checked(n::G_CHILD, "CHILD")?)?, V::Int(2), rt::k(K + 729).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_scare_is_wanted), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 730 /* film-nothing-scary */).clone(), rt::k(K + 731).clone(), rt::g(n::G__the_gentle_list), rt::g_checked(n::G_CHILD, "CHILD")?, V::Int(2), rt::k(K + 732).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_film_ask), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 733 /* film-dont-want */).clone(), rt::k(K + 734).clone(), rt::index(&rt::g_checked(n::G_FILM_MOODS, "FILM_MOODS")?, rt::k(K + 160 /* light */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 735), &rt::g_checked(n::G_CHILD, "CHILD")?)?, &rt::g_checked(n::G_SPORT, "SPORT")?)?, &rt::g_checked(n::G_NOT_WATCHING, "NOT_WATCHING")?)?, &rt::g_checked(n::G_WATCHING, "WATCHING")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 736 /* film-space */).clone(), rt::k(K + 737).clone(), rt::k(K + 738).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 739 /* film-mood */).clone(), V::tuple(vec![rt::k(K + 740).clone(), self::_mood_key_words(&[{ let mut d955 = rt::Dict::default();
    for x956 in rt::iter(&rt::g_checked(n::G_MOOD_ORDER, "MOOD_ORDER")?)? {
    let v_m = x956;
    if !!rt::eq_str(&v_m, "scary") { continue; }
    let (a955, b955) = (v_m.clone(), rt::index(&rt::g_checked(n::G_MOODS, "MOODS")?, &v_m)?);
    rt::dict_put(&mut d955, a955, b955)?;
    }
V::dict(d955) }, rt::index(&rt::g_checked(n::G_MOODS, "MOODS")?, rt::k(K + 451 /* scary */))?])?]), self::_mood_pick(&[rt::g_checked(n::G_FILM_MOODS, "FILM_MOODS")?])?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_WATCHING, "WATCHING")?, &rt::g_checked(n::G_CHILD, "CHILD")?)?, &rt::g_checked(n::G_SPORT, "SPORT")?)?, &rt::g_checked(n::G_SCREEN_TIME, "SCREEN_TIME")?)?, &rt::g_checked(n::G_NOT_WATCHING, "NOT_WATCHING")?)?, rt::k(K + 741))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 742 /* who-wrote-book */).clone(), rt::k(K + 743).clone(), rt::g(n::G__who_wrote), rt::k(K + 744).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 745 /* author-other-books */).clone(), V::tuple(vec![rt::g_checked(n::G_AUTHOR_KEYS, "AUTHOR_KEYS")?, rt::g_checked(n::G_ASKED_WROTE, "ASKED_WROTE")?]), rt::g(n::G__who_wrote), rt::g_checked(n::G_MAKING_UP, "MAKING_UP")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 746 /* book-like */).clone(), V::tuple(vec![rt::g_checked(n::G_BOOK_LIKE_THINGS, "BOOK_LIKE_THINGS")?, rt::g_checked(n::G_BOOK_LIKE_ASKS, "BOOK_LIKE_ASKS")?]), rt::g(n::G__book_like), rt::add(rt::k(K + 747), &rt::g_checked(n::G_WATCHING, "WATCHING")?)?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_genre_is_the_taste), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 748 /* book-recommend */).clone(), V::tuple(vec![rt::k(K + 749).clone(), rt::add(&rt::g_checked(n::G_WANT_ASKS, "WANT_ASKS")?, rt::k(K + 750))?]), rt::g(n::G__book_recommend), rt::k(K + 751).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o957 = V::Bool(!rt::truthy(&self::the_book_is_a_reservation(&[v_understood.clone()])?)); if !rt::truthy(&o957) { o957 } else { self::_no_named_mood(&[v_understood.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 752 /* book-about-a-subject */).clone(), rt::k(K + 753).clone(), rt::g(n::G__book_about), rt::k(K + 754).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_reservation), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 755 /* book-thriller */).clone(), rt::k(K + 756).clone(), rt::g(n::G__book_thriller), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 757 /* book-mood */).clone(), V::tuple(vec![rt::k(K + 233).clone(), self::_mood_key_words(&[{ let mut d958 = rt::Dict::default();
    for x959 in rt::iter(&rt::g_checked(n::G_MOOD_ORDER, "MOOD_ORDER")?)? {
    let v_m = x959;
    if !!rt::eq_str(&v_m, "funny") { continue; }
    let (a958, b958) = (v_m.clone(), rt::index(&rt::g_checked(n::G_MOODS, "MOODS")?, &v_m)?);
    rt::dict_put(&mut d958, a958, b958)?;
    }
V::dict(d958) }, rt::index(&rt::g_checked(n::G_MOODS, "MOODS")?, rt::k(K + 82 /* funny */))?])?]), self::_mood_pick(&[rt::g_checked(n::G_BOOK_MOODS, "BOOK_MOODS")?])?, rt::add(rt::k(K + 758), &rt::g_checked(n::G_CHILD, "CHILD")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 759 /* show-about-a-subject */).clone(), V::tuple(vec![rt::g_checked(n::G_SHOW_MEDIUM_WORDS, "SHOW_MEDIUM_WORDS")?, rt::b(B::tuple, &[rt::g_checked(n::G_SHOW_SUBJECT_NAMES, "SHOW_SUBJECT_NAMES")?], &[])?]), rt::g(n::G__show_about), rt::g_checked(n::G_SHOW_SUBJECT_AVOID, "SHOW_SUBJECT_AVOID")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_programme_is_wanted), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 760 /* a-documentary-pick */).clone(), V::tuple(vec![rt::g_checked(n::G_SHOW_DOC_ASK_WORDS, "SHOW_DOC_ASK_WORDS")?, rt::k(K + 761).clone()]), rt::index(&rt::g_checked(n::G_SHOW_SUBJECTS, "SHOW_SUBJECTS")?, rt::k(K + 762 /* documentary */))?, rt::g_checked(n::G_SHOW_SUBJECT_AVOID, "SHOW_SUBJECT_AVOID")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_documentary_is_wanted), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 763 /* tv-mood */).clone(), V::tuple(vec![rt::k(K + 764).clone(), rt::g_checked(n::G_MOOD_SIGNALS, "MOOD_SIGNALS")?]), self::_mood_pick(&[rt::g_checked(n::G_TV_MOODS, "TV_MOODS")?])?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_SCREEN_TIME, "SCREEN_TIME")?, &rt::g_checked(n::G_CHILD, "CHILD")?)?, &rt::g_checked(n::G_SPORT, "SPORT")?)?, rt::k(K + 765))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 766 /* podcast-mood */).clone(), V::tuple(vec![rt::k(K + 237).clone(), self::_mood_key_words(&[{ let mut d960 = rt::Dict::default();
    for x961 in rt::iter(&rt::g_checked(n::G_MOOD_ORDER, "MOOD_ORDER")?)? {
    let v_m = x961;
    if !!rt::eq_str(&v_m, "funny") { continue; }
    let (a960, b960) = (v_m.clone(), rt::index(&rt::g_checked(n::G_MOODS, "MOODS")?, &v_m)?);
    rt::dict_put(&mut d960, a960, b960)?;
    }
V::dict(d960) }, rt::index(&rt::g_checked(n::G_MOODS, "MOODS")?, rt::k(K + 82 /* funny */))?])?]), self::_mood_pick(&[rt::g_checked(n::G_PODCAST_MOODS, "PODCAST_MOODS")?])?, rt::add(rt::k(K + 767), &rt::g_checked(n::G_CHILD, "CHILD")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 768 /* a-mood-anywhere */).clone(), V::tuple(vec![rt::g_checked(n::G_MOOD_SIGNALS, "MOOD_SIGNALS")?, rt::g_checked(n::G_ANY_MOOD_ASKS, "ANY_MOOD_ASKS")?]), rt::g(n::G__a_pick_in_any_medium), rt::g_checked(n::G_NOT_A_MOOD_PICK, "NOT_A_MOOD_PICK")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 769 /* a-mood-turned-down */).clone(), V::tuple(vec![rt::g_checked(n::G_MOOD_SIGNALS, "MOOD_SIGNALS")?, rt::g_checked(n::G_TURNS_IT_DOWN, "TURNS_IT_DOWN")?]), rt::g(n::G__a_pick_of_the_other_mood), rt::g_checked(n::G_TURNED_DOWN_KEEPS_ITS_OWN, "TURNED_DOWN_KEEPS_ITS_OWN")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 770 /* book-holiday */).clone(), rt::k(K + 771).clone(), rt::k(K + 772).clone(), rt::k(K + 773).clone(), V::Int(0), rt::k(K + 774).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 775 /* book-abandon */).clone(), rt::k(K + 776).clone(), rt::k(K + 777).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 778).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 779 /* book-not-a-reader */).clone(), rt::k(K + 780).clone(), rt::k(K + 781).clone(), rt::k(K + 782).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 783 /* book-funny */).clone(), rt::k(K + 784).clone(), rt::k(K + 785).clone(), rt::k(K + 786).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 787 /* book-comics */).clone(), rt::k(K + 788).clone(), rt::g(n::G__comic_pick), rt::k(K + 789).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_a_child_who_reads_already(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 790 /* book-sci-fi */).clone(), rt::k(K + 791).clone(), rt::k(K + 792).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 793 /* book-fantasy */).clone(), rt::k(K + 794).clone(), rt::k(K + 795).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 796 /* tv-line-of-duty */).clone(), rt::k(K + 797).clone(), rt::k(K + 798).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 799 /* tv-series */).clone(), rt::k(K + 800).clone(), rt::k(K + 801).clone(), rt::k(K + 802).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 803 /* tv-background */).clone(), rt::k(K + 804).clone(), rt::k(K + 805).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 806 /* podcast-history */).clone(), rt::k(K + 807).clone(), rt::k(K + 808).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 809 /* podcast-crime */).clone(), rt::k(K + 810).clone(), rt::g_checked(n::G_PODCAST_CRIME, "PODCAST_CRIME")?, rt::k(K + 811).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 812 /* podcast-commute */).clone(), rt::k(K + 813).clone(), rt::k(K + 814).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 815 /* podcast-funny */).clone(), rt::k(K + 816).clone(), rt::g_checked(n::G_PODCAST_FUNNY, "PODCAST_FUNNY")?, rt::k(K + 817).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 818 /* music-focus */).clone(), rt::k(K + 819).clone(), rt::k(K + 820).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 821 /* music-recommend */).clone(), rt::k(K + 822).clone(), rt::k(K + 823).clone(), rt::k(K + 824).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 825 /* listen-when */).clone(), rt::k(K + 826).clone(), rt::g(n::G__listen_when), rt::k(K + 237).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 827 /* podcast-any */).clone(), V::tuple(vec![rt::k(K + 237).clone(), rt::add(&rt::g_checked(n::G_WANT_ASKS, "WANT_ASKS")?, rt::k(K + 828))?]), rt::k(K + 829).clone(), rt::k(K + 830).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 831 /* podcast-language */).clone(), rt::k(K + 832).clone(), rt::k(K + 833).clone(), rt::k(K + 834).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 835 /* podcast-money */).clone(), rt::k(K + 836).clone(), rt::k(K + 837).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 838 /* board-game-short-rules */).clone(), rt::k(K + 839).clone(), rt::k(K + 840).clone(), rt::k(K + 841).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 842 /* game-kids */).clone(), rt::k(K + 843).clone(), rt::k(K + 844).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 845 /* game-two-people */).clone(), rt::k(K + 846).clone(), rt::k(K + 847).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 848 /* game-pick */).clone(), V::tuple(vec![rt::k(K + 849).clone(), rt::add(&rt::g_checked(n::G_PICK_ASK, "PICK_ASK")?, rt::k(K + 850))?]), rt::k(K + 851).clone(), rt::k(K + 852).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 853 /* game-kids-rainy */).clone(), rt::k(K + 854).clone(), rt::k(K + 855).clone(), rt::k(K + 856).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 857 /* party-games-kids */).clone(), rt::k(K + 858).clone(), rt::g(n::G__party_games_for_kids), rt::k(K + 859).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 860 /* audiobook */).clone(), rt::k(K + 861).clone(), rt::k(K + 862).clone(), rt::k(K + 863).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 864 /* book-for-a-child */).clone(), rt::k(K + 865).clone(), rt::g(n::G__book_for_the_age), rt::k(K + 866).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 867 /* game-group */).clone(), rt::k(K + 868).clone(), rt::k(K + 869).clone(), rt::k(K + 870).clone(), V::Int(0), rt::k(K + 871).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 872 /* chess-opening */).clone(), rt::k(K + 873).clone(), rt::k(K + 874).clone(), rt::k(K + 875).clone(), V::Int(1), rt::k(K + 876).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 877 /* chess-checkmate */).clone(), rt::k(K + 878).clone(), rt::k(K + 879).clone(), rt::k(K + 880).clone(), V::Int(1), rt::k(K + 881).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 882 /* chess-stalemate */).clone(), rt::k(K + 883).clone(), rt::k(K + 884).clone(), rt::k(K + 885).clone(), V::Int(1), rt::k(K + 886).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 887 /* chess-castling */).clone(), rt::k(K + 888).clone(), rt::k(K + 889).clone(), rt::k(K + 890).clone(), V::Int(1), rt::k(K + 891).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_chess_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 892 /* chess-pawn-moves */).clone(), rt::k(K + 893).clone(), rt::k(K + 894).clone(), rt::k(K + 895).clone(), V::Int(1), rt::k(K + 896).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 897 /* chess-improve */).clone(), rt::k(K + 898).clone(), rt::k(K + 899).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 900).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 901 /* learn-guitar */).clone(), rt::k(K + 902).clone(), rt::k(K + 903).clone(), rt::k(K + 904).clone(), V::Int(0), rt::k(K + 905).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 906 /* music-genre-start */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_GENRE_START, "GENRE_START")?], &[])?, rt::g_checked(n::G_MUSIC_START_ASKS, "MUSIC_START_ASKS")?]), rt::g(n::G__genre_start), rt::k(K + 907).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 908 /* card-game-rules */).clone(), V::tuple(vec![rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_CARD_GAMES, "CARD_GAMES")?], &[])?, rt::k(K + 909))?, rt::g_checked(n::G_CARD_ASKS, "CARD_ASKS")?]), rt::g(n::G__card_game), rt::k(K + 910).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 911 /* learn-to-draw */).clone(), rt::k(K + 912).clone(), rt::k(K + 913).clone(), rt::k(K + 914).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 915 /* activity-start */).clone(), V::tuple(vec![rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_ACTIVITY_START, "ACTIVITY_START")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G_ACTIVITY_OTHER_NAMES, "ACTIVITY_OTHER_NAMES")?], &[])?)?, rt::g_checked(n::G_ACTIVITY_ASKS, "ACTIVITY_ASKS")?]), rt::g(n::G__activity_start), rt::k(K + 916).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 917 /* chess-play */).clone(), rt::k(K + 918).clone(), rt::k(K + 919).clone(), rt::k(K + 920).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 921 /* instrument-in-tune */).clone(), V::tuple(vec![rt::k(K + 922).clone(), rt::g_checked(n::G_TUNE_ASKS, "TUNE_ASKS")?]), rt::g(n::G__in_tune), rt::k(K + 923).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 924 /* instrument-slips */).clone(), rt::k(K + 925).clone(), rt::k(K + 926).clone(), rt::k(K + 927).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 928 /* guitar-buzz */).clone(), V::tuple(vec![rt::k(K + 929).clone(), rt::g_checked(n::G_BUZZ_ASKS, "BUZZ_ASKS")?]), rt::g(n::G__buzz), rt::k(K + 930).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 931 /* who-made-it */).clone(), V::tuple(vec![rt::k(K + 932).clone(), rt::g_checked(n::G_WHO_MAKERS, "WHO_MAKERS")?]), rt::g(n::G_who_made), rt::k(K + 933).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 934 /* poetry-kids */).clone(), rt::k(K + 935).clone(), rt::k(K + 936).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 937 /* poem-what */).clone(), rt::k(K + 938).clone(), rt::k(K + 939).clone(), rt::k(K + 940).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 941 /* haiku-what */).clone(), rt::k(K + 942).clone(), rt::k(K + 943).clone(), rt::k(K + 944).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 945 /* limerick-what */).clone(), rt::k(K + 946).clone(), rt::k(K + 947).clone(), rt::k(K + 944).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 948 /* haiku-on */).clone(), rt::k(K + 949).clone(), rt::g_checked(n::G__haiku, "_haiku")?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_GRAVE, "GRAVE")?, &rt::g_checked(n::G_OCCASION, "OCCASION")?)?, &rt::g_checked(n::G_CARD, "CARD")?)?, rt::k(K + 950))?, V::Int(6), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 951 /* limerick-on */).clone(), rt::k(K + 952).clone(), rt::g_checked(n::G__limerick, "_limerick")?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_GRAVE, "GRAVE")?, &rt::g_checked(n::G_OCCASION, "OCCASION")?)?, &rt::g_checked(n::G_CARD, "CARD")?)?, rt::k(K + 950))?, V::Int(6), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 953 /* rhyme-word */).clone(), rt::k(K + 954).clone(), rt::g_checked(n::G__rhyme, "_rhyme")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(5), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 955 /* poem-on */).clone(), rt::k(K + 956).clone(), rt::g_checked(n::G__poem, "_poem")?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_GRAVE, "GRAVE")?, &rt::g_checked(n::G_OCCASION, "OCCASION")?)?, &rt::g_checked(n::G_CARD, "CARD")?)?, rt::k(K + 957))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 958 /* poem-for-a-card */).clone(), rt::k(K + 959).clone(), rt::g_checked(n::G__poem, "_poem")?, rt::add(&rt::add(&rt::g_checked(n::G_GRAVE, "GRAVE")?, &rt::g_checked(n::G_OCCASION, "OCCASION")?)?, rt::k(K + 960))?, V::Int(2), rt::k(K + 961).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 962 /* one-more-like-that */).clone(), rt::k(K + 963).clone(), rt::g(n::G__another_one), rt::g_checked(n::G_GRAVE, "GRAVE")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 964 /* story-on */).clone(), rt::k(K + 965).clone(), rt::g_checked(n::G__story, "_story")?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_GRAVE, "GRAVE")?, &rt::g_checked(n::G_PICK_WORDS, "PICK_WORDS")?)?, &rt::g_checked(n::G_CARD, "CARD")?)?, rt::k(K + 966))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 967 /* rap-on */).clone(), rt::k(K + 968).clone(), rt::g_checked(n::G__rap, "_rap")?, rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_GRAVE, "GRAVE")?, &rt::g_checked(n::G_PICK_WORDS, "PICK_WORDS")?)?, &rt::g_checked(n::G_OCCASION, "OCCASION")?)?, &rt::g_checked(n::G_CARD, "CARD")?)?, rt::k(K + 969))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 970 /* song-on */).clone(), rt::k(K + 971).clone(), rt::g_checked(n::G__song, "_song")?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_GRAVE, "GRAVE")?, &rt::g_checked(n::G_PICK_WORDS, "PICK_WORDS")?)?, &rt::g_checked(n::G_OCCASION, "OCCASION")?)?, &rt::g_checked(n::G_CARD, "CARD")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 972 /* character-name */).clone(), rt::k(K + 973).clone(), rt::g(n::G__character_name), rt::k(K + 974).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 975 /* nickname */).clone(), rt::k(K + 976).clone(), rt::g(n::G__nickname), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 977 /* story-idea */).clone(), rt::k(K + 978).clone(), rt::g(n::G__story_idea), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 979 /* quiz-team-name */).clone(), rt::k(K + 980).clone(), rt::g(n::G__quiz_name), rt::k(K + 981).clone(), V::Int(1), rt::k(K + 982).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 983 /* band-name */).clone(), rt::k(K + 984).clone(), rt::k(K + 985).clone(), rt::k(K + 986).clone(), V::Int(1), rt::k(K + 987).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 988 /* gaming-platform */).clone(), rt::k(K + 989).clone(), rt::k(K + 990).clone(), rt::k(K + 991).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 992 /* read-more-books */).clone(), rt::k(K + 993).clone(), rt::k(K + 994).clone(), rt::k(K + 995).clone(), V::Int(0), rt::k(K + 996).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 997 /* after-named-title */).clone(), V::tuple(vec![rt::k(K + 998).clone(), rt::add(rt::k(K + 999), &rt::g_checked(n::G_AFTER_TITLE_WORDS, "AFTER_TITLE_WORDS")?)?]), rt::g(n::G__after_named), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::g_checked(n::G_AFTER_TITLE_WORDS, "AFTER_TITLE_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 1000 /* new-hobby */).clone(), rt::k(K + 1001).clone(), rt::k(K + 1002).clone(), rt::k(K + 1003).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 1004 /* weekend-do */).clone(), rt::k(K + 1005).clone(), rt::g(n::G__an_hour_or_a_day), rt::k(K + 1006).clone(), V::Int(1), rt::k(K + 1007).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__no_city_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 1008 /* evening-in */).clone(), rt::k(K + 1009).clone(), rt::k(K + 1010).clone(), rt::k(K + 1011).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__names_the_evening), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 1012 /* wet-day */).clone(), rt::k(K + 1013).clone(), rt::k(K + 1014).clone(), rt::k(K + 1015).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__names_the_weather), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 1016 /* start-a-book-club */).clone(), rt::k(K + 1017).clone(), rt::k(K + 1018).clone(), rt::k(K + 1019).clone(), V::Int(0), rt::k(K + 1020).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 1021 /* pick-country */).clone(), V::tuple(vec![rt::g_checked(n::G_CINEMA_WORDS, "CINEMA_WORDS")?, rt::add(&rt::g_checked(n::G_PICK_ASK, "PICK_ASK")?, rt::k(K + 1022))?]), rt::g(n::G__pick_plain), rt::add(&rt::g_checked(n::G__PICK_AVOID, "_PICK_AVOID")?, rt::k(K + 1023))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_country_is_a_country), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 1024 /* film-kind */).clone(), V::tuple(vec![rt::g_checked(n::G_FILM_KIND_WORDS, "FILM_KIND_WORDS")?, rt::add(&rt::g_checked(n::G_PICK_MEDIUM, "PICK_MEDIUM")?, &rt::g_checked(n::G_PICK_ASK, "PICK_ASK")?)?]), rt::g(n::G__film_kind_reply), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__PICK_AVOID, "_PICK_AVOID")?, &rt::g_checked(n::G_PICK_REACT, "PICK_REACT")?)?, &rt::g_checked(n::G_KIND_AVOID, "KIND_AVOID")?)?, rt::k(K + 1025))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 1026 /* film-length */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_PICK_MEDIUM, "PICK_MEDIUM")?, &rt::g_checked(n::G_LIMIT_WORDS, "LIMIT_WORDS")?)?, rt::k(K + 1027).clone()]), rt::g(n::G__film_under), rt::g_checked(n::G__LENGTH_AVOID, "_LENGTH_AVOID")?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 1028 /* pick-plain */).clone(), V::tuple(vec![rt::g_checked(n::G_PICK_MEDIUM, "PICK_MEDIUM")?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_PICK_ASK, "PICK_ASK")?, &rt::g_checked(n::G_PICK_WHO, "PICK_WHO")?)?, &rt::g_checked(n::G_CINEMA_WORDS, "CINEMA_WORDS")?)?, &rt::g_checked(n::G_SUBS_KEY, "SUBS_KEY")?)?]), rt::g(n::G__pick_plain), rt::add(&rt::add(&rt::g_checked(n::G__PICK_AVOID, "_PICK_AVOID")?, &rt::g_checked(n::G_PICK_MOODS, "PICK_MOODS")?)?, rt::k(K + 1029))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_country_is_a_country), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 1030 /* pick-limit */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_FREE_TELLS, "FREE_TELLS")?, &rt::g_checked(n::G_SUBS_TELLS, "SUBS_TELLS")?)?, rt::k(K + 1031).clone()]), rt::g(n::G__pick_limit_reply), rt::k(K + 1032).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i952.push(crate::knowledge::lookup::entry(&[rt::k(K + 1033 /* costume-at-home */).clone(), rt::k(K + 1034).clone(), rt::k(K + 1035).clone(), rt::k(K + 1036).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i952 }));
    Ok(())
}

fn init_9() -> R<()> {
    rt::gset(n::G__film_list, rt::def(&SIG__film_list, vec![], self::_film_list));
    'l963: for x962 in rt::iter(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?)? {
        rt::gset(n::G__e, x962);
        if (rt::isa(&rt::getattr(&rt::g_checked(n::G__e, "_e")?, "reply")?, &[B::str]) && rt::ge(&V::int(rt::len(&rt::bit_and(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 146 /* \\*([^*]{2,60})\\* */).clone(), rt::getattr(&rt::g_checked(n::G__e, "_e")?, "reply")?], &[])?], &[])?, &rt::b(B::set, &[rt::g_checked(n::G_FILM_MINUTES, "FILM_MINUTES")?], &[])?)?)?), &V::Int(2))?) {
            let w964 = self::_film_list(&[rt::getattr(&rt::g_checked(n::G__e, "_e")?, "reply")?])?;
            rt::setattr(&rt::g_checked(n::G__e, "_e")?, "reply", w964)?;
        }
    }
    rt::gset(n::G_MUSIC_TERMS, rt::k(K + 1037).clone());
    let w965 = rt::index(&rt::g_checked(n::G_MUSIC_TERMS, "MUSIC_TERMS")?, rt::k(K + 1038 /* transpose */))?;
    rt::set_index(&rt::g_checked(n::G_MUSIC_TERMS, "MUSIC_TERMS")?, rt::k(K + 1039 /* transposing */), w965)?;
    rt::gset(n::G__MUSIC_ASKS, rt::k(K + 1040).clone());
    rt::gset(n::G__MUSIC_WORD_BESIDE, rt::k(K + 1041).clone());
    rt::gset(n::G__MUSIC_ALL, rt::k(K + 1042).clone());
    rt::gset(n::G__MUSIC_GEAR, rt::k(K + 1043).clone());
    rt::gset(n::G__MUSIC_ELSEWHERE, rt::k(K + 1044).clone());
    rt::gset(n::G__A_MUSIC_WORD, rt::k(K + 1045).clone());
    rt::gset(n::G__NEEDS_A_MUSIC_WORD, rt::b(B::frozenset, &[rt::k(K + 1046).clone()], &[])?);
    rt::gset(n::G__POSSESSIVE, rt::k(K + 1047).clone());
    rt::gset(n::G__A_THING_OF_THEIRS, rt::k(K + 1048).clone());
    rt::gset(n::G__LOOKING_FOR_THE_THING, rt::k(K + 1049).clone());
    rt::gset(n::G__somebodys_own_thing, rt::def(&SIG__somebodys_own_thing, vec![], self::_somebodys_own_thing));
    rt::gset(n::G__music_elsewhere, rt::def(&SIG__music_elsewhere, vec![], self::_music_elsewhere));
    rt::gset(n::G__music_term, rt::def(&SIG__music_term, vec![], self::_music_term));
    rt::gset(n::G__MUSIC_TERM_KEY, V::tuple({ let mut l966: Vec<V> = Vec::new();
    for x967 in rt::iter(&rt::g_checked(n::G_MUSIC_TERMS, "MUSIC_TERMS")?)? {
    let v_word = x967;
    if !!rt::contains(&rt::g_checked(n::G__MUSIC_WORD_BESIDE, "_MUSIC_WORD_BESIDE")?, &v_word)? { continue; }
    l966.push(v_word.clone());
    }
l966 }));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1050 /* music-term */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G__MUSIC_TERM_KEY, "_MUSIC_TERM_KEY")?, rt::k(K + 1051))?, rt::g_checked(n::G__MUSIC_ASKS, "_MUSIC_ASKS")?]), rt::g(n::G__music_term), rt::add(rt::k(K + 1052), &rt::g_checked(n::G__MUSIC_GEAR, "_MUSIC_GEAR")?)?, V::Int(0), rt::g_checked(n::G__MUSIC_ASKS, "_MUSIC_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__music_elsewhere), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1053 /* music-producer */).clone(), V::tuple(vec![rt::k(K + 1054).clone(), rt::add(&rt::index(&rt::g_checked(n::G__MUSIC_WORD_BESIDE, "_MUSIC_WORD_BESIDE")?, rt::k(K + 1055 /* producer */))?, rt::k(K + 1056))?]), rt::index(&rt::g_checked(n::G_MUSIC_TERMS, "MUSIC_TERMS")?, rt::k(K + 1055 /* producer */))?, rt::k(K + 1057).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__a_bridge_in_music, rt::def(&SIG__a_bridge_in_music, vec![], self::_a_bridge_in_music));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1058 /* song-bridge */).clone(), rt::k(K + 1059).clone(), rt::k(K + 1060).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_bridge_in_music), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__INSTRUMENT_COUNTS, rt::k(K + 1061).clone());
    rt::gset(n::G__COUNT_ASKS, rt::k(K + 1062).clone());
    rt::gset(n::G__instrument_count, rt::def(&SIG__instrument_count, vec![], self::_instrument_count));
    rt::gset(n::G__PRACTICE_INSTRUMENTS, rt::k(K + 1063).clone());
    rt::gset(n::G__PRACTICE_ASKS, rt::k(K + 1064).clone());
    rt::gset(n::G__PRACTICE_READ_MUSIC, rt::k(K + 1065).clone());
    rt::gset(n::G__PRACTICE_CORE, rt::k(K + 1066).clone());
    rt::gset(n::G__READ_MUSIC_WORDS, rt::k(K + 1067).clone());
    rt::gset(n::G__music_practice, rt::def(&SIG__music_practice, vec![], self::_music_practice));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1068 /* instrument-count */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G__INSTRUMENT_COUNTS, "_INSTRUMENT_COUNTS")?], &[])?, rt::g_checked(n::G__COUNT_ASKS, "_COUNT_ASKS")?]), rt::g(n::G__instrument_count), rt::k(K + 1069).clone(), V::Int(0), rt::g_checked(n::G__COUNT_ASKS, "_COUNT_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1070 /* fly-a-kite */).clone(), rt::k(K + 1071).clone(), rt::k(K + 1072).clone(), rt::k(K + 1073).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1074 /* first-kite */).clone(), rt::k(K + 1075).clone(), rt::k(K + 1076).clone(), rt::k(K + 1073).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1077 /* film-war */).clone(), rt::k(K + 1078).clone(), rt::k(K + 1079).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_WATCHING, "WATCHING")?, &rt::g_checked(n::G_CHILD, "CHILD")?)?, &rt::g_checked(n::G_SPORT, "SPORT")?)?, &rt::g_checked(n::G_SCREEN_TIME, "SCREEN_TIME")?)?, &rt::g_checked(n::G_NOT_WATCHING, "NOT_WATCHING")?)?, rt::k(K + 1080))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_subject_is_wanted), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1081 /* cant-recall-the-name */).clone(), rt::k(K + 1082).clone(), rt::k(K + 1083).clone(), rt::k(K + 1084).clone(), V::Int(0), rt::k(K + 1085).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1086 /* instrument-strings */).clone(), rt::k(K + 1087).clone(), rt::k(K + 1088).clone(), rt::k(K + 1089).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_10() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1090 /* music-practice */).clone(), V::tuple(vec![rt::g_checked(n::G__PRACTICE_INSTRUMENTS, "_PRACTICE_INSTRUMENTS")?, rt::g_checked(n::G__PRACTICE_ASKS, "_PRACTICE_ASKS")?]), rt::g(n::G__music_practice), rt::k(K + 1091).clone(), V::Int(0), rt::k(K + 1092).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__PODCAST_SUBJECTS, rt::k(K + 1093).clone());
    rt::gset(n::G__PODCAST_FOR_KIDS, rt::k(K + 1094).clone());
    rt::gset(n::G__PODCAST_NOT_THIS, { let mut d968 = rt::Dict::default();
rt::dict_put(&mut d968, rt::k(K + 1095 /* parenting */).clone(), rt::g_checked(n::G__PODCAST_FOR_KIDS, "_PODCAST_FOR_KIDS")?)?;
rt::dict_put(&mut d968, rt::k(K + 1096 /* people */).clone(), rt::g_checked(n::G__PODCAST_FOR_KIDS, "_PODCAST_FOR_KIDS")?)?;
rt::dict_put(&mut d968, rt::k(K + 1097 /* science */).clone(), rt::g_checked(n::G__PODCAST_FOR_KIDS, "_PODCAST_FOR_KIDS")?)?;
rt::dict_put(&mut d968, rt::k(K + 169 /* film */).clone(), rt::g_checked(n::G__PODCAST_FOR_KIDS, "_PODCAST_FOR_KIDS")?)?;
V::dict(d968) });
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1098 /* podcast-for-kids */).clone(), V::tuple(vec![rt::k(K + 1099).clone(), rt::g_checked(n::G__PODCAST_FOR_KIDS, "_PODCAST_FOR_KIDS")?]), rt::k(K + 1100).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    'l970: for x969 in rt::iter(&rt::g_checked(n::G__PODCAST_SUBJECTS, "_PODCAST_SUBJECTS")?)? {
        let w971 = x969;
        let u971 = rt::unpack(&w971, 3)?;
        rt::gset(n::G__podcast_subject, u971[0].clone());
        rt::gset(n::G__podcast_words, u971[1].clone());
        rt::gset(n::G__podcast_reply, u971[2].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 1101 /* podcast- */), &rt::g_checked(n::G__podcast_subject, "_podcast_subject")?)?, V::tuple(vec![rt::k(K + 237).clone(), rt::g_checked(n::G__podcast_words, "_podcast_words")?]), rt::g_checked(n::G__podcast_reply, "_podcast_reply")?, rt::add(rt::k(K + 1102), &rt::method(&rt::g_checked(n::G__PODCAST_NOT_THIS, "_PODCAST_NOT_THIS")?, "get", &[rt::g_checked(n::G__podcast_subject, "_podcast_subject")?, rt::k(K + 144).clone()], &[])?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    rt::gset(n::G_GAME_KINDS, rt::k(K + 1103).clone());
    rt::gset(n::G_GAME_ASKS, rt::k(K + 1104).clone());
    rt::gset(n::G_NOT_A_GAME_PICK, rt::k(K + 1105).clone());
    rt::gset(n::G_GAME_PICKS, rt::k(K + 1106).clone());
    rt::gset(n::G__not_a_crowd, rt::def(&SIG__not_a_crowd, vec![], self::_not_a_crowd));
    rt::gset(n::G__A_CROWD, rt::k(K + 1107).clone());
    rt::gset(n::G__CHILD_WORDS, rt::k(K + 1108).clone());
    rt::gset(n::G__a_child_in_the_chat, rt::def(&SIG__a_child_in_the_chat, vec![], self::_a_child_in_the_chat));
    rt::gset(n::G__the_game_pick, rt::def(&SIG__the_game_pick, vec![], self::_the_game_pick));
    rt::gset(n::G_NAMED_GAME_TITLES, rt::k(K + 1109).clone());
    rt::gset(n::G_GAME_JUDGED, rt::k(K + 1110).clone());
    rt::gset(n::G__PLATFORMS, rt::k(K + 1111).clone());
    rt::gset(n::G__BUYING_THE_MACHINE, rt::pattern(&rt::rem(rt::k(K + 1112), &rt::join(rt::k(K + 655 /* | */), { let mut l972: Vec<V> = Vec::new();
    for x973 in rt::iter(&rt::g_checked(n::G__PLATFORMS, "_PLATFORMS")?)? {
    let v_word = x973;
    l972.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l972 })?)?, &V::Int(0))?);
    rt::gset(n::G__MACHINE_SHAPES, rt::k(K + 1113).clone());
    rt::gset(n::G__a_hardware_decision, rt::def(&SIG__a_hardware_decision, vec![], self::_a_hardware_decision));
    rt::gset(n::G__a_game_pick_line, rt::def(&SIG__a_game_pick_line, vec![], self::_a_game_pick_line));
    rt::gset(n::G_GAME_SOLO_WORDS, rt::k(K + 1114).clone());
    rt::gset(n::G_GAME_SOLO_ASKS, rt::k(K + 1115).clone());
    rt::gset(n::G__the_solo_game, rt::def(&SIG__the_solo_game, vec![], self::_the_solo_game));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1116 /* game-picks */).clone(), V::tuple(vec![rt::g_checked(n::G_GAME_KINDS, "GAME_KINDS")?, rt::g_checked(n::G_GAME_ASKS, "GAME_ASKS")?]), rt::g(n::G__the_game_pick), rt::g_checked(n::G_NOT_A_GAME_PICK, "NOT_A_GAME_PICK")?, V::Int(2), rt::g_checked(n::G_GAME_ASKS, "GAME_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_game_pick_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1117 /* game-solo */).clone(), V::tuple(vec![rt::g_checked(n::G_GAME_SOLO_WORDS, "GAME_SOLO_WORDS")?, rt::g_checked(n::G_GAME_SOLO_ASKS, "GAME_SOLO_ASKS")?]), rt::g(n::G__the_solo_game), rt::g_checked(n::G_NOT_A_GAME_PICK, "NOT_A_GAME_PICK")?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1118 /* page-turner */).clone(), rt::k(K + 1119).clone(), rt::k(K + 1120).clone(), rt::k(K + 1121).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    init_4()?;
    init_5()?;
    init_6()?;
    init_7()?;
    init_8()?;
    init_9()?;
    init_10()?;
    Ok(())
}
