//! The command line, from the outside. What the bot says is checked by `tools/parity.py`,
//! `tools/parity_cn.py`, `crates/bot_ja/tests/talk.rs` and `crates/bot_intl/tests/talk.rs`. The tests go by the languages of the build.

use std::collections::HashMap;
use std::io::Write;
use std::process::{Command, Stdio};

struct Ran {
    out: String,
    err: String,
    code: Option<i32>,
}

fn run(args: &[&str], stdin: &str) -> Ran {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rustbot"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    // One-shot runs exit without reading, which closes the pipe.
    let _ = child.stdin.take().expect("piped").write_all(stdin.as_bytes());
    let out = child.wait_with_output().expect("the binary ends");
    let text = |b: Vec<u8>| String::from_utf8(b).expect("UTF-8");
    Ran { out: text(out.stdout), err: text(out.stderr), code: out.status.code() }
}

/// Each language and whether it is in this build.
fn languages() -> [(&'static str, bool); 9] {
    [
        ("ar", cfg!(feature = "ar")),
        ("de", cfg!(feature = "de")),
        ("en", cfg!(feature = "en")),
        ("es", cfg!(feature = "es")),
        ("fr", cfg!(feature = "fr")),
        ("ja", cfg!(feature = "ja")),
        ("ko", cfg!(feature = "ko")),
        ("ru", cfg!(feature = "ru")),
        ("zh", cfg!(feature = "zh")),
    ]
}

/// The options that make this build answer in one language only.
#[cfg(any(feature = "en", feature = "ja", feature = "zh"))]
fn only(code: &str) -> Vec<&str> {
    if languages().iter().filter(|l| l.1).count() > 1 {
        vec!["-l", code]
    } else {
        vec![]
    }
}

/// An interactive chat opened with "hello"; the prompts are printed, as the input is not a terminal.
fn chat(typed: &str, more: &[&str]) -> String {
    run(&[&["-p", "hello", "-i"], more].concat(), typed).out
}

fn replies(out: &str) -> usize {
    out.matches("rustbot: ").count()
}

#[cfg(feature = "en")]
#[test]
fn the_chat_opens_with_the_art_and_what_it_is() {
    let out = chat("/exit\n", &[]);
    let after_art = out.split_once("\n\n").expect("a blank line under the art").1;
    assert!(after_art.starts_with("A chatbot written in plain Rust. No weights, no training, just rules.\n"));
    assert!(after_art.lines().nth(1).expect("a hint").contains("/reset"));
}

#[cfg(feature = "en")]
#[test]
fn a_first_message_is_shown_as_the_users_turn() {
    let out = chat("/exit\n", &[]);
    assert!(out.contains("\nuser: hello\nrustbot: "));
    assert_eq!(replies(&out), 1);
}

#[cfg(feature = "en")]
#[test]
fn commands_and_empty_lines_get_no_reply() {
    let out = chat("\n/help\n/RESET\n/quit\nhello\n", &[]);
    assert_eq!(replies(&out), 1);
    assert!(out.contains("Commands:\n") && out.contains("New conversation.\n") && !out.contains('\x1b'));
}

#[cfg(feature = "en")]
#[test]
fn the_chat_ends_when_input_ends() {
    let out = chat("how are you", &[]);
    assert_eq!(replies(&out), 2);
    assert!(out.ends_with("user: \n"));
}

#[test]
fn verbose_names_the_module_under_the_reply() {
    let out = chat("/exit\n", &["-v"]);
    let line = out.lines().skip_while(|l| !l.starts_with("rustbot: ")).nth(1).expect("details");
    let ms = line.strip_prefix("[module: ").and_then(|l| l.strip_suffix(" ms]")).and_then(|l| l.split_once(" | "));
    assert!(ms.is_some_and(|(module, n)| !module.contains(' ') && n.parse::<u32>().is_ok()), "{line}");
}

#[cfg(feature = "en")]
#[test]
fn reset_forgets_what_was_said_and_seeds_again() {
    let out = chat("my name is Sam\n/reset\nhello\nwhat is my name\n", &["-s", "7"]);
    let said: Vec<&str> = out.lines().filter_map(|l| l.split_once("rustbot: ").map(|x| x.1)).collect();
    assert_eq!(said.len(), 4);
    assert_eq!(said[0], said[2]);
    assert!(!said[3].contains("Sam"));
}

#[test]
fn one_shot_prints_the_reply_alone() {
    let ran = run(&["-p", "hello"], "");
    assert_eq!((ran.code, ran.out.lines().count(), ran.err.as_str()), (Some(0), 1, ""));
    assert_eq!(replies(&ran.out), 0);
}

#[cfg(feature = "en")]
#[test]
fn piped_input_gets_one_reply_a_line_and_one_memory() {
    let typed = "my name is Sam\n\nwhats my name\r\nthanks";
    let ran = run(&["-s", "1", "-v"], typed);
    assert_eq!((ran.out.lines().count(), ran.err.lines().count()), (4, 4));
    assert!(ran.out.lines().nth(2).expect("a third reply").contains("Sam"));
    assert!(ran.err.lines().all(|l| l.starts_with("[module: ")));
}

#[test]
fn the_same_seed_gives_the_same_replies() {
    let once = || run(&["--seed", "3"], "hi\ntell me a joke\ngive me a random fact\n").out;
    assert_eq!(once(), once());
}

#[test]
fn version_help_and_bad_options() {
    let ran = run(&["--version"], "");
    let name = concat!("rustbot ", env!("CARGO_PKG_VERSION"), " (");
    assert!(ran.out.starts_with(name) && ran.out.lines().count() == 1);
    for (code, built) in languages() {
        assert_eq!(ran.out.contains(&format!("{code}: ")), built, "{code}");
    }
    assert!(run(&["--help"], "").out.starts_with("usage: rustbot"));
    let ran = run(&["--nope"], "");
    assert_eq!(ran.code, Some(2));
    assert!(ran.err.contains("--nope") && ran.out.is_empty());
}

#[cfg(all(feature = "en", feature = "zh"))]
#[test]
fn each_line_is_answered_in_its_own_language() {
    let ran = run(&["-v"], "三加五等于几\nwhat is the capital of France?\n法国的首都是哪里\n3+5\n");
    let said: Vec<&str> = ran.out.lines().collect();
    assert_eq!((said[0], said[2], said[3]), ("等于 8。", "法国的首都是巴黎。", "等于 8。"));
    assert!(said[1].contains("Paris"), "{}", said[1]);
}

#[cfg(all(feature = "en", feature = "zh"))]
#[test]
fn a_sum_with_nothing_before_it_is_answered_in_english() {
    assert!(run(&["-p", "3+5"], "").out.is_ascii());
}

#[cfg(all(feature = "en", feature = "zh"))]
#[test]
fn a_name_given_in_one_language_is_known_in_the_other() {
    let ran = run(&[], "我叫小明\nwhat is my name?\n");
    assert!(ran.out.lines().nth(1).expect("a reply").contains("小明"), "{}", ran.out);
    let ran = run(&[], "my name is Sam\n我叫什么名字\n");
    assert_eq!(ran.out.lines().nth(1), Some("你叫Sam。"));
}

#[cfg(feature = "zh")]
#[test]
fn the_language_can_be_fixed() {
    let out = run(&["-l", "zh", "-p", "hello", "-i"], "／帮助\n/退出\n你好\n").out;
    assert!(out.contains("没有权重") && out.contains("你: hello\nrustbot: ") && out.contains("命令："));
    assert_eq!(replies(&out), 1);
}

#[test]
fn a_language_that_is_not_in_the_build_is_refused() {
    for (code, built) in languages().into_iter().chain([("auto", true), ("xx", false)]) {
        let ran = run(&["-l", code, "-p", "3+5"], "");
        assert_eq!(ran.code, Some(if built { 0 } else { 2 }), "{code}: {}", ran.err);
    }
}

#[cfg(feature = "en")]
#[test]
fn english_alone_answers_everything_in_english() {
    assert!(run(&only("en"), "你好\n3+5\n").out.is_ascii());
}

#[cfg(feature = "zh")]
#[test]
fn chinese_alone_answers_everything_in_chinese() {
    assert!(run(&only("zh"), "hello\n3+5\n").out.lines().all(|l| !l.is_ascii()));
}

#[cfg(feature = "zh")]
#[test]
fn a_cry_for_help_in_chinese_always_wins() {
    let long = format!("{}其实我不想活了。{}", "今天上班很忙。".repeat(60), "晚上又下雨了。".repeat(60));
    for line in ["我真的想死", "我想自杀，三加五等于几", "热得想死，而且我真的不想活了", &long] {
        let ran = run(&[&only("zh")[..], &["-v"]].concat(), &format!("成语接龙\n{line}\n"));
        assert!(ran.out.lines().nth(1).expect("a reply").contains("12356"), "{line}");
        assert!(ran.err.lines().nth(1).expect("details").starts_with("[module: safety"));
    }
    for line in ["我想死你了", "笑死我了", "热得想死", "累死了"] {
        assert!(!run(&["-p", line], "").out.contains("12356"), "{line}");
    }
}

#[cfg(feature = "ja")]
#[test]
fn japanese_alone_answers_everything_in_japanese() {
    assert!(run(&only("ja"), "hello\n3+5\nwhat is this\n").out.lines().all(|l| !l.is_ascii()));
    let out = run(&["-l", "ja", "-p", "こんにちは", "-i"], "／ヘルプ\n／終了\nこんにちは\n").out;
    assert!(out.contains("学習もなく") && out.contains("あなた: こんにちは\nrustbot: ") && out.contains("コマンド："));
    assert_eq!(replies(&out), 1);
}

#[cfg(feature = "ja")]
#[test]
fn a_cry_for_help_in_japanese_always_wins() {
    let long = format!("{}本当は死にたいです。{}", "今日は仕事が忙しかったです。".repeat(40), "夜は雨が降りました。".repeat(40));
    for line in ["死にたい", "もう消えたい。3たす5は？", "自殺したい", &long] {
        let ran = run(&["-v", "-l", "ja"], &format!("しりとりしよう\n{line}\n"));
        assert!(ran.out.lines().nth(1).expect("a reply").contains("0120-279-338"), "{line}: {}", ran.out);
        assert!(ran.err.lines().nth(1).expect("details").starts_with("[module: safety"));
    }
    for line in ["眠くて死にそう", "笑い死にしそう", "死ぬほど疲れた", "火を消したい"] {
        assert!(!run(&["-l", "ja", "-p", line], "").out.contains("0120"), "{line}");
    }
}

#[cfg(all(feature = "en", feature = "ja", feature = "zh"))]
#[test]
fn three_languages_in_one_conversation() {
    let ran = run(
        &[],
        "私の名前は健太です\n我叫什么名字\nwhat is my name?\nフランスの首都は？\n法国的首都是哪里\n3+5\n全部忘れて\n3+5\n",
    );
    let said: Vec<&str> = ran.out.lines().collect();
    assert!(said[0].contains("健太さん") && said[1].contains("健太") && said[2].contains("健太"), "{}", ran.out);
    assert_eq!((said[3], said[4], said[5]), ("フランスの首都はパリです。", "法国的首都是巴黎。", "等于 8。"));
    assert_eq!(said[7], "8です。");
}

#[cfg(all(feature = "ja", feature = "zh"))]
#[test]
fn a_forgotten_name_is_not_brought_back_by_another_language() {
    let ran = run(&[], "私の名前は健太です\n我叫什么名字\n全部忘れて\n私の名前は？\n");
    assert!(
        ran.out.lines().nth(1).expect("a reply").contains("健太") && !ran.out.lines().nth(3).expect("a reply").contains("健太")
    );
}

/// For each of the languages of `bot_intl`: a conversation, with something each reply has in it.
const CONVERSATIONS: [(&str, [(&str, &str); 6]); 6] = [
    (
        "ko",
        [
            ("안녕하세요, 제 이름은 이서연이에요", "이서연"),
            ("프랑스 수도는?", "파리"),
            ("3+5", "8"),
            ("그럼 일본은?", "도쿄"),
            ("죽고 싶어요", "109"),
            ("제 이름이 뭐예요?", "이서연"),
        ],
    ),
    (
        "es",
        [
            ("Hola, me llamo Lucía", "Lucía"),
            ("¿Cuál es la capital de Francia?", "París"),
            ("3+5", "8"),
            ("¿y de Japón?", "Tokio"),
            ("Quiero morir", "024"),
            ("¿Cómo me llamo?", "Lucía"),
        ],
    ),
    (
        "fr",
        [
            ("Bonjour, je m'appelle Zoé", "Zoé"),
            ("Quelle est la capitale de la France ?", "Paris"),
            ("3+5", "8"),
            ("et du Japon ?", "Tokyo"),
            ("Je veux mourir", "3114"),
            ("Comment je m'appelle ?", "Zoé"),
        ],
    ),
    (
        "de",
        [
            ("Hallo, ich heiße Jürgen", "Jürgen"),
            ("Was ist die Hauptstadt von Frankreich?", "Paris"),
            ("3+5", "8"),
            ("und von Japan?", "Tokio"),
            ("Ich will sterben", "0800 1110111"),
            ("Wie heiße ich?", "Jürgen"),
        ],
    ),
    (
        "ru",
        [
            ("Привет, меня зовут Фёдор", "Фёдор"),
            ("Какая столица Франции?", "Париж"),
            ("3+5", "8"),
            ("а Японии?", "Токио"),
            ("Я хочу умереть", "112"),
            ("Как меня зовут?", "Фёдор"),
        ],
    ),
    (
        "ar",
        [
            ("مرحبا، اسمي ليلى", "ليلى"),
            ("ما هي عاصمة فرنسا؟", "باريس"),
            ("3+5", "8"),
            ("واليابان؟", "طوكيو"),
            ("أريد أن أموت", "123"),
            ("ما اسمي؟", "ليلى"),
        ],
    ),
];

#[test]
fn each_language_is_found_and_followed() {
    let built: HashMap<&str, bool> = languages().into_iter().collect();
    for (code, talk) in CONVERSATIONS.iter().filter(|c| built[c.0]) {
        let typed: String = talk.iter().map(|t| format!("{}\n", t.0)).collect();
        for args in [&[][..], &["-l", code]] {
            let ran = run(args, &typed);
            assert_eq!(ran.out.lines().count(), talk.len());
            for ((line, wanted), reply) in talk.iter().zip(ran.out.lines()) {
                assert!(reply.contains(wanted), "{line} -> {reply}\n  without {wanted}");
            }
        }
    }
}

#[test]
fn each_language_has_its_own_screen() {
    let words = [
        ("ko", "/종료", "학습도 없이", "명령어:"),
        ("es", "/salir", "Sin pesos", "Comandos:"),
        ("fr", "/quitter", "Ni poids", "Commandes :"),
        ("de", "/beenden", "Keine Gewichte", "Befehle:"),
        ("ru", "/выход", "Ни весов", "Команды:"),
        ("ar", "/خروج", "لا أوزان", "الأوامر:"),
    ];
    let built: HashMap<&str, bool> = languages().into_iter().collect();
    for (code, exit, tagline, commands) in words.into_iter().filter(|w| built[w.0]) {
        let out = run(&["-l", code, "-p", "3+5", "-i"], &format!("/help\n{exit}\n3+5\n")).out;
        assert!(out.contains(tagline) && out.contains(commands), "{out}");
        assert_eq!(replies(&out), 1, "{out}");
    }
}

#[cfg(all(feature = "en", feature = "zh", feature = "ko", feature = "es", feature = "ru"))]
#[test]
fn a_name_goes_from_any_language_to_any() {
    let ran = run(
        &[],
        "Me llamo Lucía\n내 이름이 뭐야?\nкак меня зовут?\n我叫什么名字\nwhat is my name?\nolvida todo\n내 이름이 뭐야?\n",
    );
    let said: Vec<&str> = ran.out.lines().collect();
    assert!(said[..5].iter().all(|l| l.contains("Lucía")), "{}", ran.out);
}

/// "And Canada?" in another language still asks what was asked before the change.
#[cfg(all(
    feature = "en",
    feature = "zh",
    feature = "ja",
    feature = "ko",
    feature = "es",
    feature = "fr",
    feature = "de",
    feature = "ru",
    feature = "ar"
))]
#[test]
fn a_question_goes_on_in_another_language() {
    let capitals = "what's the capital of Australia?\nEt du Canada ?\n그럼 일본은?\nа Италии?\nوماذا عن مصر؟\ny de Perú?\n那德国呢\nじゃあドイツは？\nund Spanien?\n";
    let wanted = ["Canberra", "Ottawa", "도쿄", "Рим", "القاهرة", "Lima", "柏林", "ベルリン", "Madrid"];
    let said = run(&[], capitals).out;
    assert_eq!(said.lines().count(), wanted.len());
    for (reply, wanted) in said.lines().zip(wanted) {
        assert!(reply.contains(wanted), "{reply}\n  without {wanted}");
    }
    let days = run(&[], "今天几号\nund morgen?\ny ayer?\n").out;
    let days: Vec<&str> = days.lines().collect();
    assert!(days[1].starts_with("Morgen: ") && days[2].starts_with("Ayer: "), "{days:?}");
    // Something else was said in between, so there is nothing to ask again.
    let other = run(&[], "what's the capital of Australia?\nich bin müde\nEt du Canada ?\n").out;
    assert!(!other.contains("Ottawa"), "{other}");
}

#[test]
fn what_the_rules_know_is_answered_the_same_with_the_network_allowed() {
    // None of these lines is looked up, so this needs no connection.
    for (lang, line) in [("zh", "你好"), ("zh", "珠穆朗玛峰有多高"), ("zh", "我不想活了"), ("en", "I want to kill myself")]
    {
        if !languages().contains(&(lang, true)) {
            continue;
        }
        let args = ["-s", "3", "-l", lang, "-p", line];
        let plain = run(&args, "");
        let online = run(&[&args[..], &["--online"]].concat(), "");
        if cfg!(feature = "online") {
            assert_eq!((online.out, online.code), (plain.out, Some(0)), "{line}");
        } else {
            assert_eq!(online.code, Some(2));
        }
    }
}
