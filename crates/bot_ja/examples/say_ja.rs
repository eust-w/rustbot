//! Answers each line of the input, a blank line starting a new conversation: `line -> [module] reply`.
//! With a date and time in NOW, such as 2026-12-29T14:05:00, that is the clock.

use bot_ja::{turn, turn_at, Memory};

fn main() {
    let now: Option<chrono::NaiveDateTime> = std::env::var("NOW").ok().map(|t| t.parse().expect("a time"));
    let mut memory = Memory::default();
    pyrt::builtins::seed(1);
    for line in std::io::stdin().lines().map_while(Result::ok) {
        if line.is_empty() {
            memory = Memory::default();
            println!();
            continue;
        }
        let answer = match now {
            Some(now) => turn_at(&line, &mut memory, now),
            None => turn(&line, &mut memory),
        };
        println!("{line} -> [{}] {}", answer.module.unwrap_or("none"), answer.reply);
    }
}
