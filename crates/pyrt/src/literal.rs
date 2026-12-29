//! Reader for the data files: one Python literal per line.

use crate::set::{Dict, Set};
use crate::value::{hash, Value};

struct Reader<'a> {
    s: &'a [u8],
    text: &'a str,
    at: usize,
}

/// Parse a literal written by the generator. The files are generated, so a bad one is a bug here.
pub fn parse(line: &str) -> Value {
    let mut r = Reader { s: line.as_bytes(), text: line, at: 0 };
    r.value()
}

impl Reader<'_> {
    fn skip(&mut self) {
        while matches!(self.s.get(self.at), Some(b' ' | b',' | b':')) {
            self.at += 1;
        }
    }

    fn items(&mut self, close: u8) -> Vec<Value> {
        self.at += 1;
        let mut out = Vec::new();
        loop {
            self.skip();
            match self.s.get(self.at) {
                Some(c) if *c == close => {
                    self.at += 1;
                    return out;
                }
                Some(_) => out.push(self.value()),
                None => panic!("unterminated literal: {}", self.text),
            }
        }
    }

    fn value(&mut self) -> Value {
        self.skip();
        match self.s.get(self.at) {
            Some(b'"') => self.string().into(),
            Some(b'(') => Value::tuple(self.items(b')')),
            Some(b'[') => Value::list(self.items(b']')),
            Some(b'{') => {
                let items = self.items(b'}');
                let mut d = Dict::default();
                for pair in items.chunks_exact(2) {
                    d.insert(hash(&pair[0]).unwrap_or(0), pair[0].clone(), pair[1].clone());
                }
                Value::dict(d)
            }
            // The items of a set display, in the order they are written.
            Some(b'<') => {
                let mut s = Set::default();
                for item in self.items(b'>') {
                    s.add(hash(&item).unwrap_or(0), item);
                }
                Value::Frozen(std::rc::Rc::new(s))
            }
            _ => {
                let start = self.at;
                while self.s.get(self.at).is_some_and(|c| !b" ,:)]}>".contains(c)) {
                    self.at += 1;
                }
                match &self.text[start..self.at] {
                    "None" => Value::None,
                    "True" => Value::Bool(true),
                    "False" => Value::Bool(false),
                    s => s
                        .parse()
                        .map(Value::Int)
                        .or_else(|_| s.parse().map(Value::Float))
                        .unwrap_or_else(|_| panic!("bad literal: {s}")),
                }
            }
        }
    }

    fn string(&mut self) -> String {
        self.at += 1;
        let mut out = String::new();
        loop {
            let start = self.at;
            while !matches!(self.s[self.at], b'"' | b'\\') {
                self.at += 1;
            }
            out.push_str(&self.text[start..self.at]);
            self.at += 1;
            if self.s[self.at - 1] == b'"' {
                return out;
            }
            let c = self.s[self.at];
            self.at += 1;
            out.push(match c {
                b'n' => '\n',
                b't' => '\t',
                b'r' => '\r',
                b'u' => {
                    let hex = &self.text[self.at..self.at + 4];
                    self.at += 4;
                    u32::from_str_radix(hex, 16).ok().and_then(char::from_u32).unwrap_or('\u{fffd}')
                }
                c => c as char,
            });
        }
    }
}
