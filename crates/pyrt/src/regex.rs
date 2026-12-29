//! A backtracking matcher with the semantics of CPython's `re` module.
//!
//! The bot's patterns lean on lookbehind, backreferences and leftmost-first alternation, and its
//! code slices strings with the offsets a match returns, so the engine works on code points and
//! follows `sre` rather than approximating it with an automaton.

use std::collections::HashMap;

pub const IGNORECASE: u32 = 2;
pub const MULTILINE: u32 = 8;
pub const DOTALL: u32 = 16;
pub const VERBOSE: u32 = 64;
const NONE: usize = usize::MAX;
const MAXREPEAT: u32 = u32::MAX;

/// Text the matcher can index by code point.
pub trait Input: Copy {
    fn len(&self) -> usize;
    fn at(&self, i: usize) -> u32;
}

#[derive(Clone, Copy)]
pub struct Ascii<'a>(pub &'a [u8]);
#[derive(Clone, Copy)]
pub struct Wide<'a>(pub &'a [char]);

impl Input for Ascii<'_> {
    #[inline(always)]
    fn len(&self) -> usize {
        self.0.len()
    }
    #[inline(always)]
    fn at(&self, i: usize) -> u32 {
        self.0[i] as u32
    }
}

impl Input for Wide<'_> {
    #[inline(always)]
    fn len(&self) -> usize {
        self.0.len()
    }
    #[inline(always)]
    fn at(&self, i: usize) -> u32 {
        self.0[i] as u32
    }
}

fn chr(c: u32) -> char {
    char::from_u32(c).unwrap_or('\u{fffd}')
}

pub fn is_word(c: u32) -> bool {
    if c < 128 {
        let b = c as u8;
        b.is_ascii_alphanumeric() || b == b'_'
    } else {
        chr(c).is_alphanumeric()
    }
}

pub fn is_space(c: u32) -> bool {
    matches!(c, 9..=13 | 28..=32 | 0x85 | 0xa0) || (c > 0xa0 && chr(c).is_whitespace())
}

fn is_digit(c: u32) -> bool {
    if c < 128 {
        (48..58).contains(&c)
    } else {
        crate::text::decimal_value(chr(c)).is_some()
    }
}

fn simple_lower(c: u32) -> u32 {
    if c < 128 {
        return (c as u8).to_ascii_lowercase() as u32;
    }
    if c == 0x130 {
        return 'i' as u32; // İ, whose full lower case is two characters
    }
    let mut it = chr(c).to_lowercase();
    match (it.next(), it.next()) {
        (Some(l), None) => l as u32,
        _ => c,
    }
}

fn simple_upper(c: u32) -> u32 {
    if c < 128 {
        return (c as u8).to_ascii_uppercase() as u32;
    }
    let mut it = chr(c).to_uppercase();
    match (it.next(), it.next()) {
        (Some(l), None) => l as u32,
        _ => c,
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Item {
    Range(u32, u32),
    Digit(bool),
    Space(bool),
    Word(bool),
}

/// A character class: a bitmap for ASCII and a list of items for everything above it.
#[derive(Clone, Debug)]
struct Class {
    ascii: [u64; 2],
    items: Vec<Item>,
    negate: bool,
    fold: bool,
}

impl Class {
    fn raw(items: &[Item], c: u32) -> bool {
        items.iter().any(|item| match *item {
            Item::Range(a, b) => a <= c && c <= b,
            Item::Digit(yes) => is_digit(c) == yes,
            Item::Space(yes) => is_space(c) == yes,
            Item::Word(yes) => is_word(c) == yes,
        })
    }

    fn new(items: Vec<Item>, negate: bool, fold: bool) -> Class {
        let mut set = 0u128;
        for item in &items {
            match *item {
                Item::Range(a, b) if a < 128 => {
                    let n = b.min(127) - a + 1;
                    set |= (if n == 128 { !0 } else { (1u128 << n) - 1 }) << a;
                }
                Item::Range(..) => {}
                _ => set |= (0..128).filter(|c| Self::raw(std::slice::from_ref(item), *c)).fold(0, |s, c| s | 1 << c),
            }
        }
        if fold {
            const LOWER: u128 = ((1 << 26) - 1) << 97;
            const UPPER: u128 = ((1 << 26) - 1) << 65;
            set |= (set & LOWER) >> 32 | (set & UPPER) << 32;
        }
        if negate {
            set = !set;
        }
        let ascii = [set as u64, (set >> 64) as u64];
        Class { ascii, items, negate, fold }
    }

    #[inline(always)]
    fn has(&self, c: u32) -> bool {
        if c < 128 {
            self.ascii[(c >> 6) as usize] >> (c & 63) & 1 == 1
        } else {
            self.wide(c)
        }
    }

    fn wide(&self, c: u32) -> bool {
        let mut hit = Self::raw(&self.items, c);
        if self.fold && !hit {
            hit = Self::raw(&self.items, simple_lower(c)) || Self::raw(&self.items, simple_upper(c));
        }
        hit != self.negate
    }
}

#[derive(Clone, Debug)]
enum Node {
    Empty,
    Char(u32),
    Any,
    AnyNoNl,
    Set(Box<Class>),
    Seq(Vec<Node>),
    Alt(Vec<Node>),
    Repeat {
        min: u32,
        max: u32,
        greedy: bool,
        node: Box<Node>,
    },
    Group(usize, Box<Node>),
    Backref(usize, bool),
    Look {
        ahead: bool,
        negate: bool,
        node: Box<Node>,
    },
    /// A possessive repeat or `(?>...)`: once matched, never matched another way.
    Atomic(Box<Node>),
    At(At),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    Start,
    LineStart,
    End,
    LineEnd,
    StringEnd,
    Boundary,
    NotBoundary,
}

struct Parser {
    src: Vec<char>,
    pos: usize,
    flags: u32,
    groups: usize,
    names: Vec<(String, usize)>,
}

type Res<T> = Result<T, String>;

impl Parser {
    fn peek(&self) -> Option<char> {
        self.src.get(self.pos).copied()
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn looking_at(&self, s: &str) -> bool {
        s.chars().enumerate().all(|(i, c)| self.src.get(self.pos + i) == Some(&c))
    }

    fn alternation(&mut self) -> Res<Node> {
        let mut branches = vec![self.sequence()?];
        while self.eat('|') {
            branches.push(self.sequence()?);
        }
        Ok(if branches.len() == 1 { branches.pop().unwrap_or(Node::Empty) } else { Node::Alt(branches) })
    }

    fn literal(&self, c: u32) -> Node {
        if self.flags & IGNORECASE != 0 && (simple_lower(c) != c || simple_upper(c) != c) {
            Node::Set(Box::new(Class::new(vec![Item::Range(c, c)], false, true)))
        } else {
            Node::Char(c)
        }
    }

    fn sequence(&mut self) -> Res<Node> {
        let mut out: Vec<Node> = Vec::new();
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' {
                break;
            }
            self.pos += 1;
            if self.flags & VERBOSE != 0 {
                if is_space(c as u32) {
                    continue;
                }
                if c == '#' {
                    while let Some(c) = self.peek() {
                        self.pos += 1;
                        if c == '\n' {
                            break;
                        }
                    }
                    continue;
                }
            }
            let node = match c {
                '.' => {
                    if self.flags & DOTALL != 0 {
                        Node::Any
                    } else {
                        Node::AnyNoNl
                    }
                }
                '^' => Node::At(if self.flags & MULTILINE != 0 { At::LineStart } else { At::Start }),
                '$' => Node::At(if self.flags & MULTILINE != 0 { At::LineEnd } else { At::End }),
                '[' => self.class()?,
                '(' => match self.group()? {
                    Some(node) => node,
                    None => continue,
                },
                '\\' => self.escape()?,
                '*' | '+' | '?' => {
                    self.pos -= 1;
                    let (min, max) = match c {
                        '*' => (0, MAXREPEAT),
                        '+' => (1, MAXREPEAT),
                        _ => (0, 1),
                    };
                    self.pos += 1;
                    self.repeat(&mut out, min, max)?;
                    continue;
                }
                '{' => {
                    if let Some((min, max)) = self.bounds()? {
                        self.repeat(&mut out, min, max)?;
                        continue;
                    }
                    self.literal('{' as u32)
                }
                c => self.literal(c as u32),
            };
            out.push(node);
        }
        Ok(match out.len() {
            0 => Node::Empty,
            1 => out.pop().unwrap_or(Node::Empty),
            _ => Node::Seq(out),
        })
    }

    fn bounds(&mut self) -> Res<Option<(u32, u32)>> {
        let start = self.pos;
        let digits = |p: &mut Self| {
            let mut s = String::new();
            while let Some(c) = p.peek().filter(char::is_ascii_digit) {
                s.push(c);
                p.pos += 1;
            }
            s
        };
        if self.peek() == Some('}') {
            return Ok(None);
        }
        let lo = digits(self);
        let hi = if self.eat(',') { digits(self) } else { lo.clone() };
        if !self.eat('}') {
            self.pos = start;
            return Ok(None);
        }
        let min = lo.parse().unwrap_or(0);
        let max = if hi.is_empty() { MAXREPEAT } else { hi.parse().map_err(|_| "repeat too large")? };
        if max < min {
            return Err("min repeat greater than max repeat".into());
        }
        Ok(Some((min, max)))
    }

    fn repeat(&mut self, out: &mut Vec<Node>, min: u32, max: u32) -> Res<()> {
        let node = match out.pop() {
            None | Some(Node::At(_)) => return Err("nothing to repeat".into()),
            Some(Node::Repeat { .. } | Node::Atomic(_)) => return Err("multiple repeat".into()),
            Some(node) => node,
        };
        let greedy = !self.eat('?');
        let node = Node::Repeat { min, max, greedy, node: Box::new(node) };
        out.push(if greedy && self.eat('+') { Node::Atomic(Box::new(node)) } else { node });
        Ok(())
    }

    fn name(&mut self, end: char) -> Res<String> {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            self.pos += 1;
            if c == end {
                return Ok(s);
            }
            s.push(c);
        }
        Err("missing terminator, unterminated name".into())
    }

    fn close(&mut self) -> Res<()> {
        if self.eat(')') {
            Ok(())
        } else {
            Err("missing ), unterminated subpattern".into())
        }
    }

    fn flag(c: char) -> Res<u32> {
        Ok(match c {
            'i' => IGNORECASE,
            'm' => MULTILINE,
            's' => DOTALL,
            'x' => VERBOSE,
            'a' | 'u' => 32,
            _ => return Err("unknown extension or flag".into()),
        })
    }

    fn group(&mut self) -> Res<Option<Node>> {
        let mut capture = None;
        let mut atomic = false;
        let saved = self.flags;
        if self.eat('?') {
            let c = self.peek().ok_or("unexpected end of pattern")?;
            self.pos += 1;
            match c {
                ':' => {}
                '>' => atomic = true,
                '#' => {
                    while let Some(c) = self.peek() {
                        self.pos += 1;
                        if c == ')' {
                            return Ok(None);
                        }
                    }
                    return Err("missing ), unterminated comment".into());
                }
                'P' if self.eat('<') => {
                    let name = self.name('>')?;
                    self.groups += 1;
                    if self.names.iter().any(|(n, _)| *n == name) {
                        return Err(format!("redefinition of group name {name:?}"));
                    }
                    self.names.push((name, self.groups));
                    capture = Some(self.groups);
                }
                'P' if self.eat('=') => {
                    let name = self.name(')')?;
                    let index = self.names.iter().find(|(n, _)| *n == name).map(|x| x.1);
                    let index = index.ok_or_else(|| format!("unknown group name {name:?}"))?;
                    return Ok(Some(Node::Backref(index, self.flags & IGNORECASE != 0)));
                }
                '=' | '!' => {
                    let node = self.alternation()?;
                    self.close()?;
                    self.flags = saved;
                    return Ok(Some(Node::Look { ahead: true, negate: c == '!', node: Box::new(node) }));
                }
                '<' if matches!(self.peek(), Some('=' | '!')) => {
                    let negate = self.peek() == Some('!');
                    self.pos += 1;
                    let node = self.alternation()?;
                    self.close()?;
                    self.flags = saved;
                    return Ok(Some(Node::Look { ahead: false, negate, node: Box::new(node) }));
                }
                c => {
                    let (mut on, mut off, mut minus, mut c) = (0, 0, false, c);
                    loop {
                        match c {
                            '-' => minus = true,
                            ')' => {
                                self.flags |= on;
                                return Ok(None);
                            }
                            ':' => break,
                            c if minus => off |= Self::flag(c)?,
                            c => on |= Self::flag(c)?,
                        }
                        c = self.peek().ok_or("missing -, : or )")?;
                        self.pos += 1;
                    }
                    self.flags = (self.flags | on) & !off;
                }
            }
        } else {
            self.groups += 1;
            capture = Some(self.groups);
        }
        let node = self.alternation()?;
        self.close()?;
        self.flags = saved;
        Ok(Some(match capture {
            Some(index) => Node::Group(index, Box::new(node)),
            None if atomic => Node::Seq(vec![Node::Atomic(Box::new(node))]),
            // A non-capturing group is kept whole, so a quantifier after it is not a second one.
            None => match node {
                Node::Repeat { .. } | Node::At(_) => Node::Seq(vec![node]),
                node => node,
            },
        }))
    }

    fn hex(&mut self, n: usize) -> Res<u32> {
        let s: String = self.src.iter().skip(self.pos).take(n).collect();
        self.pos += n;
        u32::from_str_radix(&s, 16).map_err(|_| "incomplete escape".to_string())
    }

    fn category(c: char) -> Option<Item> {
        Some(match c {
            'd' => Item::Digit(true),
            'D' => Item::Digit(false),
            's' => Item::Space(true),
            'S' => Item::Space(false),
            'w' => Item::Word(true),
            'W' => Item::Word(false),
            _ => return None,
        })
    }

    fn simple_escape(&mut self, c: char) -> Res<u32> {
        Ok(match c {
            'n' => 10,
            't' => 9,
            'r' => 13,
            'f' => 12,
            'v' => 11,
            'a' => 7,
            'x' => self.hex(2)?,
            'u' => self.hex(4)?,
            'U' => self.hex(8)?,
            '0' => 0,
            c if c.is_ascii_alphanumeric() => return Err(format!("bad escape \\{c}")),
            c => c as u32,
        })
    }

    fn escape(&mut self) -> Res<Node> {
        let c = self.peek().ok_or("bad escape (end of pattern)")?;
        self.pos += 1;
        if let Some(item) = Self::category(c) {
            return Ok(Node::Set(Box::new(Class::new(vec![item], false, false))));
        }
        match c {
            'A' => Ok(Node::At(At::Start)),
            'Z' => Ok(Node::At(At::StringEnd)),
            'b' => Ok(Node::At(At::Boundary)),
            'B' => Ok(Node::At(At::NotBoundary)),
            '1'..='9' => {
                let mut n = c as usize - 48;
                if let Some(d) = self.peek().filter(char::is_ascii_digit) {
                    self.pos += 1;
                    n = n * 10 + d as usize - 48;
                }
                if n > self.groups {
                    return Err(format!("invalid group reference {n}"));
                }
                Ok(Node::Backref(n, self.flags & IGNORECASE != 0))
            }
            c => {
                let c = self.simple_escape(c)?;
                Ok(self.literal(c))
            }
        }
    }

    fn class(&mut self) -> Res<Node> {
        let negate = self.eat('^');
        let mut items = Vec::new();
        let first = self.pos;
        loop {
            let c = self.peek().ok_or("unterminated character set")?;
            self.pos += 1;
            if c == ']' && self.pos - 1 != first {
                break;
            }
            let lo = match self.class_atom(c)? {
                Ok(c) => c,
                Err(item) => {
                    items.push(item);
                    continue;
                }
            };
            if self.peek() == Some('-') && self.src.get(self.pos + 1).is_some_and(|c| *c != ']') {
                self.pos += 1;
                let c = self.peek().ok_or("unterminated character set")?;
                self.pos += 1;
                match self.class_atom(c)? {
                    Ok(hi) if hi >= lo => items.push(Item::Range(lo, hi)),
                    _ => return Err("bad character range".into()),
                }
            } else {
                items.push(Item::Range(lo, lo));
            }
        }
        Ok(Node::Set(Box::new(Class::new(items, negate, self.flags & IGNORECASE != 0))))
    }

    fn class_atom(&mut self, c: char) -> Res<Result<u32, Item>> {
        if c != '\\' {
            return Ok(Ok(c as u32));
        }
        let c = self.peek().ok_or("unterminated character set")?;
        self.pos += 1;
        if let Some(item) = Self::category(c) {
            return Ok(Err(item));
        }
        if c == 'b' {
            return Ok(Ok(8));
        }
        self.simple_escape(c).map(Ok)
    }
}

/// What a match of some part of the pattern can start with.
#[derive(Clone, Copy)]
struct First {
    ascii: [u64; 2],
    wide: bool,
    /// The part can match without consuming anything, so what follows matters too.
    empty: bool,
}

const FIRST_EMPTY: First = First { ascii: [0; 2], wide: false, empty: true };
const FIRST_ANY: First = First { ascii: [!0; 2], wide: true, empty: true };

impl First {
    fn or(self, o: First) -> First {
        First {
            ascii: [self.ascii[0] | o.ascii[0], self.ascii[1] | o.ascii[1]],
            wide: self.wide || o.wide,
            empty: self.empty || o.empty,
        }
    }

    fn then(self, next: impl FnOnce() -> First) -> First {
        if !self.empty {
            return self;
        }
        let next = next();
        First { empty: next.empty, ..self.or(next) }
    }

    #[inline(always)]
    fn has(&self, c: u32) -> bool {
        if c < 128 {
            self.ascii[(c >> 6) as usize] >> (c & 63) & 1 == 1
        } else {
            self.wide
        }
    }
}

fn first(node: &Node) -> First {
    match node {
        Node::Empty | Node::At(_) | Node::Look { .. } => FIRST_EMPTY,
        Node::Atomic(node) => first(node),
        Node::Char(c) => {
            let mut f = First { empty: false, ..FIRST_EMPTY };
            if *c < 128 {
                f.ascii[(*c >> 6) as usize] |= 1 << (*c & 63);
            } else {
                f.wide = true;
            }
            f
        }
        Node::Any | Node::AnyNoNl => First { empty: false, ..FIRST_ANY },
        Node::Set(class) => First { ascii: class.ascii, wide: true, empty: false },
        Node::Seq(nodes) => first_of(nodes),
        Node::Alt(nodes) => {
            let start = First { empty: false, ..FIRST_EMPTY };
            nodes.iter().fold(start, |f, n| f.or(first(n)))
        }
        Node::Repeat { min, node, .. } => {
            let f = first(node);
            First { empty: f.empty || *min == 0, ..f }
        }
        Node::Group(_, node) => first(node),
        Node::Backref(..) => FIRST_ANY,
    }
}

fn first_of(nodes: &[Node]) -> First {
    let mut f = FIRST_EMPTY;
    for node in nodes {
        f = f.then(|| first(node));
        if !f.empty {
            break;
        }
    }
    f
}

fn width(node: &Node) -> Option<usize> {
    Some(match node {
        Node::Empty | Node::At(_) | Node::Look { .. } => 0,
        Node::Atomic(node) => width(node)?,
        Node::Char(_) | Node::Any | Node::AnyNoNl | Node::Set(_) => 1,
        Node::Seq(nodes) => nodes.iter().map(width).sum::<Option<usize>>()?,
        Node::Alt(nodes) => {
            let w = width(&nodes[0])?;
            if nodes.iter().any(|n| width(n) != Some(w)) {
                return None;
            }
            w
        }
        Node::Repeat { min, max, node, .. } if min == max => width(node)? * *min as usize,
        Node::Repeat { .. } | Node::Backref(..) => return None,
        Node::Group(_, node) => width(node)?,
    })
}

#[derive(Debug, Clone)]
enum One {
    Char(u32),
    Any,
    AnyNoNl,
    Set(Box<Class>),
}

impl One {
    fn of(node: &Node) -> Option<One> {
        Some(match node {
            Node::Char(c) => One::Char(*c),
            Node::Any => One::Any,
            Node::AnyNoNl => One::AnyNoNl,
            Node::Set(class) => One::Set(class.clone()),
            _ => return None,
        })
    }

    #[inline(always)]
    fn has(&self, c: u32) -> bool {
        match self {
            One::Char(x) => *x == c,
            One::Any => true,
            One::AnyNoNl => c != 10,
            One::Set(class) => class.has(c),
        }
    }
}

/// Branches of an alternation, indexed by the next character.
struct Switch {
    /// For each ASCII character, for any wider character, and for the end of the text: which list.
    index: [u16; 130],
    lists: Vec<Vec<u32>>,
}

enum Op {
    Match,
    Char(u32),
    Set(Box<Class>),
    Any,
    AnyNoNl,
    At(At),
    Save(usize),
    Jump(u32),
    /// Try the first target, then the second.
    Split(u32, u32),
    Switch(Box<Switch>),
    /// A repeat of a single character.
    Run {
        one: One,
        min: u32,
        max: u32,
        greedy: bool,
        next: First,
    },
    LoopStart(usize),
    /// The end of a loop body: go round again or leave.
    LoopNext {
        reg: usize,
        min: u32,
        body: u32,
    },
    LoopTest {
        reg: usize,
        min: u32,
        max: u32,
        greedy: bool,
        exit: u32,
    },
    Backref(usize, bool),
    Look {
        ahead: bool,
        negate: bool,
        back: usize,
        end: u32,
    },
    Atomic {
        end: u32,
    },
}

pub struct Program {
    ops: Vec<Op>,
    first: First,
    anchored: bool,
    pub groups: usize,
    pub names: Vec<(String, usize)>,
    pub flags: u32,
    loops: usize,
}

struct Compiler {
    ops: Vec<Op>,
    loops: usize,
}

impl Compiler {
    fn emit(&mut self, node: &Node, next: First) -> Res<()> {
        match node {
            Node::Empty => {}
            Node::Char(c) => self.ops.push(Op::Char(*c)),
            Node::Any => self.ops.push(Op::Any),
            Node::AnyNoNl => self.ops.push(Op::AnyNoNl),
            Node::Set(class) => self.ops.push(Op::Set(class.clone())),
            Node::At(at) => self.ops.push(Op::At(*at)),
            Node::Seq(nodes) => {
                for (i, node) in nodes.iter().enumerate() {
                    let after = first_of(&nodes[i + 1..]).then(|| next);
                    self.emit(node, after)?;
                }
            }
            Node::Group(index, node) => {
                self.ops.push(Op::Save(index * 2));
                self.emit(node, next)?;
                self.ops.push(Op::Save(index * 2 + 1));
            }
            Node::Backref(index, fold) => self.ops.push(Op::Backref(*index, *fold)),
            Node::Alt(nodes) => self.alt(nodes, next)?,
            Node::Look { ahead, negate, node } => {
                let back = if *ahead { 0 } else { width(node).ok_or("look-behind requires fixed-width pattern")? };
                let at = self.ops.len();
                self.ops.push(Op::Match);
                self.emit(node, FIRST_ANY)?;
                self.ops.push(Op::Match);
                let end = self.ops.len() as u32;
                self.ops[at] = Op::Look { ahead: *ahead, negate: *negate, back, end };
            }
            Node::Atomic(node) => {
                let at = self.ops.len();
                self.ops.push(Op::Match);
                self.emit(node, FIRST_ANY)?;
                self.ops.push(Op::Match);
                self.ops[at] = Op::Atomic { end: self.ops.len() as u32 };
            }
            Node::Repeat { min, max, greedy, node } => {
                if let Some(one) = One::of(node) {
                    self.ops.push(Op::Run { one, min: *min, max: *max, greedy: *greedy, next });
                    return Ok(());
                }
                if (*min, *max) == (0, 1) {
                    let at = self.ops.len();
                    self.ops.push(Op::Match);
                    self.emit(node, next)?;
                    let (body, end) = (at as u32 + 1, self.ops.len() as u32);
                    self.ops[at] = if *greedy { Op::Split(body, end) } else { Op::Split(end, body) };
                    return Ok(());
                }
                let reg = self.loops;
                self.loops += 1;
                self.ops.push(Op::LoopStart(reg));
                let test = self.ops.len();
                self.ops.push(Op::Match);
                let body = self.ops.len() as u32;
                self.emit(node, first(node).or(next).or(FIRST_ANY))?;
                self.ops.push(Op::LoopNext { reg, min: *min, body });
                let exit = self.ops.len() as u32;
                self.ops[test] = Op::LoopTest { reg, min: *min, max: *max, greedy: *greedy, exit };
            }
        }
        Ok(())
    }

    fn alt(&mut self, nodes: &[Node], next: First) -> Res<()> {
        let at = self.ops.len();
        self.ops.push(Op::Match);
        let mut starts = Vec::new();
        let mut jumps = Vec::new();
        for (i, node) in nodes.iter().enumerate() {
            starts.push(self.ops.len() as u32);
            self.emit(node, next)?;
            if i + 1 < nodes.len() {
                jumps.push(self.ops.len());
                self.ops.push(Op::Match);
            }
        }
        let end = self.ops.len() as u32;
        for j in jumps {
            self.ops[j] = Op::Jump(end);
        }
        let firsts: Vec<First> = nodes.iter().map(|n| first(n).then(|| next)).collect();
        // One list of branches per possible next character, then the equal lists shared.
        let mut by_slot: Vec<Vec<u32>> = vec![Vec::new(); 130];
        for (f, start) in firsts.iter().zip(&starts) {
            for (word, bits) in f.ascii.iter().enumerate() {
                let mut bits = if f.empty { !0 } else { *bits };
                while bits != 0 {
                    by_slot[word * 64 + bits.trailing_zeros() as usize].push(*start);
                    bits &= bits - 1;
                }
            }
            if f.empty || f.wide {
                by_slot[128].push(*start);
            }
            if f.empty {
                by_slot[129].push(*start);
            }
        }
        let mut lists: Vec<Vec<u32>> = Vec::new();
        let mut seen: HashMap<Vec<u32>, u16> = HashMap::new();
        let mut index = [0u16; 130];
        for (entry, list) in index.iter_mut().zip(by_slot) {
            *entry = match seen.get(&list) {
                Some(i) => *i,
                None => {
                    let i = lists.len() as u16;
                    seen.insert(list.clone(), i);
                    lists.push(list);
                    i
                }
            };
        }
        lists.iter_mut().for_each(Vec::shrink_to_fit);
        self.ops[at] = Op::Switch(Box::new(Switch { index, lists }));
        Ok(())
    }
}

/// Something to put back or try next when a path fails.
#[derive(Clone, Copy)]
enum Undo {
    Try {
        pc: u32,
        pos: usize,
    },
    /// The branches after `at` in list `list` of the switch at `pc`.
    Branch {
        pc: u32,
        list: u16,
        at: u32,
        pos: usize,
    },
    /// Give one character back, down to `low`.
    Shrink {
        pc: u32,
        low: usize,
        pos: usize,
    },
    /// Take one more character, up to `left` more.
    Grow {
        pc: u32,
        left: u32,
        pos: usize,
    },
    Cap {
        slot: usize,
        old: usize,
    },
    Loop {
        reg: usize,
        count: u32,
        pos: usize,
    },
}

#[derive(Default)]
pub struct Scratch {
    stack: Vec<Undo>,
    loops: Vec<(u32, usize)>,
}

struct Machine<'p, 's, I: Input> {
    prog: &'p Program,
    text: I,
    end: usize,
    caps: Vec<usize>,
    scratch: &'s mut Scratch,
    /// A match that ends here is refused (the empty match straight after an empty match).
    refuse: usize,
    /// The match has to reach the end of the text.
    full: bool,
}

impl<I: Input> Machine<'_, '_, I> {
    fn assert(&self, at: At, pos: usize) -> bool {
        let boundary = |pos: usize| {
            let before = pos > 0 && is_word(self.text.at(pos - 1));
            let after = pos < self.end && is_word(self.text.at(pos));
            before != after
        };
        match at {
            At::Start => pos == 0,
            At::LineStart => pos == 0 || self.text.at(pos - 1) == 10,
            At::StringEnd => pos == self.end,
            At::End => pos == self.end || (pos + 1 == self.end && self.text.at(pos) == 10),
            At::LineEnd => pos == self.end || self.text.at(pos) == 10,
            At::Boundary => self.end > 0 && boundary(pos),
            At::NotBoundary => self.end > 0 && !boundary(pos),
        }
    }

    fn save(&mut self, slot: usize, value: usize) {
        self.scratch.stack.push(Undo::Cap { slot, old: self.caps[slot] });
        self.caps[slot] = value;
    }

    fn set_loop(&mut self, reg: usize, value: (u32, usize)) {
        let (count, pos) = self.scratch.loops[reg];
        self.scratch.stack.push(Undo::Loop { reg, count, pos });
        self.scratch.loops[reg] = value;
    }

    /// Run from `pc` at `pos`; the end of the match, or None.
    fn run(&mut self, pc: u32, pos: usize, top: bool) -> Option<usize> {
        let base = self.scratch.stack.len();
        let prog = self.prog;
        let text = self.text;
        let end = self.end;
        let (mut pc, mut pos) = (pc as usize, pos);
        loop {
            let ok = match &prog.ops[pc] {
                Op::Match => {
                    if !top || (pos != self.refuse && (!self.full || pos == end)) {
                        // Keep what restores the captures; drop what would try another path.
                        if top {
                            self.scratch.stack.truncate(base);
                        } else {
                            let stack = &mut self.scratch.stack;
                            let mut keep = base;
                            for i in base..stack.len() {
                                if matches!(stack[i], Undo::Cap { .. } | Undo::Loop { .. }) {
                                    stack[keep] = stack[i];
                                    keep += 1;
                                }
                            }
                            stack.truncate(keep);
                        }
                        return Some(pos);
                    }
                    false
                }
                Op::Char(c) => {
                    let ok = pos < end && text.at(pos) == *c;
                    pos += 1;
                    pc += 1;
                    ok
                }
                Op::Set(class) => {
                    let ok = pos < end && class.has(text.at(pos));
                    pos += 1;
                    pc += 1;
                    ok
                }
                Op::Any => {
                    pos += 1;
                    pc += 1;
                    pos <= end
                }
                Op::AnyNoNl => {
                    let ok = pos < end && text.at(pos) != 10;
                    pos += 1;
                    pc += 1;
                    ok
                }
                Op::At(at) => {
                    pc += 1;
                    self.assert(*at, pos)
                }
                Op::Save(slot) => {
                    self.save(*slot, pos);
                    pc += 1;
                    true
                }
                Op::Jump(to) => {
                    pc = *to as usize;
                    true
                }
                Op::Split(a, b) => {
                    self.scratch.stack.push(Undo::Try { pc: *b, pos });
                    pc = *a as usize;
                    true
                }
                Op::Switch(switch) => {
                    let slot = if pos < end { text.at(pos).min(128) as usize } else { 129 };
                    let list = switch.index[slot];
                    let branches = &switch.lists[list as usize];
                    match branches.first() {
                        None => false,
                        Some(first) => {
                            if branches.len() > 1 {
                                self.scratch.stack.push(Undo::Branch { pc: pc as u32, list, at: 1, pos });
                            }
                            pc = *first as usize;
                            true
                        }
                    }
                }
                Op::Run { one, min, max, greedy, .. } => {
                    let limit = if *max == MAXREPEAT { end } else { end.min(pos.saturating_add(*max as usize)) };
                    let low = pos + *min as usize;
                    if *greedy {
                        let mut p = pos;
                        while p < limit && one.has(text.at(p)) {
                            p += 1;
                        }
                        if p < low {
                            false
                        } else {
                            if p > low {
                                self.scratch.stack.push(Undo::Shrink { pc: pc as u32, low, pos: p });
                            }
                            pos = p;
                            pc += 1;
                            true
                        }
                    } else {
                        let mut p = pos;
                        while p < low && p < end && one.has(text.at(p)) {
                            p += 1;
                        }
                        if p < low {
                            false
                        } else {
                            let left = if *max == MAXREPEAT { MAXREPEAT } else { max - min };
                            if left > 0 {
                                self.scratch.stack.push(Undo::Grow { pc: pc as u32, left, pos: p });
                            }
                            pos = p;
                            pc += 1;
                            true
                        }
                    }
                }
                Op::LoopStart(reg) => {
                    self.set_loop(*reg, (0, NONE));
                    pc += 1;
                    true
                }
                Op::LoopTest { reg, min, max, greedy, exit } => {
                    let count = self.scratch.loops[*reg].0;
                    if count < *min {
                        self.set_loop(*reg, (count, pos));
                        pc += 1;
                    } else if count >= *max {
                        pc = *exit as usize;
                    } else if *greedy {
                        self.scratch.stack.push(Undo::Try { pc: *exit, pos });
                        self.set_loop(*reg, (count, pos));
                        pc += 1;
                    } else {
                        // The body is tried from the test itself once the exit has failed.
                        self.scratch.stack.push(Undo::Try { pc: pc as u32 | 1 << 31, pos });
                        pc = *exit as usize;
                    }
                    true
                }
                Op::LoopNext { reg, min, body } => {
                    let (count, started) = self.scratch.loops[*reg];
                    let count = count + 1;
                    self.set_loop(*reg, (count, started));
                    if count >= *min && started == pos {
                        pc += 1; // an empty round ends the loop
                    } else {
                        pc = *body as usize - 1;
                    }
                    true
                }
                Op::Backref(index, fold) => {
                    let (a, b) = (self.caps[index * 2], self.caps[index * 2 + 1]);
                    if a == NONE || b == NONE || b < a || pos + (b - a) > end {
                        false
                    } else {
                        let same = (0..b - a).all(|i| {
                            let (x, y) = (text.at(a + i), text.at(pos + i));
                            x == y || (*fold && simple_lower(x) == simple_lower(y))
                        });
                        pos += b - a;
                        pc += 1;
                        same
                    }
                }
                Op::Atomic { end: after } => match self.run(pc as u32 + 1, pos, false) {
                    Some(at) => {
                        pos = at;
                        pc = *after as usize;
                        true
                    }
                    None => false,
                },
                Op::Look { ahead, negate, back, end: after } => {
                    let from = if *ahead { Some(pos) } else { pos.checked_sub(*back) };
                    let mark = self.scratch.stack.len();
                    let hit = from.and_then(|from| self.run(pc as u32 + 1, from, false)).is_some();
                    if hit && *negate {
                        self.unwind(mark);
                    }
                    pc = *after as usize;
                    hit != *negate
                }
            };
            if ok {
                continue;
            }
            // Fail: put things back until there is another path to try.
            loop {
                if self.scratch.stack.len() == base {
                    return None;
                }
                match self.scratch.stack.pop() {
                    None => return None,
                    Some(Undo::Cap { slot, old }) => self.caps[slot] = old,
                    Some(Undo::Loop { reg, count, pos }) => self.scratch.loops[reg] = (count, pos),
                    Some(Undo::Try { pc: to, pos: at }) => {
                        pos = at;
                        if to >> 31 == 1 {
                            let test = (to & !(1 << 31)) as usize;
                            if let Op::LoopTest { reg, .. } = &prog.ops[test] {
                                let count = self.scratch.loops[*reg].0;
                                self.set_loop(*reg, (count, pos));
                            }
                            pc = test + 1;
                        } else {
                            pc = to as usize;
                        }
                        break;
                    }
                    Some(Undo::Branch { pc: at_pc, list, at, pos: at_pos }) => {
                        if let Op::Switch(switch) = &prog.ops[at_pc as usize] {
                            let branches = &switch.lists[list as usize];
                            if (at as usize) + 1 < branches.len() {
                                self.scratch.stack.push(Undo::Branch { pc: at_pc, list, at: at + 1, pos: at_pos });
                            }
                            pc = branches[at as usize] as usize;
                        }
                        pos = at_pos;
                        break;
                    }
                    Some(Undo::Shrink { pc: at_pc, low, pos: at_pos }) => {
                        let mut p = at_pos - 1;
                        if let Op::Run { next, .. } = &prog.ops[at_pc as usize] {
                            // Skip the ends the rest of the pattern cannot start at.
                            if !next.empty {
                                while p > low && !next.has(text.at(p)) {
                                    p -= 1;
                                }
                            }
                        }
                        if p > low {
                            self.scratch.stack.push(Undo::Shrink { pc: at_pc, low, pos: p });
                        }
                        pos = p;
                        pc = at_pc as usize + 1;
                        break;
                    }
                    Some(Undo::Grow { pc: at_pc, left, pos: at_pos }) => {
                        if let Op::Run { one, .. } = &prog.ops[at_pc as usize] {
                            if at_pos < end && one.has(text.at(at_pos)) {
                                let left = if left == MAXREPEAT { left } else { left - 1 };
                                if left > 0 {
                                    self.scratch.stack.push(Undo::Grow { pc: at_pc, left, pos: at_pos + 1 });
                                }
                                pos = at_pos + 1;
                                pc = at_pc as usize + 1;
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    fn unwind(&mut self, mark: usize) {
        while self.scratch.stack.len() > mark {
            match self.scratch.stack.pop() {
                Some(Undo::Cap { slot, old }) => self.caps[slot] = old,
                Some(Undo::Loop { reg, count, pos }) => self.scratch.loops[reg] = (count, pos),
                _ => {}
            }
        }
    }
}

/// Where the match has to sit.
#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Search,
    Match,
    Full,
}

impl Program {
    pub fn compile(pattern: &str, flags: u32) -> Res<Program> {
        let mut flags = flags;
        // `(?x)` anywhere turns verbose on for the whole pattern, so sre parses it again.
        loop {
            let mut p = Parser { src: pattern.chars().collect(), pos: 0, flags, groups: 0, names: Vec::new() };
            let global = Self::global_flags(&p);
            if global & !flags != 0 {
                flags |= global;
                continue;
            }
            let node = p.alternation()?;
            if p.pos < p.src.len() {
                return Err("unbalanced parenthesis".into());
            }
            let mut c = Compiler { ops: Vec::new(), loops: 0 };
            c.emit(&node, FIRST_ANY)?;
            c.ops.push(Op::Match);
            c.ops.shrink_to_fit();
            let anchored = match &node {
                Node::At(At::Start) => true,
                Node::Seq(nodes) => matches!(nodes[0], Node::At(At::Start)),
                _ => false,
            };
            return Ok(Program {
                ops: c.ops,
                first: first(&node),
                anchored,
                groups: p.groups,
                names: p.names,
                flags,
                loops: c.loops,
            });
        }
    }

    /// Flags set for the whole pattern by a group such as `(?i)`.
    fn global_flags(p: &Parser) -> u32 {
        let flag_group = |w: &[char]| w[0] == '(' && w[1] == '?' && w[2].is_ascii_lowercase();
        if !p.src.windows(3).any(flag_group) {
            return 0;
        }
        let mut p = Parser { src: p.src.clone(), pos: 0, flags: p.flags, groups: 0, names: Vec::new() };
        let mut found = 0;
        while p.pos < p.src.len() {
            if p.peek() == Some('\\') {
                p.pos += 2;
                continue;
            }
            if p.looking_at("(?") {
                let rest: String = p.src[p.pos + 2..].iter().take_while(|c| c.is_ascii_lowercase()).collect();
                if !rest.is_empty() && p.src.get(p.pos + 2 + rest.len()) == Some(&')') {
                    found |= rest.chars().filter_map(|c| Parser::flag(c).ok()).fold(0, |a, b| a | b);
                }
            }
            p.pos += 1;
        }
        found
    }

    /// The capture slots of the first match at or after `start`.
    pub fn exec<I: Input>(
        &self,
        text: I,
        start: usize,
        end: usize,
        mode: Mode,
        must_advance: bool,
        scratch: &mut Scratch,
    ) -> Option<Vec<usize>> {
        let end = end.min(text.len());
        if start > end {
            return None;
        }
        scratch.stack.clear();
        scratch.loops.clear();
        scratch.loops.resize(self.loops, (0, NONE));
        let mut m = Machine {
            prog: self,
            text,
            end,
            caps: vec![NONE; (self.groups + 1) * 2],
            scratch,
            refuse: if must_advance { start } else { NONE },
            full: mode == Mode::Full,
        };
        let mut pos = start;
        loop {
            if mode == Mode::Search && !self.first.empty {
                while pos < end && !self.first.has(text.at(pos)) {
                    pos += 1;
                }
                if pos >= end {
                    return None;
                }
            }
            if let Some(stop) = m.run(0, pos, true) {
                m.caps[0] = pos;
                m.caps[1] = stop;
                return Some(m.caps);
            }
            if mode != Mode::Search || pos >= end || self.anchored {
                return None;
            }
            m.refuse = NONE;
            pos += 1;
        }
    }
}
