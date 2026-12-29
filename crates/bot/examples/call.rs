//! Call one function of the bot with string arguments: `call bot.memory.guest found "i hate mushrooms"`.
use bot::runtime::Bot;
use pyrt::call::{call, getattr, import_module};
use pyrt::value::{repr, Value};

/// The rules make and drop small values all the time, which the system allocator is slow at.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let run = || {
        let _bot = Bot::load();
        let args: Vec<Value> = std::env::args().skip(1).map(|a| a.parse().map_or_else(|_| Value::from(a), Value::Int)).collect();
        let [module, name, rest @ ..] = args.as_slice() else { return eprintln!("usage: call MODULE FUNCTION [TEXT...]") };
        let result = import_module(module, "").and_then(|m| call(&getattr(&m, &pyrt::value::to_str(name))?, rest, &[]));
        match result {
            Ok(v) => println!("{}", repr(&v)),
            Err(e) => println!("raised {e}"),
        }
    };
    std::thread::Builder::new().stack_size(1 << 30).spawn(run).expect("thread").join().expect("run");
}
