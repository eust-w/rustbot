//! `pyrt`'s regular expressions, which match exactly as Python's do, over plain `&str`.

use std::cell::RefCell;

use pyrt::regex::{Mode, Program, Scratch, Wide};

thread_local! {
    static SCRATCH: RefCell<Scratch> = RefCell::default();
}

pub struct Re(Program);

/// One match: its place in code points, and the text of every group.
pub struct Caps {
    pub start: usize,
    pub end: usize,
    groups: Vec<Option<String>>,
}

impl Caps {
    /// The whole match.
    pub fn text(&self) -> &str {
        self.str(0)
    }

    pub fn get(&self, group: usize) -> Option<&str> {
        self.groups[group].as_deref()
    }

    /// [`Caps::get`], where the pattern may have fewer groups.
    pub fn try_get(&self, group: usize) -> Option<&str> {
        self.groups.get(group)?.as_deref()
    }

    /// The group's text, empty when it took no part in the match.
    pub fn str(&self, group: usize) -> &str {
        self.get(group).unwrap_or("")
    }

    /// The first of two groups that matched something.
    pub fn either(&self, a: usize, b: usize) -> &str {
        self.get(a).filter(|s| !s.is_empty()).unwrap_or(self.str(b))
    }
}

/// A pattern compiled on first use. Each `%s` is replaced by the next argument.
#[macro_export]
macro_rules! re {
    ($pattern:expr $(, $part:expr)* $(,)?) => {{
        static RE: std::sync::LazyLock<$crate::re::Re> =
            std::sync::LazyLock::new(|| $crate::re::Re::with($pattern, &[$(&$part),*]));
        &*RE
    }};
}

impl Re {
    /// Compile a pattern that comes with the program, so a bad one is a bug.
    pub fn new(pattern: &str) -> Re {
        Re(Program::compile(pattern, 0).unwrap_or_else(|e| panic!("bad pattern {pattern}: {e}")))
    }

    pub fn with(pattern: &str, parts: &[&str]) -> Re {
        let mut pieces = pattern.split("%s");
        let mut out = pieces.next().unwrap_or_default().to_string();
        let mut parts = parts.iter();
        for piece in pieces {
            out += parts.next().expect("an argument for each %s");
            out += piece;
        }
        assert!(parts.next().is_none(), "too many arguments for {pattern}");
        Re::new(&out)
    }

    fn exec(&self, text: &[char], from: usize, mode: Mode, advance: bool) -> Option<Caps> {
        let slots = SCRATCH.with_borrow_mut(|s| self.0.exec(Wide(text), from, usize::MAX, mode, advance, s))?;
        let groups = slots.chunks(2).map(|s| (s[0] != usize::MAX).then(|| text[s[0]..s[1]].iter().collect())).collect();
        Some(Caps { start: slots[0], end: slots[1], groups })
    }

    pub fn search(&self, text: &str) -> Option<Caps> {
        self.exec(&chars(text), 0, Mode::Search, false)
    }

    pub fn is_match(&self, text: &str) -> bool {
        self.search(text).is_some()
    }

    /// A match at the start of the text.
    pub fn at_start(&self, text: &str) -> Option<Caps> {
        self.exec(&chars(text), 0, Mode::Match, false)
    }

    /// A match of the whole text.
    pub fn full(&self, text: &str) -> Option<Caps> {
        self.exec(&chars(text), 0, Mode::Full, false)
    }

    pub fn find_all(&self, text: &str) -> Vec<Caps> {
        let text = chars(text);
        let (mut out, mut at, mut advance) = (Vec::new(), 0, false);
        while let Some(m) = self.exec(&text, at, Mode::Search, advance) {
            (at, advance) = (m.end, m.start == m.end);
            out.push(m);
        }
        out
    }

    pub fn replace(&self, text: &str, mut with: impl FnMut(&Caps) -> String) -> String {
        let (mut out, mut at, all) = (String::new(), 0, chars(text));
        for m in self.find_all(text) {
            out.extend(&all[at..m.start]);
            out += &with(&m);
            at = m.end;
        }
        out.extend(&all[at..]);
        out
    }

    pub fn remove(&self, text: &str) -> String {
        self.replace(text, |_| String::new())
    }

    pub fn split(&self, text: &str) -> Vec<String> {
        let (mut out, mut at, all) = (Vec::new(), 0, chars(text));
        for m in self.find_all(text) {
            out.push(all[at..m.start].iter().collect());
            at = m.end;
        }
        out.push(all[at..].iter().collect());
        out
    }
}

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

/// An alternation of literal words, the longest first so that it wins.
pub fn any_of<'a>(words: impl IntoIterator<Item = &'a str>) -> String {
    let mut words: Vec<&str> = words.into_iter().collect();
    words.sort_by_key(|w| std::cmp::Reverse(w.chars().count()));
    words.join("|")
}
