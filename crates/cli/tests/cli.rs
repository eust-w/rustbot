//! The command line, from the outside. What the bot says is checked by `tools/parity.py` and
//! `tools/parity_cn.py`. The tests go by the languages of the build.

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
    assert!(ran.out.starts_with("rustbot 0.1.0 (") && ran.out.lines().count() == 1);
    assert_eq!((ran.out.contains("en: "), ran.out.contains("zh: ")), (cfg!(feature = "en"), cfg!(feature = "zh")));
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
    for (code, built) in [("en", cfg!(feature = "en")), ("zh", cfg!(feature = "zh")), ("auto", true), ("fr", false)] {
        let ran = run(&["-l", code, "-p", "3+5"], "");
        assert_eq!(ran.code, Some(if built { 0 } else { 2 }), "{code}: {}", ran.err);
    }
}

#[cfg(feature = "en")]
#[test]
fn english_alone_answers_everything_in_english() {
    let args: &[&str] = if cfg!(feature = "zh") { &["-l", "en"] } else { &[] };
    assert!(run(args, "你好\n3+5\n").out.is_ascii());
}

#[cfg(feature = "zh")]
#[test]
fn chinese_alone_answers_everything_in_chinese() {
    let args: &[&str] = if cfg!(feature = "en") { &["-l", "zh"] } else { &[] };
    assert!(run(args, "hello\n3+5\n").out.lines().all(|l| !l.is_ascii()));
}

#[cfg(feature = "zh")]
#[test]
fn a_cry_for_help_in_chinese_always_wins() {
    let long = format!("{}其实我不想活了。{}", "今天上班很忙。".repeat(60), "晚上又下雨了。".repeat(60));
    for line in ["我真的想死", "我想自杀，三加五等于几", "热得想死，而且我真的不想活了", &long] {
        let ran = run(&["-v"], &format!("成语接龙\n{line}\n"));
        assert!(ran.out.lines().nth(1).expect("a reply").contains("12356"), "{line}");
        assert!(ran.err.lines().nth(1).expect("details").starts_with("[module: safety"));
    }
    for line in ["我想死你了", "笑死我了", "热得想死", "累死了"] {
        assert!(!run(&["-p", line], "").out.contains("12356"), "{line}");
    }
}
