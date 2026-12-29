//! The dynamic value the ported rules work on, and Python's equality, hashing, truth and `repr`.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;

use num_bigint::BigInt;
use num_traits::{ToPrimitive, Zero};

use crate::builtins::B;
use crate::ext::Ext;
use crate::iter::Iter;
use crate::regex::{self, Program};
use crate::set::{Dict, Set};
use crate::text::Str;

/// The exceptions the bot raises or tells apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Exception,
    ValueError,
    TypeError,
    KeyError,
    IndexError,
    AttributeError,
    ImportError,
    NameError,
    ZeroDivisionError,
    OverflowError,
    SyntaxError,
    StopIteration,
    RuntimeError,
    ReError,
}

/// `RUSTBOT_DEBUG=raises` shows every exception as it is made: the rules swallow a lot of them, and
/// one the original does not raise is a hole in this runtime.
fn raises_shown() -> bool {
    static SHOWN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SHOWN.get_or_init(|| std::env::var("RUSTBOT_DEBUG").is_ok_and(|v| v == "raises"))
}

#[derive(Debug, Clone)]
pub struct Exc(Box<(Kind, String)>);

impl Exc {
    #[cold]
    pub fn new(kind: Kind, message: impl Into<String>) -> Exc {
        let e = Exc(Box::new((kind, message.into())));
        if raises_shown() {
            eprintln!("raised {e}");
        }
        e
    }

    pub fn kind(&self) -> Kind {
        self.0 .0
    }

    /// Whether an `except` clause naming these exceptions catches this one.
    pub fn is(&self, kinds: &[Kind]) -> bool {
        kinds.iter().any(|k| *k == Kind::Exception || *k == self.0 .0)
    }
}

impl fmt::Display for Exc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.0 .0, self.0 .1)
    }
}

impl std::error::Error for Exc {}

pub type R<T = Value> = Result<T, Exc>;

#[cold]
pub fn type_error<T>(message: impl Into<String>) -> R<T> {
    Err(Exc::new(Kind::TypeError, message))
}

#[cold]
pub fn value_error<T>(message: impl Into<String>) -> R<T> {
    Err(Exc::new(Kind::ValueError, message))
}

#[derive(Clone, Default)]
pub enum Value {
    /// A name with nothing bound to it.
    #[default]
    Undef,
    None,
    Bool(bool),
    Int(i64),
    Big(Rc<BigInt>),
    Float(f64),
    Str(Str),
    Tuple(Rc<Vec<Value>>),
    List(Rc<RefCell<Vec<Value>>>),
    Dict(Rc<RefCell<Dict>>),
    Set(Rc<RefCell<Set>>),
    Frozen(Rc<Set>),
    Range(Rc<(i64, i64, i64)>),
    Iter(Rc<RefCell<Iter>>),
    Func(Rc<Func>),
    /// A method taken off its object: `found.append`.
    Bound(Rc<(Value, &'static str)>),
    Class(&'static Class),
    Obj(Rc<Obj>),
    Pattern(Rc<Pattern>),
    Match(Rc<Match>),
    Module(u16),
    Builtin(B),
    Ext(Rc<Ext>),
}

pub type Body = dyn Fn(&[Value]) -> R;

/// How a function takes its arguments. `defaults` line up with the last positional parameters.
pub struct Sig {
    pub name: &'static str,
    pub params: &'static [&'static str],
    /// The first `positional` parameters can be passed by position.
    pub positional: usize,
    pub vararg: bool,
    pub kwarg: bool,
}

pub struct Func {
    pub sig: &'static Sig,
    /// One entry per parameter; `Undef` where there is no default.
    pub defaults: Vec<Value>,
    pub body: Rc<Body>,
    pub attrs: RefCell<Vec<(&'static str, Value)>>,
}

pub struct Class {
    pub name: &'static str,
    pub methods: &'static [(&'static str, &'static Sig, fn(&[Value]) -> R, fn() -> R<Vec<Value>>)],
}

pub struct Obj {
    pub class: &'static Class,
    pub fields: RefCell<Vec<(&'static str, Value)>>,
}

pub struct Pattern {
    pub source: Str,
    pub flags: u32,
    pub program: std::cell::OnceCell<Result<Program, String>>,
}

impl Pattern {
    pub fn program(&self) -> R<&Program> {
        match self.program.get_or_init(|| Program::compile(&self.source, self.flags)) {
            Ok(p) => Ok(p),
            Err(e) => Err(Exc::new(Kind::ReError, e.clone())),
        }
    }
}

pub struct Match {
    pub text: Str,
    pub pattern: Rc<Pattern>,
    pub caps: Vec<usize>,
}

impl Match {
    pub fn span(&self, group: usize) -> Option<(usize, usize)> {
        let (a, b) = (*self.caps.get(group * 2)?, *self.caps.get(group * 2 + 1)?);
        (a != usize::MAX && b != usize::MAX).then_some((a, b))
    }

    pub fn group(&self, group: usize) -> Value {
        match self.span(group) {
            Some((a, b)) => Value::Str(self.text.slice(a, b)),
            None => Value::None,
        }
    }
}

thread_local! {
    static SCRATCH: Cell<Option<Box<regex::Scratch>>> = const { Cell::new(None) };
}

/// Run a pattern over a string.
pub fn exec(p: &Rc<Pattern>, s: &Str, start: usize, end: usize, mode: regex::Mode, advance: bool) -> R<Option<Match>> {
    let program = p.program()?;
    let mut scratch = SCRATCH.take().unwrap_or_default();
    let caps = if s.is_ascii() {
        program.exec(regex::Ascii(s.as_bytes()), start, end, mode, advance, &mut scratch)
    } else {
        program.exec(regex::Wide(s.chars_slice()), start, end, mode, advance, &mut scratch)
    };
    SCRATCH.set(Some(scratch));
    Ok(caps.map(|caps| Match { text: s.clone(), pattern: p.clone(), caps }))
}

impl From<&str> for Value {
    fn from(s: &str) -> Value {
        Value::Str(Str::from(s))
    }
}

impl From<String> for Value {
    fn from(s: String) -> Value {
        Value::Str(Str::from(s))
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Value {
        Value::Bool(b)
    }
}

impl From<BigInt> for Value {
    fn from(n: BigInt) -> Value {
        match n.to_i64() {
            Some(n) => Value::Int(n),
            None => Value::Big(Rc::new(n)),
        }
    }
}

impl Value {
    pub fn str(s: impl Into<Str>) -> Value {
        Value::Str(s.into())
    }

    pub fn list(items: Vec<Value>) -> Value {
        Value::List(Rc::new(RefCell::new(items)))
    }

    pub fn tuple(items: Vec<Value>) -> Value {
        Value::Tuple(Rc::new(items))
    }

    pub fn dict(d: Dict) -> Value {
        Value::Dict(Rc::new(RefCell::new(d)))
    }

    pub fn set(s: Set) -> Value {
        Value::Set(Rc::new(RefCell::new(s)))
    }

    pub fn int(n: usize) -> Value {
        Value::Int(n as i64)
    }

    pub fn is_none(&self) -> bool {
        matches!(self, Value::None)
    }

    pub fn as_str(&self) -> Option<&Str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(n) => Some(*n),
            Value::Bool(b) => Some(*b as i64),
            _ => None,
        }
    }

    pub fn as_float(&self) -> Option<f64> {
        match self {
            Value::Float(f) => Some(*f),
            Value::Int(n) => Some(*n as f64),
            Value::Bool(b) => Some(*b as i64 as f64),
            Value::Big(n) => n.to_f64(),
            _ => None,
        }
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Undef => "undefined",
            Value::None => "NoneType",
            Value::Bool(_) => "bool",
            Value::Int(_) | Value::Big(_) => "int",
            Value::Float(_) => "float",
            Value::Str(_) => "str",
            Value::Tuple(_) => "tuple",
            Value::List(_) => "list",
            Value::Dict(_) => "dict",
            Value::Set(_) => "set",
            Value::Frozen(_) => "frozenset",
            Value::Range(_) => "range",
            Value::Iter(_) => "generator",
            Value::Func(_) => "function",
            Value::Bound(_) => "method",
            Value::Class(_) => "type",
            Value::Obj(o) => o.class.name,
            Value::Pattern(_) => "re.Pattern",
            Value::Match(_) => "re.Match",
            Value::Module(_) => "module",
            Value::Builtin(_) => "builtin_function_or_method",
            Value::Ext(e) => e.type_name(),
        }
    }

    /// The address behind `is` and `id()`.
    pub fn addr(&self) -> Option<usize> {
        fn at<T: ?Sized>(rc: &Rc<T>) -> Option<usize> {
            Some(Rc::as_ptr(rc) as *const u8 as usize)
        }
        match self {
            Value::Str(s) => Some(s.addr()),
            Value::Tuple(x) => at(x),
            Value::List(x) => at(x),
            Value::Dict(x) => at(x),
            Value::Set(x) => at(x),
            Value::Frozen(x) => at(x),
            Value::Range(x) => at(x),
            Value::Iter(x) => at(x),
            Value::Func(x) => at(x),
            Value::Bound(x) => at(x),
            Value::Class(x) => Some(*x as *const Class as usize),
            Value::Obj(x) => at(x),
            Value::Pattern(x) => at(x),
            Value::Match(x) => at(x),
            Value::Ext(x) => at(x),
            Value::Big(x) => at(x),
            _ => None,
        }
    }
}

pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Undef | Value::None => false,
        Value::Bool(b) => *b,
        Value::Int(n) => *n != 0,
        Value::Float(f) => *f != 0.0,
        Value::Str(s) => !s.is_empty(),
        Value::Tuple(t) => !t.is_empty(),
        Value::List(l) => !l.borrow().is_empty(),
        Value::Dict(d) => !d.borrow().is_empty(),
        Value::Set(s) => !s.borrow().is_empty(),
        Value::Frozen(s) => !s.is_empty(),
        Value::Range(r) => crate::iter::range_len(r) > 0,
        Value::Obj(o) => match o.class.methods.iter().find(|m| m.0 == "__bool__") {
            Some(m) => (m.2)(std::slice::from_ref(v)).map_or(true, |v| truthy(&v)),
            None => true,
        },
        Value::Ext(e) => e.truthy(),
        _ => true,
    }
}

/// `a is b`.
pub fn is(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::None, Value::None) => true,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::Int(a), Value::Int(b)) => a == b,
        (Value::Module(a), Value::Module(b)) => a == b,
        (Value::Builtin(a), Value::Builtin(b)) => a == b,
        // Python shares one empty tuple.
        (Value::Tuple(a), Value::Tuple(b)) => Rc::ptr_eq(a, b) || (a.is_empty() && b.is_empty()),
        _ => matches!((a.addr(), b.addr()), (Some(a), Some(b)) if a == b),
    }
}

pub fn eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Str(a), Value::Str(b)) => a == b,
        (Value::None, Value::None) => true,
        (Value::Int(a), Value::Int(b)) => a == b,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::Big(a), Value::Big(b)) => a == b,
        (Value::Tuple(x), Value::Tuple(y)) => {
            Rc::ptr_eq(x, y) || (x.len() == y.len() && x.iter().zip(y.iter()).all(|(a, b)| eq(a, b)))
        }
        (Value::List(x), Value::List(y)) => {
            if Rc::ptr_eq(x, y) {
                return true;
            }
            let (x, y) = (x.borrow(), y.borrow());
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(a, b)| eq(a, b))
        }
        (Value::Dict(x), Value::Dict(y)) => {
            if Rc::ptr_eq(x, y) {
                return true;
            }
            let (x, y) = (x.borrow(), y.borrow());
            let same = x.len() == y.len() && x.hashed().all(|(h, k, v)| y.get(h, k).is_some_and(|w| eq(v, w)));
            same
        }
        (Value::Set(_) | Value::Frozen(_), Value::Set(_) | Value::Frozen(_)) => {
            is(a, b) || with_set(a, |x| with_set(b, |y| x.len() == y.len() && x.is_subset(y)))
        }
        (Value::Range(a), Value::Range(b)) => a == b,
        (Value::Ext(x), Value::Ext(y)) => Rc::ptr_eq(x, y) || x.equals(y),
        (Value::Ext(x), n) | (n, Value::Ext(x)) => x.equals_number(n),
        (Value::Float(_), _) | (_, Value::Float(_)) | (Value::Bool(_), _) | (_, Value::Bool(_)) => {
            matches!((a.as_float(), b.as_float()), (Some(a), Some(b)) if a == b)
        }
        _ => is(a, b),
    }
}

/// Look at a set or frozenset; anything else is an empty set.
pub fn with_set<T>(v: &Value, f: impl FnOnce(&Set) -> T) -> T {
    match v {
        Value::Set(s) => f(&s.borrow()),
        Value::Frozen(s) => f(s),
        _ => f(&Set::default()),
    }
}

fn int_hash(n: i64) -> i64 {
    const P: i64 = (1 << 61) - 1;
    match n % P {
        -1 => -2,
        h => h,
    }
}

fn float_hash(v: f64) -> i64 {
    const BITS: i32 = 61;
    const P: u64 = (1 << BITS) - 1;
    if v.is_infinite() {
        return if v > 0.0 { 314159 } else { -314159 };
    }
    if v == 0.0 || v.is_nan() {
        return 0;
    }
    let (mut m, mut e) = (v.abs(), 0i32);
    while m >= 1.0 {
        m /= 2.0;
        e += 1;
    }
    while m < 0.5 {
        m *= 2.0;
        e -= 1;
    }
    let mut x = 0u64;
    while m != 0.0 {
        x = ((x << 28) & P) | x >> (BITS - 28);
        m *= 268435456.0;
        e -= 28;
        let y = m as u64;
        m -= y as f64;
        x += y;
        if x >= P {
            x -= P;
        }
    }
    let e = e.rem_euclid(BITS);
    x = ((x << e) & P) | x >> (BITS - e);
    match if v < 0.0 { -(x as i64) } else { x as i64 } {
        -1 => -2,
        h => h,
    }
}

/// Python's `hash`, or a TypeError for something that has none.
pub fn hash(v: &Value) -> R<i64> {
    Ok(match v {
        Value::Str(s) => s.hash(),
        Value::Int(n) => int_hash(*n),
        Value::Bool(b) => *b as i64,
        Value::Float(f) => float_hash(*f),
        Value::Big(n) => {
            let p = BigInt::from((1i64 << 61) - 1);
            let r: BigInt = n.as_ref() % p;
            int_hash(if r.is_zero() { 0 } else { r.to_i64().unwrap_or(0) })
        }
        Value::Tuple(items) => {
            const P1: u64 = 11400714785074694791;
            const P2: u64 = 14029467366897019727;
            const P5: u64 = 2870177450012600261;
            let mut acc = P5;
            for item in items.iter() {
                acc = acc.wrapping_add((hash(item)? as u64).wrapping_mul(P2)).rotate_left(31).wrapping_mul(P1);
            }
            acc = acc.wrapping_add(items.len() as u64 ^ (P5 ^ 3527539));
            if acc == u64::MAX {
                1546275796
            } else {
                acc as i64
            }
        }
        Value::Frozen(s) => s.hash(),
        Value::None => 0x5f3759d,
        Value::Module(m) => *m as i64 + 7,
        Value::Builtin(b) => *b as i64 + 7,
        Value::Ext(e) => e.hash(),
        Value::List(_) | Value::Dict(_) | Value::Set(_) => return type_error(format!("unhashable type: '{}'", v.type_name())),
        v => (v.addr().unwrap_or(0) as u64).rotate_right(4) as i64,
    })
}

pub fn float_repr(f: f64) -> String {
    if f.is_nan() {
        return "nan".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "inf".into() } else { "-inf".into() };
    }
    if f == 0.0 {
        return if f.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    let shortest = format!("{f:e}");
    let (digits, exp) = shortest.split_once('e').unwrap_or((&shortest, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let places = digits.trim_start_matches('-').len().saturating_sub(2);
    // Of two numbers as short and as near, Rust writes the larger and Python the even one, as an
    // exact format does: 1456952492777443.25 is ….2.
    let even = |text: String, shortest: String| if text.parse() == Ok(f) { text } else { shortest };
    if (-4..16).contains(&exp) {
        let decimals = usize::try_from(places as i32 - exp).unwrap_or(0);
        if decimals == 0 {
            format!("{f}.0")
        } else {
            even(format!("{f:.decimals$}"), format!("{f}"))
        }
    } else {
        let sci = even(format!("{f:.places$e}"), shortest);
        let digits = sci.split_once('e').map_or(sci.as_str(), |(digits, _)| digits);
        format!("{digits}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs())
    }
}

fn str_repr(s: &str, out: &mut String) {
    let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 32 || c as u32 == 127 => out.push_str(&format!("\\x{:02x}", c as u32)),
            '\u{80}'..='\u{a0}' | '\u{ad}' => out.push_str(&format!("\\x{:02x}", c as u32)),
            '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202f}' | '\u{feff}' | '\u{2000}'..='\u{200a}' => {
                out.push_str(&format!("\\u{:04x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push(quote);
}

fn join_repr<'a>(items: impl Iterator<Item = &'a Value>, out: &mut String) {
    for (i, item) in items.enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        repr_to(item, out);
    }
}

pub fn repr_to(v: &Value, out: &mut String) {
    match v {
        Value::Undef => out.push_str("<undefined>"),
        Value::None => out.push_str("None"),
        Value::Bool(b) => out.push_str(if *b { "True" } else { "False" }),
        Value::Int(n) => out.push_str(&n.to_string()),
        Value::Big(n) => out.push_str(&n.to_string()),
        Value::Float(f) => out.push_str(&float_repr(*f)),
        Value::Str(s) => str_repr(s, out),
        Value::Tuple(items) => {
            out.push('(');
            join_repr(items.iter(), out);
            out.push_str(if items.len() == 1 { ",)" } else { ")" });
        }
        Value::List(items) => {
            out.push('[');
            join_repr(items.borrow().iter(), out);
            out.push(']');
        }
        Value::Dict(d) => {
            out.push('{');
            for (i, (k, v)) in d.borrow().iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                repr_to(k, out);
                out.push_str(": ");
                repr_to(v, out);
            }
            out.push('}');
        }
        Value::Set(s) => {
            let s = s.borrow();
            if s.is_empty() {
                return out.push_str("set()");
            }
            out.push('{');
            join_repr(s.iter(), out);
            out.push('}');
        }
        Value::Frozen(s) => {
            if s.is_empty() {
                return out.push_str("frozenset()");
            }
            out.push_str("frozenset({");
            join_repr(s.iter(), out);
            out.push_str("})");
        }
        Value::Range(r) => {
            out.push_str(&format!("range({}, {}", r.0, r.1));
            if r.2 != 1 {
                out.push_str(&format!(", {}", r.2));
            }
            out.push(')');
        }
        Value::Obj(o) => match o.class.methods.iter().find(|m| m.0 == "__repr__") {
            Some(m) => match (m.2)(std::slice::from_ref(v)) {
                Ok(Value::Str(s)) => out.push_str(&s),
                _ => out.push_str("<unprintable>"),
            },
            None => out.push_str(&format!("<{} object>", o.class.name)),
        },
        Value::Ext(e) => out.push_str(&e.repr()),
        Value::Func(f) => out.push_str(&format!("<function {}>", f.sig.name)),
        Value::Pattern(p) => {
            out.push_str("re.compile(");
            str_repr(&p.source, out);
            out.push(')');
        }
        v => out.push_str(&format!("<{}>", v.type_name())),
    }
}

pub fn repr(v: &Value) -> String {
    let mut out = String::new();
    repr_to(v, &mut out);
    out
}

/// Append `str(v)`.
pub fn push_str(out: &mut String, v: &Value) {
    match v {
        Value::Str(s) => out.push_str(s),
        Value::Ext(e) => out.push_str(&e.display()),
        v => repr_to(v, out),
    }
}

pub fn to_str(v: &Value) -> Str {
    match v {
        Value::Str(s) => s.clone(),
        v => {
            let mut out = String::new();
            push_str(&mut out, v);
            Str::from(out)
        }
    }
}
