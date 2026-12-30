//! The languages of this build, and which of them a line is in.
//!
//! Each language is a feature of this crate, so a build can have one of them or several. With only
//! one, every line goes to it.

use std::collections::HashSet;
use std::sync::LazyLock;

use rules::re;

#[cfg(not(any(
    feature = "ar",
    feature = "de",
    feature = "en",
    feature = "es",
    feature = "fr",
    feature = "ja",
    feature = "ko",
    feature = "ru",
    feature = "zh"
)))]
compile_error!("enable at least one language: --features ar, de, en, es, fr, ja, ko, ru, zh or several");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    En,
    Zh,
    Ja,
    Ko,
    Es,
    Fr,
    De,
    Ru,
    Ar,
}

pub struct Language {
    /// Its name on the command line.
    pub code: &'static str,
    pub lang: Lang,
    /// Where its rules are from.
    pub source: &'static str,
}

/// The languages of this build. The first answers what could be in any of them.
pub const LANGUAGES: &[Language] = &[
    #[cfg(feature = "en")]
    Language { code: "en", lang: Lang::En, source: "huggingface/pybot 24cbc0439e07" },
    #[cfg(feature = "zh")]
    Language { code: "zh", lang: Lang::Zh, source: "eust-w/pybot-cn f78c1af" },
    #[cfg(feature = "ja")]
    Language { code: "ja", lang: Lang::Ja, source: "written for rustbot" },
    #[cfg(feature = "ko")]
    Language { code: "ko", lang: Lang::Ko, source: "written for rustbot" },
    #[cfg(feature = "es")]
    Language { code: "es", lang: Lang::Es, source: "written for rustbot" },
    #[cfg(feature = "fr")]
    Language { code: "fr", lang: Lang::Fr, source: "written for rustbot" },
    #[cfg(feature = "de")]
    Language { code: "de", lang: Lang::De, source: "written for rustbot" },
    #[cfg(feature = "ru")]
    Language { code: "ru", lang: Lang::Ru, source: "written for rustbot" },
    #[cfg(feature = "ar")]
    Language { code: "ar", lang: Lang::Ar, source: "written for rustbot" },
];

fn built(lang: Lang) -> bool {
    LANGUAGES.iter().any(|l| l.lang == lang)
}

/// Short words that turn up in a chat in any language, and so follow the one being spoken.
const SHARED: [&str; 25] = [
    "ok", "okay", "hi", "hello", "hey", "bye", "byebye", "haha", "hahaha", "lol", "yes", "no", "wow", "emo", "thx", "thanks",
    "sorry", "cool", "nice", "good", "xswl", "yyds", "pybot", "rustbot", "omg",
];

const KANA: &str = r"\u3041-\u3096\u30a1-\u30fa\uff66-\uff9d";
const HAN: &str = r"\u3400-\u4dbf\u4e00-\u9fff";
/// Characters written so only in Japan.
const JAPANESE: &str =
    "々気駅働込円図沢桜広辺変読売対応発県鉄伝仮価検験済薬楽歩帰黒歳齢塩覚観関経軽継恵雑残実釈収従渋縄焼剰畳嬢銭繊戦捜総蔵続択単\
    団遅庁聴徳悩脳拝払仏満様訳両猟緑戻霊労録亜囲隠栄営駆圏権顕厳鉱砕剤歯児処奨乗浄譲粋斉摂巣臓帯滞滝鎮稲闘髪抜匂畑峠枠辻栃笹雫";
/// Characters and words of Chinese, simplified or not, that Japanese does not use.
const CHINESE: &str = "[这们么吗呢吧啊你您她哪啥怎还说话谁请问给过让为时间东车马鸟鱼龙书买卖见长门开关头发电脑红绿蓝岁几钱块饭很爱应该对错样难儿从边动习汉语词读听讲\
    题课师岛个进远气图丽乐实圆亿亲热烧现觉记认识谢诗谜嗎這們麼妳讓]|我的|我是|我叫|我在|我想|不是|是不是|多少(?!の)|好吃|好的|早上好|晚上好|晚安|再[见見]|天[气氣]|(?<![終完修満])了$";

/// The languages that share the Latin letters with English, each with common words, without their accents.
/// What is an English word too, such as `die`, `was` or `me`, is in the English list as well.
const LATIN: [(Lang, &str); 3] = [
    (Lang::Es, include_str!("../data/es.txt")),
    (Lang::Fr, include_str!("../data/fr.txt")),
    (Lang::De, include_str!("../data/de.txt")),
];
const ENGLISH: &str = include_str!("../data/en.txt");

/// The language a line is in. None when it could be any: a sum, an emoji, or, once a conversation is
/// under way, a word such as "ok". `spoken` is the language of the conversation so far.
pub fn detect(text: &str, spoken: Option<Lang>) -> Option<Lang> {
    if LANGUAGES.len() == 1 {
        return None;
    }
    let count = |class: &rules::re::Re| class.find_all(text).len();
    let (kana, han) = (count(re!("[%s]", KANA)), count(re!("[%s]", HAN)));
    let words: Vec<String> = re!("[A-Za-zÀ-ÖØ-öø-ÿŒœẞ]+").find_all(text).iter().map(|w| w.text().to_lowercase()).collect();
    // Without Japanese, kana says nothing, and what has characters is Chinese.
    let kana = if built(Lang::Ja) { kana } else { 0 };
    // Words of a script that only one of the languages is written in.
    let scripts = [
        (Lang::Ko, count(re!(r"[\u1100-\u11ff\u3130-\u318f\uac00-\ud7a3]+"))),
        (Lang::Ru, count(re!(r"[\u0400-\u04ff]+"))),
        (Lang::Ar, count(re!(r"[\u0620-\u0669\u066e-\u06d3\ufb50-\ufdff\ufe70-\ufefc]+"))),
    ];
    let script = scripts.into_iter().filter(|s| s.1 > 0 && built(s.0)).max_by_key(|s| s.1);
    let lang = match script {
        // A sentence with a foreign name in it is still in its own language: my name is Алёна.
        Some((_, n)) if words.len() >= 3 && words.len() > 2 * n => latin(text, &words, spoken).unwrap_or(Lang::En),
        Some((lang, n)) if n * 2 >= kana + han => lang,
        _ if kana + han > 0 && words.len() >= 3 && words.len() > kana + han => latin(text, &words, spoken).unwrap_or(Lang::En),
        _ if kana + han > 0 => asian(text, kana > 0, spoken),
        _ => {
            let shared = |w: &String| SHARED.contains(&w.as_str());
            let either = words.is_empty()
                || spoken.is_some() && words.iter().all(shared)
                || re!(r"[\d\s.+\-*/x()=?%^]+").full(text).is_some();
            if either {
                return None;
            }
            latin(text, &words, spoken)?
        }
    };
    built(lang).then_some(lang)
}

/// English, or one of the languages with the same letters if more of the words are its own. None when nothing
/// tells and the conversation is in one of those: a name, or "pizza".
fn latin(text: &str, words: &[String], spoken: Option<Lang>) -> Option<Lang> {
    static WORDS: LazyLock<Vec<(Lang, HashSet<&str>)>> = LazyLock::new(|| {
        LATIN.into_iter().filter(|l| built(l.0)).map(|(lang, words)| (lang, words.split_whitespace().collect())).collect()
    });
    static COMMON: LazyLock<HashSet<&str>> = LazyLock::new(|| ENGLISH.split_whitespace().collect());
    let plain: Vec<String> = words.iter().map(|w| w.chars().map(plain).collect()).collect();
    let count = |known: &HashSet<&str>| plain.iter().filter(|w| known.contains(w.as_str())).count();
    // Letters count once a line: an English line may well have a café or a jalapeño in it.
    let letters = |of: &str| words.iter().any(|w| w.contains(|c| of.contains(c)));
    let score = |lang: Lang, known: &HashSet<&str>| {
        let marks = match lang {
            // Of the two only Spanish writes `qué`.
            Lang::Es if text.contains(['¿', '¡']) || words.iter().any(|w| w == "qué") => 3,
            Lang::Es if letters("ñáíóú") => 2,
            Lang::Fr if letters("çœèêàùâîôûëï") => 2,
            Lang::De if letters("ßäöü") => 2,
            Lang::Es | Lang::Fr if letters("é") => 1,
            _ => 0,
        };
        // Without a word of the language's own, the letters may be those of a loan word.
        let own = plain.iter().any(|w| known.contains(w.as_str()) && !COMMON.contains(w.as_str()));
        count(known) + if marks == 2 && !own { 1 } else { marks }
    };
    let scores: Vec<(Lang, usize)> = WORDS.iter().map(|(lang, known)| (*lang, score(*lang, known))).collect();
    let best = scores.iter().map(|s| s.1).max().unwrap_or(0);
    // "Hi" is said before a line in any language, so against two words of another it counts for nothing.
    let greetings = plain.iter().filter(|w| ["hi", "hey", "hello", "ok", "okay"].contains(&w.as_str()));
    let greetings = greetings.filter(|w| COMMON.contains(w.as_str())).count();
    let english = count(&COMMON) - if best >= 2 { greetings } else { 0 };
    let is_spoken = |s: &&(Lang, usize)| spoken == Some(s.0);
    if best == 0 && english == 0 {
        return scores.iter().find(is_spoken).is_none().then_some(Lang::En);
    }
    let mut top = scores.iter().filter(|s| s.1 == best && best >= english);
    if let Some((lang, _)) = top.clone().find(is_spoken) {
        return Some(*lang);
    }
    match (top.next(), top.next()) {
        (Some((lang, _)), None) if best > english => Some(*lang),
        _ => Some(Lang::En),
    }
}

/// A letter without its accent.
fn plain(c: char) -> char {
    match c {
        'à'..='å' => 'a',
        'ç' => 'c',
        'è'..='ë' => 'e',
        'ì'..='ï' => 'i',
        'ñ' => 'n',
        'ò'..='ö' => 'o',
        'ù'..='ü' => 'u',
        c => c,
    }
}

/// Chinese or Japanese. 「日本」 could be either, so it follows the conversation, and else is Chinese.
fn asian(text: &str, kana: bool, spoken: Option<Lang>) -> Lang {
    if !built(Lang::Ja) || !built(Lang::Zh) {
        return if built(Lang::Ja) { Lang::Ja } else { Lang::Zh };
    }
    // A Chinese line may quote kana: 「ありがとう」是什么意思.
    if re!("%s", CHINESE).is_match(text) {
        Lang::Zh
    } else if kana || re!("[%s]", JAPANESE).is_match(text) || spoken == Some(Lang::Ja) {
        Lang::Ja
    } else {
        Lang::Zh
    }
}

#[cfg(all(test, feature = "en", feature = "zh"))]
mod tests {
    use super::Lang::*;
    use super::*;

    #[test]
    fn english_and_chinese() {
        let cases = [
            ("你好", None, Some(Zh)),
            ("hello", None, Some(En)),
            ("hello", Some(Zh), None),
            ("ok", Some(Zh), None),
            ("why do onions make you cry", Some(Zh), Some(En)),
            ("my name is 小明", None, Some(En)),
            ("apple是什么意思", None, Some(Zh)),
            ("3+5", None, None),
            ("", None, None),
            ("我用iPhone拍照", Some(Zh), Some(Zh)),
            ("I had a café au lait in Málaga", Some(Zh), Some(En)),
        ];
        for (line, spoken, lang) in cases {
            assert_eq!(detect(line, spoken), lang, "{line}");
        }
    }

    #[cfg(feature = "ja")]
    #[test]
    fn chinese_and_japanese_share_characters() {
        let cases = [
            ("こんにちは", None, Ja),
            ("ｺﾝﾆﾁﾊ", None, Ja),
            ("日本の首都はどこですか", Some(Zh), Ja),
            ("天気予報", None, Ja),
            ("天气预报", Some(Ja), Zh),
            ("你好嗎", Some(Ja), Zh),
            ("「ありがとう」是什么意思", Some(Ja), Zh),
            ("日本", None, Zh),
            ("日本", Some(En), Zh),
            ("日本", Some(Ja), Ja),
            ("四面楚歌", Some(Ja), Ja),
            ("給食終了", Some(Ja), Ja),
            ("iPhoneは高い", Some(En), Ja),
            ("my favourite food is すし", None, En),
        ];
        for (line, spoken, lang) in cases {
            assert_eq!(detect(line, spoken), Some(lang), "{line}");
        }
    }

    /// Every line the two engines know, as it would be said in a conversation in the other language.
    #[cfg(feature = "ja")]
    #[test]
    fn what_the_engines_know_is_told_apart() {
        let chinese = [
            include_str!("../../bot_cn/data/know_home.txt"),
            include_str!("../../bot_cn/data/know_life.txt"),
            include_str!("../../bot_cn/data/know_more.txt"),
            include_str!("../../bot_cn/data/know_world.txt"),
            include_str!("../../bot_cn/data/talk_main.txt"),
            include_str!("../../bot_cn/data/poems.txt"),
            include_str!("../../bot_cn_more/data/home.txt"),
            include_str!("../../bot_cn_more/data/food.txt"),
            include_str!("../../bot_cn_more/data/health.txt"),
            include_str!("../../bot_cn_more/data/work.txt"),
            include_str!("../../bot_cn_more/data/world.txt"),
            include_str!("../../bot_cn_more/data/talk.txt"),
            include_str!("../../bot_cn_more/data/more.txt"),
            include_str!("../../bot_cn_more/data/safety.txt"),
        ];
        let japanese = [include_str!("../../bot_ja/data/know.txt"), include_str!("../../bot_ja/data/talk.txt")];
        let said = |files: &[&'static str]| -> Vec<&'static str> {
            let lines = files
                .iter()
                .flat_map(|f| f.lines())
                .filter(|l| !l.starts_with("? "))
                .filter_map(|l| l.strip_prefix("T ").or(l.strip_prefix("= ")).or(l.split('|').nth(3)));
            lines.collect()
        };
        let wrong = |lines: &[&'static str], lang: Lang| -> Vec<&'static str> {
            let told = |l: &&&str| ![Some(lang), None, Some(En)].contains(&detect(l, None));
            lines.iter().filter(told).copied().collect()
        };
        assert_eq!(wrong(&said(&chinese), Zh), Vec::<&str>::new());
        // A title in characters alone, such as 富士山, could be Chinese; only a sentence has kana.
        let sentences: Vec<&str> = said(&japanese).into_iter().filter(|l| re!("[%s]", KANA).is_match(l)).collect();
        assert!(sentences.len() > 200);
        assert_eq!(wrong(&sentences, Ja), Vec::<&str>::new());
    }

    /// The scripts of their own, with foreign words among them.
    #[cfg(all(feature = "ko", feature = "ru", feature = "ar", feature = "ja"))]
    #[test]
    fn a_script_tells_the_language() {
        let cases = [
            ("안녕하세요", None, Ko),
            ("dog가 무슨 뜻이야?", Some(En), Ko),
            ("привет", Some(Zh), Ru),
            ("что значит I love you", Some(En), Ru),
            ("مرحبا", Some(Ja), Ar),
            ("٢٥ + ١٧", None, Ar),
            ("ما معنى dog؟", Some(En), Ar),
            ("my name is Алёна", None, En),
            ("what does 안녕 mean", Some(Ko), En),
            ("한자 學校", Some(Zh), Ko),
            ("韩语里안녕是什么意思", Some(Ko), Zh),
        ];
        for (line, spoken, lang) in cases {
            assert_eq!(detect(line, spoken), Some(lang), "{line}");
        }
    }

    #[cfg(all(feature = "es", feature = "fr", feature = "de"))]
    #[test]
    fn languages_with_the_same_letters_are_told_by_their_words() {
        let cases = [
            ("¿Cómo estás?", Some(Zh), Some(Es)),
            ("como estas", None, Some(Es)),
            ("comment ça va", None, Some(Fr)),
            ("comment vas tu", Some(En), Some(Fr)),
            ("wie geht es dir", None, Some(De)),
            ("was ist das", Some(En), Some(De)),
            ("tengo 31 años", None, Some(Es)),
            ("j'ai 31 ans", None, Some(Fr)),
            ("ich bin 31", None, Some(De)),
            ("hi, ich bin der Jonas", None, Some(De)),
            ("hi, me llamo Ana", None, Some(Es)),
            ("ok, me too", None, Some(En)),
            // English, with words that are not.
            ("what is déjà vu", None, Some(En)),
            ("I ordered a crème brûlée", None, Some(En)),
            ("jalapeño chicken recipe", None, Some(En)),
            ("who was Müller", None, Some(En)),
            ("how do you say gracias in french", Some(Es), Some(En)),
            ("crushing chest pain", None, Some(En)),
            ("a car hit me", Some(En), Some(En)),
            ("die hard", None, Some(En)),
            ("no", None, Some(En)),
            // What could be any stays with the language being spoken.
            ("pizza", Some(De), None),
            ("Sevilla", Some(Es), None),
            ("ok", Some(Fr), None),
            ("José", Some(Es), Some(Es)),
            ("José", Some(Fr), Some(Fr)),
            ("non", Some(Fr), Some(Fr)),
            ("no", Some(Es), None),
            ("es", Some(Es), Some(Es)),
            ("es", Some(De), Some(De)),
            // And English is found again.
            ("tell me a joke", Some(Es), Some(En)),
            ("what is the weather like", Some(De), Some(En)),
        ];
        for (line, spoken, lang) in cases {
            assert_eq!(detect(line, spoken), lang, "{line} after {spoken:?}");
        }
    }

    /// The titles of what the engines know. A cry for help has to reach the right one.
    #[cfg(all(feature = "ko", feature = "es", feature = "fr", feature = "de", feature = "ru", feature = "ar"))]
    #[test]
    fn what_the_other_engines_know_is_told_apart() {
        macro_rules! files {
            ($($lang:ident $code:literal),*) => {
                [$((
                    $lang,
                    include_str!(concat!("../../bot_intl/data/", $code, "/safety.txt")),
                    include_str!(concat!("../../bot_intl/data/", $code, "/know.txt")),
                )),*]
            };
        }
        for (lang, safety, know) in files![Ko "ko", Es "es", Fr "fr", De "de", Ru "ru", Ar "ar"] {
            let titles = |file: &'static str| file.lines().filter_map(|l| l.strip_prefix("T "));
            for title in titles(safety) {
                assert_eq!(detect(title, None), Some(lang), "{title}");
            }
            let (all, wrong) = (titles(know).count(), titles(know).filter(|t| detect(t, None) != Some(lang)).collect::<Vec<_>>());
            // A name may be in any language: Napoléon.
            assert!(all > 30 && wrong.len() <= 1, "{lang:?}: {wrong:?}");
            assert!(titles(know).all(|t| [Some(lang), None].contains(&detect(t, Some(lang))) || !wrong.contains(&t)));
        }
    }

    /// A word that is in the list of another language and an everyday one of English is in both.
    #[test]
    fn the_lists_are_plain() {
        for (_, words) in LATIN.iter().chain([&(En, ENGLISH)]) {
            let listed: Vec<&str> = words.split_whitespace().collect();
            assert!(listed.is_sorted_by(|a, b| a < b), "in order, each once");
            assert!(listed.iter().all(|w| w.bytes().all(|b| b.is_ascii_lowercase())));
        }
    }
}
