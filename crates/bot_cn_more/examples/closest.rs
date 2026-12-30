//! For each line, the entry of `data/asked.txt` closest to it and how close it is, to choose the threshold by.
use std::io::BufRead;

fn main() {
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        if let Some(c) = bot_cn_more::asked::closest(&bot_cn::text::core(&bot_cn::text::normalize(&line))) {
            println!("{:.3}\t{:.3}\t{line}\t{}\t{}", c.like, c.ahead, c.reply, c.title);
        } else {
            println!("0\t0\t{line}\t\t");
        }
    }
}
