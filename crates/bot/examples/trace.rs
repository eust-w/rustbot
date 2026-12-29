//! Every turn in full, for `tools/parity.py`: reads one message per line (a blank line starts a new
//! conversation) and prints the reply, the module, every candidate and the memory, all as `repr`.
use std::io::{BufRead, Write};

use bot::runtime::{seed, Bot, Memory};
use pyrt::value::{repr, Value};

/// The rules make and drop small values all the time, which the system allocator is slow at.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let run = || {
        let bot = Bot::load();
        let mut memory = Memory::default();
        seed(1);
        let mut out = std::io::BufWriter::new(std::io::stdout());
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if line.is_empty() {
                memory = Memory::default();
                seed(1);
                continue;
            }
            let turn = bot.turn(&line, &mut memory);
            let text = |s: &str| repr(&Value::from(s));
            let candidates: Vec<String> = turn
                .candidates
                .iter()
                .map(|c| format!("({}, {}, {})", text(c.module), repr(&c.priority), text(&c.reply)))
                .collect();
            let module = turn.module.map_or("None".into(), text);
            writeln!(out, "{}\t{}\t[{}]\t{}", text(&turn.reply), module, candidates.join(", "), memory.repr()).expect("stdout");
            out.flush().expect("stdout");
        }
    };
    std::thread::Builder::new().stack_size(1 << 30).spawn(run).expect("thread").join().expect("run");
}
