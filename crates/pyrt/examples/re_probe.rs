//! Reads `flags \t pattern \t text` lines (JSON strings) and prints every match's spans, for
//! `tools/check_regex.py` to compare with CPython.
use pyrt::builtins::pattern;
use pyrt::literal::parse;
use pyrt::regex::Mode;
use pyrt::value::{exec, Value};
use std::io::{BufRead, Write};

fn main() {
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let parts: Vec<&str> = line.split('\t').collect();
        let flags = parts[0].parse().unwrap_or(0);
        let (p, texts) = (parse(parts[1]), &parts[2..]);
        let result = match pattern(&p, flags) {
            Err(e) => format!("error {e}"),
            Ok(p) => {
                let mut s = String::new();
                for t in texts {
                    let Value::Str(t) = parse(t) else { continue };
                    let (mut at, mut advance) = (0, false);
                    while let Ok(Some(m)) = exec(&p, &t, at, usize::MAX, Mode::Search, advance) {
                        for g in 0..m.caps.len() / 2 {
                            match m.span(g) {
                                Some((a, b)) => s += &format!("{a}-{b},"),
                                None => s += "x,",
                            }
                        }
                        s.push(';');
                        advance = m.caps[0] == m.caps[1];
                        at = m.caps[1];
                    }
                    for mode in [Mode::Match, Mode::Full] {
                        let m = exec(&p, &t, 0, usize::MAX, mode, false).ok().flatten();
                        s += &m.map_or("n".into(), |m| m.caps[1].to_string());
                        s.push(';');
                    }
                    s.push('|');
                }
                s
            }
        };
        writeln!(out, "{result}").expect("stdout");
    }
}
