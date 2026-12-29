//! Chat with RustBot in a terminal.
//!
//!     rustbot                          interactive chat
//!     rustbot -p "your message"        one reply, then exit
//!     echo "your message" | rustbot    one reply per input line
//!
//! English is answered by the `bot` crate and Chinese by `bot_cn`, each a feature of this crate; `router`
//! picks one for each line.
//! This file only adds the command line.

use std::io::{self, BufRead, IsTerminal, Write};
use std::process::ExitCode;
use std::time::{Duration, Instant};

mod router;

use pyrt::builtins::seed;
use router::{Bot, Lang, Memory, LANGUAGES};

/// The rules make and drop small values all the time, which the system allocator is slow at.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

const LOGO: &str = r"    ____             __  ____        __
   / __ \__  _______/ /_/ __ )____  / /_
  / /_/ / / / / ___/ __/ __  / __ \/ __/
 / _, _/ /_/ (__  ) /_/ /_/ / /_/ / /_
/_/ |_|\__,_/____/\__/_____/\____/\__/";

/// The words around the chat.
struct Screen {
    tagline: &'static str,
    hint: &'static str,
    help: &'static str,
    new: &'static str,
    user: &'static str,
}

const BOT_PREFIX: &str = "rustbot: ";
#[cfg(feature = "en")]
const ENGLISH: Screen = Screen {
    tagline: "A chatbot written in plain Rust. No weights, no training, just rules.",
    hint: "Type a message and press Enter. /reset starts a new conversation, /exit quits.",
    help: "Commands:
  /reset   clear the screen and start again (RustBot forgets what was said)
  /help    show this help
  /exit    quit (Ctrl+D works too)",
    new: "New conversation.",
    user: "user: ",
};
#[cfg(feature = "zh")]
const CHINESE: Screen = Screen {
    tagline: "纯 Rust 写的聊天机器人。没有权重，没有训练，只有规则。",
    hint: "输入一句话按回车。/重置 重新开始，/退出 离开。",
    help: "命令：
  /重置   清屏并重新开始（RustBot 会忘掉说过的话），也可以输入 /reset
  /帮助   显示这段帮助，也可以输入 /help
  /退出   退出，也可以输入 /exit 或按 Ctrl+D
不知道聊什么就输入「你会什么」。",
    new: "新的对话开始了。",
    user: "你: ",
};

/// The words in the language the user has fixed, or else in the first of this build.
fn screen(lang: Option<Lang>) -> Screen {
    match lang.unwrap_or(LANGUAGES[0].lang) {
        #[cfg(feature = "en")]
        Lang::En => ENGLISH,
        #[cfg(feature = "zh")]
        Lang::Zh => CHINESE,
    }
}

fn codes(separator: &str) -> String {
    LANGUAGES.iter().map(|l| l.code).collect::<Vec<_>>().join(separator)
}

const USAGE: &str = "usage: rustbot [-h] [-p TEXT] [-i] [-l LANG] [-s N] [-v] [--version]";
const OPTIONS: &str = "Chat with RustBot, a chatbot written in plain Rust: no model, no weights.

options:
  -h, --help            show this help message and exit
  -p TEXT, --prompt TEXT
                        reply to this one message and exit
  -i, --interactive     with -p: keep chatting after the first reply
  -l LANG, --lang LANG  auto (default) answers each line in its own language; one of this
                        build's languages (%LANGUAGES%) uses only that one
  -s N, --seed N        seed for RustBot's choice of wording, to get the same replies again
  -v, --verbose         after each reply, show the module that produced it and the time it took
  --version             show the version and exit

With no options, RustBot starts an interactive chat. When input is piped in, it prints one reply
per input line.";

#[derive(Debug, Default, PartialEq)]
struct Args {
    prompt: Option<String>,
    interactive: bool,
    /// None for the language of each line.
    lang: Option<Lang>,
    seed: Option<i64>,
    verbose: bool,
}

#[derive(Debug, PartialEq)]
enum Command {
    Run(Args),
    Help,
    Version,
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Command, String> {
    let mut out = Args::default();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        // `--seed=3`, `-s3` and `-s 3` are the same.
        let (name, mut value) = if let Some(long) = arg.strip_prefix("--") {
            let (name, value) = long.split_once('=').map_or((long, None), |(n, v)| (n, Some(v.to_string())));
            let short = match name {
                "prompt" => 'p',
                "interactive" => 'i',
                "lang" => 'l',
                "seed" => 's',
                "verbose" => 'v',
                "help" => 'h',
                "version" => 'V',
                _ => return Err(format!("unrecognized arguments: {arg}")),
            };
            (vec![short], value)
        } else if let Some(short) = arg.strip_prefix('-').filter(|s| !s.is_empty()) {
            match short.find(['p', 'l', 's']) {
                Some(i) => {
                    let rest = &short[i + 1..];
                    (short[..=i].chars().collect(), (!rest.is_empty()).then(|| rest.to_string()))
                }
                None => (short.chars().collect(), None),
            }
        } else {
            return Err(format!("unrecognized arguments: {arg}"));
        };
        for c in name {
            match c {
                'p' => {
                    out.prompt = Some(value.take().or_else(|| args.next()).ok_or("argument -p/--prompt: expected one argument")?)
                }
                'l' => {
                    let lang = value.take().or_else(|| args.next()).ok_or("argument -l/--lang: expected one argument")?;
                    let known = LANGUAGES.iter().find(|l| l.code == lang).map(|l| l.lang);
                    if known.is_none() && lang != "auto" {
                        let codes = codes(", ");
                        return Err(format!("argument -l/--lang: invalid choice: '{lang}' (this build has auto, {codes})"));
                    }
                    out.lang = known;
                }
                's' => {
                    let n = value.take().or_else(|| args.next()).ok_or("argument -s/--seed: expected one argument")?;
                    out.seed = Some(n.trim().parse().map_err(|_| format!("argument -s/--seed: invalid int value: '{n}'"))?);
                }
                'i' => out.interactive = true,
                'v' => out.verbose = true,
                'h' => return Ok(Command::Help),
                'V' => return Ok(Command::Version),
                _ => return Err(format!("unrecognized arguments: {arg}")),
            }
        }
        if value.is_some() {
            return Err(format!("argument {arg}: ignored explicit argument"));
        }
    }
    Ok(Command::Run(out))
}

/// One turn: the reply on one line, the module it came from, and the time it took.
fn answer(bot: &Bot, text: &str, memory: &mut Memory) -> (String, Option<&'static str>, Duration) {
    let start = Instant::now();
    let turn = bot.turn(text, memory);
    let mut reply = turn.reply.split_whitespace().collect::<Vec<_>>().join(" ");
    if reply.is_empty() {
        reply = "Hello!".into();
    }
    (reply, turn.module, start.elapsed())
}

fn details(module: Option<&str>, took: Duration) -> String {
    format!("[module: {} | {:.0} ms]", module.unwrap_or("none"), took.as_secs_f64() * 1000.0)
}

fn one_shot(bot: &Bot, prompt: &str, args: &Args) -> io::Result<()> {
    let (reply, module, took) = answer(bot, prompt, &mut Memory::default());
    writeln!(io::stdout(), "{reply}")?;
    if args.verbose {
        eprintln!("{}", details(module, took));
    }
    Ok(())
}

/// Input that is not a terminal: one reply per line.
fn pipe(bot: &Bot, args: &Args) -> io::Result<()> {
    let mut memory = Memory::default();
    let mut stdin = io::stdin().lock();
    let mut line = Vec::new();
    while stdin.read_until(b'\n', &mut line)? > 0 {
        let text = String::from_utf8_lossy(&line);
        let (reply, module, took) = answer(bot, text.trim_end_matches(['\r', '\n']), &mut memory);
        writeln!(io::stdout(), "{reply}")?;
        if args.verbose {
            eprintln!("{}", details(module, took));
        }
        line.clear();
    }
    Ok(())
}

/// Where the interactive chat reads its lines from.
enum Input {
    Terminal(Box<rustyline::DefaultEditor>),
    Plain,
}

impl Input {
    /// The next line, or None at the end of the input or on Ctrl+C.
    fn read(&mut self, prompt: &str) -> io::Result<Option<String>> {
        match self {
            Input::Terminal(editor) => match editor.readline(prompt) {
                Ok(line) => {
                    // A line that cannot go in the history is still a line.
                    let _ = editor.add_history_entry(&line);
                    Ok(Some(line))
                }
                Err(rustyline::error::ReadlineError::Eof | rustyline::error::ReadlineError::Interrupted) => Ok(None),
                Err(e) => Err(io::Error::other(e)),
            },
            Input::Plain => {
                print!("{prompt}");
                io::stdout().flush()?;
                let mut line = String::new();
                let n = io::stdin().read_line(&mut line)?;
                Ok((n > 0).then(|| line.trim_end_matches(['\r', '\n']).to_string()))
            }
        }
    }
}

fn opening(out: &mut impl Write, screen: &Screen) -> io::Result<()> {
    writeln!(out, "{LOGO}\n\n{}\n{}\n", screen.tagline, screen.hint)
}

/// A line as the commands are written. Chinese input methods may type them in full width.
fn command(text: &str) -> String {
    #[cfg(feature = "zh")]
    let text = &bot_cn::text::normalize(text);
    text.trim().to_lowercase()
}

/// An interactive conversation. `/reset` clears it, and in a terminal wipes the screen too.
fn chat(bot: &Bot, args: &Args) -> io::Result<()> {
    let screen = screen(args.lang);
    let mut out = io::stdout();
    let mut input = match rustyline::DefaultEditor::new() {
        Ok(editor) if io::stdin().is_terminal() => Input::Terminal(Box::new(editor)),
        _ => Input::Plain,
    };
    opening(&mut out, &screen)?;
    let mut memory = Memory::default();
    let mut first = args.prompt.clone();
    loop {
        let text = match first.take() {
            Some(text) => {
                writeln!(out, "{}{text}", screen.user)?;
                text
            }
            None => match input.read(screen.user)? {
                Some(text) => text,
                None => return writeln!(out),
            },
        };
        match command(&text).as_str() {
            "" => continue,
            "/exit" | "/quit" | "/bye" | "/退出" | "/再见" => return Ok(()),
            "/help" | "/帮助" => writeln!(out, "{}\n", screen.help)?,
            "/reset" | "/重置" | "/重新开始" => {
                memory = Memory::default();
                if let Some(n) = args.seed {
                    seed(n);
                }
                if out.is_terminal() {
                    // Cursor to the top, erase the screen, erase the scrollback.
                    write!(out, "\x1b[H\x1b[2J\x1b[3J")?;
                    opening(&mut out, &screen)?;
                } else {
                    writeln!(out, "{}\n", screen.new)?;
                }
            }
            _ => {
                let (reply, module, took) = answer(bot, &text, &mut memory);
                writeln!(out, "{BOT_PREFIX}{reply}")?;
                if args.verbose {
                    writeln!(out, "{}", details(module, took))?;
                }
                writeln!(out)?;
            }
        }
    }
}

fn run(args: &Args) -> io::Result<()> {
    let piped = args.prompt.is_none() && !io::stdin().is_terminal();
    if let Some(n) = args.seed {
        seed(n);
    }
    let bot = Bot::new(args.lang);
    match &args.prompt {
        Some(prompt) if !args.interactive => one_shot(&bot, prompt, args),
        _ if piped => pipe(&bot, args),
        _ => chat(&bot, args),
    }
}

fn main() -> ExitCode {
    let args = match parse(std::env::args().skip(1)) {
        Ok(Command::Run(args)) => args,
        Ok(Command::Help) => {
            println!("{USAGE}\n\n{}", OPTIONS.replace("%LANGUAGES%", &codes(", ")));
            return ExitCode::SUCCESS;
        }
        Ok(Command::Version) => {
            let languages: Vec<String> = LANGUAGES.iter().map(|l| format!("{}: {}", l.code, l.source)).collect();
            println!("rustbot {} ({})", env!("CARGO_PKG_VERSION"), languages.join(", "));
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("{USAGE}\nrustbot: error: {e}");
            return ExitCode::from(2);
        }
    };
    // The rules call each other deeply, so the bot gets a stack to match. Only touched pages cost.
    let bot = std::thread::Builder::new().stack_size(1 << 30).spawn(move || run(&args));
    match bot.map(|t| t.join()) {
        Ok(Ok(Ok(()))) => ExitCode::SUCCESS,
        Ok(Ok(Err(e))) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Ok(Ok(Err(e))) | Err(e) => {
            eprintln!("rustbot: error: {e}");
            ExitCode::FAILURE
        }
        Ok(Err(_)) => ExitCode::FAILURE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &[&str]) -> Result<Command, String> {
        parse(line.iter().map(|s| s.to_string()))
    }

    #[test]
    fn options_can_be_short_long_joined_or_given_with_an_equals_sign() {
        let want = Args {
            prompt: Some("hi there".into()),
            interactive: true,
            lang: Some(LANGUAGES[0].lang),
            seed: Some(3),
            verbose: true,
        };
        assert_eq!(args(&["-p", "hi there", "-i", "-l", LANGUAGES[0].code, "-s", "3", "-v"]), Ok(Command::Run(want)));
        let want = Args { prompt: Some("hi".into()), interactive: true, lang: None, seed: Some(-3), verbose: true };
        assert_eq!(args(&["-ivphi", "--seed=-3", "--lang=auto"]), Ok(Command::Run(want)));
    }

    #[test]
    fn bad_options_are_refused() {
        for line in [&["--nope"][..], &["-p"], &["-s", "x"], &["-l", "fr"], &["hello"], &["--verbose=1"]] {
            assert!(args(line).is_err(), "{line:?}");
        }
    }

    #[test]
    fn the_art_is_plain_ascii_and_fits_a_narrow_terminal() {
        assert!(LOGO.is_ascii());
        assert!(LOGO.lines().all(|l| l.len() <= 80 && l == l.trim_end()));
    }
}
