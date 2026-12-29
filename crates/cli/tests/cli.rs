//! The command line, from the outside. What the bot says is checked by `tools/parity.py`.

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

#[test]
fn the_chat_opens_with_the_art_and_what_it_is() {
    let out = chat("/exit\n", &[]);
    let after_art = out.split_once("\n\n").expect("a blank line under the art").1;
    assert!(after_art.starts_with("A chatbot written in plain Rust. No weights, no training, just rules.\n"));
    assert!(after_art.lines().nth(1).expect("a hint").contains("/reset"));
}

#[test]
fn a_first_message_is_shown_as_the_users_turn() {
    let out = chat("/exit\n", &[]);
    assert!(out.contains("\nuser: hello\nrustbot: "));
    assert_eq!(replies(&out), 1);
}

#[test]
fn commands_and_empty_lines_get_no_reply() {
    let out = chat("\n/help\n/RESET\n/quit\nhello\n", &[]);
    assert_eq!(replies(&out), 1);
    assert!(out.contains("Commands:\n") && out.contains("New conversation.\n") && !out.contains('\x1b'));
}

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
    assert_eq!(ran.out, "rustbot 0.1.0 (bot at commit 24cbc0439e07)\n");
    assert!(run(&["--help"], "").out.starts_with("usage: rustbot"));
    let ran = run(&["--nope"], "");
    assert_eq!(ran.code, Some(2));
    assert!(ran.err.contains("--nope") && ran.out.is_empty());
}
